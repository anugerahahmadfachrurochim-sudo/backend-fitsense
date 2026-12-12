use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, parse_timestamp};
use crate::http::idempotency::{self, IdempotencyOutcome};
use crate::localization::Locale;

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

/// Demo plans used only when the database has no workout catalog yet.
fn default_plans(locale: Locale) -> Vec<serde_json::Value> {
    let t = |id: &'static str, en: &'static str| match locale {
        Locale::Id => id,
        Locale::En => en,
    };
    vec![
        json!({
            "id": "plan-beginner-full-body",
            "title": t("Latihan Seluruh Tubuh Pemula", "Full Body Beginner"),
            "description": t(
                "Latihan seluruh tubuh untuk pemula.",
                "Full-body training for beginners."
            ),
            "durationMinutes": 25,
            "level": "beginner",
            "isFeatured": true,
            "exercises": [
                {
                    "id": "ex-squat",
                    "name": t("Squat Berat Badan", "Bodyweight Squat"),
                    "instructions": t(
                        "3 set squat dengan postur tegak.",
                        "3 sets of squats with an upright posture."
                    ),
                    "sets": 3,
                    "repetitions": 12,
                    "restSeconds": 60
                },
                {
                    "id": "ex-pushup",
                    "name": "Push Up",
                    "instructions": t(
                        "3 set push up, lutut boleh menyentuh lantai.",
                        "3 sets of push-ups; knees may touch the floor."
                    ),
                    "sets": 3,
                    "repetitions": 10,
                    "restSeconds": 60
                },
                {
                    "id": "ex-plank",
                    "name": "Plank",
                    "instructions": t("Tahan posisi plank.", "Hold the plank position."),
                    "sets": 3,
                    "repetitions": 1,
                    "durationSeconds": 30,
                    "restSeconds": 45
                }
            ]
        }),
        json!({
            "id": "plan-cardio-light",
            "title": t("Kardio Ringan", "Light Cardio"),
            "description": t(
                "Kardio ringan untuk kebugaran harian.",
                "Light cardio for everyday fitness."
            ),
            "durationMinutes": 20,
            "level": "beginner",
            "isFeatured": false,
            "exercises": [
                {
                    "id": "ex-jog",
                    "name": t("Jogging di Tempat", "Jogging in Place"),
                    "instructions": t(
                        "Jogging ringan dengan ritme stabil.",
                        "Light jogging at a steady rhythm."
                    ),
                    "sets": 1,
                    "repetitions": 1,
                    "durationSeconds": 600,
                    "restSeconds": 60
                },
                {
                    "id": "ex-jack",
                    "name": "Jumping Jack",
                    "instructions": t(
                        "Lakukan jumping jack dengan ritme nyaman.",
                        "Do jumping jacks at a comfortable rhythm."
                    ),
                    "sets": 3,
                    "repetitions": 20,
                    "restSeconds": 45
                }
            ]
        }),
    ]
}

fn localized(locale: Locale, indonesian: String, english: Option<String>) -> String {
    match locale {
        Locale::En => english.filter(|value| !value.is_empty()).unwrap_or(indonesian),
        Locale::Id => indonesian,
    }
}

pub async fn overview(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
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
        .query("SELECT id, title, title_en, description, description_en, duration_minutes, level, is_featured FROM workout_plans ORDER BY is_featured DESC, title ASC LIMIT 50")
        .select()
        .await
        .unwrap_or_default();

    let mut plans: Vec<serde_json::Value> = Vec::new();
    for plan in plan_rows {
        let plan_id: String = plan.try_get("id").unwrap_or_default();
        let exercise_rows = conn
            .query("SELECT id, name, name_en, instructions, instructions_en, sets, repetitions, duration_seconds, rest_seconds FROM workout_exercises WHERE plan_id = $1 ORDER BY sort_order ASC, id ASC")
            .bind(plan_id.clone())
            .select()
            .await
            .unwrap_or_default();
        let exercises: Vec<serde_json::Value> = exercise_rows
            .iter()
            .map(|exercise| {
                json!({
                    "id": exercise.try_get::<String>("id").unwrap_or_default(),
                    "name": localized(
                        locale,
                        exercise.try_get::<String>("name").unwrap_or_default(),
                        exercise.try_get::<String>("name_en").ok(),
                    ),
                    "instructions": localized(
                        locale,
                        exercise.try_get::<String>("instructions").unwrap_or_default(),
                        exercise.try_get::<String>("instructions_en").ok(),
                    ),
                    "sets": exercise.try_get::<i32>("sets").unwrap_or(0),
                    "repetitions": exercise.try_get::<i32>("repetitions").unwrap_or(0),
                    "durationSeconds": exercise.try_get::<i32>("duration_seconds").ok(),
                    "restSeconds": exercise.try_get::<i32>("rest_seconds").unwrap_or(60),
                })
            })
            .collect();
        plans.push(json!({
            "id": plan_id,
            "title": localized(
                locale,
                plan.try_get::<String>("title").unwrap_or_default(),
                plan.try_get::<String>("title_en").ok(),
            ),
            "description": localized(
                locale,
                plan.try_get::<String>("description").unwrap_or_default(),
                plan.try_get::<String>("description_en").ok(),
            ),
            "durationMinutes": plan.try_get::<i32>("duration_minutes").unwrap_or(0),
            "level": plan.try_get::<String>("level").unwrap_or_else(|_| "beginner".to_string()),
            "isFeatured": plan.try_get::<bool>("is_featured").unwrap_or(false),
            "exercises": exercises,
        }));
    }
    if plans.is_empty() {
        plans = default_plans(locale);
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
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: SessionPayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if payload.plan_id.trim().is_empty() {
        return api::validation_error("planId", locale.message("validation_plan_required"), request_id);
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
            locale.message("validation_completion_after_start"),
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
                    locale.message("idempotency_key_reused"),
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

    let plan_title = conn
        .query("SELECT title, title_en FROM workout_plans WHERE id = $1")
        .bind(payload.plan_id.trim().to_string())
        .select_one()
        .await
        .ok()
        .flatten()
        .map(|row| {
            localized(
                locale,
                row.try_get::<String>("title").unwrap_or_default(),
                row.try_get::<String>("title_en").ok(),
            )
        })
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| payload.plan_id.trim().to_string());
    let activity_title = match locale {
        Locale::Id => format!("Latihan {plan_title}"),
        Locale::En => format!("Workout {plan_title}"),
    };

    let activity = conn
        .query(
            "INSERT INTO activities (id, uid, kind, title, started_at, duration_minutes, calories, average_heart_rate, source)
             VALUES ($1, $2, 'workout', $3, $4, $5, $6, NULL, 'workout_session')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(uid.clone())
        .bind(activity_title)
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
