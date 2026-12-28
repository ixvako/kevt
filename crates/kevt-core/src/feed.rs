//! Signed feed payload types and their serde representation.
//!
//! These types model the payload described in `docs/spec/feed.md`. Signature
//! verification, expiry checking and counter comparison live in the signed
//! envelope step, not here.

use std::fmt;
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

/// Error returned when text is not a valid [`Channel`].
#[derive(Debug, PartialEq, Eq)]
pub struct ChannelError;

impl fmt::Display for ChannelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid channel")
    }
}
impl std::error::Error for ChannelError {}

/// A release channel name, such as `stable` or `beta`.
///
/// Matches the `channel` field in `docs/spec/feed.md`. Must be non-empty and
/// contain only ASCII lowercase letters (`a-z`), digits (`0-9`), `-` and `_`.
///
/// Deserialises through [`TryFrom<String>`] so invalid names cannot bypass
/// validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Channel(String);

impl Channel {
    /// Parses a channel name.
    ///
    /// Accepts non-empty ASCII text containing only lowercase letters
    /// (`a-z`), digits (`0-9`), `-` and `_`.
    ///
    /// # Errors
    ///
    /// Returns [`ChannelError`] if `text` is empty or contains any other
    /// character.
    pub fn parse(text: &str) -> Result<Self, ChannelError> {
        if text.is_empty() || !text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') {
            return Err(ChannelError);
        }
        Ok(Channel(text.to_owned()))
    }

    /// Returns the validated channel name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Channel {
    type Error = ChannelError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::{ArtifactKind, Channel, ChannelError};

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
            "",
            "Stable",
            "beta 1",
            "beta.1",
            "beta/1",
            "café",
            "stable\n",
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
        let json = serde_json::to_string(&parsed).expect("serialize channel");
        assert_eq!(json, r#""stable""#);

        assert!(serde_json::from_str::<Channel>(r#""""#).is_err());
        assert!(serde_json::from_str::<Channel>(r#""Stable""#).is_err());
        assert!(serde_json::from_str::<Channel>(r#""bad channel""#).is_err());
    }
}