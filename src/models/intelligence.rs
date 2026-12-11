use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum IntelligenceStatus {
    Ok,
    InsufficientData,
    Stale,
    Invalid,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DataQuality {
    High,
    Medium,
    Low,
    Insufficient,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IntelligenceResult {
    pub result: serde_json::Value,
    pub status: IntelligenceStatus,
    pub confidence: f64,
    pub data_quality: DataQuality,
    pub sources: Vec<String>,
    pub observed_at: Option<String>,
    pub generated_at: String,
    pub model_version: Option<String>,
    pub rule_version: Option<String>,
    pub explanation_keys: Vec<String>,
    pub limitation_keys: Vec<String>,
    pub safety_flag_keys: Vec<String>,
}

impl IntelligenceResult {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(0.0..=1.0).contains(&self.confidence) {
            return Err("confidence must be between 0 and 1");
        }
        if self.generated_at.trim().is_empty() {
            return Err("generated_at is required");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_out_of_range_confidence() {
        let result = IntelligenceResult {
            result: serde_json::json!({}),
            status: IntelligenceStatus::Ok,
            confidence: 1.2,
            data_quality: DataQuality::High,
            sources: vec![],
            observed_at: None,
            generated_at: "2026-12-11T00:00:00Z".to_string(),
            model_version: None,
            rule_version: Some("rules-v1".to_string()),
            explanation_keys: vec![],
            limitation_keys: vec![],
            safety_flag_keys: vec![],
        };

        assert_eq!(result.validate(), Err("confidence must be between 0 and 1"));
    }
}
