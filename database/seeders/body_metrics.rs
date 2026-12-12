use super::text::Entry;

pub(super) const PAGE: &str = "body_metrics";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "no_body_metrics",
        id: "Belum ada data tubuh",
        en: "No body data yet",
    },
    Entry {
        key: "no_body_metrics_message",
        id: "Catat berat, lemak tubuh, massa otot, atau lingkar pinggang.",
        en: "Log weight, body fat, muscle mass, or waist.",
    },
    Entry {
        key: "log_body_metric",
        id: "Catat data tubuh",
        en: "Log body metric",
    },
    Entry {
        key: "weight_kg",
        id: "Berat (kg)",
        en: "Weight (kg)",
    },
    Entry {
        key: "body_fat_percent",
        id: "Lemak tubuh (%)",
        en: "Body fat (%)",
    },
    Entry {
        key: "muscle_mass_kg",
        id: "Massa otot (kg)",
        en: "Muscle mass (kg)",
    },
    Entry {
        key: "waist_cm",
        id: "Lingkar pinggang (cm)",
        en: "Waist (cm)",
    },
];
