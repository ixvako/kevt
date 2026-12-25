//! Unit tests for [`WindowsVersion`]: ordering and `parse`.

use super::*;

#[test]
fn windows_version_compares_parts_as_numbers() {
    assert!(WindowsVersion::new(1, 10, 0, 0) > WindowsVersion::new(1, 9, 0, 0));
}
#[test]
fn windows_version_orders_by_revision() {
    assert!(WindowsVersion::new(1, 5, 0, 2301) < WindowsVersion::new(1, 5, 0, 2302));
}
#[test]
fn windows_version_equal() {
    assert_eq!(
        WindowsVersion::new(1, 10, 0, 0),
        WindowsVersion::new(1, 10, 0, 0)
    );
}
#[test]
fn windows_version_major_outranks_other_parts() {
    assert!(WindowsVersion::new(2, 5, 0, 0) > WindowsVersion::new(1, 5, 0, 0));
}
#[test]
fn windows_parse_accepts_four_parts() {
    assert!(matches!(
        WindowsVersion::parse("1.5.0.2301"),
        Ok(WindowsVersion {
            major: 1,
            minor: 5,
            build: 0,
            revision: 2301
        })
    ));
}
#[test]
fn windows_parse_rejects_empty_text_as_empty() {
    // Without its own check, "" would split into one empty part and be
    // reported as `WrongPartCount`.
    assert!(matches!(
        WindowsVersion::parse(""),
        Err(VersionError::Empty)
    ));
}
#[test]
fn windows_parse_rejects_three_parts() {
    assert!(matches!(
        WindowsVersion::parse("1.5.0"),
        Err(VersionError::WrongPartCount)
    ));
}
#[test]
fn windows_parse_rejects_five_parts() {
    assert!(matches!(
        WindowsVersion::parse("1.5.0.2301.7"),
        Err(VersionError::WrongPartCount)
    ));
}
#[test]
fn windows_parse_rejects_empty_part() {
    assert!(matches!(
        WindowsVersion::parse("1..0.2301"),
        Err(VersionError::Empty)
    ));
}
#[test]
fn windows_parse_rejects_part_over_u16() {
    assert!(matches!(
        WindowsVersion::parse("1.5.0.65536"),
        Err(VersionError::NumberOutOfRange)
    ));
}
#[test]
fn windows_parse_rejects_letters_in_part() {
    assert!(matches!(
        WindowsVersion::parse("1.5.x.2301"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn windows_parse_rejects_negative_part() {
    assert!(matches!(
        WindowsVersion::parse("1.-5.0.2301"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn windows_parse_rejects_plus_sign_in_part() {
    assert!(matches!(
        WindowsVersion::parse("1.5.0.+2301"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn windows_parse_reports_first_bad_part() {
    // Report the first error only
    assert!(matches!(
        WindowsVersion::parse("1..0.+2301"),
        Err(VersionError::Empty)
    ));
}
