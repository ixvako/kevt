//! Number parsing shared by every version scheme.

use super::error::VersionError;
use std::num::IntErrorKind;

/// Parses one unsigned decimal number, shared by every version scheme.
///
/// The `+` check is needed because Rust's own `u64::parse` accepts a leading
/// `+` (`"+5"` is 5), which no version scheme allows. A leading `-` is already
/// rejected by `u64::parse`. Leading zeros are accepted here: a scheme that
/// forbids them (SemVer) checks that itself, before calling this.
///
/// # Errors
///
/// - [`VersionError::Empty`] for empty text.
/// - [`VersionError::NumberOutOfRange`] if the number does not fit in a `u64`.
/// - [`VersionError::NotParsable`] for anything else, including signs and spaces.
pub(super) fn parse_version_u64(text: &str) -> Result<u64, VersionError> {
    if text.starts_with("+") {
        return Err(VersionError::NotParsable);
    }
    match text.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(error) => match error.kind() {
            IntErrorKind::Empty => Err(VersionError::Empty),
            IntErrorKind::PosOverflow => Err(VersionError::NumberOutOfRange),
            _ => Err(VersionError::NotParsable),
        },
    }
}

/// Parses one unsigned decimal number that must fit in a `u16`.
///
/// Same rules and errors as [`parse_version_u64`], plus
/// [`VersionError::NumberOutOfRange`] above 65535.
pub(super) fn parse_version_u16(text: &str) -> Result<u16, VersionError> {
    let number: u64 = parse_version_u64(text)?;
    match u16::try_from(number) {
        Ok(number) => Ok(number),
        Err(_) => Err(VersionError::NumberOutOfRange),
    }
}

/// Parses one unsigned decimal number that must fit in a `u8`.
///
/// Same rules and errors as [`parse_version_u64`], plus
/// [`VersionError::NumberOutOfRange`] above 255.
pub(super) fn parse_version_u8(text: &str) -> Result<u8, VersionError> {
    let number: u64 = parse_version_u64(text)?;
    match u8::try_from(number) {
        Ok(number) => Ok(number),
        Err(_) => Err(VersionError::NumberOutOfRange),
    }
}
