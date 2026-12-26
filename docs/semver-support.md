# SemVer support in `kevt-core`

What `SemanticVersion` accepts, rejects and how it orders versions. This is the table the `semver_*` unit tests in `crates/kevt-core/src/version/semver/tests.rs` encode, and the starting point for extending SemVer support later. The scheme itself was decided in [ADR 0003](decisions/0003-fixed-version-schemes.md); the contract other implementations follow is in [`spec/feed.md`](spec/feed.md).

kevt follows the [SemVer 2.0.0 specification](https://semver.org) strictly, with these decisions:

| Decision | Choice |
|---|---|
| Leading zeros in numbers (`01.0.0`, `1.0.0-01`) | Rejected, as the specification says |
| Text identifier comparison | Case-sensitive ASCII order, as the specification says (`Alpha` is older than `alpha`). Case-insensitive comparison is deferred |
| Build metadata (`+...`) | Fully validated and stored, but ignored when comparing. It plays no part in deciding upgrade or downgrade |
| Lenient input (`v1.2.3`, `1.2`) | Rejected |
| Number size | `u64` for every number. Larger values are `NumberOutOfRange` |
| Printing (`Display`) | The parsed text exactly, including build metadata |
| Ranges (`^1.2`, `~1.2`), bump helpers, `serde` | Not provided |

## Types

- `SemanticVersion { major, minor, patch: u64, prerelease: Vec<PreReleaseIdentifier>, build_metadata: Vec<String> }`
- `PreReleaseIdentifier` is `Numeric(u64)` or `AlphaNumeric(String)`, the specification's terms. `Numeric` is declared **first**, so derived ordering puts numeric identifiers before alphanumeric ones. Do not reorder.
- `parse` is the only way to build a value, so every value has been validated.
- `PartialEq`, `Eq`, `PartialOrd` and `Ord` are written by hand, with `eq` and `partial_cmp` going through `cmp`, so build metadata is excluded from `==` as well.

## Parsing

### Order of checks

Errors are reported in the order the checks run, so the first problem wins: the core, then the pre-release, then the build metadata.

| Step | Check | Error |
|---|---|---|
| 1 | The text is empty | `Empty` |
| 2 | Split at the **first** `+`. Before it is the rest, after it is the build text | n/a |
| 3 | Split the rest at the **first** `-`. Before it is the core, after it is the pre-release text | n/a |
| 4 | The core is empty (the text starts with `-` or `+`) | `NotParsable` |
| 5 | The core does not have exactly 3 parts split on `.` | `WrongPartCount` |
| 6 | Each core part, left to right (below) | varies |
| 7 | If a `-` was found, the pre-release text (below) | varies |
| 8 | If a `+` was found, the build text (below) | varies |

A marker that is present with nothing after it (`1.0.0-`, `1.0.0+`) is an error. A marker that is absent is not. In code this is `Some("")` versus `None`.

### Core parts (major, minor, patch)

Each part is checked completely before the next part, left to right. Within one part, in this order:

| Check | Example | Error |
|---|---|---|
| The part is empty | `1..0` | `Empty` |
| Any character is not `0-9` (letters, spaces, `v`, signs) | `1.x.0`, `v1.0.0`, ` 1.0.0` | `NotParsable` |
| More than one digit and starts with `0` | `01.0.0` | `LeadingZero` |
| The value does not fit in a `u64` | `99999999999999999999.0.0` | `NumberOutOfRange` |
| Otherwise | `0.0.0`, `1.5.0` | valid |

Because each part is finished before the next, `01.x.0` is `LeadingZero` (the first part's problem), not `NotParsable`. This is implemented by `parse_core_part`, and the test `semver_parse_reports_leading_zero_in_first_part_before_bad_second_part` covers it.

Within one part the non-digit check comes first, so `0x.0.0` is `NotParsable`: the letter is the real problem, not the leading zero. This is implemented by `parse_core_part`, and the test `semver_parse_reports_bad_character_before_leading_zero_in_the_same_part` covers it.

### Pre-release (text after the first `-`)

Split on `.` into identifiers. Checked in this order, per identifier, left to right:

| Check | Example | Result |
|---|---|---|
| The whole pre-release text is empty | `1.0.0-` | `Empty` |
| The identifier is empty | `1.0.0-a..b` | `Empty` |
| Any character is not `0-9`, `A-Z`, `a-z` or `-` (ASCII only) | `1.0.0-é`, `1.0.0-a_b`, `1.0.0-a b` | `InvalidCharacter` |
| All digits, more than one digit, starts with `0` | `1.0.0-01`, `1.0.0-00` | `LeadingZero` |
| All digits but too big for a `u64` | `1.0.0-99999999999999999999` | `NumberOutOfRange` |
| All digits, fits | `1.0.0-0`, `1.0.0-2` | `Numeric(n)` |
| Anything else, including digits mixed with letters or hyphens | `0a`, `alpha-1`, `alpha` | `AlphaNumeric(s)` |

`alpha-1` is **one** `AlphaNumeric` identifier, because only `.` separates identifiers. "All digits" is decided before the number is parsed, so `99999999999999999999a` is valid text, not an overflow.

### Build metadata (text after the first `+`)

Split on `.` into identifiers, each stored as a `String`.

| Check | Example | Result |
|---|---|---|
| The whole build text is empty | `1.0.0+` | `Empty` |
| The identifier is empty | `1.0.0+a..b` | `Empty` |
| Any character is not `0-9`, `A-Z`, `a-z` or `-` | `1.0.0+a_b`, `1.0.0+a+b` | `InvalidCharacter` |
| Otherwise, including leading zeros and any number of digits | `+001`, `+99999999999999999999` | valid |

The second `+` in `1.0.0+a+b` lands in the build text, because the text is split at the first `+`, so it is an invalid character.

### Accepted examples

| Input | Result |
|---|---|
| `1.5.0` | 1, 5, 0, no pre-release |
| `0.0.0` | valid: a lone `0` is not a leading zero |
| `1.0.0-alpha.1` | pre-release `[AlphaNumeric(alpha), Numeric(1)]` |
| `1.0.0-0` | pre-release `[Numeric(0)]` |
| `1.0.0-0a` | `[AlphaNumeric(0a)]`: not all digits, so no leading-zero rule |
| `1.0.0-alpha-1` | `[AlphaNumeric(alpha-1)]` |
| `1.0.0+build.5` | valid, build kept |
| `1.0.0+001` | valid: leading zeros are allowed in build metadata |
| `1.0.0-rc.1+sha.abc` | valid, both parts |

### Rejected examples

| Input | Error |
|---|---|
| `""` | `Empty` |
| `1.0`, `1.0.0.0` | `WrongPartCount` |
| `1..0` | `Empty` |
| `1.x.0`, `v1.0.0`, ` 1.0.0` | `NotParsable` |
| `-1.0.0`, `+1.0.0` | `NotParsable` (no core before the marker) |
| `01.0.0` | `LeadingZero` |
| `1.0.0-01`, `1.0.0-00` | `LeadingZero` |
| `99999999999999999999.0.0` | `NumberOutOfRange` |
| `1.0.0-99999999999999999999` | `NumberOutOfRange` |
| `1.0.0-`, `1.0.0+` | `Empty` |
| `1.0.0-a..b`, `1.0.0+a..b` | `Empty` |
| `1.0.0-é`, `1.0.0-a_b`, `1.0.0-a b` | `InvalidCharacter` |
| `1.0.0+a+b`, `1.0.0+a_b` | `InvalidCharacter` |

## Ordering

Compare in this order and stop at the first difference:

| Step | Rule | Example |
|---|---|---|
| 1 | `major`, then `minor`, then `patch`, as numbers | `1.9.0 < 1.10.0` |
| 2 | No pre-release is **newer** than any pre-release | `1.0.0-alpha < 1.0.0` |
| 3 | Both have pre-releases: compare identifiers left to right | |
| 3a | `Numeric` against `Numeric`: by value | `beta.2 < beta.11` |
| 3b | `AlphaNumeric` against `AlphaNumeric`: byte by byte, ASCII, **case-sensitive** | `Alpha < alpha` |
| 3c | `Numeric` against `AlphaNumeric`: the numeric one is smaller | `1 < alpha` |
| 3d | All shared identifiers equal: the shorter list is older | `alpha < alpha.1` |
| 4 | **`build_metadata` is never looked at** | `1.0.0+1 == 1.0.0+2` |

### Ordering examples

| Left | Right | Result |
|---|---|---|
| `1.9.0` | `1.10.0` | older (numbers, not text) |
| `1.0.9` | `1.0.10` | older |
| `1.99.99` | `2.0.0` | older (major beats minor and patch) |
| `1.1.99` | `1.2.0` | older (minor beats patch) |
| `1.0.0-alpha` | `1.0.0` | older |
| `1.9.9` | `2.0.0-alpha` | older (the core is compared first) |
| `1.0.0-1` | `1.0.0-alpha` | older (a number is smaller than text) |
| `1.0.0-alpha` | `1.0.0-alpha.1` | older (the shorter list is older) |
| `1.0.0-beta.2` | `1.0.0-beta.11` | older (numeric comparison) |
| `1.0.0-Alpha` | `1.0.0-alpha` | older (case-sensitive ASCII) |
| `1.5.0` | `1.5.0` | equal |
| `1.0.0+1` | `1.0.0+2` | equal |
| `1.0.0-rc.1+a` | `1.0.0-rc.1+b` | equal |
| `1.0.0` | `1.0.0+build.5` | equal |

The precedence chain from the specification (tested, see below):

```
1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0-rc.1 < 1.0.0
```

## Cases added after the first table

Approved by the developer and covered by tests:

| Case | Result | Test |
|---|---|---|
| `01.x.0` | `LeadingZero` | `semver_parse_reports_leading_zero_in_first_part_before_bad_second_part` |
| `0x.0.0` | `NotParsable` | `semver_parse_reports_bad_character_before_leading_zero_in_the_same_part` |
| `1.0.0-01+a..b` | `LeadingZero` | `semver_parse_reports_prerelease_problem_before_build_problem` |
| `1.0.0-a+` | `Empty` | `semver_parse_rejects_empty_build_after_valid_prerelease` |
| `1.0.0-99999999999999999999a` | valid, `AlphaNumeric`, sorts after any number | `semver_parse_treats_digits_followed_by_letter_as_text_even_if_too_large` |
| `1.0.0-alpha.1` against `1.0.0-alpha.beta` | older | `semver_orders_number_before_text_in_the_middle_of_a_list` |

Precedence chains (every pair is checked, not only neighbours):

- `semver_orders_the_specification_precedence_chain`: the specification's pre-release example.
- `semver_orders_the_specification_core_chain`: `1.0.0 < 2.0.0 < 2.1.0 < 2.1.1`.
- `semver_orders_number_then_text_prerelease_chain`: `1.5.0-1 < 1.5.0-1.beta < 1.5.0-2 < 1.5.0-alpha < 1.5.0`.

## Where to start when extending

- **Case-insensitive pre-release text:** `parse_prerelease` (lowercase the `AlphaNumeric`) or a manual `Ord` on `PreReleaseIdentifier`. Update ADR 0003 and `spec/feed.md`.
- **Build metadata in ordering:** `cmp` and `eq`. `build_metadata` is already stored.
- **Lenient input:** decide in an ADR first, then `parse`.
- **Ranges:** a new type, not a mode of `SemanticVersion`.
