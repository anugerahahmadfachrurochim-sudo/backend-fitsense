//! Vitals classification and body-composition math for the health
//! assessment endpoint. These are screening bands, not diagnoses.

#[derive(Debug, Clone, Default)]
pub struct Vitals {
    pub heart_rate: Option<f64>,
    pub resting_heart_rate: Option<f64>,
    pub systolic: Option<f64>,
    pub diastolic: Option<f64>,
    pub blood_glucose: Option<f64>,
    pub oxygen_saturation: Option<f64>,
    pub body_temperature: Option<f64>,
    pub weight_kg: Option<f64>,
    pub weekly_active_minutes: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub age: i32,
    pub gender: String,
    pub height_cm: f64,
    pub weight_kg: f64,
    pub activity_level: String,
}

pub fn bmi(weight_kg: f64, height_cm: f64) -> f64 {
    if height_cm <= 0.0 {
        return 0.0;
    }
    let meters = height_cm / 100.0;
    ((weight_kg / (meters * meters)) * 10.0).round() / 10.0
}

pub fn bmi_category(bmi: f64) -> &'static str {
    match bmi {
        b if b <= 0.0 => "unknown",
        b if b < 18.5 => "underweight",
        b if b < 25.0 => "ideal",
        b if b < 30.0 => "overweight",
        _ => "obese",
    }
}

/// Healthy-weight band for a height, using BMI 18.5..=24.9.
pub fn ideal_weight_range(height_cm: f64) -> (f64, f64) {
    if height_cm <= 0.0 {
        return (0.0, 0.0);
    }
    let meters = height_cm / 100.0;
    let min = (18.5 * meters * meters * 10.0).round() / 10.0;
    let max = (24.9 * meters * meters * 10.0).round() / 10.0;
    (min, max)
}

pub fn max_heart_rate(age: i32) -> i32 {
    (220 - age.clamp(0, 120)).max(100)
}

/// Five Karvonen zones from resting and maximum heart rate. The purpose is a
/// stable key that the presentation layer localizes.
pub fn heart_rate_zones(max_hr: i32, resting_hr: i32) -> Vec<(String, i32, i32, &'static str)> {
    let reserve = (max_hr - resting_hr).max(1) as f64;
    [
        ("Zone 1", 0.50, 0.60, "recovery_warmup"),
        ("Zone 2", 0.60, 0.70, "aerobic_base"),
        ("Zone 3", 0.70, 0.80, "tempo_endurance"),
        ("Zone 4", 0.80, 0.90, "threshold_intervals"),
        ("Zone 5", 0.90, 1.00, "maximum_effort"),
    ]
    .into_iter()
    .map(|(name, low, high, purpose)| {
        let min = (resting_hr as f64 + reserve * low).round() as i32;
        let max = (resting_hr as f64 + reserve * high).round() as i32;
        (name.to_string(), min, max, purpose)
    })
    .collect()
}

pub fn classify_heart_rate(value: f64, resting: bool) -> &'static str {
    if resting {
        match value {
            v if v < 40.0 => "low",
            v if v <= 60.0 => "normal",
            v if v <= 80.0 => "elevated",
            _ => "high",
        }
    } else {
        match value {
            v if v < 40.0 => "low",
            v if v <= 100.0 => "normal",
            v if v <= 150.0 => "elevated",
            _ => "high",
        }
    }
}

/// AHA-style blood-pressure bands.
pub fn classify_blood_pressure(systolic: f64, diastolic: f64) -> &'static str {
    if systolic >= 180.0 || diastolic >= 120.0 {
        "crisis"
    } else if systolic >= 140.0 || diastolic >= 90.0 {
        "stage_2"
    } else if systolic >= 130.0 || diastolic >= 80.0 {
        "stage_1"
    } else if systolic >= 120.0 {
        "elevated"
    } else {
        "normal"
    }
}

/// Blood glucose in mg/dL.
pub fn classify_blood_glucose(value: f64) -> &'static str {
    match value {
        v if v < 70.0 => "low",
        v if v <= 99.0 => "normal",
        v if v <= 125.0 => "prediabetes",
        v if v <= 250.0 => "high",
        _ => "very_high",
    }
}

pub fn classify_oxygen_saturation(value: f64) -> &'static str {
    match value {
        v if v < 88.0 => "critical",
        v if v < 92.0 => "low",
        v if v < 95.0 => "borderline",
        _ => "normal",
    }
}

pub fn classify_temperature(value: f64) -> &'static str {
    match value {
        v if v < 35.0 => "low",
        v if v <= 37.5 => "normal",
        v if v <= 38.5 => "fever",
        v if v <= 40.0 => "high_fever",
        _ => "critical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmi_and_ideal_range_follow_who_bands() {
        assert_eq!(bmi(70.0, 175.0), 22.9);
        assert_eq!(bmi_category(22.9), "ideal");
        let (min, max) = ideal_weight_range(175.0);
        assert!((56.0..=57.0).contains(&min));
        assert!((76.0..=77.0).contains(&max));
    }

    #[test]
    fn blood_pressure_bands_match_aha() {
        assert_eq!(classify_blood_pressure(115.0, 75.0), "normal");
        assert_eq!(classify_blood_pressure(125.0, 75.0), "elevated");
        assert_eq!(classify_blood_pressure(135.0, 85.0), "stage_1");
        assert_eq!(classify_blood_pressure(185.0, 125.0), "crisis");
    }

    #[test]
    fn glucose_and_oxygen_bands() {
        assert_eq!(classify_blood_glucose(90.0), "normal");
        assert_eq!(classify_blood_glucose(110.0), "prediabetes");
        assert_eq!(classify_blood_glucose(300.0), "very_high");
        assert_eq!(classify_oxygen_saturation(86.0), "critical");
        assert_eq!(classify_oxygen_saturation(98.0), "normal");
    }
}
