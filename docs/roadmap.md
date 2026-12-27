# Roadmap

Milestones are ordered so that the **headless core ships early** and a downstream distribution can start building on it, while the rest of kevt grows behind it. Each milestone lists what it unblocks for distributions and which Rust concepts it teaches.

Scope rule: work belongs to the current milestone, or it waits. "Wouldn't it be nice" goes into the backlog at the bottom.

## M0: Toolchain and workspace

- Install Rust (`rustup`), set up RustRover, `cargo fmt`, `clippy`, `cargo deny`
- Cargo workspace with empty crates from [`architecture.md`](architecture.md)
- CI: fmt, clippy `-D warnings`, test, deny, on Windows, macOS and Ubuntu

*Teaches:* Cargo, workspaces, crates versus modules, CI for Rust.

## M1: `kevt-core` 0.1, the trusted core

**Before you start** (the developer writes this code; see [`../AGENTS.md`](../AGENTS.md)):

- Begin with the `Version` type, following [ADR 0003](decisions/0003-fixed-version-schemes.md). Start with sequential build numbers, the simplest scheme, then Windows four-part, CalVer and SemVer.
- Document this limitation on the `Version` type itself: each app's scheme is fixed at registration, so if a publisher changes numbering style and the new versions still parse under that scheme, kevt cannot tell.
- Test SemVer ordering against the precedence examples in the SemVer specification, including that build metadata is ignored.
- `kevt-core` still holds the `add` example from `cargo new`; replace it.
- Keep `publish = false` on `kevt-core` until 0.1 is ready to release.

- `Version` type and ordering
- App, release and feed model with serde ([`spec/feed.md`](spec/feed.md))
- Signed envelope: canonical bytes, Ed25519 verification, key ids, expiry, monotonic counter
- Policy evaluation: upgrade, manual downgrade, automatic rollback decisions, with reasons
- Journal entry and update state-machine types
- Extension trait definitions: `Source`, `TrustRoot`, `EventSink`, `HealthCheck`, `Installer`
- Property tests for the policy matrix and signature/counter rejection
- Publish `kevt-core` 0.1 to crates.io

*Unblocks distributions:* they can write their `Source` and `EventSink` against the real types, and their backend can start producing kevt feeds.

*Teaches:* ownership, enums and pattern matching, newtypes, traits, `Result` and `thiserror`, serde, property testing, publishing a crate.

## M2: Engine on Windows

- `kevt-os` for Windows: atomic file ops, side-by-side directories, Windows service, named pipe with ACL, singleton lock, process and service watching
- `kevt-feed`: static HTTPS feed and local directory sources, resumable download, backoff with jitter
- `kevt-engine`: scheduler, journal persistence and startup replay, exec installer, probation with service/process/command health checks, promotion and rollback
- `kevtd` running as a Windows service

*Unblocks distributions:* a working daemon on the primary target platform.

*Teaches:* async with tokio, `Send`/`Sync`, `#[cfg]` platform code, FFI-adjacent Windows APIs, fault-injection testing.

## M3: IPC, CLI and self-update

- `kevt-ipc` v1: versioned protocol, client crate, event stream ([`spec/ipc.md`](spec/ipc.md))
- `kevt-cli`: `status`, `list`, `upgrade`, `downgrade`, `rollback`, `logs`, `repair`, `self-update status`, all with `--json`
- `kevt-launcher` and supervised self-update
- `EventSink`: JSONL and webhook

*Unblocks distributions:* a branded CLI, operator workflows, self-update. **This is the headless core: M1 to M3.**

*Teaches:* protocol versioning, clap, process supervision, API stability.

## M4: macOS and Linux

- `kevt-os` for launchd and systemd, Unix socket permissions, pkg and deb installers
- Smoke tests on all three platforms

## M5: GUI

- `@kevt/ui-core`: generated IPC types, state, actions, disabled-action reasons
- `kevt-ui`: reference Tauri app, offline degradation

*Unblocks distributions:* their own branded UI on `ui-core`.

## M6: kevt v1.0

- All acceptance gates in [`safety-model.md`](safety-model.md) pass
- Specs marked stable
- Security review of the trusted core

## Backlog (not scheduled)

- Exec-plugin `Source` for any-language feeds
- Tiny health SDKs (Python, C#, Node) over the heartbeat protocol
- Evaluate TUF metadata (see ADR backlog)
- Key rotation and signature thresholds
- Staged rollouts and delta updates
- MSI and MSIX installer types
- `thiserror` for error types, deferred: `VersionError` and `SchemeMismatch` are written by hand. Add the dependency when errors need to wrap other errors (likely with the feed or engine)
- Selectable CalVer layouts and fuller SemVer support ([ADR 0003](decisions/0003-fixed-version-schemes.md))
