use laravel::prelude::*;
use laravel::time::{Span, Timestamp};
use serde_json::json;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp};

const RULES_VERSION: &str = "rules-v1";
const DISCLAIMER: &str =
    "Informasi ini bersifat edukatif dan bukan diagnosis medis. Konsultasikan dengan tenaga kesehatan profesional.";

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
/// enough data. Stored with stable ids, so repeated requests don't duplicate.
pub async fn ensure_rules(conn: &laravel::db::Connection, uid: &str) {
    let now = laravel::now();
    let from = now.clone() - Span::new().hours(7 * 24);
    let day = laravel::time::today().to_string();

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
            id: format!("rule-{day}-move-more"),
            category: "activity",
            priority: "high",
            title: "Tingkatkan aktivitas mingguan",
            summary: format!(
                "Dalam 7 hari terakhir kamu aktif {minutes} menit dari target minimal 150 menit. Tambahkan jalan santai 20-30 menit untuk menutup jarak."
            ),
            evidence: vec![
                format!("Aktivitas 7 hari: {minutes} menit"),
                format!("Sesi aktivitas: {sessions}"),
                "Rekomendasi umum: minimal 150 menit aktivitas sedang per minggu".to_string(),
            ],
            actions: vec![
                "Jadwalkan 3 sesi jalan cepat 30 menit".to_string(),
                "Catat setiap aktivitas agar progres terlihat".to_string(),
            ],
        });
    } else {
        rules.push(RuleInsight {
            id: format!("rule-{day}-activity-on-track"),
            category: "activity",
            priority: "normal",
            title: "Aktivitas mingguanmu terjaga",
            summary: format!(
                "Kamu sudah aktif {minutes} menit dalam 7 hari terakhir dengan {sessions} sesi. Pertahankan ritme ini."
            ),
            evidence: vec![
                format!("Aktivitas 7 hari: {minutes} menit"),
                format!("Sesi aktivitas: {sessions}"),
                format!("Kalori terbakar: {:.0} kcal", calories),
            ],
            actions: vec!["Mix latihan kardio dan kekuatan agar lebih seimbang".to_string()],
        });
    }

    if workouts == 0 {
        rules.push(RuleInsight {
            id: format!("rule-{day}-try-workout"),
            category: "workout",
            priority: "normal",
            title: "Belum ada sesi workout tercatat",
            summary: "Coba satu sesi workout ringan minggu ini supaya program latihan bisa menyesuaikan kemampuanmu."
                .to_string(),
            evidence: vec!["Sesi workout 7 hari: 0".to_string()],
            actions: vec![
                "Buka tab Workout dan pilih program pemula".to_string(),
                "Mulai 15-20 menit, utamakan konsistensi".to_string(),
            ],
        });
    } else if workouts >= 3 {
        rules.push(RuleInsight {
            id: format!("rule-{day}-workout-streak"),
            category: "workout",
            priority: "normal",
            title: "Konsistensi workout bagus",
            summary: format!("Kamu menyelesaikan {workouts} sesi workout dalam 7 hari terakhir. Bagus, lanjutkan."),
            evidence: vec![format!("Sesi workout 7 hari: {workouts}")],
            actions: vec!["Pastikan hari istirahat cukup".to_string()],
        });
    }

    if let Some(avg) = heart_rate
        && avg >= 100.0
    {
        rules.push(RuleInsight {
            id: format!("rule-{day}-heart-rate-high"),
            category: "health",
            priority: "high",
            title: "Rata-rata detak jantung tinggi",
            summary: format!(
                "Rata-rata detak jantung 7 hari terakhir {:.0} bpm. Istirahat cukup dan ukur saat tenang.",
                avg
            ),
            evidence: vec![format!("Rata-rata heart rate: {avg:.0} bpm")],
            actions: vec![
                "Ukur ulang saat duduk tenang".to_string(),
                "Konsultasi tenaga kesehatan bila berlanjut".to_string(),
            ],
        });
    }

    if let Some(last) = last_activity {
        let idle_hours = (now.timestamp().as_millisecond() - last.as_millisecond()).max(0) / 3_600_000;
        if idle_hours >= 72 {
            rules.push(RuleInsight {
                id: format!("rule-{day}-come-back"),
                category: "consistency",
                priority: "normal",
                title: "Sudah beberapa hari tanpa aktivitas",
                summary: format!(
                    "Aktivitas terakhir tercatat {:.0} jam lalu. Mulai lagi dengan sesi singkat agar kebiasaan tidak hilang.",
                    idle_hours as f64
                ),
                evidence: vec![format!("Aktivitas terakhir: {}", format_timestamp(&last))],
                actions: vec!["Lakukan jalan santai 15 menit hari ini".to_string()],
            });
        }
    }

    for rule in rules {
        let evidence = serde_json::to_string(&rule.evidence).unwrap_or_else(|_| "[]".to_string());
        let actions = serde_json::to_string(&rule.actions).unwrap_or_else(|_| "[]".to_string());
        let _ = conn
            .query(
                "INSERT INTO insights (id, uid, category, priority, title, summary, evidence, recommended_actions, disclaimer, model_version, generated_at)
                 VALUES ($1,$2,$3,$4,$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11)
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
            .bind(DISCLAIMER.to_string())
            .bind(RULES_VERSION.to_string())
            .bind(now.clone())
            .statement()
            .await;
    }
}

pub async fn feed(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    ensure_rules(&conn, &uid).await;

    let rows = conn
        .query(
            "SELECT id, category, priority, title, summary, evidence, recommended_actions, disclaimer, model_version, generated_at
             FROM insights WHERE uid = $1 ORDER BY generated_at DESC LIMIT 20",
        )
        .bind(uid)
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
