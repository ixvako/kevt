# Contributing to kevt

kevt is in its design stage. Ideas and problem reports are welcome as [GitHub issues](https://github.com/ixvako/kevt/issues).

## Proposing a design change

Open an issue before writing code. Describe the problem, what you propose and what else you considered. Accepted changes to earlier decisions are recorded as a new [decision record](docs/decisions/README.md).

## Proposing a version scheme

kevt supports a fixed set of version schemes ([ADR 0003](docs/decisions/0003-fixed-version-schemes.md)). To propose another, open an issue that includes:

- the software or ecosystem that uses it,
- the format, with valid and invalid examples,
- the exact ordering rules, including pre-releases,
- why none of the existing schemes can express it.

## Pull requests

These rules apply to everyone, people and AI coding agents alike. Agents must also follow [`AGENTS.md`](AGENTS.md), which limits what they may write.

### Before you start

- Work on a branch, not on `master`.
- Keep one pull request to one purpose. Unrelated fixes go in their own.
- Stay within the current milestone in the [roadmap](docs/roadmap.md).

### Before you open it

Run the same checks as CI:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```

`cargo deny` is installed with `cargo install --locked cargo-deny`.

### What a pull request needs

- **A title** that says what changes, in the imperative: "Add version parsing".
- **A description** that fills in the [template](.github/pull_request_template.md). Say what you did not test.
- **Tests** for new behaviour. Changes to a safety invariant in the [safety model](docs/safety-model.md) need a property or matrix test.
- **A reason for every new dependency.** kevt runs with high privileges.
- **A decision record** when behaviour in a [spec](docs/spec/README.md) or an earlier decision changes.
- **Documentation** for every new public item.

### Review and merge

CI must pass and review comments must be resolved before merging.

## Security issues

Do not open a public issue. Follow [`SECURITY.md`](SECURITY.md).
