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

#![warn(missing_docs)]

mod version;
pub use version::BuildNumber;
pub use version::CalendarVersion;
pub use version::SemanticVersion;
pub use version::VersionError;
pub use version::WindowsVersion;
