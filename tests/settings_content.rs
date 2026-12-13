use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn settings_content_is_seeded_and_localized(app: Application) {
    app.seed(seeders::database).await;

    let english = app.get("/api/v1/content/settings?locale=en").await.assert_ok().json();

    assert_eq!(english["locale"], "en");
    let items = english["items"].as_array().expect("content items");
    assert!(items.len() >= 20);
    assert!(items.iter().any(|item| {
        item["page"] == "account" && item["key"] == "account.hero" && item["title"] == "Account settings"
    }));
    assert!(items.iter().any(|item| {
        item["page"] == "help"
            && item["key"] == "help.faq.health"
            && item["points"].as_array().is_some_and(|points| !points.is_empty())
    }));
    assert!(items.iter().any(|item| {
        item["page"] == "profile" && item["key"] == "profile.settings" && item["title"] == "All settings"
    }));
    assert!(
        items.iter().any(|item| {
            item["page"] == "settings" && item["key"] == "settings.account" && item["title"] == "Account"
        })
    );

    let indonesian = app.get("/api/v1/content/settings?locale=id").await.assert_ok().json();

    assert_eq!(indonesian["locale"], "id");
    assert_ne!(english["items"][0]["title"], indonesian["items"][0]["title"]);
    assert!(indonesian["items"].as_array().is_some_and(|items| {
        items.iter().any(|item| {
            item["page"] == "profile" && item["key"] == "profile.settings" && item["title"] == "Semua pengaturan"
        })
    }));
}

#[laravel::test]
async fn settings_content_filters_pages_and_negotiates_locale_from_headers(app: Application) {
    app.seed(seeders::database).await;

    let indonesian_help = app
        .get("/api/v1/content/settings?page=help")
        .header("accept-language", "id-ID")
        .await
        .assert_ok()
        .json();

    assert_eq!(indonesian_help["locale"], "id");
    assert_eq!(indonesian_help["page"], "help");

    let items = indonesian_help["items"].as_array().expect("filtered content items");
    assert!(!items.is_empty());
    assert!(items.iter().all(|item| item["page"] == "help"));
    assert_eq!(items[0]["key"], "help.hero");
    assert_eq!(items[0]["sortOrder"], 10);
    assert!(
        items
            .windows(2)
            .all(|window| { window[0]["sortOrder"].as_i64() <= window[1]["sortOrder"].as_i64() })
    );

    let english_account = app
        .get("/api/v1/content/settings?page=account&locale=en")
        .header("accept-language", "id-ID")
        .await
        .assert_ok()
        .json();

    assert_eq!(english_account["locale"], "en");
    assert_eq!(english_account["items"][0]["key"], "account.hero");
    assert_eq!(english_account["items"][0]["title"], "Account settings");
}

#[laravel::test]
async fn settings_content_falls_back_to_indonesian_when_locale_rows_are_missing(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let conn = app::http::db::default_connection().await?;
    conn.query(
        "UPDATE localized_content
         SET is_active = FALSE
         WHERE page = $1 AND locale = $2",
    )
    .bind("help")
    .bind("en")
    .statement()
    .await?;

    let fallback = app
        .get("/api/v1/content/settings?page=help&locale=en")
        .await
        .assert_ok()
        .json();

    assert_eq!(fallback["locale"], "en");
    assert_eq!(fallback["fallback"], true);
    assert_eq!(fallback["page"], "help");
    assert_eq!(fallback["items"][0]["key"], "help.hero");
    assert_eq!(fallback["items"][0]["title"], "Bantuan & tentang");

    Ok(())
}

#[laravel::test]
async fn privacy_documents_are_served_from_the_seeder(app: Application) {
    app.seed(seeders::database).await;

    let indonesian = app
        .get("/api/v1/content/settings?page=privacy&locale=id")
        .await
        .assert_ok()
        .json();
    let english = app
        .get("/api/v1/content/settings?page=privacy&locale=en")
        .await
        .assert_ok()
        .json();

    for (response, terms_title, policy_title) in [
        (&indonesian, "Syarat & ketentuan", "Kebijakan privasi"),
        (&english, "Terms of service", "Privacy policy"),
    ] {
        let items = response["items"].as_array().expect("privacy items");
        let terms = items
            .iter()
            .find(|item| item["key"] == "privacy.terms")
            .expect("terms document");
        let policy = items
            .iter()
            .find(|item| item["key"] == "privacy.policy")
            .expect("privacy document");

        assert_eq!(terms["title"], terms_title);
        assert_eq!(policy["title"], policy_title);
        assert!(terms["body"].as_str().is_some_and(|body| !body.is_empty()));
        assert!(policy["body"].as_str().is_some_and(|body| !body.is_empty()));
        assert!(terms["points"].as_array().is_some_and(|points| !points.is_empty()));
        assert!(policy["points"].as_array().is_some_and(|points| !points.is_empty()));
    }
}
