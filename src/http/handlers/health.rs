use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp, parse_timestamp};
use crate::http::idempotency::{self, IdempotencyOutcome};
use crate::http::query::query_param;
use crate::localization::Locale;

#[laravel::input]
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MeasurementPayload {
    // Canonical single-measurement shape.
    pub metric: Option<String>,
    pub value: Option<f64>,
    pub unit: Option<String>,
    pub source: Option<String>,
    pub recorded_at: Option<String>,
    // Mobile compatibility shape.
    pub measured_at: Option<String>,
    pub heart_rate: Option<f64>,
    pub resting_heart_rate: Option<f64>,
    pub weight_kg: Option<f64>,
    pub sleep_minutes: Option<f64>,
}

impl MeasurementPayload {
    fn recorded_at(&self) -> Timestamp {
        self.recorded_at
            .as_deref()
            .or(self.measured_at.as_deref())
            .and_then(parse_timestamp)
            .unwrap_or_else(Timestamp::now)
    }

    /// One row per metric, accepting both the canonical and the mobile shape.
    fn rows(&self) -> Vec<(String, f64, String)> {
        if let (Some(metric), Some(value)) = (self.metric.as_deref(), self.value) {
            let unit = self.unit.clone().unwrap_or_else(|| default_unit(metric).to_string());
            return vec![(metric.trim().to_string(), value, unit)];
        }

        let mut rows = Vec::new();
        if let Some(value) = self.heart_rate {
            rows.push(("heart_rate".to_string(), value, "bpm".to_string()));
        }
        if let Some(value) = self.resting_heart_rate {
            rows.push(("resting_heart_rate".to_string(), value, "bpm".to_string()));
        }
        if let Some(value) = self.weight_kg {
            rows.push(("weight".to_string(), value, "kg".to_string()));
        }
        if let Some(value) = self.sleep_minutes {
            rows.push(("sleep_minutes".to_string(), value, "min".to_string()));
        }
        rows
    }
}

fn default_unit(metric: &str) -> &'static str {
    match metric {
        "heart_rate" | "resting_heart_rate" => "bpm",
        "weight" => "kg",
        "sleep_minutes" => "min",
        _ => "",
    }
}

fn validate_rows(rows: &[(String, f64, String)]) -> Result<(), (&'static str, &'static str)> {
    if rows.is_empty() {
        return Err(("metric", "validation_measurement_required"));
    }
    for (metric, value, _) in rows {
        if !value.is_finite() || *value <= 0.0 {
            return Err(("value", "validation_measurement_positive"));
        }
        if metric.starts_with("heart_rate") && *value > 300.0 {
            return Err(("value", "validation_heart_rate_max"));
        }
        if metric == "sleep_minutes" && *value > 24.0 * 60.0 {
            return Err(("value", "validation_sleep_max"));
        }
    }
    Ok(())
}

pub async fn summary(request: Request) -> Response {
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

    let today = laravel::time::today().to_string();
    let row = conn
        .query(
            "SELECT COUNT(*)::int AS readings_count,
                    AVG(value)::float8 AS avg_hr,
                    MIN(value)::int AS min_hr,
                    MAX(value)::int AS max_hr,
                    MAX(recorded_at) AS last_measured_at
             FROM health_measurements
             WHERE uid = $1 AND metric = 'heart_rate' AND recorded_at::date = $2::date",
        )
        .bind(uid.clone())
        .bind(today)
        .select_one()
        .await
        .ok()
        .flatten();

    let readings_count: i32 = row.as_ref().and_then(|r| r.try_get("readings_count").ok()).unwrap_or(0);
    let average: Option<f64> = row.as_ref().and_then(|r| r.try_get("avg_hr").ok());
    let min_hr: Option<i32> = row.as_ref().and_then(|r| r.try_get("min_hr").ok());
    let max_hr: Option<i32> = row.as_ref().and_then(|r| r.try_get("max_hr").ok());
    let last_measured_at: Option<Timestamp> = row.as_ref().and_then(|r| r.try_get("last_measured_at").ok());

    let alerts = conn
        .query(
            "SELECT id, category, severity, title, message, recommended_action, disclaimer, detected_at
             FROM health_alerts WHERE uid = $1 ORDER BY detected_at DESC LIMIT 10",
        )
        .bind(uid)
        .select()
        .await
        .unwrap_or_default();

    let alerts_json: Vec<serde_json::Value> = alerts
        .iter()
        .map(|row| {
            let detected_at: Option<Timestamp> = row.try_get("detected_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "category": row.try_get::<String>("category").unwrap_or_default(),
                "severity": row.try_get::<String>("severity").unwrap_or_else(|_| "normal".to_string()),
                "title": row.try_get::<String>("title").unwrap_or_default(),
                "message": row.try_get::<String>("message").unwrap_or_default(),
                "recommendedAction": row.try_get::<String>("recommended_action").unwrap_or_default(),
                "disclaimer": row.try_get::<String>("disclaimer").unwrap_or_default(),
                "detectedAt": detected_at.as_ref().map(format_timestamp),
            })
        })
        .collect();

    api::ok(json!({
        "date": laravel::now().to_string(),
        "restingHeartRate": min_hr,
        "averageHeartRate": average.map(|value| value.round() as i32),
        "minHeartRate": min_hr,
        "maxHeartRate": max_hr,
        "readingsCount": readings_count,
        "source": "manual",
        "lastMeasuredAt": last_measured_at.as_ref().map(format_timestamp),
        "alerts": alerts_json,
    }))
}

