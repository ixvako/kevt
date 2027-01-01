use super::Artifact;
use crate::{ArtifactKind, Sha256};

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn valid_json() -> String {
    format!(r#"{{"locator":"opaque-string","sha256":"{HEX}","size":123456,"kind":"exec"}}"#)
}

// Valid JSON deserialises into Artifact with all validated field types and
// round-trips back to equal JSON.
#[test]
fn artifact_serde_round_trips_valid_json() {
    let json = valid_json();
    let parsed: Artifact = serde_json::from_str(&json).expect("valid artifact");
    assert_eq!(parsed.locator, "opaque-string");
    assert_eq!(parsed.sha256, Sha256::parse(HEX).expect("valid sha256"));
    assert_eq!(parsed.size.get(), 123_456);
    assert_eq!(parsed.kind, ArtifactKind::Exec);

    let re_encoded = serde_json::to_string(&parsed).expect("serialize artifact");
    assert_eq!(re_encoded, json);
}

// Zero-byte artifacts must be rejected by NonZeroU64.
#[test]
fn artifact_serde_rejects_zero_size() {
    let json = format!(r#"{{"locator":"opaque-string","sha256":"{HEX}","size":0,"kind":"exec"}}"#);
    assert!(serde_json::from_str::<Artifact>(&json).is_err());
}

// Unknown keys must be rejected by deny_unknown_fields to catch typos.
#[test]
fn artifact_serde_rejects_unknown_field() {
    let json = format!(
        r#"{{"locator":"opaque-string","sha256":"{HEX}","size":10,"kind":"exec","extra":true}}"#
    );
    assert!(serde_json::from_str::<Artifact>(&json).is_err());
}

// Every field is required.
#[test]
fn artifact_serde_rejects_missing_field() {
    let json = format!(r#"{{"locator":"opaque-string","sha256":"{HEX}","kind":"exec"}}"#);
    assert!(serde_json::from_str::<Artifact>(&json).is_err());
}
