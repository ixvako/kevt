use std::fmt;
use serde::{Deserialize, Serialize};
use super::error::FeedVersionError;

/// The schema version of a feed payload, written as `"<major>.<minor>"`
/// (currently `"1.0"`).
///
/// Matches the `feed_version` field in `docs/spec/feed.md`. Deserialises
/// through [`TryFrom<String>`] and serialises through
/// [`From<FeedVersion> for String`] so JSON stays a string rather than an
/// object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FeedVersion {
    major: u16,
    minor: u16,
}

impl FeedVersion {
    /// Parses a `"<major>.<minor>"` feed version string.
    ///
    /// Both parts must be ASCII decimal numbers fitting in `u16`, with no
    /// leading zeros (except `"0"` itself). Checking whether the major version
    /// is supported happens in feed verification, not here.
    ///
    /// # Errors
    ///
    /// Returns [`FeedVersionError`] if `text` is empty, does not have exactly
    /// two dot-separated ASCII digit parts, has leading zeros, or overflows
    /// `u16`.
    pub fn parse(text: &str) -> Result<Self, FeedVersionError> {
        if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Err(FeedVersionError);
        }
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 2 {
            return Err(FeedVersionError);
        }
        let major: u16 = Self::parse_part_u16(parts[0])?;
        let minor: u16 = Self::parse_part_u16(parts[1])?;
        Ok(FeedVersion { major, minor })
    }
    
    fn parse_part_u16(text: &str) -> Result<u16, FeedVersionError> {
        if text.len() > 1 && text.starts_with('0') {
            return Err(FeedVersionError);
        }
        text.parse::<u16>().map_err(|_| FeedVersionError)
    }

    /// Returns the major schema version number.
    pub fn major(&self) -> u16 {
        self.major
    }

    /// Returns the minor schema version number.
    pub fn minor(&self) -> u16 {
        self.minor
    }

}

impl fmt::Display for FeedVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl From<FeedVersion> for String {
    fn from(version: FeedVersion) -> Self {
        version.to_string()
    }
}

impl TryFrom<String> for FeedVersion {
    type Error = FeedVersionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

#[cfg(test)]
mod tests;