# Rust cheat sheet from kevt's own code

Short reminders, each pointing at where you wrote it in `crates/kevt-core/src/version.rs`. Python comparisons are in brackets. Update it as you learn more.

## Types

| Idea | Where | Reminder |
|---|---|---|
| Newtype (tuple struct) | `BuildNumber(u64)` | One private field makes a distinct type. [`NewType`, but enforced] |
| Named-field struct | `WindowsVersionNumber` | Fields are private by default; `new` is the public way in. [`@dataclass`] |
| `impl` block | `impl BuildNumber` | Methods live apart from the data. `new` is only a naming convention, not a constructor. |
| `Self` | `Self(number)`, `Self { major, .. }` | The type named in `impl`. |
| Enum | `VersionError` | Exactly one variant at a time; `match` must cover all. [exception classes, but closed] |
| `derive` | `#[derive(Debug, Ord, Copy, ..)]` | Asks the compiler to write the trait impl. Ordering follows **field declaration order**. |

## Ownership

| Idea | Reminder |
|---|---|
| Move | `let b = a;` or passing by value hands the value over; `a` is unusable after. |
| `Copy` | Small plain data is duplicated instead of moved (`BuildNumber`, `WindowsVersionNumber`). Not possible for `String` or `Vec`. |
| Borrow `&` | Read-only loan: `fn parse(text: &str)`. The caller keeps ownership. |
| `&mut` | A loan that allows changes. Many readers **or** one writer. |
| Clone | Asks for a real second copy. Don't add it only to silence a compiler error. |

## Errors

| Idea | Where | Reminder |
|---|---|---|
| `Result<T, E>` | `parse` returns `Result<Self, VersionError>` | `Ok(value)` or `Err(reason)`. [no exceptions] |
| `match` on a `Result` | the earlier `halve` practice | Handle both arms; no `unwrap` in production code. |
| `?` | `parse` and `parse_part` | On `Ok`, gives the value. On `Err`, returns that error from the **current** function at once. |
| Own error from another | `Err(_) => Err(VersionError::NumberOutOfRange)` | Translate the cause into the crate's own error type. |
| `try_from` | `u16::try_from(number)` | Narrowing that can fail, instead of silently cutting a number. |

## Text and collections

| Idea | Where | Reminder |
|---|---|---|
| `&str` | all `parse` functions | Borrowed text. Pieces from `split` are views into the original, not copies. |
| Split and collect | `text.split('.').collect::<Vec<&str>>()` | `split` is lazy (like a generator); `collect` needs the target type. |
| Turbofish | `text.parse::<u64>()` | Passes a **type** to a generic function. |
| Indexing | `parts[0]` | Panics if out of range, so check `len()` first. |

## Tests

| Idea | Reminder |
|---|---|
| `#[cfg(test)] mod tests` | Unit tests live in the file they test; they can see private items. |
| `assert!`, `assert_eq!` | Equality needs `PartialEq` and `Debug`. |
| `matches!(value, Pattern)` | One-line check of a variant: `matches!(x, Err(VersionError::Empty))`. |
| Test first | Write a table of accepted and rejected inputs, then the tests, then the code. |

## Docs and lints

| Idea | Reminder |
|---|---|
| `///` | Documents the item **below**. `//!` documents the item **containing** it. Four slashes is an ordinary comment. |
| `# Errors` | Doc section listing when a function returns `Err`. |
| Checks | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p kevt-core`. |
