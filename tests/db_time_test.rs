use app::http::db::{format_timestamp, parse_timestamp};
use laravel::time::Timestamp;

#[test]
fn parses_and_formats_rfc3339_timestamps_for_database_boundaries() {
    let timestamp = parse_timestamp("2026-12-11T10:15:30Z").expect("valid RFC3339 timestamp");

    assert_eq!(format_timestamp(&timestamp), "2026-12-11T10:15:30Z");
}

#[test]
fn timestamp_round_trip_preserves_fractional_seconds() {
    let timestamp = parse_timestamp("2026-12-11T10:15:30.123456Z").expect("valid fractional RFC3339 timestamp");
    let reparsed: Timestamp = parse_timestamp(&format_timestamp(&timestamp)).expect("formatted timestamp is parseable");

    assert_eq!(format_timestamp(&reparsed), "2026-12-11T10:15:30.123456Z");
}
