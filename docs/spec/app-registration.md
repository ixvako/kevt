# App registration

> Status: Draft 0

An application's own installer registers it with a kevt distribution by writing one file into that distribution's registration directory. Registration is **idempotent**: rewriting the same file is safe, and an installer never starts a second supervisor.

## Location

`<distribution config dir>/apps.d/<app-id>.toml`, writable only by administrators or root. The exact directory per OS is defined by the distribution.

## Example

```toml
spec_version = 1
id = "com.acme.monitor"            # stable, reverse-DNS style
name = "Acme Monitor"
version_scheme = "semver"          # semver, calver, windows or build; fixed once registered

[install]
kind = "exec"                      # see installer.md
root = "C:\\Program Files\\Acme\\Monitor"

[source]
feed = "acme-default"              # a source defined by the distribution, or a feed URL if allowed

[probation]
duration = "15m"
critical = false                   # connectivity-critical apps are updated alone, with a dead-man timer

[[health]]
kind = "service"                   # see health.md
name = "AcmeMonitor"

[[health]]
kind = "http"
url = "http://127.0.0.1:8080/healthz"
interval = "30s"
```

## Rules

- `id` must be unique within a distribution and never changes for the life of the app. It is a non-empty ASCII string containing only lowercase letters (`a-z`), digits (`0-9`), `.`, `-` and `_`, and must not contain `..` or path separators (it is used in file and directory names across platforms).
- `version_scheme` is required and never changes for the life of the app ([ADR 0003](../decisions/0003-fixed-version-schemes.md)). A registration that changes it is rejected with a version scheme error.
- A locked distribution ignores any `source` that isn't one of its own.
- kevt validates the file on load and reports invalid registrations instead of guessing.

## Open questions

- Should registration also be possible over IPC (for installers that can't write files)?
- How is unregistration (uninstall) signalled: delete the file, or a tombstone?
