//! The two files of a bench (contract change P2-C, ADR 0057; `hbs_files.md` 41.1): the shared
//! layer `<name>.bench.toml` and, in the same folder, this PC's local layer
//! `<name>.bench.local.toml`. The place is that one; nothing looks for it elsewhere, and no
//! option, setting or environment variable moves it.
//!
//! The types are real. The two functions are skeletons: they answer
//! [`BenchLayerError::NotInThisStage`] until package LB-N fills them and removes the variant.

use std::path::{Path, PathBuf};

use hbs_schema::Digest;

use crate::input::{InputError, InputFile};

/// The bytes of both layers as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchLayerFiles {
    pub shared: InputFile,
    /// Where the local layer is: beside the shared file, whether or not it exists.
    pub local_path: PathBuf,
    /// `None`: the file system answered that no file has that name. Every other failure is
    /// an error, never an empty layer.
    pub local: Option<InputFile>,
}

/// What the caller expects of the local layer. The engine passes what the client saw
/// (`bench_local` of the engine control's bench input); the command line checks nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalExpect {
    Unchecked,
    Absent,
    Present(Digest),
}

/// Why the two layers were not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchLayerError {
    /// The shared file's name is not `<name>.bench.toml` with a name in front.
    NotBenchName { path: PathBuf },
    /// The shared layer could not be read, or its digest is not the expected one.
    Shared(InputError),
    /// The local layer exists and could not be read, or its digest is not the expected one.
    Local(InputError),
    /// The local layer is there and the caller expected none, or the other way round.
    LocalPresence { expected_present: bool },
    /// Skeleton: package LB-N fills the functions of this module and removes this variant.
    NotInThisStage,
}

/// The place of the local layer of the bench file `bench`: the same folder,
/// `<name>.bench.local.toml`. Nothing is read from the disk. Skeleton.
pub fn bench_local_beside(bench: &Path) -> Result<PathBuf, BenchLayerError> {
    let _ = bench;
    Err(BenchLayerError::NotInThisStage)
}

/// Reads the shared layer at `bench` and the local layer beside it (`hbs_files.md` 41.1).
/// Skeleton.
pub fn read_bench_layers(
    bench: &Path,
    expected_shared: Option<&Digest>,
    expected_local: &LocalExpect,
) -> Result<BenchLayerFiles, BenchLayerError> {
    let _ = (bench, expected_shared, expected_local);
    Err(BenchLayerError::NotInThisStage)
}
