use super::{Sha256, Sha256Error};

const LOWER_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const UPPER_HEX: &str = "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF";
const MIXED_HEX: &str = "0123456789AbCdEf0123456789aBcDeF0123456789ABCDEF0123456789abcdef";

// Lowercase, uppercase and mixed-case 64-char hex must all parse to the same
// 32 bytes and format back as lowercase hex.
#[test]
fn sha256_parse_accepts_and_normalises_hex_case() {
    let lower = Sha256::parse(LOWER_HEX).expect("valid lowercase hex");
    let upper = Sha256::parse(UPPER_HEX).expect("valid uppercase hex");
    let mixed = Sha256::parse(MIXED_HEX).expect("valid mixed-case hex");

    assert_eq!(lower, upper);
    assert_eq!(lower, mixed);
    assert_eq!(lower.to_string(), LOWER_HEX);
    assert_eq!(upper.to_string(), LOWER_HEX);
    assert_eq!(mixed.to_string(), LOWER_HEX);
}

// Verifies the decoded byte values match the input hex pairs in order.
#[test]
fn sha256_as_bytes_matches_decoded_hex() {
    let digest = Sha256::parse(LOWER_HEX).expect("valid hex");
    let bytes = digest.as_bytes();
    assert_eq!(bytes[0], 0x01);
    assert_eq!(bytes[1], 0x23);
    assert_eq!(bytes[7], 0xef);
    assert_eq!(bytes[31], 0xef);
}

// Wrong lengths, non-hex characters, signs and whitespace must all fail.
// Checking "+0..." specifically guards against u8::from_str_radix accepting '+'.
#[test]
fn sha256_parse_rejects_invalid_inputs() {
    let too_short = "a".repeat(63);
    let too_long = "a".repeat(65);
    let non_hex = format!("g{}", "a".repeat(63));
    let with_plus = format!("+{}", "a".repeat(63));
    let with_space = format!(" {}", "a".repeat(63));

    for invalid in [
        "",
        too_short.as_str(),
        too_long.as_str(),
        non_hex.as_str(),
        with_plus.as_str(),
        with_space.as_str(),
    ] {
        assert_eq!(
            Sha256::parse(invalid),
            Err(Sha256Error),
            "{invalid:?} should be rejected"
        );
    }
}

// Ensures serde decodes from JSON string via TryFrom<String> and encodes back
// as a lowercase hex string via From<Sha256> for String (not an array of ints).
#[test]
fn sha256_serde_normalises_and_round_trips_as_string() {
    let quoted_upper = format!("\"{UPPER_HEX}\"");
    let quoted_lower = format!("\"{LOWER_HEX}\"");

    let parsed: Sha256 = serde_json::from_str(&quoted_upper).expect("valid sha256 json");
    let json = serde_json::to_string(&parsed).expect("serialize sha256");
    assert_eq!(json, quoted_lower);

    assert!(serde_json::from_str::<Sha256>(r#""""#).is_err());
    assert!(serde_json::from_str::<Sha256>(r#""not-hex""#).is_err());
    assert!(serde_json::from_str::<Sha256>("[0,1,2]").is_err());
}

// Ensures Display prints the expected error message.
#[test]
fn sha256_error_display_names_sha256() {
    assert_eq!(Sha256Error.to_string(), "invalid sha256");
}
