# Architecture decision records

Short records of decisions that shape kevt, so they aren't relitigated without a reason. Copy [`template.md`](template.md) to `NNNN-title.md`.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-engine-and-distributions.md) | kevt is an engine plus a reference distribution (the Chromium model) | Accepted |
| [0002](0002-library-first-integration.md) | Distributions embed kevt as crates; non-Rust integrations use protocols | Accepted |
| [0003](0003-fixed-version-schemes.md) | kevt supports a fixed set of version schemes | Accepted |

## Backlog (decisions still to make)

- Feed metadata: own signed envelope versus adopting TUF
- Canonical JSON scheme for signatures
- Key rotation and signature thresholds
- State store technology (SQLite, an embedded KV store, or plain journaled files)
- Installer exit-code conventions
