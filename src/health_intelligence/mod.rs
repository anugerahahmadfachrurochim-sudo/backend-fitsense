//! Health Intelligence: screening summaries from measurements, body data,
//! and symptom reports. Everything here is explainable and deterministic;
//! nothing is a medical diagnosis.

pub mod risk;
pub mod symptoms;
pub mod vitals;

use serde::Serialize;

pub use risk::{RiskScore, cardiovascular_risk, diabetes_risk};
pub use vitals::{Profile, Vitals, bmi, bmi_category, ideal_weight_range, max_heart_rate};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub system: String,
    pub organ: String,
    pub status: String,
    pub signals: Vec<String>,
    pub advice: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthAssessment {
    pub bmi: f64,
    pub bmi_category: String,
    pub ideal_weight: IdealWeight,
    pub heart_rate: HeartRateSummary,
    pub blood_pressure: BloodPressureSummary,
    pub blood_glucose: BloodGlucoseSummary,
    pub oxygen_saturation: OxygenSummary,
    pub body_temperature: TemperatureSummary,
    pub risks: Vec<RiskScore>,
    pub systems: Vec<SystemStatus>,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub disclaimer: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdealWeight {
    pub min_kg: f64,
    pub max_kg: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeartRateSummary {
    pub latest_bpm: Option<i32>,
    pub resting_bpm: Option<i32>,
    pub status: String,
    pub max_bpm: i32,
    pub zones: Vec<HeartRateZone>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeartRateZone {
    pub name: String,
    pub min_bpm: i32,
    pub max_bpm: i32,
    pub purpose: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloodPressureSummary {
    pub systolic: Option<i32>,
    pub diastolic: Option<i32>,
    pub category: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BloodGlucoseSummary {
    pub value_mg_dl: Option<i32>,
    pub category: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OxygenSummary {
    pub percent: Option<i32>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureSummary {
    pub celsius: Option<f64>,
    pub status: String,
}

fn bmi_label(category: &str) -> &'static str {
    match category {
        "underweight" => "Berat badan kurang",
        "ideal" => "Berat badan ideal",
        "overweight" => "Berat badan berlebih",
        "obese" => "Obesitas",
        _ => "Belum ada data",
    }
}

fn bp_label(category: &str) -> &'static str {
    match category {
        "normal" => "Normal",
        "elevated" => "Sedikit tinggi",
        "stage_1" => "Hipertensi tahap 1",
        "stage_2" => "Hipertensi tahap 2",
        "crisis" => "Krisis hipertensi",
        _ => "Belum ada data",
    }
}

fn glucose_label(category: &str) -> &'static str {
    match category {
        "low" => "Gula darah rendah",
        "normal" => "Normal",
        "prediabetes" => "Prediabetes",
        "high" => "Tinggi",
        "very_high" => "Sangat tinggi",
        _ => "Belum ada data",
    }
}

pub fn assess_health(profile: &Profile, vitals: &Vitals) -> HealthAssessment {
    let bmi_value = bmi(profile.weight_kg, profile.height_cm);
    let bmi_category = bmi_category(bmi_value).to_string();
    let (ideal_min, ideal_max) = ideal_weight_range(profile.height_cm);

    let resting = vitals
        .resting_heart_rate
        .or(vitals.heart_rate)
        .map(|value| value.round() as i32);
    let max_bpm = max_heart_rate(profile.age);
    let zones = vitals::heart_rate_zones(max_bpm, resting.unwrap_or(60))
        .into_iter()
        .map(|(name, min_bpm, max_bpm, purpose)| HeartRateZone {
            name,
            min_bpm,
            max_bpm,
            purpose: purpose.to_string(),
        })
        .collect();

    let heart_status = match (vitals.heart_rate, vitals.resting_heart_rate) {
        (_, Some(resting)) if resting > 100.0 => "high",
        (_, Some(resting)) if resting < 40.0 => "low",
        (Some(value), _) => vitals::classify_heart_rate(value, false),
        _ => "unknown",
    }
    .to_string();

    let bp_category = match (vitals.systolic, vitals.diastolic) {
        (Some(systolic), Some(diastolic)) => vitals::classify_blood_pressure(systolic, diastolic),
        _ => "unknown",
    }
    .to_string();

    let glucose_category = vitals
        .blood_glucose
        .map(vitals::classify_blood_glucose)
        .unwrap_or("unknown")
        .to_string();

    let oxygen_status = vitals
        .oxygen_saturation
        .map(vitals::classify_oxygen_saturation)
        .unwrap_or("unknown")
        .to_string();

    let temperature_status = vitals
        .body_temperature
        .map(vitals::classify_temperature)
        .unwrap_or("unknown")
        .to_string();

    let risks = vec![cardiovascular_risk(profile, vitals), diabetes_risk(profile, vitals)];

    let mut systems = Vec::new();

    // Heart & vessels.
    let heart_warning = bp_category == "crisis" || heart_status == "high" || bp_category == "stage_2";
    let heart_attention = bp_category == "stage_1" || bp_category == "elevated" || heart_status == "elevated";
    systems.push(SystemStatus {
        system: "Kardiovaskular".to_string(),
        organ: "Jantung & pembuluh darah".to_string(),
        status: if heart_warning {
            "warning".to_string()
        } else if heart_attention {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![
            format!(
                "Denyut nadi: {}",
                vitals
                    .heart_rate
                    .map(|v| format!("{v:.0} bpm"))
                    .unwrap_or_else(|| "belum diukur".to_string())
            ),
            format!(
                "Denyut istirahat: {}",
                vitals
                    .resting_heart_rate
                    .map(|v| format!("{v:.0} bpm"))
                    .unwrap_or_else(|| "belum diukur".to_string())
            ),
            format!(
                "Tekanan darah: {}",
                match (vitals.systolic, vitals.diastolic) {
                    (Some(s), Some(d)) => format!("{s:.0}/{d:.0} mmHg"),
                    _ => "belum diukur".to_string(),
                }
            ),
        ],
        advice: if heart_warning {
            "Ukur ulang saat tenang dan konsultasi bila tetap tinggi.".to_string()
        } else {
            "Jaga aktivitas aerobik dan batasi garam berlebih.".to_string()
        },
    });

    // Metabolism.
    let metabolic_warning = glucose_category == "very_high" || bmi_category == "obese";
    let metabolic_attention =
        glucose_category == "prediabetes" || glucose_category == "high" || bmi_category != "ideal";
    systems.push(SystemStatus {
        system: "Metabolik".to_string(),
        organ: "Pankreas & metabolisme".to_string(),
        status: if metabolic_warning {
            "warning".to_string()
        } else if metabolic_attention {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![
            format!(
                "Gula darah: {}",
                vitals
                    .blood_glucose
                    .map(|v| format!("{v:.0} mg/dL"))
                    .unwrap_or_else(|| "belum diukur".to_string())
            ),
            format!("BMI: {bmi_value:.1} ({})", bmi_label(&bmi_category)),
            format!("Berat ideal: {ideal_min:.1}-{ideal_max:.1} kg"),
        ],
        advice: if metabolic_warning {
            "Evaluasi gula darah dan berat badan dengan dokter.".to_string()
        } else {
            "Kurangi gula tambahan dan pertahankan berat ideal.".to_string()
        },
    });

    // Respiratory.
    systems.push(SystemStatus {
        system: "Pernapasan".to_string(),
        organ: "Paru-paru".to_string(),
        status: if oxygen_status == "critical" || oxygen_status == "low" {
            "warning".to_string()
        } else if oxygen_status == "borderline" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!(
            "Saturasi oksigen: {}",
            vitals
                .oxygen_saturation
                .map(|v| format!("{v:.0}%"))
                .unwrap_or_else(|| "belum diukur".to_string())
        )],
        advice: "Hentikan aktivitas berat bila sesak dan cari bantuan bila saturasi rendah.".to_string(),
    });

    // Kidneys / liver / musculoskeletal.
    systems.push(SystemStatus {
        system: "Urinaria".to_string(),
        organ: "Ginjal".to_string(),
        status: if bp_category == "crisis" || glucose_category == "very_high" {
            "warning".to_string()
        } else if bp_category == "stage_2" || glucose_category == "high" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec!["Dipengaruhi tekanan darah dan gula darah.".to_string()],
        advice: "Cukup minum dan periksa fungsi ginjal bila punya riwayat hipertensi/diabetes.".to_string(),
    });
    systems.push(SystemStatus {
        system: "Hepatobilier".to_string(),
        organ: "Hati".to_string(),
        status: if bmi_category == "obese" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!("BMI: {bmi_value:.1}")],
        advice: "Batasi alkohol dan makanan tinggi lemak jenuh.".to_string(),
    });
    systems.push(SystemStatus {
        system: "Muskuloskeletal".to_string(),
        organ: "Tulang & otot".to_string(),
        status: if vitals.weekly_active_minutes < 60 {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!("Aktivitas mingguan: {} menit", vitals.weekly_active_minutes)],
        advice: "Latihan kekuatan 2x seminggu membantu kepadatan tulang dan otot.".to_string(),
    });

    let mut recommendations = Vec::new();
    if bp_category == "crisis" {
        recommendations.push("Tekanan darah sangat tinggi: segera cari bantuan medis.".to_string());
    }
    if glucose_category == "very_high" {
        recommendations.push("Gula darah sangat tinggi: segera periksa ke dokter.".to_string());
    }
    if oxygen_status == "critical" {
        recommendations.push("Saturasi oksigen rendah: cari bantuan darurat.".to_string());
    }
    if bmi_category == "overweight" || bmi_category == "obese" {
        recommendations.push(format!(
            "Targetkan berat menuju {ideal_min:.0}-{ideal_max:.0} kg secara bertahap."
        ));
    } else if bmi_category == "underweight" {
        recommendations.push(format!(
            "Tingkatkan asupan bergizi menuju {ideal_min:.0}-{ideal_max:.0} kg."
        ));
    }
    if vitals.weekly_active_minutes < 150 {
        recommendations.push("Kejar minimal 150 menit aktivitas sedang per minggu.".to_string());
    }
    if recommendations.is_empty() {
        recommendations.push("Tanda-tanda vital dalam rentang baik; pertahankan gaya hidup aktif.".to_string());
    }
    recommendations.push("Lakukan pemeriksaan berkala dan simpan riwayat pengukuran.".to_string());

    HealthAssessment {
        bmi: bmi_value,
        bmi_category,
        ideal_weight: IdealWeight {
            min_kg: ideal_min,
            max_kg: ideal_max,
        },
        heart_rate: HeartRateSummary {
            latest_bpm: vitals.heart_rate.map(|value| value.round() as i32),
            resting_bpm: resting,
            status: heart_status,
            max_bpm,
            zones,
        },
        blood_pressure: BloodPressureSummary {
            systolic: vitals.systolic.map(|value| value.round() as i32),
            diastolic: vitals.diastolic.map(|value| value.round() as i32),
            label: bp_label(&bp_category).to_string(),
            category: bp_category,
        },
        blood_glucose: BloodGlucoseSummary {
            value_mg_dl: vitals.blood_glucose.map(|value| value.round() as i32),
            label: glucose_label(&glucose_category).to_string(),
            category: glucose_category,
        },
        oxygen_saturation: OxygenSummary {
            percent: vitals.oxygen_saturation.map(|value| value.round() as i32),
            status: oxygen_status,
        },
        body_temperature: TemperatureSummary {
            celsius: vitals.body_temperature,
            status: temperature_status,
        },
        risks,
        systems,
        recommendations,
        model_version: "health-rules-v1".to_string(),
        disclaimer: "Ringkasan skrining ini bukan diagnosis medis dan tidak menggantikan pemeriksaan dokter."
            .to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assessment_returns_organs_risks_and_recommendations() {
        let profile = Profile {
            age: 30,
            gender: "male".to_string(),
            height_cm: 175.0,
            weight_kg: 80.0,
            activity_level: "moderate".to_string(),
        };
        let vitals = Vitals {
            heart_rate: Some(78.0),
            resting_heart_rate: Some(62.0),
            systolic: Some(125.0),
            diastolic: Some(78.0),
            blood_glucose: Some(95.0),
            oxygen_saturation: Some(98.0),
            weekly_active_minutes: 120,
            ..Default::default()
        };
        let assessment = assess_health(&profile, &vitals);
        assert_eq!(assessment.bmi_category, "overweight");
        assert_eq!(assessment.heart_rate.zones.len(), 5);
        assert_eq!(assessment.risks.len(), 2);
        assert!(assessment.systems.len() >= 5);
        assert!(!assessment.recommendations.is_empty());
    }
}
