use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE workout_plans ADD COLUMN IF NOT EXISTS title_en TEXT NULL")
        .statement()
        .await?;
    tx.query("ALTER TABLE workout_plans ADD COLUMN IF NOT EXISTS description_en TEXT NULL")
        .statement()
        .await?;
    tx.query("ALTER TABLE workout_exercises ADD COLUMN IF NOT EXISTS name_en TEXT NULL")
        .statement()
        .await?;
    tx.query("ALTER TABLE workout_exercises ADD COLUMN IF NOT EXISTS instructions_en TEXT NULL")
        .statement()
        .await?;

    Ok(())
}
