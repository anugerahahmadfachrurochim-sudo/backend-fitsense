use app::http::db::default_connection;
use laravel::testing::prelude::*;
use serde_json::json;

fn authenticated_app() -> Application {
    app::testing::configure()
        .with_env("AUTH_SKIP_VERIFICATION", "true")
        .create()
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

#[laravel::test(app = authenticated_app)]
async fn a_missing_profile_is_a_json_404(app: Application) {
    app.get("/api/v1/users/me")
        .token("no-profile-user")
        .header("accept-language", "en")
        .await
        .assert_not_found()
        .assert_json_path("error.code", "NOT_FOUND")
        .assert_json_path("error.message", "User not found.");
}

#[laravel::test(app = authenticated_app)]
async fn the_profile_endpoint_returns_camel_case_user_fields(app: Application) -> laravel::Result<()> {
    insert_user("profile-read-user").await?;

    app.get("/api/v1/users/me")
        .token("profile-read-user")
        .await
        .assert_ok()
        .assert_json_path("uid", "profile-read-user")
        .assert_json_path("email", "profile-read-user@example.com")
        .assert_json_path("emailVerified", false)
        .assert_json_path("locale", "id")
        .assert_json_path("units", "metric")
        .assert_json_path("profileCompletion", 0);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn updating_the_profile_persists_canonical_fields(app: Application) -> laravel::Result<()> {
    insert_user("profile-write-user").await?;

    let response = app
        .put("/api/v1/users/me")
        .token("profile-write-user")
        .json(json!({
            "firstName": "Anugerah",
            "middleName": "Ahmad",
            "lastName": "Fachrurrochim",
            "username": "anugerah",
            "birthPlace": "Jakarta",
            "birthDate": "2000-01-01",
            "gender": "male",
            "heightCm": 170,
            "weightKg": 65,
            "activityLevel": "moderate",
            "goal": "maintain",
            "locale": "id",
            "units": "metric",
            "bio": "Active lifestyle",
            "avatarUrl": "data:image/png;base64,aGVsbG8=",
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("fullName", "Anugerah Ahmad Fachrurrochim")
        .assert_json_path("profileCompletion", 100)
        .assert_json_path("birthDate", "2000-01-01")
        .assert_json_path("avatarUrl", "data:image/png;base64,aGVsbG8=");

    app.get("/api/v1/users/me")
        .token("profile-write-user")
        .await
        .assert_ok()
        .assert_json_path("firstName", "Anugerah")
        .assert_json_path("goal", "maintain")
        .assert_json_path("avatarUrl", "data:image/png;base64,aGVsbG8=");
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn profile_updates_replay_by_idempotency_key(app: Application) -> laravel::Result<()> {
    insert_user("profile-idempotency-user").await?;

    let payload = json!({
        "firstName": "Fit",
        "lastName": "Sense",
        "heightCm": 170,
        "weightKg": 65,
    });

    let first = app
        .put("/api/v1/users/me")
        .token("profile-idempotency-user")
        .header("idempotency-key", "profile-1")
        .json(payload.clone())
        .await;
    first.assert_ok();

    let replay = app
        .put("/api/v1/users/me")
        .token("profile-idempotency-user")
        .header("idempotency-key", "profile-1")
        .json(payload)
        .await;
    replay.assert_ok();
    assert_eq!(replay.json(), first.json());
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn home_aggregates_recorded_activity(app: Application) -> laravel::Result<()> {
    insert_user("home-user").await?;

    app.post("/api/v1/activity")
        .token("home-user")
        .json(json!({
            "kind": "walking",
            "title": "Morning walk",
            "durationMinutes": 30,
            "calories": 150.0,
        }))
        .await
        .assert_ok();

    app.get("/api/v1/home")
        .token("home-user")
        .await
        .assert_ok()
        .assert_json_path("activeMinutes", 30)
        .assert_json_path("caloriesBurned", 150.0);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn progress_weeks_expand_the_daily_series(app: Application) -> laravel::Result<()> {
    insert_user("progress-user").await?;

    let response = app
        .get("/api/v1/progress/overview?weeks=2")
        .token("progress-user")
        .await;
    response.assert_ok();
    assert_eq!(response.json()["days"].as_array().map(Vec::len), Some(14));
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn insights_are_generated_from_recent_activity(app: Application) -> laravel::Result<()> {
    insert_user("insights-user").await?;

    app.post("/api/v1/activity")
        .token("insights-user")
        .json(json!({
            "kind": "running",
            "title": "Short run",
            "durationMinutes": 20,
        }))
        .await
        .assert_ok();

    let indonesian = app
        .get("/api/v1/insights")
        .token("insights-user")
        .header("accept-language", "id-ID")
        .await
        .assert_ok()
        .json();
    let english = app
        .get("/api/v1/insights")
        .token("insights-user")
        .header("accept-language", "en-US")
        .await
        .assert_ok()
        .json();

    let id_items = indonesian["items"].as_array().expect("items array");
    let en_items = english["items"].as_array().expect("items array");
    assert!(!id_items.is_empty());
    assert!(!en_items.is_empty());
    assert!(id_items.iter().all(|item| item["modelVersion"] == "rules-v1"));
    assert!(en_items.iter().all(|item| item["modelVersion"] == "rules-v1"));

    let id_activity = id_items
        .iter()
        .find(|item| item["category"] == "activity")
        .expect("indonesian activity insight");
    let en_activity = en_items
        .iter()
        .find(|item| item["category"] == "activity")
        .expect("english activity insight");
    assert_eq!(id_activity["title"], "Tingkatkan aktivitas mingguan");
    assert_eq!(en_activity["title"], "Increase weekly activity");
    assert_ne!(id_activity["summary"], en_activity["summary"]);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn health_measurements_support_metric_and_limit_filters(app: Application) -> laravel::Result<()> {
    insert_user("health-filter-user").await?;

    app.post("/api/v1/health/measurements")
        .token("health-filter-user")
        .json(json!({
            "measuredAt": "2026-12-11T08:00:00Z",
            "heartRate": 78,
            "weightKg": 65.0,
        }))
        .await
        .assert_ok();

    let response = app
        .get("/api/v1/health/measurements?metric=heart_rate&limit=1")
        .token("health-filter-user")
        .await;
    response.assert_ok();
    let body = response.json();
    let items = body["items"].as_array().expect("items array");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["metric"], "heart_rate");
    Ok(())
}
