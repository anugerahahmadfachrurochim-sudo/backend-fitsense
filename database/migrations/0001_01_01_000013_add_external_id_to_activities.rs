use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE activities ADD COLUMN IF NOT EXISTS external_id TEXT NULL")
        .statement()
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_activities_uid_external
         ON activities(uid, external_id) WHERE external_id IS NOT NULL",
    )
    .statement()
    .await?;
    Ok(())
}
