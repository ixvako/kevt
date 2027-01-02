# Rust learning progress

kevt is also its author's way of learning Rust in public (see [`../../AGENTS.md`](../../AGENTS.md), section 3). This file records that progress from evidence in the code. AI agents keep it up to date; the developer can correct it at any time.

## Levels

| Level | Meaning |
|---|---|
| `not started` | Not yet met in kevt work |
| `introduced` | Explained or seen in an example; not yet written in kevt code |
| `guided` | Written in kevt code, with hints or corrections needed |
| `independent` | Written correctly in kevt code without prompting, more than once, and the developer can explain why Rust requires it |

## Concepts

The order roughly follows the [roadmap](../roadmap.md) milestones.

| Concept | Milestone | Level | Evidence (latest) |
|---|---|---|---|
| Cargo, workspaces, crates versus modules | M0 | guided | 2026-12-19: wrote the workspace manifest from a template and added `kevt-core` |
| Ownership, moves and borrowing | M1 | guided | 2026-12-20: hit a use-after-move (E0382) with `max`; derived `Copy` after explanation |
| Structs, enums and pattern matching | M1 | guided | 2026-12-26: wrote `Version` with data-carrying variants and exhaustive `match`es without prompting on the arms; 2026-12-25: wrote `PreReleaseIdentifier` with data-carrying variants (`Number(u64)`, `Text(String)`) and used `Option` for "marker present or not" after a correction; earlier: error enum, nested `match`, `matches!` |
| Newtypes and making invalid states unrepresentable | M1 | guided | 2026-12-19: wrote `BuildNumber(u64)` with a private field, with guidance |
| Traits and generics (static dispatch) | M1 | guided | 2026-12-25: wrote `PartialEq`, `Eq`, `PartialOrd` and `Ord` by hand for `SemanticVersion`, with `eq` and `partial_cmp` through `cmp`, from an example; earlier: derived six traits, `parse::<u64>`, `u16::try_from`; has not yet written a trait of their own or a generic function |
| Trait objects (`dyn Trait`) and when to use them | M1 | not started | |
| Error design: `Result`, `?`, `thiserror` | M1 | guided | 2026-12-22: wrote `VersionError`, mapped four failure cases to variants with reasons, used `?` in `parse` and `parse_part`; `thiserror` and `Display` not met yet |
| serde and data modelling | M1 | guided | 2026-12-29: wrote `Channel` and `ChannelError` with `#[serde(try_from = "String")]`, `TryFrom<String>`, `Display` and `Error`, and re-exported `ArtifactKind`, `Channel` and `ChannelError` in `lib.rs` |
| Lifetimes in function signatures and structs | M1 | not started | |
| Testing: unit, property and matrix tests | M1 | guided | 2026-12-25: agent-written tests from an agreed table (46 for SemVer) caught three of the developer's parse bugs; the developer has not yet written the spec precedence chain test or any property test; earlier: 25 unit tests from a table, which caught the `parts[0]` bug |
| Visibility and public API design, semver | M1 | guided | 2026-12-25: decided unprompted that `SemanticVersion::new` should be private so `parse` is the only entry point, and made it so; earlier: private field and `pub use` re-export |
| Iterators and closures | M1 | introduced | 2026-12-22: used `split('.').collect()` from an example; closures not met |
| Async with tokio, `Send` and `Sync` | M2 | not started | |
| Shared state: `Arc`, `Mutex`, channels | M2 | not started | |
| Platform code with `#[cfg]` | M2 | not started | |
| `unsafe` and FFI boundaries (Windows APIs) | M2 | not started | |
| Fault-injection and integration testing | M2 | not started | |
| Protocol versioning and API stability | M3 | not started | |
| CLI design with clap | M3 | not started | |
| Performance reasoning: allocation, cloning, profiling | M3+ | not started | |

## Advanced-level criteria

The agent tells the developer they have reached an advanced level only when **all** of these hold:

1. Every concept above is `independent`.
2. Over the last several substantial reviews, the developer's code needed no corrections to ownership design, error handling or API shape: only style or domain feedback.
3. The developer regularly spots Rust-specific problems (needless `.clone()`, a lifetime that is too broad, a missing `Send` bound) before the agent does.
4. The developer can design a new crate's public API and justify each `pub` item, trait boundary and error type.
5. The developer has written and explained at least one piece of correct `unsafe` or FFI code, with its safety invariants documented.

