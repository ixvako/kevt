use super::error::PlatformError;
use super::shared::is_valid_name;
use serde::{Deserialize, Serialize};

/// A target platform identifier, such as `windows-x86_64` or `macos-aarch64`.
///
/// Matches the `platform` field in `docs/spec/feed.md`. Must be non-empty and
/// contain only ASCII lowercase letters (`a-z`), digits (`0-9`), `-` and `_`.
///
/// Deserialises through [`TryFrom<String>`] so invalid names cannot bypass
/// validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Platform(String);

impl Platform {
    /// Parses a platform identifier.
    ///
    /// Accepts non-empty ASCII text containing only lowercase letters
    /// (`a-z`), digits (`0-9`), `-` and `_`.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] if `text` is empty or contains any other
    /// character.
    pub fn parse(text: &str) -> Result<Self, PlatformError> {
        if !is_valid_name(text) {
            return Err(PlatformError);
        }
        Ok(Platform(text.to_owned()))
    }

    /// Returns the validated platform identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Platform {
    type Error = PlatformError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests;
