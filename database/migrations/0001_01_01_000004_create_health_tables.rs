use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS health_measurements (
            id TEXT PRIMARY KEY,
            uid TEXT NOT NULL REFERENCES users(uid) ON DELETE CASCADE,
            metric TEXT NOT NULL,
            value DOUBLE PRECISION NOT NULL,
            unit TEXT NOT NULL,
            source TEXT NOT NULL DEFAULT 'manual',
            recorded_at TIMESTAMPTZ NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).statement().await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_health_measurements_uid_recorded ON health_measurements(uid, recorded_at DESC)")
        .statement().await?;

    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS health_alerts (
            id TEXT PRIMARY KEY,
            uid TEXT NOT NULL REFERENCES users(uid) ON DELETE CASCADE,
            category TEXT NOT NULL,
            severity TEXT NOT NULL,
            title TEXT NOT NULL,
            message TEXT NOT NULL,
            recommended_action TEXT NOT NULL,
            disclaimer TEXT NOT NULL,
            detected_at TIMESTAMPTZ NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_health_alerts_uid_detected ON health_alerts(uid, detected_at DESC)")
        .statement().await?;
    Ok(())
}
