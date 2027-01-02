//! The trusted core of kevt: pure domain types and logic, with no I/O.
//!
//! `kevt-core` has no network, async-runtime, OS or UI dependencies (see
//! `docs/architecture.md`). Everything else in kevt builds on it.
//!
//! # What is here
//!
//! - Version schemes: [`BuildNumber`], [`WindowsVersion`], [`CalendarVersion`]
//!   and [`SemanticVersion`], with [`VersionError`] for text that does not parse.
//!   The module documentation of `version` explains the shared pattern.
//! - [`Version`] and [`VersionScheme`]: a version of any scheme, parsed with the
//!   scheme the app registered. [`Version::try_cmp`] compares two of them, and
//!   returns [`SchemeMismatch`] if their schemes differ.
//! - Feed payload types (in progress): [`RawFeedPayload`], [`RawFeedApp`],
//!   [`RawRelease`], [`ResolvedFeed`], [`FeedPayload`], [`FeedApp`],
//!   [`Release`], [`FeedVersion`], [`UtcTimestamp`], [`Artifact`],
//!   [`ArtifactKind`], [`AppId`], [`Channel`], [`Platform`] and [`Sha256`]
//!   (with their error types), matching `docs/spec/feed.md`.

#![warn(missing_docs)]

mod feed;
mod version;

pub use version::BuildNumber;
pub use version::CalendarVersion;
pub use version::SchemeMismatch;
pub use version::SemanticVersion;
pub use version::Version;
pub use version::VersionError;
pub use version::VersionScheme;
pub use version::WindowsVersion;

pub use feed::AppId;
pub use feed::AppIdError;
pub use feed::Artifact;
pub use feed::ArtifactKind;
pub use feed::Channel;
pub use feed::ChannelError;
pub use feed::FeedApp;
pub use feed::FeedPayload;
pub use feed::FeedResolverError;
pub use feed::FeedVersion;
pub use feed::FeedVersionError;
pub use feed::Platform;
pub use feed::PlatformError;
pub use feed::RawFeedApp;
pub use feed::RawFeedPayload;
pub use feed::RawRelease;
pub use feed::RejectedRelease;
pub use feed::Release;
pub use feed::ReleaseRejectReason;
pub use feed::ResolvedFeed;
pub use feed::Sha256;
pub use feed::Sha256Error;
pub use feed::UtcTimestamp;
pub use feed::UtcTimestampError;
