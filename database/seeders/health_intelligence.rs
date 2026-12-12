use super::text::Entry;

pub(super) const PAGE: &str = "health_intelligence";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "title",
        id: "Kecerdasan kesehatan",
        en: "Health intelligence",
    },
    Entry {
        key: "assessment",
        id: "Penilaian kesehatan",
        en: "Health assessment",
    },
    Entry {
        key: "assessment_subtitle",
        id: "Prediksi risiko, organ, dan tanda vital dari data tubuhmu.",
        en: "Risk, organ, and vital-sign screening from your body data.",
    },
    Entry {
        key: "symptom_checker",
        id: "Pemeriksa gejala",
        en: "Symptom checker",
    },
    Entry {
        key: "symptom_checker_subtitle",
        id: "Pilih gejala untuk melihat kemungkinan kondisi dan organ terkait.",
        en: "Pick symptoms to see possible conditions and affected organs.",
    },
    Entry {
        key: "symptoms_count.one",
        id: "{count} gejala",
        en: "{count} symptom",
    },
    Entry {
        key: "symptoms_count.other",
        id: "{count} gejala",
        en: "{count} symptoms",
    },
    Entry {
        key: "body_composition",
        id: "Komposisi tubuh",
        en: "Body composition",
    },
    Entry {
        key: "body_metrics",
        id: "Data tubuh",
        en: "Body metrics",
    },
    Entry {
        key: "body_metrics_subtitle",
        id: "Berat, lemak tubuh, massa otot, dan lingkar pinggang.",
        en: "Weight, body fat, muscle mass, and waist.",
    },
    Entry {
        key: "activity_sync_subtitle",
        id: "Hubungkan dan sinkronkan aktivitas.",
        en: "Connect and sync activities.",
    },
    Entry {
        key: "training_and_health",
        id: "Latihan & kesehatan",
        en: "Training & health",
    },
    Entry {
        key: "bmi_label",
        id: "BMI",
        en: "BMI",
    },
    Entry {
        key: "ideal_weight_label",
        id: "Berat ideal",
        en: "Ideal weight",
    },
    Entry {
        key: "heart_rate_label",
        id: "Detak jantung & nadi",
        en: "Heart rate & pulse",
    },
    Entry {
        key: "blood_pressure_label",
        id: "Tekanan darah",
        en: "Blood pressure",
    },
    Entry {
        key: "blood_glucose_label",
        id: "Gula darah",
        en: "Blood glucose",
    },
    Entry {
        key: "oxygen_saturation_label",
        id: "Saturasi oksigen",
        en: "Oxygen saturation",
    },
    Entry {
        key: "body_temperature_label",
        id: "Suhu tubuh",
        en: "Body temperature",
    },
    Entry {
        key: "percent_value",
        id: "{value}%",
        en: "{value}%",
    },
    Entry {
        key: "use_activity_for_sports",
        id: "Gunakan fitur Aktivitas untuk olahraga.",
        en: "Use the Activity feature for sports tracking.",
    },
    Entry {
        key: "body_system_signals",
        id: "Sinyal sistem tubuh",
        en: "Body-system signals",
    },
    Entry {
        key: "risk_prediction",
        id: "Prediksi risiko",
        en: "Risk prediction",
    },
    Entry {
        key: "cardiovascular_risk",
        id: "Risiko kardiovaskular",
        en: "Cardiovascular risk",
    },
    Entry {
        key: "diabetes_risk",
        id: "Risiko diabetes",
        en: "Diabetes risk",
    },
    Entry {
        key: "organ_systems",
        id: "Sistem organ",
        en: "Organ systems",
    },
    Entry {
        key: "recommendations",
        id: "Rekomendasi",
        en: "Recommendations",
    },
    Entry {
        key: "contributing_factors",
        id: "Faktor yang memengaruhi",
        en: "Contributing factors",
    },
    Entry {
        key: "not_measured_yet",
        id: "Belum diukur",
        en: "Not measured yet",
    },
    Entry {
        key: "risk_low",
        id: "Rendah",
        en: "Low",
    },
    Entry {
        key: "risk_moderate",
        id: "Sedang",
        en: "Moderate",
    },
    Entry {
        key: "risk_high",
        id: "Tinggi",
        en: "High",
    },
    Entry {
        key: "risk_very_high",
        id: "Sangat tinggi",
        en: "Very high",
    },
    Entry {
        key: "status_good",
        id: "Baik",
        en: "Good",
    },
    Entry {
        key: "status_attention",
        id: "Perlu perhatian",
        en: "Needs attention",
    },
    Entry {
        key: "status_warning",
        id: "Peringatan",
        en: "Warning",
    },
    Entry {
        key: "select_symptoms",
        id: "Pilih gejala yang kamu rasakan",
        en: "Select the symptoms you feel",
    },
    Entry {
        key: "severity",
        id: "Tingkat keparahan",
        en: "Severity",
    },
    Entry {
        key: "severity_mild",
        id: "Ringan",
        en: "Mild",
    },
    Entry {
        key: "severity_moderate",
        id: "Sedang",
        en: "Moderate",
    },
    Entry {
        key: "severity_severe",
        id: "Berat",
        en: "Severe",
    },
    Entry {
        key: "duration_days",
        id: "Sudah berapa hari?",
        en: "How many days?",
    },
    Entry {
        key: "analyze_symptoms",
        id: "Analisis gejala",
        en: "Analyze symptoms",
    },
    Entry {
        key: "possible_conditions",
        id: "Kemungkinan kondisi",
        en: "Possible conditions",
    },
    Entry {
        key: "red_flags",
        id: "Tanda bahaya",
        en: "Red flags",
    },
    Entry {
        key: "affected_body_systems",
        id: "Bagian tubuh terkait",
        en: "Affected body systems",
    },
    Entry {
        key: "urgency_emergency",
        id: "Segera cari bantuan darurat",
        en: "Seek emergency help now",
    },
    Entry {
        key: "urgency_urgent",
        id: "Periksa ke dokter hari ini",
        en: "See a doctor today",
    },
    Entry {
        key: "urgency_consult",
        id: "Jadwalkan konsultasi dokter",
        en: "Schedule a doctor visit",
    },
    Entry {
        key: "urgency_self_care",
        id: "Istirahat & pantau di rumah",
        en: "Rest and monitor at home",
    },
    Entry {
        key: "select_at_least_one_symptom",
        id: "Pilih minimal satu gejala.",
        en: "Select at least one symptom.",
    },
    Entry {
        key: "matching_percent",
        id: "Kecocokan",
        en: "Match",
    },
    Entry {
        key: "medical_disclaimer",
        id: "Bukan diagnosis medis. Selalu konsultasikan dengan tenaga kesehatan profesional.",
        en: "Not a medical diagnosis. Always consult a healthcare professional.",
    },
    Entry {
        key: "data_quality",
        id: "Kualitas data",
        en: "Data quality",
    },
    Entry {
        key: "confidence",
        id: "Tingkat keyakinan",
        en: "Confidence",
    },
    Entry {
        key: "source",
        id: "Sumber pengukuran",
        en: "Measurement source",
    },
    Entry {
        key: "limitations",
        id: "Batasan hasil",
        en: "Result limitations",
    },
    Entry {
        key: "insufficient_data",
        id: "Data belum cukup untuk menghasilkan analisis yang andal.",
        en: "There is not enough data for a reliable analysis.",
    },
    Entry {
        key: "stale_data",
        id: "Data sudah lama dan mungkin tidak mewakili kondisi saat ini.",
        en: "The data is stale and may not represent the current condition.",
    },
    Entry {
        key: "fitness",
        id: "Fitness",
        en: "Fitness",
    },
    Entry {
        key: "gym",
        id: "Gym",
        en: "Gym",
    },
    Entry {
        key: "home_workout",
        id: "Workout di rumah",
        en: "Home workout",
    },
    Entry {
        key: "status_ok",
        id: "Berhasil dianalisis",
        en: "Analyzed",
    },
    Entry {
        key: "status_insufficient",
        id: "Data belum cukup",
        en: "Insufficient data",
    },
    Entry {
        key: "status_stale",
        id: "Data lama",
        en: "Stale data",
    },
    Entry {
        key: "status_invalid",
        id: "Data tidak valid",
        en: "Invalid data",
    },
    Entry {
        key: "status_error",
        id: "Terjadi kesalahan",
        en: "Something went wrong",
    },
    Entry {
        key: "quality_high",
        id: "Tinggi",
        en: "High",
    },
    Entry {
        key: "quality_medium",
        id: "Sedang",
        en: "Medium",
    },
    Entry {
        key: "quality_low",
        id: "Rendah",
        en: "Low",
    },
    Entry {
        key: "quality_insufficient",
        id: "Tidak cukup",
        en: "Insufficient",
    },
    Entry {
        key: "symptom_risk_emergency",
        id: "Darurat",
        en: "Emergency",
    },
    Entry {
        key: "symptom_risk_urgent",
        id: "Perlu segera",
        en: "Urgent",
    },
    Entry {
        key: "symptom_risk_elevated",
        id: "Perlu perhatian",
        en: "Needs attention",
    },
    Entry {
        key: "symptom_risk_low",
        id: "Rendah",
        en: "Low",
    },
    Entry {
        key: "symptom_risk_unknown",
        id: "Belum diketahui",
        en: "Unknown",
    },
    Entry {
        key: "system_cardiovascular",
        id: "Kardiovaskular",
        en: "Cardiovascular",
    },
    Entry {
        key: "system_respiratory",
        id: "Pernapasan",
        en: "Respiratory",
    },
    Entry {
        key: "system_nervous",
        id: "Saraf",
        en: "Nervous",
    },
    Entry {
        key: "system_digestive",
        id: "Pencernaan",
        en: "Digestive",
    },
    Entry {
        key: "system_musculoskeletal",
        id: "Muskuloskeletal",
        en: "Musculoskeletal",
    },
    Entry {
        key: "system_skin",
        id: "Kulit",
        en: "Skin",
    },
    Entry {
        key: "system_urinary",
        id: "Urinaria",
        en: "Urinary",
    },
    Entry {
        key: "system_endocrine",
        id: "Endokrin",
        en: "Endocrine",
    },
    Entry {
        key: "system_immune",
        id: "Imun",
        en: "Immune",
    },
    Entry {
        key: "system_mental",
        id: "Kesehatan mental",
        en: "Mental health",
    },
    Entry {
        key: "system_eyes_ears",
        id: "Mata & telinga",
        en: "Eyes & ears",
    },
    Entry {
        key: "system_reproductive",
        id: "Reproduksi",
        en: "Reproductive",
    },
];
