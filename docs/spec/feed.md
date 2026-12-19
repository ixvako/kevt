# Signed feed

> Status: Draft 0

A feed tells kevt which releases exist for which apps, where to get them, and what policy applies. kevt verifies it in `kevt-core`, so every source (static file, vendor backend, plugin) produces the same format.

## Envelope

```json
{
  "signed": { "...payload..." },
  "signatures": [
    { "key_id": "acme-release-2026", "algorithm": "ed25519", "value": "<base64>" }
  ]
}
```

- The signature covers the **canonical bytes** of `signed` (canonicalisation scheme to be fixed before Candidate status; candidates are RFC 8785 JSON Canonicalization and TUF's canonical JSON).
- `key_id` must be pinned by the distribution's `TrustRoot`.

## Payload

```json
{
  "feed_version": 1,
  "counter": 42,
  "generated_at": "2026-01-01T00:00:00Z",
  "expires_at": "2026-01-01T00:15:00Z",
  "apps": [{
    "id": "com.acme.monitor",
    "releases": [{
      "version": "1.5.0",
      "channel": "stable",
      "platform": "windows-x86_64",
      "artifact": { "locator": "opaque-string", "sha256": "<hex>", "size": 123456, "kind": "exec" },
      "mandatory": false,
      "allow_downgrade": true,
      "min_downgrade_version": "1.4.0",
      "rollback_safe": true
    }]
  }]
}
```

## Versions

Each app uses one of four schemes: SemVer, CalVer (`YYYY.MM.MICRO`), Windows four-part or sequential build number. The set is fixed ([ADR 0003](../decisions/0003-fixed-version-schemes.md)).

- The scheme is the one declared in the app's [registration](app-registration.md), never guessed. A publisher who changes numbering style in a way that still parses is not detected.
- Versions are compared only within one scheme.
- Numeric parts compare as numbers, and a pre-release comes before its final release.
- SemVer build metadata is ignored when ordering.
- A release whose version does not parse under that scheme fails with a version scheme error.

## Verification rules

kevt rejects, and reports, a feed that:

- has no valid signature from a pinned key,
- is past `expires_at`,
- has a `counter` lower than the highest counter already accepted from this source (equal is accepted only if the bytes are identical),
- has an unknown `feed_version` major.

## Artifacts

`locator` is opaque to kevt. The `Source` resolves it to a download location, which may be short-lived and single-use. kevt never stores resolved URLs as permanent state and redacts them in logs. The downloaded bytes must match `size` and `sha256`.

## Open questions

- Adopt TUF metadata (roles, thresholds, key rotation) directly, possibly via the `tough` crate, instead of this simpler envelope? Decide before Candidate.
- Per-device feeds (a backend serving only what this device may install) versus one public feed: both should work; confirm nothing in the format assumes one.
