use std::fmt;

/// Error returned when text is not a valid [`super::FeedVersion`].
#[derive(Debug, PartialEq, Eq)]
pub struct FeedVersionError;

impl fmt::Display for FeedVersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid feed version")
    }
}
impl std::error::Error for FeedVersionError {}

/// Error returned when text is not a valid [`super::UtcTimestamp`].
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UtcTimestampError {
    /// The input string was empty.
    Empty,
    /// The date portion (year, month, or day) was invalid or out of range.
    InvalidDate,
    /// The time portion (hour, minute, or second) was invalid or out of range.
    InvalidTime,
    /// A required separator or suffix (`-`, `T`, `:`, or `Z`) was missing or
    /// in the wrong position.
    MissingLiteral,
    /// The input was not exactly 20 ASCII bytes.
    InvalidFormat,
}

impl fmt::Display for UtcTimestampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty timestamp"),
            Self::InvalidDate => write!(f, "invalid date"),
            Self::InvalidTime => write!(f, "invalid time"),
            Self::MissingLiteral => write!(f, "missing literal"),
            Self::InvalidFormat => write!(f, "invalid format"),
        }
    }
}
impl std::error::Error for UtcTimestampError {}
