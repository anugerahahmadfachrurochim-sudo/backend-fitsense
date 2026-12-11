use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::http::api;
use crate::http::auth::authenticate;

#[laravel::input]
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct ActivityPredictionInput {
    activity_kind: String,
    average_heart_rate: Option<f64>,
    source: Option<String>,
    observed_at: Option<String>,
}

pub async fn activity_prediction(request: Request) -> Response {
    if let Err(response) = authenticate(&request).await {
        return response;
    }
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let input: ActivityPredictionInput = match request.json() {
        Ok(input) => input,
        Err(_) => return api::validation_error("body", "invalid_request_body", request_id),
    };
    let activity = input.activity_kind.trim().to_lowercase();
    let supported = [
        "fitness",
        "gym",
        "home_workout",
        "jogging",
        "running",
        "cycling",
        "walking",
    ];
    if !supported.contains(&activity.as_str()) {
        return api::validation_error("activityKind", "unsupported_activity_kind", request_id);
    }
    let intensity = match input.average_heart_rate {
        Some(rate) if rate < 100.0 => "light",
        Some(rate) if rate < 140.0 => "moderate",
        Some(_) => "vigorous",
        None => "unknown",
    };
    let status = if input.average_heart_rate.is_some() {
        "ok"
    } else {
        "insufficient_data"
    };
    api::ok(json!({
        "result": {
            "activityKind": activity,
            "intensity": intensity,
        },
        "status": status,
        "confidence": if status == "ok" { 0.55 } else { 0.0 },
        "dataQuality": if input.source.is_some() && input.observed_at.is_some() {
            "high"
        } else {
            "low"
        },
        "sources": input.source.into_iter().collect::<Vec<_>>(),
        "observedAt": input.observed_at,
        "generatedAt": chrono::Utc::now().to_rfc3339(),
        "modelVersion": serde_json::Value::Null,
        "ruleVersion": "fitness-rules-v1",
        "explanationKeys": ["deterministic_activity_baseline"],
        "limitationKeys": ["fitness_signal_not_medical_diagnosis"],
        "safetyFlagKeys": [],
    }))
}
