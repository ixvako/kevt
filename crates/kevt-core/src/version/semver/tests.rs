//! Unit tests for [`SemanticVersion`].
//!
//! The rules they encode, with every accepted and rejected case, are in
//! `docs/semver-support.md`. Sections, in order: `parse` (valid and rejected
//! text), ordering and equality, precedence chains, matrix tests, exhaustive
//! tests over short texts, and odd input.

use super::*;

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

// SemanticVersion: precedence chains.
// Every pair in a chain is checked, not just neighbours, so a chain also
// proves the ordering is transitive for those values.
fn assert_chain_is_strictly_increasing(chain: &[&str]) {
    for (index, older) in chain.iter().enumerate() {
        for newer in &chain[index + 1..] {
            assert_older(older, newer);
        }
    }
}

#[test]
fn semver_orders_the_specification_precedence_chain() {
    // The example from the SemVer 2.0.0 specification, section 11.
    assert_chain_is_strictly_increasing(&[
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ]);
}
#[test]
fn semver_orders_the_specification_core_chain() {
    // The specification's example for the numeric core: 1.0.0 < 2.0.0 < 2.1.0 < 2.1.1.
    assert_chain_is_strictly_increasing(&["1.0.0", "2.0.0", "2.1.0", "2.1.1"]);
}
#[test]
fn semver_orders_number_then_text_prerelease_chain() {
    // Mixes the rules: a shorter list first, a number before text, and a
    // release last. `1.beta` has a number first and text second.
    assert_chain_is_strictly_increasing(&[
        "1.5.0-1",
        "1.5.0-1.beta",
        "1.5.0-2",
        "1.5.0-alpha",
        "1.5.0",
    ]);
}

