use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE users ADD COLUMN IF NOT EXISTS avatar_url TEXT NULL")
        .statement()
        .await?;

    Ok(())
}
