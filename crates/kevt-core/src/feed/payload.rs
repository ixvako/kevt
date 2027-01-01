use serde::{Deserialize, Serialize};
use super::timestamp::UtcTimestamp;
use super::version::FeedVersion;
use super::releases::RawRelease;
use super::releases::AppId;

/// One application's releases as received in a feed payload, before version
/// parsing.
///
/// Matches an entry in `apps` in `docs/spec/feed.md`. Unknown JSON fields are
/// rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFeedApp {
    /// Stable application identifier matching the app's registration.
    pub id: AppId,
    /// Unparsed releases published for this application.
    pub releases: Vec<RawRelease>,
}

/// A feed payload as received on the wire, before scheme resolution,
/// signature verification, expiry checking or counter comparison.
///
/// Matches the `signed` payload object in `docs/spec/feed.md`. Unknown JSON
/// fields are rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFeedPayload {
    /// Feed schema version string (for example `"1.0"`).
    pub feed_version: FeedVersion,
    /// Monotonic feed sequence number (`0` is allowed).
    pub counter: u64,
    /// UTC timestamp when the feed was generated.
    pub generated_at: UtcTimestamp,
    /// UTC timestamp when the feed expires.
    pub expires_at: UtcTimestamp,
    /// Applications listed in this feed (duplicate `id`s are rejected during
    /// feed resolution).
    pub apps: Vec<RawFeedApp>,
}

#[cfg(test)]
mod tests;

