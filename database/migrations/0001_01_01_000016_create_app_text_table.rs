use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS app_text (
            id TEXT PRIMARY KEY,
            text_key TEXT NOT NULL,
            page TEXT NOT NULL,
            locale TEXT NOT NULL CHECK (locale IN ('id', 'en')),
            value TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            version TEXT NOT NULL DEFAULT 'app-text-v1',
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (text_key, locale)
        )
        "#,
    )
    .statement()
    .await?;

    tx.query(
        "CREATE INDEX IF NOT EXISTS idx_app_text_page_order
         ON app_text(page, sort_order, text_key)",
    )
    .statement()
    .await?;

    Ok(())
}
