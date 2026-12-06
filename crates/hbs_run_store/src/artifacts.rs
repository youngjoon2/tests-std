//! The run folder's place for artifacts and the host's own measure of each declared artifact
//! (contract change P3-C2, ADR 0061 decision 9; `hbs_run_store.md`, "P3-C2"):
//!
//! ```text
//! <run folder>\artifacts\<call>\<name>      a declared artifact of one call
//! ```
//!
//! The names and bounds are real. The functions are skeletons in this package: each answers
//! [`ArtifactError::NotInThisStage`] until package P3-N4 gives the bodies (the hand cases are
//! `fixtures/s15/artifacts/outcomes.cases`) and removes the variant.

use hbs_record::version7::{ArtifactOutcome, ArtifactReport};
use hbs_schema::Digest;
use std::path::{Path, PathBuf};

/// The folder of a run folder that holds the artifacts, one folder per call.
pub const ARTIFACTS_DIR: &str = "artifacts";

/// The most bytes the measured artifact files of one run hold together: every file the host
/// measured, whatever its outcome (a `too_large` or `incomplete` file stays in the folder and
/// counts). A call whose declarations' `max_bytes` would take the run past it is not sent; a file
/// that does is [`ArtifactOutcome::TooLarge`]. A code constant (`MAX_ARTIFACT_BYTES` of
/// `hbs_catalog::session` bounds one artifact). What a pack writes beyond its declarations the host
/// cannot bound.
pub const MAX_RUN_ARTIFACT_BYTES: u64 = 16 << 30;

/// The free bytes the host leaves on the run folder's drive for the record and its attachments: a
/// call with declared artifacts is sent only when the drive has the declarations' `max_bytes` and
/// this much more free.
pub const ARTIFACT_DISK_RESERVE_BYTES: u64 = 1 << 30;

/// One declared artifact of a call, as the host holds it when the call has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared<'a> {
    pub name: &'a str,
    pub max_bytes: u64,
    /// What the call's understood reply reported under this name. `None`: no understood reply, or
    /// it did not name it.
    pub reported: Option<&'a ArtifactReport>,
}

/// The host's measure of one declared artifact: the outcome and what it measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measured {
    pub outcome: ArtifactOutcome,
    pub bytes: Option<u64>,
    pub digest: Option<Digest>,
}

/// Why the store gave no folder or measure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactError {
    /// The stage skeleton of P3-C2: package P3-N4 gives the bodies and removes this variant.
    NotInThisStage,
}

/// Creates `<run>\artifacts\<call>\` (and `artifacts\` the first time), exclusively, and gives its
/// absolute path: the `artifact_dir` of that call. Skeleton.
pub fn create_artifact_dir(run: &Path, call: &str) -> Result<PathBuf, ArtifactError> {
    let _ = (run, call);
    Err(ArtifactError::NotInThisStage)
}

/// Measures one declared artifact in `dir` (the call's folder) after the call ended: only the
/// declared name, only a regular file, and only when no segment of the path below the run folder
/// (`artifacts`, the call's folder, the file) is a link or a reparse point (else the file is not in
/// the run folder: detail `outside_run_folder`); at most `max_bytes` + 1 bytes read; `run_left` is
/// what the run may still hold. Skeleton.
pub fn measure_artifact(
    dir: &Path,
    declared: &Declared<'_>,
    run_left: u64,
) -> Result<Measured, ArtifactError> {
    let _ = (dir, declared, run_left);
    Err(ArtifactError::NotInThisStage)
}
