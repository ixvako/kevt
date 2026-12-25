//! The error type shared by every version scheme.

/// Why a piece of text could not be parsed as a version.
///
/// One type serves every scheme, so a caller handles one error whatever the
/// scheme. Each variant says what was wrong, not where: the first problem found
/// is the one reported, in the order each `parse` documents.
///
/// This enum is `#[non_exhaustive]`: new variants can be added without a
/// breaking change, so a `match` outside this crate needs a catch-all arm.
#[derive(Debug, Eq, PartialEq, Clone, Copy)]
#[non_exhaustive]
pub enum VersionError {
    /// The text, or one part of it, was empty.
    Empty,
    /// A number in the text was too large for its type.
    NumberOutOfRange,
    /// The text was not an unsigned number, such as `abc`, `-1` or `+5`.
    NotParsable,
    /// The text did not have the number of parts the scheme requires.
    WrongPartCount,
    /// The text did not follow the scheme's layout, such as a month that is not
    /// two digits in `2026.7.1`.
    InvalidLayout,
    /// The text had the right layout but described an impossible date, such as
    /// month `13` or a year outside 1000 to 9999.
    InvalidCalendarValue,
    /// A character is not allowed in this part of the text, such as `_`, a
    /// space or a non-ASCII letter in a SemVer pre-release or build identifier.
    InvalidCharacter,
    /// A number has a leading zero where the scheme forbids one, such as `01`
    /// in the SemVer text `01.0.0` or `1.0.0-01`.
    LeadingZero,
}
