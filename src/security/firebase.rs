use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use jsonwebtoken::{DecodingKey, decode, decode_header, Algorithm, Validation};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct FirebaseClaims {
    pub sub: String,
    pub aud: String,
    pub iss: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub email_verified: Option<bool>,
    #[serde(default)]
    pub user_id: Option<String>,
}

#[derive(Clone)]
pub struct FirebaseVerifier {
    project_id: String,
    issuer: String,
    jwks_url: String,
    skip_verification: bool,
    dev_uid: String,
    cache: Arc<Mutex<JwksCache>>,
    http: reqwest::Client,
}

#[derive(Default)]
struct JwksCache {
    keys: HashMap<String, DecodingKey>,
    fetched_at: Option<Instant>,
}

impl FirebaseVerifier {
    pub fn from_env() -> Self {
        let project_id = std::env::var("FIREBASE_PROJECT_ID").unwrap_or_else(|_| "fitsense-f48dc".to_string());
        let issuer = std::env::var("FIREBASE_ISSUER").unwrap_or_else(|_| format!("https://securetoken.google.com/{project_id}"));
        let jwks_url = std::env::var("FIREBASE_JWKS_URL").unwrap_or_else(|_| {
            "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com".to_string()
        });
        Self {
            project_id,
            issuer,
            jwks_url,
            skip_verification: std::env::var("AUTH_SKIP_VERIFICATION").map(|v| v == "true" || v == "1").unwrap_or(false),
            dev_uid: std::env::var("AUTH_DEV_UID").unwrap_or_else(|_| "dev-user".to_string()),
            cache: Arc::new(Mutex::new(JwksCache::default())),
            http: reqwest::Client::new(),
        }
    }

    pub fn skip_verification(&self) -> bool { self.skip_verification }
    pub fn dev_uid(&self) -> &str { &self.dev_uid }
}
