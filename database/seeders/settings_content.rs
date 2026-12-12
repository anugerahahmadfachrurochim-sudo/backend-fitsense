use laravel::db::Connection;

pub(super) struct Entry {
    pub(super) key: &'static str,
    pub(super) page: &'static str,
    pub(super) section: &'static str,
    pub(super) content_type: &'static str,
    pub(super) locale: &'static str,
    pub(super) title: &'static str,
    pub(super) subtitle: Option<&'static str>,
    pub(super) body: Option<&'static str>,
    pub(super) points: &'static str,
    pub(super) sort_order: i32,
}

pub async fn seed(conn: &Connection) -> laravel::Result<()> {
    for entry in all_entries() {
        let id = format!("settings-content-{}-{}", entry.locale, entry.key);
        conn.query(
            r#"
            INSERT INTO localized_content (
                id, content_key, page, section, content_type, locale, title,
                subtitle, body, points, sort_order, version, is_active,
                created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, $11,
                'settings-v1', TRUE, NOW(), NOW()
            )
            ON CONFLICT (content_key, locale) DO UPDATE SET
                page = EXCLUDED.page,
                section = EXCLUDED.section,
                content_type = EXCLUDED.content_type,
                title = EXCLUDED.title,
                subtitle = EXCLUDED.subtitle,
                body = EXCLUDED.body,
                points = EXCLUDED.points,
                sort_order = EXCLUDED.sort_order,
                version = EXCLUDED.version,
                is_active = EXCLUDED.is_active,
                updated_at = NOW()
            "#,
        )
        .bind(id)
        .bind(entry.key.to_string())
        .bind(entry.page.to_string())
        .bind(entry.section.to_string())
        .bind(entry.content_type.to_string())
        .bind(entry.locale.to_string())
        .bind(entry.title.to_string())
        .bind(entry.subtitle.map(str::to_owned))
        .bind(entry.body.map(str::to_owned))
        .bind(entry.points.to_string())
        .bind(entry.sort_order)
        .statement()
        .await?;
    }

    Ok(())
}

fn all_entries() -> impl Iterator<Item = &'static Entry> {
    super::settings_profile::ENTRIES
        .iter()
        .chain(super::settings_settings::ENTRIES.iter())
        .chain(super::settings_account::ENTRIES.iter())
        .chain(super::settings_notifications::ENTRIES.iter())
        .chain(super::settings_health::ENTRIES.iter())
        .chain(super::settings_privacy::ENTRIES.iter())
        .chain(super::settings_help::ENTRIES.iter())
}
