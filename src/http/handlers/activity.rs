use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};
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
pub struct ActivityPayload {
    pub kind: String,
    pub activity_type: Option<String>,
    pub title: String,
    pub started_at: Option<String>,
    pub duration_minutes: i32,
    pub calories: Option<f64>,
    pub average_heart_rate: Option<i32>,
}

fn normalize_kind(payload: &ActivityPayload) -> String {
    let kind = if !payload.kind.trim().is_empty() {
        payload.kind.trim()
    } else {
        payload.activity_type.as_deref().unwrap_or("other").trim()
    };
    match kind {
        "walking" | "running" | "cycling" | "swimming" | "strength" | "yoga" | "workout" | "other" => kind.to_string(),
        _ => "other".to_string(),
    }
}

pub async fn overview(request: Request) -> Response {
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

    let from = query_param(&request, "from").as_deref().and_then(parse_timestamp);
    let to = query_param(&request, "to").as_deref().and_then(parse_timestamp);

    let rows = conn
        .query(
            "SELECT id, uid, kind, title, started_at, duration_minutes, calories, average_heart_rate, source, created_at
             FROM activities
             WHERE uid = $1
               AND ($2::timestamptz IS NULL OR started_at >= $2)
               AND ($3::timestamptz IS NULL OR started_at <= $3)
             ORDER BY started_at DESC LIMIT 100",
        )
        .bind(uid)
        .bind(from)
        .bind(to)
        .select()
        .await
        .unwrap_or_default();

    let mut total_minutes = 0i32;
    let mut calories = 0.0f64;
    let activities: Vec<Value> = rows
        .iter()
        .map(|row| {
            let duration: i32 = row.try_get("duration_minutes").unwrap_or(0);
            let burned: f64 = row.try_get("calories").unwrap_or(0.0);
            total_minutes += duration;
            calories += burned;
            let started_at: Option<Timestamp> = row.try_get("started_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "kind": row.try_get::<String>("kind").unwrap_or_else(|_| "other".to_string()),
                "title": row.try_get::<String>("title").unwrap_or_default(),
                "startedAt": started_at.as_ref().map(format_timestamp),
                "durationMinutes": duration,
                "calories": burned,
                "averageHeartRate": row.try_get::<i32>("average_heart_rate").ok(),
                "source": row.try_get::<String>("source").unwrap_or_else(|_| "manual".to_string()),
            })
        })
        .collect();

    api::ok(json!({
        "totalMinutes": total_minutes,
        "calories": calories,
        "activities": activities,
    }))
}

pub async fn create(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: ActivityPayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if payload.title.trim().is_empty() {
        return api::validation_error("title", locale.message("validation_title_required"), request_id);
    }
    if payload.duration_minutes <= 0 || payload.duration_minutes > 24 * 60 {
        return api::validation_error(
            "durationMinutes",
            locale.message("validation_duration_minutes_range"),
            request_id,
        );
    }
    let started_at = payload
        .started_at
        .as_deref()
        .and_then(parse_timestamp)
        .unwrap_or_else(Timestamp::now);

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

    let kind = normalize_kind(&payload);
    let calories = payload.calories.unwrap_or((payload.duration_minutes as f64) * 5.0);
    let id = Uuid::new_v4().to_string();

    let inserted = conn
        .query(
            "INSERT INTO activities (id, uid, kind, title, started_at, duration_minutes, calories, average_heart_rate, source)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'manual')",
        )
        .bind(id.clone())
        .bind(uid.clone())
        .bind(kind.clone())
        .bind(payload.title.trim().to_string())
        .bind(started_at)
        .bind(payload.duration_minutes)
        .bind(calories)
        .bind(payload.average_heart_rate)
        .statement()
        .await;

    if let Err(err) = inserted {
        return api::db_error(err, request_id);
    }

    let response_body = json!({
        "id": id,
        "kind": kind,
        "title": payload.title.trim(),
        "startedAt": format_timestamp(&started_at),
        "durationMinutes": payload.duration_minutes,
        "calories": calories,
        "averageHeartRate": payload.average_heart_rate,
        "source": "manual",
    });
    let response_text = api::body_of(&response_body);

    if let Some(key) = idempotency_key.as_deref()
        && let Err(err) = idempotency::store(&conn, &uid, key, &hash, &response_text).await
    {
        return api::db_error(err, request_id);
    }

    api::ok(response_body)
}
