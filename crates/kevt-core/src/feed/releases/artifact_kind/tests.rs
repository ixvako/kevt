use super::ArtifactKind;

// Verifies that the lowercase serde rename matches the wire format in
// docs/spec/feed.md in both directions.
#[test]
fn artifact_kind_exec_round_trips_as_lowercase_json() {
    let parsed: ArtifactKind = serde_json::from_str(r#""exec""#).expect("valid kind");
    assert_eq!(parsed, ArtifactKind::Exec);

    let json = serde_json::to_string(&ArtifactKind::Exec).expect("serialize kind");
    assert_eq!(json, r#""exec""#);
}

// Wrong casing must not be silently accepted as a known kind.
#[test]
fn artifact_kind_rejects_wrong_case() {
    assert!(serde_json::from_str::<ArtifactKind>(r#""Exec""#).is_err());
}

// Unknown kinds fail deserialisation instead of guessing.
#[test]
fn artifact_kind_rejects_unknown_value() {
    assert!(serde_json::from_str::<ArtifactKind>(r#""msi""#).is_err());
}
