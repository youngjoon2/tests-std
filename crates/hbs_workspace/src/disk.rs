//! The file work of the documents service. Every function here blocks on the file system and
//! runs on the gpui background executor; the results are applied on the foreground by
//! `Documents`. The temporary-file and replace steps, and the making of an app folder before
//! them, are shared with the settings writes and the UI state store; the reading under the open
//! rules with the test index of a project.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_text::{TextDocument, TextError};

use crate::version::VersionChain;
use crate::{
    CreateFailure, DOCUMENT_MAX_BYTES, DiskVersion, IoFailure, LINE_MAX_BYTES, Leftover, OpenError,
    SaveError, SaveStep,
};

/// The bytes one read of a file takes while its version is computed. A code constant (RS-5).
const READ_BUFFER: usize = 64 * 1024;

/// What the system said about a failed file operation.
pub(crate) fn io_failure(error: &io::Error) -> IoFailure {
    IoFailure {
        kind: error.kind(),
        os_code: error.raw_os_error(),
        message: error.to_string(),
    }
}

/// The path the file system resolves `path` to (`hbs_workspace.md` 3.2). Two paths name one
/// file when these are equal.
pub(crate) fn resolve(path: &Path) -> Result<PathBuf, OpenError> {
    fs::canonicalize(path).map_err(|error| OpenError::Io(io_failure(&error)))
}

/// Reads and parses the document file at `path` (`hbs_workspace.md` 3.1, 27.18). `open`,
/// `reload` and the test index of a project read with it.
///
/// The size is checked before a byte is read, so a file over the limit is `TooLarge` whatever
/// its bytes are, also when they are not UTF-8: of the open errors a file can have at once,
/// the size comes first. The read takes at most one byte more than the limit, so a file that
/// grew after the size check is `TooLarge` too and never read whole. Lines exist only in UTF-8
/// text, so the line length comes after UTF-8: the first line whose content is longer than
/// `LINE_MAX_BYTES` is `LineTooLong`, and the file is not opened.
pub(crate) fn read_document(path: &Path) -> Result<TextDocument, OpenError> {
    let io = |error: io::Error| OpenError::Io(io_failure(&error));
    let mut file = File::open(path).map_err(io)?;
    let size = file.metadata().map_err(io)?.len();
    if size > DOCUMENT_MAX_BYTES {
        return Err(too_large(size));
    }
    // `size` is at most `DOCUMENT_MAX_BYTES` (2 MiB), so it fits a `usize`.
    let mut bytes = Vec::with_capacity(size as usize);
    (&mut file)
        .take(DOCUMENT_MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    let read = bytes.len() as u64;
    if read > DOCUMENT_MAX_BYTES {
        // The file grew while it was read; its size now is at least what was read.
        let now = file.metadata().map_err(io)?.len();
        return Err(too_large(now.max(read)));
    }
    let document = TextDocument::parse(&bytes).map_err(|error| match error {
        TextError::InvalidUtf8 {
            valid_up_to,
            error_len,
        } => OpenError::InvalidUtf8 {
            valid_up_to,
            error_len,
        },
    })?;
    match long_line(&document) {
        Some(error) => Err(error),
        None => Ok(document),
    }
}

fn too_large(bytes: u64) -> OpenError {
    OpenError::TooLarge {
        bytes,
        limit: DOCUMENT_MAX_BYTES,
    }
}

/// The first line of `document` whose content (`hbs_text::Line::content`: without its line
/// break and, on line 1, without the byte order mark) holds more than `LINE_MAX_BYTES` bytes,
/// as the open error that names it (27.18 item 2). A line of exactly the limit is opened.
fn long_line(document: &TextDocument) -> Option<OpenError> {
    document.lines().iter().find_map(|line| {
        let bytes = (line.content.end - line.content.start) as u64;
        (bytes > LINE_MAX_BYTES).then_some(OpenError::LineTooLong {
            line: line.number,
            bytes,
            limit: LINE_MAX_BYTES,
        })
    })
}

/// Creates `folder`, one level, when it is not there (S2-CG decisions 21 item 3): an app
/// folder is made by the writer that needs it, just before its temporary file. Its parent is
/// never created. Something already at the path is left as it is; the temporary file then
/// fails on its own. A failure is the temporary-file step's, with the system's answer: the
/// temporary file has nowhere to go, and none was made.
pub(crate) fn make_folder(folder: &Path) -> Result<(), WriteFailure> {
    match fs::create_dir(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(WriteFailure {
            step: SaveStep::WriteTemporary,
            failure: io_failure(&error),
            leftover: None,
        }),
    }
}

/// Checks what a new document at `path` needs from the disk (`hbs_workspace.md` 27.3 item 1),
/// in this order: the parent folder is there, nothing is at the path, and the path resolves.
/// The answer is the canonical path the document will be bound to: the canonical parent folder
/// with the file name, since the file itself does not exist (the rule of 3.2 for a file that is
/// not there yet). Whether a document of that file is open is the foreground's question.
pub(crate) fn check_create(path: &Path) -> Result<PathBuf, CreateFailure> {
    let io = |error: &io::Error| CreateFailure::Io(io_failure(error));
    if let Some(parent) = path.parent() {
        match fs::metadata(parent) {
            Ok(metadata) if metadata.is_dir() => {}
            // Something is there, but no folder.
            Ok(_) => return Err(CreateFailure::ParentMissing),
            Err(error) if is_missing(&error) => return Err(CreateFailure::ParentMissing),
            Err(error) => return Err(io(&error)),
        }
    }
    match fs::symlink_metadata(path) {
        Ok(_) => return Err(CreateFailure::Exists),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io(&error)),
    }
    // A path with no parent or no file name is a root or ends in `..`: it names a folder, and
    // the check above found something there or failed.
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(CreateFailure::Exists);
    };
    let folder = fs::canonicalize(parent).map_err(|error| io(&error))?;
    Ok(folder.join(name))
}

