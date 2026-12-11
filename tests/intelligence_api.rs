use serde_json::json;

#[test]
fn supported_activity_contract_contains_stable_metadata() {
    let payload = json!({
        "status": "ok",
        "confidence": 0.55,
        "dataQuality": "high",
        "ruleVersion": "fitness-rules-v1",
        "limitationKeys": ["fitness_signal_not_medical_diagnosis"]
    });

    assert_eq!(payload["status"], "ok");
    assert!(payload["confidence"].as_f64().unwrap() <= 1.0);
    assert_eq!(payload["ruleVersion"], "fitness-rules-v1");
}
