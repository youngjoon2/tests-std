//! The file work of the service. Every function here blocks on the file system and runs on
//! the gpui background executor; the results are applied on the foreground by `Documents`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_text::{TextDocument, TextError};

use crate::{DOCUMENT_MAX_BYTES, DiskVersion, IoFailure, Leftover, OpenError, SaveError, SaveStep};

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

/// Reads and parses the document file at `path` (`hbs_workspace.md` 3.1).
///
/// The size is checked before a byte is read, so a file over the limit is `TooLarge` whatever
/// its bytes are, also when they are not UTF-8: of the two open errors a file can have at once,
/// the size comes first. The read takes at most one byte more than the limit, so a file that
/// grew after the size check is `TooLarge` too and never read whole.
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
    TextDocument::parse(&bytes).map_err(|error| match error {
        TextError::InvalidUtf8 {
            valid_up_to,
            error_len,
        } => OpenError::InvalidUtf8 {
            valid_up_to,
            error_len,
        },
    })
}

fn too_large(bytes: u64) -> OpenError {
    OpenError::TooLarge {
        bytes,
        limit: DOCUMENT_MAX_BYTES,
    }
}

/// One save: the bytes to write, the bytes the service last read from or wrote to the file,
/// the target and the name of the temporary file beside it.
pub(crate) struct SaveJob<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) known: &'a [u8],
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
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(job.temporary)
        .map_err(|error| failed(SaveStep::WriteTemporary, &error, None))?;
    // From here on the temporary file exists.
    let written = file.write_all(job.bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written {
        let leftover = discard(job.temporary);
        return Err(failed(SaveStep::WriteTemporary, &error, leftover));
    }
    if let Err(error) = fs::rename(job.temporary, job.target) {
        let leftover = discard(job.temporary);
        return Err(failed(SaveStep::Replace, &error, leftover));
    }
    Ok(())
}

/// The first step: a file that is there must still hold the bytes last read or written. A
/// missing file is written anew. At most one byte more than the known bytes is read, which is
/// enough to see that the file differs; only then is the whole file read, for the version it
/// is reported with.
fn compare(job: &SaveJob<'_>) -> Result<(), SaveError> {
    let mut file = match File::open(job.target) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(failed(SaveStep::Compare, &error, None)),
    };
    let mut bytes = Vec::with_capacity(job.known.len());
    (&mut file)
        .take(job.known.len() as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| failed(SaveStep::Compare, &error, None))?;
    if bytes == job.known {
        return Ok(());
    }
    file.read_to_end(&mut bytes)
        .map_err(|error| failed(SaveStep::Compare, &error, None))?;
    Err(SaveError::ChangedOnDisk {
        disk: DiskVersion::of(&bytes),
    })
}

fn failed(step: SaveStep, error: &io::Error, leftover: Option<Leftover>) -> SaveError {
    SaveError::Io {
        step,
        failure: io_failure(error),
        leftover,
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
