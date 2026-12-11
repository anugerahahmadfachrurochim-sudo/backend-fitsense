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
