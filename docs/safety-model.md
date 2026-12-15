# Safety model

Every design, change and review is checked against these invariants. A feature that would break one is not done, however well it works otherwise.

## Invariants

1. **Side-by-side versions.** Each app has `current` and `last_known_good`. A new version never overwrites the version it may need to roll back to.
2. **Journal before mutation.** Every change to installed software or state is recorded in an append-only journal before it happens. On startup, interrupted entries are replayed or rolled back before anything else runs.
3. **Verify before install.** Artifacts are downloaded to a temp area. Size, SHA-256, the feed's signature by a pinned key, the feed's expiry and its monotonic counter are all verified before installation starts.
4. **No silent downgrade.** The highest accepted feed counter per source is persisted. A feed with a lower counter, an expired feed or an unsigned feed is rejected and reported. A manual downgrade happens only when the release's policy allows it (`allow_downgrade`, `min_downgrade_version`); an automatic rollback additionally requires `rollback_safe` and an available prior artifact.
5. **Probation and automatic rollback.** After installation, the app is on probation for a configured period. Crashes, failed health checks or a missing heartbeat during probation trigger rollback to `last_known_good`. Only a passed probation promotes the new version.
6. **Isolate critical updates.** An app marked connectivity-critical (one whose failure could cut the machine off from its update source) is never updated in the same transaction as anything else, and uses a dead-man timer: if the engine can't confirm connectivity in time, it rolls back.
7. **Locked sources.** A distribution can lock its source and trust root. A locked engine never fetches from anywhere else, whatever a feed, a user or an app registration says.
8. **Public keys only.** Devices hold only the public keys needed to verify. Private signing keys never exist on endpoints.
9. **The supervisor survives itself.** Self-update follows the same rules, with `kevt-launcher` as the independent party that rolls a failed daemon back.

## Threats in scope

- Tampered or substituted artifacts and feeds (network attacker, compromised mirror)
- Replay of old, valid-but-vulnerable feeds (rollback and freeze attacks)
- Power loss, crashes, reboots and locked files during an update
- A broken release that installs cleanly but crashes or misbehaves
- Unprivileged local users trying to drive the daemon (IPC access control)

## Threats out of scope (for now)

- Compromise of the vendor's signing keys (mitigation via key rotation and thresholds is an open question; see ADR backlog)
- A privileged local attacker (administrator or root can already do anything)

## Acceptance gates for kevt v1

Nothing is "v1" that fails one of these:

- Singleton contention: a second daemon for the same distribution can't start
- Survives reboot and user logout; runs without any user logged in
- Rejects corrupted artifacts, wrong signatures, expired feeds and lower counters
- Downgrade and rollback allow/deny policy matrix
- Probation failure rolls back; probation success promotes
- Power-loss matrix: interruption at every journal step recovers to a consistent state
- Offline behaviour: bounded exponential backoff with jitter, no busy loops
- Self-update: a failing new daemon is rolled back by the launcher
- Smoke tests on Windows, macOS and Ubuntu
- The reference GUI degrades cleanly when the daemon is unreachable
