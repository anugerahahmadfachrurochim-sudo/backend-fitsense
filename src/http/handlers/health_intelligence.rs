use chrono::{Datelike, NaiveDate};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;
use uuid::Uuid;

use crate::health_intelligence::assess_health_in;
use crate::health_intelligence::symptoms::{self, SymptomInput};
use crate::health_intelligence::vitals::{Profile, Vitals};
use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp};
use crate::localization::{Locale, message};
use crate::models::intelligence::{DataQuality, IntelligenceResult, IntelligenceStatus};

fn age_from(birth_date: Option<String>) -> i32 {
    birth_date
        .as_deref()
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
        .map(|date| {
            let today = chrono::Utc::now().date_naive();
            let mut age = today.year() - date.year();
            if (today.month(), today.day()) < (date.month(), date.day()) {
                age -= 1;
            }
            age.clamp(0, 120)
        })
        .unwrap_or(30)
}

async fn load_profile(conn: &laravel::db::Connection, uid: &str) -> Result<Profile, ()> {
    let row = conn
        .query("SELECT weight_kg, height_cm, birth_date::text AS birth_date, gender, activity_level FROM users WHERE uid = $1 LIMIT 1")
        .bind(uid.to_string())
        .select_one()
        .await
        .ok()
        .flatten()
        .ok_or(())?;
    let birth_date: Option<String> = row.try_get("birth_date").ok();
    Ok(Profile {
        age: age_from(birth_date),
        gender: row.try_get::<String>("gender").unwrap_or_else(|_| "other".to_string()),
        height_cm: row.try_get::<f64>("height_cm").ok().unwrap_or(170.0),
        weight_kg: row.try_get::<f64>("weight_kg").ok().unwrap_or(65.0),
        activity_level: row
            .try_get::<String>("activity_level")
            .unwrap_or_else(|_| "moderate".to_string()),
    })
}

async fn load_vitals(conn: &laravel::db::Connection, uid: &str) -> Vitals {
    let rows = conn
        .query("SELECT metric, value FROM health_measurements WHERE uid = $1 ORDER BY recorded_at DESC LIMIT 200")
        .bind(uid.to_string())
        .select()
        .await
        .unwrap_or_default();

    let mut latest: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    for row in &rows {
        let metric: String = match row.try_get("metric") {
            Ok(metric) => metric,
            Err(_) => continue,
        };
        let value: f64 = row.try_get("value").unwrap_or(0.0);
        latest.entry(metric).or_insert(value);
    }

    let weekly_active_minutes: i32 = conn
        .query("SELECT COALESCE(SUM(duration_minutes),0)::int AS minutes FROM activities WHERE uid = $1 AND started_at >= $2")
        .bind(uid.to_string())
        .bind(Timestamp::now() - laravel::time::Span::new().hours(7 * 24))
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("minutes").ok())
        .unwrap_or(0);

    let latest_weight: Option<f64> = conn
        .query("SELECT weight_kg FROM body_metrics WHERE uid = $1 AND weight_kg IS NOT NULL ORDER BY measured_at DESC LIMIT 1")
        .bind(uid.to_string())
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("weight_kg").ok());

    Vitals {
        heart_rate: latest.get("heart_rate").or(latest.get("pulse")).copied(),
        resting_heart_rate: latest.get("resting_heart_rate").copied(),
        systolic: latest.get("blood_pressure_systolic").copied(),
        diastolic: latest.get("blood_pressure_diastolic").copied(),
        blood_glucose: latest.get("blood_glucose").copied(),
        oxygen_saturation: latest.get("oxygen_saturation").copied(),
        body_temperature: latest.get("body_temperature").copied(),
        weight_kg: latest_weight,
        weekly_active_minutes,
    }
}

pub async fn assessment(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let mut profile = match load_profile(&conn, &uid).await {
        Ok(profile) => profile,
        Err(()) => {
            return api::not_found(Locale::from_request(&request).message("not_found_user"), request_id);
        }
    };
    let vitals = load_vitals(&conn, &uid).await;
    if let Some(weight) = vitals.weight_kg {
        profile.weight_kg = weight;
    }

    let locale = Locale::from_request(&request);
    api::ok(assess_health_in(&profile, &vitals, locale))
}

