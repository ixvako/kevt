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
| Structs, enums and pattern matching | M1 | guided | 2026-12-22: wrote a named-field struct and an error enum with five variants; nested `match` and `matches!` in tests; no data-carrying variants yet |
| Newtypes and making invalid states unrepresentable | M1 | guided | 2026-12-19: wrote `BuildNumber(u64)` with a private field, with guidance |
| Traits and generics (static dispatch) | M1 | guided | 2026-12-22: derived six traits and explained why ordering follows field order; used `parse::<u64>` and `u16::try_from`; has not written a trait or generic function |
| Trait objects (`dyn Trait`) and when to use them | M1 | not started | |
| Error design: `Result`, `?`, `thiserror` | M1 | guided | 2026-12-22: wrote `VersionError`, mapped four failure cases to variants with reasons, used `?` in `parse` and `parse_part`; `thiserror` and `Display` not met yet |
| serde and data modelling | M1 | not started | |
| Lifetimes in function signatures and structs | M1 | not started | |
| Testing: unit, property and matrix tests | M1 | guided | 2026-12-22: 25 unit tests, written from a table of accepted and rejected inputs, which caught the `parts[0]` bug; no property tests yet |
| Visibility and public API design, semver | M1 | guided | 2026-12-19: private field and `pub use` re-export; triggered and fixed the private-field error |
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
