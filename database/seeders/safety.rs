use super::text::Entry;

pub(super) const PAGE: &str = "safety";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "safety_emergency",
        id: "Ada tanda bahaya. Segera cari bantuan darurat.",
        en: "A danger sign is present. Seek emergency help now.",
    },
    Entry {
        key: "safety_urgent_consult",
        id: "Disarankan segera konsultasi dengan tenaga kesehatan.",
        en: "Prompt consultation with a healthcare professional is advised.",
    },
    Entry {
        key: "safety_mental_health",
        id: "Pertimbangkan dukungan kesehatan mental profesional.",
        en: "Consider professional mental-health support.",
    },
    Entry {
        key: "limitation_not_diagnosis",
        id: "Hasil ini skrining, bukan diagnosis medis.",
        en: "This is screening, not a medical diagnosis.",
    },
    Entry {
        key: "limitation_organ_inferred",
        id: "Sistem organ disimpulkan dari data yang Anda berikan, bukan pemeriksaan langsung.",
        en: "Organ systems are inferred from the data you provided, not directly examined.",
    },
    Entry {
        key: "limitation_user_data",
        id: "Kualitas hasil bergantung pada data yang dimasukkan.",
        en: "Result quality depends on the data entered.",
    },
    Entry {
        key: "limitation_ml_not_validated",
        id: "Model ML medis belum divalidasi secara independen.",
        en: "Medical ML models have not been independently validated.",
    },
];
