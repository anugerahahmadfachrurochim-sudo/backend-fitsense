//! Health Intelligence: screening summaries from measurements, body data,
//! and symptom reports. Everything here is explainable and deterministic;
//! nothing is a medical diagnosis or a direct organ examination.

pub mod risk;
pub mod symptoms;
pub mod vitals;

use serde::Serialize;

use crate::localization::{Locale, message};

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
    pub locale: String,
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
    pub purpose_key: String,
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

fn tr(locale: Locale, id: &'static str, en: &'static str) -> &'static str {
    match locale {
        Locale::Id => id,
        Locale::En => en,
    }
}

fn t(locale: Locale, id: &'static str, en: &'static str) -> String {
    tr(locale, id, en).to_string()
}

fn bmi_label(category: &str, locale: Locale) -> &'static str {
    match category {
        "underweight" => tr(locale, "Berat badan kurang", "Underweight"),
        "ideal" => tr(locale, "Berat badan ideal", "Healthy weight"),
        "overweight" => tr(locale, "Berat badan berlebih", "Overweight"),
        "obese" => tr(locale, "Obesitas", "Obese"),
        _ => tr(locale, "Belum ada data", "No data yet"),
    }
}

fn bp_label(category: &str, locale: Locale) -> &'static str {
    match category {
        "hypotension" => tr(locale, "Tekanan darah rendah", "Low blood pressure"),
        "normal" => tr(locale, "Normal", "Normal"),
        "elevated" => tr(locale, "Sedikit tinggi", "Elevated"),
        "stage_1" => tr(locale, "Hipertensi tahap 1", "Hypertension stage 1"),
        "stage_2" => tr(locale, "Hipertensi tahap 2", "Hypertension stage 2"),
        "crisis" => tr(locale, "Krisis hipertensi", "Hypertensive crisis"),
        _ => tr(locale, "Belum ada data", "No data yet"),
    }
}

fn glucose_label(category: &str, locale: Locale) -> &'static str {
    match category {
        "low" => tr(locale, "Gula darah rendah", "Low blood glucose"),
        "normal" => tr(locale, "Normal", "Normal"),
        "prediabetes" => tr(locale, "Prediabetes", "Prediabetes"),
        "high" => tr(locale, "Tinggi", "High"),
        "very_high" => tr(locale, "Sangat tinggi", "Very high"),
        _ => tr(locale, "Belum ada data", "No data yet"),
    }
}

