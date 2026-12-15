# Architecture

> Status: draft. Crate names and boundaries may still be refined; changes to the dependency rules need an ADR.

## Runtime pieces

| Binary | Role |
|---|---|
| `kevtd` | The daemon (Windows service, launchd daemon, systemd unit). Owns all state, downloads, installs, probation, rollback and self-update. One per distribution per machine. |
| `kevt-launcher` | A tiny, rarely changing program that the service manager actually starts. It runs the `current` daemon binary and falls back to `last_known_good` if the new one fails its own probation. Makes self-update recoverable. |
| `kevt` | CLI. Talks to the daemon over IPC; never installs anything itself. |
| Reference GUI | Tauri app over IPC. No network or update logic of its own. |

## Crates

| Crate | Responsibility | May depend on |
|---|---|---|
| `kevt-core` | Pure domain: versions, app and release model, feed/manifest model, signed-envelope verification, policy evaluation, journal and state-machine types, **extension trait definitions**. No I/O. | serde, crypto primitives only |
| `kevt-os` | Platform layer: atomic file operations, side-by-side install directories, service-manager integration, process and service watching, secure IPC transports (named pipes with ACLs, Unix sockets with permissions), singleton lock. | `kevt-core` |
| `kevt-feed` | Built-in `Source` implementations: static HTTPS feed, local directory, exec plugin (any language). Download with resume, size and hash checks, backoff with jitter. | `kevt-core` |
| `kevt-ipc` | Versioned IPC protocol schema and a client library. The public API for UIs and tools. | `kevt-core` |
| `kevt-engine` | The daemon as a library: scheduler, executor, journal persistence and replay, probation, promotion and rollback, self-update, local state store. Built with a `Distribution` config. | all of the above |
| `kevt-cli` | CLI as a library + the `kevt` binary, so distributions can ship a renamed CLI. | `kevt-ipc` |
| `kevtd`, `kevt-launcher` | Thin binaries. | `kevt-engine` |

Non-Rust packages, in `ui/`:

| Package | Responsibility |
|---|---|
| `@kevt/ui-core` (TypeScript) | Headless UI layer: IPC types generated from `kevt-ipc`, state, actions and the reasons an action is disabled. No visual design. |
| `kevt-ui` (Tauri) | Reference GUI built on `ui-core` with plain, themeable styling. |

### Dependency direction

```text
kevt-core  ◀──  kevt-os, kevt-feed, kevt-ipc  ◀──  kevt-engine  ◀──  kevtd, kevt-launcher
                         kevt-ipc  ◀──  kevt-cli, @kevt/ui-core  ◀──  kevt-ui / vendor UIs
```

Rules:

- `kevt-core` never depends on an async runtime, the network, the file system, the OS or a UI.
- Only `kevt-engine` mutates installed software or state. The CLI and UIs request; the engine decides.
- Nothing in kevt names a vendor, URL, key, product or path. Those come from the `Distribution` config or an extension trait.

## Extension points

These are the seams a distribution plugs into. Trait shapes are sketches, to be designed by hand in M1.

| Extension | Purpose | Built-in implementations |
|---|---|---|
| `Source` | Fetch the signed feed for the registered apps, and resolve artifact download locations (which may be short-lived). | Static HTTPS feed, local directory, exec plugin |
| `TrustRoot` | Which public keys (by key id) are pinned, and for what. | Keys from the distribution config |
| `EventSink` | Where update events go (see [`spec/events.md`](spec/events.md)). | Local JSONL log, HTTPS webhook |
| `HealthCheck` | How probation decides an app is healthy. | Service state, process liveness, HTTP endpoint, check command, heartbeat over IPC |
| `Installer` | How a given artifact type is installed and removed. | exec (installer contract), archive unpack; MSI, pkg and deb later |
| `Distribution` | Names, service id, IPC endpoint, state directory, branding, policy locks (for example "only this source may be used"). | `kevtd` defaults |

## Data on disk (per distribution)

```text
<state dir>/
  apps/<app-id>/
    versions/<version>/      side-by-side installs, or installer receipts
    current        → pointer
    last_known_good → pointer
  journal/                   append-only, written before every mutation
  downloads/                 temp area, verified before use
  state.db                   counters, policy, probation timers
  logs/                      JSONL, append-only, rotated
```

The exact layout is OS-specific and owned by `kevt-os`.

## Update lifecycle

```text
discovered → downloading → verified → installing → probation → promoted
                    │           │           │            │
                    └───────────┴───────────┴────────────┴──▶ failed / rolled_back
```

Every transition is written to the journal before it takes effect. On startup, the engine replays or rolls back any interrupted journal entry before doing anything else.
