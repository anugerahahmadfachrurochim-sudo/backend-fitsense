use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::config::fitsense::Fitsense;
use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp};
use crate::localization::Locale;

const STRAVA_PROVIDER: &str = "strava";

#[laravel::input]
#[derive(Debug, Default)]
pub struct ExchangePayload {
    pub code: String,
}

fn config() -> Fitsense {
    laravel::config().section::<Fitsense>().clone()
}

fn not_configured(locale: Locale, request_id: Option<&str>) -> Response {
    api::error(
        http::StatusCode::SERVICE_UNAVAILABLE,
        "INTEGRATION_NOT_CONFIGURED",
        locale.message("integration_not_configured"),
        None,
        request_id,
    )
}

pub async fn status(request: Request) -> Response {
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
    let cfg = config();

    let row = conn
        .query("SELECT external_user_id, connected_at, last_synced_at FROM integrations WHERE uid = $1 AND provider = $2 LIMIT 1")
        .bind(uid)
        .bind(STRAVA_PROVIDER.to_string())
        .select_one()
        .await
        .ok()
        .flatten();

    match row {
        Some(row) => {
            let connected_at: Option<Timestamp> = row.try_get("connected_at").ok();
            let last_synced_at: Option<Timestamp> = row.try_get("last_synced_at").ok();
            api::ok(json!({
                "provider": STRAVA_PROVIDER,
                "configured": !cfg.strava_client_id.is_empty(),
                "connected": true,
                "externalUserId": row.try_get::<String>("external_user_id").ok(),
                "connectedAt": connected_at.as_ref().map(format_timestamp),
                "lastSyncedAt": last_synced_at.as_ref().map(format_timestamp),
            }))
        }
        None => api::ok(json!({
            "provider": STRAVA_PROVIDER,
            "configured": !cfg.strava_client_id.is_empty(),
            "connected": false,
            "externalUserId": null,
            "connectedAt": null,
            "lastSyncedAt": null,
        })),
    }
}

pub async fn authorize_url(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let _ = require_uid(&claims);
    let cfg = config();
    if cfg.strava_client_id.is_empty() {
        return not_configured(locale, request_id);
    }

    let redirect = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("redirect_uri", &cfg.strava_redirect_uri)
        .finish();
    let url = format!(
        "https://www.strava.com/oauth/authorize?client_id={}&response_type=code&approval_prompt=auto&scope=read,activity:read_all&{}",
        url::form_urlencoded::byte_serialize(cfg.strava_client_id.as_bytes()).collect::<String>(),
        redirect
    );
    api::ok(json!({ "url": url }))
}

