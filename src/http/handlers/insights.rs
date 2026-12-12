use laravel::prelude::*;
use laravel::time::{Span, Timestamp};
use serde_json::json;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp};
use crate::localization::Locale;

const RULES_VERSION: &str = "rules-v1";

fn disclaimer(locale: Locale) -> &'static str {
    match locale {
        Locale::Id => {
            "Informasi ini bersifat edukatif dan bukan diagnosis medis. Konsultasikan dengan tenaga kesehatan profesional."
        }
        Locale::En => "This information is educational and not a medical diagnosis. Consult a healthcare professional.",
    }
}

struct RuleInsight {
    id: String,
    category: &'static str,
    priority: &'static str,
    title: &'static str,
    summary: String,
    evidence: Vec<String>,
    actions: Vec<String>,
}

/// Generate deterministic rule-based insights for today when there is
/// enough data. Stored with stable ids per locale, so repeated requests
/// don't duplicate rows and the language switcher can read its own copy.
pub async fn ensure_rules(conn: &laravel::db::Connection, uid: &str, locale: Locale) {
    let now = laravel::now();
    let from = now.clone() - Span::new().hours(7 * 24);
    let day = laravel::time::today().to_string();
    let language = locale.code();
    let t = |id: &'static str, en: &'static str| match locale {
        Locale::Id => id,
        Locale::En => en,
    };

    let activity = conn
        .query(
            "SELECT COALESCE(SUM(duration_minutes),0)::int AS minutes,
                    COUNT(*)::int AS sessions,
                    COALESCE(SUM(calories),0)::float8 AS calories
             FROM activities WHERE uid = $1 AND started_at >= $2",
        )
        .bind(uid.to_string())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten();
    let minutes: i32 = activity
        .as_ref()
        .and_then(|row| row.try_get("minutes").ok())
        .unwrap_or(0);
    let sessions: i32 = activity
        .as_ref()
        .and_then(|row| row.try_get("sessions").ok())
        .unwrap_or(0);
    let calories: f64 = activity
        .as_ref()
        .and_then(|row| row.try_get("calories").ok())
        .unwrap_or(0.0);

    let workouts: i32 = conn
        .query("SELECT COUNT(*)::int AS c FROM workout_sessions WHERE uid = $1 AND completed_at >= $2")
        .bind(uid.to_string())
        .bind(from.clone())
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("c").ok())
        .unwrap_or(0);

    let heart_rate = conn
        .query("SELECT AVG(value)::float8 AS avg FROM health_measurements WHERE uid = $1 AND metric = 'heart_rate' AND recorded_at >= $2")
        .bind(uid.to_string())
        .bind(from)
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get::<f64>("avg").ok());

    let last_activity: Option<Timestamp> = conn
        .query("SELECT MAX(started_at) AS last FROM activities WHERE uid = $1")
        .bind(uid.to_string())
        .select_one()
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get("last").ok());

    let mut rules: Vec<RuleInsight> = Vec::new();

    if minutes < 90 {
        rules.push(RuleInsight {
            id: format!("rule-{day}-move-more-{language}"),
            category: "activity",
            priority: "high",
            title: t("Tingkatkan aktivitas mingguan", "Increase weekly activity"),
            summary: match locale {
                Locale::Id => format!(
                    "Dalam 7 hari terakhir kamu aktif {minutes} menit dari target minimal 150 menit. Tambahkan jalan santai 20-30 menit untuk menutup jarak."
                ),
                Locale::En => format!(
                    "You were active for {minutes} minutes in the last 7 days against a minimum target of 150 minutes. Add a 20-30 minute walk to close the gap."
                ),
            },
            evidence: vec![
                match locale {
                    Locale::Id => format!("Aktivitas 7 hari: {minutes} menit"),
                    Locale::En => format!("7-day activity: {minutes} minutes"),
                },
                match locale {
                    Locale::Id => format!("Sesi aktivitas: {sessions}"),
                    Locale::En => format!("Activity sessions: {sessions}"),
                },
                t(
                    "Rekomendasi umum: minimal 150 menit aktivitas sedang per minggu",
                    "General recommendation: at least 150 minutes of moderate activity per week",
                )
                .to_string(),
            ],
            actions: vec![
                t(
                    "Jadwalkan 3 sesi jalan cepat 30 menit",
                    "Schedule 3 brisk-walk sessions of 30 minutes",
                )
                .to_string(),
                t(
                    "Catat setiap aktivitas agar progres terlihat",
                    "Log each activity so progress stays visible",
                )
                .to_string(),
            ],
        });
    } else {
        rules.push(RuleInsight {
            id: format!("rule-{day}-activity-on-track-{language}"),
            category: "activity",
            priority: "normal",
            title: t("Aktivitas mingguanmu terjaga", "Your weekly activity is on track"),
            summary: match locale {
                Locale::Id => format!(
                    "Kamu sudah aktif {minutes} menit dalam 7 hari terakhir dengan {sessions} sesi. Pertahankan ritme ini."
                ),
                Locale::En => format!(
                    "You have been active for {minutes} minutes in the last 7 days across {sessions} sessions. Keep this rhythm."
                ),
            },
            evidence: vec![
                match locale {
                    Locale::Id => format!("Aktivitas 7 hari: {minutes} menit"),
                    Locale::En => format!("7-day activity: {minutes} minutes"),
                },
                match locale {
                    Locale::Id => format!("Sesi aktivitas: {sessions}"),
                    Locale::En => format!("Activity sessions: {sessions}"),
                },
                match locale {
                    Locale::Id => format!("Kalori terbakar: {calories:.0} kcal"),
                    Locale::En => format!("Calories burned: {calories:.0} kcal"),
                },
            ],
            actions: vec![
                t(
                    "Mix latihan kardio dan kekuatan agar lebih seimbang",
                    "Mix cardio and strength training for better balance",
                )
                .to_string(),
            ],
        });
    }

    if workouts == 0 {
        rules.push(RuleInsight {
            id: format!("rule-{day}-try-workout-{language}"),
            category: "workout",
            priority: "normal",
            title: t("Belum ada sesi workout tercatat", "No workout sessions yet"),
            summary: t(
                "Coba satu sesi workout ringan minggu ini supaya program latihan bisa menyesuaikan kemampuanmu.",
                "Try one light workout session this week so the training program can adapt to your ability.",
            )
            .to_string(),
            evidence: vec![t("Sesi workout 7 hari: 0", "Workout sessions in 7 days: 0").to_string()],
            actions: vec![
                t(
                    "Buka tab Workout dan pilih program pemula",
                    "Open the Workout tab and pick a beginner program",
                )
                .to_string(),
                t(
                    "Mulai 15-20 menit, utamakan konsistensi",
                    "Start with 15-20 minutes and prioritize consistency",
                )
                .to_string(),
            ],
        });
    } else if workouts >= 3 {
        rules.push(RuleInsight {
            id: format!("rule-{day}-workout-streak-{language}"),
            category: "workout",
            priority: "normal",
            title: t("Konsistensi workout bagus", "Good workout consistency"),
            summary: match locale {
                Locale::Id => {
                    format!("Kamu menyelesaikan {workouts} sesi workout dalam 7 hari terakhir. Bagus, lanjutkan.")
                }
                Locale::En => {
                    format!("You completed {workouts} workout sessions in the last 7 days. Nice work, keep going.")
                }
            },
            evidence: vec![match locale {
                Locale::Id => format!("Sesi workout 7 hari: {workouts}"),
                Locale::En => format!("Workout sessions in 7 days: {workouts}"),
            }],
            actions: vec![t("Pastikan hari istirahat cukup", "Make sure rest days are sufficient").to_string()],
        });
    }

    if let Some(avg) = heart_rate
        && avg >= 100.0
    {
        rules.push(RuleInsight {
            id: format!("rule-{day}-heart-rate-high-{language}"),
            category: "health",
            priority: "high",
            title: t("Rata-rata detak jantung tinggi", "High average heart rate"),
            summary: match locale {
                Locale::Id => format!(
                    "Rata-rata detak jantung 7 hari terakhir {avg:.0} bpm. Istirahat cukup dan ukur saat tenang."
                ),
                Locale::En => format!(
                    "Your average heart rate over the last 7 days is {avg:.0} bpm. Rest well and measure while calm."
                ),
            },
            evidence: vec![match locale {
                Locale::Id => format!("Rata-rata heart rate: {avg:.0} bpm"),
                Locale::En => format!("Average heart rate: {avg:.0} bpm"),
            }],
            actions: vec![
                t("Ukur ulang saat duduk tenang", "Measure again while sitting calmly").to_string(),
                t(
                    "Konsultasi tenaga kesehatan bila berlanjut",
                    "Consult a healthcare professional if it continues",
                )
                .to_string(),
            ],
        });
    }

    if let Some(last) = last_activity {
        let idle_hours = (now.timestamp().as_millisecond() - last.as_millisecond()).max(0) / 3_600_000;
        if idle_hours >= 72 {
            rules.push(RuleInsight {
                id: format!("rule-{day}-come-back-{language}"),
                category: "consistency",
                priority: "normal",
                title: t(
                    "Sudah beberapa hari tanpa aktivitas",
                    "A few days without activity",
                ),
                summary: match locale {
                    Locale::Id => format!(
                        "Aktivitas terakhir tercatat {:.0} jam lalu. Mulai lagi dengan sesi singkat agar kebiasaan tidak hilang.",
                        idle_hours as f64
                    ),
                    Locale::En => format!(
                        "Your last activity was {:.0} hours ago. Start again with a short session so the habit does not fade.",
                        idle_hours as f64
                    ),
                },
                evidence: vec![match locale {
                    Locale::Id => format!("Aktivitas terakhir: {}", format_timestamp(&last)),
                    Locale::En => format!("Last activity: {}", format_timestamp(&last)),
                }],
                actions: vec![
                    t(
                        "Lakukan jalan santai 15 menit hari ini",
                        "Take a 15-minute walk today",
                    )
                    .to_string(),
                ],
            });
        }
    }

    for rule in rules {
        let evidence = serde_json::to_string(&rule.evidence).unwrap_or_else(|_| "[]".to_string());
        let actions = serde_json::to_string(&rule.actions).unwrap_or_else(|_| "[]".to_string());
        let _ = conn
            .query(
                "INSERT INTO insights (id, uid, category, priority, title, summary, evidence, recommended_actions, disclaimer, model_version, generated_at, locale)
                 VALUES ($1,$2,$3,$4,$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11,$12)
                 ON CONFLICT (id) DO NOTHING",
            )
            .bind(rule.id)
            .bind(uid.to_string())
            .bind(rule.category.to_string())
            .bind(rule.priority.to_string())
            .bind(rule.title.to_string())
            .bind(rule.summary)
            .bind(evidence)
            .bind(actions)
            .bind(disclaimer(locale).to_string())
            .bind(RULES_VERSION.to_string())
            .bind(now.clone())
            .bind(locale.code().to_string())
            .statement()
            .await;
    }
}

