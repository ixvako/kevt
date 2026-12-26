//! The semantic versioning scheme (SemVer 2.0.0), such as `1.5.0-beta.1+build.7`.
//!
//! kevt follows the specification strictly. Parsing, ordering and the rules kevt
//! adds on top (no lenient input, case-sensitive pre-release text, build metadata
//! checked but ignored when comparing) are listed in `docs/semver-support.md`,
//! and the reasons are in ADR 0003.
//!
//! The `// SemVer support` comment above `impl SemanticVersion` is a map of where
//! to start when something needs to change.

use super::error::VersionError;
use super::shared::parse_version_u64;
use std::cmp::Ordering;
use std::fmt;
use std::num::IntErrorKind;
use std::str::FromStr;

/// One dot-separated identifier of a SemVer pre-release, such as `beta` or `11`
/// in `1.0.0-beta.11`. The names are the specification's: a *numeric* identifier
/// is digits only, anything else is *alphanumeric*.
///
/// The derived ordering is the SemVer ordering, because of the order of the
/// variants: `Numeric` is declared first, so every numeric identifier sorts
/// before any alphanumeric one. Numeric identifiers then compare by value, and
/// alphanumeric ones compare byte by byte in ASCII order (case-sensitive). Do
/// not reorder the variants.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Clone)]
enum PreReleaseIdentifier {
    /// A digit-only identifier with no leading zero, compared as a number.
    Numeric(u64),
    /// Any other identifier, such as `alpha`, `0a` or `alpha-1`, compared as text.
    AlphaNumeric(String),
}

/// Prints the identifier as it was written. A numeric identifier has no leading
/// zeros by construction, so nothing is lost.
impl fmt::Display for PreReleaseIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PreReleaseIdentifier::Numeric(n) => write!(f, "{}", n)?,
            PreReleaseIdentifier::AlphaNumeric(s) => write!(f, "{}", s)?,
        }
        Ok(())
    }
}

/// The version core of a SemVer text: the `major.minor.patch` part before any
/// `-` or `+`. Only used inside `parse`, to carry the three numbers out of
/// `parse_core`.
#[derive(Debug)]
struct VersionCore {
    major: u64,
    minor: u64,
    patch: u64,
}

/// A semantic version, such as `1.5.0-beta.1+build.7`.
///
/// Versions are ordered by `major`, `minor` and `patch` as numbers. A version
/// with a pre-release is older than the same version without one, and
/// pre-release identifiers are compared one by one, as the SemVer specification
/// describes. The only way to get a value is [`SemanticVersion::parse`], so
/// every value has been checked.
///
/// # Limitations
///
/// - The text must be strict SemVer: no leading `v`, no spaces, no leading
///   zeros in numbers, and exactly three numeric parts.
/// - Text identifiers in a pre-release compare case-sensitively, in ASCII order,
///   as the specification says: `Alpha` is older than `alpha`. Case-insensitive
///   comparison is not supported yet.
/// - Build metadata (the part after `+`) is validated and kept, but ignored when
///   comparing: `1.0.0+1` and `1.0.0+2` are the same version. It is not used to
///   decide whether a release is an upgrade, but it is printed by `Display`.
/// - Ranges such as `^1.2`, version bumping and `serde` support are not
///   provided.
#[derive(Debug, Clone)]
pub struct SemanticVersion {
    major: u64,
    minor: u64,
    patch: u64,
    /// Empty means "no pre-release", which makes this a release.
    prerelease: Vec<PreReleaseIdentifier>,
    /// The dot-separated build metadata identifiers (the part after `+`),
    /// validated by `parse` and kept as text. Empty means "no build metadata".
    build_metadata: Vec<String>,
}

