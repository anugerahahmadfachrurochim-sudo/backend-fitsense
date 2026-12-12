use super::text::Entry;

pub(super) const PAGE: &str = "states";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "home_load_failed_title",
        id: "Gagal memuat beranda",
        en: "Could not load home",
    },
    Entry {
        key: "load_failed_title",
        id: "Gagal memuat data",
        en: "Could not load data",
    },
    Entry {
        key: "load_failed_message",
        id: "Periksa koneksi internetmu, lalu coba lagi.",
        en: "Check your connection and try again.",
    },
    Entry {
        key: "retry",
        id: "Coba lagi",
        en: "Retry",
    },
    Entry {
        key: "invalid_number",
        id: "Masukkan angka yang valid",
        en: "Enter a valid number",
    },
    Entry {
        key: "invalid_number_input",
        id: "Angka tidak valid",
        en: "Enter a valid number",
    },
];
