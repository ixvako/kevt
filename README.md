<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/kevt-mark-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/logo/kevt-mark-light.svg">
    <img alt="kevt logo" src="assets/logo/kevt-mark-light.svg" width="96">
  </picture>
</p>

# kevt

**A supervised, cross-platform update engine for desktop and server software.**

kevt installs, upgrades, downgrades and rolls back software on Windows, macOS and Linux. It then **watches the new version for a probation period** and automatically reverts to the last known good version if it crashes or fails its health checks.

> Most updaters stop once the new version is installed. kevt keeps going until it knows the update didn't break anything.

> **Status: pre-v0.1, design stage.** Nothing here is usable yet. The documents below describe what is being built and in what order.

## What kevt is

- **A machine-wide supervisor.** One daemon per distribution per machine. It owns downloads, verification, installation, probation, rollback and its own self-update.
- **Language-agnostic.** Applications integrate through files and protocols (a registration file, a signed feed, an installer contract, a health protocol), not a required SDK or packaging format. Written in Python, C#, Electron, Go or anything else, they all work the same way.
- **Multi-application.** One supervisor manages any number of registered applications.
- **Safe by construction.** Side-by-side versions, a journal written before every change, signed and expiring metadata, anti-rollback counters, and automatic rollback on failed probation.
- **Embeddable: the Chromium model.** kevt is both a complete standalone product (`kevtd`, `kevt`, and a reference GUI) *and* a set of Rust crates that a vendor can build their own branded **distribution** from, with their own update source, signing keys, policy and UI. Like Chromium and Chrome.

## What kevt is not

- Not a package manager. It does not resolve dependencies or host a catalogue.
- Not an MDM or fleet-management console. It runs on one machine and reports through a pluggable event sink; fleet views are someone else's product.
- Not an in-app update library. Applications don't link kevt; kevt supervises them from outside.

## How the pieces fit

```text
                 ┌──────────────────────────── a distribution ─────────────────────────────┐
                 │                                                                         │
  update source ─┼─▶ Source ──▶ kevt-engine ──▶ installer ──▶ probation ──▶ promote/rollback │
  (feed / plugin)│      ▲        │   ▲                              │                      │
                 │  TrustRoot    │   └── journal + state            └──▶ EventSink ─────────┼─▶ telemetry
                 │               ▼                                                         │
                 │           kevt-ipc  ◀── kevt CLI / reference GUI / your own UI           │
                 └─────────────────────────────────────────────────────────────────────────┘
```

`kevtd` is the reference distribution: kevt's engine with the built-in feed sources and default branding. A vendor distribution swaps in its own `Source`, `TrustRoot`, `EventSink`, policy lock-down and UI.

## Documentation

| Document | What it covers |
|---|---|
| [`docs/vision.md`](docs/vision.md) | Why kevt exists, prior art, positioning, non-goals |
| [`docs/architecture.md`](docs/architecture.md) | Crate layout, dependency rules, extension points, the distribution model |
| [`docs/safety-model.md`](docs/safety-model.md) | The safety invariants every change is checked against |
| [`docs/semver-support.md`](docs/semver-support.md) | What `SemanticVersion` accepts, rejects and how it orders versions |
| [`docs/distributions.md`](docs/distributions.md) | How to build a branded distribution on kevt |
| [`docs/roadmap.md`](docs/roadmap.md) | Milestones, release order and the Rust concepts each one teaches |
| [`docs/spec/`](docs/spec/README.md) | Language-neutral contracts: app registration, feed format, installer, health and probation, IPC, events |
| [`docs/decisions/`](docs/decisions/README.md) | Architecture decision records |
| [`AGENTS.md`](AGENTS.md) | Rules for AI coding agents (tutor mode) |
| [`SECURITY.md`](SECURITY.md) | How to report a vulnerability |

## How this project is built

kevt is hand-written by its author as a way to learn Rust properly, with AI agents acting as **tutors and reviewers, not authors** of core code (see [`AGENTS.md`](AGENTS.md)). The pace is deliberate; the quality bar is production.

## License

MIT. See [`LICENSE`](LICENSE).

## Name and logo

The MIT licence covers kevt's code and documentation. It does **not** cover the kevt name or the logo files in [`assets/logo/`](assets/logo/), which belong to Arkit Patel.

- You may use the name and logo to refer to kevt, for example "built on kevt" or "a distribution of kevt".
- You may not use them as the name or branding of your own product, distribution or fork. A distribution uses its own name and logo, the way Chrome and Edge do not call themselves Chromium.

