//! Signed feed payload types and their serde representation.
//!
//! These types model the payload described in `docs/spec/feed.md`. Signature
//! verification, expiry checking and counter comparison live in the signed
//! envelope step, not here.

mod error;
mod payload;
mod releases;
mod resolve;
mod timestamp;
mod version;

pub use releases::AppId;
pub use releases::Artifact;
pub use releases::ArtifactKind;
pub use releases::Channel;
pub use releases::Platform;
pub use releases::RawRelease;
pub use releases::Sha256;
pub use releases::{AppIdError, ChannelError, PlatformError, Sha256Error};

pub use error::{
    FeedResolverError, FeedVersionError, RejectedRelease, ReleaseRejectReason, UtcTimestampError,
};
pub use payload::RawFeedApp;
pub use payload::RawFeedPayload;
pub use resolve::FeedApp;
pub use resolve::FeedPayload;
pub use resolve::Release;
pub use resolve::ResolvedFeed;
pub use timestamp::UtcTimestamp;
pub use version::FeedVersion;
