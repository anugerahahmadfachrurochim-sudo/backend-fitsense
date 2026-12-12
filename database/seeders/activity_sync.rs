use super::text::Entry;

pub(super) const PAGE: &str = "activity_sync";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "connected",
        id: "Sinkronisasi aktivitas terhubung",
        en: "Activity sync connected",
    },
    Entry {
        key: "not_connected",
        id: "Sinkronisasi aktivitas belum terhubung",
        en: "Activity sync not connected",
    },
    Entry {
        key: "configured_message",
        id: "Sinkronkan aktivitas dari layanan pelacakanmu.",
        en: "Sync activities from your tracking service.",
    },
    Entry {
        key: "not_configured_message",
        id: "Server belum dikonfigurasi untuk sinkronisasi aktivitas.",
        en: "The server is not configured for activity sync.",
    },
    Entry {
        key: "connect",
        id: "Hubungkan",
        en: "Connect",
    },
    Entry {
        key: "sync_activities",
        id: "Sinkronkan aktivitas",
        en: "Sync activities",
    },
    Entry {
        key: "disconnect",
        id: "Putuskan koneksi",
        en: "Disconnect",
    },
    Entry {
        key: "last_synced",
        id: "Sinkron terakhir",
        en: "Last synced",
    },
    Entry {
        key: "connect_instructions",
        id: "Buka URL berikut di browser, izinkan akses, lalu tempel kode otorisasi yang diterima.",
        en: "Open this URL in a browser, allow access, then paste the authorization code you receive.",
    },
    Entry {
        key: "authorization_code",
        id: "Kode otorisasi",
        en: "Authorization code",
    },
];
