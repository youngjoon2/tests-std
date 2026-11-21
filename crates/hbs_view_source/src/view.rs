//! The source view of one document and its frame record (S2-CG plan 5.3, part 1;
//! `hbs_view_source.md` 2 and 3): the kit's document editor over the text of the documents
//! service.
//!
//! The view owns no text (3.1). The widget's host (`host.rs`) turns the widget's requests into
//! edits of the service; the view gives the widget the changes made elsewhere (3.3), answers
//! its searches from the background executor and turns its replace requests into edits (3.4),
//! and passes its refusals on as notices (3.5).

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, Window, div,
    prelude::*,
};
use hbs_text::{ByteRange, Revision, TextDocument};
use hbs_ui::editor::{
    DocumentEditor, EditKind, EditorAction, EditorError, EditorEvent, EditorFrame, EditorHost,
    EditorOptions, EditorSource, FIND_MATCHES_MAX, FindMatches, FindRequest, ReplaceRequest,
    ReplaceScope, Selection, SourceChange, TextEdit,
};
use hbs_ui::{InputError, UiAppearance};
use hbs_workspace::{
    AnalysisKey, ChangeCause, DocumentEvent, DocumentId, DocumentSnapshot, Documents, Freshness,
    NavTarget, TestKey,
};

use crate::find::matches;
use crate::host::{DocumentHost, Held, HeldCell};
use crate::source::{DocumentText, NoText};
use crate::strip::StripItem;
use crate::{
    SOURCE_COMMENT_PREFIX, SOURCE_DEFAULT_LINE_BREAK, SOURCE_INDENT_DEFAULT, SourceNotice,
    SourceServices, SourceViewError, SourceViewEvent,
};

/// What the view showed in its last frame: the widget's record and the text it holds, and
/// from part 2 the analysis it shows and its diagnostics strip. A record of submitted values,
/// not a picture of the screen (`hbs_ui.md` 46.1). Fields are private so that a later row can
/// add records (plan G-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceViewFrame {
    document: DocumentId,
    revision: Option<Revision>,
    text: Option<Arc<TextDocument>>,
    generation: u64,
    selection: Selection,
    editor: EditorFrame,
    // Part 2 (contract row c2, `hbs_view_source.md` 9.8): what package S2-G9 records.
    strip: Arc<[StripItem]>,
    analysis: Option<AnalysisKey>,
    freshness: Option<[Freshness; 3]>,
    pending_reveal: Option<TestKey>,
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
            strip: Arc::from([]),
            analysis: None,
            freshness: None,
            pending_reveal: None,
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

    /// The items of the diagnostics strip the view drew, in order (`strip_items`,
    /// `hbs_view_source.md` 9.4). Empty for a view without the analysis service, which draws
    /// no strip.
    pub fn strip(&self) -> &[StripItem] {
        &self.strip
    }

    /// The key of the analysis whose tokens and marks the view gave the widget last; `None`
    /// while it gave none (no analysis yet, or no analysis service).
    pub fn analysis(&self) -> Option<&AnalysisKey> {
        self.analysis.as_ref()
    }

    /// The freshness of each layer of that analysis against the current inputs (in the order
    /// of `CHECK_LAYERS`), as the strip shows it; `None` when [`SourceViewFrame::analysis`] is
    /// `None`.
    pub fn freshness(&self) -> Option<[Freshness; 3]> {
        self.freshness
    }

    /// The test a reveal asked for that waits for a current analysis of the text layer
    /// (`hbs_view_source.md` 9.7); `None` when no reveal waits.
    pub fn pending_reveal(&self) -> Option<&TestKey> {
        self.pending_reveal.as_ref()
    }
}

/// The view of one open document: the kit's document editor over the text of the documents
/// service. `Render`, `Focusable`, `EventEmitter<SourceViewEvent>`.
pub struct SourceView {
    services: SourceServices,
    document: DocumentId,
    editor: Entity<DocumentEditor>,
    /// The revision and text the widget holds, shared with its host (3.2 item 4).
    held: HeldCell,
    _events: [Subscription; 2],
}

impl EventEmitter<SourceViewEvent> for SourceView {}

impl Focusable for SourceView {
    /// The widget's focus handle: focusing the view puts focus on the widget's text (3.1
    /// item 4).
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).focus_handle(cx)
    }
}

impl Render for SourceView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // One widget; the view computes nothing here (3.8 item 1).
        div().size_full().child(self.editor.clone())
    }
}

/// The options the view gives the widget for every document (3.1 item 3).
fn source_options() -> EditorOptions {
    match EditorOptions::new(
        SOURCE_INDENT_DEFAULT,
        Some(SOURCE_COMMENT_PREFIX.into()),
        SOURCE_DEFAULT_LINE_BREAK,
    ) {
        Ok(options) => options,
        // Three constants of this crate, which the kit accepts (the surface test
        // `the_three_options_are_values_the_kit_accepts` holds it).
        Err(error) => panic!("the kit refused the source view's fixed options: {error}"),
    }
}

