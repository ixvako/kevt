//! Version schemes: how kevt reads and orders the version of an app's release.
//!
//! Comparing two versions decides whether a release is an upgrade or a downgrade,
//! so it is part of the safety model. Each app uses one of a fixed set of schemes
//! (ADR 0003, `docs/decisions/0003-fixed-version-schemes.md`), and versions are
//! only ever compared within one scheme.
//!
//! | Scheme | Type | Example |
//! |---|---|---|
//! | Sequential build number | [`BuildNumber`] | `2301` |
//! | Windows four-part | [`WindowsVersion`] | `1.5.0.2301` |
//! | Calendar, `YYYY.MM.MICRO` | [`CalendarVersion`] | `2026.12.1` |
//! | Semantic versioning | [`SemanticVersion`] | `1.5.0-beta.1+build.7` |
//!
//! [`Version`] holds a version of any one of these, and [`VersionScheme`] says
//! which. Code that only learns an app's scheme at run time uses these two.
//!
//! Every scheme's type follows the same pattern:
//!
//! - The only way to get a value from text is `parse`, which is strict: text that
//!   does not follow the scheme is an error, never guessed at. Where a value can
//!   also be built from parts (`new`), it checks them too, so every value that
//!   exists is valid.
//! - Ordering is `Ord` (on each scheme's type, not on [`Version`], which has
//!   [`Version::try_cmp`] instead), so a version can be sorted, compared with `<`, and
//!   used as a key in a `BTreeMap`.
//! - `Display` prints a version as text that parses back to an equal version.
//! - `FromStr` is the same as `parse`, so `text.parse::<BuildNumber>()` works.
//!   [`Version`] has no `FromStr`, because it also needs the scheme.
//! - Failure is a [`VersionError`], which says what was wrong and never panics.
//!
//! # Layout
//!
//! One file per scheme, each with its tests next to it in `tests.rs`:
//!
//! | File | Holds |
//! |---|---|
//! | `error.rs` | [`VersionError`], shared by every scheme |
//! | `shared.rs` | the number parsing every scheme reuses |
//! | `build_number.rs`, `windows.rs`, `calendar.rs` | the simple schemes |
//! | `semver.rs` | SemVer, the largest: see `docs/semver-support.md` |
//! | `scheme.rs` | [`Version`], [`VersionScheme`] and [`SchemeMismatch`] |
//!
//! To add a scheme, it needs a new ADR first (the set is closed on purpose), then
//! a new file here with the same pattern, a variant in both enums of
//! `scheme.rs`, and a re-export below.

mod build_number;
mod calendar;
mod error;
mod scheme;
mod semver;
mod shared;
mod windows;

pub use build_number::BuildNumber;
pub use calendar::CalendarVersion;
pub use error::VersionError;
pub use scheme::{SchemeMismatch, Version, VersionScheme};
pub use semver::SemanticVersion;
pub use windows::WindowsVersion;
