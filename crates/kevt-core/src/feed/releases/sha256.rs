use super::error::Sha256Error;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A SHA-256 digest stored as 32 raw bytes.
///
/// Matches the `artifact.sha256` field in `docs/spec/feed.md`. Parses from
/// exactly 64 ASCII hex digits (lowercase or uppercase), and always displays
/// and serialises as lowercase hex.
///
/// Deserialises through [`TryFrom<String>`] and serialises through
/// [`From<Sha256> for String`] so invalid digests cannot bypass validation and
/// JSON stays a hex string instead of an array of numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256([u8; 32]);

impl Sha256 {
    /// Parses a 64-character ASCII hexadecimal SHA-256 digest.
    ///
    /// Both lowercase and uppercase hex digits are accepted and decoded into
    /// the same 32 bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Sha256Error`] if `text` is not exactly 64 ASCII hex digits.
    pub fn parse(text: &str) -> Result<Self, Sha256Error> {
        if text.len() != 64 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(Sha256Error);
        }
        let mut bytes = [0u8; 32];
        for (i, slot) in bytes.iter_mut().enumerate() {
            *slot = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).map_err(|_| Sha256Error)?;
        }
        Ok(Sha256(bytes))
    }

    /// Returns the raw 32-byte digest.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{:02x}", byte)?;
        }
        Ok(())
    }
}

impl From<Sha256> for String {
    fn from(value: Sha256) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for Sha256 {
    type Error = Sha256Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests;
