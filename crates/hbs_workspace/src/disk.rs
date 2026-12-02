//! The file work of the documents service. Every function here blocks on the file system and
//! runs on the gpui background executor; the results are applied on the foreground by
//! `Documents`. The temporary-file and replace steps, and the making of an app folder before
//! them, are shared with the settings writes and the UI state store; the reading under the open
//! rules with the test index of a project.

use hbs_files::{SaveBaseline, SaveFailure, SaveTarget};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_text::{TextDocument, TextError};

use crate::{
    CreateFailure, DOCUMENT_MAX_BYTES, IoFailure, LINE_MAX_BYTES, Leftover, OpenError, SaveError,
    SaveStep,
};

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
    read_document_file(&File::open(path).map_err(io)?)
}

pub(crate) fn read_document_file(mut file: &File) -> Result<TextDocument, OpenError> {
    let io = |error: io::Error| OpenError::Io(io_failure(&error));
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
/// The numerical budget is the shared text row. Here the editor owns line boundaries:
/// LF and CRLF end a line, while a lone CR remains part of its content.
pub(crate) fn long_line(document: &TextDocument) -> Option<OpenError> {
    document.lines().iter().find_map(|line| {
        let bytes = (line.content.end - line.content.start) as u64;
        (bytes > LINE_MAX_BYTES).then_some(OpenError::LineTooLong {
            line: line.number,
            bytes,
            limit: LINE_MAX_BYTES,
        })
    })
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
    require_absent(path)?;
    // A path with no parent or no file name is a root or ends in `..`: it names a folder, and
    // the check above found something there or failed.
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(CreateFailure::Exists);
    };
    let folder = fs::canonicalize(parent).map_err(|error| io(&error))?;
    Ok(folder.join(name))
}

/// Check only the leaf. A selected destination already has its physical parent pinned.
pub(crate) fn require_absent(path: &Path) -> Result<(), CreateFailure> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(CreateFailure::Exists),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(CreateFailure::Io(io_failure(&error))),
    }
}

/// The system says that nothing is at a path, or that a folder on the way is not a folder.
fn is_missing(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

impl From<hbs_files::SaveIoFailure> for IoFailure {
    fn from(failure: hbs_files::SaveIoFailure) -> Self {
        Self {
            kind: failure.kind,
            os_code: failure.os_code,
            message: failure.detail,
        }
    }
}
impl From<hbs_files::SaveLeftover> for Leftover {
    fn from(item: hbs_files::SaveLeftover) -> Self {
        Self {
            path: Arc::from(item.path),
            failure: item.failure.into(),
        }
    }
}
pub(crate) fn save_error(error: SaveFailure) -> SaveError {
    match error {
        SaveFailure::ChangedOnDisk { disk } => SaveError::ChangedOnDisk { disk },
        SaveFailure::Step {
            step,
            failure,
            leftover,
        } => SaveError::Io {
            step,
            failure: failure.into(),
            leftover: leftover.map(Into::into),
        },
    }
}

/// App writers make their own folder immediately before the temporary-file step. A missing
/// parent stays a failure of that step. A collision at an existing path is diagnosed by
/// save_file's write. A guarded settings patch still compares the target after it was built.
pub(crate) fn save_app_file(
    target: Result<SaveTarget, SaveFailure>,
    bytes: &[u8],
    baseline: SaveBaseline<'_>,
) -> Result<(), SaveFailure> {
    let target = target?;
    if let Some(folder) = target.path().parent()
        && let Err(error) = fs::create_dir(folder)
        && error.kind() != ErrorKind::AlreadyExists
    {
        return Err(SaveFailure::Step {
            step: SaveStep::WriteTemporary,
            failure: error.into(),
            leftover: None,
        });
    }
    hbs_files::save_file(target, bytes, baseline)
}

/// The bytes of the file at `target` when they are the `known` ones (`None` known: no file),
/// `Ok(None)` when they are not. At most one byte more than the known bytes is read, which is
/// enough to see that the file differs.
pub(crate) fn compare(target: &Path, known: Option<&[u8]>) -> Result<Option<Vec<u8>>, IoFailure> {
    let mut file = match File::open(target) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(known.is_none().then(Vec::new));
        }
        Err(error) => return Err(io_failure(&error)),
    };
    // A file is there where the service knew of none: an empty one too.
    let Some(known) = known else {
        return Ok(None);
    };
    let mut bytes = Vec::with_capacity(known.len());
    (&mut file)
        .take(known.len() as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_failure(&error))?;
    Ok((bytes == known).then_some(bytes))
}
