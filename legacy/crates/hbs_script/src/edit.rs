//! Atomic, source-based history. IDs and revisions have one editor lifetime.
use std::{collections::HashSet, fmt, ops::Range, sync::Arc};

use crate::{DiagnosticKind, Document, LineEnding, LineKind, edit_source};

/// Opaque identity for every physical line, including comments, blanks and errors.
/// IDs have no ordering meaning and are not portable across independently parsed documents.
/// ```compile_fail
/// fn order(a: hbs_script::LineId, b: hbs_script::LineId) -> bool { a < b }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LineId(pub(crate) usize);

/// Monotone per editor, including undo/redo. Display is not a persistence format.
/// ```compile_fail
/// let _revision = "r1".parse::<hbs_script::Revision>();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    pub changed: bool,
    pub revision: Revision,
    /// Surviving, untouched lines whose parent IDs changed; current file order.
    /// Includes loss/recovery of parents when a line becomes/leaves Invalid.
    pub reparented: Vec<LineId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinePosition {
    Before(LineId),
    After(LineId),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Number,
    Command,
    Params,
    Description,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewLine {
    Tc {
        number: String,
    },
    Slot {
        number: String,
        window: Option<String>,
    },
    Row {
        command: String,
        params: String,
        window: Option<String>,
        description: String,
    },
    /// Includes the initial #; inserted at indentation zero.
    Comment {
        text: String,
    },
    Blank,
    /// One nonempty physical CSV line, including its optional terminator.
    Raw {
        csv: String,
    },
}

/// Coordinates refer to the result of the preceding command in this batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Replace {
        range: Range<usize>,
        text: String,
    },
    SetField {
        line: LineId,
        field: Field,
        value: String,
    },
    /// Row @ or slot window; None removes it, Some("") is an explicit empty value.
    SetWindow {
        line: LineId,
        value: Option<String>,
    },
    InsertLine {
        at: LinePosition,
        value: NewLine,
        separator: LineEnding,
    },
    DeleteLine {
        line: LineId,
    },
    DuplicateLine {
        line: LineId,
        at: LinePosition,
        separator: LineEnding,
    },
    MoveLine {
        line: LineId,
        at: LinePosition,
        separator: LineEnding,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    InvalidRange(Range<usize>),
    MissingLine(LineId),
    UnavailableField {
        line: LineId,
        field: Field,
    },
    UnavailableWindow(LineId),
    InvalidLine(LineId),
    CellLineBreak,
    EmptyCommand,
    InvalidComment,
    InvalidRaw(DiagnosticKind),
    InvalidSeparator(LineEnding),
    /// A structural operation would merge physical lines or reinterpret a BOM.
    /// Arbitrary explicit Replace is still available.
    BoundaryCollision,
    IdentityExhausted,
    RevisionExhausted,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "source edit rejected: {self:?}")
    }
}
impl std::error::Error for EditError {}

#[derive(Debug)]
struct Step {
    document: Arc<Document>,
    touched: HashSet<LineId>,
}

#[derive(Debug)]
pub struct Editor {
    document: Arc<Document>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    revision: Revision,
    next_id: Option<usize>,
}

