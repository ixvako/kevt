use serde::{Deserialize, Serialize};

/// How an artifact is installed on a device.
///
/// Matches the `artifact.kind` field in `docs/spec/feed.md`. Written in
/// lowercase in JSON (for example `"exec"`).
///
/// Marked `#[non_exhaustive]` because more kinds (such as archive, MSI, pkg
/// and deb) will be added later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    /// An executable installer following the kevt installer contract.
    Exec,
}

#[cfg(test)]
mod tests;
