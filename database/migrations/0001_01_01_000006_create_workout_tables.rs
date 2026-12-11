use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS workout_plans (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            duration_minutes INTEGER NOT NULL DEFAULT 0,
            level TEXT NOT NULL DEFAULT 'beginner',
            is_featured BOOLEAN NOT NULL DEFAULT FALSE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).statement().await?;

    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS workout_exercises (
            id TEXT PRIMARY KEY,
            plan_id TEXT NOT NULL REFERENCES workout_plans(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            instructions TEXT NOT NULL DEFAULT '',
            sets INTEGER NOT NULL DEFAULT 0,
            repetitions INTEGER NOT NULL DEFAULT 0,
            duration_seconds INTEGER NULL,
            rest_seconds INTEGER NOT NULL DEFAULT 60,
            sort_order INTEGER NOT NULL DEFAULT 0
        )
        "#,
    ).statement().await?;

    tx.query(
        r#"
        CREATE TABLE IF NOT EXISTS workout_sessions (
            id TEXT PRIMARY KEY,
            uid TEXT NOT NULL REFERENCES users(uid) ON DELETE CASCADE,
            plan_id TEXT NOT NULL,
            started_at TIMESTAMPTZ NOT NULL,
            completed_at TIMESTAMPTZ NOT NULL,
            duration_minutes INTEGER NOT NULL DEFAULT 0,
            calories_burned DOUBLE PRECISION NOT NULL DEFAULT 0,
            notes TEXT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )
        "#,
    ).statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_workout_sessions_uid_completed ON workout_sessions(uid, completed_at DESC)")
        .statement().await?;
    Ok(())
}
