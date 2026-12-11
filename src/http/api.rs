use laravel::http::StatusCode;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

/// The stable error envelope the mobile app parses.
pub fn error(
    status: StatusCode,
    code: &str,
    message: impl Into<String>,
    field: Option<&str>,
    request_id: Option<&str>,
) -> Response {
    let mut error = json!({
        "code": code,
        "message": message.into(),
    });
    if let Some(field) = field {
        error["field"] = json!(field);
    }
    if let Some(request_id) = request_id {
        error["requestId"] = json!(request_id);
    }
    (status, Json(json!({ "error": error }))).into_response()
}

pub fn unauthenticated(message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(StatusCode::UNAUTHORIZED, "UNAUTHENTICATED", message, None, request_id)
}

pub fn validation_error(field: &str, message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(
        StatusCode::UNPROCESSABLE_ENTITY,
        "VALIDATION_ERROR",
        message,
        Some(field),
        request_id,
    )
}

pub fn not_found(message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(StatusCode::NOT_FOUND, "NOT_FOUND", message, None, request_id)
}

pub fn conflict(code: &str, message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(StatusCode::CONFLICT, code, message, None, request_id)
}

pub fn bad_request(message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(StatusCode::BAD_REQUEST, "BAD_REQUEST", message, None, request_id)
}

pub fn server_error(message: impl Into<String>, request_id: Option<&str>) -> Response {
    error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "INTERNAL_ERROR",
        message,
        None,
        request_id,
    )
}

pub fn db_error(err: impl std::fmt::Display, request_id: Option<&str>) -> Response {
    server_error(format!("Database error: {err}"), request_id)
}

pub fn ok<T: Serialize>(value: T) -> Response {
    Json(json!(value)).into_response()
}

pub fn created<T: Serialize>(value: T) -> Response {
    (StatusCode::CREATED, Json(json!(value))).into_response()
}

/// Serialize a response body so it can be stored for idempotent replays.
pub fn body_of<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string())
}

pub fn replay(body: &str) -> Response {
    match serde_json::from_str::<Value>(body) {
        Ok(value) => Json(value).into_response(),
        Err(_) => server_error("stored response is invalid", None),
    }
}
