use super::UtcTimestamp;
use crate::UtcTimestampError;

// Valid UTC timestamps parse, expose all six getters, and round-trip through
// Display.
#[test]
fn utc_timestamp_parse_accepts_valid_timestamps() {
    let ts = UtcTimestamp::parse("2026-01-15T12:34:56Z").expect("valid timestamp");
    assert_eq!(ts.year(), 2026);
    assert_eq!(ts.month(), 1);
    assert_eq!(ts.day(), 15);
    assert_eq!(ts.hour(), 12);
    assert_eq!(ts.minute(), 34);
    assert_eq!(ts.second(), 56);
    assert_eq!(ts.to_string(), "2026-01-15T12:34:56Z");

    for valid in [
        "1970-01-01T00:00:00Z",
        "9999-12-31T23:59:59Z",
        "2024-02-29T12:00:00Z", // leap year divisible by 4
        "2000-02-29T00:00:00Z", // leap year divisible by 400
    ] {
        let parsed = UtcTimestamp::parse(valid).expect("valid timestamp");
        assert_eq!(parsed.to_string(), valid);
    }
}

// Empty text, wrong length and non-ASCII input fail before field checks.
#[test]
fn utc_timestamp_parse_rejects_empty_and_wrong_format() {
    assert_eq!(UtcTimestamp::parse(""), Err(UtcTimestampError::Empty));
    for invalid in [
        "2026-01-01T00:00:00",       // missing Z
        "2026-01-01T00:00:00+00:00", // offset instead of Z
        "2026-01-01T00:00:00.000Z",  // fractional seconds
        "2026-01-01T00:00:00é",      // non-ASCII
    ] {
        assert_eq!(
            UtcTimestamp::parse(invalid),
            Err(UtcTimestampError::InvalidFormat),
            "{invalid:?} should be InvalidFormat"
        );
    }
}

// Wrong separators or lowercase 't'/'z' fail with MissingLiteral.
#[test]
fn utc_timestamp_parse_rejects_wrong_literals() {
    for invalid in [
        "2026/01-01T00:00:00Z",
        "2026-01/01T00:00:00Z",
        "2026-01-01 00:00:00Z",
        "2026-01-01t00:00:00Z",
        "2026-01-01T00-00:00Z",
        "2026-01-01T00:00-00Z",
        "2026-01-01T00:00:00z",
    ] {
        assert_eq!(
            UtcTimestamp::parse(invalid),
            Err(UtcTimestampError::MissingLiteral),
            "{invalid:?} should be MissingLiteral"
        );
    }
}

// Out-of-range dates, non-leap Feb 29, and signed digits must fail with
// InvalidDate.
#[test]
fn utc_timestamp_parse_rejects_invalid_dates() {
    for invalid in [
        "1969-12-31T23:59:59Z", // before 1970
        "2026-00-01T00:00:00Z", // month 0
        "2026-13-01T00:00:00Z", // month 13
        "2026-01-00T00:00:00Z", // day 0
        "2026-01-32T00:00:00Z", // Jan 32
        "2026-04-31T00:00:00Z", // Apr 31
        "2026-02-29T00:00:00Z", // non-leap year
        "2100-02-29T00:00:00Z", // century non-leap year
        "abcd-01-01T00:00:00Z", // non-digits
        "2026-+1-01T00:00:00Z", // '+' accepted by u8::from_str without digit check
        "+999-01-01T00:00:00Z", // '+' in year
    ] {
        assert_eq!(
            UtcTimestamp::parse(invalid),
            Err(UtcTimestampError::InvalidDate),
            "{invalid:?} should be InvalidDate"
        );
    }
}

// Out-of-range times, leap seconds and signed digits must fail with
// InvalidTime.
#[test]
fn utc_timestamp_parse_rejects_invalid_times() {
    for invalid in [
        "2026-01-01T24:00:00Z",
        "2026-01-01T00:60:00Z",
        "2026-01-01T00:00:60Z",
        "2026-01-01Txx:00:00Z",
        "2026-01-01T+0:00:00Z", // '+' accepted by u8::from_str without digit check
    ] {
        assert_eq!(
            UtcTimestamp::parse(invalid),
            Err(UtcTimestampError::InvalidTime),
            "{invalid:?} should be InvalidTime"
        );
    }
}

// Derived Ord matches chronological order because fields run year -> second.
#[test]
fn utc_timestamp_orders_chronologically() {
    let times = [
        "2025-12-31T23:59:59Z",
        "2026-01-01T00:00:00Z",
        "2026-01-01T00:00:01Z",
        "2026-01-01T00:01:00Z",
        "2026-01-01T01:00:00Z",
        "2026-01-02T00:00:00Z",
        "2026-02-01T00:00:00Z",
    ]
    .map(|s| UtcTimestamp::parse(s).expect("valid timestamp"));

    for pair in times.windows(2) {
        assert!(pair[0] < pair[1], "{} should be < {}", pair[0], pair[1]);
    }
}

// Ensures serde decodes from JSON string via TryFrom<String> and encodes back
// as a UTC string rather than an object.
#[test]
fn utc_timestamp_serde_round_trips_as_string() {
    let parsed: UtcTimestamp =
        serde_json::from_str(r#""2026-01-01T00:00:00Z""#).expect("valid timestamp json");
    let json = serde_json::to_string(&parsed).expect("serialize timestamp");
    assert_eq!(json, r#""2026-01-01T00:00:00Z""#);

    assert!(serde_json::from_str::<UtcTimestamp>(r#""""#).is_err());
    assert!(serde_json::from_str::<UtcTimestamp>(r#""2026-02-29T00:00:00Z""#).is_err());
    assert!(serde_json::from_str::<UtcTimestamp>(r#"1700000000"#).is_err());
}
