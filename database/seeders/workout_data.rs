use laravel::db::Connection;

struct Plan {
    id: &'static str,
    title: &'static str,
    title_en: &'static str,
    description: &'static str,
    description_en: &'static str,
    duration_minutes: i32,
    level: &'static str,
    is_featured: bool,
}

struct Exercise {
    id: &'static str,
    plan_id: &'static str,
    name: &'static str,
    name_en: &'static str,
    instructions: &'static str,
    instructions_en: &'static str,
    sets: i32,
    repetitions: i32,
    duration_seconds: Option<i32>,
    rest_seconds: i32,
    sort_order: i32,
}

const PLANS: &[Plan] = &[
    Plan {
        id: "plan-beginner-full-body",
        title: "Latihan Seluruh Tubuh Pemula",
        title_en: "Full Body Beginner",
        description: "Latihan seluruh tubuh untuk pemula.",
        description_en: "Full-body training for beginners.",
        duration_minutes: 25,
        level: "beginner",
        is_featured: true,
    },
    Plan {
        id: "plan-cardio-light",
        title: "Kardio Ringan",
        title_en: "Light Cardio",
        description: "Kardio ringan untuk kebugaran harian.",
        description_en: "Light cardio for everyday fitness.",
        duration_minutes: 20,
        level: "beginner",
        is_featured: false,
    },
    Plan {
        id: "plan-core-strength",
        title: "Kekuatan Inti Tubuh",
        title_en: "Core Strength",
        description: "Penguatan inti tubuh dengan gerakan sederhana.",
        description_en: "Core strengthening with simple movements.",
        duration_minutes: 18,
        level: "intermediate",
        is_featured: false,
    },
];

const EXERCISES: &[Exercise] = &[
    Exercise {
        id: "ex-beginner-squat",
        plan_id: "plan-beginner-full-body",
        name: "Squat Berat Badan",
        name_en: "Bodyweight Squat",
        instructions: "3 set squat dengan postur tegak.",
        instructions_en: "3 sets of squats with an upright posture.",
        sets: 3,
        repetitions: 12,
        duration_seconds: None,
        rest_seconds: 60,
        sort_order: 1,
    },
    Exercise {
        id: "ex-beginner-pushup",
        plan_id: "plan-beginner-full-body",
        name: "Push Up",
        name_en: "Push Up",
        instructions: "3 set push up, lutut boleh menyentuh lantai.",
        instructions_en: "3 sets of push-ups; knees may touch the floor.",
        sets: 3,
        repetitions: 10,
        duration_seconds: None,
        rest_seconds: 60,
        sort_order: 2,
    },
    Exercise {
        id: "ex-beginner-plank",
        plan_id: "plan-beginner-full-body",
        name: "Plank",
        name_en: "Plank",
        instructions: "Tahan posisi plank.",
        instructions_en: "Hold the plank position.",
        sets: 3,
        repetitions: 1,
        duration_seconds: Some(30),
        rest_seconds: 45,
        sort_order: 3,
    },
    Exercise {
        id: "ex-cardio-jog",
        plan_id: "plan-cardio-light",
        name: "Jogging di Tempat",
        name_en: "Jogging in Place",
        instructions: "Jogging ringan dengan ritme stabil.",
        instructions_en: "Light jogging at a steady rhythm.",
        sets: 1,
        repetitions: 1,
        duration_seconds: Some(600),
        rest_seconds: 60,
        sort_order: 1,
    },
    Exercise {
        id: "ex-cardio-jack",
        plan_id: "plan-cardio-light",
        name: "Jumping Jack",
        name_en: "Jumping Jack",
        instructions: "Lakukan jumping jack dengan ritme nyaman.",
        instructions_en: "Do jumping jacks at a comfortable rhythm.",
        sets: 3,
        repetitions: 20,
        duration_seconds: None,
        rest_seconds: 45,
        sort_order: 2,
    },
    Exercise {
        id: "ex-core-crunch",
        plan_id: "plan-core-strength",
        name: "Crunch",
        name_en: "Crunch",
        instructions: "Angkat bahu perlahan, punggung bawah tetap menempel.",
        instructions_en: "Lift your shoulders slowly, keeping your lower back on the floor.",
        sets: 3,
        repetitions: 15,
        duration_seconds: None,
        rest_seconds: 45,
        sort_order: 1,
    },
    Exercise {
        id: "ex-core-bridge",
        plan_id: "plan-core-strength",
        name: "Jembatan Pinggul",
        name_en: "Glute Bridge",
        instructions: "Angkat pinggul, tahan sebentar di atas.",
        instructions_en: "Lift your hips and hold briefly at the top.",
        sets: 3,
        repetitions: 12,
        duration_seconds: None,
        rest_seconds: 45,
        sort_order: 2,
    },
    Exercise {
        id: "ex-core-bird-dog",
        plan_id: "plan-core-strength",
        name: "Bird Dog",
        name_en: "Bird Dog",
        instructions: "Rentangkan tangan dan kaki berlawanan secara bergantian.",
        instructions_en: "Extend opposite arm and leg alternately.",
        sets: 3,
        repetitions: 10,
        duration_seconds: None,
        rest_seconds: 40,
        sort_order: 3,
    },
];

pub async fn seed(conn: &Connection) -> laravel::Result<()> {
    for plan in PLANS {
        conn.query(
            "INSERT INTO workout_plans
                 (id, title, description, duration_minutes, level, is_featured, title_en, description_en)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (id) DO UPDATE SET
                 title = EXCLUDED.title,
                 description = EXCLUDED.description,
                 duration_minutes = EXCLUDED.duration_minutes,
                 level = EXCLUDED.level,
                 is_featured = EXCLUDED.is_featured,
                 title_en = EXCLUDED.title_en,
                 description_en = EXCLUDED.description_en",
        )
        .bind(plan.id.to_string())
        .bind(plan.title.to_string())
        .bind(plan.description.to_string())
        .bind(plan.duration_minutes)
        .bind(plan.level.to_string())
        .bind(plan.is_featured)
        .bind(plan.title_en.to_string())
        .bind(plan.description_en.to_string())
        .statement()
        .await?;
    }

    for exercise in EXERCISES {
        conn.query(
            "INSERT INTO workout_exercises
                 (id, plan_id, name, instructions, sets, repetitions, duration_seconds, rest_seconds, sort_order, name_en, instructions_en)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (id) DO UPDATE SET
                 plan_id = EXCLUDED.plan_id,
                 name = EXCLUDED.name,
                 instructions = EXCLUDED.instructions,
                 sets = EXCLUDED.sets,
                 repetitions = EXCLUDED.repetitions,
                 duration_seconds = EXCLUDED.duration_seconds,
                 rest_seconds = EXCLUDED.rest_seconds,
                 sort_order = EXCLUDED.sort_order,
                 name_en = EXCLUDED.name_en,
                 instructions_en = EXCLUDED.instructions_en",
        )
        .bind(exercise.id.to_string())
        .bind(exercise.plan_id.to_string())
        .bind(exercise.name.to_string())
        .bind(exercise.instructions.to_string())
        .bind(exercise.sets)
        .bind(exercise.repetitions)
        .bind(exercise.duration_seconds)
        .bind(exercise.rest_seconds)
        .bind(exercise.sort_order)
        .bind(exercise.name_en.to_string())
        .bind(exercise.instructions_en.to_string())
        .statement()
        .await?;
    }

    Ok(())
}