/// The first caret place of `text`: after a byte order mark (`hbs_ui.md` 46.5).
fn first_offset(text: &TextDocument) -> usize {
    text.bom().map_or(0, |bom| bom.end)
}

/// Whether `offset` is a caret place of `text` (`hbs_ui.md` 46.5): inside the text, after a
/// byte order mark, on a scalar boundary and not between the two bytes of a CRLF.
fn is_caret_place(text: &TextDocument, offset: usize) -> bool {
    let bytes = text.as_bytes();
    let inside_crlf =
        offset > 0 && bytes.get(offset - 1) == Some(&b'\r') && bytes.get(offset) == Some(&b'\n');
    offset >= first_offset(text) && text.as_str().is_char_boundary(offset) && !inside_crlf
}

fn byte_range(range: ByteRange) -> Range<usize> {
    range.start..range.end
}

impl SourceView {
    /// The view of the document `id`. Does not fail: a view for a document the service does
    /// not hold shows no text, and every edit of it is refused (`hbs_view_source.md` 3.1).
    pub fn new(
        services: SourceServices,
        id: DocumentId,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let documents = services.documents().clone();
        let snapshot = documents.read(cx).snapshot(id);
        let source: Rc<dyn EditorSource> = match &snapshot {
            Some(snapshot) => Rc::new(DocumentText::new(Arc::clone(&snapshot.text))),
            None => Rc::new(NoText),
        };
        let held: HeldCell = Rc::new(RefCell::new(snapshot.as_deref().map(Held::of)));
        let host: Rc<dyn EditorHost> =
            Rc::new(DocumentHost::new(documents.clone(), id, Rc::clone(&held)));
        let editor = cx.new(|cx| {
            DocumentEditor::new(
                appearance,
                source_options(),
                source,
                host,
                tab_index,
                window,
                cx,
            )
        });
        // Events, not `observe` (3.3 item 1, OD-15).
        let events = [
            cx.subscribe_in(&editor, window, Self::on_editor_event),
            cx.subscribe_in(&documents, window, Self::on_document_event),
        ];
        SourceView {
            services,
            document: id,
            editor,
            held,
            _events: events,
        }
    }

    /// The document the view was built for.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The widget, for the test seam `fixtures::widget::editor_of` only: the harness's
    /// input-method helpers call the input handler of this entity (`hbs_view_source.md` 8).
    /// Product code cannot name it: the feature `fixtures` is never on in a product build.
    #[cfg(feature = "fixtures")]
    pub(crate) fn widget(&self) -> &Entity<DocumentEditor> {
        &self.editor
    }

    /// Does what the key of `action` does, without the key (`DocumentEditor::perform`;
    /// `hbs_view_source.md` 3.6). A request the service refuses is reported as
    /// `Notice(Rejected(Refused))` and the call is `Ok(())`.
    pub fn perform(
        &mut self,
        action: EditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        if action == EditorAction::ShowCompletions {
            // Part 1 has no completions (the stage stub, plan G-1; package S2-G9 removes it).
            return Err(SourceViewError::NotInThisStage);
        }
        self.editor
            .update(cx, |editor, cx| editor.perform(action, window, cx))
            .map_err(SourceViewError::Editor)
    }

