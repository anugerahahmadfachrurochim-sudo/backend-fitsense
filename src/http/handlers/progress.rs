use laravel::prelude::*;
use laravel::time::{Span, civil::Date};
use serde_json::json;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::default_connection;
use crate::http::query::query_param;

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

    let weeks = query_param(&request, "weeks")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(1)
        .clamp(1, 12);
    let span_days = weeks * 7;

    let now = laravel::now();
    let from = now - Span::new().hours(span_days * 24);

    let rows = conn
        .query(
            "SELECT started_at::date AS day,
                    COALESCE(SUM(duration_minutes),0)::int AS active_minutes,
                    COALESCE(SUM(calories),0)::float8 AS calories_burned
             FROM activities
             WHERE uid = $1 AND started_at >= $2
             GROUP BY started_at::date
             ORDER BY day ASC",
        )
        .bind(uid.clone())
        .bind(from.clone())
        .select()
        .await
        .unwrap_or_default();

    let today = laravel::time::today();
    let mut days = Vec::new();
    for offset in (0..span_days).rev() {
        let day = today.checked_sub(Span::new().days(offset)).unwrap_or(today);
        let mut active_minutes = 0i32;
        let mut calories_burned = 0.0f64;
        for row in &rows {
            let row_day: Date = match row.try_get("day") {
                Ok(value) => value,
                Err(_) => continue,
            };
            if row_day == day {
                active_minutes = row.try_get("active_minutes").unwrap_or(0);
                calories_burned = row.try_get("calories_burned").unwrap_or(0.0);
                break;
            }
        }
        let goal_percent = ((active_minutes as f64 / 30.0) * 100.0).min(100.0).round() as i32;
        days.push(json!({
            "date": day.to_string(),
            "activeMinutes": active_minutes,
            "caloriesBurned": calories_burned,
            "goalPercent": goal_percent,
        }));
    }

    let completed_workouts: i32 = conn
        .query("SELECT COUNT(*)::int AS c FROM workout_sessions WHERE uid = $1 AND completed_at >= $2")
        .bind(uid.clone())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("c").ok())
        .unwrap_or(0);

    let totals = conn
        .query("SELECT COALESCE(SUM(calories),0)::float8 AS cal, COUNT(DISTINCT started_at::date)::int AS active_days FROM activities WHERE uid = $1 AND started_at >= $2")
        .bind(uid)
        .bind(from)
        .select_one()
        .await
        .ok()
        .flatten();
    let calories_burned: f64 = totals.as_ref().and_then(|row| row.try_get("cal").ok()).unwrap_or(0.0);
    let active_days: i32 = totals
        .as_ref()
        .and_then(|row| row.try_get("active_days").ok())
        .unwrap_or(0);
    let consistency_percent = ((active_days as f64 / span_days as f64) * 100.0).round() as i32;

    api::ok(json!({
        "consistencyPercent": consistency_percent,
        "completedWorkouts": completed_workouts,
        "caloriesBurned": calories_burned,
        "activeDays": active_days,
        "days": days,
    }))
}
