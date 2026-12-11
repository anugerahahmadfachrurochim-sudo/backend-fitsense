use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp};

#[laravel::input]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GoalsInput {
    pub daily_calorie_target: Option<i32>,
    pub daily_active_minutes: Option<i32>,
    pub daily_step_target: Option<i32>,
    pub weekly_workout_target: Option<i32>,
    pub target_weight_kg: Option<f64>,
}

fn defaults() -> serde_json::Value {
    serde_json::json!({
        "dailyCalorieTarget": 2000,
        "dailyActiveMinutes": 30,
        "dailyStepTarget": 8000,
        "weeklyWorkoutTarget": 3,
        "targetWeightKg": null,
        "updatedAt": null,
    })
}

pub async fn show(request: Request) -> Response {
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

    let row = conn
        .query("SELECT daily_calorie_target, daily_active_minutes, daily_step_target, weekly_workout_target, target_weight_kg, updated_at FROM user_goals WHERE uid = $1 LIMIT 1")
        .bind(uid)
        .select_one()
        .await
        .ok()
        .flatten();

    match row {
        Some(row) => {
            let updated_at: Option<Timestamp> = row.try_get("updated_at").ok();
            api::ok(serde_json::json!({
                "dailyCalorieTarget": row.try_get::<i32>("daily_calorie_target").unwrap_or(2000),
                "dailyActiveMinutes": row.try_get::<i32>("daily_active_minutes").unwrap_or(30),
                "dailyStepTarget": row.try_get::<i32>("daily_step_target").unwrap_or(8000),
                "weeklyWorkoutTarget": row.try_get::<i32>("weekly_workout_target").unwrap_or(3),
                "targetWeightKg": row.try_get::<f64>("target_weight_kg").ok(),
                "updatedAt": updated_at.as_ref().map(format_timestamp),
            }))
        }
        None => api::ok(defaults()),
    }
}

pub async fn update(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: GoalsInput = match request.json() {
        Ok(payload) => payload,
        Err(_) => return api::validation_error("body", "Invalid JSON body.", request_id),
    };

    if let Some(value) = payload.daily_calorie_target
        && !(800..=6000).contains(&value)
    {
        return api::validation_error(
            "dailyCalorieTarget",
            "Calorie target must be between 800 and 6000.",
            request_id,
        );
    }
    if let Some(value) = payload.daily_active_minutes
        && !(0..=600).contains(&value)
    {
        return api::validation_error(
            "dailyActiveMinutes",
            "Active minutes must be between 0 and 600.",
            request_id,
        );
    }
    if let Some(value) = payload.daily_step_target
        && !(0..=100_000).contains(&value)
    {
        return api::validation_error(
            "dailyStepTarget",
            "Step target must be between 0 and 100000.",
            request_id,
        );
    }
    if let Some(value) = payload.weekly_workout_target
        && !(0..=21).contains(&value)
    {
        return api::validation_error(
            "weeklyWorkoutTarget",
            "Workout target must be between 0 and 21.",
            request_id,
        );
    }
    if let Some(value) = payload.target_weight_kg
        && !(20.0..=300.0).contains(&value)
    {
        return api::validation_error(
            "targetWeightKg",
            "Target weight must be between 20 and 300 kg.",
            request_id,
        );
    }

    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let row = conn
        .query(
            "INSERT INTO user_goals (uid, daily_calorie_target, daily_active_minutes, daily_step_target, weekly_workout_target, target_weight_kg)
             VALUES ($1, COALESCE($2, 2000), COALESCE($3, 30), COALESCE($4, 8000), COALESCE($5, 3), $6)
             ON CONFLICT (uid) DO UPDATE SET
                daily_calorie_target = COALESCE(EXCLUDED.daily_calorie_target, user_goals.daily_calorie_target),
                daily_active_minutes = COALESCE(EXCLUDED.daily_active_minutes, user_goals.daily_active_minutes),
                daily_step_target = COALESCE(EXCLUDED.daily_step_target, user_goals.daily_step_target),
                weekly_workout_target = COALESCE(EXCLUDED.weekly_workout_target, user_goals.weekly_workout_target),
                target_weight_kg = COALESCE(EXCLUDED.target_weight_kg, user_goals.target_weight_kg),
                updated_at = NOW()
             RETURNING daily_calorie_target, daily_active_minutes, daily_step_target, weekly_workout_target, target_weight_kg, updated_at",
        )
        .bind(uid)
        .bind(payload.daily_calorie_target)
        .bind(payload.daily_active_minutes)
        .bind(payload.daily_step_target)
        .bind(payload.weekly_workout_target)
        .bind(payload.target_weight_kg)
        .select_one()
        .await;

    match row {
        Ok(Some(row)) => {
            let updated_at: Option<Timestamp> = row.try_get("updated_at").ok();
            api::ok(json_goals(&row, updated_at))
        }
        Ok(None) => api::server_error("goals upsert returned no row", request_id),
        Err(err) => api::db_error(err, request_id),
    }
}

fn json_goals(row: &laravel::db::Row, updated_at: Option<Timestamp>) -> serde_json::Value {
    serde_json::json!({
        "dailyCalorieTarget": row.try_get::<i32>("daily_calorie_target").unwrap_or(2000),
        "dailyActiveMinutes": row.try_get::<i32>("daily_active_minutes").unwrap_or(30),
        "dailyStepTarget": row.try_get::<i32>("daily_step_target").unwrap_or(8000),
        "weeklyWorkoutTarget": row.try_get::<i32>("weekly_workout_target").unwrap_or(3),
        "targetWeightKg": row.try_get::<f64>("target_weight_kg").ok(),
        "updatedAt": updated_at.as_ref().map(format_timestamp),
    })
}