/// Wrap the deterministic screening in the shared intelligence envelope so
/// clients receive status, confidence, quality, provenance and safety keys.
fn screening_envelope(profile: &Profile, vitals: &Vitals, locale: Locale) -> IntelligenceResult {
    let assessment = assess_health_in(profile, vitals, locale);
    let measured = [
        vitals.heart_rate,
        vitals.resting_heart_rate,
        vitals.systolic,
        vitals.diastolic,
        vitals.blood_glucose,
        vitals.oxygen_saturation,
        vitals.body_temperature,
        vitals.weight_kg,
    ]
    .into_iter()
    .filter(|value| value.is_some())
    .count();

    let status = if measured == 0 {
        IntelligenceStatus::InsufficientData
    } else {
        IntelligenceStatus::Ok
    };
    let data_quality = if measured >= 3 {
        DataQuality::High
    } else if measured >= 1 {
        DataQuality::Medium
    } else {
        DataQuality::Insufficient
    };
    let confidence = if measured >= 3 {
        0.8
    } else if measured >= 1 {
        0.55
    } else {
        0.0
    };

    let mut sources: Vec<String> = Vec::new();
    if vitals.heart_rate.is_some()
        || vitals.resting_heart_rate.is_some()
        || vitals.systolic.is_some()
        || vitals.diastolic.is_some()
        || vitals.blood_glucose.is_some()
        || vitals.oxygen_saturation.is_some()
        || vitals.body_temperature.is_some()
    {
        sources.push("manual".to_string());
    }
    if vitals.weight_kg.is_some() {
        sources.push("body_metrics".to_string());
    }
    if vitals.weekly_active_minutes > 0 {
        sources.push("activity".to_string());
    }

    let mut safety_flag_keys: Vec<String> = Vec::new();
    let urgent = assessment.blood_pressure.category == "crisis"
        || assessment.oxygen_saturation.status == "critical"
        || assessment.blood_glucose.category == "very_high"
        || assessment.body_temperature.status == "critical";
    if urgent {
        safety_flag_keys.push("safety_urgent_consultation".to_string());
    }

    IntelligenceResult {
        result: serde_json::to_value(&assessment).unwrap_or_else(|_| json!({})),
        status,
        confidence,
        data_quality,
        sources,
        observed_at: None,
        generated_at: chrono::Utc::now().to_rfc3339(),
        model_version: Some(assessment.model_version.clone()),
        rule_version: Some("health-rules-v1".to_string()),
        explanation_keys: vec!["explanation_deterministic_rules".to_string()],
        limitation_keys: vec![
            "limitation_screening_not_diagnosis".to_string(),
            "limitation_organ_systems_inferred".to_string(),
            "limitation_user_supplied_data".to_string(),
        ],
        safety_flag_keys,
    }
}

pub async fn screening(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let mut profile = match load_profile(&conn, &uid).await {
        Ok(profile) => profile,
        Err(()) => {
            return api::not_found(Locale::from_request(&request).message("not_found_user"), request_id);
        }
    };
    let vitals = load_vitals(&conn, &uid).await;
    if let Some(weight) = vitals.weight_kg {
        profile.weight_kg = weight;
    }

    let locale = Locale::from_request(&request);
    let envelope = screening_envelope(&profile, &vitals, locale);
    if let Err(err) = envelope.validate() {
        return api::server_error(err, request_id);
    }
    api::ok(envelope)
}

pub async fn symptom_catalog(request: Request) -> Response {
    if let Err(response) = authenticate(&request).await {
        return response;
    }
    let locale = Locale::from_request(&request);
    let items: Vec<serde_json::Value> = symptoms::catalog_in(locale)
        .into_iter()
        .map(|symptom| {
            json!({
                "id": symptom.id,
                "label": symptom.label,
                "system": symptom.system,
                "organ": symptom.organ,
                "redFlag": symptom.red_flag,
            })
        })
        .collect();
    api::ok(json!({ "items": items, "locale": locale.code() }))
}

