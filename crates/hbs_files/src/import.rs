//! One import of one test file: the path rule and the read (design 6.3, 6.8; S2-C plan
//! section 2 item 15). Following the imports of imported files is `hbs_plan::close_imports`'s.

use std::path::{Path, PathBuf};

use crate::excerpt::Excerpt;
use crate::input::InputFile;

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
    /// Not in this stage's skeleton: nothing was read. The wave package of `hbs_files`
    /// removes it.
    NotInThisStage,
}

/// Reads the import `written` of the file `importing_file`: the path relative to that file's
/// folder with `/` between segments, the letter case compared with the names on disk. It does
/// not parse `.hbt`.
///
/// Stage stub: `ImportRead::NotInThisStage`.
pub fn read_import(importing_file: &Path, written: &str) -> ImportRead {
    let _ = (importing_file, written);
    ImportRead::NotInThisStage
}
