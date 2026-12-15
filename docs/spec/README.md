# Specifications

These are kevt's **language-neutral contracts**. An application written in any language integrates with kevt through them, and a distribution's backend produces feeds that follow them. They matter as much as the code.

| Spec | What it defines | Status |
|---|---|---|
| [`app-registration.md`](app-registration.md) | How an app tells kevt it exists | Draft 0 |
| [`feed.md`](feed.md) | The signed feed: releases, artifacts, policy | Draft 0 |
| [`installer.md`](installer.md) | How kevt runs an installer and reads the outcome | Draft 0 |
| [`health.md`](health.md) | Health checks, heartbeats, probation | Draft 0 |
| [`ipc.md`](ipc.md) | The local API for CLIs, GUIs and tools | Draft 0 |
| [`events.md`](events.md) | Update events sent to an `EventSink` | Draft 0 |

## Status levels

- **Draft:** being designed; anything may change.
- **Candidate:** implemented in kevt; changes need an ADR.
- **Stable:** versioned; breaking changes only with a new major spec version.

All formats carry an explicit version field, and readers ignore unknown fields so that newer writers stay compatible with older readers.
