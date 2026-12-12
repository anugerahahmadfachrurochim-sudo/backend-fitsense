use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE insights ADD COLUMN IF NOT EXISTS locale TEXT NOT NULL DEFAULT 'id'")
        .statement()
        .await?;
    tx.query(
        "CREATE INDEX IF NOT EXISTS idx_insights_uid_locale_generated
         ON insights(uid, locale, generated_at DESC)",
    )
    .statement()
    .await?;

    Ok(())
}
