//! The two files of a bench (contract change P2-C, ADR 0057; `hbs_files.md` 41.1): the shared
//! layer `<name>.bench.toml` and, in the same folder, this PC's local layer
//! `<name>.bench.local.toml`. The place is that one; nothing looks for it elsewhere, and no
//! option, setting or environment variable moves it.
//!
//! A local layer is absent only when the file system answers that no file has its name. Every
//! other failure to read it is an error that names the file: the bench is then not used with
//! its shared layer alone (honesty 7).

use std::io;
use std::path::{Path, PathBuf};

use hbs_schema::Digest;

use crate::input::{InputError, InputFile};
use crate::limits::{InputClass, input_error, read_input_limited, read_limited_exact};

/// The suffix of a shared layer's file name (`desk3.bench.toml`).
const SHARED_SUFFIX: &str = ".bench.toml";

/// The suffix of a local layer's file name (`desk3.bench.local.toml`, `hbs_bench::local`).
const LOCAL_SUFFIX: &str = hbs_bench::local::LOCAL_SUFFIX;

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
}

/// The place of the local layer of the bench file `bench`: the same folder,
/// `<name>.bench.local.toml`. The path must end with its last component, and that component with
/// `.bench.toml`, letter case included, with a name in front of it (a path that is not Unicode
/// is not one); otherwise [`BenchLayerError::NotBenchName`]. The place is the path as given with
/// that suffix replaced, so it is written as the caller wrote the bench (its separators kept).
/// Nothing is read from the disk.
pub fn bench_local_beside(bench: &Path) -> Result<PathBuf, BenchLayerError> {
    let named = bench
        .file_name()
        .and_then(|file_name| file_name.to_str())
        .and_then(|file_name| file_name.strip_suffix(SHARED_SUFFIX))
        .is_some_and(|name| !name.is_empty());
    let front = bench
        .to_str()
        .and_then(|text| text.strip_suffix(SHARED_SUFFIX));
    match front {
        Some(front) if named => Ok(PathBuf::from(format!("{front}{LOCAL_SUFFIX}"))),
        _ => Err(BenchLayerError::NotBenchName {
            path: bench.to_path_buf(),
        }),
    }
}

/// Reads the shared layer at `bench` and the local layer beside it (`hbs_files.md` 41.1).
///
/// The shared layer is read under the limits of [`InputClass::Bench`] and held against
/// `expected_shared` when it is given ([`BenchLayerError::Shared`]). The local layer
/// ([`bench_local_beside`]) is read under the limits of [`InputClass::BenchLocal`]: it is
/// absent only when the system answers that the name does not exist (`NotFound`); every other
/// failure (a folder of that name, no permission, a limit) is [`BenchLayerError::Local`].
/// `expected_local` is what the caller saw: [`LocalExpect::Absent`] with a layer there, or
/// [`LocalExpect::Present`] without one, is [`BenchLayerError::LocalPresence`];
/// [`LocalExpect::Present`] with other bytes is [`BenchLayerError::Local`] with
/// [`InputError::DigestMismatch`]. The bytes are not decoded.
pub fn read_bench_layers(
    bench: &Path,
    expected_shared: Option<&Digest>,
    expected_local: &LocalExpect,
) -> Result<BenchLayerFiles, BenchLayerError> {
    let local_path = bench_local_beside(bench)?;
    let shared = read_input_limited(bench, expected_shared, InputClass::Bench.limits())
        .map_err(BenchLayerError::Shared)?;
    let local = match read_limited_exact(&local_path, InputClass::BenchLocal.limits()) {
        Ok(file) => Some(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(BenchLayerError::Local(input_error(&local_path, &error)));
        }
    };
    match (expected_local, &local) {
        (LocalExpect::Unchecked, _) => {}
        (LocalExpect::Absent, None) => {}
        (LocalExpect::Absent, Some(_)) => {
            return Err(BenchLayerError::LocalPresence {
                expected_present: false,
            });
        }
        (LocalExpect::Present(_), None) => {
            return Err(BenchLayerError::LocalPresence {
                expected_present: true,
            });
        }
        (LocalExpect::Present(expected), Some(file)) => {
            if file.digest != *expected {
                return Err(BenchLayerError::Local(InputError::DigestMismatch {
                    path: file.path.clone(),
                    expected: expected.clone(),
                    actual: file.digest.clone(),
                }));
            }
        }
    }
    Ok(BenchLayerFiles {
        shared,
        local_path,
        local,
    })
}