pub async fn list_measurements(request: Request) -> Response {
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

    let metric = query_param(&request, "metric").filter(|value| !value.trim().is_empty());
    let from = query_param(&request, "from").as_deref().and_then(parse_timestamp);
    let to = query_param(&request, "to").as_deref().and_then(parse_timestamp);
    let limit = query_param(&request, "limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(100)
        .clamp(1, 100);

    let rows = conn
        .query(
            "SELECT id, uid, metric, value, unit, source, recorded_at, created_at
             FROM health_measurements
             WHERE uid = $1
               AND ($2::text IS NULL OR metric = $2)
               AND ($3::timestamptz IS NULL OR recorded_at >= $3)
               AND ($4::timestamptz IS NULL OR recorded_at <= $4)
             ORDER BY recorded_at DESC LIMIT $5",
        )
        .bind(uid)
        .bind(metric)
        .bind(from)
        .bind(to)
        .bind(limit)
        .select()
        .await
        .unwrap_or_default();

    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let recorded_at: Option<Timestamp> = row.try_get("recorded_at").ok();
            let created_at: Option<Timestamp> = row.try_get("created_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "uid": row.try_get::<String>("uid").unwrap_or_default(),
                "metric": row.try_get::<String>("metric").unwrap_or_default(),
                "value": row.try_get::<f64>("value").unwrap_or(0.0),
                "unit": row.try_get::<String>("unit").unwrap_or_default(),
                "source": row.try_get::<String>("source").unwrap_or_else(|_| "manual".to_string()),
                "recordedAt": recorded_at.as_ref().map(format_timestamp),
                "createdAt": created_at.as_ref().map(format_timestamp),
            })
        })
        .collect();

    api::ok(json!({ "items": items }))
}

