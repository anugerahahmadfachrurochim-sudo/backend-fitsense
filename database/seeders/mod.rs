use laravel::db::seeder;

/// Repeatable seed data: workout plans and their exercises. Uses stable ids
/// and `ON CONFLICT DO NOTHING`, so running it again never duplicates rows.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let conn = crate::http::db::default_connection().await?;

    let plans = [
        (
            "plan-beginner-full-body",
            "Full Body Beginner",
            "Latihan seluruh tubuh untuk pemula.",
            25,
            "beginner",
            true,
        ),
        (
            "plan-cardio-light",
            "Light Cardio",
            "Kardio ringan untuk kebugaran harian.",
            20,
            "beginner",
            false,
        ),
        (
            "plan-core-strength",
            "Core Strength",
            "Penguatan inti tubuh dengan gerakan sederhana.",
            18,
            "intermediate",
            false,
        ),
    ];

    for (id, title, description, duration_minutes, level, is_featured) in plans {
        conn.query(
            "INSERT INTO workout_plans (id, title, description, duration_minutes, level, is_featured)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(id.to_string())
        .bind(title.to_string())
        .bind(description.to_string())
        .bind(duration_minutes)
        .bind(level.to_string())
        .bind(is_featured)
        .statement()
        .await?;
    }

    let exercises = [
        (
            "ex-beginner-squat",
            "plan-beginner-full-body",
            "Bodyweight Squat",
            "3 set squat dengan postur tegak.",
            3,
            12,
            None::<i32>,
            60,
            1,
        ),
        (
            "ex-beginner-pushup",
            "plan-beginner-full-body",
            "Push Up",
            "3 set push up, lutut boleh menyentuh lantai.",
            3,
            10,
            None::<i32>,
            60,
            2,
        ),
        (
            "ex-beginner-plank",
            "plan-beginner-full-body",
            "Plank",
            "Tahan posisi plank.",
            3,
            1,
            Some(30),
            45,
            3,
        ),
        (
            "ex-cardio-jog",
            "plan-cardio-light",
            "Jogging di tempat",
            "Jogging ringan dengan ritme stabil.",
            1,
            1,
            Some(600),
            60,
            1,
        ),
        (
            "ex-cardio-jack",
            "plan-cardio-light",
            "Jumping Jack",
            "Lakukan jumping jack dengan ritme nyaman.",
            3,
            20,
            None::<i32>,
            45,
            2,
        ),
        (
            "ex-core-crunch",
            "plan-core-strength",
            "Crunch",
            "Angkat bahu perlahan, punggung bawah tetap menempel.",
            3,
            15,
            None::<i32>,
            45,
            1,
        ),
        (
            "ex-core-bridge",
            "plan-core-strength",
            "Glute Bridge",
            "Angkat pinggul, tahan sebentar di atas.",
            3,
            12,
            None::<i32>,
            45,
            2,
        ),
        (
            "ex-core-bird-dog",
            "plan-core-strength",
            "Bird Dog",
            "Rentangkan tangan dan kaki berlawanan secara bergantian.",
            3,
            10,
            None::<i32>,
            40,
            3,
        ),
    ];

    for (id, plan_id, name, instructions, sets, repetitions, duration_seconds, rest_seconds, sort_order) in exercises {
        conn.query(
            "INSERT INTO workout_exercises (id, plan_id, name, instructions, sets, repetitions, duration_seconds, rest_seconds, sort_order)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(id.to_string())
        .bind(plan_id.to_string())
        .bind(name.to_string())
        .bind(instructions.to_string())
        .bind(sets)
        .bind(repetitions)
        .bind(duration_seconds)
        .bind(rest_seconds)
        .bind(sort_order)
        .statement()
        .await?;
    }

    Ok(())
}
