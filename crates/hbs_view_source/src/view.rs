//! The source view of one document and its frame record (S2-CG plan 5.3, part 1;
//! `hbs_view_source.md` 2 and 3).
//!
//! Skeleton of contract row c1: the view keeps what it is given and draws the stage-stub
//! text; `perform` and `reveal` answer `NotInThisStage`. Package S2-G2 replaces the
//! skeleton with the adapter between `Documents` and the kit's `DocumentEditor` (plan 5.3
//! items 1 to 7). The stage-end check finds the marker `NotInThisStage` here while the
//! skeleton is left.

use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Window, div,
    prelude::*,
};
use hbs_text::{Revision, TextDocument};
use hbs_ui::UiAppearance;
use hbs_ui::editor::{EditorAction, EditorFrame, Selection};
use hbs_workspace::{DocumentId, NavTarget};

use crate::{SourceServices, SourceViewError, SourceViewEvent};

/// What the view showed in its last frame: the widget's record and the text it holds. A
/// record of submitted values, not a picture of the screen (`hbs_ui.md` 46.1). Fields are
/// private so that row c2 can add the part-2 records (plan G-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceViewFrame {
    document: DocumentId,
    revision: Option<Revision>,
    text: Option<Arc<TextDocument>>,
    generation: u64,
    selection: Selection,
    editor: EditorFrame,
}

impl SourceViewFrame {
    /// A record from its parts; only the view makes one.
    pub(crate) fn new(
        document: DocumentId,
        shown: Option<(Revision, Arc<TextDocument>)>,
        generation: u64,
        selection: Selection,
        editor: EditorFrame,
    ) -> SourceViewFrame {
        let (revision, text) = match shown {
            Some((revision, text)) => (Some(revision), Some(text)),
            None => (None, None),
        };
        SourceViewFrame {
            document,
            revision,
            text,
            generation,
            selection,
            editor,
        }
    }

    /// The document the view was built for.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The document revision whose text the widget holds; `None` while the view shows no
    /// text of the document (`hbs_view_source.md` 3.1).
    pub fn revision(&self) -> Option<Revision> {
        self.revision
    }

    /// The text the widget holds, the text of [`SourceViewFrame::revision`].
    pub fn text(&self) -> Option<&Arc<TextDocument>> {
        self.text.as_ref()
    }

    /// The widget's source generation (`DocumentEditor::generation`; not a revision).
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The widget's selection, in byte offsets of [`SourceViewFrame::text`].
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// The widget's record of its last paint (`DocumentEditor::frame`).
    pub fn editor(&self) -> &EditorFrame {
        &self.editor
    }
}

/// The view of one open document: the kit's document editor over the text of the documents
/// service. `Render`, `Focusable`, `EventEmitter<SourceViewEvent>`.
pub struct SourceView {
    _services: SourceServices,
    document: DocumentId,
    _appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    /// Skeleton: the text the skeleton draws, made once (no allocation in `render`).
    stub: SharedString,
}

impl EventEmitter<SourceViewEvent> for SourceView {}

impl Focusable for SourceView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SourceView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Skeleton: the text of the stage stub (plan G-1).
        div()
            .track_focus(&self.focus)
            .size_full()
            .child(self.stub.clone())
    }
}

impl SourceView {
    /// The view of the document `id`. Does not fail: a view for a document the service does
    /// not hold shows no text (`hbs_view_source.md` 3.1).
    ///
    /// Skeleton: keeps its arguments and makes a focus handle with `tab_index`; it builds no
    /// editor (package S2-G2).
    pub fn new(
        services: SourceServices,
        id: DocumentId,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        SourceView {
            _services: services,
            document: id,
            _appearance: appearance,
            focus: hbs_ui::focus_handle(tab_index, cx),
            stub: SourceViewError::NotInThisStage.to_string().into(),
        }
    }

    /// The document the view was built for.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// Does what the key of `action` does, without the key (`DocumentEditor::perform`).
    ///
    /// Skeleton: answers `NotInThisStage` and changes nothing (package S2-G2).
    pub fn perform(
        &mut self,
        _action: EditorAction,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        Err(SourceViewError::NotInThisStage)
    }

    /// Moves the caret to `target` and scrolls it into view (`hbs_view_source.md` 3.7).
    ///
    /// Skeleton: answers `NotInThisStage` and changes nothing (package S2-G2).
    pub fn reveal(
        &mut self,
        _target: &NavTarget,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        Err(SourceViewError::NotInThisStage)
    }

    /// The record of the last frame.
    ///
    /// Skeleton: the document, no text, generation 0, the selection at offset 0 and an empty
    /// editor record: there is no widget yet (package S2-G2).
    pub fn frame(&self, _cx: &App) -> SourceViewFrame {
        SourceViewFrame::new(
            self.document,
            None,
            0,
            Selection::caret(0),
            EditorFrame::default(),
        )
    }
}
