# Local IPC API

> Status: Draft 0

The daemon's local API. The CLI, the reference GUI, vendor GUIs and app heartbeats all use it. It is the only way to drive the daemon.

## Transport

| OS | Transport | Access control |
|---|---|---|
| Windows | Named pipe | ACL: administrators and an operators group may call operator methods; apps may only send heartbeats |
| macOS, Linux | Unix domain socket | File permissions and peer credentials, same split |

The endpoint name comes from the `Distribution` config, so several distributions can coexist.

## Protocol

JSON-RPC 2.0, newline-delimited, with a handshake:

```json
{"jsonrpc":"2.0","id":1,"method":"hello","params":{"protocol":1,"client":"kevt-cli/0.1.0"}}
```

The daemon replies with the protocol versions it supports. Unknown fields are ignored; unknown methods return a typed error.

## Methods (v1 sketch)

| Method | Purpose |
|---|---|
| `status` | Daemon version, distribution, health, pending work |
| `apps.list` | Registered apps with installed, available and policy state |
| `apps.upgrade` / `apps.downgrade` / `apps.rollback` | Request an action; returns a job id or a typed refusal with the policy reason |
| `jobs.get` | State of a job |
| `events.subscribe` | Stream of state changes and progress (see [`events.md`](events.md)) |
| `logs.tail` | Recent log lines, optionally following |
| `repair` | Re-verify state and replay journals |
| `self_update.status` | Supervisor's own version and update state |
| `app.heartbeat` | Health heartbeat from an app (see [`health.md`](health.md)) |

Refusals always carry a machine-readable reason (for example `downgrade_not_allowed`, `below_min_downgrade_version`, `feed_rejected`), so every UI can explain a disabled button the same way.

## Open questions

- Generate the TypeScript types for `@kevt/ui-core` from Rust (for example via a JSON Schema) rather than writing them twice.
- Authentication beyond OS access control: needed?
