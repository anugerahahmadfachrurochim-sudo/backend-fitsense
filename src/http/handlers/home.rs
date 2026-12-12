use laravel::prelude::*;
use laravel::time::Span;
use serde_json::json;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::default_connection;
use crate::localization::Locale;

pub async fn show(request: Request) -> Response {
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

    let now = laravel::now();
    let from = now.clone() - Span::new().hours(7 * 24);

    let activity_row = conn
        .query("SELECT COALESCE(SUM(duration_minutes),0)::int AS minutes, COALESCE(SUM(calories),0)::float8 AS calories FROM activities WHERE uid = $1 AND started_at >= $2")
        .bind(uid.clone())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten();

    let workout_row = conn
        .query("SELECT COUNT(*)::int AS completed FROM workout_sessions WHERE uid = $1 AND completed_at >= $2")
        .bind(uid.clone())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten();

    let hr_row = conn
        .query("SELECT COALESCE(AVG(value),0)::float8 AS avg_hr FROM health_measurements WHERE uid = $1 AND metric = 'heart_rate' AND recorded_at >= $2")
        .bind(uid.clone())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten();

    let active_days_row = conn
        .query(
            "SELECT COUNT(DISTINCT started_at::date)::int AS days FROM activities WHERE uid = $1 AND started_at >= $2",
        )
        .bind(uid.clone())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten();

    let active_minutes: i32 = activity_row
        .as_ref()
        .and_then(|row| row.try_get("minutes").ok())
        .unwrap_or(0);
    let calories_burned: f64 = activity_row
        .as_ref()
        .and_then(|row| row.try_get("calories").ok())
        .unwrap_or(0.0);
    let completed_workouts: i32 = workout_row
        .as_ref()
        .and_then(|row| row.try_get("completed").ok())
        .unwrap_or(0);
    let average_heart_rate: i32 = hr_row
        .as_ref()
        .and_then(|row| row.try_get::<f64>("avg_hr").ok())
        .unwrap_or(0.0)
        .round() as i32;
    let active_days: i32 = active_days_row
        .as_ref()
        .and_then(|row| row.try_get("days").ok())
        .unwrap_or(0);
    let consistency_percent = ((active_days as f64 / 7.0) * 100.0).round() as i32;

    crate::http::handlers::insights::ensure_rules(&conn, &uid, locale).await;

    let insight_rows = conn
        .query("SELECT id, category, priority, title, summary, evidence, recommended_actions, disclaimer, model_version FROM insights WHERE uid = $1 AND locale = $2 ORDER BY generated_at DESC LIMIT 3")
        .bind(uid)
        .bind(locale.code().to_string())
        .select()
        .await
        .unwrap_or_default();

    let insights: Vec<serde_json::Value> = insight_rows
        .iter()
        .map(|row| {
            let evidence: serde_json::Value = row.try_get("evidence").unwrap_or_else(|_| json!([]));
            let actions: serde_json::Value = row.try_get("recommended_actions").unwrap_or_else(|_| json!([]));
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "category": row.try_get::<String>("category").unwrap_or_else(|_| "consistency".to_string()),
                "priority": row.try_get::<String>("priority").unwrap_or_else(|_| "normal".to_string()),
                "title": row.try_get::<String>("title").unwrap_or_default(),
                "summary": row.try_get::<String>("summary").unwrap_or_default(),
                "evidence": evidence,
                "recommendedActions": actions,
                "disclaimer": row.try_get::<String>("disclaimer").unwrap_or_default(),
                "modelVersion": row.try_get::<String>("model_version").unwrap_or_else(|_| "rules-v1".to_string()),
            })
        })
        .collect();

    api::ok(json!({
        "date": now.to_string(),
        "activeMinutes": active_minutes,
        "caloriesBurned": calories_burned,
        "completedWorkouts": completed_workouts,
        "activeDays": active_days,
        "averageHeartRate": average_heart_rate,
        "consistencyPercent": consistency_percent,
        "insights": insights,
    }))
}
