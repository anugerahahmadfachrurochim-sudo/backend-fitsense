use super::text::Entry;

pub(super) const PAGE: &str = "home";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "good_morning",
        id: "Selamat pagi,",
        en: "Good morning,",
    },
    Entry {
        key: "today",
        id: "Hari ini",
        en: "Today",
    },
    Entry {
        key: "snapshot",
        id: "Ringkasan hari ini",
        en: "Today’s snapshot",
    },
    Entry {
        key: "small_steps",
        id: "Langkah kecil,\nmomentum besar.",
        en: "Small steps,\nbig momentum.",
    },
    Entry {
        key: "activity_goal",
        id: "{percent}% dari target aktivitas harianmu",
        en: "{percent}% of your daily activity goal",
    },
    Entry {
        key: "your_metrics",
        id: "Metrikmu",
        en: "Your metrics",
    },
    Entry {
        key: "see_all",
        id: "Lihat semua",
        en: "See all",
    },
    Entry {
        key: "kcal_burned",
        id: "kalori terbakar",
        en: "kcal burned",
    },
    Entry {
        key: "bpm_average",
        id: "rata-rata bpm",
        en: "bpm average",
    },
    Entry {
        key: "active_minutes",
        id: "menit aktif",
        en: "active minutes",
    },
    Entry {
        key: "workouts",
        id: "latihan",
        en: "workouts",
    },
    Entry {
        key: "first_insight",
        id: "Insight pertamamu",
        en: "Your first insight",
    },
    Entry {
        key: "complete_workout",
        id: "Selesaikan latihan untuk membuka rekomendasi personal.",
        en: "Complete a workout to unlock a personalized recommendation.",
    },
];
