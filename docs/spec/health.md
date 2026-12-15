# Health checks and probation

> Status: Draft 0

After a new version is installed, kevt keeps it on **probation** for the registered duration. If any health check fails during probation, kevt rolls back to `last_known_good`. If all checks pass for the full period, the version is promoted and becomes the new `last_known_good`.

## Check kinds

| Kind | Healthy when | Works for |
|---|---|---|
| `service` | The OS service (Windows SCM, launchd, systemd) is running and hasn't restarted | Services and daemons |
| `process` | A named process is running and hasn't exited abnormally | Long-running user-space apps |
| `http` | A local URL returns 2xx within a timeout | Apps with a health endpoint |
| `command` | A command exits 0 within a timeout | Anything scriptable |
| `heartbeat` | The app sends a heartbeat over kevt's IPC at least every `interval` | Apps that want to report their own health |

Each check has an interval, a timeout and a failure threshold (consecutive failures before it counts as failed).

## Heartbeat

The app connects to the distribution's IPC endpoint and sends `{"method":"app.heartbeat","params":{"app_id":"…","status":"ok"}}` (see [`ipc.md`](ipc.md)). A missing heartbeat during probation counts as a failure. This is the only part of kevt that an app might call directly, and tiny SDKs may wrap it.

## Crash detection

`service` and `process` checks treat abnormal exits and unexpected restarts as failures. Platform crash reports (Windows Error Reporting, macOS crash reports, systemd coredumps) may be added as extra signals later.

## Critical apps

For `critical = true` apps, probation also requires that the source is reachable before a dead-man timer expires. If kevt can't confirm connectivity in time, it rolls back.

## Open questions

- Can an app extend its own probation (for slow warm-ups)?
- Does a rollback itself go through a probation period?