fn zone_purpose(key: &'static str, locale: Locale) -> &'static str {
    match key {
        "recovery_warmup" => tr(locale, "Pemulihan dan pemanasan", "Recovery and warm-up"),
        "aerobic_base" => tr(
            locale,
            "Basis aerobik dan pembakaran lemak",
            "Aerobic base and fat burning",
        ),
        "tempo_endurance" => tr(locale, "Tempo dan daya tahan", "Tempo and endurance"),
        "threshold_intervals" => tr(locale, "Interval ambang", "Threshold intervals"),
        "maximum_effort" => tr(
            locale,
            "Usaha maksimal, semburan singkat",
            "Maximum effort, short bursts",
        ),
        _ => key,
    }
}

fn measured_bpm(value: Option<f64>, locale: Locale) -> String {
    value
        .map(|v| format!("{v:.0} bpm"))
        .unwrap_or_else(|| message(locale, "not_measured").to_string())
}

fn measured_bp(systolic: Option<f64>, diastolic: Option<f64>, locale: Locale) -> String {
    match (systolic, diastolic) {
        (Some(s), Some(d)) => format!("{s:.0}/{d:.0} mmHg"),
        _ => message(locale, "not_measured").to_string(),
    }
}

pub fn assess_health(profile: &Profile, vitals: &Vitals) -> HealthAssessment {
    assess_health_in(profile, vitals, Locale::Id)
}

pub fn assess_health_in(profile: &Profile, vitals: &Vitals, locale: Locale) -> HealthAssessment {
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
        .map(|(name, min_bpm, max_bpm, purpose_key)| HeartRateZone {
            name,
            min_bpm,
            max_bpm,
            purpose: zone_purpose(purpose_key, locale).to_string(),
            purpose_key: purpose_key.to_string(),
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
        system: t(locale, "Kardiovaskular", "Cardiovascular"),
        organ: t(locale, "Jantung & pembuluh darah", "Heart & blood vessels"),
        status: if heart_warning {
            "warning".to_string()
        } else if heart_attention {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![
            format!(
                "{}: {}",
                tr(locale, "Denyut nadi", "Heart rate"),
                measured_bpm(vitals.heart_rate, locale)
            ),
            format!(
                "{}: {}",
                tr(locale, "Denyut istirahat", "Resting heart rate"),
                measured_bpm(vitals.resting_heart_rate, locale)
            ),
            format!(
                "{}: {}",
                tr(locale, "Tekanan darah", "Blood pressure"),
                measured_bp(vitals.systolic, vitals.diastolic, locale)
            ),
        ],
        advice: if heart_warning {
            t(
                locale,
                "Ukur ulang saat tenang dan konsultasi bila tetap tinggi.",
                "Re-measure while calm and consult if it stays high.",
            )
        } else {
            t(
                locale,
                "Jaga aktivitas aerobik dan batasi garam berlebih.",
                "Keep up aerobic activity and limit excess salt.",
            )
        },
    });

    // Metabolism.
    let metabolic_warning = glucose_category == "very_high" || bmi_category == "obese";
    let metabolic_attention =
        glucose_category == "prediabetes" || glucose_category == "high" || bmi_category != "ideal";
    systems.push(SystemStatus {
        system: t(locale, "Metabolik", "Metabolic"),
        organ: t(locale, "Pankreas & metabolisme", "Pancreas & metabolism"),
        status: if metabolic_warning {
            "warning".to_string()
        } else if metabolic_attention {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![
            format!(
                "{}: {}",
                tr(locale, "Gula darah", "Blood glucose"),
                vitals
                    .blood_glucose
                    .map(|v| format!("{v:.0} mg/dL"))
                    .unwrap_or_else(|| message(locale, "not_measured").to_string())
            ),
            format!("BMI: {bmi_value:.1} ({})", bmi_label(&bmi_category, locale)),
            format!(
                "{}: {ideal_min:.1}-{ideal_max:.1} kg",
                tr(locale, "Berat ideal", "Healthy weight")
            ),
        ],
        advice: if metabolic_warning {
            t(
                locale,
                "Evaluasi gula darah dan berat badan dengan dokter.",
                "Review blood glucose and weight with a doctor.",
            )
        } else {
            t(
                locale,
                "Kurangi gula tambahan dan pertahankan berat ideal.",
                "Reduce added sugar and maintain a healthy weight.",
            )
        },
    });

    // Respiratory.
    systems.push(SystemStatus {
        system: t(locale, "Pernapasan", "Respiratory"),
        organ: t(locale, "Paru-paru", "Lungs"),
        status: if oxygen_status == "critical" || oxygen_status == "low" {
            "warning".to_string()
        } else if oxygen_status == "borderline" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!(
            "{}: {}",
            tr(locale, "Saturasi oksigen", "Oxygen saturation"),
            vitals
                .oxygen_saturation
                .map(|v| format!("{v:.0}%"))
                .unwrap_or_else(|| message(locale, "not_measured").to_string())
        )],
        advice: t(
            locale,
            "Hentikan aktivitas berat bila sesak dan cari bantuan bila saturasi rendah.",
            "Stop strenuous activity if breathless and seek help if saturation is low.",
        ),
    });

    // Kidneys / liver / musculoskeletal.
    systems.push(SystemStatus {
        system: t(locale, "Urinaria", "Urinary"),
        organ: t(locale, "Ginjal", "Kidneys"),
        status: if bp_category == "crisis" || glucose_category == "very_high" {
            "warning".to_string()
        } else if bp_category == "stage_2" || glucose_category == "high" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![t(
            locale,
            "Dipengaruhi tekanan darah dan gula darah.",
            "Influenced by blood pressure and blood glucose.",
        )],
        advice: t(
            locale,
            "Cukup minum dan periksa fungsi ginjal bila punya riwayat hipertensi/diabetes.",
            "Stay hydrated and check kidney function with a history of hypertension/diabetes.",
        ),
    });
    systems.push(SystemStatus {
        system: t(locale, "Hepatobilier", "Hepatobiliary"),
        organ: t(locale, "Hati", "Liver"),
        status: if bmi_category == "obese" {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!("BMI: {bmi_value:.1}")],
        advice: t(
            locale,
            "Batasi alkohol dan makanan tinggi lemak jenuh.",
            "Limit alcohol and foods high in saturated fat.",
        ),
    });
    systems.push(SystemStatus {
        system: t(locale, "Muskuloskeletal", "Musculoskeletal"),
        organ: t(locale, "Tulang & otot", "Bones & muscles"),
        status: if vitals.weekly_active_minutes < 60 {
            "attention".to_string()
        } else {
            "good".to_string()
        },
        signals: vec![format!(
            "{}: {} {}",
            tr(locale, "Aktivitas mingguan", "Weekly activity"),
            vitals.weekly_active_minutes,
            tr(locale, "menit", "minutes")
        )],
        advice: t(
            locale,
            "Latihan kekuatan 2x seminggu membantu kepadatan tulang dan otot.",
            "Strength training twice a week supports bone and muscle density.",
        ),
    });

    let mut recommendations = Vec::new();
    if bp_category == "crisis" {
        recommendations.push(t(
            locale,
            "Tekanan darah sangat tinggi: segera cari bantuan medis.",
            "Very high blood pressure: seek medical help now.",
        ));
    }
    if glucose_category == "very_high" {
        recommendations.push(t(
            locale,
            "Gula darah sangat tinggi: segera periksa ke dokter.",
            "Very high blood glucose: see a doctor promptly.",
        ));
    }
    if oxygen_status == "critical" {
        recommendations.push(t(
            locale,
            "Saturasi oksigen rendah: cari bantuan darurat.",
            "Low oxygen saturation: seek emergency help.",
        ));
    }
    if bmi_category == "overweight" || bmi_category == "obese" {
        recommendations.push(format!(
            "{} {ideal_min:.0}-{ideal_max:.0} kg.",
            tr(locale, "Targetkan berat menuju", "Gradually target a weight of")
        ));
    } else if bmi_category == "underweight" {
        recommendations.push(format!(
            "{} {ideal_min:.0}-{ideal_max:.0} kg.",
            tr(
                locale,
                "Tingkatkan asupan bergizi menuju",
                "Increase nutritious intake toward"
            )
        ));
    }
    if vitals.weekly_active_minutes < 150 {
        recommendations.push(t(
            locale,
            "Kejar minimal 150 menit aktivitas sedang per minggu.",
            "Aim for at least 150 minutes of moderate activity per week.",
        ));
    }
    if recommendations.is_empty() {
        recommendations.push(t(
            locale,
            "Tanda-tanda vital dalam rentang baik; pertahankan gaya hidup aktif.",
            "Vital signs look good; keep up an active lifestyle.",
        ));
    }
    recommendations.push(t(
        locale,
        "Lakukan pemeriksaan berkala dan simpan riwayat pengukuran.",
        "Get regular check-ups and keep your measurement history.",
    ));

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
            label: bp_label(&bp_category, locale).to_string(),
            category: bp_category,
        },
        blood_glucose: BloodGlucoseSummary {
            value_mg_dl: vitals.blood_glucose.map(|value| value.round() as i32),
            label: glucose_label(&glucose_category, locale).to_string(),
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
        disclaimer: message(locale, "disclaimer_health").to_string(),
        locale: locale.code().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Profile, Vitals) {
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
        (profile, vitals)
    }

    #[test]
    fn assessment_returns_organs_risks_and_recommendations() {
        let (profile, vitals) = sample();
        let assessment = assess_health(&profile, &vitals);
        assert_eq!(assessment.bmi_category, "overweight");
        assert_eq!(assessment.heart_rate.zones.len(), 5);
        assert_eq!(assessment.risks.len(), 2);
        assert!(assessment.systems.len() >= 5);
        assert!(!assessment.recommendations.is_empty());
        assert_eq!(assessment.locale, "id");
    }

    #[test]
    fn assessment_is_available_in_english() {
        let (profile, vitals) = sample();
        let indonesian = assess_health_in(&profile, &vitals, Locale::Id);
        let english = assess_health_in(&profile, &vitals, Locale::En);
        assert_eq!(english.locale, "en");
        assert_ne!(indonesian.disclaimer, english.disclaimer);
        assert_eq!(english.blood_pressure.category, indonesian.blood_pressure.category);
        assert_eq!(english.heart_rate.zones[0].purpose_key, "recovery_warmup");
        assert_ne!(
            english.heart_rate.zones[0].purpose,
            indonesian.heart_rate.zones[0].purpose
        );
    }
}
