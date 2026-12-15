# Update events

> Status: Draft 0

Structured events the engine emits for every update. They go to the local JSONL log, to IPC subscribers and to the distribution's `EventSink` (for example a vendor backend).

## Event types

`discovered`, `downloaded`, `verified`, `installing`, `probation_started`, `promoted`, `rolled_back`, `failed`, `feed_rejected`, `self_update_*` variants.

## Shape

```json
{
  "event_version": 1,
  "event_id": "uuid",
  "type": "rolled_back",
  "at": "2026-01-01T00:20:00Z",
  "app_id": "com.acme.monitor",
  "from_version": "1.5.0",
  "to_version": "1.4.2",
  "journal_id": "uuid",
  "feed_counter": 42,
  "reason": { "code": "health_check_failed", "detail": "service AcmeMonitor restarted 3 times" }
}
```

## Rules

- `event_id` makes delivery idempotent; sinks may receive the same event more than once.
- Events never contain secrets, credentials or resolved artifact URLs.
- Sinks are best-effort and buffered: a sink failure never blocks or changes an update.
