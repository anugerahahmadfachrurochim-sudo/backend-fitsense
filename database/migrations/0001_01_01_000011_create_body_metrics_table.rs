use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS body_metrics (
            id TEXT PRIMARY KEY,
            uid TEXT NOT NULL REFERENCES users(uid) ON DELETE CASCADE,
            weight_kg DOUBLE PRECISION NULL,
            body_fat_percent DOUBLE PRECISION NULL,
            muscle_mass_kg DOUBLE PRECISION NULL,
            waist_cm DOUBLE PRECISION NULL,
            measured_at TIMESTAMPTZ NOT NULL,
            source TEXT NOT NULL DEFAULT 'manual',
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_body_metrics_uid_measured ON body_metrics(uid, measured_at DESC)")
        .statement()
        .await?;
    Ok(())
}
