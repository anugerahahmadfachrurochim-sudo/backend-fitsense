use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressDay {
    pub date: DateTime<Utc>,
    pub active_minutes: i32,
    pub calories_burned: f64,
    pub goal_percent: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressOverview {
    pub consistency_percent: i32,
    pub completed_workouts: i32,
    pub calories_burned: f64,
    pub active_days: i32,
    pub days: Vec<ProgressDay>,
}
