use laravel::db::Connection;

pub(super) struct Entry {
    pub(super) key: &'static str,
    pub(super) id: &'static str,
    pub(super) en: &'static str,
}

pub async fn seed(conn: &Connection) -> laravel::Result<()> {
    for (order, (page, entry)) in all_entries().enumerate() {
        let text_key = format!("{page}.{}", entry.key);
        for (locale, value) in [("id", entry.id), ("en", entry.en)] {
            let id = format!("app-text-{locale}-{text_key}");
            conn.query(
                r#"
                INSERT INTO app_text (
                    id, text_key, page, locale, value, sort_order, version,
                    is_active, created_at, updated_at
                ) VALUES (
                    $1, $2, $3, $4, $5, $6, 'app-text-v1', TRUE, NOW(), NOW()
                )
                ON CONFLICT (text_key, locale) DO UPDATE SET
                    page = EXCLUDED.page,
                    value = EXCLUDED.value,
                    sort_order = EXCLUDED.sort_order,
                    version = EXCLUDED.version,
                    is_active = EXCLUDED.is_active,
                    updated_at = NOW()
                "#,
            )
            .bind(id)
            .bind(text_key.clone())
            .bind(page.to_string())
            .bind(locale.to_string())
            .bind(value.to_string())
            .bind(order as i32)
            .statement()
            .await?;
        }
    }

    Ok(())
}

fn all_entries() -> impl Iterator<Item = (&'static str, &'static Entry)> {
    super::common::ENTRIES
        .iter()
        .map(|entry| (super::common::PAGE, entry))
        .chain(super::home::ENTRIES.iter().map(|entry| (super::home::PAGE, entry)))
        .chain(
            super::navigation::ENTRIES
                .iter()
                .map(|entry| (super::navigation::PAGE, entry)),
        )
        .chain(
            super::appearance::ENTRIES
                .iter()
                .map(|entry| (super::appearance::PAGE, entry)),
        )
        .chain(
            super::profile::ENTRIES
                .iter()
                .map(|entry| (super::profile::PAGE, entry)),
        )
        .chain(
            super::onboarding::ENTRIES
                .iter()
                .map(|entry| (super::onboarding::PAGE, entry)),
        )
        .chain(super::auth::ENTRIES.iter().map(|entry| (super::auth::PAGE, entry)))
        .chain(
            super::workout::ENTRIES
                .iter()
                .map(|entry| (super::workout::PAGE, entry)),
        )
        .chain(
            super::progress::ENTRIES
                .iter()
                .map(|entry| (super::progress::PAGE, entry)),
        )
        .chain(
            super::activity::ENTRIES
                .iter()
                .map(|entry| (super::activity::PAGE, entry)),
        )
        .chain(
            super::insights::ENTRIES
                .iter()
                .map(|entry| (super::insights::PAGE, entry)),
        )
        .chain(
            super::settings::ENTRIES
                .iter()
                .map(|entry| (super::settings::PAGE, entry)),
        )
        .chain(super::health::ENTRIES.iter().map(|entry| (super::health::PAGE, entry)))
        .chain(super::states::ENTRIES.iter().map(|entry| (super::states::PAGE, entry)))
        .chain(
            super::health_intelligence::ENTRIES
                .iter()
                .map(|entry| (super::health_intelligence::PAGE, entry)),
        )
        .chain(
            super::health_vitals::ENTRIES
                .iter()
                .map(|entry| (super::health_vitals::PAGE, entry)),
        )
        .chain(super::safety::ENTRIES.iter().map(|entry| (super::safety::PAGE, entry)))
        .chain(
            super::nutrition::ENTRIES
                .iter()
                .map(|entry| (super::nutrition::PAGE, entry)),
        )
        .chain(
            super::body_metrics::ENTRIES
                .iter()
                .map(|entry| (super::body_metrics::PAGE, entry)),
        )
        .chain(
            super::activity_sync::ENTRIES
                .iter()
                .map(|entry| (super::activity_sync::PAGE, entry)),
        )
        .chain(super::goals::ENTRIES.iter().map(|entry| (super::goals::PAGE, entry)))
}
