use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Fitsense {
    #[env("FIREBASE_PROJECT_ID", default = "fitsense-f48dc")]
    pub firebase_project_id: String,

    #[env(
        "FIREBASE_JWKS_URL",
        default = "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com"
    )]
    pub firebase_jwks_url: String,

    #[env("FIREBASE_ISSUER", default = "https://securetoken.google.com/fitsense-f48dc")]
    pub firebase_issuer: String,

    #[env("AUTH_SKIP_VERIFICATION", default = false)]
    pub auth_skip_verification: bool,

    #[env("AUTH_DEV_UID", default = "dev-user")]
    pub auth_dev_uid: String,

    #[env("SUPABASE_URL", default = "")]
    pub supabase_url: String,

    #[env("SUPABASE_SERVICE_ROLE_KEY", default = "")]
    pub supabase_service_role_key: String,

    // Strava OAuth + sync. Empty values disable the integration.
    #[env("STRAVA_CLIENT_ID", default = "")]
    pub strava_client_id: String,

    #[env("STRAVA_CLIENT_SECRET", default = "")]
    pub strava_client_secret: String,

    #[env("STRAVA_REDIRECT_URI", default = "fitsense://strava")]
    pub strava_redirect_uri: String,
}
