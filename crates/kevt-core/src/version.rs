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
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        if text.starts_with("+") {
            return Err(VersionError::NotParsable);
        }
        match text.parse::<u64>() {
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
    /// The text, or one part of it, was empty.
    Empty,
    /// A number in the text was too large for its type.
    NumberOutOfRange,
    /// The text was not an unsigned number, such as `abc`, `-1` or `+5`.
    NotParsable,
    /// The text did not have the number of parts the scheme requires.
    WrongPartCount,
}

/// A Windows four-part version, such as `1.5.0.2301`.
///
/// The parts are `major.minor.build.revision`. Each is a 16-bit unsigned number
/// (0 to 65535), the same limit Windows applies to file versions, so kevt
/// rejects values that Windows itself could not represent.
///
/// Versions are ordered by `major`, then `minor`, then `build`, then
/// `revision`, comparing each part as a number: `1.10.0.0` is newer than
/// `1.9.0.0`. The order of the fields in this struct is what gives that
/// ordering, so do not reorder them.
///
/// # Limitation
///
/// Suffixes such as `1.5.0.2301-patch1` are not supported yet and fail to parse.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub struct WindowsVersionNumber {
    major: u16,
    minor: u16,
    build: u16,
    revision: u16,
}

impl WindowsVersionNumber {
    /// Creates a version from its four parts.
    pub fn new(major: u16, minor: u16, build: u16, revision: u16) -> Self {
        Self {
            major,
            minor,
            build,
            revision,
        }
    }

    /// Parses a Windows four-part version from text, such as `"1.5.0.2301"`.
    ///
    /// The text must have exactly four parts separated by `.`, each an unsigned
    /// number that fits in 16 bits. Signs and spaces are rejected, and leading
    /// zeros are accepted.
    ///
    /// # Errors
    ///
    /// - [`VersionError::WrongPartCount`] unless there are exactly four parts.
    /// - [`VersionError::Empty`] if a part is empty, as in `"1..0.5"`.
    /// - [`VersionError::NumberOutOfRange`] if a part is larger than 65535.
    /// - [`VersionError::NotParsable`] if a part is not an unsigned number.
    ///
    /// When several parts are bad, the error is for the first one, left to right.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 4 {
            return Err(VersionError::WrongPartCount);
        }

        let major: u16 = Self::parse_part(parts[0])?;
        let minor: u16 = Self::parse_part(parts[1])?;
        let build: u16 = Self::parse_part(parts[2])?;
        let revision: u16 = Self::parse_part(parts[3])?;
        Ok(Self::new(major, minor, build, revision))
    }

    fn parse_part(text: &str) -> Result<u16, VersionError> {
        let number: u64 = BuildNumber::parse(text)?.0;
        match u16::try_from(number) {
            Ok(number) => Ok(number),
            Err(_) => Err(VersionError::NumberOutOfRange),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_number_debug_output() {
        let number = BuildNumber::new(0);
        println!("Build Number is: {number:?}");
    }
    #[test]
    fn build_number_greater_than() {
        assert!(BuildNumber::new(3100) > BuildNumber::new(100));
    }
    #[test]
    fn build_number_less_than() {
        assert!(BuildNumber::new(100) < BuildNumber::new(3100));
    }
    #[test]
    fn build_number_equal() {
        assert_eq!(BuildNumber::new(100), BuildNumber::new(100));
    }
    #[test]
    fn build_number_max_picks_newest() {
        let old_number = BuildNumber::new(100);
        let new_number = BuildNumber::new(101);
        let latest = old_number.max(new_number);
        assert_eq!(latest, new_number);
    }
    #[test]
    fn parse_accepts_plain_digits() {
        assert!(matches!(BuildNumber::parse("2301"), Ok(BuildNumber(2301))));
    }
    #[test]
    fn parse_rejects_empty_text() {
        assert!(matches!(BuildNumber::parse(""), Err(VersionError::Empty)));
    }
    #[test]
    fn parse_rejects_letters() {
        assert!(matches!(
            BuildNumber::parse("abc"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn parse_rejects_negative_sign() {
        assert!(matches!(
            BuildNumber::parse("-1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn parse_accepts_leading_zeros() {
        assert!(matches!(BuildNumber::parse("007"), Ok(BuildNumber(7))));
    }
    #[test]
    fn parse_rejects_plus_sign() {
        assert!(matches!(
            BuildNumber::parse("+5"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn parse_rejects_number_too_large() {
        assert!(matches!(
            BuildNumber::parse("999999999999999999999"),
            Err(VersionError::NumberOutOfRange)
        ));
    }
    #[test]
    fn windows_version_compares_parts_as_numbers() {
        assert!(WindowsVersionNumber::new(1, 10, 0, 0) > WindowsVersionNumber::new(1, 9, 0, 0));
    }
    #[test]
    fn windows_version_orders_by_revision() {
        assert!(
            WindowsVersionNumber::new(1, 5, 0, 2301) < WindowsVersionNumber::new(1, 5, 0, 2302)
        );
    }
    #[test]
    fn windows_version_equal() {
        assert_eq!(
            WindowsVersionNumber::new(1, 10, 0, 0),
            WindowsVersionNumber::new(1, 10, 0, 0)
        );
    }
    #[test]
    fn windows_version_major_outranks_other_parts() {
        assert!(WindowsVersionNumber::new(2, 5, 0, 0) > WindowsVersionNumber::new(1, 5, 0, 0));
    }
    #[test]
    fn windows_parse_accepts_four_parts() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.0.2301"),
            Ok(WindowsVersionNumber {
                major: 1,
                minor: 5,
                build: 0,
                revision: 2301
            })
        ));
    }
    #[test]
    fn windows_parse_rejects_three_parts() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.0"),
            Err(VersionError::WrongPartCount)
        ));
    }
    #[test]
    fn windows_parse_rejects_five_parts() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.0.2301.7"),
            Err(VersionError::WrongPartCount)
        ));
    }
    #[test]
    fn windows_parse_rejects_empty_part() {
        assert!(matches!(
            WindowsVersionNumber::parse("1..0.2301"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn windows_parse_rejects_part_over_u16() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.0.65536"),
            Err(VersionError::NumberOutOfRange)
        ));
    }
    #[test]
    fn windows_parse_rejects_letters_in_part() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.x.2301"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn windows_parse_rejects_negative_part() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.-5.0.2301"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn windows_parse_rejects_plus_sign_in_part() {
        assert!(matches!(
            WindowsVersionNumber::parse("1.5.0.+2301"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn windows_parse_reports_first_bad_part() {
        // Report the first error only
        assert!(matches!(
            WindowsVersionNumber::parse("1..0.+2301"),
            Err(VersionError::Empty)
        ));
    }
}