// SemVer support: a map for whoever extends it later.
//
// The full rules, with every accepted and rejected case, are in
// `docs/semver-support.md`. The tests named `semver_*` below encode that table.
//
// How a text becomes a `SemanticVersion` (`parse` drives the other three):
//
//   "1.5.0-beta.1+build.7"
//    -> split at the first `+`, then at the first `-` of what is left
//    -> `parse_core`        "1.5.0"    -> major, minor, patch
//    -> `parse_prerelease`  "beta.1"   -> [AlphaNumeric("beta"), Numeric(1)]
//    -> `parse_build_metadata` "build.7" -> ["build", "7"]
//
// Where to start when something needs to change:
//
// - Case-insensitive pre-release text: either lowercase `AlphaNumeric` in
//   `parse_prerelease` (simplest, but loses the original casing), or compare
//   lowercased copies in `PreReleaseIdentifier`'s ordering (needs a manual
//   `Ord` there instead of the derive). Update ADR 0003 and `feed.md`: other
//   implementations of the feed contract must order the same way.
// - Build metadata taking part in ordering: `cmp` below, and `build_metadata`
//   is already stored. Equality must change with it, because `eq` is defined
//   through `cmp`.
// - Printing a version back: the `Display` impls. A `Numeric` has no leading
//   zeros by construction, so it prints back exactly.
// - Lenient input (`v1.2.3`, `1.2`): `parse`, before `parse_core`. Decide it in
//   an ADR first, because two spellings of one version weaken downgrade checks.
// - Ranges (`^1.2`) are a different concept: add a new type, not a mode here.
//
// Invariants other code relies on:
//
// - The only constructor is `parse`, so every value has been validated.
// - `Eq`, `PartialEq`, `PartialOrd` and `Ord` must agree. `eq` and
//   `partial_cmp` are defined through `cmp` for that reason.
// - The order of the `PreReleaseIdentifier` variants is part of the ordering.
impl SemanticVersion {
    // Private on purpose: it does not check its arguments, so only `parse`,
    // which has already validated them, may call it.
    fn new(
        major: u64,
        minor: u64,
        patch: u64,
        prerelease: Vec<PreReleaseIdentifier>,
        build_metadata: Vec<String>,
    ) -> Self {
        Self {
            major,
            minor,
            patch,
            prerelease,
            build_metadata,
        }
    }

    /// Parses a semantic version from text, such as `"1.5.0-beta.1+build.7"`.
    ///
    /// The text is `MAJOR.MINOR.PATCH`, then an optional `-` and a dot-separated
    /// pre-release, then an optional `+` and dot-separated build metadata.
    /// Numbers must not have leading zeros. Identifiers may only contain
    /// `0-9`, `A-Z`, `a-z` and `-`.
    ///
    /// # Errors
    ///
    /// - [`VersionError::Empty`] if the text is empty, a core part is empty
    ///   (`"1..0"`), or the pre-release or build is empty or has an empty
    ///   identifier (`"1.0.0-"`, `"1.0.0+a..b"`).
    /// - [`VersionError::NotParsable`] if a core part is not made of digits
    ///   (`"v1.0.0"`, `" 1.0.0"`), or there is no core at all (`"-1.0.0"`).
    /// - [`VersionError::WrongPartCount`] unless the core has exactly three parts.
    /// - [`VersionError::LeadingZero`] for a number such as `01` or a pre-release
    ///   identifier such as `01`. A lone `0`, and text such as `0a`, are fine.
    /// - [`VersionError::NumberOutOfRange`] if a number does not fit in a `u64`.
    /// - [`VersionError::InvalidCharacter`] for any other character in a
    ///   pre-release or build identifier.
    ///
    /// Problems are reported left to right: the core, then the pre-release, then
    /// the build metadata.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        // Split at the first `+` (build metadata), then at the first `-` of what
        // is left (pre-release). `None` means "not in the text"; `Some("")` means the
        // marker was there with nothing after it, which is an error later.
        // Splitting at the first `-` is why `1.0.0-alpha-1` has the single
        // identifier `alpha-1`: only `.` separates identifiers.
        let (front, build_text) = match text.split_once('+') {
            Some((front, build_text)) => (front, Some(build_text)),
            None => (text, None),
        };

        let (front, prerelease) = match front.split_once('-') {
            Some((front, prerelease)) => (front, Some(prerelease)),
            None => (front, None),
        };

