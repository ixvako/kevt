//! Unit tests for [`CalendarVersion`]: ordering, `new` and `parse`.

use super::*;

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
        CalendarVersion::parse("1970.01.0"),
        Ok(CalendarVersion {
            year: 1970,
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
fn calendar_parse_rejects_empty_text_as_empty() {
    // Without its own check, "" would split into one empty part and be
    // reported as `WrongPartCount`.
    assert!(matches!(
        CalendarVersion::parse(""),
        Err(VersionError::Empty)
    ));
}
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
fn calendar_parse_rejects_year_below_1970() {
    assert!(matches!(
        CalendarVersion::parse("1969.12.1"),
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
    assert!(CalendarVersion::new(1970, 1, 0).is_ok());
    assert!(CalendarVersion::new(9999, 12, 65535).is_ok());
}
#[test]
fn calendar_new_rejects_year_out_of_range() {
    assert!(matches!(
        CalendarVersion::new(1969, 12, 1),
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