/// The system says that nothing is at a path, or that a folder on the way is not a folder.
fn is_missing(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// What a save may find at the target and still write (`hbs_workspace.md` 3.7, 27.3).
pub(crate) enum Baseline<'a> {
    /// `SaveMode::IfUnchanged`: the bytes this service last read from or wrote to the file, or
    /// `None` for a created document, which has none. A missing file is written anew.
    Known(Option<&'a [u8]>),
    /// `SaveMode::Overwrite`: the version the user was shown (`DiskVersion::missing` for "no
    /// file").
    Seen(&'a DiskVersion),
}

/// One save: the bytes to write, what the target may hold, the target and the name of the
/// temporary file beside it.
pub(crate) struct SaveJob<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) baseline: Baseline<'a>,
    pub(crate) target: &'a Path,
    pub(crate) temporary: &'a Path,
}

/// Writes `job.bytes` to `job.target` in the three steps of `hbs_workspace.md` 3.7.
///
/// On a failure nothing was written to the target, and a temporary file that was made has
/// been removed. When removing it fails too, the error of the failed step carries that second
/// cause as its `leftover` (contract 27, S2-CG plan OD-14).
pub(crate) fn save_document(job: &SaveJob<'_>) -> Result<(), SaveError> {
    compare(job)?;
    write_replacing(job.bytes, job.target, job.temporary).map_err(
        |WriteFailure {
             step,
             failure,
             leftover,
         }| SaveError::Io {
            step,
            failure,
            leftover,
        },
    )
}

/// A failed write of the temporary-file and replace steps.
pub(crate) struct WriteFailure {
    pub(crate) step: SaveStep,
    pub(crate) failure: IoFailure,
    pub(crate) leftover: Option<Leftover>,
}

/// The second and third steps of a save (`hbs_workspace.md` 3.7 item 4): create the temporary
/// file beside the target exclusively, write and flush the bytes, and replace the target with
/// it. A crash leaves the old file or the new one, never a cut one. On a failure the target is
/// as it was and the temporary file is removed, or named in `leftover` when it could not be.
pub(crate) fn write_replacing(
    bytes: &[u8],
    target: &Path,
    temporary: &Path,
) -> Result<(), WriteFailure> {
    let failed = |step, error: &io::Error, leftover| WriteFailure {
        step,
        failure: io_failure(error),
        leftover,
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| failed(SaveStep::WriteTemporary, &error, None))?;
    // From here on the temporary file exists.
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written {
        let leftover = discard(temporary);
        return Err(failed(SaveStep::WriteTemporary, &error, leftover));
    }
    if let Err(error) = fs::rename(temporary, target) {
        let leftover = discard(temporary);
        return Err(failed(SaveStep::Replace, &error, leftover));
    }
    Ok(())
}

/// The first step: the file at the target must be one the baseline lets the save replace.
///
/// For known bytes at most one byte more than them is read, which is enough to see that the
/// file differs; only then is the rest of the file read, a buffer at a time, for the version
/// it is reported with. For a seen version and for a created document the version of the
/// whole file is computed the same way: the file is never held in memory whole (S2-CG
/// decisions 11).
fn compare(job: &SaveJob<'_>) -> Result<(), SaveError> {
    let file = match File::open(job.target) {
        Ok(file) => Some(file),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(failed_compare(&error)),
    };
    let changed = |disk| Err(SaveError::ChangedOnDisk { disk });
    match (&job.baseline, file) {
        (Baseline::Known(_), None) => Ok(()),
        (Baseline::Known(None), Some(mut file)) => {
            changed(version_of_rest(&mut file, VersionChain::new())?)
        }
        (Baseline::Known(Some(known)), Some(mut file)) => {
            let mut bytes = Vec::with_capacity(known.len());
            (&mut file)
                .take(known.len() as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| failed_compare(&error))?;
            if bytes == *known {
                return Ok(());
            }
            let mut chain = VersionChain::new();
            chain.feed(&bytes);
            drop(bytes);
            changed(version_of_rest(&mut file, chain)?)
        }
        (Baseline::Seen(seen), None) if seen.is_missing() => Ok(()),
        (Baseline::Seen(_), None) => changed(DiskVersion::missing()),
        (Baseline::Seen(seen), Some(mut file)) => {
            let disk = version_of_rest(&mut file, VersionChain::new())?;
            if disk == **seen {
                Ok(())
            } else {
                changed(disk)
            }
        }
    }
}

/// The version of what `chain` was fed followed by the rest of `file`, read a buffer at a
/// time. A failed read is the compare step's failure.
fn version_of_rest(file: &mut File, mut chain: VersionChain) -> Result<DiskVersion, SaveError> {
    let mut buffer = vec![0; READ_BUFFER];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => return Ok(chain.finish()),
            Ok(read) => chain.feed(&buffer[..read]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(failed_compare(&error)),
        }
    }
}

fn failed_compare(error: &io::Error) -> SaveError {
    SaveError::Io {
        step: SaveStep::Compare,
        failure: io_failure(error),
        leftover: None,
    }
}

/// Removes the temporary file of a failed save. When the removal fails, the file stays behind
/// and the answer says which file it is and why it stayed.
fn discard(temporary: &Path) -> Option<Leftover> {
    fs::remove_file(temporary).err().map(|error| Leftover {
        path: Arc::from(temporary),
        failure: io_failure(&error),
    })
}
