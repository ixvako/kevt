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
    /// The text did not follow the scheme's layout, such as a month that is not
    /// two digits in `2026.7.1`.
    InvalidLayout,
    /// The text had the right layout but described an impossible date, such as
    /// month `13` or a year outside 1000 to 9999.
    InvalidCalendarValue,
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

/// A calendar version in the `YYYY.MM.MICRO` layout, such as `2026.12.1`.
///
/// `MICRO` counts the releases within the month. Versions are ordered by year,
/// then month, then micro. The order of the fields in this struct gives that
/// ordering, so do not reorder them.
///
/// # Limitation
///
/// Only the `YYYY.MM.MICRO` layout is supported. Layouts with a day, a
/// two-digit year or other conventions are not, and fail to parse.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub struct CalendarVersion {
    year: u16,
    month: u8,
    micro: u16,
}

impl CalendarVersion {
    /// Creates a calendar version from its parts.
    ///
    /// The month needs no leading zero here: `new(2026, 7, 1)` is valid.
    ///
    /// # Errors
    ///
    /// [`VersionError::InvalidCalendarValue`] if the year is outside 1000 to 9999
    /// or the month is outside 1 to 12.
    pub fn new(year: u16, month: u8, micro: u16) -> Result<Self, VersionError> {
        if !(1000..=9999).contains(&year) {
            return Err(VersionError::InvalidCalendarValue);
        }
        if !(1..=12).contains(&month) {
            return Err(VersionError::InvalidCalendarValue);
        }
        Ok(Self { year, month, micro })
    }

