use std::num::NonZeroU64;
use serde::{Deserialize, Serialize};
use super::artifact_kind::ArtifactKind;
use super::sha256::Sha256;

/// Downloadable installer metadata for a release.
///
/// Matches the `artifact` object in `docs/spec/feed.md`. Unknown JSON fields
/// are rejected. Each field enforces its own invariant (`Sha256`,
/// `NonZeroU64`, `ArtifactKind`), so no invalid `Artifact` can be built from
/// deserialisation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// Opaque handle that a `Source` resolves to a download location.
    pub locator: String,
    /// Expected SHA-256 digest of the downloaded artifact bytes.
    pub sha256: Sha256,
    /// Expected file size in bytes (must be at least `1`).
    pub size: NonZeroU64,
    /// How the artifact is installed.
    pub kind: ArtifactKind,
}

#[cfg(test)]
mod tests;

