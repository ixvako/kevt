use std::num::IntErrorKind;

/// A sequential build number, such as `2301`.
///
/// Build numbers are ordered numerically: a higher number is a newer release.
///
/// # Limitation
///
/// An app's version scheme is fixed when the app is registered. If a publisher
/// changes numbering style and the new versions still parse, kevt cannot tell.
/// For example, after moving from `4` to the date `20261219`, a return to `5`
/// is treated as a downgrade, which the publisher may not have intended.
#[derive(Debug, PartialOrd, PartialEq, Eq, Ord, Clone, Copy)]
pub struct BuildNumber(u64);
impl BuildNumber {
    /// Creates a build number from its numeric value.
    pub fn new(number: u64) -> Self {
        Self(number)
    }

    /// Parses a build number from text, such as `"2301"`.
    ///
    /// The text must consist of ASCII digits only: signs and surrounding spaces
    /// are rejected. Leading zeros are accepted, so `"007"` and `"7"` are the
    /// same build number.
    ///
    /// # Errors
    ///
    /// - [`VersionError::Empty`] if the text is empty.
    /// - [`VersionError::NumberOutOfRange`] if the number does not fit in a `u64`.
    /// - [`VersionError::NotParsable`] for any other text.
    pub fn parse(version: &str) -> Result<Self, VersionError> {
        if version.starts_with("+") {
            return Err(VersionError::NotParsable);
        }
        match version.parse::<u64>() {
            Ok(number) => Ok(Self::new(number)),
            Err(error) => match error.kind() {
                IntErrorKind::Empty => Err(VersionError::Empty),
                IntErrorKind::PosOverflow => Err(VersionError::NumberOutOfRange),
                _ => Err(VersionError::NotParsable),
            },
        }
    }
}

/// Why a piece of text could not be parsed as a version.
#[derive(Debug)]
pub enum VersionError {
    /// The text was empty.
    Empty,
    /// A number in the text was too large to store.
    NumberOutOfRange,
    /// The text was not an unsigned number, such as `abc`, `-1` or `+5`.
    NotParsable,
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_build_number() {
        let number = BuildNumber::new(0);
        println!("Build Number is: {number:?}");
    }
    #[test]
    fn is_build_number_greater() {
        assert!(BuildNumber::new(3100) > BuildNumber::new(100));
    }
    #[test]
    fn is_build_number_less() {
        assert!(BuildNumber::new(100) < BuildNumber::new(3100));
    }
    #[test]
    fn is_build_number_equal() {
        assert_eq!(BuildNumber::new(100), BuildNumber::new(100));
    }
    #[test]
    fn is_build_number_latest() {
        let old_number = BuildNumber::new(100);
        let new_number = BuildNumber::new(101);
        let latest = old_number.max(new_number);
        assert_eq!(latest, new_number);
    }
    #[test]
    fn is_valid_version_number_parsable() {
        assert!(matches!(BuildNumber::parse("2301"), Ok(BuildNumber(2301))));
    }
    #[test]
    fn is_invalid_version_empty_parsable() {
        assert!(matches!(BuildNumber::parse(""), Err(VersionError::Empty)));
    }
    #[test]
    fn is_invalid_version_characters_parsable() {
        assert!(matches!(
            BuildNumber::parse("abc"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn is_invalid_version_negative_number_parsable() {
        assert!(matches!(
            BuildNumber::parse("-1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn is_valid_version_leading_zeroes_parsable() {
        assert!(matches!(BuildNumber::parse("007"), Ok(BuildNumber(7))));
    }
    #[test]
    fn is_invalid_version_signed_number_parsable() {
        assert!(matches!(
            BuildNumber::parse("+5"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn is_invalid_version_large_number_parsable() {
        assert!(matches!(
            BuildNumber::parse("999999999999999999999"),
            Err(VersionError::NumberOutOfRange)
        ));
    }
}
