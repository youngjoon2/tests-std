//! One freshness rule for every result tied to an open document and editing session.

use hbs_doc::Revision;
use std::{hash::Hash, sync::Arc};

#[derive(Clone, Debug)]
struct Identity(Arc<()>);

impl Default for Identity {
    fn default() -> Self {
        Self(Arc::new(()))
    }
}

impl PartialEq for Identity {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Identity {}

impl Hash for Identity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

/// Identity of one open document, independent of path spelling or file contents.
/// The project reuses this token when the file identity already has an open document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DocumentId(Identity);

impl DocumentId {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Identity of one Editor lifetime. Explicit reload creates a new token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EditorId(Identity);

impl EditorId {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale,
}

/// Revision alone is editor-local; all three components must match (T061 decision 8).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RevisionStamp {
    document: DocumentId,
    editor: EditorId,
    revision: Revision,
    source_revision: Option<hbs_script::Revision>,
}

impl RevisionStamp {
    pub fn new(document: DocumentId, editor: EditorId, revision: Revision) -> Self {
        Self {
            document,
            editor,
            revision,
            source_revision: None,
        }
    }

    pub fn document_id(&self) -> &DocumentId {
        &self.document
    }

    pub fn editor_id(&self) -> &EditorId {
        &self.editor
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// Bind a read-only generated CSV to the exact authoring revision that produced it.
    pub fn with_source_revision(mut self, revision: hbs_script::Revision) -> Self {
        self.source_revision = Some(revision);
        self
    }

    pub fn source_revision(&self) -> Option<hbs_script::Revision> {
        self.source_revision
    }

    pub fn freshness(&self, current: &Self) -> Freshness {
        if self == current {
            Freshness::Current
        } else {
            Freshness::Stale
        }
    }
}

/// A retained external result. Asking about freshness never removes its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevisionBound<T> {
    pub stamp: RevisionStamp,
    pub value: T,
}

impl<T> RevisionBound<T> {
    pub fn new(stamp: RevisionStamp, value: T) -> Self {
        Self { stamp, value }
    }

    pub fn freshness(&self, current: &RevisionStamp) -> Freshness {
        self.stamp.freshness(current)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use hbs_doc::{Document, Edit, Editor, Span};

    #[test]
    fn freshness_requires_document_editor_and_revision_and_keeps_result() {
        let mut editor = Editor::new(Document::from_text("# original\n"));
        let document_id = DocumentId::new();
        let editor_id = EditorId::new();
        let initial = RevisionStamp::new(document_id.clone(), editor_id.clone(), editor.revision());
        let result = RevisionBound::new(initial.clone(), "retained external result");
        // T061 decision 8: tokens and revision, never content equality.
        assert_eq!(result.freshness(&initial), Freshness::Current);
        assert_eq!(
            result.freshness(&RevisionStamp::new(
                DocumentId::new(),
                editor_id.clone(),
                editor.revision(),
            )),
            Freshness::Stale
        );
        assert_eq!(
            result.freshness(&RevisionStamp::new(
                document_id.clone(),
                EditorId::new(),
                editor.revision(),
            )),
            Freshness::Stale
        );
        let saved = editor.snapshot();
        editor
            .apply(&[Edit::Replace {
                span: Span { start: 2, end: 10 },
                text: "changed".into(),
            }])
            .unwrap();
        let edited = RevisionStamp::new(document_id.clone(), editor_id.clone(), editor.revision());
        assert_eq!(result.freshness(&edited), Freshness::Stale);
        editor.undo().unwrap();
        assert!(editor.document().same_content(&saved));
        assert_eq!(
            result.freshness(&RevisionStamp::new(
                document_id.clone(),
                editor_id,
                editor.revision(),
            )),
            Freshness::Stale
        );
        let reloaded = Editor::new(Document::from_text(saved.source()));
        assert_eq!(
            result.freshness(&RevisionStamp::new(
                document_id,
                EditorId::new(),
                reloaded.revision(),
            )),
            Freshness::Stale
        );
        assert_eq!(result.value, "retained external result");
    }
}
