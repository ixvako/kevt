use super::FeedVersion;
use crate::FeedVersionError;

// Valid "<major>.<minor>" strings parse, expose major/minor, and round-trip
// through Display.
#[test]
fn feed_version_parse_accepts_major_minor() {
    for valid in ["1.0", "0.0", "1.2", "10.25", "65535.65535"] {
        let parsed = FeedVersion::parse(valid).expect("valid feed version");
        assert_eq!(parsed.to_string(), valid);
    }

    let v = FeedVersion::parse("1.2").expect("valid feed version");
    assert_eq!(v.major(), 1);
    assert_eq!(v.minor(), 2);
}

// Empty text, wrong part counts, empty parts, leading zeros, non-digits, signs
// and overflow must all be rejected.
#[test]
fn feed_version_parse_rejects_invalid_inputs() {
    for invalid in [
        "", "1", "1.0.0", "1.", ".0", "01.0", "1.00", "00.0", "a.0", "1.b", "1.-0", "+1.0", "1.0 ",
        "65536.0", "0.65536",
    ] {
        assert_eq!(
            FeedVersion::parse(invalid),
            Err(FeedVersionError),
            "{invalid:?} should be rejected"
        );
    }
}

// Ensures serde decodes from JSON string via TryFrom<String> and encodes back
// as a "<major>.<minor>" string (not an object { "major": 1, "minor": 0 }).
#[test]
fn feed_version_serde_round_trips_as_string() {
    let parsed: FeedVersion = serde_json::from_str(r#""1.0""#).expect("valid feed version json");
    let json = serde_json::to_string(&parsed).expect("serialize feed version");
    assert_eq!(json, r#""1.0""#);

    assert!(serde_json::from_str::<FeedVersion>(r#""1""#).is_err());
    assert!(serde_json::from_str::<FeedVersion>(r#"1"#).is_err());
    assert!(serde_json::from_str::<FeedVersion>(r#"{"major":1,"minor":0}"#).is_err());
}

// Ensures Display prints the expected error message.
#[test]
fn feed_version_error_display_names_feed_version() {
    assert_eq!(FeedVersionError.to_string(), "invalid feed version");
}
