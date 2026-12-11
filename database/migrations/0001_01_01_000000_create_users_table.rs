use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            uid TEXT PRIMARY KEY,
            email TEXT NOT NULL,
            email_verified BOOLEAN NOT NULL DEFAULT FALSE,
            first_name TEXT NOT NULL DEFAULT '',
            middle_name TEXT NULL,
            last_name TEXT NOT NULL DEFAULT '',
            full_name TEXT NOT NULL DEFAULT '',
            username TEXT NULL,
            birth_place TEXT NULL,
            birth_date DATE NULL,
            gender TEXT NULL,
            height_cm DOUBLE PRECISION NULL,
            weight_kg DOUBLE PRECISION NULL,
            activity_level TEXT NULL,
            goal TEXT NULL,
            locale TEXT NOT NULL DEFAULT 'id',
            units TEXT NOT NULL DEFAULT 'metric',
            bio TEXT NULL,
            profile_completion INTEGER NOT NULL DEFAULT 0,
            profile_completed_at TIMESTAMPTZ NULL,
            last_login_at TIMESTAMPTZ NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    )
    .statement()
    .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_users_email ON users(email)")
        .statement()
        .await?;
    Ok(())
}
