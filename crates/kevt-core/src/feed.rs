//! Signed feed payload types and their serde representation.
//!
//! These types model the payload described in `docs/spec/feed.md`. Signature
//! verification, expiry checking and counter comparison live in the signed
//! envelope step, not here.

use serde::{Deserialize, Serialize};

/// How an artifact is installed on a device.
///
/// Matches the `artifact.kind` field in `docs/spec/feed.md`. Written in
/// lowercase in JSON (for example `"exec"`).
///
/// Marked `#[non_exhaustive]` because more kinds (such as archive, MSI, pkg
/// and deb) will be added later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    /// An executable installer following the kevt installer contract.
    Exec,
}

#[cfg(test)]
mod tests {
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
}