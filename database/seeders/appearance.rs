use super::text::Entry;

pub(super) const PAGE: &str = "appearance";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "appearance",
        id: "Tampilan",
        en: "Appearance",
    },
    Entry {
        key: "appearance_description",
        id: "Pilih tampilan FitSense di perangkat ini.",
        en: "Choose how FitSense looks on this device.",
    },
    Entry {
        key: "follow_system",
        id: "Mengikuti tema ponsel secara otomatis",
        en: "Automatically follows your phone theme",
    },
    Entry {
        key: "system",
        id: "System",
        en: "System",
    },
    Entry {
        key: "light",
        id: "Light",
        en: "Light",
    },
    Entry {
        key: "night",
        id: "Night",
        en: "Night",
    },
];