    /// Parses a calendar version from text, such as `"2026.12.1"`.
    ///
    /// The text must have exactly three parts separated by `.`: a four-digit
    /// year, a two-digit month (`07`, not `7`) and a micro number, which may have
    /// leading zeros. Signs and spaces are rejected.
    ///
    /// # Errors
    ///
    /// - [`VersionError::WrongPartCount`] unless there are exactly three parts.
    /// - [`VersionError::Empty`] if a part is empty.
    /// - [`VersionError::NumberOutOfRange`] if a part does not fit its type.
    /// - [`VersionError::NotParsable`] if a part is not an unsigned number.
    /// - [`VersionError::InvalidLayout`] if the year is not four digits or the
    ///   month is not two digits.
    /// - [`VersionError::InvalidCalendarValue`] if the year or month is out of range.
    ///
    /// Problems with the text are reported first, left to right. Calendar
    /// problems come last: `"2026.13.x"` is [`VersionError::NotParsable`], not
    /// [`VersionError::InvalidCalendarValue`].
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::WrongPartCount);
        }

        let year: u16 = Self::parse_part_u16(parts[0])?;
        if parts[0].len() != 4 {
            return Err(VersionError::InvalidLayout);
        }

        let month: u8 = Self::parse_part_u8(parts[1])?;
        if parts[1].len() != 2 {
            return Err(VersionError::InvalidLayout);
        }

        let micro: u16 = Self::parse_part_u16(parts[2])?;
        Self::new(year, month, micro)
    }

    fn parse_part_u16(text: &str) -> Result<u16, VersionError> {
        let number: u64 = BuildNumber::parse(text)?.0;
        match u16::try_from(number) {
            Ok(number) => Ok(number),
            Err(_) => Err(VersionError::NumberOutOfRange),
        }
    }
    fn parse_part_u8(text: &str) -> Result<u8, VersionError> {
        let number: u64 = BuildNumber::parse(text)?.0;
        match u8::try_from(number) {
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

    // CalendarVersion: helper for tests that need a value known to be valid.
    fn calver(year: u16, month: u8, micro: u16) -> CalendarVersion {
        CalendarVersion::new(year, month, micro).expect("test values are a valid calendar version")
    }

    // CalendarVersion::parse: valid text
    #[test]
    fn calendar_parse_accepts_plain_version() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.1"),
            Ok(CalendarVersion {
                year: 2026,
                month: 12,
                micro: 1
            })
        ));
    }
    #[test]
    fn calendar_parse_accepts_padded_month_and_micro() {
        assert!(matches!(
            CalendarVersion::parse("2026.07.001"),
            Ok(CalendarVersion {
                year: 2026,
                month: 7,
                micro: 1
            })
        ));
    }
    #[test]
    fn calendar_parse_accepts_lowest_year() {
        assert!(matches!(
            CalendarVersion::parse("1000.01.0"),
            Ok(CalendarVersion {
                year: 1000,
                month: 1,
                micro: 0
            })
        ));
    }
    #[test]
    fn calendar_parse_accepts_highest_year_and_micro() {
        assert!(matches!(
            CalendarVersion::parse("9999.12.65535"),
            Ok(CalendarVersion {
                year: 9999,
                month: 12,
                micro: 65535
            })
        ));
    }

    // CalendarVersion::parse: wrong number of parts
    #[test]
    fn calendar_parse_rejects_two_parts() {
        assert!(matches!(
            CalendarVersion::parse("2026.12"),
            Err(VersionError::WrongPartCount)
        ));
    }
    #[test]
    fn calendar_parse_rejects_four_parts() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.1.5"),
            Err(VersionError::WrongPartCount)
        ));
    }

    // CalendarVersion::parse: empty parts
    #[test]
    fn calendar_parse_rejects_empty_year() {
        assert!(matches!(
            CalendarVersion::parse(".12.1"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn calendar_parse_rejects_empty_month() {
        assert!(matches!(
            CalendarVersion::parse("2026..1"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn calendar_parse_rejects_empty_micro() {
        assert!(matches!(
            CalendarVersion::parse("2026.12."),
            Err(VersionError::Empty)
        ));
    }

    // CalendarVersion::parse: parts that are not unsigned numbers
    #[test]
    fn calendar_parse_rejects_letters_in_year() {
        assert!(matches!(
            CalendarVersion::parse("abcd.12.1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_rejects_letters_in_month() {
        assert!(matches!(
            CalendarVersion::parse("2026.xx.1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_rejects_letters_in_micro() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.x"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_rejects_plus_sign_in_year() {
        assert!(matches!(
            CalendarVersion::parse("+026.12.1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_rejects_plus_sign_in_micro() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.+1"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_rejects_negative_micro() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.-1"),
            Err(VersionError::NotParsable)
        ));
    }

    // CalendarVersion::parse: right numbers, wrong layout
    #[test]
    fn calendar_parse_rejects_unpadded_month() {
        assert!(matches!(
            CalendarVersion::parse("2026.7.1"),
            Err(VersionError::InvalidLayout)
        ));
    }
    #[test]
    fn calendar_parse_rejects_three_digit_year() {
        assert!(matches!(
            CalendarVersion::parse("026.12.1"),
            Err(VersionError::InvalidLayout)
        ));
    }
    #[test]
    fn calendar_parse_rejects_five_digit_year() {
        assert!(matches!(
            CalendarVersion::parse("20260.12.1"),
            Err(VersionError::InvalidLayout)
        ));
    }

    // CalendarVersion::parse: right layout, impossible date
    #[test]
    fn calendar_parse_rejects_month_thirteen() {
        assert!(matches!(
            CalendarVersion::parse("2026.13.1"),
            Err(VersionError::InvalidCalendarValue)
        ));
    }
    #[test]
    fn calendar_parse_rejects_month_zero() {
        assert!(matches!(
            CalendarVersion::parse("2026.00.1"),
            Err(VersionError::InvalidCalendarValue)
        ));
    }
    #[test]
    fn calendar_parse_rejects_year_below_1000() {
        assert!(matches!(
            CalendarVersion::parse("0999.12.1"),
            Err(VersionError::InvalidCalendarValue)
        ));
    }

    // CalendarVersion::parse: number too large for its type
    #[test]
    fn calendar_parse_rejects_micro_over_u16() {
        assert!(matches!(
            CalendarVersion::parse("2026.12.65536"),
            Err(VersionError::NumberOutOfRange)
        ));
    }

    // CalendarVersion::parse: which error wins when there are several
    #[test]
    fn calendar_parse_reports_first_bad_part_for_text_problems() {
        assert!(matches!(
            CalendarVersion::parse("abcd.7.x"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn calendar_parse_reports_layout_before_later_text_problems() {
        assert!(matches!(
            CalendarVersion::parse("2026.7.x"),
            Err(VersionError::InvalidLayout)
        ));
    }
    #[test]
    fn calendar_parse_reports_text_problems_before_calendar_problems() {
        assert!(matches!(
            CalendarVersion::parse("2026.13.x"),
            Err(VersionError::NotParsable)
        ));
        assert!(matches!(
            CalendarVersion::parse("0999.12.x"),
            Err(VersionError::NotParsable)
        ));
    }

    // CalendarVersion::new
    #[test]
    fn calendar_new_accepts_valid_parts() {
        assert!(matches!(
            CalendarVersion::new(2026, 12, 1),
            Ok(CalendarVersion {
                year: 2026,
                month: 12,
                micro: 1
            })
        ));
    }
    #[test]
    fn calendar_new_accepts_unpadded_month() {
        assert!(matches!(
            CalendarVersion::new(2026, 7, 1),
            Ok(CalendarVersion {
                year: 2026,
                month: 7,
                micro: 1
            })
        ));
    }
    #[test]
    fn calendar_new_accepts_boundaries() {
        assert!(CalendarVersion::new(1000, 1, 0).is_ok());
        assert!(CalendarVersion::new(9999, 12, 65535).is_ok());
    }
    #[test]
    fn calendar_new_rejects_year_out_of_range() {
        assert!(matches!(
            CalendarVersion::new(999, 12, 1),
            Err(VersionError::InvalidCalendarValue)
        ));
        assert!(matches!(
            CalendarVersion::new(10000, 12, 1),
            Err(VersionError::InvalidCalendarValue)
        ));
    }
    #[test]
    fn calendar_new_rejects_month_out_of_range() {
        assert!(matches!(
            CalendarVersion::new(2026, 0, 1),
            Err(VersionError::InvalidCalendarValue)
        ));
        assert!(matches!(
            CalendarVersion::new(2026, 13, 1),
            Err(VersionError::InvalidCalendarValue)
        ));
    }

    // CalendarVersion: ordering
    #[test]
    fn calendar_orders_year_before_month_and_micro() {
        assert!(calver(2027, 1, 0) > calver(2026, 12, 65535));
    }
    #[test]
    fn calendar_orders_month_before_micro() {
        assert!(calver(2026, 12, 0) > calver(2026, 11, 65535));
    }
    #[test]
    fn calendar_orders_by_micro_last() {
        assert!(calver(2026, 12, 2) > calver(2026, 12, 1));
    }
    #[test]
    fn calendar_equal_versions_are_equal() {
        assert_eq!(calver(2026, 12, 1), calver(2026, 12, 1));
    }
}
