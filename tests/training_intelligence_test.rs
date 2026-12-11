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
async fn goals_default_then_persist_updates(app: Application) -> laravel::Result<()> {
    insert_user("goals-user").await?;

    app.get("/api/v1/goals")
        .token("goals-user")
        .await
        .assert_ok()
        .assert_json_path("dailyCalorieTarget", 2000);

    app.put("/api/v1/goals")
        .token("goals-user")
        .json(json!({
            "dailyCalorieTarget": 2200,
            "dailyActiveMinutes": 45,
            "weeklyWorkoutTarget": 4,
        }))
        .await
        .assert_ok()
        .assert_json_path("dailyCalorieTarget", 2200);

    app.get("/api/v1/goals")
        .token("goals-user")
        .await
        .assert_ok()
        .assert_json_path("dailyActiveMinutes", 45)
        .assert_json_path("weeklyWorkoutTarget", 4);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn goals_reject_out_of_range_values(app: Application) -> laravel::Result<()> {
    insert_user("goals-invalid-user").await?;

    app.put("/api/v1/goals")
        .token("goals-invalid-user")
        .json(json!({ "dailyCalorieTarget": 100 }))
        .await
        .assert_status(422)
        .assert_json_path("error.code", "VALIDATION_ERROR")
        .assert_json_path("error.field", "dailyCalorieTarget");
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn nutrition_entries_are_summed_per_day(app: Application) -> laravel::Result<()> {
    insert_user("nutrition-user").await?;

    app.post("/api/v1/nutrition")
        .token("nutrition-user")
        .json(json!({
            "mealType": "breakfast",
            "name": "Oatmeal",
            "calories": 350,
            "proteinG": 12,
            "carbsG": 55,
            "fatG": 8,
            "consumedAt": "2026-12-11T07:00:00Z",
        }))
        .await
        .assert_ok()
        .assert_json_path("name", "Oatmeal");

    app.post("/api/v1/nutrition")
        .token("nutrition-user")
        .json(json!({
            "mealType": "lunch",
            "name": "Chicken rice",
            "calories": 650,
            "proteinG": 40,
            "consumedAt": "2026-12-11T12:00:00Z",
        }))
        .await
        .assert_ok();

    app.get("/api/v1/nutrition?date=2026-12-11")
        .token("nutrition-user")
        .await
        .assert_ok()
        .assert_json_path("totals.calories", 1000.0)
        .assert_json_path("totals.proteinG", 52.0);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn body_metrics_round_trip(app: Application) -> laravel::Result<()> {
    insert_user("body-user").await?;

    app.post("/api/v1/body-metrics")
        .token("body-user")
        .json(json!({
            "weightKg": 68.5,
            "bodyFatPercent": 18.2,
            "muscleMassKg": 30.1,
            "waistCm": 80,
        }))
        .await
        .assert_ok()
        .assert_json_path("weightKg", 68.5);

    app.get("/api/v1/body-metrics")
        .token("body-user")
        .await
        .assert_ok()
        .assert_json_path("items.0.bodyFatPercent", 18.2);
    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn strava_reports_unconfigured_without_credentials(app: Application) -> laravel::Result<()> {
    insert_user("strava-user").await?;

    app.get("/api/v1/integrations/strava")
        .token("strava-user")
        .await
        .assert_ok()
        .assert_json_path("configured", false)
        .assert_json_path("connected", false);

    app.get("/api/v1/integrations/strava/authorize-url")
        .token("strava-user")
        .await
        .assert_status(503)
        .assert_json_path("error.code", "INTEGRATION_NOT_CONFIGURED");
    Ok(())
}

fn strava_configured_app() -> Application {
    app::testing::configure()
        .with_env("AUTH_SKIP_VERIFICATION", "true")
        .with_env("STRAVA_CLIENT_ID", "12345")
        .create()
}

#[laravel::test(app = strava_configured_app)]
async fn strava_authorize_url_contains_the_client_id_when_configured(app: Application) {
    let response = app
        .get("/api/v1/integrations/strava/authorize-url")
        .token("strava-configured-user")
        .await;
    response.assert_ok();
    let url = response.json()["url"].as_str().unwrap_or_default().to_string();
    assert!(url.contains("client_id=12345"), "{url}");
    assert!(url.contains("strava.com/oauth/authorize"), "{url}");
}

#[laravel::test(app = authenticated_app)]
async fn strava_disconnect_removes_the_integration(app: Application) -> laravel::Result<()> {
    insert_user("strava-disconnect-user").await?;
    let conn = default_connection().await?;
    conn.query("INSERT INTO integrations (id, uid, provider, access_token) VALUES ($1, $2, 'strava', 'token')")
        .bind("integration-1".to_string())
        .bind("strava-disconnect-user".to_string())
        .statement()
        .await?;

    app.delete("/api/v1/integrations/strava")
        .token("strava-disconnect-user")
        .await
        .assert_ok()
        .assert_json_path("connected", false);

    app.get("/api/v1/integrations/strava")
        .token("strava-disconnect-user")
        .await
        .assert_ok()
        .assert_json_path("connected", false);
    Ok(())
}
