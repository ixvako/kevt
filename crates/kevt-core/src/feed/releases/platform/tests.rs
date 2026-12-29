use super::{Platform, PlatformError};

// Valid platform names covering typical triples and all allowed characters.
#[test]
fn platform_parse_accepts_allowed_characters() {
    for valid in [
        "windows-x86_64",
        "macos-aarch64",
        "linux-x86_64",
        "a",
        "0_9",
    ] {
        assert!(Platform::parse(valid).is_ok(), "{valid:?} should be valid");
    }
}

// Empty and disallowed characters must fail validation.
#[test]
fn platform_parse_rejects_invalid_text() {
    for invalid in [
        "",
        "Windows-x86_64",
        "linux x86_64",
        "linux.x86_64",
        "linux/x86_64",
        "linüx",
        "linux\n",
    ] {
        assert_eq!(
            Platform::parse(invalid),
            Err(PlatformError),
            "{invalid:?} should be rejected"
        );
    }
}

// Round-trips valid JSON, checks as_str, and ensures serde goes through
// TryFrom<String> instead of bypassing validation into the private field.
#[test]
fn platform_serde_validates_and_round_trips() {
    let parsed: Platform = serde_json::from_str(r#""windows-x86_64""#).expect("valid platform");
    assert_eq!(parsed.as_str(), "windows-x86_64");
    let json = serde_json::to_string(&parsed).expect("serialize platform");
    assert_eq!(json, r#""windows-x86_64""#);

    assert!(serde_json::from_str::<Platform>(r#""""#).is_err());
    assert!(serde_json::from_str::<Platform>(r#""Windows-x86_64""#).is_err());
    assert!(serde_json::from_str::<Platform>(r#""bad platform""#).is_err());
}
