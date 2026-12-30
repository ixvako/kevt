//! Signed feed payload types and their serde representation.
//!
//! These types model the payload described in `docs/spec/feed.md`. Signature
//! verification, expiry checking and counter comparison live in the signed
//! envelope step, not here.

mod releases;
mod version;
mod error;

pub use releases::ArtifactKind;
pub use releases::Channel;
pub use releases::Platform;
pub use releases::{ChannelError, PlatformError, AppIdError, Sha256Error};
pub use releases::AppId;
pub use releases::Sha256;

pub use version::FeedVersion;
pub use error::FeedVersionError;