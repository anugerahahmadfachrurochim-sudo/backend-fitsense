use super::text::Entry;

pub(super) const PAGE: &str = "settings";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "title",
        id: "Pengaturan",
        en: "Settings",
    },
    Entry {
        key: "edit_profile",
        id: "Edit profil",
        en: "Edit profile",
    },
    Entry {
        key: "save_changes",
        id: "Simpan perubahan",
        en: "Save changes",
    },
    Entry {
        key: "sign_out",
        id: "Keluar",
        en: "Sign out",
    },
    Entry {
        key: "confirm_sign_out",
        id: "Apakah kamu yakin ingin keluar dari akun ini?",
        en: "Are you sure you want to sign out?",
    },
    Entry {
        key: "profile_updated",
        id: "Profil berhasil diperbarui.",
        en: "Profile updated.",
    },
    Entry {
        key: "fill_required",
        id: "Field ini wajib diisi.",
        en: "This field is required.",
    },
    Entry {
        key: "choose_gender",
        id: "Pilih gender",
        en: "Choose gender",
    },
    Entry {
        key: "notifications",
        id: "Notifikasi",
        en: "Notifications",
    },
    Entry {
        key: "privacy",
        id: "Privasi dan keamanan",
        en: "Privacy and security",
    },
    Entry {
        key: "help_center",
        id: "Pusat bantuan",
        en: "Help center",
    },
    Entry {
        key: "subtitle",
        id: "Akun, notifikasi, privasi, dan bantuan",
        en: "Account, notifications, privacy, and help",
    },
    Entry {
        key: "menu",
        id: "Semua pengaturan",
        en: "All settings",
    },
    Entry {
        key: "edit_profile_subtitle",
        id: "Ubah nama, bio, dan data tubuh",
        en: "Change name, bio, and body data",
    },
    Entry {
        key: "notify_workout",
        id: "Pengingat latihan",
        en: "Workout reminders",
    },
    Entry {
        key: "notify_workout_subtitle",
        id: "Ingatkan sesi latihan dan istirahat.",
        en: "Remind you about sessions and rest.",
    },
    Entry {
        key: "notify_health",
        id: "Peringatan kesehatan",
        en: "Health alerts",
    },
    Entry {
        key: "notify_health_subtitle",
        id: "Hasil pengukuran dan tanda yang perlu ditinjau.",
        en: "Measurement results and signs worth reviewing.",
    },
    Entry {
        key: "notify_insights",
        id: "Insight mingguan",
        en: "Weekly insights",
    },
    Entry {
        key: "notify_insights_subtitle",
        id: "Ringkasan progres setiap minggu.",
        en: "A weekly progress summary.",
    },
    Entry {
        key: "notify_marketing",
        id: "Promosi dan produk",
        en: "Promotions and product news",
    },
    Entry {
        key: "notify_marketing_subtitle",
        id: "Tips dan informasi fitur baru.",
        en: "Tips and new feature updates.",
    },
    Entry {
        key: "location",
        id: "Izin lokasi",
        en: "Location permissions",
    },
    Entry {
        key: "location_subtitle",
        id: "Kelola akses GPS untuk pelacakan aktivitas.",
        en: "Manage GPS access for activity tracking.",
    },
    Entry {
        key: "privacy_policy",
        id: "Kebijakan privasi",
        en: "Privacy policy",
    },
    Entry {
        key: "privacy_body",
        id: "FitSense menyimpan data kesehatan hanya untuk akun Anda. Data dikirim melalui koneksi terenkripsi, disimpan untuk menjalankan fitur, dan dapat diekspor atau dihapus. Hasil kesehatan bersifat skrining, bukan diagnosis medis.",
        en: "FitSense stores health data only for your account. Data travels over encrypted connections, is kept to run the features, and can be exported or deleted. Health results are screening, not a medical diagnosis.",
    },
    Entry {
        key: "terms",
        id: "Syarat & ketentuan",
        en: "Terms of service",
    },
    Entry {
        key: "terms_body",
        id: "FitSense adalah alat bantu kebugaran dan skrining edukatif. Aplikasi tidak menggantikan tenaga kesehatan profesional. Gunakan sesuai kemampuan Anda dan hentikan aktivitas bila merasa nyeri atau sakit.",
        en: "FitSense is a fitness and educational screening aid. It does not replace professional healthcare. Use it within your ability and stop exercising if you feel pain or unwell.",
    },
    Entry {
        key: "export_data",
        id: "Ekspor data",
        en: "Export data",
    },
    Entry {
        key: "export_data_subtitle",
        id: "Minta salinan data akun Anda.",
        en: "Request a copy of your account data.",
    },
    Entry {
        key: "export_data_body",
        id: "Permintaan ekspor akan diproses lewat dukungan. Hubungi support@fitsense.app dari email akun Anda.",
        en: "Export requests are handled through support. Contact support@fitsense.app from your account email.",
    },
    Entry {
        key: "delete_account",
        id: "Hapus akun",
        en: "Delete account",
    },
    Entry {
        key: "delete_account_subtitle",
        id: "Hapus akun dan data terkait secara permanen.",
        en: "Permanently remove your account and related data.",
    },
    Entry {
        key: "delete_account_confirm",
        id: "Hapus akun ini permanen? Tindakan ini tidak bisa dibatalkan.",
        en: "Delete this account permanently? This cannot be undone.",
    },
    Entry {
        key: "delete_account_failed",
        id: "Akun belum bisa dihapus. Periksa koneksi atau hubungi dukungan jika masalah berlanjut.",
        en: "The account could not be deleted. Check your connection or contact support if the problem continues.",
    },
    Entry {
        key: "delete_account_reauth_required",
        id: "Sesi keamanan sudah kedaluwarsa. Masuk kembali untuk mengonfirmasi identitas, lalu coba hapus akun lagi.",
        en: "For security, sign in again to confirm your identity, then try deleting the account again.",
    },
    Entry {
        key: "delete_account_success",
        id: "Akun berhasil dihapus.",
        en: "Account deleted.",
    },
    Entry {
        key: "support_and_about",
        id: "Bantuan & tentang",
        en: "Support & about",
    },
    Entry {
        key: "help_center_body",
        id: "Butuh bantuan? Kirim pertanyaan ke support@fitsense.app dan kami akan membantu.",
        en: "Need help? Email support@fitsense.app and we will help.",
    },
    Entry {
        key: "licenses",
        id: "Lisensi open source",
        en: "Open source licenses",
    },
    Entry {
        key: "version",
        id: "Versi aplikasi",
        en: "App version",
    },
    Entry {
        key: "about_body",
        id: "FitSense membantu Anda berolahraga, memantau tanda vital, dan memahami data tubuh dengan penjelasan yang jelas.",
        en: "FitSense helps you exercise, track vital signs, and understand your body data with clear explanations.",
    },
    Entry {
        key: "notification_preference",
        id: "Preferensi notifikasi disimpan di perangkat ini.",
        en: "Notification preferences are saved on this device.",
    },
];