pub async fn check_symptoms(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let input: SymptomInput = match request.json() {
        Ok(input) => input,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if input.symptom_ids.is_empty() {
        return api::validation_error("symptomIds", message(locale, "validation_choose_symptom"), request_id);
    }
    if let Some(unknown) = input.symptom_ids.iter().find(|id| symptoms::find_symptom(id).is_none()) {
        return api::validation_error(
            "symptomIds",
            format!("{}: {unknown}", message(locale, "validation_unknown_symptom")),
            request_id,
        );
    }
    if !(0..=365).contains(&input.duration_days) {
        return api::validation_error("durationDays", message(locale, "validation_duration_range"), request_id);
    }
    let severity = input.severity.to_lowercase();
    if !severity.is_empty() && !["mild", "moderate", "severe"].contains(&severity.as_str()) {
        return api::validation_error("severity", message(locale, "validation_severity_values"), request_id);
    }

    let result = symptoms::assess_in(&input, locale);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };
    let report_id = Uuid::new_v4().to_string();
    let created_at = Timestamp::now();
    let assessment_json = serde_json::to_value(&result).unwrap_or_else(|_| json!({}));

    let saved = conn
        .query("INSERT INTO symptom_reports (id, uid, symptom_ids, severity, duration_days, urgency, assessment) VALUES ($1,$2,$3::jsonb,$4,$5,$6,$7::jsonb)")
        .bind(report_id.clone())
        .bind(uid)
        .bind(serde_json::to_string(&input.symptom_ids).unwrap_or_else(|_| "[]".to_string()))
        .bind(if severity.is_empty() { "mild".to_string() } else { severity })
        .bind(input.duration_days)
        .bind(result.urgency.clone())
        .bind(serde_json::to_string(&assessment_json).unwrap_or_else(|_| "{}".to_string()))
        .statement()
        .await;

    if let Err(err) = saved {
        return api::db_error(err, request_id);
    }

    api::ok(json!({
        "reportId": report_id,
        "createdAt": format_timestamp(&created_at),
        "urgency": result.urgency,
        "urgencyLabel": result.urgency_label,
        "possibleConditions": result.possible_conditions,
        "bodySystems": result.body_systems,
        "redFlags": result.red_flags,
        "recommendations": result.recommendations,
        "modelVersion": result.model_version,
        "disclaimer": result.disclaimer,
    }))
}

pub async fn symptom_history(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let rows = conn
        .query("SELECT id, urgency, duration_days, assessment, created_at FROM symptom_reports WHERE uid = $1 ORDER BY created_at DESC LIMIT 20")
        .bind(uid)
        .select()
        .await
        .unwrap_or_default();

    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let assessment: serde_json::Value = row.try_get("assessment").unwrap_or_else(|_| json!({}));
            let created_at: Option<Timestamp> = row.try_get("created_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "urgency": row.try_get::<String>("urgency").unwrap_or_default(),
                "durationDays": row.try_get::<i32>("duration_days").unwrap_or(0),
                "assessment": assessment,
                "createdAt": created_at.as_ref().map(format_timestamp),
            })
        })
        .collect();

    api::ok(json!({ "items": items }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile {
            age: 30,
            gender: "male".to_string(),
            height_cm: 175.0,
            weight_kg: 80.0,
            activity_level: "moderate".to_string(),
        }
    }

    fn vitals() -> Vitals {
        Vitals {
            heart_rate: Some(78.0),
            resting_heart_rate: Some(62.0),
            systolic: Some(185.0),
            diastolic: Some(125.0),
            blood_glucose: Some(95.0),
            oxygen_saturation: Some(98.0),
            weekly_active_minutes: 120,
            ..Default::default()
        }
    }

    #[test]
    fn screening_envelope_is_valid_and_carries_safety_metadata() {
        let envelope = screening_envelope(&profile(), &vitals(), Locale::Id);
        assert_eq!(envelope.validate(), Ok(()));
        assert_eq!(envelope.status, IntelligenceStatus::Ok);
        assert_eq!(envelope.data_quality, DataQuality::High);
        assert_eq!(envelope.confidence, 0.8);
        assert!(
            envelope
                .safety_flag_keys
                .contains(&"safety_urgent_consultation".to_string())
        );
        assert_eq!(envelope.rule_version.as_deref(), Some("health-rules-v1"));
        assert!(
            envelope
                .limitation_keys
                .iter()
                .any(|key| key == "limitation_organ_systems_inferred")
        );
    }

    #[test]
    fn empty_vitals_abstain_without_inventing_a_result() {
        let envelope = screening_envelope(&profile(), &Vitals::default(), Locale::En);
        assert_eq!(envelope.status, IntelligenceStatus::InsufficientData);
        assert_eq!(envelope.data_quality, DataQuality::Insufficient);
        assert_eq!(envelope.confidence, 0.0);
        assert!(envelope.safety_flag_keys.is_empty());
    }
}
