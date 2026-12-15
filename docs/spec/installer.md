# Installer contract

> Status: Draft 0

How kevt runs an installer for `kind = "exec"` artifacts and decides whether it worked. Other kinds (archive unpack, MSI, pkg, deb) map onto the same outcomes.

## Invocation

kevt runs the verified artifact (or a command the registration names) with:

| Argument | Meaning |
|---|---|
| `--kevt-action install\|uninstall\|rollback` | What to do |
| `--kevt-target-dir <path>` | Side-by-side directory for this version |
| `--kevt-version <version>` | Version being installed |
| `--kevt-from-version <version>` | Version being replaced, if any |

The installer runs non-interactively, with no user session assumed, and gets a timeout from the registration (default to be decided).

## Outcome

| Exit code | Meaning | kevt does |
|---|---|---|
| 0 | Success | Start probation |
| 10 | Success, reboot required | Mark reboot pending; start probation after reboot |
| 20 | Retryable failure (locked files, busy) | Retry with backoff, up to a limit |
| any other | Failure | Roll back to `last_known_good` |
| timeout | Failure | Kill the process tree, then roll back |

Installer output is captured into kevt's logs with secrets redacted.

## Open questions

- Exact exit-code numbers: align with MSI conventions (3010 for reboot) or keep kevt's own?
- Should installers be able to write a structured result file in addition to the exit code?
