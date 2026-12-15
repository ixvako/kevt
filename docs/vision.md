# Vision

## The problem

Shipping an update is easy. Knowing that the update didn't break the machine is not.

Teams that ship desktop or on-premises software usually end up building their own updater: a service that downloads a new version, runs an installer and hopes for the best. The large vendors each built one (a machine-wide update service per company), at the cost of years of engineering. Everyone else gets an in-app update library that stops once the new version is on disk.

What is missing is an open, reusable engine that:

1. runs as a **machine-wide supervisor** on **Windows, macOS and Linux**,
2. works with software written in **any language**, through files and protocols rather than a required SDK or package format,
3. puts every update on **probation**, watching for crashes and failed health checks, and **rolls back automatically** to the last known good version,
4. manages **many applications** and **updates itself** safely, and
5. can be **rebranded and locked down** by a vendor as their own distribution.

## Positioning

> In-app updaters update your app. kevt makes sure the update didn't break it.

| Category | Examples | What kevt adds |
|---|---|---|
| In-app updaters | Velopack, Squirrel, Sparkle, WinSparkle, electron-updater, Tauri updater | A supervisor outside the app; probation and automatic rollback; many apps per machine |
| Vendor update services | Google Update (Omaha/Keystone), Microsoft AutoUpdate | Open, cross-platform and reusable by anyone, not tied to one vendor |
| Transactional package systems | snapd | Not Linux-only; no required packaging format |
| Embedded A/B updaters | Mender, RAUC, SWUpdate | Per-application on desktops and servers, rather than whole-device images |
| Package managers | winget, Homebrew, apt, Chocolatey | Vendor-controlled policy, probation and rollback |
| Endpoint management | Intune, SCCM, Jamf | Developer-facing and free; runs per machine without a fleet console |
| Update-security frameworks | TUF, Uptane | kevt is a product; its metadata design borrows from TUF |

None of the individual ideas are new. The combination, in one open engine, is.

## The distribution model

kevt follows the Chromium model:

- **kevt** is a complete, standalone product: `kevtd` (daemon), `kevt` (CLI) and a reference GUI, with generic branding and built-in feed sources.
- A **distribution** is a vendor's build of kevt with its own name, update source, signing keys, locked-down policy, telemetry and UI. The vendor depends on kevt's crates and ships its own binaries, the way Chrome and Edge build on Chromium.

See [`distributions.md`](distributions.md).

## Non-goals

- **Package management.** No dependency resolution, no catalogue, no store.
- **Fleet management.** kevt reports events through a pluggable sink. Dashboards, rollout orchestration and device inventory belong to the vendor's backend.
- **In-process integration.** Applications never link kevt. An optional, tiny health SDK may exist for convenience, but every feature is reachable through the language-neutral specs.
- **Hosting.** kevt doesn't host artifacts. A feed can live on any static host or on a vendor's own server.

## Principles

1. **Safety over speed.** If kevt is unsure, it doesn't change anything and keeps the current version running.
2. **Specs before code.** The contracts in [`spec/`](spec/README.md) are the product as much as the code is.
3. **Small trusted core.** The code that decides what to install and when is pure, small and exhaustively tested.
4. **No vendor knowledge in kevt.** Anything vendor-specific enters through an extension point.
5. **Boring, auditable dependencies.** kevt runs with high privileges; every dependency is attack surface.

## Why this project exists

kevt is also its author's way of learning Rust on a real system, in public. Success means a working, well-built supervisor and real production experience; adoption by others is a bonus, not the goal.