pub async fn create_measurement(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: MeasurementPayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    let rows = payload.rows();
    if let Err((field, key)) = validate_rows(&rows) {
        return api::validation_error(field, locale.message(key), request_id);
    }

    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let idempotency_key = request.header("idempotency-key").map(str::to_string);
    let hash = idempotency::request_hash(&serde_json::to_value(&payload).unwrap_or_default());
    if let Some(key) = idempotency_key.as_deref() {
        match idempotency::begin(&conn, &uid, key, &hash).await {
            Ok(IdempotencyOutcome::Replay(body)) => return api::replay(&body),
            Ok(IdempotencyOutcome::Conflict) => {
                return api::conflict(
                    "IDEMPOTENCY_KEY_REUSED",
                    locale.message("idempotency_key_reused"),
                    request_id,
                );
            }
            Ok(IdempotencyOutcome::Fresh) => {}
            Err(err) => return api::db_error(err, request_id),
        }
    }

    let recorded_at = payload.recorded_at();
    let source = payload.source.clone().unwrap_or_else(|| "manual".to_string());
    let compatibility = payload.metric.is_none();

    let mut first_id = String::new();
    for (metric, value, unit) in &rows {
        let id = Uuid::new_v4().to_string();
        if first_id.is_empty() {
            first_id = id.clone();
        }
        let inserted = conn
            .query(
                "INSERT INTO health_measurements (id, uid, metric, value, unit, source, recorded_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(id)
            .bind(uid.clone())
            .bind(metric.clone())
            .bind(*value)
            .bind(unit.clone())
            .bind(source.clone())
            .bind(recorded_at)
            .statement()
            .await;
        if inserted.is_err() {
            return api::server_error("failed to save measurement", request_id);
        }
        if metric.starts_with("heart_rate") {
            maybe_create_heart_rate_alert(&conn, &uid, *value, recorded_at, locale).await;
        }
    }

    let response_body = if compatibility {
        json!({ "alerts": [] })
    } else {
        json!({
            "id": first_id,
            "metric": rows[0].0,
            "value": rows[0].1,
            "unit": rows[0].2,
            "source": source,
            "recordedAt": format_timestamp(&recorded_at),
            "alerts": [],
        })
    };
    let response_text = api::body_of(&response_body);

    if let Some(key) = idempotency_key.as_deref()
        && let Err(err) = idempotency::store(&conn, &uid, key, &hash, &response_text).await
    {
        return api::db_error(err, request_id);
    }

    api::ok(response_body)
}

async fn maybe_create_heart_rate_alert(
    conn: &laravel::db::Connection,
    uid: &str,
    value: f64,
    detected_at: Timestamp,
    locale: Locale,
) {
    let t = |id: &'static str, en: &'static str| match locale {
        Locale::Id => id,
        Locale::En => en,
    };
    let (severity, title, message, action) = if value >= 180.0 {
        (
            "emergency",
            t("Detak jantung sangat tinggi", "Very high heart rate"),
            t(
                "Detak jantung tercatat sangat tinggi. Hentikan aktivitas dan pertimbangkan bantuan medis.",
                "Your heart rate is very high. Stop activity and consider medical help.",
            ),
            t(
                "Istirahat sekarang dan cari bantuan medis bila gejala berlanjut.",
                "Rest now and seek medical help if symptoms continue.",
            ),
        )
    } else if value >= 120.0 {
        (
            "high",
            t("Detak jantung tinggi", "High heart rate"),
            t(
                "Detak jantung di atas rentang istirahat normal.",
                "Your heart rate is above the normal resting range.",
            ),
            t(
                "Istirahat, bernapas perlahan, dan ukur ulang.",
                "Rest, breathe slowly, and measure again.",
            ),
        )
    } else if value < 40.0 {
        (
            "high",
            t("Detak jantung rendah", "Low heart rate"),
            t("Detak jantung tercatat rendah.", "Your heart rate is low."),
            t(
                "Periksa kondisi dan konsultasikan bila disertai pusing atau lemas.",
                "Check how you feel and consult if you are dizzy or weak.",
            ),
        )
    } else {
        (
            "normal",
            t("Detak jantung normal", "Normal heart rate"),
            t(
                "Detak jantung berada dalam rentang aman.",
                "Your heart rate is in a safe range.",
            ),
            t(
                "Pertahankan aktivitas dan pemantauan rutin.",
                "Keep up activity and routine monitoring.",
            ),
        )
    };
    let disclaimer = t(
        "Informasi ini bukan diagnosis medis. Konsultasikan dengan tenaga kesehatan profesional.",
        "This information is not a medical diagnosis. Consult a healthcare professional.",
    );

    let _ = conn
        .query(
            "INSERT INTO health_alerts (id, uid, category, severity, title, message, recommended_action, disclaimer, detected_at)
             VALUES ($1, $2, 'heart_rate', $3, $4, $5, $6, $7, $8)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(uid.to_string())
        .bind(severity.to_string())
        .bind(title.to_string())
        .bind(message.to_string())
        .bind(action.to_string())
        .bind(disclaimer.to_string())
        .bind(detected_at)
        .statement()
        .await;
}

pub async fn list_alerts(request: Request) -> Response {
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
        .query(
            "SELECT id, category, severity, title, message, recommended_action, disclaimer, detected_at
             FROM health_alerts WHERE uid = $1 ORDER BY detected_at DESC LIMIT 50",
        )
        .bind(uid)
        .select()
        .await
        .unwrap_or_default();

    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let detected_at: Option<Timestamp> = row.try_get("detected_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "category": row.try_get::<String>("category").unwrap_or_default(),
                "severity": row.try_get::<String>("severity").unwrap_or_default(),
                "title": row.try_get::<String>("title").unwrap_or_default(),
                "message": row.try_get::<String>("message").unwrap_or_default(),
                "recommendedAction": row.try_get::<String>("recommended_action").unwrap_or_default(),
                "disclaimer": row.try_get::<String>("disclaimer").unwrap_or_default(),
                "detectedAt": detected_at.as_ref().map(format_timestamp),
            })
        })
        .collect();

    api::ok(json!({ "items": items }))
}
