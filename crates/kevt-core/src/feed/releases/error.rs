use std::fmt;

/// Error returned when text is not a valid [`super::Channel`].
#[derive(Debug, PartialEq, Eq)]
pub struct ChannelError;

impl fmt::Display for ChannelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid channel")
    }
}
impl std::error::Error for ChannelError {}

/// Error returned when text is not a valid [`super::Platform`].
#[derive(Debug, PartialEq, Eq)]
pub struct PlatformError;

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid platform")
    }
}
impl std::error::Error for PlatformError {}