use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Insight {
    pub id: String,
    pub uid: String,
    pub category: String,
    pub priority: String,
    pub title: String,
    pub summary: String,
    pub evidence: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub disclaimer: String,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightFeed {
    pub items: Vec<InsightResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightResponse {
    pub id: String,
    pub category: String,
    pub priority: String,
    pub title: String,
    pub summary: String,
    pub evidence: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub disclaimer: String,
    pub model_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<DateTime<Utc>>,
}
