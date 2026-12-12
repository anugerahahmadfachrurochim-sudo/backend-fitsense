use laravel::db::seeder;

mod activity;
mod activity_sync;
mod appearance;
mod auth;
mod body_metrics;
mod common;
mod goals;
mod health;
mod health_intelligence;
mod health_vitals;
mod home;
mod insights;
mod navigation;
mod nutrition;
mod onboarding;
mod profile;
mod progress;
mod safety;
mod settings;
mod settings_account;
mod settings_content;
mod settings_health;
mod settings_help;
mod settings_notifications;
mod settings_privacy;
mod settings_profile;
mod settings_settings;
mod states;
mod text;
mod workout;
mod workout_data;

/// Repeatable seed data for the demo workout catalog and the bilingual content
/// stores. Every seeder upserts by a stable id, so running it again never
/// duplicates rows.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let conn = crate::http::db::default_connection().await?;

    workout_data::seed(&conn).await?;
    settings_content::seed(&conn).await?;
    text::seed(&conn).await?;

    Ok(())
}