        // Nothing before the first `-` or `+`, as in "-1.0.0" or "+1.0.0".
        if front.is_empty() {
            return Err(VersionError::NotParsable);
        }

        // The three parts are checked in the order they appear in the text, so
        // the error reported is for the leftmost problem.
        let core: VersionCore = Self::parse_core(front)?;
        let prerelease: Vec<PreReleaseIdentifier> = match prerelease {
            Some(prerelease) => Self::parse_prerelease(prerelease)?,
            None => Vec::new(),
        };
        let build_metadata: Vec<String> = match build_text {
            Some(build_text) => Self::parse_build_metadata(build_text)?,
            None => Vec::new(),
        };

        Ok(SemanticVersion::new(
            core.major,
            core.minor,
            core.patch,
            prerelease,
            build_metadata,
        ))
    }

    /// Parses `major.minor.patch`.
    ///
    /// The text must split into exactly three parts on `.`. Each part is then
    /// checked completely by `parse_core_part` before the next one is looked at,
    /// left to right, so the error reported is for the leftmost problem
    /// (`01.x.0` is a leading zero, not `NotParsable`).
    fn parse_core(text: &str) -> Result<VersionCore, VersionError> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::WrongPartCount);
        }

        let major: u64 = Self::parse_core_part(parts[0])?;
        let minor: u64 = Self::parse_core_part(parts[1])?;
        let patch: u64 = Self::parse_core_part(parts[2])?;

        Ok(VersionCore {
            major,
            minor,
            patch,
        })
    }

    /// Parses one of `major`, `minor` or `patch`.
    ///
    /// Checked in this order, so the first problem found is the one reported:
    /// any character that is not `0-9` (`NotParsable`, so `0x` is not a leading
    /// zero problem: the `x` is the real issue), then a leading zero
    /// (`LeadingZero`), then `parse_version_integer` for the rest (an empty
    /// part, and numbers over `u64`). A lone `0` is fine; `01` and `00` are not.
    fn parse_core_part(text: &str) -> Result<u64, VersionError> {
        let mut digit_count = 0;
        for digit in text.chars() {
            if digit.is_ascii_digit() {
                digit_count += 1;
            }
        }
        if digit_count != text.len() {
            return Err(VersionError::NotParsable);
        }
        if text.len() > 1 && text.starts_with('0') {
            return Err(VersionError::LeadingZero);
        }
        parse_version_u64(text)
    }

    /// Parses the text after `-` into dot-separated identifiers.
    ///
    /// Each identifier is checked in this order: not empty, only `0-9A-Za-z-`,
    /// then either all digits (a `Numeric`, with the leading-zero and range
    /// rules) or anything else (`AlphaNumeric`). "All digits" is decided before the
    /// number is parsed, because `99999999999999999999a` is valid text even
    /// though its digits alone would overflow a `u64`.
    fn parse_prerelease(text: &str) -> Result<Vec<PreReleaseIdentifier>, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let mut prerelease: Vec<PreReleaseIdentifier> = Vec::new();
        for part in text.split('.') {
            if part.is_empty() {
                return Err(VersionError::Empty);
            }

            // Reject bad characters and count the digits in one pass, so that
            // "all digits" can be told from text below. Non-ASCII characters
            // fail the `ascii` checks, so the digit count equals the byte length
            // exactly when the identifier is all digits.
            let mut digit_count = 0;
            for character in part.chars() {
                if !(character.is_ascii_alphanumeric() || character == '-') {
                    return Err(VersionError::InvalidCharacter);
                } else if character.is_ascii_digit() {
                    digit_count += 1;
                }
            }

            if digit_count == part.len() {
                // Leading zeros are only forbidden on numbers: `0` is fine,
                // `01` is not, and text such as `0a` never reaches this branch.
                if part.len() > 1 && part.starts_with('0') {
                    return Err(VersionError::LeadingZero);
                }
                match part.parse::<u64>() {
                    Ok(number) => prerelease.push(PreReleaseIdentifier::Numeric(number)),
                    Err(error) => match error.kind() {
                        IntErrorKind::PosOverflow => return Err(VersionError::NumberOutOfRange),
                        // Cannot happen: the identifier is non-empty and all digits.
                        // Kept as a typed error rather than a panic.
                        _ => return Err(VersionError::InvalidCharacter),
                    },
                }
            } else {
                prerelease.push(PreReleaseIdentifier::AlphaNumeric(String::from(part)));
            }
        }
        Ok(prerelease)
    }

    /// Parses the build metadata, the text after the first `+`, into its
    /// dot-separated identifiers.
    ///
    /// Same character rule as the pre-release, but nothing else: leading zeros
    /// and any length of digits are valid (`+001`), because build metadata is
    /// never compared as a number. Identifiers are kept as plain text.
    fn parse_build_metadata(text: &str) -> Result<Vec<String>, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let mut identifiers: Vec<String> = Vec::new();
        for part in text.split('.') {
            if part.is_empty() {
                return Err(VersionError::Empty);
            }
            for character in part.chars() {
                if !(character.is_ascii_alphanumeric() || character == '-') {
                    return Err(VersionError::InvalidCharacter);
                }
            }
            identifiers.push(String::from(part));
        }
        Ok(identifiers)
    }
}

