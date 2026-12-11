use std::str::FromStr;

use laravel::db::{Connection, connection};
use laravel::time::Timestamp;

/// The connection every handler uses unless a request asks for another one.
pub async fn default_connection() -> Result<Connection, laravel::Error> {
    let name = laravel::config().database.default.clone();
    connection(&name)
}

/// Parse an RFC 3339 timestamp coming from JSON or a query string.
pub fn parse_timestamp(value: &str) -> Option<Timestamp> {
    Timestamp::from_str(value.trim()).ok()
}

/// Format a timestamp the way the mobile contract expects it (RFC 3339, UTC).
pub fn format_timestamp(timestamp: &Timestamp) -> String {
    timestamp.to_string()
}
