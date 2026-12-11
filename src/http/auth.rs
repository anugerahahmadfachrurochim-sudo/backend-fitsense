use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

use crate::http::api;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirebaseClaims {
    pub sub: String,
    pub email: Option<String>,
    #[serde(default)]
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub picture: Option<String>,
    pub aud: Option<String>,
    pub iss: Option<String>,
    pub exp: Option<usize>,
    pub iat: Option<usize>,
    pub user_id: Option<String>,
}

#[derive(Clone)]
struct FirebaseConfig {
    project_id: String,
    jwks_url: String,
    issuer: String,
    skip_verification: bool,
    dev_uid: String,
}

fn firebase_config() -> FirebaseConfig {
    let config = laravel::config();
    let section = config.section::<crate::config::fitsense::Fitsense>();
    FirebaseConfig {
        jwks_url: section.firebase_jwks_url.clone(),
        issuer: section.firebase_issuer.clone(),
        skip_verification: section.auth_skip_verification,
        dev_uid: section.auth_dev_uid.clone(),
        project_id: section.firebase_project_id.clone(),
    }
}

struct JwksCache {
    fetched_at: Instant,
    jwks: JwkSet,
}
static JWKS_CACHE: OnceLock<RwLock<Option<JwksCache>>> = OnceLock::new();
fn cache() -> &'static RwLock<Option<JwksCache>> {
    JWKS_CACHE.get_or_init(|| RwLock::new(None))
}

/// Verify the Firebase bearer token and return its claims.
pub async fn authenticate(request: &Request) -> Result<FirebaseClaims, Response> {
    authenticate_parts(request.bearer_token(), request.id()).await
}

/// Verify the Firebase bearer token from raw headers, for handlers that only
/// take extractors (the body-reading extractor must be the last argument).
pub async fn authenticate_headers(headers: &http::HeaderMap) -> Result<FirebaseClaims, Response> {
    let token = headers
        .get(http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let request_id = headers.get("x-request-id").and_then(|value| value.to_str().ok());
    authenticate_parts(token, request_id).await
}

async fn authenticate_parts(token: Option<&str>, request_id: Option<&str>) -> Result<FirebaseClaims, Response> {
    let cfg = firebase_config();

    if cfg.skip_verification {
        let uid = token.filter(|t| *t != "dev").unwrap_or(cfg.dev_uid.trim()).to_string();
        let uid = if uid.is_empty() { "dev-user".to_string() } else { uid };
        return Ok(FirebaseClaims {
            sub: uid.clone(),
            email: None,
            email_verified: Some(true),
            name: Some("Dev User".to_string()),
            picture: None,
            aud: Some(cfg.project_id),
            iss: Some(cfg.issuer),
            exp: None,
            iat: None,
            user_id: Some(uid),
        });
    }

    let token = token.ok_or_else(|| api::unauthenticated("missing bearer token", request_id))?;
    let claims = verify_firebase_token(token, &cfg)
        .await
        .map_err(|_| api::unauthenticated("invalid authentication token", request_id))?;
    if claims.sub.trim().is_empty() {
        return Err(api::unauthenticated("invalid authentication token", request_id));
    }
    Ok(claims)
}

pub fn require_uid(claims: &FirebaseClaims) -> String {
    if !claims.sub.trim().is_empty() {
        claims.sub.clone()
    } else {
        claims.user_id.clone().unwrap_or_default()
    }
}

async fn verify_firebase_token(token: &str, cfg: &FirebaseConfig) -> Result<FirebaseClaims, String> {
    let header = decode_header(token).map_err(|e| e.to_string())?;
    let kid = header.kid.ok_or_else(|| "missing kid".to_string())?;
    let jwks = get_jwks(cfg).await?;
    let jwk = jwks.find(&kid).ok_or_else(|| "unknown kid".to_string())?;
    let key = DecodingKey::from_jwk(jwk).map_err(|e| e.to_string())?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[cfg.project_id.as_str()]);
    validation.set_issuer(&[cfg.issuer.as_str()]);
    validation.validate_exp = true;

    let data = decode::<FirebaseClaims>(token, &key, &validation).map_err(|e| e.to_string())?;
    Ok(data.claims)
}

async fn get_jwks(cfg: &FirebaseConfig) -> Result<JwkSet, String> {
    {
        let guard = cache().read().unwrap();
        if let Some(cached) = guard.as_ref()
            && cached.fetched_at.elapsed() < Duration::from_secs(60 * 60)
        {
            return Ok(cached.jwks.clone());
        }
    }
    let resp = reqwest::get(&cfg.jwks_url).await.map_err(|e| e.to_string())?;
    let jwks = resp.json::<JwkSet>().await.map_err(|e| e.to_string())?;
    let mut guard = cache().write().unwrap();
    *guard = Some(JwksCache {
        fetched_at: Instant::now(),
        jwks: jwks.clone(),
    });
    Ok(jwks)
}