    /// Moves the caret (or the selection) to `target` and scrolls it into view
    /// (`hbs_view_source.md` 3.7). Focus does not move. A line or range that is not in the
    /// text the view shows is the notice `TargetGone` and the call is `Ok(())`.
    pub fn reveal(
        &mut self,
        target: &NavTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SourceViewError> {
        if !self.in_service(cx) {
            return Err(SourceViewError::UnknownDocument);
        }
        let Some(held) = self.held.borrow().clone() else {
            // Not reached: a document the service holds has its text in the widget.
            return Err(SourceViewError::UnknownDocument);
        };
        let text = held.text.as_ref();
        let start = first_offset(text);
        let place = match target {
            NavTarget::Start | NavTarget::Test(_) => Some(start..start),
            NavTarget::Line(id) => text.line(*id).map(|line| {
                // The first column after the leading spaces and tabs, or the content's end
                // (`hbs_ui.md` 46.5). A line's content lies inside its text.
                let content = &text.as_bytes()[line.content.start..line.content.end];
                let blank = content
                    .iter()
                    .take_while(|&&byte| byte == b' ' || byte == b'\t')
                    .count();
                let at = line.content.start + blank;
                at..at
            }),
            NavTarget::Range { range, revision } => {
                // A range of another revision cannot be moved to this text in part 1.
                let current = revision.is_none_or(|revision| revision == held.revision);
                (current
                    && range.start <= range.end
                    && is_caret_place(text, range.start)
                    && is_caret_place(text, range.end))
                .then(|| byte_range(*range))
            }
        };
        let Some(place) = place else {
            self.notice(SourceNotice::TargetGone, cx);
            return Ok(());
        };
        // Forward: the anchor at the start, the caret at the end.
        let selection = Selection {
            anchor: place.start,
            head: place.end,
        };
        self.editor
            .update(cx, |editor, cx| {
                editor.set_selection(selection, window, cx)?;
                editor.reveal(place, window, cx)
            })
            .map_err(SourceViewError::Editor)?;
        if matches!(target, NavTarget::Test(_)) {
            // A test needs the analysis of part 2: the start, and the stage stub shown (plan
            // 5.3 item 7, G-1; package S2-G9 replaces it).
            self.notice(SourceNotice::NotInThisStage, cx);
        }
        Ok(())
    }

    /// The record of the last frame.
    pub fn frame(&self, cx: &App) -> SourceViewFrame {
        let editor = self.editor.read(cx);
        let shown = self
            .held
            .borrow()
            .as_ref()
            .map(|held| (held.revision, Arc::clone(&held.text)));
        SourceViewFrame::new(
            self.document,
            shown,
            editor.generation(),
            editor.selection(),
            editor.frame().clone(),
        )
    }

    /// Whether the documents service holds the view's document.
    fn in_service(&self, cx: &App) -> bool {
        self.services
            .documents()
            .read(cx)
            .snapshot(self.document)
            .is_some()
    }

    /// Emits `notice` for the assembly to show; the view draws none (3.5 item 4).
    fn notice(&mut self, notice: SourceNotice, cx: &mut Context<Self>) {
        cx.emit(SourceViewEvent::Notice(notice));
    }

    fn on_editor_event(
        &mut self,
        _: &Entity<DocumentEditor>,
        event: &EditorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            // In the order received, none left out (3.5 item 1, ER-4).
            EditorEvent::Rejected(error) => self.notice(SourceNotice::Rejected(*error), cx),
            EditorEvent::RenderFailed(text) => {
                self.notice(SourceNotice::RenderFailed(text.clone()), cx)
            }
            EditorEvent::FindRequested(request) => self.find(request, cx),
            EditorEvent::ReplaceRequested(request) => self.replace(request, window, cx),
            // The key that shows completions shows the stage stub in part 1 (3.5 item 3).
            EditorEvent::CompletionRequested { typed: false, .. } => {
                self.notice(SourceNotice::NotInThisStage, cx)
            }
            // A typed trigger stays silent; part 1 gives no marks and no menu, so the other
            // three do not come.
            EditorEvent::CompletionRequested { typed: true, .. }
            | EditorEvent::SelectionChanged(_)
            | EditorEvent::FindClosed
            | EditorEvent::QuickFixRequested { .. }
            | EditorEvent::MenuAccepted { .. }
            | EditorEvent::MenuDismissed => {}
        }
    }