pub async fn feed(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    ensure_rules(&conn, &uid, locale).await;

    let rows = conn
        .query(
            "SELECT id, category, priority, title, summary, evidence, recommended_actions, disclaimer, model_version, generated_at
             FROM insights WHERE uid = $1 AND locale = $2 ORDER BY generated_at DESC LIMIT 20",
        )
        .bind(uid)
        .bind(locale.code().to_string())
        .select()
        .await
        .unwrap_or_default();

    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let evidence: serde_json::Value = row.try_get("evidence").unwrap_or_else(|_| json!([]));
            let actions: serde_json::Value = row.try_get("recommended_actions").unwrap_or_else(|_| json!([]));
            let generated_at: Option<Timestamp> = row.try_get("generated_at").ok();
            json!({
                "id": row.try_get::<String>("id").unwrap_or_default(),
                "category": row.try_get::<String>("category").unwrap_or_else(|_| "consistency".to_string()),
                "priority": row.try_get::<String>("priority").unwrap_or_else(|_| "normal".to_string()),
                "title": row.try_get::<String>("title").unwrap_or_default(),
                "summary": row.try_get::<String>("summary").unwrap_or_default(),
                "evidence": evidence,
                "recommendedActions": actions,
                "disclaimer": row.try_get::<String>("disclaimer").unwrap_or_default(),
                "modelVersion": row.try_get::<String>("model_version").unwrap_or_else(|_| RULES_VERSION.to_string()),
                "generatedAt": generated_at.as_ref().map(format_timestamp),
            })
        })
        .collect();

    api::ok(json!({ "items": items }))
}