// SemanticVersion::parse: cases added after the first table, approved by the developer.
#[test]
fn semver_parse_reports_leading_zero_in_first_part_before_bad_second_part() {
    // Problems are reported left to right: the first part's leading zero
    // comes before the second part's letter.
    assert!(matches!(
        SemanticVersion::parse("01.x.0"),
        Err(VersionError::LeadingZero)
    ));
}
#[test]
fn semver_parse_reports_bad_character_before_leading_zero_in_the_same_part() {
    // `0x` starts with a zero, but the real problem is the letter: the
    // character check comes before the leading-zero check.
    assert!(matches!(
        SemanticVersion::parse("0x.0.0"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn semver_parse_reports_prerelease_problem_before_build_problem() {
    assert!(matches!(
        SemanticVersion::parse("1.0.0-01+a..b"),
        Err(VersionError::LeadingZero)
    ));
}
#[test]
fn semver_parse_rejects_empty_build_after_valid_prerelease() {
    assert!(matches!(
        SemanticVersion::parse("1.0.0-a+"),
        Err(VersionError::Empty)
    ));
}
#[test]
fn semver_parse_treats_digits_followed_by_letter_as_text_even_if_too_large() {
    // "All digits" is decided before the number is parsed, so this is valid
    // text rather than an overflow. As text it sorts after any number.
    assert_older("1.0.0-1", "1.0.0-99999999999999999999a");
}
#[test]
fn semver_orders_number_before_text_in_the_middle_of_a_list() {
    assert_older("1.0.0-alpha.1", "1.0.0-alpha.beta");
}

// SemanticVersion: matrix tests.
//
// One hand-written list of versions in strictly increasing order is the
// "answer key". Every pair from it is compared, so a single list checks
// 625 pairs. If `cmp` ever breaks a law the standard library relies on
// (a < b and b < c must give a < c, a.cmp(b) must be the reverse of
// b.cmp(a), and so on), some pair will disagree with the key.
//
// The list is written to hit each rule at least once: numbers compared as
// numbers (`1.9.0` < `1.10.0`), pre-release before release, number before
// text, ASCII case order, a shorter list before a longer one, and a
// hyphen inside an identifier (`alpha-1` is longer than `alpha`).
const ASCENDING: &[&str] = &[
    "0.0.0",
    "0.0.1",
    "0.1.0",
    "1.0.0-0",
    "1.0.0-1",
    "1.0.0-2",
    "1.0.0-10",
    "1.0.0-0a",
    "1.0.0-Alpha",
    "1.0.0-alpha",
    "1.0.0-alpha.1",
    "1.0.0-alpha.beta",
    "1.0.0-alpha-1",
    "1.0.0-beta",
    "1.0.0-beta.2",
    "1.0.0-beta.11",
    "1.0.0-rc.1",
    "1.0.0",
    "1.0.1",
    "1.1.0",
    "1.9.0",
    "1.10.0",
    "2.0.0-alpha",
    "2.0.0",
    "10.0.0",
];

#[test]
fn semver_matrix_orders_every_pair_like_the_known_order() {
    for (left_index, left_text) in ASCENDING.iter().enumerate() {
        for (right_index, right_text) in ASCENDING.iter().enumerate() {
            let (left, right) = (semver(left_text), semver(right_text));
            // The answer key: the position in the list.
            let expected = left_index.cmp(&right_index);
            let pair = format!("{left_text} against {right_text}");
            assert_eq!(left.cmp(&right), expected, "cmp: {pair}");
            assert_eq!(
                left.partial_cmp(&right),
                Some(expected),
                "partial_cmp: {pair}"
            );
            assert_eq!(left == right, expected == Ordering::Equal, "==: {pair}");
        }
    }
}

#[test]
fn semver_matrix_build_metadata_never_changes_the_order_of_any_pair() {
    // Different build texts on each side, including leading zeros, a hyphen,
    // a dot and a number too large for a u64.
    let builds = ["+a", "+0", "+001", "+x.y-z", "+99999999999999999999"];
    for (left_index, left_text) in ASCENDING.iter().enumerate() {
        for (right_index, right_text) in ASCENDING.iter().enumerate() {
            for left_build in builds {
                for right_build in builds {
                    let left = semver(&format!("{left_text}{left_build}"));
                    let right = semver(&format!("{right_text}{right_build}"));
                    assert_eq!(
                        left.cmp(&right),
                        left_index.cmp(&right_index),
                        "{left_text}{left_build} against {right_text}{right_build}"
                    );
                }
            }
        }
    }
}

#[test]
fn semver_matrix_every_prerelease_is_older_than_its_release() {
    let cores = ["0.0.0", "1.0.0", "1.2.3", "18446744073709551615.0.0"];
    let prereleases = [
        "0",
        "a",
        "-",
        "0a",
        "alpha.1",
        "1.beta",
        "99999999999999999999a",
    ];
    for core in cores {
        for prerelease in prereleases {
            assert_older(&format!("{core}-{prerelease}"), core);
        }
    }
}

#[test]
fn semver_sorting_a_reversed_list_restores_the_known_order() {
    // `sort` only works if `Ord` is a consistent total order. The index is
    // carried along so the result can be checked without printing versions.
    let mut versions: Vec<(SemanticVersion, usize)> = ASCENDING
        .iter()
        .enumerate()
        .rev()
        .map(|(index, text)| (semver(text), index))
        .collect();
    versions.sort();
    let indices: Vec<usize> = versions.iter().map(|(_, index)| *index).collect();
    let expected: Vec<usize> = (0..ASCENDING.len()).collect();
    assert_eq!(indices, expected);
}

#[test]
fn semver_max_picks_the_newest_of_a_shuffled_list() {
    let newest = ASCENDING
        .iter()
        .rev()
        .step_by(2)
        .chain(ASCENDING.iter().step_by(2))
        .map(|text| semver(text))
        .max();
    assert_eq!(newest, Some(semver("10.0.0")));
}

#[test]
fn semver_versions_differing_only_in_build_metadata_are_one_entry_in_a_set() {
    // A `BTreeSet` finds duplicates with `cmp`. If `==` and `cmp` disagreed
    // about build metadata, the set would hold two entries.
    let mut set = std::collections::BTreeSet::new();
    set.insert(semver("1.0.0+a"));
    set.insert(semver("1.0.0+b"));
    set.insert(semver("1.0.0"));
    assert_eq!(set.len(), 1);
}

// SemanticVersion: exhaustive tests over short texts.
//
// Instead of picking examples, these try EVERY text up to a length, built
// from a tiny alphabet chosen to hit the interesting characters: two
// digits (so `0` and `1`, which give leading zeros), a letter, and the
// three separators `.`, `-`, `+`. With 6 characters and a length of 7 that
// is 335,923 texts, which takes well under a second.

/// Calls `check` with every text of up to `max_length` characters made
/// from `alphabet`, shortest first.
fn for_every_text(alphabet: &[char], max_length: usize, mut check: impl FnMut(&str)) {
    for length in 0..=max_length {
        let combinations = alphabet.len().pow(length as u32);
        for mut number in 0..combinations {
            // Read `number` as a number written in base `alphabet.len()`:
            // each digit of it picks one character of the text.
            let mut text = String::with_capacity(length);
            for _ in 0..length {
                text.push(alphabet[number % alphabet.len()]);
                number /= alphabet.len();
            }
            check(&text);
        }
    }
}

/// A second, deliberately simple opinion on whether `text` is valid SemVer
/// for kevt, written separately from `parse` so that one bug is unlikely to
/// appear in both. It only says yes or no, with no error kinds, and only
/// handles texts short enough that no number can overflow a `u64`.
///
/// It shares one idea with `parse`, the split at the first `+` and then
/// the first `-`, because that is part of the specification of the format.
fn reference_says_valid(text: &str) -> bool {
    // A number: digits only, and no leading zero unless it is exactly "0".
    fn is_number(part: &str) -> bool {
        !part.is_empty()
            && part.chars().all(|c| c.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    }
    // An identifier: not empty, and only 0-9, A-Z, a-z and `-`.
    fn is_identifier(part: &str) -> bool {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }

    let (rest, build) = match text.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (text, None),
    };
    let (core, prerelease) = match rest.split_once('-') {
        Some((core, prerelease)) => (core, Some(prerelease)),
        None => (rest, None),
    };

    let core_parts: Vec<&str> = core.split('.').collect();
    let core_ok = core_parts.len() == 3 && core_parts.iter().all(|part| is_number(part));
    // In a pre-release, an identifier of only digits is a number, so it
    // must follow the number rules. Any other identifier is just text.
    let prerelease_ok = prerelease.is_none_or(|text| {
        text.split('.').all(|part| {
            is_identifier(part) && (!part.chars().all(|c| c.is_ascii_digit()) || is_number(part))
        })
    });
    let build_ok = build.is_none_or(|text| text.split('.').all(is_identifier));

    core_ok && prerelease_ok && build_ok
}

const SHORT_TEXT_ALPHABET: [char; 6] = ['0', '1', 'a', '.', '-', '+'];
const SHORT_TEXT_MAX_LENGTH: usize = 7;

#[test]
fn semver_parse_agrees_with_a_simple_reference_for_every_short_text() {
    // Catches both mistakes: a text `parse` accepts but should not (leading
    // zeros, empty identifiers, stray separators), and one it rejects but
    // should accept. Panics inside `parse` would also fail here.
    for_every_text(&SHORT_TEXT_ALPHABET, SHORT_TEXT_MAX_LENGTH, |text| {
        assert_eq!(
            SemanticVersion::parse(text).is_ok(),
            reference_says_valid(text),
            "parse and the reference disagree about {text:?}"
        );
    });
}

#[test]
fn semver_adding_build_metadata_to_any_valid_short_text_changes_nothing() {
    for_every_text(&SHORT_TEXT_ALPHABET, SHORT_TEXT_MAX_LENGTH, |text| {
        // Only texts without a build part of their own can take another one.
        if text.contains('+') {
            return;
        }
        if let Ok(plain) = SemanticVersion::parse(text) {
            let with_build = SemanticVersion::parse(&format!("{text}+b"))
                .expect("adding a valid build part keeps a valid text valid");
            assert_eq!(plain, with_build, "{text:?}");
        }
    });
}

#[test]
fn semver_every_pair_of_valid_short_texts_compares_both_ways_consistently() {
    let mut versions = Vec::new();
    for_every_text(&SHORT_TEXT_ALPHABET, SHORT_TEXT_MAX_LENGTH, |text| {
        if let Ok(version) = SemanticVersion::parse(text) {
            versions.push(version);
        }
    });
    // Antisymmetry: swapping the two sides must reverse the answer.
    for left in &versions {
        for right in &versions {
            assert_eq!(left.cmp(right), right.cmp(left).reverse());
            assert_eq!(left == right, left.cmp(right) == Ordering::Equal);
        }
    }
}

// SemanticVersion::parse: odd input must give an error or a value, never a crash.
#[test]
fn semver_parse_never_panics_on_odd_text() {
    let huge_number = "9".repeat(100_000);
    let huge_core = format!("{huge_number}.0.0");
    let huge_identifier = format!("1.0.0-{}", "a".repeat(100_000));
    let many_identifiers = format!("1.0.0-{}", vec!["1"; 10_000].join("."));
    let many_dots = ".".repeat(100_000);
    let texts = [
        "\0",
        "1.0.0\0",
        "1.0.0-\0",
        "1.0.0+\u{10FFFF}",
        "🦀",
        "1.0.0-🦀",
        "1.0.0+🦀",
        "\n1.0.0",
        "1.0.0\n",
        "1.0.0 ",
        "...",
        "---",
        "+++",
        "-+",
        "+-",
        huge_core.as_str(),
        huge_identifier.as_str(),
        many_identifiers.as_str(),
        many_dots.as_str(),
    ];
    for text in texts {
        // Only "does not crash" matters here: either result is acceptable.
        let _ = SemanticVersion::parse(text);
    }
}

#[test]
fn semver_parse_rejects_non_ascii_digits_in_core() {
    // Arabic-Indic digits are digits to Unicode, but SemVer allows `0-9` only.
    assert!(matches!(
        SemanticVersion::parse("١.٠.٠"),
        Err(VersionError::NotParsable)
    ));
}
#[test]
fn semver_parse_rejects_non_ascii_digits_in_prerelease() {
    assert!(matches!(
        SemanticVersion::parse("1.0.0-٣"),
        Err(VersionError::InvalidCharacter)
    ));
}
