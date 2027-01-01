use super::artifact::Artifact;
use super::channel::Channel;
use super::platform::Platform;
use serde::{Deserialize, Serialize};

/// A release entry as received in a feed payload, before version parsing.
///
/// Matches an entry in `apps[].releases` in `docs/spec/feed.md`. `version` and
/// `min_downgrade_version` stay as raw strings here because the
/// [`crate::VersionScheme`] comes from the app's registration, not the feed.
/// Unknown JSON fields are rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawRelease {
    /// Raw release version text, to be parsed with the app's registered scheme.
    pub version: String,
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
    /// Lowest version allowed for manual downgrade, if set. Required when
    /// `allow_downgrade` is `true` (checked during feed resolution).
    #[serde(default)]
    pub min_downgrade_version: Option<String>,
    /// Whether automatic rollback is permitted for this release.
    pub rollback_safe: bool,
}

#[cfg(test)]
mod tests;
