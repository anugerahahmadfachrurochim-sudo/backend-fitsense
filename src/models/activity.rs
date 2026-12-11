use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityRecord {
    pub id: String,
    pub uid: String,
    pub kind: String,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub calories: f64,
    pub average_heart_rate: Option<i32>,
    pub source: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ActivityLogInput {
    pub kind: String,
    pub activity_type: Option<String>,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub calories: Option<f64>,
    pub average_heart_rate: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityOverview {
    pub total_minutes: i32,
    pub calories: f64,
    pub activities: Vec<ActivityRecordResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityRecordResponse {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub started_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub calories: f64,
    pub average_heart_rate: Option<i32>,
    pub source: String,
}
