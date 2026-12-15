# 0001: kevt is an engine plus a reference distribution

- **Status:** Accepted
- **Date:** 2026-12-15

## Context

Vendors who want a supervised updater need their own name, update source, signing keys, policy and UI. Individual developers want something that works out of the box.

## Decision

Follow the Chromium model. kevt ships:

1. an engine as Rust crates, with every vendor-specific concern behind an extension trait or the `Distribution` config, and
2. a complete reference distribution (`kevtd`, `kevt`, reference GUI) built from those same crates.

Vendors build their own distributions from the crates.

## Consequences

- kevt must never contain vendor-specific knowledge.
- The reference distribution must use only public extension points, which keeps them honest.
- Several distributions can coexist on one machine, so names, endpoints and directories must all be configurable.

## Alternatives considered

- **Only a standalone product, configured by files.** Vendors couldn't rebrand or lock it down properly, and custom sources would need out-of-process plugins.
- **Only a library.** Developers without a backend or Rust skills would have nothing to run.
