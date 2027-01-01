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

/// Error returned when text is not a valid [`super::AppId`].
#[derive(Debug, PartialEq, Eq)]
pub struct AppIdError;

impl fmt::Display for AppIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid app id")
    }
}
impl std::error::Error for AppIdError {}

/// Error returned when text is not a valid [`super::Sha256`] digest.
#[derive(Debug, PartialEq, Eq)]
pub struct Sha256Error;

impl fmt::Display for Sha256Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid sha256")
    }
}
impl std::error::Error for Sha256Error {}
