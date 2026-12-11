//! Transparent logistic screening models. They turn routine measurements
//! into a 0-100 risk index with the contributing factors spelled out. They
//! are decision support, not diagnostic models, and are not trained on
//! patient data.

use serde::Serialize;

use super::vitals::{Profile, Vitals, bmi};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RiskScore {
    pub kind: String,
    pub score: i32,
    pub level: String,
    pub factors: Vec<String>,
}

fn level(score: i32) -> &'static str {
    match score {
        s if s < 25 => "low",
        s if s < 50 => "moderate",
        s if s < 75 => "high",
        _ => "very_high",
    }
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

pub fn cardiovascular_risk(profile: &Profile, vitals: &Vitals) -> RiskScore {
    let bmi_value = bmi(profile.weight_kg, profile.height_cm);
    let systolic = vitals.systolic.unwrap_or(120.0);
    let resting = vitals.resting_heart_rate.or(vitals.heart_rate).unwrap_or(70.0);
    let sex = if profile.gender == "male" { 0.45 } else { 0.0 };
    let activity = (vitals.weekly_active_minutes as f64 / 60.0).min(10.0);

    let z = -6.2 + 0.055 * profile.age as f64 + 0.035 * systolic + 0.014 * resting + 0.10 * bmi_value + sex
        - 0.08 * activity;
    let score = (sigmoid(z) * 100.0).round() as i32;

    let mut factors = Vec::new();
    if profile.age >= 45 {
        factors.push(format!("Usia {} tahun", profile.age));
    }
    if systolic >= 130.0 {
        factors.push(format!("Tekanan sistolik {:.0} mmHg", systolic));
    }
    if resting >= 80.0 {
        factors.push(format!("Denyut istirahat {:.0} bpm", resting));
    }
    if bmi_value >= 25.0 {
        factors.push(format!("BMI {:.1}", bmi_value));
    }
    if vitals.weekly_active_minutes < 150 {
        factors.push(format!(
            "Aktivitas mingguan {} menit (target 150)",
            vitals.weekly_active_minutes
        ));
    }

    RiskScore {
        kind: "cardiovascular".to_string(),
        score,
        level: level(score).to_string(),
        factors,
    }
}

pub fn diabetes_risk(profile: &Profile, vitals: &Vitals) -> RiskScore {
    let bmi_value = bmi(profile.weight_kg, profile.height_cm);
    let glucose = vitals.blood_glucose.unwrap_or(90.0);
    let activity = (vitals.weekly_active_minutes as f64 / 60.0).min(10.0);
    let sex = if profile.gender == "male" { 0.3 } else { 0.0 };

    let z = -5.8 + 0.04 * profile.age as f64 + 0.03 * glucose + 0.11 * bmi_value + sex - 0.07 * activity;
    let score = (sigmoid(z) * 100.0).round() as i32;

    let mut factors = Vec::new();
    if glucose >= 100.0 {
        factors.push(format!("Gula darah {:.0} mg/dL", glucose));
    }
    if bmi_value >= 25.0 {
        factors.push(format!("BMI {:.1}", bmi_value));
    }
    if profile.age >= 45 {
        factors.push(format!("Usia {} tahun", profile.age));
    }
    if vitals.weekly_active_minutes < 150 {
        factors.push("Aktivitas fisik di bawah rekomendasi".to_string());
    }

    RiskScore {
        kind: "diabetes".to_string(),
        score,
        level: level(score).to_string(),
        factors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile {
            age: 50,
            gender: "male".to_string(),
            height_cm: 175.0,
            weight_kg: 95.0,
            activity_level: "sedentary".to_string(),
        }
    }

    #[test]
    fn risk_scores_are_bounded_percentages() {
        let vitals = Vitals {
            systolic: Some(160.0),
            blood_glucose: Some(140.0),
            resting_heart_rate: Some(90.0),
            ..Default::default()
        };
        let cardio = cardiovascular_risk(&profile(), &vitals);
        let diabetes = diabetes_risk(&profile(), &vitals);
        assert!((0..=100).contains(&cardio.score));
        assert!((0..=100).contains(&diabetes.score));
        assert!(!cardio.factors.is_empty());
        assert!(!diabetes.factors.is_empty());
    }

    #[test]
    fn an_active_lean_person_scores_lower() {
        let high = cardiovascular_risk(
            &profile(),
            &Vitals {
                systolic: Some(170.0),
                resting_heart_rate: Some(95.0),
                ..Default::default()
            },
        );
        let low = cardiovascular_risk(
            &Profile {
                age: 25,
                weight_kg: 65.0,
                ..profile()
            },
            &Vitals {
                systolic: Some(115.0),
                resting_heart_rate: Some(58.0),
                weekly_active_minutes: 300,
                ..Default::default()
            },
        );
        assert!(low.score < high.score);
    }
}