impl Editor {
    pub fn new(document: Document) -> Self {
        let next_id = document
            .ids
            .iter()
            .map(|id| id.0)
            .max()
            .map_or(Some(0), |id| id.checked_add(1));
        Self {
            document: Arc::new(document),
            undo: Vec::new(),
            redo: Vec::new(),
            revision: Revision(0),
            next_id,
        }
    }
    pub fn document(&self) -> &Document {
        &self.document
    }
    pub fn snapshot(&self) -> Arc<Document> {
        Arc::clone(&self.document)
    }
    pub fn revision(&self) -> Revision {
        self.revision
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn apply(&mut self, edits: &[Edit]) -> Result<EditOutcome, EditError> {
        let mut current = Arc::clone(&self.document);
        let mut next_id = self.next_id;
        let mut touched = HashSet::new();
        for edit in edits {
            if let Some(document) =
                edit_source::apply_one(&current, edit, &mut next_id, &mut touched)?
            {
                current = Arc::new(document);
            }
        }
        if current.same_content(&self.document) && current.ids == self.document.ids {
            return Ok(self.unchanged());
        }
        let revision = self.next_revision()?;
        let reparented = reparented(&self.document, &current, &touched);
        self.undo.push(Step {
            document: std::mem::replace(&mut self.document, current),
            touched,
        });
        self.redo.clear();
        self.revision = revision;
        self.next_id = next_id;
        Ok(EditOutcome {
            changed: true,
            revision,
            reparented,
        })
    }

    pub fn undo(&mut self) -> Result<EditOutcome, EditError> {
        if self.undo.is_empty() {
            return Ok(self.unchanged());
        }
        let revision = self.next_revision()?;
        if let Some(step) = self.undo.pop() {
            let reparented = reparented(&self.document, &step.document, &step.touched);
            self.redo.push(Step {
                document: std::mem::replace(&mut self.document, step.document),
                touched: step.touched,
            });
            self.revision = revision;
            return Ok(EditOutcome {
                changed: true,
                revision,
                reparented,
            });
        }
        Ok(self.unchanged())
    }

    pub fn redo(&mut self) -> Result<EditOutcome, EditError> {
        if self.redo.is_empty() {
            return Ok(self.unchanged());
        }
        let revision = self.next_revision()?;
        if let Some(step) = self.redo.pop() {
            let reparented = reparented(&self.document, &step.document, &step.touched);
            self.undo.push(Step {
                document: std::mem::replace(&mut self.document, step.document),
                touched: step.touched,
            });
            self.revision = revision;
            return Ok(EditOutcome {
                changed: true,
                revision,
                reparented,
            });
        }
        Ok(self.unchanged())
    }

    fn next_revision(&self) -> Result<Revision, EditError> {
        self.revision
            .0
            .checked_add(1)
            .map(Revision)
            .ok_or(EditError::RevisionExhausted)
    }
    fn unchanged(&self) -> EditOutcome {
        EditOutcome {
            changed: false,
            revision: self.revision,
            reparented: Vec::new(),
        }
    }
}

fn parents(doc: &Document, kind: &LineKind) -> (Option<LineId>, Option<LineId>) {
    match kind {
        LineKind::Slot { tc_line, .. } => (doc.line_id(*tc_line), None),
        LineKind::Row {
            tc_line, slot_line, ..
        } => (doc.line_id(*tc_line), doc.line_id(*slot_line)),
        _ => (None, None),
    }
}

fn reparented(before: &Document, after: &Document, touched: &HashSet<LineId>) -> Vec<LineId> {
    after
        .ids
        .iter()
        .copied()
        .filter(|id| {
            if touched.contains(id) {
                return false;
            }
            let (Some(old), Some(new)) = (before.line(*id), after.line(*id)) else {
                return false;
            };
            before.source()[old.content.clone()] == after.source()[new.content.clone()]
                && parents(before, &old.kind) != parents(after, &new.kind)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn insert() -> Edit {
        Edit::InsertLine {
            at: LinePosition::End,
            value: NewLine::Comment {
                text: "# fake".into(),
            },
            separator: LineEnding::Lf,
        }
    }

    #[test]
    fn identity_exhaustion_in_a_batch_is_atomic() {
        let mut editor = Editor::new(Document::from_text("# original\n"));
        editor.next_id = Some(usize::MAX);
        let original = editor.snapshot();
        assert_eq!(
            editor.apply(&[insert(), insert()]),
            Err(EditError::IdentityExhausted)
        );
        assert!(original.same_content(editor.document()));
        assert_eq!(editor.document.ids, original.ids);
        assert_eq!(editor.next_id, Some(usize::MAX));
        assert_eq!(editor.revision, Revision(0));
        assert!(!editor.can_undo());
        editor.apply(&[insert()]).unwrap();
        assert_eq!(editor.document.ids[1], LineId(usize::MAX));
        editor.undo().unwrap();
        assert_eq!(editor.apply(&[insert()]), Err(EditError::IdentityExhausted));
        assert!(editor.can_redo());
        editor.redo().unwrap();
        assert_eq!(editor.document.ids[1], LineId(usize::MAX));
    }

    #[test]
    fn revision_exhaustion_does_not_pop_history_or_publish_a_document() {
        let mut editor = Editor::new(Document::from_text("# original\n"));
        editor.apply(&[insert()]).unwrap();
        editor.revision = Revision(u64::MAX);
        let before = editor.snapshot();
        let next_id = editor.next_id;
        assert_eq!(editor.apply(&[insert()]), Err(EditError::RevisionExhausted));
        assert_eq!(editor.undo(), Err(EditError::RevisionExhausted));
        assert!(before.same_content(editor.document()));
        assert_eq!(before.ids, editor.document.ids);
        assert_eq!(next_id, editor.next_id);
        assert!(editor.can_undo());
        assert!(!editor.can_redo());
        assert!(!editor.apply(&[]).unwrap().changed);
        editor.revision = Revision(1);
        editor.undo().unwrap();
        editor.revision = Revision(u64::MAX);
        assert_eq!(editor.redo(), Err(EditError::RevisionExhausted));
        assert!(editor.can_redo());
        assert!(!editor.can_undo());
    }
}
