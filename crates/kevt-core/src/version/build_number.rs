//! The sequential build number scheme: `2301`, `2302`, ...

use super::error::VersionError;
use super::shared::parse_version_u64;
use std::fmt;
use std::str::FromStr;

/// A sequential build number, such as `2301`.
///
/// Build numbers are ordered numerically: a higher number is a newer release.
///
/// # Limitation
///
/// An app's version scheme is fixed when the app is registered. If a publisher
/// changes numbering style and the new versions still parse, kevt cannot tell.
/// For example, after moving from `4` to the date `20261219`, a return to `5`
/// is treated as a downgrade, which the publisher may not have intended.
#[derive(Debug, PartialOrd, PartialEq, Eq, Ord, Clone, Copy)]
pub struct BuildNumber(u64);
impl BuildNumber {
    /// Creates a build number from its numeric value.
    pub fn new(number: u64) -> Self {
        Self(number)
    }

    /// Parses a build number from text, such as `"2301"`.
    ///
    /// The text must consist of ASCII digits only: signs and surrounding spaces
    /// are rejected. Leading zeros are accepted, so `"007"` and `"7"` are the
    /// same build number.
    ///
    /// # Errors
    ///
    /// - [`VersionError::Empty`] if the text is empty.
    /// - [`VersionError::NumberOutOfRange`] if the number does not fit in a `u64`.
    /// - [`VersionError::NotParsable`] for any other text.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        match parse_version_u64(text) {
            Ok(number) => Ok(Self::new(number)),
            Err(error) => Err(error),
        }
    }
}

/// Prints the number without leading zeros: `"007"` parses, and prints as `7`.
impl fmt::Display for BuildNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        Ok(())
    }
}

/// Lets `"2301".parse::<BuildNumber>()` work. It is [`BuildNumber::parse`] under the
/// standard trait, with the same rules and errors.
impl FromStr for BuildNumber {
    type Err = VersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
#[cfg(test)]
mod tests;
