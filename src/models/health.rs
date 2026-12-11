use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthMeasurement {
    pub id: String,
    pub uid: String,
    pub metric: String, // heart_rate
    pub value: f64,
    pub unit: String,   // bpm
    pub source: String, // manual
    pub recorded_at: DateTime<Utc>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct HealthMeasurementInput {
    pub metric: String,
    pub value: f64,
    pub unit: String,
    pub source: Option<String>,
    pub recorded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthAlert {
    pub id: String,
    pub uid: String,
    pub category: String,
    pub severity: String, // info|normal|high|emergency
    pub title: String,
    pub message: String,
    pub recommended_action: String,
    pub disclaimer: String,
    pub detected_at: DateTime<Utc>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthSummary {
    pub date: DateTime<Utc>,
    pub resting_heart_rate: Option<i32>,
    pub average_heart_rate: Option<i32>,
    pub min_heart_rate: Option<i32>,
    pub max_heart_rate: Option<i32>,
    pub readings_count: i32,
    pub source: String,
    pub last_measured_at: Option<DateTime<Utc>>,
    pub alerts: Vec<HealthAlertResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthAlertResponse {
    pub id: String,
    pub category: String,
    pub severity: String,
    pub title: String,
    pub message: String,
    pub recommended_action: String,
    pub disclaimer: String,
    pub detected_at: Option<DateTime<Utc>>,
}
