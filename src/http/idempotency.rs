use laravel::db::Connection;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// A stable hash of a JSON payload: object keys are sorted so two equivalent
/// requests (same fields, different order) hash the same.
pub fn request_hash(payload: &Value) -> String {
    let canonical = canonicalize(payload);
    let text = serde_json::to_string(&canonical).unwrap_or_default();
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut sorted = Map::new();
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(b.0));
            for (key, value) in entries {
                sorted.insert(key.clone(), canonicalize(value));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonicalize).collect()),
        other => other.clone(),
    }
}

#[derive(Debug)]
pub enum IdempotencyOutcome {
    /// No stored request: perform the work and store the response.
    Fresh,
    /// The same key and payload were seen before: return the stored response.
    Replay(String),
    /// The key was reused with a different payload.
    Conflict,
}

/// Look up an idempotency key for this user.
pub async fn begin(conn: &Connection, uid: &str, key: &str, hash: &str) -> Result<IdempotencyOutcome, laravel::Error> {
    let row = conn
        .query(
            "SELECT request_hash, response_body FROM idempotency_keys WHERE uid = $1 AND idempotency_key = $2 LIMIT 1",
        )
        .bind(uid.to_string())
        .bind(key.to_string())
        .select_one()
        .await?;

    let Some(row) = row else {
        return Ok(IdempotencyOutcome::Fresh);
    };

    let stored_hash: String = row.try_get("request_hash")?;
    if stored_hash != hash {
        return Ok(IdempotencyOutcome::Conflict);
    }
    let body: String = row.try_get("response_body")?;
    Ok(IdempotencyOutcome::Replay(body))
}

/// Remember the response for a key so replays return the exact same body.
pub async fn store(
    conn: &Connection,
    uid: &str,
    key: &str,
    hash: &str,
    response_body: &str,
) -> Result<(), laravel::Error> {
    conn.query(
        "INSERT INTO idempotency_keys (uid, idempotency_key, request_hash, response_body)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (uid, idempotency_key) DO NOTHING",
    )
    .bind(uid.to_string())
    .bind(key.to_string())
    .bind(hash.to_string())
    .bind(response_body.to_string())
    .statement()
    .await?;
    Ok(())
}
