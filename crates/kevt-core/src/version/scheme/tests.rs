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

// try_cmp
fn parsed(scheme: VersionScheme, text: &str) -> Version {
    Version::parse(scheme, text).expect("valid text for its scheme")
}

#[test]
fn version_try_cmp_orders_within_one_scheme_in_both_directions() {
    use VersionScheme::{Build, CalVer, SemVer, Windows};
    use std::cmp::Ordering::{Equal, Less};

    let table = [
        (Build, "9", "10", Less),
        (Windows, "1.9.0.0", "1.10.0.0", Less),
        (CalVer, "2026.12.1", "2027.01.0", Less),
        (SemVer, "1.0.0-alpha", "1.0.0", Less),
        (SemVer, "1.0.0+1", "1.0.0+2", Equal),
    ];

    for (scheme, left, right, expected) in table {
        let (older, newer) = (parsed(scheme, left), parsed(scheme, right));
        assert_eq!(older.try_cmp(&newer), Ok(expected), "{left} with {right}");
        // Swapping the sides must reverse the answer.
        assert_eq!(
            newer.try_cmp(&older),
            Ok(expected.reverse()),
            "{right} with {left}"
        );
    }
}

#[test]
fn version_try_cmp_is_a_mismatch_exactly_when_the_schemes_differ() {
    // One version per scheme, so the two loops cover all 16 pairs.
    let versions = [
        parsed(VersionScheme::SemVer, "2026.12.1"),
        parsed(VersionScheme::CalVer, "2026.12.1"),
        parsed(VersionScheme::Windows, "2026.12.1.0"),
        parsed(VersionScheme::Build, "2026"),
    ];

    for left in &versions {
        for right in &versions {
            let expected = if left.scheme() == right.scheme() {
                Ok(std::cmp::Ordering::Equal)
            } else {
                Err(SchemeMismatch {
                    left: left.scheme(),
                    right: right.scheme(),
                })
            };
            assert_eq!(left.try_cmp(right), expected, "{left:?} with {right:?}");
        }
    }
}

// Display
/// The agreed table: (scheme, text parsed, text printed).
const PRINTED: [(VersionScheme, &str, &str); 11] = [
    (VersionScheme::Build, "007", "7"),
    (VersionScheme::Windows, "01.5.0.2301", "1.5.0.2301"),
    (VersionScheme::CalVer, "2026.07.1", "2026.07.1"),
    (VersionScheme::CalVer, "2026.07.007", "2026.07.7"),
    (VersionScheme::CalVer, "2026.12.1", "2026.12.1"),
    (VersionScheme::SemVer, "1.5.0", "1.5.0"),
    (VersionScheme::SemVer, "1.0.0-alpha.1", "1.0.0-alpha.1"),
    (VersionScheme::SemVer, "1.0.0+001", "1.0.0+001"),
    (
        VersionScheme::SemVer,
        "1.0.0-rc-1.2+sha.abc",
        "1.0.0-rc-1.2+sha.abc",
    ),
    // Three identifiers: a separator goes between every neighbouring pair.
    (VersionScheme::SemVer, "1.0.0-a.b.c", "1.0.0-a.b.c"),
    (VersionScheme::SemVer, "1.0.0+a.b.c", "1.0.0+a.b.c"),
];

#[test]
fn version_display_prints_the_agreed_text() {
    // Exact text, because `==` ignores build metadata and would not notice if
    // it were printed wrongly.
    let wrong: Vec<String> = PRINTED
        .into_iter()
        .filter_map(|(scheme, input, expected)| {
            let printed = parsed(scheme, input).to_string();
            (printed != expected)
                .then(|| format!("{scheme:?} {input}: expected {expected}, got {printed}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn version_display_output_parses_back_to_an_equal_version() {
    for (scheme, input, _) in PRINTED {
        let version = parsed(scheme, input);
        let printed = version.to_string();
        assert_eq!(
            Version::parse(scheme, &printed),
            Ok(version),
            "{input} printed as {printed}"
        );
    }
}

#[test]
fn version_scheme_display_uses_the_registration_names() {
    // `SCHEMES` is in this order: SemVer, CalVer, Windows, Build.
    let names = SCHEMES.map(|scheme| scheme.to_string());
    assert_eq!(names, ["semver", "calver", "windows", "build"]);
}

// FromStr
/// Texts every type is tried with, so each one sees both texts it accepts and
/// texts it rejects.
const TEXTS: [&str; 16] = [
    "",
    " ",
    "abc",
    "007",
    "2301",
    "+5",
    "99999999999999999999",
    "1.5.0",
    "01.0.0",
    "1.0.0+001",
    "1.0.0-alpha_1",
    "2026.12.1",
    "2026.7.1",
    "2026.13.1",
    "1.5.0.2301",
    "1..0.5",
];

/// Checks that `text.parse::<T>()` and the type's own `parse` agree on every
/// text. `T` stands for any version type: the bounds after `where` list what
/// the body needs from it.
fn assert_from_str_matches_parse<T>(parse: fn(&str) -> Result<T, VersionError>)
where
    T: std::str::FromStr<Err = VersionError> + std::fmt::Display,
{
    for text in TEXTS {
        // Compared as printed text, because `==` ignores SemVer build metadata.
        let through_trait = text.parse::<T>().map(|version| version.to_string());
        let direct = parse(text).map(|version| version.to_string());
        assert_eq!(through_trait, direct, "{text:?}");
    }
}

#[test]
fn build_number_from_str_matches_parse() {
    assert_from_str_matches_parse(BuildNumber::parse);
}

#[test]
fn windows_version_from_str_matches_parse() {
    assert_from_str_matches_parse(WindowsVersion::parse);
}

#[test]
fn calendar_version_from_str_matches_parse() {
    assert_from_str_matches_parse(CalendarVersion::parse);
}

#[test]
fn semantic_version_from_str_matches_parse() {
    assert_from_str_matches_parse(SemanticVersion::parse);
}

// Errors
#[test]
fn version_error_messages_are_lowercase_without_a_full_stop() {
    use VersionError::*;
    // The exact wording is free to change; the convention is not.
    for error in [
        Empty,
        NumberOutOfRange,
        NotParsable,
        WrongPartCount,
        InvalidLayout,
        InvalidCalendarValue,
        InvalidCharacter,
        LeadingZero,
    ] {
        // Compiles only if the type is a standard error.
        let message = (&error as &dyn std::error::Error).to_string();
        assert!(
            message.starts_with(char::is_lowercase) && !message.ends_with('.'),
            "{error:?}: {message:?}"
        );
    }
}

#[test]
fn scheme_mismatch_message_names_the_left_scheme_then_the_right() {
    let error = SchemeMismatch {
        left: VersionScheme::SemVer,
        right: VersionScheme::CalVer,
    };
    let message = (&error as &dyn std::error::Error).to_string();
    let (left, right) = (message.find("semver"), message.find("calver"));
    assert!(left.is_some() && left < right, "{message:?}");
}
