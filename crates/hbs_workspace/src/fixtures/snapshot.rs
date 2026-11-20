//! A snapshot that no service holds.

use std::path::PathBuf;
use std::sync::Arc;

use hbs_text::TextBuffer;
use hbs_text::fixtures::document_lf;

use super::documents::FILE_NAMES;
use crate::{DocumentId, DocumentSnapshot};

/// The folder of the snapshot's path. No test opens or creates it.
const SNAPSHOT_FOLDER: &str = r"C:\hbs-fixture";

/// A clean snapshot of an LF-only text, for view tests that need no file.
///
/// The text is `hbs_text::fixtures::document_lf(text)` and the revision is the one of a new
/// `TextBuffer` over it. The id is the same for every call (no `Documents` handed it out), the
/// path is `C:\hbs-fixture\한글 폴더\벤치 시험 1.hbt`, the document is not dirty, has no
/// history, no last change, no running save and no save error.
///
/// Panics as `document_lf` does: when the text holds a carriage return or starts with a byte
/// order mark.
pub fn snapshot_lf(text: &str) -> Arc<DocumentSnapshot> {
    let buffer = TextBuffer::new(document_lf(text));
    let path: PathBuf = [SNAPSHOT_FOLDER, FILE_NAMES[0], FILE_NAMES[1]]
        .iter()
        .collect();
    Arc::new(DocumentSnapshot {
        id: DocumentId::from_raw(1),
        path: Arc::from(path),
        text: buffer.snapshot(),
        revision: buffer.revision(),
        dirty: false,
        can_undo: false,
        can_redo: false,
        last_change: None,
        saving: None,
        save_error: None,
    })
}
