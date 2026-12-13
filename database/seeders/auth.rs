use super::text::Entry;

pub(super) const PAGE: &str = "auth";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "connecting",
        id: "Menghubungkan...",
        en: "Connecting...",
    },
    Entry {
        key: "google_account_unavailable",
        id: "Akun Google tidak dapat dibaca.",
        en: "Your Google account could not be read.",
    },
    Entry {
        key: "login_failed",
        id: "Login gagal. Silakan coba lagi.",
        en: "Login failed. Please try again.",
    },
    Entry {
        key: "login_network_failed",
        id: "Login gagal. Periksa koneksi internet kamu.",
        en: "Login failed. Check your internet connection.",
    },
];
