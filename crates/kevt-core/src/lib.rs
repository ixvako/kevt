//! The trusted core of kevt: pure domain types and logic, with no I/O.

#![warn(missing_docs)]

mod version;
pub use version::BuildNumber;
pub use version::CalendarVersion;
pub use version::VersionError;
pub use version::WindowsVersionNumber;
pub use version::SemanticVersion;
