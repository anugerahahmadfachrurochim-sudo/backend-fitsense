use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS nutrition_entries (
            id TEXT PRIMARY KEY,
            uid TEXT NOT NULL REFERENCES users(uid) ON DELETE CASCADE,
            meal_type TEXT NOT NULL DEFAULT 'snack',
            name TEXT NOT NULL,
            calories DOUBLE PRECISION NOT NULL DEFAULT 0,
            protein_g DOUBLE PRECISION NOT NULL DEFAULT 0,
            carbs_g DOUBLE PRECISION NOT NULL DEFAULT 0,
            fat_g DOUBLE PRECISION NOT NULL DEFAULT 0,
            serving_size TEXT NULL,
            consumed_at TIMESTAMPTZ NOT NULL,
            source TEXT NOT NULL DEFAULT 'manual',
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_nutrition_uid_consumed ON nutrition_entries(uid, consumed_at DESC)")
        .statement()
        .await?;
    Ok(())
}
