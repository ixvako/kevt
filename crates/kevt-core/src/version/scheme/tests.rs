use super::*;
use VersionError::{Empty, InvalidLayout, LeadingZero, NotParsable, WrongPartCount};

/// What one scheme should make of a text: `None` means it parses.
type Expected = Option<VersionError>;

const OK: Expected = None;

/// Every scheme, in the column order of the table below.
const SCHEMES: [VersionScheme; 4] = [
    VersionScheme::SemVer,
    VersionScheme::CalVer,
    VersionScheme::Windows,
    VersionScheme::Build,
];

#[test]
fn version_parse_follows_the_agreed_table() {
    const PARTS: Expected = Some(WrongPartCount);
    const TEXT: Expected = Some(NotParsable);
    #[rustfmt::skip]
    let table: [(&str, [Expected; 4]); 9] = [
        // text           semver             calver               windows       build
        ("",             [Some(Empty),       Some(Empty),         Some(Empty),  Some(Empty)]),
        ("abc",          [PARTS,             PARTS,               PARTS,        TEXT]),
        ("2301",         [PARTS,             PARTS,               PARTS,        OK]),
        ("007",          [PARTS,             PARTS,               PARTS,        OK]),
        ("2026.12.1",    [OK,                OK,                  PARTS,        TEXT]),
        ("2026.07.1",    [Some(LeadingZero), OK,                  PARTS,        TEXT]),
        ("2026.7.1",     [OK,                Some(InvalidLayout), PARTS,        TEXT]),
        ("1.5.0.2301",   [PARTS,             PARTS,               OK,           TEXT]),
        ("1.5.0-beta.1", [OK,                PARTS,               TEXT,         TEXT]),
    ];

    for (text, row) in table {
        for (scheme, expected) in SCHEMES.into_iter().zip(row) {
            // `.err()` turns a `Result` into `Some(error)`, or `None` on success.
            let actual = Version::parse(scheme, text).err();
            assert_eq!(actual, expected, "{text:?} as {scheme:?}");
        }
    }
}

#[test]
fn version_parse_returns_the_scheme_it_was_asked_for() {
    // One text per scheme, in the order of `SCHEMES`.
    let texts = ["1.5.0", "2026.12.1", "1.5.0.2301", "2301"];
    for (scheme, text) in SCHEMES.into_iter().zip(texts) {
        let version = Version::parse(scheme, text).expect("valid text for its scheme");
        assert_eq!(version.scheme(), scheme, "{text:?}");
    }
}

#[test]
fn version_parse_keeps_the_parsed_value() {
    assert_eq!(
        Version::parse(VersionScheme::Build, "007"),
        Ok(Version::Build(BuildNumber::new(7)))
    );
    assert_eq!(
        Version::parse(VersionScheme::Windows, "1.5.0.2301"),
        Ok(Version::Windows(WindowsVersion::new(1, 5, 0, 2301)))
    );
}

#[test]
fn version_equality_ignores_semver_build_metadata() {
    assert_eq!(
        Version::parse(VersionScheme::SemVer, "1.0.0+1"),
        Version::parse(VersionScheme::SemVer, "1.0.0+2")
    );
}

#[test]
fn version_of_the_same_text_under_different_schemes_is_not_equal() {
    let semver = Version::parse(VersionScheme::SemVer, "2026.12.1").expect("valid SemVer");
    let calver = Version::parse(VersionScheme::CalVer, "2026.12.1").expect("valid CalVer");
    assert_ne!(semver, calver);
}
