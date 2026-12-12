use super::text::Entry;

pub(super) const PAGE: &str = "goals";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "title",
        id: "Target & tujuan",
        en: "Goals & targets",
    },
    Entry {
        key: "subtitle",
        id: "Atur target harian dan mingguanmu.",
        en: "Set your daily and weekly targets.",
    },
    Entry {
        key: "daily_calorie_target",
        id: "Target kalori harian",
        en: "Daily calorie target",
    },
    Entry {
        key: "daily_active_minutes",
        id: "Menit aktif harian",
        en: "Daily active minutes",
    },
    Entry {
        key: "daily_step_target",
        id: "Target langkah harian",
        en: "Daily step target",
    },
    Entry {
        key: "weekly_workout_target",
        id: "Target workout mingguan",
        en: "Weekly workout target",
    },
    Entry {
        key: "target_weight_label",
        id: "Berat target (kg)",
        en: "Target weight (kg)",
    },
    Entry {
        key: "save_goals",
        id: "Simpan target",
        en: "Save goals",
    },
    Entry {
        key: "saved",
        id: "Target berhasil disimpan.",
        en: "Goals saved.",
    },
    Entry {
        key: "save_failed",
        id: "Gagal menyimpan target.",
        en: "Could not save goals.",
    },
];
