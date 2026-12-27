//! The error type shared by every version scheme.

use std::fmt;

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

/// A short message for logs and users: lowercase with no full stop, so that it
/// can follow other text, as in `bad release: leading zero`.
///
/// The wording is not part of the contract. Code that needs to know what went
/// wrong should `match` on the variant.
impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty version"),
            Self::NumberOutOfRange => write!(f, "number out of range"),
            Self::NotParsable => write!(f, "not an unsigned number"),
            Self::WrongPartCount => write!(f, "wrong number of parts"),
            Self::InvalidLayout => write!(f, "invalid layout"),
            Self::InvalidCalendarValue => write!(f, "invalid calendar value"),
            Self::InvalidCharacter => write!(f, "invalid character"),
            Self::LeadingZero => write!(f, "leading zero"),
        }
    }
}

// Written by hand, not with `thiserror`: deferred until errors need to wrap
// other errors (see the backlog in `docs/roadmap.md`).
impl std::error::Error for VersionError {}