// `eq` and `partial_cmp` are defined through `cmp`, so the four comparison
// traits can never disagree. Whatever `cmp` ignores (build metadata) is ignored
// by `==` as well.
impl PartialEq for SemanticVersion {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for SemanticVersion {}
impl PartialOrd for SemanticVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Ordering rules, in the order they must be applied (see `docs/semver-support.md`):
// 1. `major`, then `minor`, then `patch`, as numbers.
// 2. No pre-release is NEWER than any pre-release.
// 3. Both have pre-releases: compare identifiers left to right; if all shared
//    identifiers are equal, the shorter list is older. `PreReleaseIdentifier`'s
//    derived order already handles number-before-text, numbers by value and
//    text byte by byte.
// 4. `build_metadata` is never looked at.
impl Ord for SemanticVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_prerelease(&self.prerelease, &other.prerelease))
    }
}

/// Orders two pre-release lists, where an empty list means "a release".
///
/// A list's own ordering (`[]` before `[alpha]`) is the opposite of what SemVer
/// needs for this one case: a release is NEWER than any of its pre-releases.
/// So the empty cases are decided here, and two non-empty lists are compared
/// by the slice ordering: left to right, one identifier at a time (using
/// `PreReleaseIdentifier`'s derived order), and if one list is a prefix of the
/// other, the shorter one is older (`alpha < alpha.1`).
///
/// Takes slices, not `&Vec`: it only reads, and a `&Vec` converts to a slice.
fn compare_prerelease(left: &[PreReleaseIdentifier], right: &[PreReleaseIdentifier]) -> Ordering {
    // `match` on both answers at once, so the compiler checks that all four
    // combinations are handled.
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => left.cmp(right),
    }
}

/// Prints `MAJOR.MINOR.PATCH`, then `-` and the pre-release if there is one,
/// then `+` and the build metadata if there is one. Identifiers are separated by
/// `.`. A value parsed from text prints that same text.
///
/// Build metadata is printed although `==` ignores it, so two equal versions can
/// print differently.
impl fmt::Display for SemanticVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;

        if !(self.prerelease.is_empty()) {
            write!(f, "-")?;
            for (i, each) in self.prerelease.iter().enumerate() {
                let sep = if i < self.prerelease.len() - 1 {
                    "."
                } else {
                    ""
                };
                write!(f, "{}{}", each, sep)?;
            }
        }

        if !(self.build_metadata.is_empty()) {
            write!(f, "+{}", self.build_metadata.join("."))?;
        }

        Ok(())
    }
}

/// Lets `"1.5.0-beta.1".parse::<SemanticVersion>()` work. It is [`SemanticVersion::parse`] under the
/// standard trait, with the same rules and errors.
impl FromStr for SemanticVersion {
    type Err = VersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests;
