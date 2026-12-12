use super::text::Entry;

pub(super) const PAGE: &str = "nutrition";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "title",
        id: "Nutrisi & kalori",
        en: "Nutrition & calories",
    },
    Entry {
        key: "log_meal",
        id: "Catat makanan",
        en: "Log meal",
    },
    Entry {
        key: "meal_name",
        id: "Nama makanan",
        en: "Food name",
    },
    Entry {
        key: "calories_kcal",
        id: "Kalori (kcal)",
        en: "Calories (kcal)",
    },
    Entry {
        key: "meal_type",
        id: "Waktu makan",
        en: "Meal type",
    },
    Entry {
        key: "breakfast",
        id: "Sarapan",
        en: "Breakfast",
    },
    Entry {
        key: "lunch",
        id: "Makan siang",
        en: "Lunch",
    },
    Entry {
        key: "dinner",
        id: "Makan malam",
        en: "Dinner",
    },
    Entry {
        key: "snack",
        id: "Camilan",
        en: "Snack",
    },
    Entry {
        key: "protein_grams",
        id: "Protein (g)",
        en: "Protein (g)",
    },
    Entry {
        key: "carbs_grams",
        id: "Karbo (g)",
        en: "Carbs (g)",
    },
    Entry {
        key: "fat_grams",
        id: "Lemak (g)",
        en: "Fat (g)",
    },
    Entry {
        key: "today_totals",
        id: "Total hari ini",
        en: "Today’s totals",
    },
    Entry {
        key: "no_meals_yet",
        id: "Belum ada makanan",
        en: "No meals yet",
    },
    Entry {
        key: "no_meals_message",
        id: "Catat makanan pertama untuk melihat total kalori dan makro hari ini.",
        en: "Log your first meal to see today’s calories and macros.",
    },
    Entry {
        key: "meal_saved",
        id: "Makanan dicatat.",
        en: "Meal logged.",
    },
    Entry {
        key: "name_required",
        id: "Nama wajib diisi",
        en: "Name is required",
    },
    Entry {
        key: "activity_calories_unit",
        id: "Kalori",
        en: "Calories",
    },
    Entry {
        key: "kcal_unit",
        id: "kcal",
        en: "kcal",
    },
];
