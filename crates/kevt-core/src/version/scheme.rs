//! One type for a version of any scheme: [`Version`], and [`VersionScheme`],
//! which names the scheme without holding a version.

use super::build_number::BuildNumber;
use super::calendar::CalendarVersion;
use super::error::VersionError;
use super::semver::SemanticVersion;
use super::windows::WindowsVersion;

/// Which version scheme an app uses (ADR 0003).
///
/// The scheme is declared when the app is registered and is fixed for the life
/// of the app. It is the `version_scheme` field of
/// `docs/spec/app-registration.md`. It is never guessed from a version's text,
/// because one text can be valid under several schemes (`2026.12.1` is both
/// CalVer and SemVer).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum VersionScheme {
    /// A sequential build number, such as `2301`. Written `build` in a
    /// registration.
    Build,
    /// The Windows four-part scheme, such as `1.5.0.2301`. Written `windows` in
    /// a registration.
    Windows,
    /// The calendar scheme `YYYY.MM.MICRO`, such as `2026.12.1`. Written
    /// `calver` in a registration.
    CalVer,
    /// Semantic versioning, such as `1.5.0-beta.1`. Written `semver` in a
    /// registration.
    SemVer,
}

/// A version of an app's release, in one of the supported schemes.
///
/// Each variant holds the type that parses and orders its scheme.
///
/// # Equality and ordering
///
/// Versions of different schemes are never equal. Within one scheme, equality
/// is that of the scheme's type, so SemVer build metadata is ignored.
///
/// `Version` deliberately implements neither `Ord` nor `PartialOrd`: versions of
/// different schemes have no order. With `PartialOrd`, `<` and `>` would answer
/// `false` for such a pair, which could let a downgrade check pass silently.
/// Deriving it would be worse, ordering schemes by their position in this enum.
///
/// # Limitation
///
/// An app's scheme is fixed at registration. If a publisher changes numbering
/// style and the new versions still parse under that scheme, kevt cannot tell.
// `Clone` and not `Copy`: `SemanticVersion` owns vectors.
#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum Version {
    /// A sequential build number.
    Build(BuildNumber),
    /// A Windows four-part version.
    Windows(WindowsVersion),
    /// A calendar version.
    CalVer(CalendarVersion),
    /// A semantic version.
    SemVer(SemanticVersion),
}

impl Version {
    /// Parses text as a version of the given scheme.
    ///
    /// The scheme comes from the app's registration. Only that scheme is tried:
    /// text that does not fit it is an error, even if another scheme would
    /// accept it.
    ///
    /// # Errors
    ///
    /// The [`VersionError`] of the scheme's own `parse`, unchanged. See
    /// [`BuildNumber::parse`], [`WindowsVersion::parse`],
    /// [`CalendarVersion::parse`] and [`SemanticVersion::parse`]. For the
    /// release being checked, this is what ADR 0003 calls a version scheme
    /// error.
    pub fn parse(scheme: VersionScheme, text: &str) -> Result<Self, VersionError> {
        match scheme {
            VersionScheme::Build => BuildNumber::parse(text).map(Self::Build),
            VersionScheme::Windows => WindowsVersion::parse(text).map(Self::Windows),
            VersionScheme::CalVer => CalendarVersion::parse(text).map(Self::CalVer),
            VersionScheme::SemVer => SemanticVersion::parse(text).map(Self::SemVer),
        }
    }

    /// Returns the scheme this version belongs to.
    pub fn scheme(&self) -> VersionScheme {
        match self {
            Self::Build(_) => VersionScheme::Build,
            Self::Windows(_) => VersionScheme::Windows,
            Self::CalVer(_) => VersionScheme::CalVer,
            Self::SemVer(_) => VersionScheme::SemVer,
        }
    }
}

#[cfg(test)]
mod tests;
