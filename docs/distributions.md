# Building a distribution

A distribution is a vendor's own build of kevt, the way Chrome and Edge build on Chromium. It reuses kevt's engine and safety model and replaces everything that identifies the vendor.

## What a distribution provides

| Piece | How |
|---|---|
| Name, service id, IPC endpoint, state directory | `Distribution` config |
| Branding for CLI and GUI | `Distribution` config + its own UI |
| Update source (for example the vendor's own backend) | Implement `Source`, or use a built-in feed source |
| Signing keys | `TrustRoot` with the vendor's public keys |
| Telemetry | Implement `EventSink` |
| Policy locks | `Distribution` config: lock the source, lock the trust root, disable features |
| Extra health checks | Implement `HealthCheck` (optional) |
| Installers and packaging for the distribution itself | Vendor's own build pipeline |

## What a distribution must not change

The safety model ([`safety-model.md`](safety-model.md)) is not configurable. A distribution can make the engine *stricter* (lock sources, disable manual downgrade) but never looser (skip verification, skip the journal, skip probation).

Version schemes are not configurable either: kevt supports a fixed set, and a distribution cannot add its own ([ADR 0003](decisions/0003-fixed-version-schemes.md)).

## Shape of a distribution repository

```text
acme-updater/
  crates/
    acme-source/      impl Source + EventSink for Acme's backend
    acme-daemon/      kevt-engine + Distribution config + acme-source → binary "acme-updaterd"
    acme-cli/         kevt-cli with Acme naming → binary "acme-updater"
  ui/                 Acme-styled app on @kevt/ui-core
  packaging/          MSI / pkg / deb for the distribution itself
```

Typically the distribution's `main` is a few dozen lines: build the engine with the vendor's config and extensions, then run it.

## The feed format

kevt verifies signatures in its core, so a distribution's backend should serve feeds in kevt's signed feed format ([`spec/feed.md`](spec/feed.md)). The `Source` implementation handles authentication, device identity, retries and artifact-URL resolution. It does not invent its own manifest verification.

## Coexistence

Several distributions can be installed on the same machine (for example `kevtd` and a vendor's distribution). Each has its own service id, IPC endpoint and state directory, and manages only the apps registered with it. An app registers with exactly one distribution.

## Upgrading kevt inside a distribution

A distribution pins kevt crate versions and moves forward deliberately. kevt follows semver; breaking changes to crates or specs are listed in release notes and ADRs.
