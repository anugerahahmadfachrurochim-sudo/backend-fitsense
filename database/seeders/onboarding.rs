use super::text::Entry;

pub(super) const PAGE: &str = "onboarding";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "onboarding_title",
        id: "Fitness yang memahami dirimu.",
        en: "Fitness that understands you.",
    },
    Entry {
        key: "onboarding_subtitle",
        id: "Bangun kebiasaan yang terasa personal, terukur, dan berkelanjutan.",
        en: "Build habits that feel personal, measurable, and sustainable.",
    },
    Entry {
        key: "continue_with_google",
        id: "Lanjut dengan Google",
        en: "Continue with Google",
    },
    Entry {
        key: "legal_prefix",
        id: "Dengan melanjutkan, kamu menyetujui ",
        en: "By continuing, you agree to our ",
    },
    Entry {
        key: "legal_conjunction",
        id: " dan ",
        en: " and ",
    },
    Entry {
        key: "legal_suffix",
        id: ".",
        en: ".",
    },
];
