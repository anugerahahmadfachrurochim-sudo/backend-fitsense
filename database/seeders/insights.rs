use super::text::Entry;

pub(super) const PAGE: &str = "insights";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "personal_insights",
        id: "Insight personal",
        en: "Personal insights",
    },
    Entry {
        key: "recovery_check_in",
        id: "Recovery check-in",
        en: "Recovery check-in",
    },
    Entry {
        key: "view_detail",
        id: "Lihat detail",
        en: "View detail",
    },
    Entry {
        key: "insight_disclaimer",
        id: "Bukan diagnosis medis. Gunakan sebagai panduan kebiasaan.",
        en: "Not a medical diagnosis. Use this as a habit guide.",
    },
];
