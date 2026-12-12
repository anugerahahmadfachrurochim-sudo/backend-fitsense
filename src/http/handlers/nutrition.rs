use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::http::api;
use crate::http::auth::{authenticate, require_uid};
use crate::http::db::{default_connection, format_timestamp, parse_timestamp};
use crate::http::idempotency::{self, IdempotencyOutcome};
use crate::http::query::query_param;
use crate::localization::Locale;

#[laravel::input]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NutritionInput {
    pub meal_type: Option<String>,
    pub name: String,
    pub calories: f64,
    pub protein_g: Option<f64>,
    pub carbs_g: Option<f64>,
    pub fat_g: Option<f64>,
    pub serving_size: Option<String>,
    pub consumed_at: Option<String>,
}

fn entry_json(row: &laravel::db::Row) -> serde_json::Value {
    let consumed_at: Option<Timestamp> = row.try_get("consumed_at").ok();
    json!({
        "id": row.try_get::<String>("id").unwrap_or_default(),
        "mealType": row.try_get::<String>("meal_type").unwrap_or_else(|_| "snack".to_string()),
        "name": row.try_get::<String>("name").unwrap_or_default(),
        "calories": row.try_get::<f64>("calories").unwrap_or(0.0),
        "proteinG": row.try_get::<f64>("protein_g").unwrap_or(0.0),
        "carbsG": row.try_get::<f64>("carbs_g").unwrap_or(0.0),
        "fatG": row.try_get::<f64>("fat_g").unwrap_or(0.0),
        "servingSize": row.try_get::<String>("serving_size").ok(),
        "consumedAt": consumed_at.as_ref().map(format_timestamp),
        "source": row.try_get::<String>("source").unwrap_or_else(|_| "manual".to_string()),
    })
}

pub async fn index(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let date = query_param(&request, "date").unwrap_or_else(|| laravel::time::today().to_string());

    let rows = conn
        .query(
            "SELECT id, meal_type, name, calories, protein_g, carbs_g, fat_g, serving_size, consumed_at, source
             FROM nutrition_entries
             WHERE uid = $1 AND consumed_at::date = $2::date
             ORDER BY consumed_at ASC",
        )
        .bind(uid.clone())
        .bind(date.clone())
        .select()
        .await
        .unwrap_or_default();

    let entries: Vec<serde_json::Value> = rows.iter().map(entry_json).collect();
    let calories: f64 = rows
        .iter()
        .map(|row| row.try_get::<f64>("calories").unwrap_or(0.0))
        .sum();
    let protein: f64 = rows
        .iter()
        .map(|row| row.try_get::<f64>("protein_g").unwrap_or(0.0))
        .sum();
    let carbs: f64 = rows
        .iter()
        .map(|row| row.try_get::<f64>("carbs_g").unwrap_or(0.0))
        .sum();
    let fat: f64 = rows.iter().map(|row| row.try_get::<f64>("fat_g").unwrap_or(0.0)).sum();

    api::ok(json!({
        "date": date,
        "totals": {
            "calories": calories,
            "proteinG": protein,
            "carbsG": carbs,
            "fatG": fat,
        },
        "entries": entries,
    }))
}

pub async fn store(request: Request) -> Response {
    let claims = match authenticate(&request).await {
        Ok(claims) => claims,
        Err(response) => return response,
    };
    let locale = Locale::from_request(&request);
    let request_id = request.id().map(str::to_string);
    let request_id = request_id.as_deref();
    let uid = require_uid(&claims);
    let payload: NutritionInput = match request.json() {
        Ok(payload) => payload,
        Err(_) => {
            return api::validation_error("body", locale.message("validation_invalid_json"), request_id);
        }
    };

    if payload.name.trim().is_empty() {
        return api::validation_error("name", locale.message("validation_food_name_required"), request_id);
    }
    if !(0.0..=10_000.0).contains(&payload.calories) {
        return api::validation_error("calories", locale.message("validation_calories_range"), request_id);
    }
    for (field, value) in [
        ("proteinG", payload.protein_g),
        ("carbsG", payload.carbs_g),
        ("fatG", payload.fat_g),
    ] {
        if let Some(value) = value
            && !(0.0..=1000.0).contains(&value)
        {
            return api::validation_error(field, locale.message("validation_macro_range"), request_id);
        }
    }
    let meal_type = payload.meal_type.clone().unwrap_or_else(|| "snack".to_string());
    if !["breakfast", "lunch", "dinner", "snack"].contains(&meal_type.as_str()) {
        return api::validation_error("mealType", locale.message("validation_meal_type"), request_id);
    }
    let consumed_at = payload
        .consumed_at
        .as_deref()
        .and_then(parse_timestamp)
        .unwrap_or_else(Timestamp::now);

    let conn = match default_connection().await {
        Ok(conn) => conn,
        Err(err) => return api::db_error(err, request_id),
    };

    let idempotency_key = request.header("idempotency-key").map(str::to_string);
    let hash = idempotency::request_hash(&serde_json::to_value(&payload).unwrap_or_default());
    if let Some(key) = idempotency_key.as_deref() {
        match idempotency::begin(&conn, &uid, key, &hash).await {
            Ok(IdempotencyOutcome::Replay(body)) => return api::replay(&body),
            Ok(IdempotencyOutcome::Conflict) => {
                return api::conflict(
                    "IDEMPOTENCY_KEY_REUSED",
                    locale.message("idempotency_key_reused"),
                    request_id,
                );
            }
            Ok(IdempotencyOutcome::Fresh) => {}
            Err(err) => return api::db_error(err, request_id),
        }
    }

    let id = Uuid::new_v4().to_string();
    let row = conn
        .query(
            "INSERT INTO nutrition_entries (id, uid, meal_type, name, calories, protein_g, carbs_g, fat_g, serving_size, consumed_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
             RETURNING id, meal_type, name, calories, protein_g, carbs_g, fat_g, serving_size, consumed_at, source",
        )
        .bind(id)
        .bind(uid.clone())
        .bind(meal_type)
        .bind(payload.name.trim().to_string())
        .bind(payload.calories)
        .bind(payload.protein_g.unwrap_or(0.0))
        .bind(payload.carbs_g.unwrap_or(0.0))
        .bind(payload.fat_g.unwrap_or(0.0))
        .bind(payload.serving_size.clone())
        .bind(consumed_at)
        .select_one()
        .await;

    match row {
        Ok(Some(row)) => {
            let body = entry_json(&row);
            if let Some(key) = idempotency_key.as_deref()
                && let Err(err) = idempotency::store(&conn, &uid, key, &hash, &api::body_of(&body)).await
            {
                return api::db_error(err, request_id);
            }
            api::ok(body)
        }
        Ok(None) => api::server_error("nutrition insert returned no row", request_id),
        Err(err) => api::db_error(err, request_id),
    }
}
