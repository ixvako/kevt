use super::{AppId, AppIdError};

// Valid reverse-DNS and simple lowercase identifiers using all allowed
// character classes.
#[test]
fn app_id_parse_accepts_valid_identifiers() {
    for valid in [
        "com.acme.monitor",
        "org.example.my-app_2",
        "a.b",
        "simple",
        "0_9-a",
    ] {
        assert!(AppId::parse(valid).is_ok(), "{valid:?} should be valid");
    }
}

// Empty text, disallowed characters, path separators, leading/trailing dots
// and ".." must all be rejected so AppId stays safe in cross-platform paths.
#[test]
fn app_id_parse_rejects_invalid_identifiers() {
    for invalid in [
        "",
        ".",
        "..",
        ".com.acme",
        "com.acme.",
        "com..acme",
        "../escape",
        "com/acme",
        "com\\acme",
        "Com.Acme.Monitor",
        "com.acme monitor",
        "café.app",
        "com.acme\n",
    ] {
        assert_eq!(
            AppId::parse(invalid),
            Err(AppIdError),
            "{invalid:?} should be rejected"
        );
    }
}

// Round-trips valid JSON, checks as_str, and ensures serde goes through
// TryFrom<String> instead of bypassing validation into the private field.
#[test]
fn app_id_serde_validates_and_round_trips() {
    let parsed: AppId = serde_json::from_str(r#""com.acme.monitor""#).expect("valid app id");
    assert_eq!(parsed.as_str(), "com.acme.monitor");
    let json = serde_json::to_string(&parsed).expect("serialize app id");
    assert_eq!(json, r#""com.acme.monitor""#);

    assert!(serde_json::from_str::<AppId>(r#""""#).is_err());
    assert!(serde_json::from_str::<AppId>(r#""../escape""#).is_err());
    assert!(serde_json::from_str::<AppId>(r#""com..acme""#).is_err());
    assert!(serde_json::from_str::<AppId>(r#""Com.Acme""#).is_err());
}

// Checks Display formatting so error messages clearly name the failing field.
#[test]
fn app_id_error_display_names_app_id() {
    assert_eq!(AppIdError.to_string(), "invalid app id");
}
