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
        let old_number = BuildNumber::new(100);
        let new_number = BuildNumber::new(3100);
        assert!(new_number > old_number);
    }
    #[test]
    fn is_build_number_less() {
        let old_number = BuildNumber::new(3100);
        let new_number = BuildNumber::new(100);
        assert!(new_number < old_number);
    }
    #[test]
    fn is_build_number_equal() {
        let old_number = BuildNumber::new(100);
        let new_number = BuildNumber::new(100);
        assert_eq!(new_number, old_number);
    }
    #[test]
    fn is_build_number_latest() {
        let old_number = BuildNumber::new(100);
        let new_number = BuildNumber::new(101);
        let latest = old_number.max(new_number);
        assert_eq!(latest, new_number);
    }
}
