//! The widget's host over the documents service (`hbs_view_source.md` 3.2): a request of the
//! widget becomes one edit, undo or redo of the service, and the service's answer is the next
//! source of the widget in the same call.
//!
//! The widget calls its host while the `SourceView` entity is being updated (`perform`, keys
//! the view sends), and gpui panics on a re-entrant update (`hbs_workspace.md` 5 item 9). So
//! what the host knows lives in a cell that the host and the view share ([`HeldCell`]), not in
//! the view entity, and the host updates only `Documents`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Entity, Window};
use hbs_text::{ByteRange, Patch, Revision, TextDocument};
use hbs_ui::editor::{EditRequest, EditorHost, EditorSource, HistoryReply, HistoryStep};
use hbs_workspace::{DocumentId, DocumentSnapshot, Documents, EditFailure, EditMerge};

use crate::source::DocumentText;

/// The revision and the text of the source the widget holds.
#[derive(Clone)]
pub(crate) struct Held {
    pub(crate) revision: Revision,
    pub(crate) text: Arc<TextDocument>,
}

impl Held {
    pub(crate) fn of(snapshot: &DocumentSnapshot) -> Held {
        Held {
            revision: snapshot.revision,
            text: Arc::clone(&snapshot.text),
        }
    }
}

/// What the widget holds, shared by the host and the view: `None` while the view shows no
/// text of its document (3.1 item 2). Whoever gives the widget a source writes it here in the
/// same call, so it is the widget's source at every moment. Every revision up to the one held
/// is one the widget already shows or went past (3.3 item 2).
pub(crate) type HeldCell = Rc<RefCell<Option<Held>>>;

/// The service's refusal of the widget's last request, shared by the host and the view: the
/// widget only learns that the host refused (`EditorError::Refused`), and the view takes the
/// reason from here when it reports that (FR-UXA-2, FR-UXA-33).
pub(crate) type RefusalCell = Rc<RefCell<Option<EditFailure>>>;

/// The widget's host: the documents service, the document and the shared cell.
pub(crate) struct DocumentHost {
    documents: Entity<Documents>,
    id: DocumentId,
    held: HeldCell,
    refusal: RefusalCell,
}

impl DocumentHost {
    pub(crate) fn new(
        documents: Entity<Documents>,
        id: DocumentId,
        held: HeldCell,
        refusal: RefusalCell,
    ) -> Self {
        DocumentHost {
            documents,
            id,
            held,
            refusal,
        }
    }

    /// The service's answer as the widget's: a refusal is kept for the view and is `None`.
    fn answered(
        &self,
        answer: Result<std::sync::Arc<DocumentSnapshot>, EditFailure>,
    ) -> Option<std::sync::Arc<DocumentSnapshot>> {
        match answer {
            Ok(snapshot) => Some(snapshot),
            Err(failure) => {
                *self.refusal.borrow_mut() = Some(failure);
                None
            }
        }
    }

    /// The service's snapshot as the widget's next source, recorded as held.
    fn take(&self, snapshot: &DocumentSnapshot) -> Rc<dyn EditorSource> {
        *self.held.borrow_mut() = Some(Held::of(snapshot));
        Rc::new(DocumentText::new(Arc::clone(&snapshot.text)))
    }
}

impl EditorHost for DocumentHost {
    /// `Documents::edit` on the held revision with the request's edits as they are; the step
    /// joins the one before exactly when the request continues it (3.2 item 1). A request
    /// that names the rows it moves goes to `Documents::move_lines`, so the moved lines keep
    /// their ids; its bytes are those of its edits (9.8 item 3, OD-9 (a)).
    fn edit(
        &self,
        request: &EditRequest,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<Rc<dyn EditorSource>> {
        let base = self.held.borrow().as_ref()?.revision;
        if let Some(line_move) = &request.line_move {
            // A refusal of the service is a refusal of the widget, as for an edit.
            let snapshot = self.answered(self.documents.update(cx, |documents, cx| {
                documents.move_lines(self.id, base, line_move.rows.clone(), line_move.by, cx)
            }))?;
            return Some(self.take(&snapshot));
        }
        let patches: Vec<Patch> = request
            .edits
            .iter()
            .map(|edit| Patch {
                range: ByteRange {
                    start: edit.range.start,
                    end: edit.range.end,
                },
                text: edit.text.to_string(),
            })
            .collect();
        let merge = if request.continues {
            EditMerge::WithPrevious
        } else {
            EditMerge::NewStep
        };
        // Whatever the service refuses, the widget is refused (`None`): it keeps its source
        // and selection and reports `Rejected(Refused)`. The kind of the refusal is kept for
        // the view (`RefusalCell`), not passed to the widget (3.2 item 1).
        let snapshot = self.answered(self.documents.update(cx, |documents, cx| {
            documents.edit(self.id, base, &patches, merge, cx)
        }))?;
        Some(self.take(&snapshot))
    }

    /// `Documents::undo` or `redo`; the changed range is the new range of the step's change
    /// (3.2 item 2). Nothing to step to, and every other failure, is `None`.
    fn history(&self, step: HistoryStep, _: &mut Window, cx: &mut App) -> Option<HistoryReply> {
        let snapshot = self.answered(self.documents.update(cx, |documents, cx| match step {
            HistoryStep::Undo => documents.undo(self.id, cx),
            HistoryStep::Redo => documents.redo(self.id, cx),
        }))?;
        // The service records the change of every step (`hbs_workspace.md` 3.5 item 1). A step
        // without one is not answered here: the widget keeps its source, and the step's
        // `Changed` reaches it as a change made elsewhere (3.3).
        let span = snapshot.last_change.as_ref()?.span.new;
        Some(HistoryReply {
            source: self.take(&snapshot),
            changed: span.start..span.end,
        })
    }
}
