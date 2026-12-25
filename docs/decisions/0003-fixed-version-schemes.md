# 0003: kevt supports a fixed set of version schemes

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

Comparing two versions decides whether a release is an upgrade or a downgrade, so it feeds the safety model. Applications do not all number releases the same way, and comparing versions as plain strings gives wrong answers (`1.9.0` sorts after `1.10.0`).

## Decision

kevt starts with basic support for four version schemes:

| Scheme | Example |
|---|---|
| SemVer | `1.5.0-beta.1` |
| CalVer, as `YYYY.MM.MICRO` | `2026.12.1` |
| Windows four-part (`major.minor.build.revision`) | `1.5.0.2301` |
| Sequential build number | `2301` |

- kevt implements SemVer parsing and ordering itself, in `kevt-core`, without an external version crate. This can be revisited if the need arises.
- The set is closed. Distributions cannot add schemes of their own.
- An app declares its scheme when it is registered, and keeps it for the life of the app.
- If a release does not parse under the registered scheme, or a later registration declares a different one, kevt reports a version scheme error and the update fails.
- Versions are compared only within one scheme.
- Numeric parts compare as numbers, and a pre-release comes before its final release.
- SemVer build metadata (`+...`) is ignored when ordering: `1.5.0+1` and `1.5.0+2` are the same version.

The full SemVer rules, with every accepted and rejected case, are in [`../semver-support.md`](../semver-support.md).

A new scheme is proposed by opening a GitHub issue (see [`CONTRIBUTING.md`](../../CONTRIBUTING.md)). Accepting one requires a new ADR.

## Later additions

Not scheduled, so that basic support ships first:

- Fuller CalVer support, with a choice of layouts besides `YYYY.MM.MICRO`.
- Fuller SemVer support, such as case-insensitive comparison of pre-release text (the SemVer specification compares it case-sensitively), using build metadata, and printing a version back as text.

A choice of layout configures a built-in scheme. It does not let a distribution supply its own ordering.

## Consequences

- Ordering is implemented and tested once, in `kevt-core`, and behaves the same in every distribution.
- A distribution cannot introduce inconsistent ordering that would bypass downgrade protection.
- kevt has to remember each app's scheme, so that a changed registration can be detected.
- A change of numbering style that still parses under the old scheme cannot be detected. This is an accepted limitation, to be stated in the documentation of the version type.
- kevt must test its own SemVer ordering against the examples in the SemVer specification.
- Software with another numbering style has to map its releases onto one of the four, or wait.

## Alternatives considered

- **Extension trait for custom schemes.** Rejected: faulty ordering in distribution code could turn a downgrade into an apparent upgrade.
- **SemVer only.** Too narrow: it cannot express four-part Windows versions.
- **Guessing the scheme from the string.** Rejected: `2026.12.1` is valid in more than one scheme.
- **The `semver` crate.** Not used for now: basic SemVer is small enough to own.
- **Plain string comparison.** Gives wrong results for multi-digit numbers.
