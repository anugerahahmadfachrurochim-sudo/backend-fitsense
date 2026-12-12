use super::text::Entry;

pub(super) const PAGE: &str = "navigation";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "profile",
        id: "Profil",
        en: "Profile",
    },
    Entry {
        key: "menu",
        id: "Menu",
        en: "Menu",
    },
    Entry {
        key: "health_menu",
        id: "Kesehatan",
        en: "Health",
    },
    Entry {
        key: "training_menu",
        id: "Latihan",
        en: "Training",
    },
    Entry {
        key: "account_menu",
        id: "Akun",
        en: "Account",
    },
    Entry {
        key: "your_workouts",
        id: "Latihanmu",
        en: "Your workouts",
    },
    Entry {
        key: "plans_sessions",
        id: "Rencana dan sesi latihan akan tersedia di sini.",
        en: "Plans and sessions will live here.",
    },
    Entry {
        key: "your_progress",
        id: "Progresmu",
        en: "Your progress",
    },
    Entry {
        key: "log_activity",
        id: "Catat aktivitas untuk melihat progres dari waktu ke waktu.",
        en: "Log activity to see your progress over time.",
    },
];
