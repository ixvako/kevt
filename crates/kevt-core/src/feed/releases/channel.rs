use super::error::ChannelError;
use super::shared::is_valid_name;
use serde::{Deserialize, Serialize};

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
        if !is_valid_name(text) {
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
mod tests;