When they hold, the agent says so, with the evidence, and recommends which tutor-mode rules to relax. The developer decides.

## Log

Newest first. One dated entry per session: what was written, concepts exercised, what needed correcting, what was done unaided.

<!-- Example:
### 2027-01-10
- Wrote `Version` parsing in `kevt-core`.
- Concepts: enums, `Result`, `thiserror`.
- Corrected: used `String` errors at first; moved to a typed `VersionError` after review.
- Unaided: derived `Ord` correctly and explained why `PartialOrd` alone was not enough.
-->

### 2027-01-03 (resolved feed structs)
- Added `Hash` derive to `AppId`, wrote `Release`, `FeedApp`, `FeedPayload` and `ResolvedFeed` in `feed/resolve.rs`, and re-exported them through `feed.rs` and `lib.rs`.
- Concepts: deriving `Hash` for `HashSet` keys, separating raw wire structs from validated domain structs.
- Corrected (flagged for next step): four field names differ from `RawFeedApp`/`RawFeedPayload` (`app_id` vs `id`, `expired_at` vs `expires_at`, `app` vs `apps`, `rejected_release` vs `rejected_releases`).
- Unaided: added `Hash` to `AppId` and wired all four structs and re-exports cleanly.

### 2027-01-02 (feed resolution error types)
- Wrote `FeedResolverError`, `ReleaseRejectReason` and `RejectedRelease` (all `#[non_exhaustive]`, with `Display` and `std::error::Error`) in `feed/error.rs`, re-exported through `feed.rs` and `lib.rs`.
- Concepts: data-carrying error enums wrapping existing error types (`VersionError`), `#[non_exhaustive]` on error structs and enums.
- Corrected: `UnsupportedFeedVersion` initially wrapped `FeedVersionError` instead of `FeedVersion` (the version parsed validly; its major number is what's unsupported), and `RejectedRelease` was missing `raw_version: String`. Both fixed right after review.
- Unaided: wrote all three error types, `Display` impls, `Error` impls and re-exports cleanly on the first attempt.

### 2027-01-02 (`RawFeedApp` and `RawFeedPayload`)
- Wrote `RawFeedApp` and `RawFeedPayload` with `#[serde(deny_unknown_fields)]` in `feed/payload.rs`, completing the wire-layer feed payload types, and re-exported both through `feed.rs` and `lib.rs`.
- Concepts: composing nested structs and `Vec<T>` with `serde`.
- Corrected: nothing.
- Unaided: wrote both structs and all re-exports cleanly on the first attempt.

### 2027-01-01 (`RawRelease`)
- Wrote `RawRelease` with `#[serde(deny_unknown_fields)]` and `#[serde(default)]` on `min_downgrade_version` in `feed/releases/release.rs`, re-exported through `releases.rs`, `feed.rs` and `lib.rs`.
- Concepts: field-level vs struct-level `#[serde(default)]`, `Option<String>` for omitted/null JSON fields.
- Corrected: initially put `#[serde(default)]` on the struct instead of the `min_downgrade_version` field; moved it right after review.
- Unaided: wired all fields, types, `deny_unknown_fields` and re-exports cleanly.

### 2027-01-01 (`Artifact`)
- Wrote `Artifact` (`locator`, `sha256: Sha256`, `size: NonZeroU64`, `kind: ArtifactKind`) with `#[serde(deny_unknown_fields)]` in `feed/releases/artifact.rs`, and re-exported it through `releases.rs`, `feed.rs` and `lib.rs`.
- Concepts: composing validated newtypes in a struct, `std::num::NonZeroU64`, `#[serde(deny_unknown_fields)]`.
- Corrected: nothing.
- Unaided: wrote `Artifact` cleanly on the first attempt and asked whether a composite struct needs its own `parse` method.

### 2027-01-01 (`UtcTimestamp`)
- Wrote `UtcTimestamp` (6 fields, `Ord` derived from field order), `UtcTimestampError` (`#[non_exhaustive]` enum), `parse` with Gregorian leap-year rules, `parse_digits_u16`/`parse_digits_u8`, getters, `Display`, `From<UtcTimestamp> for String` and `TryFrom<String>` in `feed/timestamp.rs` and `feed/error.rs`, re-exported through `feed.rs` and `lib.rs`.
- Concepts: fixed-width ASCII slicing (`&text[start..end]` vs unsized `str`), `#[non_exhaustive]` error enums, byte/digit validation before `.parse()`.
- Corrected: date separators initially checked `':'` instead of `'-'`, redundant early `contains('T')`/`contains('Z')` check, missing ASCII-digit checks (caught by `+`-sign tests), and `unused_parens` warnings on `match` arms. All fixed after review.
- Unaided: designed the typed `UtcTimestampError` enum, exact leap-year logic, field ordering for chronological `Ord`, getters and all re-exports.

### 2026-12-31 (`FeedVersion`)
- Wrote `FeedVersion` (`major: u16`, `minor: u16`), `FeedVersionError`, `parse`, `Display`, `From<FeedVersion> for String` and `TryFrom<String>` in `feed/version.rs` and `feed/error.rs`, re-exported through `feed.rs` and `lib.rs`.
- Concepts: `#[serde(try_from = "String", into = "String")]`, splitting and parsing numeric parts, designing getters (`major()`/`minor()` vs `as_str()`).
- Corrected: nothing required; added `Copy`, `pub fn major(&self) -> u16`, `pub fn minor(&self) -> u16`, leading-zero rejection (`text.len() > 1 && text.starts_with('0')`), and `.map_err(|_| FeedVersionError)` in `parse_part_u16` right after review.
- Unaided: placed `FeedVersion` at feed level next to `releases/`, wrote strict syntax checks and `From`/`TryFrom` serde conversions cleanly, and asked whether `as_str` fits a non-`String` struct.

### 2026-12-30 (`Sha256` and `#[serde(try_from, into)]`)
- Wrote `Sha256([u8; 32])`, `Sha256Error`, `parse`, `as_bytes`, `Display`, `From<Sha256> for String` and `TryFrom<String>` in `feed/releases/sha256.rs`, and re-exported both through `releases.rs`, `feed.rs` and `lib.rs`.
- Concepts: fixed-size byte arrays `[u8; 32]`, `0u8` type suffix, byte-indexed `&str` slices, `u8::from_str_radix`, `.map_err`, `#[serde(try_from = "String", into = "String")]`.
- Corrected: nothing needed fixing (optional note: `Copy` could be derived on `Sha256`).
- Unaided: wrote the complete `Sha256` type, error, `Display`, `From`/`TryFrom` and re-exports cleanly on the first attempt; asked good clarifying questions on `[0u8; 2]`, string slicing, `from_str_radix` and `map_err`.

### 2026-12-29 (`AppId`)
- Wrote `AppId`, `AppIdError`, `is_valid_name_with_dots` in `feed/releases/` and re-exported both through `releases.rs`, `feed.rs` and `lib.rs`.
- Concepts: `#[serde(try_from = "String")]`, path-safety validation, reusing shared helpers accurately.
- Corrected: initially reused `is_valid_name` (which rejected `.`), copy-pasted `"invalid platform"` in `AppIdError`'s `Display`, and missed `pub use feed::AppIdError;`. Fixed all three after review, and added a trailing-dot check (`!text.ends_with('.')`).
- Unaided: added `starts_with('.')`, `contains("..")` and `ends_with('.')` checks, and wrote `is_valid_name_with_dots` to keep `Channel`/`Platform` strict while allowing `.` in `AppId`.

### 2026-12-29 (`Platform` and `feed/releases/` split)
- Split `feed.rs` into `feed/releases/{artifact_kind, channel, platform, error, shared}.rs` mirroring `version/`, extracted `pub(super) fn is_valid_name` into `shared.rs`, and implemented `Platform`, `PlatformError`, `TryFrom<String>`, `pub fn parse` and `pub fn as_str`, re-exported through `releases.rs`, `feed.rs` and `lib.rs`.
- Concepts: module hierarchy, `pub(super)` visibility, shared validation helper, `#[serde(try_from = "String")]`.
- Corrected: unused `use std::fmt;` in `platform.rs` and a copy-pasted doc comment on `Platform::as_str` (both tidied by the agent).
- Unaided: wrote `Platform` cleanly on the first attempt, extracted `is_valid_name` with `pub(super)` visibility, and mirrored `version/`'s layout without prompting.

### 2026-12-29 (`Channel` and `#[serde(try_from = "String")]`)
- Wrote `Channel`, `ChannelError` (with `Display` and `std::error::Error`), `Channel::parse` (using a closure in `chars().all(...)`) and `TryFrom<String>` in `feed.rs`, and re-exported `ArtifactKind`, `Channel` and `ChannelError` in `lib.rs`.
- Concepts: `#[serde(try_from = "String")]` to prevent bypassing newtype validation, `TryFrom`, closures with `chars().all`.
- Corrected: `Channel::parse` was left private and `as_str(&self) -> &str` was omitted, so external callers cannot construct from `&str` or read the value back. Both were added right after review.
- Unaided: wired all three re-exports in `lib.rs`, implemented `Display`/`Error` and `TryFrom<String>` cleanly on the first attempt.

### 2026-12-28 (feed design and `ArtifactKind`)
- Settled Draft 0 feed rules with the agent (`feed_version` as `"1.0"`, UTC-only timestamps, required `min_downgrade_version` when `allow_downgrade` is true, per-release rejection for unparseable versions, skip unregistered apps, reject duplicate `app.id`, lowercase-normalised `sha256`, `size >= 1`, `counter >= 0`, ASCII rules and path-safe `AppId`). Decided to build a custom UTC timestamp type instead of adding a timestamp crate.
- Added `serde` (`derive`) and `serde_json` to `kevt-core`, hit the `unicode-ident` `Unicode-3.0` license error in `cargo deny check`, asked what `Unicode-3.0` is, updated `deny.toml`, and got all four checks passing.
- Wrote `ArtifactKind` in `crates/kevt-core/src/feed.rs` and `mod feed;` in `lib.rs`. The agent added the doc comments and three unit tests.
- Concepts: Cargo features (`derive`), SPDX `OR`/`AND` license expressions, `#[derive(Serialize, Deserialize)]`, `#[serde(rename_all = "lowercase")]`.
- Corrected: missed `pub use feed::ArtifactKind;` in `lib.rs` (needed so callers outside `kevt-core` can use the type).
- Unaided: wrote `ArtifactKind` with all requested derives and attributes correctly on the first attempt; weighed keeping dependencies small by choosing a custom UTC timestamp type over adding a crate.

### 2026-12-27 (error traits)
- Wrote `Display` and `std::error::Error` for `VersionError` and `SchemeMismatch` by hand. Decided to defer `thiserror` until errors wrap other errors, to avoid a dependency that is not yet needed. The agent wrote the docs and two tests (147 tests pass).
- Concepts: the `Error` trait, an empty trait `impl` using default methods, error message conventions. The tests introduced a `dyn Error` trait object (not yet written by the developer).
- Corrected: nothing beyond formatting.
- Unaided: wrote both implementations without a `_` arm; asked whether `thiserror` is needed and weighed the dependency.

### 2026-12-27 (`FromStr`)
- Wrote `FromStr` for the four scheme types, each delegating to `parse`. The agent wrote the docs and four tests through one generic helper (145 tests pass).
- Concepts: standard traits, associated types (`type Err`, `Self::Err`), one source of truth for parsing. The tests introduced generics with `where` bounds (not yet written by the developer).
- Corrected: nothing beyond formatting.
- Unaided: saw that all four types could implement it from their existing `parse`, and delegated correctly on the first attempt.

### 2026-12-27 (`Display`)
- Wrote `Display` for the four scheme types, `PreReleaseIdentifier`, `Version` and `VersionScheme` from an example and an agreed table, and removed the `#[expect(dead_code)]` on `build_metadata`. The agent wrote the docs and three tests (141 tests pass).
- Concepts: implementing a standard trait, `write!` into a `Formatter`, `{:02}` padding, `enumerate`, `join`.
- Corrected: the CalVer month was not padded; separators were placed after the wrong items (`alpha1.`). Both found by the agreed-table tests and fixed after review.
- Unaided: implemented `Display` on every type, including the optional `VersionScheme`; used `join` for the build metadata.

### 2026-12-26 (`try_cmp` and `SchemeMismatch`)
- Wrote `Version::try_cmp` and the `SchemeMismatch` error struct from the agreed comparison table. The agent wrote the docs, removed one needless borrow and added two tests, including all 16 scheme pairs (138 tests pass).
- Concepts: `match` on a tuple, or-patterns, exhaustiveness without a `_` arm, visibility of a type and of its fields.
- Corrected: a `_` arm that would have hidden a new scheme; `SchemeMismatch` and its fields were private although `try_cmp` is public; `Copy` was missing. All fixed after review.
- Unaided: wrote a correct `try_cmp` before the concept was explained, and suspected the mismatch arm could be better.

### 2026-12-26 (`Version` and `VersionScheme`)
- Designed with the agent: comparison of different schemes is a `Result`-returning method (`try_cmp`, not yet written), with neither `Ord` nor `PartialOrd`; `Version` is `Clone`, not `Copy`. Wrote `VersionScheme`, `Version` (data-carrying variants, `#[non_exhaustive]`), `Version::parse` and `scheme()`, and made empty text `Empty` in the CalVer and Windows parsers. The agent wrote the docs, two empty-text tests and the `scheme` tests (136 tests pass).
- Concepts: enums holding data, exhaustive `match`, `Result::map` with a variant as a function, passing `Copy` types by value, visibility of types in a public enum.
- Corrected: four nested `match`es that only rewrapped `Ok` and `Err` (now `map`); borrowed a `Copy` enum (`&VersionScheme`). Both fixed after one review.
- Unaided: wrote both enums and `parse` with an exhaustive `match` and no `_` arm from an abstract example; asked whether `Version` should be the only public entry point.

### 2026-12-25 (SemVer, basic support)
- Designed the SemVer scope with the agent (strict spec parsing, case-sensitive ordering, build metadata validated but ignored when comparing) and approved a table of cases. Wrote `PreReleaseIdentifier`, `SemanticVersion`, `SemanticVersion::parse` with helpers for core, pre-release and build, two new `VersionError` variants and `PartialEq`/`Eq`/`PartialOrd` through `cmp`. The agent wrote 46 tests from the table, doc comments and the ADR note, and removed one unused variable.
- Concepts: data-carrying enums, `split_once`, `Option` versus an empty-string sentinel, private constructors, implementing comparison traits by hand (`Ordering`).
- Corrected: "absent" was modelled as `""`, so every plain `1.5.0` failed with `Empty` (fixed to `Option` after review). Leading-zero checks used `len() > 2` instead of "more than one digit", and the pre-release check also ran on text identifiers (`0a`); both fixed after the second review. `compare_prerelease` first took `&Vec` (clippy `ptr_arg`) and `&right` on a reference, both fixed to slices after review; the `build` field needed a `dead_code` decision, resolved with `#[expect]` and a written reason.
- Later the same day: wrote `Ord::cmp` (chained `then_with`) and the helper `compare_prerelease`, from an abstract example (`Job`) and an explanation that `Vec`/slice ordering already compares left to right, shorter first. Chose a named helper and, after review, a `match` on two `is_empty()` booleans. Clippy (`-D warnings`) and all tests pass. The spec precedence chain test is still to be written by the developer.
- Concepts: manual `Ord` with `PartialEq`/`PartialOrd` going through `cmp`, `then_with` closures, `Vec` versus `&[T]`, `match` on a tuple, `#[expect]` for a lint.
- Later again: fixed `parse_core` so each part is checked in full before the next (new `parse_core_part`, shared `parse_version_integer`), and at the developer's request the agent wrote the chains, the five approved cases, matrix tests, exhaustive short-text tests and a no-panic test (128 tests in `kevt-core` pass; clippy and `cargo fmt --check` are clean). `AGENTS.md` section 2 was changed by the developer's request: agents may now write all tests, including safety-invariant, property and matrix tests, and must explain them well.
- Later again: the developer split `version.rs` into one file per scheme (`build_number.rs`, `windows.rs`, `calendar.rs`, `semver.rs`, plus `error.rs` and `shared.rs`), renamed `WindowsVersionNumber` to `WindowsVersion`, made `VersionError` `#[non_exhaustive]` with `Clone, Copy, PartialEq, Eq`, and moved the number parsing into `shared.rs`. The old tests then failed to compile (E0532: private tuple-struct field, `Ordering` not in scope) because they sat outside the module that owns the fields; the agent moved each scheme's tests into a `tests.rs` child module next to it, which sees private fields. Agent also applied the private renames (`build` to `build_metadata`, `Number`/`Text` to `Numeric`/`AlphaNumeric`, `CoreSemanticVersion` to `VersionCore`, BuildNumber test prefixes) and the module docs.
- Concepts: modules and file layout (`mod`, `pub use`, `#[cfg(test)] mod tests;`), privacy as module-and-descendants, `#[non_exhaustive]`.
- Unaided: did the module split and the `WindowsVersion` rename on their own after the review; chose `shared.rs` for the number helpers.
- Decided and fixed by the developer: in one core part the character check comes before the leading-zero check (`0x.0.0` is `NotParsable`), now covered by a test.
- Unaided: saw that the pre-release comparison needed its own function, and asked what the difference is between `Vec` and `[]` rather than guessing.
- Unaided: argued that `new` should not be public because the vectors need checking, and made it private; fixed the build-metadata character check and the `Option` split after one review each; asked whether the same applies to `CalendarVersion` (it does not, because that `new` already validates and returns `Result`).

### 2026-12-22
- Wrote `WindowsVersionNumber` (named-field struct, four `u16` parts, derived ordering) and tests for ordering, including a major-beats-other-parts test.
- Concepts: named-field structs, derived ordering follows field declaration order, field init shorthand.
- Corrected: mixed `u32`/`u64` part widths were chosen without a reason; moved to `u16` to match Windows after discussing what wider parts would accept. Still has a needless `return` at the end of `new`, flagged by clippy.
- Later the same day: wrote `WindowsVersionNumber::parse` (split, count check, per-part parse with `u16::try_from`), reusing `BuildNumber::parse` through a helper `parse_part`, with 9 parse tests. Replaced four `match`/`return Err` blocks with `?`, and also applied it in `parse_part` where only the other `match` had been expected.
- Concepts: iterators (`split`, `collect`), borrowed slices, `Vec`, `TryFrom`, early return with `?`.
- Corrected: copy-paste bug (`parts[0]` used for build and revision), caught by the tests; clippy flagged a needless `return` and needless `&` borrows. Idioms flagged twice in one session, both fixed after being pointed out. Still to learn: `map_err` for the remaining `match` in `parse_part`.
- Unaided: found `try_from` on their own; chose `u16` for every part to match Windows; asked why borrow instead of clone; reasoned the failing tests back to a logic error.
- CalVer (`CalendarVersion`, `YYYY.MM.MICRO`): wrote the type, a validating `new` returning `Result`, and `parse` going through `new`, from a design table made with the agent. The agent wrote the 34 unit tests from that table, under the new `AGENTS.md` rule.
- Concepts: constructors that can fail, one validation gate, inclusive ranges (`..=`, `contains`), `expect` in tests, order of error checks.
- Corrected: no layout check on the year; month length checked before the number (breaking "number problems first"); missing derives; manual range comparison instead of `contains`. All four fixed after review; the tests confirmed the final behaviour.
- Unaided: designed the strict rules and the `new`/`parse` split; reused `BuildNumber::parse` and `?` without a prompt; asked whether a range builds a list.
- Unaided: explained that derived comparison goes left to right in field order; added the major-beats-everything test without being given its code; used field init shorthand after it was pointed out.

### 2026-12-21
- Wrote `VersionError` and `BuildNumber::parse`, with tests for valid, empty, non-digit, negative, signed, leading-zero and too-large input.
- Concepts: error enums, `Result`, `match`, `&str` borrowing, generics (`parse::<u64>`), early return, `matches!`.
- Corrected: first variant names (`Invalid`) did not say what was wrong; missed the too-large case in tests; test names said "trailing" for leading zeros.
- Unaided: wrote `parse` with `match` and no `unwrap` from a signature description and an example; added the `+` check from a hint.

### 2026-12-20 (concepts, parsing design, `Result` practice)
- Revisited ownership, borrowing and traits after saying they had arrived too fast to learn.
- Explained back: a second by-value call fails because ownership moved; preferred fixing the function to borrow.
- Corrected: compared a move to C++ call by reference; thought `&` at either the signature or the call site would do.
- Asked unprompted why borrow instead of clone, whether values are immutable by default, and what problem ownership solves.
- Practice code: matched `Ok` and `Err` for two calls, without `unwrap`, after an explanation and example.
- Parsing design: accept `2301` and `007` (as 7); reject empty, non-digit and negative input.

### 2026-12-20
- Added ordering to `BuildNumber`: derived `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Clone`, `Copy`, and wrote comparison tests.
- Concepts: derived traits, field-by-field ordering, moves, `Copy` versus `Clone`.
- Corrected: read derived ordering on two fields as an "and" of both; started with only the `Partial` traits; hit a use-after-move and first worked around it by building a second value. "Some pairs versus every pair" needed a second explanation.
- Unaided: tried two fields to probe the ordering; combined the derive lists; explained why `Copy` suits a number and explicit `clone` suits text.

### 2026-12-19 (M1, first code)
- Wrote `BuildNumber` in `kevt-core/src/version.rs` with `new`, doc comments and a printing test, replacing the `add` example.
- Concepts: newtypes, `impl` blocks, module privacy, `derive(Debug)`, expression return values, doc comments.
- Corrected: took the struct for a class and `new` for a language constructor; wrote `////` (an ordinary comment) for `///`; put the type's limitation on `new`; first expected an error where kevt would see a downgrade.
- Unaided: chose `u64` with a reason; asked why the field should be private when `new` accepts any value, and why `Self(number)` has no semicolon.

### 2026-12-19
- Milestone M0 complete: CI and Dependabot (both drafted by the agent and explained) pass on GitHub.
- M1 design thinking, not started in code: ordered versions numerically and pre-releases before releases; proposed four schemes (semver, calver, Windows four-part, sequential build), and an explicit ordering number for names that cannot be compared. After weighing extensibility, decided on a closed set of schemes (ADR 0003), declared at registration and fixed for the app's life, starting with SemVer (own implementation), CalVer `YYYY.MM.MICRO`, Windows four-part and sequential build.
- Set up `cargo deny`: allowed MIT in `deny.toml` and got all four checks passing. Explained that a bad dependency can break an always-running updater and the distributions built on it; prompted to add the security risk of running with high privileges.
- Wrote the root workspace `Cargo.toml`, created `kevt-core` with `cargo new --lib` and `publish = false`; `build` and workspace `clippy` pass.
- Concepts: workspaces, packages versus crates.
- Corrected: saw `kevt` as the entry point that imports the other packages; the planned entry points are the binaries, and dependencies are declared per package.
- Unaided: explained that separate packages separate components and ownership; compared the layout to Django apps.
- Unaided: identified that the runtime binaries need `main.rs` and the other packages `lib.rs`. Missed that `kevt-cli` needs both. Asked whether `kevt` should re-export the other packages.
- Created the remaining library and binary packages, including the `[[bin]]` section for `kevt-cli`, all with `publish = false`; `build` and workspace `clippy` pass.

### 2026-12-18
- Installed Rust with `rustup` and wrote `rust-toolchain.toml` pinning 1.100.1 with `rustfmt` and `clippy`. No Rust code yet.
- Ran `cargo build`, `fmt --check`, `clippy -D warnings` and `publish --dry-run`, added the license to the package, and published `kevt` 0.0.1 to crates.io.
- Unaided: recognised that `target/` stays out of git.
- Concepts: toolchains, editions, `Cargo.toml` versus `Cargo.lock` (explained, not yet used).
- Corrected: took the toolchain file to be the equivalent of `requirements.txt`; it pins the compiler, while `Cargo.toml` lists dependencies.
- Unaided: ran the install, wrote the file from a template, and asked how toolchains and library versions stay up to date.
