use app::http::db::default_connection;
use laravel::testing::prelude::*;
use serde_json::json;

fn authenticated_app() -> Application {
    app::testing::configure()
        .with_env("AUTH_SKIP_VERIFICATION", "true")
        .create()
}

#[laravel::test]
async fn health_probe_identifies_the_fitsense_service(app: Application) {
    app.get("/api/health").await.assert_ok().assert_json(json!({
        "status": "ok",
        "service": "fitsense-backend",
        "version": "0.1.0",
    }));
}

#[laravel::test(app = authenticated_app)]
async fn profile_rejects_height_outside_the_mobile_contract(app: Application) {
    app.put("/api/v1/users/me")
        .token("profile-validation-user")
        .json(json!({
            "firstName": "Fit",
            "lastName": "Sense",
            "heightCm": 70,
            "weightKg": 65,
            "birthDate": "2000-01-01",
        }))
        .await
        .assert_status(422)
        .assert_json_path("error.code", "VALIDATION_ERROR")
        .assert_json_path("error.field", "heightCm");
}

#[laravel::test(app = authenticated_app)]
async fn profile_rejects_a_future_birth_date(app: Application) {
    app.put("/api/v1/users/me")
        .token("profile-future-user")
        .json(json!({
            "firstName": "Fit",
            "lastName": "Sense",
            "heightCm": 170,
            "weightKg": 65,
            "birthDate": "2999-01-01",
        }))
        .await
        .assert_status(422)
        .assert_json_path("error.code", "VALIDATION_ERROR")
        .assert_json_path("error.field", "birthDate");
}

#[laravel::test(app = authenticated_app)]
async fn health_measurements_accept_the_mobile_compatibility_payload(app: Application) -> laravel::Result<()> {
    insert_user("health-compatibility-user").await?;

    app.post("/api/v1/health/measurements")
        .token("health-compatibility-user")
        .json(json!({
            "measuredAt": "2026-12-11T08:00:00Z",
            "heartRate": 78,
            "restingHeartRate": 70,
            "weightKg": 65.0,
            "sleepMinutes": 420,
            "source": "manual",
        }))
        .await
        .assert_ok()
        .assert_json_path("alerts", json!([]));

    app.assert_database_count("health_measurements", 4).await;
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn activity_overview_applies_from_and_to_filters(app: Application) -> laravel::Result<()> {
    insert_user("activity-filter-user").await?;

    for (key, title, started_at) in [
        ("activity-filter-1", "Old walk", "2026-12-01T08:00:00Z"),
        ("activity-filter-2", "Recent walk", "2026-12-11T08:00:00Z"),
    ] {
        app.post("/api/v1/activity")
            .token("activity-filter-user")
            .header("idempotency-key", key)
            .json(json!({
                "kind": "walking",
                "title": title,
                "startedAt": started_at,
                "durationMinutes": 30,
            }))
            .await
            .assert_ok();
    }

    let response = app
        .get("/api/v1/activity/overview?from=2026-12-10T00:00:00Z&to=2026-12-12T00:00:00Z")
        .token("activity-filter-user")
        .await;
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["activities"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["activities"][0]["title"], "Recent walk");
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
