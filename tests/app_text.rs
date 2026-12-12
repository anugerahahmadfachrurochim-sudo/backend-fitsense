use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn app_text_returns_both_locales_in_one_bundle(app: Application) {
    app.seed(seeders::database).await;

    let bundle = app.get("/api/v1/content/text").await.assert_ok().json();

    assert_eq!(bundle["version"], "app-text-v1");
    assert!(bundle["page"].is_null());
    let items = bundle["items"].as_array().expect("text items");
    assert!(items.len() >= 400);

    let today = items
        .iter()
        .find(|item| item["key"] == "home.today")
        .expect("home.today text");
    assert_eq!(today["page"], "home");
    assert_eq!(today["id"], "Hari ini");
    assert_eq!(today["en"], "Today");

    assert!(items.iter().any(|item| {
        item["key"] == "health.pending_sync_writes.one" && item["en"] == "{count} change waiting to sync."
    }));
    assert!(items.iter().any(|item| {
        item["key"] == "health.pending_sync_writes.other" && item["en"] == "{count} changes waiting to sync."
    }));
}

#[laravel::test]
async fn app_text_filters_by_page_and_keeps_catalog_order(app: Application) {
    app.seed(seeders::database).await;

    let settings = app.get("/api/v1/content/text?page=settings").await.assert_ok().json();

    assert_eq!(settings["page"], "settings");
    let items = settings["items"].as_array().expect("settings text");
    assert!(!items.is_empty());
    assert!(items.iter().all(|item| item["page"] == "settings"));
    assert!(items.iter().any(|item| item["key"] == "settings.sign_out"));
    assert!(
        items
            .windows(2)
            .all(|window| { window[0]["sortOrder"].as_i64() <= window[1]["sortOrder"].as_i64() })
    );
}

#[laravel::test]
async fn app_text_pages_have_unique_keys(app: Application) {
    app.seed(seeders::database).await;

    let bundle = app.get("/api/v1/content/text").await.assert_ok().json();
    let items = bundle["items"].as_array().expect("text items");

    let mut keys: Vec<&str> = items.iter().filter_map(|item| item["key"].as_str()).collect();
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();

    assert_eq!(keys.len(), count);
    assert!(items.iter().all(|item| item["id"].is_string()));
    assert!(items.iter().all(|item| item["en"].is_string()));
}