    fn on_document_event(
        &mut self,
        _: &Entity<Documents>,
        event: &DocumentEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            DocumentEvent::Changed { id, snapshot } if *id == self.document => {
                self.changed(snapshot, window, cx)
            }
            // Saves, reloads and other documents change nothing the view shows (3.3 item 6).
            // After `Closed` the view keeps its last text; the service refuses every edit of
            // it and `perform` and `reveal` answer `UnknownDocument` (3.3 item 5).
            DocumentEvent::Changed { .. }
            | DocumentEvent::Opened { .. }
            | DocumentEvent::OpenFailed { .. }
            | DocumentEvent::Saved { .. }
            | DocumentEvent::SaveFailed { .. }
            | DocumentEvent::Closed { .. }
            | DocumentEvent::Created { .. }
            | DocumentEvent::CreateFailed { .. }
            | DocumentEvent::Reloaded { .. }
            | DocumentEvent::ReloadFailed { .. } => {}
        }
    }

    /// A change of the document (3.3 items 2 to 4).
    fn changed(
        &mut self,
        snapshot: &DocumentSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self.held.borrow().clone() else {
            // The view shows no text of this document.
            return;
        };
        // Revisions rise with every change of one document (`hbs_text` `Revision`). Up to the
        // held one, the widget holds this text already (the host made it) or went past it
        // (a step of the host came after it): nothing to give.
        if snapshot.revision <= held.revision {
            return;
        }
        let change = match snapshot.last_change {
            Some(change) if change.before == held.revision => {
                let whole = ByteRange {
                    start: 0,
                    end: held.text.as_bytes().len(),
                };
                if change.cause == ChangeCause::Reload && change.span.old == whole {
                    // Another text: the caret to its start (plan 5.3 item 2).
                    SourceChange::Reset
                } else {
                    SourceChange::Replaced {
                        old: byte_range(change.span.old),
                        new: byte_range(change.span.new),
                    }
                }
            }
            // A change of a revision the widget does not hold: its span does not fit the
            // held text.
            _ => SourceChange::Reset,
        };
        let source: Rc<dyn EditorSource> = Rc::new(DocumentText::new(Arc::clone(&snapshot.text)));
        let taken = self.editor.update(cx, |editor, cx| {
            let replaced = matches!(change, SourceChange::Replaced { .. });
            match editor.set_source(Rc::clone(&source), change, window, cx) {
                // The widget refused the pair: the same source as another text (46.9).
                Err(EditorError::Input(InputError::InvalidRange)) if replaced => {
                    editor.set_source(source, SourceChange::Reset, window, cx)
                }
                other => other,
            }
        });
        match taken {
            Ok(()) => *self.held.borrow_mut() = Some(Held::of(snapshot)),
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// Searches the text of the request's generation on the background executor and answers
    /// the widget on the foreground (3.4 item 1).
    fn find(&mut self, request: &FindRequest, cx: &mut Context<Self>) {
        if self.editor.read(cx).generation() != request.generation {
            // The widget took another source since; it asks again for that one, and the text
            // of this generation is no longer held.
            return;
        }
        let text = self
            .held
            .borrow()
            .as_ref()
            .map(|held| Arc::clone(&held.text));
        let query = request.query.clone();
        let case_sensitive = request.case_sensitive;
        let search = cx.background_spawn(async move {
            let mut found = matches(text.as_deref(), &query, case_sensitive);
            let ranges: Vec<_> = found.by_ref().take(FIND_MATCHES_MAX).collect();
            // More than the bound: the first ones, and a count that is a lower bound (46.11).
            let complete = found.next().is_none();
            FindMatches { ranges, complete }
        });
        let request = request.clone();
        // The update answers `None` when the view was released before the search ended:
        // nobody is left to answer.
        cx.spawn(async move |this, cx| -> Option<()> {
            let matches = search.await;
            this.update(cx, |view, cx| {
                let answer = view.editor.update(cx, |editor, cx| {
                    editor.set_find_matches(&request, matches, cx)
                });
                // A late answer is `Ok(false)` and changes nothing (46.11).
                if let Err(error) = answer {
                    view.notice(SourceNotice::Rejected(error), cx);
                }
            })
            .ok()
        })
        .detach();
    }

    /// One edit for the request's generation (3.4 item 3).
    fn replace(&mut self, request: &ReplaceRequest, window: &mut Window, cx: &mut Context<Self>) {
        let generation = request.find.generation;
        match &request.scope {
            ReplaceScope::Active(range) => {
                let edit = TextEdit {
                    range: range.clone(),
                    text: request.replacement.clone(),
                };
                self.edit_widget(generation, vec![edit], EditKind::Replace, window, cx);
            }
            ReplaceScope::All => {
                if self.editor.read(cx).generation() != generation {
                    // The text the matches were found in is gone: the widget refuses an edit
                    // for another generation as `Stale`, and so does the view.
                    self.notice(SourceNotice::Rejected(EditorError::Stale), cx);
                    return;
                }
                let text = self
                    .held
                    .borrow()
                    .as_ref()
                    .map(|held| Arc::clone(&held.text));
                let query = request.find.query.clone();
                let case_sensitive = request.find.case_sensitive;
                let replacement = request.replacement.clone();
                // Every match, not only the ones a find answer carries (`FIND_MATCHES_MAX`).
                let search = cx.background_spawn(async move {
                    matches(text.as_deref(), &query, case_sensitive)
                        .map(|range| TextEdit {
                            range,
                            text: replacement.clone(),
                        })
                        .collect::<Vec<_>>()
                });
                // `None` when the view was released before the search ended, as in `find`.
                cx.spawn_in(window, async move |this, cx| -> Option<()> {
                    let edits = search.await;
                    this.update_in(cx, |view, window, cx| {
                        view.edit_widget(generation, edits, EditKind::ReplaceAll, window, cx);
                    })
                    .ok()
                })
                .detach();
            }
        }
    }

    /// `DocumentEditor::edit`. A refusal of the service comes as the widget's
    /// `Rejected(Refused)`; an `Err` of the widget is not sent again, so the view reports it
    /// (3.4 item 3, 3.5 item 2).
    fn edit_widget(
        &mut self,
        generation: u64,
        edits: Vec<TextEdit>,
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edited = self.editor.update(cx, |editor, cx| {
            editor.edit(generation, edits, kind, None, window, cx)
        });
        if let Err(error) = edited {
            self.notice(SourceNotice::Rejected(error), cx);
        }
    }
}
