use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp, parse_timestamp};
use crate::localization::Locale;

#[laravel::input]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BodyMetricInput {
    pub weight_kg: Option<f64>,
    pub body_fat_percent: Option<f64>,
    pub muscle_mass_kg: Option<f64>,
    pub waist_cm: Option<f64>,
    pub measured_at: Option<String>,
}

fn metric_json(row: &laravel::db::Row) -> serde_json::Value {
    let measured_at: Option<Timestamp> = row.try_get("measured_at").ok();
    json!({
        "id": row.try_get::<String>("id").unwrap_or_default(),
        "weightKg": row.try_get::<f64>("weight_kg").ok(),
        "bodyFatPercent": row.try_get::<f64>("body_fat_percent").ok(),
        "muscleMassKg": row.try_get::<f64>("muscle_mass_kg").ok(),
        "waistCm": row.try_get::<f64>("waist_cm").ok(),
        "measuredAt": measured_at.as_ref().map(format_timestamp),
        "source": row.try_get::<String>("source").unwrap_or_else(|_| "manual".to_string()),
    })
}

pub async fn index(request: Request) -> Response {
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
            "SELECT id, weight_kg, body_fat_percent, muscle_mass_kg, waist_cm, measured_at, source
             FROM body_metrics WHERE uid = $1 ORDER BY measured_at DESC LIMIT 100",
        )
        .bind(uid)
        .select()
        .await
        .unwrap_or_default();

    let items: Vec<serde_json::Value> = rows.iter().map(metric_json).collect();
    api::ok(json!({ "items": items }))
}

pub async fn store(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: BodyMetricInput = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if payload.weight_kg.is_none()
        && payload.body_fat_percent.is_none()
        && payload.muscle_mass_kg.is_none()
        && payload.waist_cm.is_none()
    {
        return api::validation_error(
            "weightKg",
            locale.message("validation_body_metric_required"),
            request_id,
        );
    }
    if let Some(value) = payload.weight_kg
        && !(20.0..=300.0).contains(&value)
    {
        return api::validation_error("weightKg", locale.message("validation_weight_range"), request_id);
    }
    if let Some(value) = payload.body_fat_percent
        && !(1.0..=70.0).contains(&value)
    {
        return api::validation_error(
            "bodyFatPercent",
            locale.message("validation_body_fat_range"),
            request_id,
        );
    }
    if let Some(value) = payload.muscle_mass_kg
        && !(5.0..=150.0).contains(&value)
    {
        return api::validation_error("muscleMassKg", locale.message("validation_muscle_range"), request_id);
    }
    if let Some(value) = payload.waist_cm
        && !(30.0..=250.0).contains(&value)
    {
        return api::validation_error("waistCm", locale.message("validation_waist_range"), request_id);
    }

    let measured_at = payload
        .measured_at
        .as_deref()
        .and_then(parse_timestamp)
        .unwrap_or_else(Timestamp::now);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let row = conn
        .query(
            "INSERT INTO body_metrics (id, uid, weight_kg, body_fat_percent, muscle_mass_kg, waist_cm, measured_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7)
             RETURNING id, weight_kg, body_fat_percent, muscle_mass_kg, waist_cm, measured_at, source",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(uid)
        .bind(payload.weight_kg)
        .bind(payload.body_fat_percent)
        .bind(payload.muscle_mass_kg)
        .bind(payload.waist_cm)
        .bind(measured_at)
        .select_one()
        .await;

    match row {
        Ok(Some(row)) => api::ok(metric_json(&row)),
        Ok(None) => api::server_error("body metric insert returned no row", request_id),
        Err(err) => api::db_error(err, request_id),
    }
}
