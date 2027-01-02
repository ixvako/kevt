use super::error::RejectedRelease;
use super::timestamp::UtcTimestamp;
use super::version::FeedVersion;
use super::{AppId, Artifact, Channel, Platform};
use crate::Version;

/// A release entry after its version strings have been parsed with the app's
/// registered [`crate::VersionScheme`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Parsed release version.
    pub version: Version,
    /// Release channel (for example `stable` or `beta`).
    pub channel: Channel,
    /// Target platform identifier (for example `windows-x86_64`).
    pub platform: Platform,
    /// Downloadable artifact metadata for this release.
    pub artifact: Artifact,
    /// Whether this release is mandatory.
    pub mandatory: bool,
    /// Whether manual downgrade to an older version is allowed.
    pub allow_downgrade: bool,
    /// Lowest version allowed for manual downgrade, if `allow_downgrade` is
    /// `true`. Always `None` when `allow_downgrade` is `false`.
    pub min_downgrade_version: Option<Version>,
    /// Whether automatic rollback is permitted for this release.
    pub rollback_safe: bool,
}

/// One registered application's validated releases from a feed payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedApp {
    /// Stable application identifier matching the app's registration.
    pub id: AppId,
    /// Validated releases published for this application.
    pub releases: Vec<Release>,
}

/// A feed payload after scheme resolution and validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedPayload {
    /// Feed schema version (major version `1`).
    pub feed_version: FeedVersion,
    /// Monotonic feed sequence number (`0` is allowed).
    pub counter: u64,
    /// UTC timestamp when the feed was generated.
    pub generated_at: UtcTimestamp,
    /// UTC timestamp when the feed expires.
    pub expires_at: UtcTimestamp,
    /// Registered applications included in this feed.
    pub apps: Vec<FeedApp>,
}

/// Output of resolving a [`super::RawFeedPayload`] against local app
/// registrations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedFeed {
    /// The validated feed payload (containing only registered apps and valid
    /// releases).
    pub payload: FeedPayload,
    /// App IDs present in the feed that were not registered locally and were
    /// skipped.
    pub skipped_apps: Vec<AppId>,
    /// Individual releases that failed version or downgrade-policy validation
    /// and were skipped.
    pub rejected_releases: Vec<RejectedRelease>,
}
