use std::cmp::Ordering;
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
    /// A character is not allowed in this part of the text, such as `_`, a
    /// space or a non-ASCII letter in a SemVer pre-release or build identifier.
    InvalidCharacter,
    /// A number has a leading zero where the scheme forbids one, such as `01`
    /// in the SemVer text `01.0.0` or `1.0.0-01`.
    LeadingZero,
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

/// One dot-separated identifier of a SemVer pre-release, such as `beta` or `11`
/// in `1.0.0-beta.11`.
///
/// The derived ordering is the SemVer ordering, because of the order of the
/// variants: `Number` is declared first, so every number sorts before any text.
/// Numbers then compare by value, and text compares byte by byte in ASCII
/// order (case-sensitive). Do not reorder the variants.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
enum PreReleaseIdentifier {
    /// A digit-only identifier with no leading zero, compared as a number.
    Number(u64),
    /// Any other identifier, such as `alpha`, `0a` or `alpha-1`.
    Text(String),
}

/// The `major.minor.patch` part of a SemVer text, before any `-` or `+`.
#[derive(Debug)]
struct CoreSemanticVersion {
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
///   decide whether a release is an upgrade, and it can not be printed back yet.
/// - Ranges such as `^1.2`, version bumping and `serde` support are not
///   provided.
#[derive(Debug)]
pub struct SemanticVersion {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Vec<PreReleaseIdentifier>,
    build: Vec<String>,

}

impl SemanticVersion {
    // Private on purpose: it does not check its arguments, so only `parse`,
    // which has already validated them, may call it.
    fn new(major: u64, minor: u64, patch: u64, prerelease: Vec<PreReleaseIdentifier>, build: Vec<String>) -> Self {
        Self {major, minor, patch, prerelease, build}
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

        // Split at the first `+` (build), then at the first `-` of what is left
        // (pre-release). `None` means "not in the text"; `Some("")` means the
        // marker was there with nothing after it, which is an error later.
        let (front, build) = match text.split_once("+") {
            Some((front, build)) => (front, Some(build)),
            None => (text, None)
        };

        let (front, prerelease) = match front.split_once("-") {
            Some((front, prerelease)) => (front, Some(prerelease)),
            None => (front, None)
        };

        // Nothing before the first `-` or `+`, as in "-1.0.0" or "+1.0.0".
        if front.is_empty() {
            return Err(VersionError::NotParsable);
        }

        let core: CoreSemanticVersion = Self::parse_core(front)?;
        let prerelease: Vec<PreReleaseIdentifier> = match prerelease {
            Some(prerelease) => Self::parse_prerelease(prerelease)?,
            None => Vec::new(),
        };
        let build: Vec<String> = match build {
            Some(build) => Self::parse_build(build)?,
            None => Vec::new(),
        };

        Ok(SemanticVersion::new(core.major, core.minor, core.patch, prerelease, build))
    }

    fn parse_core(text: &str) -> Result<CoreSemanticVersion, VersionError> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return Err(VersionError::WrongPartCount);
        }

        let major: u64 = BuildNumber::parse(parts[0])?.0;
        let minor: u64 = BuildNumber::parse(parts[1])?.0;
        let patch: u64 = BuildNumber::parse(parts[2])?.0;

        for part in &parts {
            if part.len() > 1 && part.starts_with("0") {
                return Err(VersionError::LeadingZero);
            }
        }

