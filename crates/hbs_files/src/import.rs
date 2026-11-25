//! One import of one test file: the path rule and the read (design 6.3, 6.8; S2-C plan
//! section 2 item 15). Following the imports of imported files is `hbs_plan::close_imports`'s.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use hbs_text::ByteRange;

use crate::excerpt::{Excerpt, excerpt};
use crate::input::{InputFile, resolve_sibling};
use crate::limits::{InputClass, read_limited_exact};

/// What reading one written import gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportRead {
    /// The file, read as exact bytes, at the path the rule formed.
    File { path: PathBuf, file: InputFile },
    /// No file is at the formed path.
    Missing,
    /// A file is there under a name of other letter case; `on_disk` is the name on disk.
    CaseMismatch { on_disk: String },
    /// The bytes of the file at `path` are not UTF-8 from byte `valid_up_to` on; `excerpt` is
    /// the excerpt at that byte.
    NotText {
        path: PathBuf,
        valid_up_to: usize,
        excerpt: Option<Box<Excerpt>>,
    },
    /// The written path is not a relative path with `/` (the rule of
    /// [`resolve_sibling`](crate::resolve_sibling)), as written.
    PathForm { text: String },
    /// The file is there and could not be read. `detail` is the system's message.
    Unreadable { path: PathBuf, detail: String },
}

/// Maps a disk read to the plan reader's answer without another read or parse. The formed
/// Unicode path, exact bytes and digest are retained; failure kinds keep their meanings.
/// The caller may retain the read file for diagnostics and the run's input list.
pub fn import_source(read: &ImportRead) -> hbs_plan::ImportSource {
    use hbs_plan::ImportSource;
    match read {
        ImportRead::File { path, file } => ImportSource::File {
            path: path.to_string_lossy().into_owned(),
            bytes: file.bytes.clone(),
            digest: file.digest.clone(),
        },
        ImportRead::Missing => ImportSource::Missing,
        ImportRead::CaseMismatch { on_disk } => ImportSource::CaseMismatch {
            on_disk: on_disk.clone(),
        },
        ImportRead::NotText { .. } => ImportSource::NotText,
        ImportRead::PathForm { text } => ImportSource::PathForm { text: text.clone() },
        ImportRead::Unreadable { detail, .. } => ImportSource::Unreadable {
            detail: detail.clone(),
        },
    }
}

/// Reads the import `written` of the file `importing_file`: the path relative to that file's
/// folder with `/` between segments ([`resolve_sibling`]), the letter case of each written
/// segment compared with the names on disk, then the exact bytes as
/// [`read_input`](crate::read_input) reads them. It does not parse `.hbt`.
///
/// A segment is looked up in the listing of its folder: the entry with exactly its name, else
/// one whose name differs in letter case only (Unicode lower case; the first such name in byte
/// order when there are several), else the file is [`ImportRead::Missing`]. A difference in
/// letter case is [`ImportRead::CaseMismatch`] with the written path spelled as on disk (`.` and
/// `..` as written), on any file system, so the same files give the same answer everywhere. A
/// folder that cannot be listed for another reason than not being there is
/// [`ImportRead::Unreadable`].
pub fn read_import(importing_file: &Path, written: &str) -> ImportRead {
    read_import_in(
        importing_file,
        written,
        hbs_schema::language::Language::English,
    )
}

/// [`read_import`] whose detail of an exceeded limit is in `lang` (FR-ALL-18).
pub fn read_import_in(
    importing_file: &Path,
    written: &str,
    lang: hbs_schema::language::Language,
) -> ImportRead {
    let formed = match resolve_sibling(importing_file, written) {
        Ok(formed) => formed,
        Err(_) => {
            return ImportRead::PathForm {
                text: written.to_owned(),
            };
        }
    };
    let mut folder = importing_file
        .parent()
        .map_or_else(PathBuf::new, Path::to_path_buf);
    let mut on_disk: Vec<String> = Vec::new();
    let mut differs = false;
    for segment in written.split('/') {
        if segment == "." || segment == ".." {
            folder.push(segment);
            on_disk.push(segment.to_owned());
            continue;
        }
        let name = match name_on_disk(&folder, segment) {
            Ok(Some(name)) => name,
            Ok(None) => return ImportRead::Missing,
            Err(error) => {
                return ImportRead::Unreadable {
                    path: folder,
                    detail: error.to_string(),
                };
            }
        };
        differs |= name != segment;
        folder.push(&name);
        on_disk.push(name);
    }
    if differs {
        return ImportRead::CaseMismatch {
            on_disk: on_disk.join("/"),
        };
    }
    let file = match read_limited_exact(&formed, InputClass::Import.limits()) {
        Ok(file) => file,
        Err(error) => {
            return ImportRead::Unreadable {
                path: formed,
                detail: crate::limits::read_detail(&error, lang),
            };
        }
    };
    if let Err(error) = std::str::from_utf8(&file.bytes) {
        let valid_up_to = error.valid_up_to();
        return ImportRead::NotText {
            path: formed,
            valid_up_to,
            excerpt: excerpt(
                &file.bytes,
                ByteRange {
                    start: valid_up_to,
                    end: valid_up_to,
                },
            )
            .map(Box::new),
        };
    }
    ImportRead::File { path: formed, file }
}

/// The name in `folder` that `segment` names: exactly that name, else a name that differs from
/// it in letter case only (the first in byte order). `None` when there is none, or when the
/// folder is not there.
fn name_on_disk(folder: &Path, segment: &str) -> io::Result<Option<String>> {
    let listed = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let listing = match fs::read_dir(listed) {
        Ok(listing) => listing,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let wanted = segment.to_lowercase();
    let mut other_case: Option<String> = None;
    for entry in listing {
        let name = entry?.file_name();
        if name == OsStr::new(segment) {
            return Ok(Some(segment.to_owned()));
        }
        if let Some(name) = name.to_str()
            && name.to_lowercase() == wanted
            && other_case
                .as_deref()
                .is_none_or(|known| name.as_bytes() < known.as_bytes())
        {
            other_case = Some(name.to_owned());
        }
    }
    Ok(other_case)
}
