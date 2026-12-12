use super::text::Entry;

pub(super) const PAGE: &str = "activity";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "title",
        id: "Aktivitas",
        en: "Activity",
    },
    Entry {
        key: "choose_sport",
        id: "Pilih olahraga",
        en: "Choose a sport",
    },
    Entry {
        key: "jogging",
        id: "Joging",
        en: "Jogging",
    },
    Entry {
        key: "fitness",
        id: "Fitness",
        en: "Fitness",
    },
    Entry {
        key: "gym",
        id: "Gym",
        en: "Gym",
    },
    Entry {
        key: "home_workout",
        id: "Workout di rumah",
        en: "Home workout",
    },
    Entry {
        key: "start_sport",
        id: "Mulai olahraga",
        en: "Start sport",
    },
    Entry {
        key: "start_activity",
        id: "Mulai aktivitas",
        en: "Start activity",
    },
    Entry {
        key: "live_gps_feature",
        id: "GPS live dan pelacakan rute",
        en: "Live GPS and route tracking",
    },
    Entry {
        key: "open_street_map_feature",
        id: "Peta OpenStreetMap gratis",
        en: "Free OpenStreetMap map",
    },
    Entry {
        key: "route_line_feature",
        id: "Garis rute yang sudah dilewati",
        en: "Line for the route already covered",
    },
    Entry {
        key: "distance_meters",
        id: "meter",
        en: "meters",
    },
    Entry {
        key: "distance_kilometers",
        id: "kilometer",
        en: "kilometers",
    },
    Entry {
        key: "average_speed",
        id: "Kecepatan rata-rata",
        en: "Average speed",
    },
    Entry {
        key: "max_speed",
        id: "Kecepatan maks",
        en: "Max speed",
    },
    Entry {
        key: "ml_intensity",
        id: "Intensitas ML",
        en: "ML intensity",
    },
    Entry {
        key: "ml_score",
        id: "Skor",
        en: "Score",
    },
    Entry {
        key: "ml_confidence",
        id: "Keyakinan",
        en: "Confidence",
    },
    Entry {
        key: "intensity_high",
        id: "Tinggi",
        en: "High",
    },
    Entry {
        key: "intensity_moderate",
        id: "Sedang",
        en: "Moderate",
    },
    Entry {
        key: "intensity_light",
        id: "Ringan",
        en: "Light",
    },
    Entry {
        key: "recommendation_hydrate_recover",
        id: "Pertahankan hidrasi dan lakukan pemulihan setelah aktivitas.",
        en: "Stay hydrated and recover after the activity.",
    },
    Entry {
        key: "recommendation_increase_gradually",
        id: "Tingkatkan durasi secara bertahap sesuai kemampuan.",
        en: "Increase duration gradually according to your ability.",
    },
    Entry {
        key: "gps_searching",
        id: "Mencari sinyal GPS...",
        en: "Searching for GPS signal...",
    },
    Entry {
        key: "gps_ready",
        id: "GPS aktif",
        en: "GPS active",
    },
    Entry {
        key: "gps_permission_denied",
        id: "Izin lokasi ditolak.",
        en: "Location permission denied.",
    },
    Entry {
        key: "gps_service_disabled",
        id: "Layanan lokasi tidak aktif.",
        en: "Location service is disabled.",
    },
    Entry {
        key: "gps_unavailable",
        id: "GPS tidak tersedia.",
        en: "GPS unavailable.",
    },
    Entry {
        key: "saved",
        id: "Aktivitas tersimpan.",
        en: "Activity saved.",
    },
    Entry {
        key: "save_failed",
        id: "Gagal menyimpan aktivitas.",
        en: "Failed to save activity.",
    },
    Entry {
        key: "tracked_activity",
        id: "Aktivitas terlacak",
        en: "Tracked activity",
    },
    Entry {
        key: "distance",
        id: "Jarak",
        en: "Distance",
    },
    Entry {
        key: "pace",
        id: "Pace",
        en: "Pace",
    },
    Entry {
        key: "speed",
        id: "Kecepatan",
        en: "Speed",
    },
    Entry {
        key: "elevation",
        id: "Elevasi",
        en: "Elevation",
    },
    Entry {
        key: "pause",
        id: "Jeda",
        en: "Pause",
    },
    Entry {
        key: "resume",
        id: "Lanjutkan",
        en: "Resume",
    },
    Entry {
        key: "finish",
        id: "Selesai",
        en: "Finish",
    },
    Entry {
        key: "add_activity",
        id: "Tambah aktivitas",
        en: "Add activity",
    },
    Entry {
        key: "recent_activity",
        id: "Aktivitas terbaru",
        en: "Recent activity",
    },
    Entry {
        key: "today",
        id: "Hari ini • {minutes} menit",
        en: "Today • {minutes} min",
    },
    Entry {
        key: "average",
        id: "Rata-rata • {bpm} bpm",
        en: "Average • {bpm} bpm",
    },
    Entry {
        key: "walking",
        id: "Jalan kaki",
        en: "Walking",
    },
    Entry {
        key: "running",
        id: "Lari",
        en: "Running",
    },
    Entry {
        key: "cycling",
        id: "Bersepeda",
        en: "Cycling",
    },
    Entry {
        key: "duration",
        id: "Durasi",
        en: "Duration",
    },
    Entry {
        key: "heart_rate",
        id: "Denyut jantung",
        en: "Heart rate",
    },
    Entry {
        key: "no_activity",
        id: "Belum ada aktivitas yang dicatat.",
        en: "No activity has been logged yet.",
    },
    Entry {
        key: "log_activity_title",
        id: "Catat aktivitas",
        en: "Log activity",
    },
    Entry {
        key: "type",
        id: "Jenis aktivitas",
        en: "Activity type",
    },
    Entry {
        key: "save_activity",
        id: "Simpan aktivitas",
        en: "Save activity",
    },
    Entry {
        key: "select_activity",
        id: "Pilih aktivitas",
        en: "Select activity",
    },
    Entry {
        key: "date",
        id: "Tanggal",
        en: "Date",
    },
    Entry {
        key: "duration_minutes",
        id: "Durasi (menit)",
        en: "Duration (minutes)",
    },
    Entry {
        key: "calories_burned",
        id: "Kalori terbakar",
        en: "Calories burned",
    },
    Entry {
        key: "optional_notes",
        id: "Catatan (opsional)",
        en: "Notes (optional)",
    },
];
