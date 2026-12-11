use app::http::db::default_connection;
use app::http::idempotency::request_hash;
use laravel::testing::prelude::*;
use serde_json::json;

fn authenticated_app() -> Application {
    app::testing::configure()
        .with_env("AUTH_SKIP_VERIFICATION", "true")
        .create()
}

#[test]
fn request_hash_is_stable_and_changes_with_payload() {
    let first = request_hash(&json!({
        "title": "Morning walk",
        "durationMinutes": 30,
    }));
    let same = request_hash(&json!({
        "title": "Morning walk",
        "durationMinutes": 30,
    }));
    let changed = request_hash(&json!({
        "title": "Evening walk",
        "durationMinutes": 30,
    }));

    assert_eq!(first, same);
    assert_ne!(first, changed);
    assert_eq!(first.len(), 64);
}

#[test]
fn request_hash_ignores_json_object_key_order() {
    let first = request_hash(&json!({
        "title": "Morning walk",
        "durationMinutes": 30,
    }));
    let reordered = request_hash(&json!({
        "durationMinutes": 30,
        "title": "Morning walk",
    }));

    assert_eq!(first, reordered);
}

#[laravel::test(app = authenticated_app)]
async fn repeated_activity_requests_with_one_key_create_one_row(app: Application) -> laravel::Result<()> {
    insert_user("user-idempotency").await?;

    let payload = json!({
        "kind": "walking",
        "title": "Morning walk",
        "durationMinutes": 30,
        "calories": 150.0,
    });

    app.post("/api/v1/activity")
        .token("user-idempotency")
        .header("idempotency-key", "activity-1")
        .json(payload.clone())
        .await
        .assert_ok();

    app.post("/api/v1/activity")
        .token("user-idempotency")
        .header("idempotency-key", "activity-1")
        .json(payload)
        .await
        .assert_ok();

    app.assert_database_count("activities", 1).await;
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn replaying_an_activity_request_returns_the_original_response(app: Application) -> laravel::Result<()> {
    insert_user("user-activity-replay").await?;
    let payload = json!({
        "kind": "walking",
        "title": "Morning walk",
        "durationMinutes": 30,
        "calories": 150.0,
    });

    let first = app
        .post("/api/v1/activity")
        .token("user-activity-replay")
        .header("idempotency-key", "activity-replay")
        .json(payload.clone())
        .await;
    first.assert_ok();
    let first_body = first.json();

    let replay = app
        .post("/api/v1/activity")
        .token("user-activity-replay")
        .header("idempotency-key", "activity-replay")
        .json(payload)
        .await;
    replay.assert_ok();
    assert_eq!(replay.json(), first_body);

    app.assert_database_count("activities", 1).await;
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn reusing_an_activity_key_for_a_different_request_is_rejected(app: Application) -> laravel::Result<()> {
    insert_user("user-activity-reused").await?;

    app.post("/api/v1/activity")
        .token("user-activity-reused")
        .header("idempotency-key", "activity-reused")
        .json(json!({
            "kind": "walking",
            "title": "Morning walk",
            "durationMinutes": 30,
            "calories": 150.0,
        }))
        .await
        .assert_ok();

    app.post("/api/v1/activity")
        .token("user-activity-reused")
        .header("idempotency-key", "activity-reused")
        .json(json!({
            "kind": "cycling",
            "title": "Evening ride",
            "durationMinutes": 45,
            "calories": 300.0,
        }))
        .await
        .assert_status(409)
        .assert_json(json!({
            "error": {
                "code": "IDEMPOTENCY_KEY_REUSED",
            },
        }));

    app.assert_database_count("activities", 1).await;
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn repeated_measurement_requests_with_one_key_create_one_measurement_and_alert(
    app: Application,
) -> laravel::Result<()> {
    insert_user("user-health-idempotency").await?;
    let payload = json!({
        "metric": "heart_rate",
        "value": 72.0,
        "unit": "bpm",
        "source": "manual",
        "recordedAt": "2026-12-11T08:00:00Z",
    });

    app.post("/api/v1/health/measurements")
        .token("user-health-idempotency")
        .header("idempotency-key", "measurement-1")
        .json(payload.clone())
        .await
        .assert_ok();

    app.post("/api/v1/health/measurements")
        .token("user-health-idempotency")
        .header("idempotency-key", "measurement-1")
        .json(payload)
        .await
        .assert_ok();

    app.assert_database_count("health_measurements", 1).await;
    app.assert_database_count("health_alerts", 1).await;
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn repeated_workout_requests_with_one_key_create_one_session_and_activity(
    app: Application,
) -> laravel::Result<()> {
    insert_user("user-workout-idempotency").await?;
    let payload = json!({
        "planId": "plan-beginner-full-body",
        "startedAt": "2026-12-11T08:00:00Z",
        "completedAt": "2026-12-11T08:30:00Z",
        "caloriesBurned": 180.0,
        "notes": "Completed",
    });

    app.post("/api/v1/workouts/sessions")
        .token("user-workout-idempotency")
        .header("idempotency-key", "workout-1")
        .json(payload.clone())
        .await
        .assert_ok();

    app.post("/api/v1/workouts/sessions")
        .token("user-workout-idempotency")
        .header("idempotency-key", "workout-1")
        .json(payload)
        .await
        .assert_ok();

    app.assert_database_count("workout_sessions", 1).await;
    app.assert_database_count("activities", 1).await;
    Ok(())
}

async fn insert_user(uid: &str) -> laravel::Result<()> {
    let conn = default_connection().await?;
    conn.query("INSERT INTO users (uid, email) VALUES ($1, $2)")
        .bind(uid.to_string())
        .bind(format!("{uid}@example.com"))
        .statement()
        .await?;
    Ok(())
}
