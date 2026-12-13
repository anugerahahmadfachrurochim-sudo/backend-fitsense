//! Locale negotiation and the bilingual message catalog for API responses.
//!
//! API payloads keep stable ids/enums next to localized text, so clients can
//! render either language without guessing. Indonesian is the default to
//! preserve existing behavior; English is used when requested.

use laravel::prelude::*;

use crate::http::query::query_param;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    Id,
    En,
}

impl Locale {
    pub fn code(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }

    pub fn from_tag(tag: &str) -> Self {
        if tag.trim().to_ascii_lowercase().starts_with("en") {
            Self::En
        } else {
            Self::Id
        }
    }

    /// Prefer an explicit `?locale=`, then `Accept-Language`, then Indonesian.
    pub fn from_request(request: &Request) -> Self {
        query_param(request, "locale")
            .map(|value| Self::from_tag(&value))
            .or_else(|| request.header("accept-language").map(Self::from_tag))
            .unwrap_or_default()
    }

    pub fn message(self, key: &'static str) -> &'static str {
        message(self, key)
    }
}

/// Resolve a stable message key in the requested locale. Unknown keys return
/// the key itself so a missing translation is visible, never silently wrong.
pub fn message(locale: Locale, key: &'static str) -> &'static str {
    match locale {
        Locale::Id => indonesian(key),
        Locale::En => english(key),
    }
}

fn indonesian(key: &'static str) -> &'static str {
    match key {
        "disclaimer_health" => {
            "Ringkasan skrining ini bukan diagnosis medis dan tidak menggantikan pemeriksaan dokter."
        }
        "disclaimer_symptoms" => {
            "Hasil ini adalah skrining edukatif, bukan diagnosis medis. Segera hubungi layanan darurat bila gejala berat atau memburuk."
        }
        "not_measured" => "Belum diukur",
        "screening_only" => "Hasil ini hanya skrining edukasional, bukan diagnosis.",
        "consult" => "Konsultasikan hasil dengan tenaga kesehatan.",
        "emergency" => "Segera hubungi layanan darurat bila gejala berat atau memburuk.",
        "urgency_emergency" => "Segera cari bantuan darurat",
        "urgency_urgent" => "Periksa ke dokter hari ini",
        "urgency_consult_doctor" => "Jadwalkan konsultasi dokter",
        "urgency_self_care" => "Istirahat & pantau di rumah",
        "validation_choose_symptom" => "Pilih minimal satu gejala.",
        "validation_unknown_symptom" => "Gejala tidak dikenal",
        "validation_duration_range" => "Durasi harus antara 0 dan 365 hari.",
        "validation_severity_values" => "Severity harus mild, moderate, atau severe.",
        "validation_invalid_json" => "Format data tidak valid.",
        "validation_plan_required" => "ID rencana latihan wajib diisi.",
        "validation_completion_after_start" => "Waktu selesai harus setelah waktu mulai.",
        "idempotency_key_reused" => "Kunci idempotensi ini sudah dipakai untuk permintaan yang berbeda.",
        "not_found_user" => "Pengguna tidak ditemukan.",
        "validation_title_required" => "Judul wajib diisi.",
        "validation_duration_minutes_range" => "Durasi harus antara 1 dan 1440 menit.",
        "validation_body_metric_required" => "Minimal satu data tubuh wajib diisi.",
        "validation_weight_range" => "Berat harus antara 20 dan 300 kg.",
        "validation_body_fat_range" => "Lemak tubuh harus antara 1 dan 70 persen.",
        "validation_muscle_range" => "Massa otot harus antara 5 dan 150 kg.",
        "validation_waist_range" => "Lingkar pinggang harus antara 30 dan 250 cm.",
        "validation_calorie_target" => "Target kalori harus antara 800 dan 6000.",
        "validation_active_minutes" => "Menit aktif harus antara 0 dan 600.",
        "validation_step_target" => "Target langkah harus antara 0 dan 100000.",
        "validation_workout_target" => "Target workout harus antara 0 dan 21.",
        "validation_target_weight" => "Berat target harus antara 20 dan 300 kg.",
        "validation_measurement_required" => "Minimal satu pengukuran wajib diisi.",
        "validation_measurement_positive" => "Nilai pengukuran harus lebih dari nol.",
        "validation_heart_rate_max" => "Detak jantung maksimal 300 bpm.",
        "validation_sleep_max" => "Durasi tidur tidak boleh lebih dari 24 jam.",
        "validation_food_name_required" => "Nama makanan wajib diisi.",
        "validation_calories_range" => "Kalori harus antara 0 dan 10000.",
        "validation_macro_range" => "Nilai makro harus antara 0 dan 1000 gram.",
        "validation_meal_type" => "Waktu makan harus breakfast, lunch, dinner, atau snack.",
        "validation_first_name_required" => "Nama depan wajib diisi.",
        "validation_last_name_required" => "Nama belakang wajib diisi.",
        "validation_height_range" => "Tinggi harus antara 80 dan 250 cm.",
        "validation_birth_date_invalid" => "Tanggal lahir harus tanggal yang valid.",
        "validation_birth_date_future" => "Tanggal lahir tidak boleh di masa depan.",
        "validation_gender" => "Gender harus male, female, atau other.",
        "validation_units" => "Satuan harus metric atau imperial.",
        "validation_activity_level" => "Level aktivitas tidak valid.",
        "validation_fitness_goal" => "Tujuan fitness tidak valid.",
        "validation_locale" => "Bahasa harus id atau en.",
        "validation_bio_length" => "Bio maksimal 500 karakter.",
        "validation_avatar_url" => "Foto profil tidak valid.",
        "validation_avatar_size" => "Foto profil terlalu besar.",
        "integration_not_configured" => "Sinkronisasi aktivitas belum dikonfigurasi di server ini.",
        "validation_auth_code_required" => "Kode otorisasi wajib diisi.",
        "integration_save_failed" => "Integrasi aktivitas gagal disimpan.",
        "integration_exchange_failed" => "Kode otorisasi tidak dapat ditukar.",
        "integration_not_connected" => "Hubungkan layanan aktivitas sebelum sinkronisasi.",
        "integration_reconnect_required" => "Hubungkan ulang layanan aktivitas untuk memperbarui sesi.",
        "integration_refresh_failed" => "Sesi layanan aktivitas tidak dapat diperbarui.",
        "integration_sync_failed" => "Aktivitas tidak dapat dibaca dari layanan pelacakan.",
        "activity_synced_title" => "Aktivitas tersinkronisasi",
        _ => key,
    }
}

fn english(key: &'static str) -> &'static str {
    match key {
        "disclaimer_health" => {
            "This screening summary is not a medical diagnosis and does not replace a professional examination."
        }
        "disclaimer_symptoms" => {
            "This result is educational screening, not a medical diagnosis. Seek emergency help immediately if symptoms are severe or worsening."
        }
        "not_measured" => "Not measured",
        "screening_only" => "This result is educational screening, not a diagnosis.",
        "consult" => "Discuss these results with a qualified healthcare professional.",
        "emergency" => "Seek emergency help now if symptoms are severe or worsening.",
        "urgency_emergency" => "Seek emergency help now",
        "urgency_urgent" => "See a doctor today",
        "urgency_consult_doctor" => "Schedule a doctor consultation",
        "urgency_self_care" => "Rest & monitor at home",
        "validation_choose_symptom" => "Choose at least one symptom.",
        "validation_unknown_symptom" => "Unknown symptom",
        "validation_duration_range" => "Duration must be between 0 and 365 days.",
        "validation_severity_values" => "Severity must be mild, moderate, or severe.",
        "validation_invalid_json" => "Invalid JSON body.",
        "validation_plan_required" => "Plan ID is required.",
        "validation_completion_after_start" => "Completion time must be after the start time.",
        "idempotency_key_reused" => "This idempotency key was already used with a different request.",
        "not_found_user" => "User not found.",
        "validation_title_required" => "Title is required.",
        "validation_duration_minutes_range" => "Duration must be between 1 and 1440 minutes.",
        "validation_body_metric_required" => "At least one body metric is required.",
        "validation_weight_range" => "Weight must be between 20 and 300 kg.",
        "validation_body_fat_range" => "Body fat must be between 1 and 70 percent.",
        "validation_muscle_range" => "Muscle mass must be between 5 and 150 kg.",
        "validation_waist_range" => "Waist must be between 30 and 250 cm.",
        "validation_calorie_target" => "Calorie target must be between 800 and 6000.",
        "validation_active_minutes" => "Active minutes must be between 0 and 600.",
        "validation_step_target" => "Step target must be between 0 and 100000.",
        "validation_workout_target" => "Workout target must be between 0 and 21.",
        "validation_target_weight" => "Target weight must be between 20 and 300 kg.",
        "validation_measurement_required" => "At least one measurement is required.",
        "validation_measurement_positive" => "Measurement value must be greater than zero.",
        "validation_heart_rate_max" => "Heart rate must be at most 300 bpm.",
        "validation_sleep_max" => "Sleep duration cannot exceed 24 hours.",
        "validation_food_name_required" => "Food name is required.",
        "validation_calories_range" => "Calories must be between 0 and 10000.",
        "validation_macro_range" => "Macro value must be between 0 and 1000 grams.",
        "validation_meal_type" => "Meal type must be breakfast, lunch, dinner, or snack.",
        "validation_first_name_required" => "First name is required.",
        "validation_last_name_required" => "Last name is required.",
        "validation_height_range" => "Height must be between 80 and 250 cm.",
        "validation_birth_date_invalid" => "Birth date must be a valid date.",
        "validation_birth_date_future" => "Birth date cannot be in the future.",
        "validation_gender" => "Gender must be male, female, or other.",
        "validation_units" => "Units must be metric or imperial.",
        "validation_activity_level" => "Activity level is invalid.",
        "validation_fitness_goal" => "Fitness goal is invalid.",
        "validation_locale" => "Locale must be id or en.",
        "validation_bio_length" => "Bio must be 500 characters or fewer.",
        "validation_avatar_url" => "Profile photo is invalid.",
        "validation_avatar_size" => "Profile photo is too large.",
        "integration_not_configured" => "Activity sync is not configured on this server.",
        "validation_auth_code_required" => "Authorization code is required.",
        "integration_save_failed" => "Activity integration was not saved.",
        "integration_exchange_failed" => "Could not exchange the authorization code.",
        "integration_not_connected" => "Connect activity sync before syncing.",
        "integration_reconnect_required" => "Reconnect activity sync to refresh the session.",
        "integration_refresh_failed" => "Could not refresh the activity sync session.",
        "integration_sync_failed" => "Could not read activities from the tracking service.",
        "activity_synced_title" => "Synced activity",
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tags_normalize_to_supported_languages() {
        assert_eq!(Locale::from_tag("en-US"), Locale::En);
        assert_eq!(Locale::from_tag("id-ID"), Locale::Id);
        assert_eq!(Locale::from_tag("fr"), Locale::Id);
        assert_eq!(Locale::default(), Locale::Id);
    }

    #[test]
    fn known_messages_are_translated_in_both_locales() {
        for key in [
            "disclaimer_health",
            "disclaimer_symptoms",
            "not_measured",
            "urgency_emergency",
        ] {
            assert_ne!(message(Locale::Id, key), key);
            assert_ne!(message(Locale::En, key), key);
            assert_ne!(
                message(Locale::Id, key),
                message(Locale::En, key),
                "expected a real translation for {key}"
            );
        }
    }

    #[test]
    fn unknown_keys_fall_back_visibly() {
        assert_eq!(message(Locale::Id, "unknown_key"), "unknown_key");
        assert_eq!(message(Locale::En, "unknown_key"), "unknown_key");
    }
}
