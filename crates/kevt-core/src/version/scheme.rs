//! One type for a version of any scheme: [`Version`], and [`VersionScheme`],
//! which names the scheme without holding a version. [`SchemeMismatch`] is the
//! error for comparing versions of two different schemes.

use super::build_number::BuildNumber;
use super::calendar::CalendarVersion;
use super::error::VersionError;
use super::semver::SemanticVersion;
use super::windows::WindowsVersion;
use std::cmp::Ordering;
use std::fmt;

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

/// Prints the name used for `version_scheme` in a registration
/// (`docs/spec/app-registration.md`): `build`, `windows`, `calver` or `semver`.
impl fmt::Display for VersionScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build => write!(f, "build"),
            Self::Windows => write!(f, "windows"),
            Self::CalVer => write!(f, "calver"),
            Self::SemVer => write!(f, "semver"),
        }
    }
}

/// Two versions of different schemes were compared, so there is no answer.
///
/// Returned by [`Version::try_cmp`]. An app's versions all follow the scheme it
/// registered, so a mismatch means that two apps' versions were mixed up, or
/// that a version was parsed with the wrong scheme. It must never be read as
/// "older", "equal" or "newer".
///
/// It records the scheme of each side, in the order they were compared.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub struct SchemeMismatch {
    /// The scheme of the version `try_cmp` was called on.
    pub left: VersionScheme,
    /// The scheme of the version passed to `try_cmp`.
    pub right: VersionScheme,
}

/// Names both schemes, as written in a registration, `left` first.
impl fmt::Display for SchemeMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot compare a {} version with a  {} version",
            self.left, self.right
        )
    }
}
impl std::error::Error for SchemeMismatch {}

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
/// different schemes have no order. Use [`Version::try_cmp`]. With `PartialOrd`,
/// `<` and `>` would answer `false` for such a pair, which could let a downgrade
/// check pass silently. Deriving it would be worse, ordering schemes by their
/// position in this enum.
///
/// # Text
///
/// `Display` prints a version, and [`Version::parse`] reads it back with the
/// scheme. There is no `FromStr`: it receives only the text, so it would have to
/// guess the scheme.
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

    /// Compares two versions of the same scheme.
    ///
    /// The result reads from `self` to `other`: [`Ordering::Less`] means that
    /// `self` is older than `other`. Each scheme's own ordering decides, so for
    /// SemVer a pre-release is older than its release and build metadata is
    /// ignored.
    ///
    /// # Errors
    ///
    /// [`SchemeMismatch`] if the two versions have different schemes.
    pub fn try_cmp(&self, other: &Self) -> Result<Ordering, SchemeMismatch> {
        match (self, other) {
            (Self::Build(left), Self::Build(right)) => Ok(left.cmp(right)),
            (Self::Windows(left), Self::Windows(right)) => Ok(left.cmp(right)),
            (Self::CalVer(left), Self::CalVer(right)) => Ok(left.cmp(right)),
            (Self::SemVer(left), Self::SemVer(right)) => Ok(left.cmp(right)),
            (Self::Build(_), _)
            | (Self::Windows(_), _)
            | (Self::CalVer(_), _)
            | (Self::SemVer(_), _) => Err(SchemeMismatch {
                left: self.scheme(),
                right: other.scheme(),
            }),
        }
    }
}

/// Prints the version as its own scheme's type does. The scheme's name is not
/// part of the text, so reading it back needs the scheme again:
/// `Version::parse(version.scheme(), &version.to_string())`.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build(b) => write!(f, "{}", b),
            Self::Windows(w) => write!(f, "{}", w),
            Self::CalVer(c) => write!(f, "{}", c),
            Self::SemVer(s) => write!(f, "{}", s),
        }
    }
}
#[cfg(test)]
mod tests;
