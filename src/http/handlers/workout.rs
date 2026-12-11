use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, parse_timestamp};
use crate::http::idempotency::{self, IdempotencyOutcome};

#[laravel::input]
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionPayload {
    pub plan_id: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub calories_burned: Option<f64>,
    pub notes: Option<String>,
}

fn default_plans() -> Vec<serde_json::Value> {
    vec![
        json!({
            "id": "plan-beginner-full-body",
            "title": "Full Body Beginner",
            "description": "Latihan seluruh tubuh untuk pemula.",
            "durationMinutes": 25,
            "level": "beginner",
            "isFeatured": true,
            "exercises": [
                {"id": "ex-squat", "name": "Bodyweight Squat", "instructions": "3 set squat dengan postur tegak.", "sets": 3, "repetitions": 12, "restSeconds": 60},
                {"id": "ex-pushup", "name": "Push Up", "instructions": "3 set push up, lutut boleh menyentuh lantai.", "sets": 3, "repetitions": 10, "restSeconds": 60},
                {"id": "ex-plank", "name": "Plank", "instructions": "Tahan posisi plank.", "sets": 3, "repetitions": 1, "durationSeconds": 30, "restSeconds": 45}
            ]
        }),
        json!({
            "id": "plan-cardio-light",
            "title": "Light Cardio",
            "description": "Kardio ringan untuk kebugaran harian.",
            "durationMinutes": 20,
            "level": "beginner",
            "isFeatured": false,
            "exercises": [
                {"id": "ex-jog", "name": "Jogging di tempat", "instructions": "Jogging ringan dengan ritme stabil.", "sets": 1, "repetitions": 1, "durationSeconds": 600, "restSeconds": 60},
                {"id": "ex-jack", "name": "Jumping Jack", "instructions": "Lakukan jumping jack dengan ritme nyaman.", "sets": 3, "repetitions": 20, "restSeconds": 45}
            ]
        }),
    ]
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

    let completed: i32 = conn
        .query("SELECT COUNT(*)::int AS c FROM workout_sessions WHERE uid = $1")
        .bind(uid)
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("c").ok())
        .unwrap_or(0);

    let plan_rows = conn
        .query("SELECT id, title, description, duration_minutes, level, is_featured FROM workout_plans ORDER BY is_featured DESC, title ASC LIMIT 50")
        .select()
        .await
        .unwrap_or_default();

    let mut plans: Vec<serde_json::Value> = Vec::new();
    for plan in plan_rows {
        let plan_id: String = plan.try_get("id").unwrap_or_default();
        let exercise_rows = conn
            .query("SELECT id, name, instructions, sets, repetitions, duration_seconds, rest_seconds FROM workout_exercises WHERE plan_id = $1 ORDER BY sort_order ASC, id ASC")
            .bind(plan_id.clone())
            .select()
            .await
            .unwrap_or_default();
        let exercises: Vec<serde_json::Value> = exercise_rows
            .iter()
            .map(|exercise| {
                json!({
                    "id": exercise.try_get::<String>("id").unwrap_or_default(),
                    "name": exercise.try_get::<String>("name").unwrap_or_default(),
                    "instructions": exercise.try_get::<String>("instructions").unwrap_or_default(),
                    "sets": exercise.try_get::<i32>("sets").unwrap_or(0),
                    "repetitions": exercise.try_get::<i32>("repetitions").unwrap_or(0),
                    "durationSeconds": exercise.try_get::<i32>("duration_seconds").ok(),
                    "restSeconds": exercise.try_get::<i32>("rest_seconds").unwrap_or(60),
                })
            })
            .collect();
        plans.push(json!({
            "id": plan_id,
            "title": plan.try_get::<String>("title").unwrap_or_default(),
            "description": plan.try_get::<String>("description").unwrap_or_default(),
            "durationMinutes": plan.try_get::<i32>("duration_minutes").unwrap_or(0),
            "level": plan.try_get::<String>("level").unwrap_or_else(|_| "beginner".to_string()),
            "isFeatured": plan.try_get::<bool>("is_featured").unwrap_or(false),
            "exercises": exercises,
        }));
    }
    if plans.is_empty() {
        plans = default_plans();
    }

    api::ok(json!({
        "completed": completed,
        "planned": plans.len() as i32,
        "plans": plans,
    }))
}

pub async fn save_session(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: SessionPayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => return api::validation_error("body", "Invalid JSON body.", request_id),
    };

    if payload.plan_id.trim().is_empty() {
        return api::validation_error("planId", "Plan ID is required.", request_id);
    }
    let started_at: Timestamp = payload
        .started_at
        .as_deref()
        .and_then(parse_timestamp)
        .unwrap_or_else(Timestamp::now);
    let completed_at: Timestamp = payload
        .completed_at
        .as_deref()
        .and_then(parse_timestamp)
        .unwrap_or_else(Timestamp::now);
    if completed_at < started_at {
        return api::validation_error(
            "completedAt",
            "Completion time must be after the start time.",
            request_id,
        );
    }
    let duration_minutes = ((completed_at.as_millisecond() - started_at.as_millisecond()) / 60_000).max(1) as i32;
    let calories = payload.calories_burned.unwrap_or((duration_minutes as f64) * 6.0);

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
                    "This idempotency key was already used with a different request.",
                    request_id,
                );
            }
            Ok(IdempotencyOutcome::Fresh) => {}
            Err(err) => return api::db_error(err, request_id),
        }
    }

    let session_id = Uuid::new_v4().to_string();
    let session = conn
        .query(
            "INSERT INTO workout_sessions (id, uid, plan_id, started_at, completed_at, duration_minutes, calories_burned, notes)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(session_id.clone())
        .bind(uid.clone())
        .bind(payload.plan_id.trim().to_string())
        .bind(started_at)
        .bind(completed_at)
        .bind(duration_minutes)
        .bind(calories)
        .bind(payload.notes.clone())
        .statement()
        .await;
    if let Err(err) = session {
        return api::db_error(err, request_id);
    }

    let activity = conn
        .query(
            "INSERT INTO activities (id, uid, kind, title, started_at, duration_minutes, calories, average_heart_rate, source)
             VALUES ($1, $2, 'workout', $3, $4, $5, $6, NULL, 'workout_session')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(uid.clone())
        .bind(format!("Workout {}", payload.plan_id.trim()))
        .bind(started_at)
        .bind(duration_minutes)
        .bind(calories)
        .statement()
        .await;
    if let Err(err) = activity {
        return api::db_error(err, request_id);
    }

    let response_body = json!({ "status": "ok", "id": session_id });
    let response_text = api::body_of(&response_body);

    if let Some(key) = idempotency_key.as_deref()
        && let Err(err) = idempotency::store(&conn, &uid, key, &hash, &response_text).await
    {
        return api::db_error(err, request_id);
    }

    api::ok(response_body)
}
