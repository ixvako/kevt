//! Unit tests for [`BuildNumber`]: ordering and `parse`.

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
fn build_number_parse_accepts_plain_digits() {
    assert!(matches!(BuildNumber::parse("2301"), Ok(BuildNumber(2301))));
}
#[test]
fn build_number_parse_rejects_empty_text() {
    assert!(matches!(BuildNumber::parse(""), Err(VersionError::Empty)));
}
#[test]
fn build_number_parse_rejects_letters() {
    assert!(matches!(
        BuildNumber::parse("abc"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn build_number_parse_rejects_negative_sign() {
    assert!(matches!(
        BuildNumber::parse("-1"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn build_number_parse_accepts_leading_zeros() {
    assert!(matches!(BuildNumber::parse("007"), Ok(BuildNumber(7))));
}
#[test]
fn build_number_parse_rejects_plus_sign() {
    assert!(matches!(
        BuildNumber::parse("+5"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn build_number_parse_rejects_number_too_large() {
    assert!(matches!(
        BuildNumber::parse("999999999999999999999"),
        Err(VersionError::NumberOutOfRange)
    ));
}
