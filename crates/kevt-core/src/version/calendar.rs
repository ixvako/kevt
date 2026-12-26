//! The calendar scheme in the `YYYY.MM.MICRO` layout, such as `2026.12.1`.

use super::error::VersionError;
use super::shared::{parse_version_u8, parse_version_u16};
use std::fmt;
use std::str::FromStr;

/// A calendar version in the `YYYY.MM.MICRO` layout, such as `2026.12.1`.
///
/// `MICRO` counts the releases within the month. Versions are ordered by year,
/// then month, then micro. The order of the fields in this struct gives that
/// ordering, so do not reorder them.
///
/// # Limitation
///
/// Only the `YYYY.MM.MICRO` layout is supported. Layouts with a day, a
/// two-digit year or other conventions are not, and fail to parse.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub struct CalendarVersion {
    year: u16,
    month: u8,
    micro: u16,
}

impl CalendarVersion {
    /// Creates a calendar version from its parts.
    ///
    /// The month needs no leading zero here: `new(2026, 7, 1)` is valid.
    ///
    /// # Errors
    ///
    /// [`VersionError::InvalidCalendarValue`] if the year is outside 1000 to 9999
    /// or the month is outside 1 to 12.
    pub fn new(year: u16, month: u8, micro: u16) -> Result<Self, VersionError> {
        if !(1000..=9999).contains(&year) {
            return Err(VersionError::InvalidCalendarValue);
        }
        if !(1..=12).contains(&month) {
            return Err(VersionError::InvalidCalendarValue);
        }
        Ok(Self { year, month, micro })
    }

    /// Parses a calendar version from text, such as `"2026.12.1"`.
    ///
    /// The text must have exactly three parts separated by `.`: a four-digit
    /// year, a two-digit month (`07`, not `7`) and a micro number, which may have
    /// leading zeros. Signs and spaces are rejected.
    ///
    /// # Errors
    ///
    /// - [`VersionError::Empty`] if the text is empty, or a part is empty, as in
    ///   `"2026..1"`.
    /// - [`VersionError::WrongPartCount`] if non-empty text does not have exactly
    ///   three parts.
    /// - [`VersionError::NumberOutOfRange`] if a part does not fit its type.
    /// - [`VersionError::NotParsable`] if a part is not an unsigned number.
    /// - [`VersionError::InvalidLayout`] if the year is not four digits or the
    ///   month is not two digits.
    /// - [`VersionError::InvalidCalendarValue`] if the year or month is out of range.
    ///
    /// Problems with the text are reported first, left to right. Calendar
    /// problems come last: `"2026.13.x"` is [`VersionError::NotParsable`], not
    /// [`VersionError::InvalidCalendarValue`].
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::WrongPartCount);
        }

        let year: u16 = parse_version_u16(parts[0])?;
        if parts[0].len() != 4 {
            return Err(VersionError::InvalidLayout);
        }

        let month: u8 = parse_version_u8(parts[1])?;
        if parts[1].len() != 2 {
            return Err(VersionError::InvalidLayout);
        }

        let micro: u16 = parse_version_u16(parts[2])?;
        Self::new(year, month, micro)
    }
}

/// Prints `YYYY.MM.MICRO`: the month always has two digits, and `MICRO` has no
/// leading zeros. The text parses back to an equal version.
impl fmt::Display for CalendarVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}.{}", self.year, self.month, self.micro)?;
        Ok(())
    }
}

/// Lets `"2026.12.1".parse::<CalendarVersion>()` work. It is [`CalendarVersion::parse`] under the
/// standard trait, with the same rules and errors.
impl FromStr for CalendarVersion {
    type Err = VersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
#[cfg(test)]
mod tests;
