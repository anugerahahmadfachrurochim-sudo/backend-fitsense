use super::text::Entry;

pub(super) const PAGE: &str = "health_vitals";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "vital_heart_rate",
        id: "Denyut jantung",
        en: "Heart rate",
    },
    Entry {
        key: "vital_resting_heart_rate",
        id: "Denyut istirahat",
        en: "Resting heart rate",
    },
    Entry {
        key: "vital_pulse_rate",
        id: "Denyut nadi",
        en: "Pulse rate",
    },
    Entry {
        key: "vital_blood_pressure",
        id: "Tekanan darah",
        en: "Blood pressure",
    },
    Entry {
        key: "vital_oxygen_saturation",
        id: "Saturasi oksigen",
        en: "Oxygen saturation",
    },
    Entry {
        key: "vital_body_temperature",
        id: "Suhu tubuh",
        en: "Body temperature",
    },
    Entry {
        key: "vital_fasting_glucose",
        id: "Gula darah puasa",
        en: "Fasting glucose",
    },
    Entry {
        key: "vital_hba1c",
        id: "HbA1c",
        en: "HbA1c",
    },
    Entry {
        key: "vital_total_cholesterol",
        id: "Kolesterol total",
        en: "Total cholesterol",
    },
    Entry {
        key: "vital_hemoglobin",
        id: "Hemoglobin",
        en: "Hemoglobin",
    },
    Entry {
        key: "band_low",
        id: "Rendah",
        en: "Low",
    },
    Entry {
        key: "band_normal",
        id: "Normal",
        en: "Normal",
    },
    Entry {
        key: "band_elevated",
        id: "Meningkat",
        en: "Elevated",
    },
    Entry {
        key: "band_high",
        id: "Tinggi",
        en: "High",
    },
    Entry {
        key: "band_critical",
        id: "Kritis",
        en: "Critical",
    },
    Entry {
        key: "band_borderline",
        id: "Batas bawah",
        en: "Borderline",
    },
    Entry {
        key: "band_fever",
        id: "Demam",
        en: "Fever",
    },
    Entry {
        key: "band_high_fever",
        id: "Demam tinggi",
        en: "High fever",
    },
    Entry {
        key: "band_prediabetes",
        id: "Prediabetes",
        en: "Prediabetes",
    },
    Entry {
        key: "band_very_high",
        id: "Sangat tinggi",
        en: "Very high",
    },
    Entry {
        key: "band_hypotension",
        id: "Tekanan darah rendah",
        en: "Low blood pressure",
    },
    Entry {
        key: "band_stage1",
        id: "Hipertensi tahap 1",
        en: "Hypertension stage 1",
    },
    Entry {
        key: "band_stage2",
        id: "Hipertensi tahap 2",
        en: "Hypertension stage 2",
    },
    Entry {
        key: "band_crisis",
        id: "Krisis hipertensi",
        en: "Hypertensive crisis",
    },
    Entry {
        key: "bmi_underweight",
        id: "Berat badan kurang",
        en: "Underweight",
    },
    Entry {
        key: "bmi_ideal",
        id: "Berat badan ideal",
        en: "Healthy weight",
    },
    Entry {
        key: "bmi_overweight",
        id: "Berat badan berlebih",
        en: "Overweight",
    },
    Entry {
        key: "bmi_obese",
        id: "Obesitas",
        en: "Obese",
    },
];
