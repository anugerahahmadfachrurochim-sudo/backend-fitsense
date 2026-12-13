use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::default_connection;
use crate::http::idempotency::{self, IdempotencyOutcome};
use crate::localization::Locale;
use crate::models::{User, UserInput};

#[laravel::input]
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProfilePayload {
    pub email: String,
    pub first_name: String,
    pub middle_name: Option<String>,
    pub last_name: String,
    pub username: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    pub gender: Option<String>,
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
    pub activity_level: Option<String>,
    pub goal: Option<String>,
    pub locale: Option<String>,
    pub units: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

fn validate_payload(p: &ProfilePayload) -> Result<(), (&'static str, &'static str)> {
    if p.first_name.trim().is_empty() {
        return Err(("firstName", "validation_first_name_required"));
    }
    if p.last_name.trim().is_empty() {
        return Err(("lastName", "validation_last_name_required"));
    }
    if let Some(h) = p.height_cm
        && !(80.0..=250.0).contains(&h)
    {
        return Err(("heightCm", "validation_height_range"));
    }
    if let Some(w) = p.weight_kg
        && !(20.0..=300.0).contains(&w)
    {
        return Err(("weightKg", "validation_weight_range"));
    }
    if let Some(bd) = p.birth_date.as_deref() {
        let bd = bd.trim();
        if !bd.is_empty() {
            let parsed = bd
                .parse::<Date>()
                .map_err(|_| ("birthDate", "validation_birth_date_invalid"))?;
            if parsed > laravel::time::today() {
                return Err(("birthDate", "validation_birth_date_future"));
            }
        }
    }
    if let Some(g) = p.gender.as_deref() {
        let g = g.trim();
        if !g.is_empty() && !["male", "female", "other"].contains(&g) {
            return Err(("gender", "validation_gender"));
        }
    }
    if let Some(u) = p.units.as_deref() {
        let u = u.trim();
        if !u.is_empty() && !["metric", "imperial"].contains(&u) {
            return Err(("units", "validation_units"));
        }
    }
    if let Some(a) = p.activity_level.as_deref() {
        let a = a.trim();
        if !a.is_empty() && !["sedentary", "low", "moderate", "active", "extreme"].contains(&a) {
            return Err(("activityLevel", "validation_activity_level"));
        }
    }
    if let Some(g) = p.goal.as_deref() {
        let g = g.trim();
        if !g.is_empty() && !["lose_weight", "maintain", "build_muscle", "endurance", "general_health"].contains(&g) {
            return Err(("goal", "validation_fitness_goal"));
        }
    }
    if let Some(l) = p.locale.as_deref() {
        let l = l.trim();
        if !l.is_empty() && !["id", "en"].contains(&l) {
            return Err(("locale", "validation_locale"));
        }
    }
    if let Some(bio) = p.bio.as_deref()
        && bio.chars().count() > 500
    {
        return Err(("bio", "validation_bio_length"));
    }
    if let Some(avatar) = p.avatar_url.as_deref() {
        let avatar = avatar.trim();
        if !avatar.is_empty() {
            let data_uri = [
                "data:image/png;base64,",
                "data:image/jpeg;base64,",
                "data:image/webp;base64,",
            ]
            .iter()
            .any(|prefix| avatar.starts_with(prefix));
            if !data_uri && !avatar.starts_with("https://") {
                return Err(("avatarUrl", "validation_avatar_url"));
            }
            if avatar.len() > 512_000 {
                return Err(("avatarUrl", "validation_avatar_size"));
            }
        }
    }
    Ok(())
}

fn to_input(p: ProfilePayload, fallback_email: Option<String>) -> UserInput {
    UserInput {
        email: if p.email.trim().is_empty() {
            fallback_email.unwrap_or_default()
        } else {
            p.email
        },
        first_name: p.first_name,
        middle_name: p.middle_name,
        last_name: p.last_name,
        username: p.username,
        birth_place: p.birth_place,
        birth_date: p.birth_date,
        gender: p.gender,
        height_cm: p.height_cm,
        weight_kg: p.weight_kg,
        activity_level: p.activity_level,
        goal: p.goal,
        locale: p.locale,
        units: p.units,
        bio: p.bio,
        avatar_url: p.avatar_url,
    }
}

fn row_to_user(row: &laravel::db::Row) -> Result<User, laravel::Error> {
    Ok(User {
        uid: row.try_get("uid")?,
        email: row.try_get("email")?,
        email_verified: row.try_get("email_verified")?,
        first_name: row.try_get("first_name")?,
        middle_name: row.try_get("middle_name")?,
        last_name: row.try_get("last_name")?,
        full_name: row.try_get("full_name")?,
        username: row.try_get("username")?,
        birth_place: row.try_get("birth_place")?,
        birth_date: row.try_get("birth_date")?,
        gender: row.try_get("gender")?,
        height_cm: row.try_get("height_cm")?,
        weight_kg: row.try_get("weight_kg")?,
        activity_level: row.try_get("activity_level")?,
        goal: row.try_get("goal")?,
        locale: row.try_get::<String>("locale").unwrap_or_else(|_| "id".to_string()),
        units: row.try_get::<String>("units").unwrap_or_else(|_| "metric".to_string()),
        bio: row.try_get("bio")?,
        avatar_url: row.try_get("avatar_url")?,
        profile_completion: row.try_get::<i32>("profile_completion").unwrap_or(0),
        profile_completed_at: row.try_get("profile_completed_at")?,
        last_login_at: row.try_get("last_login_at")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

const SHOW_SQL: &str = "SELECT uid,email,email_verified,first_name,middle_name,last_name,full_name,username,\
birth_place,birth_date::text AS birth_date,gender,height_cm,weight_kg,activity_level,goal,locale,units,bio,avatar_url,\
profile_completion,profile_completed_at::text AS profile_completed_at,last_login_at::text AS last_login_at,\
created_at::text AS created_at,updated_at::text AS updated_at FROM users WHERE uid = $1 LIMIT 1";

const UPSERT_SQL: &str = r#"
INSERT INTO users (
    uid, email, email_verified, first_name, middle_name, last_name, full_name, username,
    birth_place, birth_date, gender, height_cm, weight_kg, activity_level, goal, locale, units, bio, avatar_url,
    profile_completion, profile_completed_at, last_login_at, created_at, updated_at
) VALUES (
    $1,$2,$3,$4,$5,$6,$7,$8,$9,$10::date,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,
    $21::timestamptz,$22::timestamptz,NOW(),NOW()
)
ON CONFLICT (uid) DO UPDATE SET
    email = EXCLUDED.email,
    email_verified = EXCLUDED.email_verified,
    first_name = EXCLUDED.first_name,
    middle_name = EXCLUDED.middle_name,
    last_name = EXCLUDED.last_name,
    full_name = EXCLUDED.full_name,
    username = EXCLUDED.username,
    birth_place = EXCLUDED.birth_place,
    birth_date = EXCLUDED.birth_date,
    gender = EXCLUDED.gender,
    height_cm = EXCLUDED.height_cm,
    weight_kg = EXCLUDED.weight_kg,
    activity_level = EXCLUDED.activity_level,
    goal = EXCLUDED.goal,
    locale = EXCLUDED.locale,
    units = EXCLUDED.units,
    bio = EXCLUDED.bio,
    avatar_url = EXCLUDED.avatar_url,
    profile_completion = EXCLUDED.profile_completion,
    profile_completed_at = COALESCE(users.profile_completed_at, EXCLUDED.profile_completed_at),
    last_login_at = NOW(),
    updated_at = NOW()
RETURNING uid,email,email_verified,first_name,middle_name,last_name,full_name,username,
birth_place,birth_date::text AS birth_date,gender,height_cm,weight_kg,activity_level,goal,locale,units,bio,avatar_url,
profile_completion,profile_completed_at::text AS profile_completed_at,last_login_at::text AS last_login_at,
created_at::text AS created_at,updated_at::text AS updated_at
"#;

pub async fn show(request: Request) -> Response {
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

    let row = conn.query(SHOW_SQL).bind(uid).select_one().await;

    match row {
        Ok(Some(row)) => match row_to_user(&row) {
            Ok(user) => api::ok(user),
            Err(err) => api::db_error(err, request_id),
        },
        Ok(None) => api::not_found(locale.message("not_found_user"), request_id),
        Err(err) => api::db_error(err, request_id),
    }
}

pub async fn upsert(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let payload: ProfilePayload = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if let Err((field, key)) = validate_payload(&payload) {
        return api::validation_error(field, locale.message(key), request_id);
    }

    let uid = require_uid(&claims);
    let email_verified = claims.email_verified.unwrap_or(false);
    let idempotency_key = request.header("idempotency-key").map(str::to_string);
    let hash = idempotency::request_hash(&serde_json::to_value(&payload).unwrap_or_default());
    let input = to_input(payload, claims.email.clone());
    let user = User::from_input(&uid, email_verified, input);

    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    if let Some(key) = idempotency_key.as_deref() {
        match idempotency::begin(&conn, &uid, key, &hash).await {
            Ok(IdempotencyOutcome::Replay(body)) => return api::replay(&body),
            Ok(IdempotencyOutcome::Conflict) => {
                return api::conflict(
                    "IDEMPOTENCY_KEY_REUSED",
                    locale.message("idempotency_key_reused"),
                    request_id,
                );
            }
            Ok(IdempotencyOutcome::Fresh) => {}
            Err(err) => return api::db_error(err, request_id),
        }
    }

    let row = conn
        .query(UPSERT_SQL)
        .bind(user.uid.clone())
        .bind(user.email.clone())
        .bind(user.email_verified)
        .bind(user.first_name.clone())
        .bind(user.middle_name.clone())
        .bind(user.last_name.clone())
        .bind(user.full_name.clone())
        .bind(user.username.clone())
        .bind(user.birth_place.clone())
        .bind(user.birth_date.clone())
        .bind(user.gender.clone())
        .bind(user.height_cm)
        .bind(user.weight_kg)
        .bind(user.activity_level.clone())
        .bind(user.goal.clone())
        .bind(user.locale.clone())
        .bind(user.units.clone())
        .bind(user.bio.clone())
        .bind(user.avatar_url.clone())
        .bind(user.profile_completion)
        .bind(user.profile_completed_at.clone())
        .bind(user.last_login_at.clone())
        .select_one()
        .await;

    let user = match row {
        Ok(Some(row)) => match row_to_user(&row) {
            Ok(user) => user,
            Err(err) => return api::db_error(err, request_id),
        },
        Ok(None) => return api::server_error("profile upsert returned no row", request_id),
        Err(err) => return api::db_error(err, request_id),
    };

    if let Some(key) = idempotency_key.as_deref()
        && let Err(err) = idempotency::store(&conn, &uid, key, &hash, &api::body_of(&user)).await
    {
        return api::db_error(err, request_id);
    }

    api::ok(user)
}
