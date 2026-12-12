use app::http::db::default_connection;
use app::seeders;
use laravel::testing::prelude::*;
use serde_json::Value;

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

fn plan<'a>(body: &'a Value, id: &str) -> &'a Value {
    body["plans"]
        .as_array()
        .and_then(|plans| plans.iter().find(|plan| plan["id"] == id))
        .expect("seeded plan")
}

#[laravel::test(app = authenticated_app)]
async fn workout_catalog_follows_the_language_switcher(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    insert_user("workout-locale-user").await?;

    let english = app
        .get("/api/v1/workouts/overview")
        .token("workout-locale-user")
        .header("accept-language", "en-US")
        .await
        .assert_ok()
        .json();
    let indonesian = app
        .get("/api/v1/workouts/overview")
        .token("workout-locale-user")
        .header("accept-language", "id-ID")
        .await
        .assert_ok()
        .json();

    let beginner_en = plan(&english, "plan-beginner-full-body");
    let beginner_id = plan(&indonesian, "plan-beginner-full-body");

    assert_eq!(beginner_en["title"], "Full Body Beginner");
    assert_eq!(beginner_id["title"], "Latihan Seluruh Tubuh Pemula");
    assert_eq!(beginner_en["description"], "Full-body training for beginners.");
    assert_eq!(beginner_id["description"], "Latihan seluruh tubuh untuk pemula.");
    assert_eq!(beginner_en["exercises"][0]["name"], "Bodyweight Squat");
    assert_eq!(beginner_id["exercises"][0]["name"], "Squat Berat Badan");
    assert_eq!(
        beginner_en["exercises"][0]["instructions"],
        "3 sets of squats with an upright posture."
    );
    assert_eq!(
        beginner_id["exercises"][0]["instructions"],
        "3 set squat dengan postur tegak."
    );

    Ok(())
}
