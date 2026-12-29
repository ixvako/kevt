use super::{Channel, ChannelError};

// Valid channel names covering all allowed character classes.
#[test]
fn channel_parse_accepts_allowed_characters() {
    for valid in ["stable", "beta-1", "nightly_2026", "a", "0"] {
        assert!(Channel::parse(valid).is_ok(), "{valid:?} should be valid");
    }
}

// Empty and disallowed characters must fail validation.
#[test]
fn channel_parse_rejects_invalid_text() {
    for invalid in [
        "", "Stable", "beta 1", "beta.1", "beta/1", "café", "stable\n",
    ] {
        assert_eq!(
            Channel::parse(invalid),
            Err(ChannelError),
            "{invalid:?} should be rejected"
        );
    }
}

// Round-trips valid JSON and ensures serde goes through TryFrom<String>
// instead of bypassing validation into the private field.
#[test]
fn channel_serde_validates_and_round_trips() {
    let parsed: Channel = serde_json::from_str(r#""stable""#).expect("valid channel");
    assert_eq!(parsed.as_str(), "stable");
    let json = serde_json::to_string(&parsed).expect("serialize channel");
    assert_eq!(json, r#""stable""#);

    assert!(serde_json::from_str::<Channel>(r#""""#).is_err());
    assert!(serde_json::from_str::<Channel>(r#""Stable""#).is_err());
    assert!(serde_json::from_str::<Channel>(r#""bad channel""#).is_err());
}
