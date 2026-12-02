//! The two files of a bench (contract change P2-C, ADR 0057; `hbs_files.md` 41.1): the shared
//! layer `<name>.bench.toml` and, in the same folder, this PC's local layer
//! `<name>.bench.local.toml`. The place is that one; nothing looks for it elsewhere, and no
//! option, setting or environment variable moves it.
//!
//! A local layer is absent only when the shared layer's folder has no directory entry of its name
//! (judgment J131). A name that is there and cannot be read (a link without its target, a loop of
//! links, a folder, no permission, a limit), and a folder that no longer answers, are errors that
//! name the file: the bench is then not used with its shared layer alone (honesty 7).

use std::fs;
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
    /// `None`: the shared layer's folder has no entry of that name. Every other failure is an
    /// error, never an empty layer.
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
/// absent only when the folder has no directory entry of its name (the entry's own metadata,
/// links not followed, answers `NotFound`, and the folder itself is then listed); a name that is
/// there and cannot be read (a link without its target, a loop of links, a folder, no
/// permission, a limit) and a folder that does not answer are [`BenchLayerError::Local`].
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
    let local = local_layer(
        &local_path,
        |path| fs::symlink_metadata(path).map(drop),
        |folder| fs::read_dir(folder).map(drop),
        |path| read_limited_exact(path, InputClass::BenchLocal.limits()),
    )
    .map_err(BenchLayerError::Local)?;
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

/// The local layer at `path` (judgment J131): `entry` asks for the directory entry of that name
/// without following a link, `folder` lists the folder, `read` reads the bytes.
///
/// - An entry is there: its bytes, or the read's failure (a link without its target answers
///   `NotFound` on the read: that is an error, never an absent layer).
/// - No entry (`NotFound`): absent only when the folder answers as a listable folder; a folder
///   that does not (gone, a share cut off) is the folder's failure.
/// - Any other answer of `entry`: an error.
fn local_layer(
    path: &Path,
    entry: impl FnOnce(&Path) -> io::Result<()>,
    folder: impl FnOnce(&Path) -> io::Result<()>,
    read: impl FnOnce(&Path) -> io::Result<InputFile>,
) -> Result<Option<InputFile>, InputError> {
    match entry(path) {
        Ok(()) => read(path)
            .map(Some)
            .map_err(|error| input_error(path, &error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let place = match path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => parent,
                _ => Path::new("."),
            };
            folder(place)
                .map(|()| None)
                .map_err(|error| input_error(path, &error))
        }
        Err(error) => Err(input_error(path, &error)),
    }
}

#[cfg(test)]
mod tests {
    //! The decision of [`local_layer`] for each answer of the file system, the answers made by
    //! hand: what a real disk gives only in a race (a folder cut off after the shared layer was
    //! read) is held here. The real disk's cases are `tests/bench_layers`.

    use super::*;

    fn answer(kind: io::ErrorKind) -> io::Result<()> {
        Err(io::Error::new(kind, format!("EXAMPLE {kind:?}")))
    }

    fn file(path: &Path) -> io::Result<InputFile> {
        Ok(InputFile {
            path: path.to_path_buf(),
            bytes: b"schema = 1\n".to_vec(),
            digest: crate::digest(b"schema = 1\n"),
        })
    }

    fn read_error(path: &Path, detail: &str) -> InputError {
        InputError::Read {
            path: path.to_path_buf(),
            detail: detail.to_owned(),
        }
    }

    /// Catches an absent layer made of an entry that cannot be read (a link without its
    /// target), of a folder that does not answer, and of any answer but `NotFound`; and a
    /// listed folder without the entry read as an error.
    #[test]
    fn absent_is_only_no_entry_in_a_folder_that_answers() {
        let path = Path::new("C:\\EXAMPLE\\벤치 폴더\\desk3.bench.local.toml");
        let folder = Path::new("C:\\EXAMPLE\\벤치 폴더");
        // No entry, the folder lists: absent, and the folder asked is the layer's own.
        let mut asked = None;
        assert_eq!(
            local_layer(
                path,
                |_| answer(io::ErrorKind::NotFound),
                |place| {
                    asked = Some(place.to_path_buf());
                    Ok(())
                },
                |_| panic!("no entry is not read"),
            ),
            Ok(None)
        );
        assert_eq!(asked.as_deref(), Some(folder));
        // No entry, and the folder does not answer: the folder's failure.
        assert_eq!(
            local_layer(
                path,
                |_| answer(io::ErrorKind::NotFound),
                |_| answer(io::ErrorKind::NotFound),
                |_| panic!("no entry is not read"),
            ),
            Err(read_error(path, "EXAMPLE NotFound"))
        );
        // An entry whose read finds nothing (a link without its target): an error.
        assert_eq!(
            local_layer(
                path,
                |_| Ok(()),
                |_| panic!("the folder is not asked when the entry is there"),
                |_| Err(io::Error::new(io::ErrorKind::NotFound, "EXAMPLE dangling")),
            ),
            Err(read_error(path, "EXAMPLE dangling"))
        );
        // Any other answer about the entry: an error.
        assert_eq!(
            local_layer(
                path,
                |_| answer(io::ErrorKind::PermissionDenied),
                |_| panic!("the folder is not asked"),
                |_| panic!("not read"),
            ),
            Err(read_error(path, "EXAMPLE PermissionDenied"))
        );
        // An entry that reads: its bytes.
        assert_eq!(
            local_layer(path, |_| Ok(()), |_| panic!("not asked"), file),
            Ok(Some(file(path).unwrap_or_else(|e| panic!("{e}"))))
        );
        // A bare name: its folder is the current one.
        let bare = Path::new("desk3.bench.local.toml");
        let mut asked = None;
        assert_eq!(
            local_layer(
                bare,
                |_| answer(io::ErrorKind::NotFound),
                |place| {
                    asked = Some(place.to_path_buf());
                    Ok(())
                },
                |_| panic!("no entry is not read"),
            ),
            Ok(None)
        );
        assert_eq!(asked.as_deref(), Some(Path::new(".")));
    }
}