        Ok(CoreSemanticVersion {major, minor, patch})
    }

    fn parse_prerelease(text: &str) -> Result<Vec<PreReleaseIdentifier>, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let mut prerelease: Vec<PreReleaseIdentifier> = Vec::new();
        for part in text.split('.') {
            if part.is_empty() {
                return Err(VersionError::Empty);
            }

            if !part.is_ascii() {
                return Err(VersionError::InvalidCharacter);
            }

            // Count the digits, so that "all digits" can be told from text below.
            let mut digit_count = 0;
            for character in part.chars() {
                if !(character.is_alphanumeric() || character == '-') {
                    return Err(VersionError::InvalidCharacter);
                }
                else if character.is_numeric() {
                    digit_count += 1;
                }
            }

            if digit_count == part.len() {

                if part.len() > 1 && part.starts_with("0") {
                    return Err(VersionError::LeadingZero);
                }
                match part.parse::<u64>() {
                    Ok(number) => prerelease.push(PreReleaseIdentifier::Number(number)),
                    Err(error) => match error.kind() {
                        IntErrorKind::Empty => return Err(VersionError::Empty),
                        IntErrorKind::PosOverflow => return Err(VersionError::NumberOutOfRange),
                        _ => return Err(VersionError::InvalidCharacter),
                    }
                }
            }
            else {
                prerelease.push(PreReleaseIdentifier::Text(String::from(part)))
            }
        }
        Ok(prerelease)
    }

    fn parse_build(text: &str) -> Result<Vec<String>, VersionError> {
        if text.is_empty() {
            return Err(VersionError::Empty);
        }

        let mut build: Vec<String> = Vec::new();
        for part in text.split('.') {
            if part.is_empty() {
                return Err(VersionError::Empty);
            }
            if !part.is_ascii() {
                return Err(VersionError::InvalidCharacter);
            }
            for character in part.chars() {
                if !(character.is_alphanumeric() || character == '-') {
                    return Err(VersionError::InvalidCharacter);
                }
            }
            build.push(String::from(part));
        }
        Ok(build)
    }
}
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
impl Ord for SemanticVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major.cmp(&other.major)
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

    // SemanticVersion: helpers. The ordering tests go through `parse`, so they
    // do not depend on how the struct stores its fields.
    fn semver(text: &str) -> SemanticVersion {
        SemanticVersion::parse(text).expect("test text is a valid semantic version")
    }

    /// Asserts `older < newer` through every comparison route, so `Ord`,
    /// `PartialOrd` and the operators cannot disagree with each other.
    fn assert_older(older: &str, newer: &str) {
        let (older, newer) = (semver(older), semver(newer));
        assert_eq!(older.cmp(&newer), std::cmp::Ordering::Less);
        assert_eq!(newer.cmp(&older), std::cmp::Ordering::Greater);
        assert_eq!(older.partial_cmp(&newer), Some(std::cmp::Ordering::Less));
        assert!(older < newer);
        assert!(newer > older);
        assert!(older != newer);
    }

    /// Asserts the two texts are the same version, through every route.
    fn assert_same_version(left: &str, right: &str) {
        let (left, right) = (semver(left), semver(right));
        assert_eq!(left.cmp(&right), std::cmp::Ordering::Equal);
        assert_eq!(right.cmp(&left), std::cmp::Ordering::Equal);
        assert_eq!(left.partial_cmp(&right), Some(std::cmp::Ordering::Equal));
        assert!(left == right);
    }

    // SemanticVersion::parse: valid text
    #[test]
    fn semver_parse_accepts_plain_version() {
        assert!(SemanticVersion::parse("1.5.0").is_ok());
    }
    #[test]
    fn semver_parse_accepts_all_zero_version() {
        // A lone `0` is not a leading zero.
        assert!(SemanticVersion::parse("0.0.0").is_ok());
    }
    #[test]
    fn semver_parse_accepts_dotted_prerelease() {
        assert!(SemanticVersion::parse("1.0.0-alpha.1").is_ok());
    }
    #[test]
    fn semver_parse_accepts_zero_as_numeric_prerelease_identifier() {
        assert!(SemanticVersion::parse("1.0.0-0").is_ok());
    }
    #[test]
    fn semver_parse_accepts_leading_zero_in_text_identifier() {
        // `0a` is not all digits, so it is text and the leading-zero rule does not apply.
        assert!(SemanticVersion::parse("1.0.0-0a").is_ok());
    }
    #[test]
    fn semver_parse_accepts_hyphen_inside_prerelease_identifier() {
        assert!(SemanticVersion::parse("1.0.0-alpha-1").is_ok());
    }
    #[test]
    fn semver_parse_accepts_build_metadata() {
        assert!(SemanticVersion::parse("1.0.0+build.5").is_ok());
    }
    #[test]
    fn semver_parse_accepts_leading_zeros_in_build_metadata() {
        assert!(SemanticVersion::parse("1.0.0+001").is_ok());
    }
    #[test]
    fn semver_parse_accepts_prerelease_and_build_together() {
        assert!(SemanticVersion::parse("1.0.0-rc.1+sha.abc").is_ok());
    }

    // SemanticVersion::parse: how the text is split into identifiers.
    // These check the split by comparing, since the fields are private.
    #[test]
    fn semver_parse_keeps_hyphenated_text_as_one_identifier() {
        // `alpha-1` is one text identifier, so it is longer than `alpha` and
        // sorts after the two-identifier `alpha.1`, whose first identifier is `alpha`.
        assert_older("1.0.0-alpha.1", "1.0.0-alpha-1");
    }
    #[test]
    fn semver_parse_treats_digit_only_identifier_as_number() {
        // As numbers 2 < 10. As text "10" < "2", so this fails if parsed as text.
        assert_older("1.0.0-2", "1.0.0-10");
    }
    #[test]
    fn semver_parse_treats_zero_prefixed_letters_as_text() {
        // Text sorts after any number.
        assert_older("1.0.0-99", "1.0.0-0a");
    }

    // SemanticVersion::parse: rejected text
    #[test]
    fn semver_parse_rejects_empty_text() {
        assert!(matches!(
            SemanticVersion::parse(""),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_two_parts() {
        assert!(matches!(
            SemanticVersion::parse("1.0"),
            Err(VersionError::WrongPartCount)
        ));
    }
    #[test]
    fn semver_parse_rejects_four_parts() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0.0"),
            Err(VersionError::WrongPartCount)
        ));
    }
    #[test]
    fn semver_parse_rejects_empty_core_part() {
        assert!(matches!(
            SemanticVersion::parse("1..0"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_letters_in_core_part() {
        assert!(matches!(
            SemanticVersion::parse("1.x.0"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn semver_parse_rejects_v_prefix() {
        assert!(matches!(
            SemanticVersion::parse("v1.0.0"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn semver_parse_rejects_leading_space() {
        assert!(matches!(
            SemanticVersion::parse(" 1.0.0"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn semver_parse_rejects_leading_hyphen() {
        // A pre-release with no core before it: the text as a whole is not a version.
        assert!(matches!(
            SemanticVersion::parse("-1.0.0"),
            Err(VersionError::NotParsable)
        ));
    }
    #[test]
    fn semver_parse_rejects_leading_zero_in_core_part() {
        assert!(matches!(
            SemanticVersion::parse("01.0.0"),
            Err(VersionError::LeadingZero)
        ));
    }
    #[test]
    fn semver_parse_rejects_core_number_too_large() {
        assert!(matches!(
            SemanticVersion::parse("99999999999999999999.0.0"),
            Err(VersionError::NumberOutOfRange)
        ));
    }
    #[test]
    fn semver_parse_rejects_leading_zero_in_numeric_prerelease_identifier() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-01"),
            Err(VersionError::LeadingZero)
        ));
    }
    #[test]
    fn semver_parse_rejects_all_zero_numeric_prerelease_identifier_longer_than_one() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-00"),
            Err(VersionError::LeadingZero)
        ));
    }
    #[test]
    fn semver_parse_rejects_prerelease_number_too_large() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-99999999999999999999"),
            Err(VersionError::NumberOutOfRange)
        ));
    }
    #[test]
    fn semver_parse_rejects_empty_prerelease() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_empty_build_metadata() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0+"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_empty_prerelease_identifier() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-a..b"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_empty_build_identifier() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0+a..b"),
            Err(VersionError::Empty)
        ));
    }
    #[test]
    fn semver_parse_rejects_non_ascii_in_prerelease() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-é"),
            Err(VersionError::InvalidCharacter)
        ));
    }
    #[test]
    fn semver_parse_rejects_underscore_in_prerelease() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-a_b"),
            Err(VersionError::InvalidCharacter)
        ));
    }
    #[test]
    fn semver_parse_rejects_space_in_prerelease() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0-a b"),
            Err(VersionError::InvalidCharacter)
        ));
    }
    #[test]
    fn semver_parse_rejects_second_plus_in_build_metadata() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0+a+b"),
            Err(VersionError::InvalidCharacter)
        ));
    }
    #[test]
    fn semver_parse_rejects_invalid_character_in_build_metadata() {
        assert!(matches!(
            SemanticVersion::parse("1.0.0+a_b"),
            Err(VersionError::InvalidCharacter)
        ));
    }

    // SemanticVersion: ordering of the numeric core
    #[test]
    fn semver_orders_minor_as_number_not_text() {
        assert_older("1.9.0", "1.10.0");
    }
    #[test]
    fn semver_orders_patch_as_number_not_text() {
        assert_older("1.0.9", "1.0.10");
    }
    #[test]
    fn semver_orders_major_before_minor_and_patch() {
        assert_older("1.99.99", "2.0.0");
    }
    #[test]
    fn semver_orders_minor_before_patch() {
        assert_older("1.1.99", "1.2.0");
    }

    // SemanticVersion: ordering of pre-releases
    #[test]
    fn semver_orders_prerelease_before_its_release() {
        assert_older("1.0.0-alpha", "1.0.0");
    }
    #[test]
    fn semver_orders_prerelease_of_next_core_after_previous_release() {
        // The core is compared first: a pre-release does not drop below an older release.
        assert_older("1.9.9", "2.0.0-alpha");
    }
    #[test]
    fn semver_orders_numeric_identifier_before_text_identifier() {
        assert_older("1.0.0-1", "1.0.0-alpha");
    }
    #[test]
    fn semver_orders_shorter_prerelease_first_when_prefix_equal() {
        assert_older("1.0.0-alpha", "1.0.0-alpha.1");
    }
    #[test]
    fn semver_orders_numeric_identifiers_as_numbers() {
        assert_older("1.0.0-beta.2", "1.0.0-beta.11");
    }
    #[test]
    fn semver_orders_text_identifiers_case_sensitively() {
        // ASCII order: uppercase sorts before lowercase. Case-insensitive
        // comparison is deferred (see ADR 0003, later additions).
        assert_older("1.0.0-Alpha", "1.0.0-alpha");
    }

    // SemanticVersion: equality and build metadata
    #[test]
    fn semver_equal_versions_are_equal() {
        assert_same_version("1.5.0", "1.5.0");
    }
    #[test]
    fn semver_ignores_build_metadata_when_ordering() {
        assert_same_version("1.0.0+1", "1.0.0+2");
    }
    #[test]
    fn semver_ignores_build_metadata_on_prereleases() {
        assert_same_version("1.0.0-rc.1+a", "1.0.0-rc.1+b");
    }
    #[test]
    fn semver_version_with_and_without_build_metadata_are_equal() {
        assert_same_version("1.0.0", "1.0.0+build.5");
    }
    #[test]
    fn semver_accepts_build_metadata_number_too_large_for_u64() {
        // Build identifiers are never compared as numbers, so size does not matter.
        assert!(SemanticVersion::parse("1.0.0+99999999999999999999").is_ok());
    }
}
