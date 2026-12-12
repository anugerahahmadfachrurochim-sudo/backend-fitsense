use super::text::Entry;

pub(super) const PAGE: &str = "auth";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "auth_title",
        id: "Selamat datang kembali",
        en: "Welcome back",
    },
    Entry {
        key: "auth_subtitle",
        id: "Masuk untuk melanjutkan perjalanan fitness-mu.",
        en: "Sign in to continue your fitness journey.",
    },
    Entry {
        key: "connecting",
        id: "Menghubungkan...",
        en: "Connecting...",
    },
    Entry {
        key: "terms_notice",
        id: "Dengan melanjutkan, kamu menyetujui Terms dan Privacy Policy kami.",
        en: "By continuing, you agree to our Terms and Privacy Policy.",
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
