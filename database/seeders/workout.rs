use super::text::Entry;

pub(super) const PAGE: &str = "workout";

pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        key: "next_workout",
        id: "Latihan berikutnya",
        en: "Next workout",
    },
    Entry {
        key: "full_body_strength",
        id: "Full Body Strength",
        en: "Full Body Strength",
    },
    Entry {
        key: "warmup",
        id: "Pemanasan",
        en: "Warm-up",
    },
    Entry {
        key: "strength",
        id: "Kekuatan",
        en: "Strength",
    },
    Entry {
        key: "minutes",
        id: "menit",
        en: "min",
    },
    Entry {
        key: "start_workout",
        id: "Mulai latihan",
        en: "Start workout",
    },
    Entry {
        key: "exercises",
        id: "Gerakan",
        en: "Exercises",
    },
    Entry {
        key: "view_plan",
        id: "Lihat rencana",
        en: "View plan",
    },
    Entry {
        key: "workout_detail",
        id: "Detail latihan",
        en: "Workout details",
    },
    Entry {
        key: "bodyweight_squat",
        id: "Bodyweight Squat",
        en: "Bodyweight Squat",
    },
    Entry {
        key: "dumbbell_press",
        id: "Dumbbell Press",
        en: "Dumbbell Press",
    },
    Entry {
        key: "mountain_climbers",
        id: "Mountain Climbers",
        en: "Mountain Climbers",
    },
    Entry {
        key: "exercise_sets_reps",
        id: "{sets} set • {reps} repetisi",
        en: "{sets} sets • {reps} reps",
    },
    Entry {
        key: "exercise_sets_seconds",
        id: "{sets} set • {seconds} detik",
        en: "{sets} sets • {seconds} sec",
    },
    Entry {
        key: "mark_complete",
        id: "Tandai selesai",
        en: "Mark complete",
    },
    Entry {
        key: "completed_exercise",
        id: "Selesai",
        en: "Completed",
    },
];
