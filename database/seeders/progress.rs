use super::text::Entry;

pub(super) const PAGE: &str = "progress";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "progress_summary",
        id: "Ringkasan progres",
        en: "Progress summary",
    },
    Entry {
        key: "this_week",
        id: "Minggu ini",
        en: "This week",
    },
    Entry {
        key: "consistency",
        id: "Konsistensi",
        en: "Consistency",
    },
    Entry {
        key: "completed",
        id: "Selesai",
        en: "Completed",
    },
    Entry {
        key: "calories",
        id: "Kalori",
        en: "Calories",
    },
    Entry {
        key: "active_days",
        id: "Hari aktif",
        en: "Active days",
    },
    Entry {
        key: "weekly_activity",
        id: "Aktivitas mingguan",
        en: "Weekly activity",
    },
    Entry {
        key: "keep_going",
        id: "Pertahankan ritmemu. Konsistensi mengalahkan intensitas sesaat.",
        en: "Keep your rhythm. Consistency beats occasional intensity.",
    },
];
