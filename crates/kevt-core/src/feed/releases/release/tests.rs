use super::RawRelease;
use crate::ArtifactKind;

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn release_json(extra: &str) -> String {
    format!(
        r#"{{
            "version": "1.5.0",
            "channel": "stable",
            "platform": "windows-x86_64",
            "artifact": {{"locator":"opaque-string","sha256":"{HEX}","size":123456,"kind":"exec"}},
            "mandatory": false,
            "allow_downgrade": true,
            {extra}
            "rollback_safe": true
        }}"#
    )
}

// Valid JSON with min_downgrade_version deserialises cleanly and round-trips.
#[test]
fn raw_release_serde_round_trips_with_min_downgrade_version() {
    let json = release_json(r#""min_downgrade_version": "1.4.0","#);
    let parsed: RawRelease = serde_json::from_str(&json).expect("valid release");
    assert_eq!(parsed.version, "1.5.0");
    assert_eq!(parsed.channel.as_str(), "stable");
    assert_eq!(parsed.platform.as_str(), "windows-x86_64");
    assert_eq!(parsed.artifact.kind, ArtifactKind::Exec);
    assert!(!parsed.mandatory);
    assert!(parsed.allow_downgrade);
    assert_eq!(parsed.min_downgrade_version.as_deref(), Some("1.4.0"));
    assert!(parsed.rollback_safe);

    let re_encoded = serde_json::to_string(&parsed).expect("serialize release");
    let reparsed: RawRelease = serde_json::from_str(&re_encoded).expect("reparse release");
    assert_eq!(reparsed, parsed);
}

// Omitting min_downgrade_version or setting it to null both yield None.
#[test]
fn raw_release_serde_allows_missing_or_null_min_downgrade_version() {
    let omitted: RawRelease = serde_json::from_str(&release_json("")).expect("omitted field");
    assert_eq!(omitted.min_downgrade_version, None);

    let null_value: RawRelease =
        serde_json::from_str(&release_json(r#""min_downgrade_version": null,"#))
            .expect("null field");
    assert_eq!(null_value.min_downgrade_version, None);
}

// Unknown fields must be rejected by deny_unknown_fields.
#[test]
fn raw_release_serde_rejects_unknown_field() {
    let json = release_json(r#""unknown": 1,"#);
    assert!(serde_json::from_str::<RawRelease>(&json).is_err());
}

// Required policy booleans must not silently default when missing.
#[test]
fn raw_release_serde_rejects_missing_mandatory_field() {
    let json = format!(
        r#"{{
            "version": "1.5.0",
            "channel": "stable",
            "platform": "windows-x86_64",
            "artifact": {{"locator":"opaque-string","sha256":"{HEX}","size":123456,"kind":"exec"}},
            "allow_downgrade": false,
            "rollback_safe": true
        }}"#
    );
    assert!(serde_json::from_str::<RawRelease>(&json).is_err());
}
