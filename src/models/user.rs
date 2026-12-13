use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub uid: String,
    pub email: String,
    pub email_verified: bool,
    pub first_name: String,
    pub middle_name: Option<String>,
    pub last_name: String,
    pub full_name: String,
    pub username: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    pub gender: Option<String>,
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
    pub activity_level: Option<String>,
    pub goal: Option<String>,
    pub locale: String,
    pub units: String,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
    pub profile_completion: i32,
    pub profile_completed_at: Option<String>,
    pub last_login_at: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct UserInput {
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

impl User {
    pub fn build_full_name(first: &str, middle: Option<&str>, last: &str) -> String {
        [
            Some(first.trim()),
            middle.map(str::trim).filter(|s| !s.is_empty()),
            Some(last.trim()),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
    }

    pub fn completion_percent(input: &UserInput) -> i32 {
        let checks = [
            !input.first_name.trim().is_empty(),
            !input.last_name.trim().is_empty(),
            input
                .username
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some(),
            input
                .gender
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some(),
            input.height_cm.unwrap_or(0.0) > 0.0,
            input.weight_kg.unwrap_or(0.0) > 0.0,
            input
                .activity_level
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_some(),
            input.goal.as_deref().map(str::trim).filter(|s| !s.is_empty()).is_some(),
        ];
        let done = checks.into_iter().filter(|v| *v).count() as i32;
        ((done as f64 / 8.0) * 100.0).round() as i32
    }

    pub fn from_input(uid: &str, email_verified: bool, input: UserInput) -> Self {
        let full_name = Self::build_full_name(&input.first_name, input.middle_name.as_deref(), &input.last_name);
        let profile_completion = Self::completion_percent(&input);
        let now = Some(Utc::now().to_rfc3339());
        Self {
            uid: uid.to_string(),
            email: input.email.trim().to_lowercase(),
            email_verified,
            first_name: input.first_name.trim().to_string(),
            middle_name: input
                .middle_name
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            last_name: input.last_name.trim().to_string(),
            full_name,
            username: input.username.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            birth_place: input
                .birth_place
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            birth_date: input.birth_date.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            gender: input.gender.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            height_cm: input.height_cm,
            weight_kg: input.weight_kg,
            activity_level: input
                .activity_level
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            goal: input.goal.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            locale: input.locale.unwrap_or_else(|| "id".to_string()),
            units: input.units.unwrap_or_else(|| "metric".to_string()),
            bio: input.bio.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            avatar_url: input.avatar_url.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            profile_completion,
            profile_completed_at: if profile_completion >= 100 { now.clone() } else { None },
            last_login_at: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        }
    }
}
