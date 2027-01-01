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
