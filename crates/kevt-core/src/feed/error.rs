use super::releases::AppId;
use super::version::FeedVersion;
use crate::VersionError;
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

/// Error returned when a feed payload cannot be resolved against local app
/// registrations.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FeedResolverError {
    /// The feed payload uses a major schema version this build does not support.
    UnsupportedFeedVersion(FeedVersion),
    /// The same application identifier appeared more than once in `apps`.
    DuplicateApp(AppId),
}

impl fmt::Display for FeedResolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFeedVersion(version) => {
                write!(f, "unsupported feed version: {}", version)
            }
            Self::DuplicateApp(app) => write!(f, "duplicate app: {}", app.as_str()),
        }
    }
}
impl std::error::Error for FeedResolverError {}

/// Why a single release entry was rejected and skipped during feed resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReleaseRejectReason {
    /// The release's `version` did not parse under the app's registered scheme.
    InvalidVersion(VersionError),
    /// The release's `min_downgrade_version` did not parse under the app's
    /// registered scheme.
    InvalidMinDowngradeVersion(VersionError),
    /// `allow_downgrade` was `true` without a `min_downgrade_version`.
    MissingMinDowngradeVersion,
}

impl fmt::Display for ReleaseRejectReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion(err) => write!(f, "invalid version: {}", err),
            Self::InvalidMinDowngradeVersion(err) => {
                write!(f, "invalid min downgrade version: {}", err)
            }
            Self::MissingMinDowngradeVersion => write!(f, "missing min downgrade version"),
        }
    }
}
impl std::error::Error for ReleaseRejectReason {}

/// Record of one release that was skipped during feed resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RejectedRelease {
    /// Application the rejected release belonged to.
    pub app_id: AppId,
    /// Raw version string from the feed entry that was rejected.
    pub raw_version: String,
    /// Why the release was rejected.
    pub reason: ReleaseRejectReason,
}

impl fmt::Display for RejectedRelease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "release rejected for app {} with version {}: {}",
            self.app_id.as_str(),
            self.raw_version,
            self.reason
        )
    }
}
impl std::error::Error for RejectedRelease {}
