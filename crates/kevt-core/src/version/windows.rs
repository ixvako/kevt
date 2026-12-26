//! The Windows four-part scheme: `major.minor.build.revision`, such as `1.5.0.2301`.

use super::error::VersionError;
use super::shared::parse_version_u16;
use std::fmt;
use std::str::FromStr;

/// A Windows four-part version, such as `1.5.0.2301`.
///
/// The parts are `major.minor.build.revision`. Each is a 16-bit unsigned number
/// (0 to 65535), the same limit Windows applies to file versions, so kevt
/// rejects values that Windows itself could not represent.
///
/// Versions are ordered by `major`, then `minor`, then `build`, then
/// `revision`, comparing each part as a number: `1.10.0.0` is newer than
/// `1.9.0.0`. The order of the fields in this struct is what gives that
/// ordering, so do not reorder them.
///
/// # Limitation
///
/// Suffixes such as `1.5.0.2301-patch1` are not supported yet and fail to parse.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub struct WindowsVersion {
    major: u16,
    minor: u16,
    build: u16,
    revision: u16,
}

impl WindowsVersion {
    /// Creates a version from its four parts.
    pub fn new(major: u16, minor: u16, build: u16, revision: u16) -> Self {
        Self {
            major,
            minor,
            build,
            revision,
        }
    }

    /// Parses a Windows four-part version from text, such as `"1.5.0.2301"`.
    ///
    /// The text must have exactly four parts separated by `.`, each an unsigned
    /// number that fits in 16 bits. Signs and spaces are rejected, and leading
    /// zeros are accepted.
    ///
    /// # Errors
    ///
    /// - [`VersionError::Empty`] if the text is empty, or a part is empty, as in
    ///   `"1..0.5"`.
    /// - [`VersionError::WrongPartCount`] if non-empty text does not have exactly
    ///   four parts.
    /// - [`VersionError::NumberOutOfRange`] if a part is larger than 65535.
    /// - [`VersionError::NotParsable`] if a part is not an unsigned number.
    ///
    /// When several parts are bad, the error is for the first one, left to right.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 4 {
            return Err(VersionError::WrongPartCount);
        }

        let major: u16 = parse_version_u16(parts[0])?;
        let minor: u16 = parse_version_u16(parts[1])?;
        let build: u16 = parse_version_u16(parts[2])?;
        let revision: u16 = parse_version_u16(parts[3])?;
        Ok(Self::new(major, minor, build, revision))
    }
}

/// Prints all four parts, separated by `.`, without leading zeros. The text
/// parses back to an equal version.
impl fmt::Display for WindowsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.major, self.minor, self.build, self.revision
        )?;
        Ok(())
    }
}

/// Lets `"1.5.0.2301".parse::<WindowsVersion>()` work. It is [`WindowsVersion::parse`] under the
/// standard trait, with the same rules and errors.
impl FromStr for WindowsVersion {
    type Err = VersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
#[cfg(test)]
mod tests;
