# 0002: Distributions embed kevt as crates; other integrations use protocols

- **Status:** Accepted
- **Date:** 2026-12-15

## Context

A distribution needs to plug in its own source, telemetry and policy. Two ways were considered: link kevt's crates into the distribution's own daemon, or install a separate `kevtd` service and extend it from outside over IPC.

## Decision

- **Distributions link kevt crates** and build their own daemon binary. Their `Source`, `TrustRoot` and `EventSink` are Rust trait implementations compiled in.
- **Applications and non-Rust tools** integrate only through the language-neutral specs (registration files, signed feeds, the installer contract, health checks, IPC). A later exec-plugin `Source` lets a feed come from a program in any language.

## Consequences

- One daemon per distribution, one self-update path, one service name, full branding control.
- A distribution's update source runs inside the supervised, journaled process.
- Distributions must be built in Rust. Acceptable: the extension surface is small.

## Alternatives considered

- **Separate `kevtd` service extended over IPC.** Two daemons per machine, two self-update paths, unclear branding, and the vendor's source logic lives outside the process that performs updates.
