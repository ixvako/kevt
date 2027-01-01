use super::{RawFeedApp, RawFeedPayload};
use crate::{ArtifactKind, FeedVersion};

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn payload_json(counter: u64, extra: &str) -> String {
    format!(
        r#"{{
            "feed_version": "1.0",
            "counter": {counter},
            "generated_at": "2026-01-01T00:00:00Z",
            "expires_at": "2026-01-01T00:15:00Z",
            {extra}
            "apps": [{{
                "id": "com.acme.monitor",
                "releases": [{{
                    "version": "1.5.0",
                    "channel": "stable",
                    "platform": "windows-x86_64",
                    "artifact": {{"locator":"opaque-string","sha256":"{HEX}","size":123456,"kind":"exec"}},
                    "mandatory": false,
                    "allow_downgrade": true,
                    "min_downgrade_version": "1.4.0",
                    "rollback_safe": true
                }}]
            }}]
        }}"#
    )
}

// Deserialises the full example payload from docs/spec/feed.md and checks that
// re-serialising and reparsing produces an equal value.
#[test]
fn raw_feed_payload_serde_round_trips_spec_example() {
    let json = payload_json(42, "");
    let parsed: RawFeedPayload = serde_json::from_str(&json).expect("valid payload");
    assert_eq!(
        parsed.feed_version,
        FeedVersion::parse("1.0").expect("valid version")
    );
    assert_eq!(parsed.counter, 42);
    assert_eq!(parsed.generated_at.to_string(), "2026-01-01T00:00:00Z");
    assert_eq!(parsed.expires_at.to_string(), "2026-01-01T00:15:00Z");
    assert_eq!(parsed.apps.len(), 1);
    assert_eq!(parsed.apps[0].id.as_str(), "com.acme.monitor");
    assert_eq!(parsed.apps[0].releases.len(), 1);
    assert_eq!(
        parsed.apps[0].releases[0].artifact.kind,
        ArtifactKind::Exec
    );

    let re_encoded = serde_json::to_string(&parsed).expect("serialize payload");
    let reparsed: RawFeedPayload = serde_json::from_str(&re_encoded).expect("reparse payload");
    assert_eq!(reparsed, parsed);
}

// Counter 0 is explicitly allowed by docs/spec/feed.md.
#[test]
fn raw_feed_payload_allows_zero_counter() {
    let parsed: RawFeedPayload = serde_json::from_str(&payload_json(0, "")).expect("counter 0");
    assert_eq!(parsed.counter, 0);
}

// Negative counters and unknown fields must be rejected.
#[test]
fn raw_feed_payload_rejects_unknown_field_and_negative_counter() {
    let with_extra = payload_json(1, r#""extra": true,"#);
    assert!(serde_json::from_str::<RawFeedPayload>(&with_extra).is_err());

    let negative_counter = payload_json(1, "").replace("\"counter\": 1", "\"counter\": -1");
    assert!(serde_json::from_str::<RawFeedPayload>(&negative_counter).is_err());
}

// RawFeedApp rejects unknown fields directly.
#[test]
fn raw_feed_app_rejects_unknown_field() {
    let json = r#"{"id":"com.acme.monitor","releases":[],"extra":1}"#;
    assert!(serde_json::from_str::<RawFeedApp>(json).is_err());
}
