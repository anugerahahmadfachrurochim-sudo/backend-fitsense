use super::text::Entry;

pub(super) const PAGE: &str = "health";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "summary",
        id: "Ringkasan kesehatan",
        en: "Health summary",
    },
    Entry {
        key: "resting_heart_rate",
        id: "Denyut nadi istirahat",
        en: "Resting heart rate",
    },
    Entry {
        key: "last_measured",
        id: "Terakhir diukur",
        en: "Last measured",
    },
    Entry {
        key: "source",
        id: "Sumber data",
        en: "Data source",
    },
    Entry {
        key: "readings_count",
        id: "Jumlah pengukuran",
        en: "Readings",
    },
    Entry {
        key: "no_health_data",
        id: "Belum ada data kesehatan",
        en: "No health data yet",
    },
    Entry {
        key: "no_health_data_message",
        id: "Catat pengukuran pertama untuk melihat tren jantungmu.",
        en: "Log your first measurement to see your heart trends.",
    },
    Entry {
        key: "add_measurement",
        id: "Catat pengukuran",
        en: "Log measurement",
    },
    Entry {
        key: "save_measurement",
        id: "Simpan pengukuran",
        en: "Save measurement",
    },
    Entry {
        key: "measurement_saved",
        id: "Pengukuran tersimpan",
        en: "Measurement saved",
    },
    Entry {
        key: "alerts",
        id: "Peringatan kesehatan",
        en: "Health alerts",
    },
    Entry {
        key: "no_health_alerts",
        id: "Tidak ada peringatan aktif",
        en: "No active alerts",
    },
    Entry {
        key: "no_health_alerts_message",
        id: "Backend belum menemukan pola yang perlu perhatian.",
        en: "No patterns need attention yet.",
    },
    Entry {
        key: "sleep_minutes_label",
        id: "Tidur (menit)",
        en: "Sleep (minutes)",
    },
    Entry {
        key: "and_heart",
        id: "Kesehatan & jantung",
        en: "Health & heart",
    },
    Entry {
        key: "heart_rate_detail",
        id: "Detail denyut nadi",
        en: "Heart rate detail",
    },
    Entry {
        key: "stale_health_data",
        id: "Data mungkin tidak terbaru",
        en: "Data may be stale",
    },
    Entry {
        key: "offline_cached_data",
        id: "Menampilkan data tersimpan. Periksa koneksi internetmu.",
        en: "Showing saved data. Check your connection.",
    },
    Entry {
        key: "pending_sync_writes.one",
        id: "{count} perubahan menunggu sinkronisasi.",
        en: "{count} change waiting to sync.",
    },
    Entry {
        key: "pending_sync_writes.other",
        id: "{count} perubahan menunggu sinkronisasi.",
        en: "{count} changes waiting to sync.",
    },
    Entry {
        key: "measurement_queued",
        id: "Pengukuran disimpan dan akan dikirim saat online.",
        en: "Measurement saved and will sync when you are online.",
    },
    Entry {
        key: "changes_queued",
        id: "Perubahan disimpan dan akan dikirim saat online.",
        en: "Changes saved and will sync when you are online.",
    },
    Entry {
        key: "view_heart_rate",
        id: "Lihat denyut nadi",
        en: "View heart rate",
    },
    Entry {
        key: "min_heart_rate_label",
        id: "Denyut minimum",
        en: "Minimum heart rate",
    },
    Entry {
        key: "max_heart_rate_label",
        id: "Denyut maksimum",
        en: "Maximum heart rate",
    },
    Entry {
        key: "heart_rate_detail_value",
        id: "istirahat {resting} bpm · maks {max}",
        en: "resting {resting} bpm · max {max}",
    },
    Entry {
        key: "source_manual",
        id: "Input manual",
        en: "Manual entry",
    },
    Entry {
        key: "source_sensor",
        id: "Sensor",
        en: "Sensor",
    },
    Entry {
        key: "source_wearable",
        id: "Wearable",
        en: "Wearable",
    },
    Entry {
        key: "source_gps",
        id: "GPS",
        en: "GPS",
    },
    Entry {
        key: "source_activity_sync",
        id: "Sinkronisasi aktivitas",
        en: "Activity sync",
    },
    Entry {
        key: "source_glucometer",
        id: "Glukometer",
        en: "Glucometer",
    },
    Entry {
        key: "source_ecg",
        id: "ECG",
        en: "ECG",
    },
    Entry {
        key: "source_lab",
        id: "Hasil lab",
        en: "Lab result",
    },
    Entry {
        key: "source_integration",
        id: "Integrasi",
        en: "Integration",
    },
    Entry {
        key: "source_body_metrics",
        id: "Data tubuh",
        en: "Body metrics",
    },
    Entry {
        key: "source_activity",
        id: "Aktivitas",
        en: "Activity",
    },
];