pub async fn exchange(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: ExchangePayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };
    if payload.code.trim().is_empty() {
        return api::validation_error("code", locale.message("validation_auth_code_required"), request_id);
    }
    let cfg = config();
    if cfg.strava_client_id.is_empty() || cfg.strava_client_secret.is_empty() {
        return not_configured(locale, request_id);
    }

    let client = reqwest::Client::new();
    let response = client
        .post("https://www.strava.com/oauth/token")
        .form(&[
            ("client_id", cfg.strava_client_id.as_str()),
            ("client_secret", cfg.strava_client_secret.as_str()),
            ("code", payload.code.trim()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await;

    let body: Value = match response {
        Ok(response) if response.status().is_success() => match response.json().await {
            Ok(body) => body,
            Err(_) => return integration_exchange_failed(locale, request_id),
        },
        _ => return integration_exchange_failed(locale, request_id),
    };

    let access_token = body["access_token"].as_str().unwrap_or_default().to_string();
    if access_token.is_empty() {
        return integration_exchange_failed(locale, request_id);
    }
    let refresh_token = body["refresh_token"].as_str().map(str::to_string);
    let expires_at = body["expires_at"]
        .as_i64()
        .and_then(|value| Timestamp::from_second(value).ok());
    let athlete_id = body["athlete"]["id"].as_i64().map(|id| id.to_string());
    let scope = "read,activity:read_all".to_string();

    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let saved = conn
        .query(
            "INSERT INTO integrations (id, uid, provider, external_user_id, access_token, refresh_token, expires_at, scope)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
             ON CONFLICT (uid, provider) DO UPDATE SET
                external_user_id = EXCLUDED.external_user_id,
                access_token = EXCLUDED.access_token,
                refresh_token = COALESCE(EXCLUDED.refresh_token, integrations.refresh_token),
                expires_at = EXCLUDED.expires_at,
                scope = EXCLUDED.scope,
                connected_at = NOW()
             RETURNING connected_at",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(uid)
        .bind(STRAVA_PROVIDER.to_string())
        .bind(athlete_id.clone())
        .bind(access_token)
        .bind(refresh_token)
        .bind(expires_at)
        .bind(scope)
        .select_one()
        .await;

    match saved {
        Ok(Some(row)) => {
            let connected_at: Option<Timestamp> = row.try_get("connected_at").ok();
            api::ok(json!({
                "provider": STRAVA_PROVIDER,
                "connected": true,
                "externalUserId": athlete_id,
                "connectedAt": connected_at.as_ref().map(format_timestamp),
            }))
        }
        Ok(None) => api::server_error(locale.message("integration_save_failed"), request_id),
        Err(err) => api::db_error(err, request_id),
    }
}

fn integration_exchange_failed(locale: Locale, request_id: Option<&str>) -> Response {
    api::error(
        http::StatusCode::BAD_GATEWAY,
        "INTEGRATION_EXCHANGE_FAILED",
        locale.message("integration_exchange_failed"),
        None,
        request_id,
    )
}

pub async fn sync(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let cfg = config();
    if cfg.strava_client_id.is_empty() || cfg.strava_client_secret.is_empty() {
        return not_configured(locale, request_id);
    }
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let integration = match conn
        .query(
            "SELECT access_token, refresh_token, expires_at FROM integrations WHERE uid = $1 AND provider = $2 LIMIT 1",
        )
        .bind(uid.clone())
        .bind(STRAVA_PROVIDER.to_string())
        .select_one()
        .await
    {
        Ok(Some(row)) => row,
        Ok(None) => {
            return api::error(
                http::StatusCode::CONFLICT,
                "INTEGRATION_NOT_CONNECTED",
                locale.message("integration_not_connected"),
                None,
                request_id,
            );
        }
        Err(err) => return api::db_error(err, request_id),
    };

    let mut access_token: String = integration.try_get("access_token").unwrap_or_default();
    let refresh_token: Option<String> = integration.try_get("refresh_token").ok();
    let expires_at: Option<Timestamp> = integration.try_get("expires_at").ok();

    if expires_at.map(|expiry| expiry <= Timestamp::now()).unwrap_or(false) {
        let Some(refresh_token) = refresh_token else {
            return api::error(
                http::StatusCode::CONFLICT,
                "INTEGRATION_RECONNECT_REQUIRED",
                locale.message("integration_reconnect_required"),
                None,
                request_id,
            );
        };
        let client = reqwest::Client::new();
        let response = client
            .post("https://www.strava.com/oauth/token")
            .form(&[
                ("client_id", cfg.strava_client_id.as_str()),
                ("client_secret", cfg.strava_client_secret.as_str()),
                ("refresh_token", refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .send()
            .await;
        let body: Value = match response {
            Ok(response) if response.status().is_success() => response.json().await.unwrap_or(Value::Null),
            _ => Value::Null,
        };
        let refreshed = body["access_token"].as_str().unwrap_or_default().to_string();
        if refreshed.is_empty() {
            return api::error(
                http::StatusCode::BAD_GATEWAY,
                "INTEGRATION_REFRESH_FAILED",
                locale.message("integration_refresh_failed"),
                None,
                request_id,
            );
        }
        access_token = refreshed.clone();
        let new_expiry = body["expires_at"]
            .as_i64()
            .and_then(|value| Timestamp::from_second(value).ok());
        let _ = conn
            .query("UPDATE integrations SET access_token = $1, expires_at = $2 WHERE uid = $3 AND provider = $4")
            .bind(refreshed)
            .bind(new_expiry)
            .bind(uid.clone())
            .bind(STRAVA_PROVIDER.to_string())
            .statement()
            .await;
    }

    let client = reqwest::Client::new();
    let response = client
        .get("https://www.strava.com/api/v3/athlete/activities?per_page=30")
        .bearer_auth(&access_token)
        .send()
        .await;
    let activities: Value = match response {
        Ok(response) if response.status().is_success() => response.json().await.unwrap_or(Value::Array(vec![])),
        _ => {
            return api::error(
                http::StatusCode::BAD_GATEWAY,
                "INTEGRATION_SYNC_FAILED",
                locale.message("integration_sync_failed"),
                None,
                request_id,
            );
        }
    };
    let items = activities.as_array().cloned().unwrap_or_default();

    let mut imported = 0;
    for item in &items {
        let external_id = item["id"].as_i64().map(|id| format!("strava-{id}"));
        let Some(external_id) = external_id else { continue };
        let kind = map_kind(item["sport_type"].as_str().or(item["type"].as_str()).unwrap_or("other"));
        let title = item["name"]
            .as_str()
            .unwrap_or(locale.message("activity_synced_title"))
            .to_string();
        let started_at = item["start_date"]
            .as_str()
            .and_then(crate::http::db::parse_timestamp)
            .unwrap_or_else(Timestamp::now);
        let moving = item["moving_time"].as_i64().unwrap_or(0);
        let elapsed = item["elapsed_time"].as_i64().unwrap_or(moving);
        let duration_minutes = ((if moving > 0 { moving } else { elapsed }) / 60).max(1) as i32;
        let calories = item["calories"].as_f64().unwrap_or((duration_minutes as f64) * 6.0);
        let average_heart_rate = item["average_heartrate"].as_f64().map(|value| value.round() as i32);

        let result = conn
            .query(
                "INSERT INTO activities (id, uid, kind, title, started_at, duration_minutes, calories, average_heart_rate, source, external_id)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'activity_sync',$9)
                 ON CONFLICT (uid, external_id) WHERE external_id IS NOT NULL DO NOTHING",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(uid.clone())
            .bind(kind)
            .bind(title)
            .bind(started_at)
            .bind(duration_minutes)
            .bind(calories)
            .bind(average_heart_rate)
            .bind(external_id)
            .statement()
            .await;
        if let Ok(result) = result
            && result.rows_affected() > 0
        {
            imported += 1;
        }
    }

    let synced_at = Timestamp::now();
    let _ = conn
        .query("UPDATE integrations SET last_synced_at = $1 WHERE uid = $2 AND provider = $3")
        .bind(synced_at)
        .bind(uid)
        .bind(STRAVA_PROVIDER.to_string())
        .statement()
        .await;

    api::ok(json!({
        "provider": STRAVA_PROVIDER,
        "fetched": items.len(),
        "imported": imported,
        "lastSyncedAt": format_timestamp(&synced_at),
    }))
}

fn map_kind(value: &str) -> String {
    match value {
        "Run" | "TrailRun" | "VirtualRun" => "running",
        "Ride" | "VirtualRide" | "EBikeRide" | "GravelRide" => "cycling",
        "Swim" => "swimming",
        "Walk" | "Hike" => "walking",
        "WeightTraining" | "Workout" | "Crossfit" => "strength",
        "Yoga" => "yoga",
        _ => "other",
    }
    .to_string()
}

pub async fn disconnect(request: Request) -> Response {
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

    match conn
        .query("DELETE FROM integrations WHERE uid = $1 AND provider = $2")
        .bind(uid)
        .bind(STRAVA_PROVIDER.to_string())
        .delete()
        .await
    {
        Ok(_) => api::ok(json!({ "provider": STRAVA_PROVIDER, "connected": false })),
        Err(err) => api::db_error(err, request_id),
    }
}
