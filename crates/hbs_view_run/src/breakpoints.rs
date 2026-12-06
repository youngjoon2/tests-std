//! The breakpoint list of the run and debug panel (package FX-BRK; FR-GAP-23, FR-UXB-30). Zed's
//! debugger panel lists the project's breakpoints (zed-reference §2.11, §20.2, §20.6); this one
//! lists every breakpoint of the open documents, test files and group files alike.
//!
//! - **One truth** (FX-BRK judgment 1). The list keeps no breakpoint. Its rows are made from the
//!   sets `Documents` holds, with the answer the gutter draws (`BreakpointRow::shown`), so the
//!   list and the gutter show the same state. Removing a row changes that set as the gutter's
//!   F9 does; during a debug run the run's own path sends the new set to the engine, and the
//!   rows are `중단점 확인 대기` until the engine accepts it (judgment 2).
//! - **A row** is the file, the line, the line's text from its first non-blank character, and
//!   the state: the gutter's mark, and the state word of `ux.md` 3's breakpoint axis when there
//!   is one (awaiting confirmation, location lost, the reasons it cannot be set). A breakpoint
//!   that stops on another line says where. A deleted file, or one outside the open project
//!   folder, is shown with that fact and kept until the person removes it (judgment 3).
//! - **Keys** (zed-reference §20.6): `backspace` and `delete` remove the selected breakpoint,
//!   `enter` goes to its line; the kit's list moves the selection. Removing all of them asks
//!   first (`BreakpointPrompt`; the host shows the question and gives the answer back).
//! - Rows are made on the background executor when the sets, the documents, the analysis, the
//!   project or the language change; drawing reads the made rows only (PF-1).
use crate::{RunPanelError, RunServices, launch::error};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable,
    IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window, div, prelude::*, px,
};
use hbs_schema::language::{LocalizedText, StatusWord};
use hbs_text::LineId;
use hbs_ui::{
    Button, StatusLabel, StatusTone, UiAppearance, UiLanguage, UiPhrase, debug_display::GutterMark,
    icons::Icon, list::VirtualList, modal::ModalSpec,
};
use hbs_workspace::{
    AnalysisEvent, Breakpoint, BreakpointChange, BreakpointError, BreakpointRow, BreakpointTarget,
    Breakpoints, DocumentEvent, DocumentId, Documents, LiveLineChanged, ProjectEvent, ProjectState,
};
use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

/// How many characters of a line's text a row shows; a longer text ends with `…`.
pub const LINE_TEXT_CHARS_MAX: usize = 60;
/// How many files the remove-all question names; the rest are counted.
const PROMPT_FILES_MAX: usize = 8;

/// What the list does to its selected row, or to all rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BreakpointAction {
    /// Show the document of the selected row with the caret on its line (`enter`).
    GoTo,
    /// Remove the selected breakpoint (`backspace`, `delete`).
    Remove,
    /// Remove every breakpoint, after the person confirmed it.
    RemoveAll,
}

/// One row of the list: one breakpoint of one open document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointListRow {
    pub document: DocumentId,
    /// The breakpoint in the document's set: removing the row takes this entry off.
    pub entry: Breakpoint,
    /// The 0-based row of its line in the document; `None` for a breakpoint whose location is
    /// lost.
    pub row: Option<usize>,
    /// What it is now: the gutter's answer (`BreakpointRow::shown`).
    pub target: BreakpointTarget,
    /// The gutter's mark of the row's line.
    pub mark: GutterMark,
    /// The file and the line: `boot.hbt · 17줄`, or the file alone for a lost breakpoint.
    pub place: SharedString,
    /// The line's text from its first non-blank character, at most [`LINE_TEXT_CHARS_MAX`]
    /// characters; empty for a lost breakpoint.
    pub text: SharedString,
    /// The state word, with why the set could not be resolved when there is a reason, or where a
    /// moved breakpoint stops; and its icon. `None` for a breakpoint that stops on its line.
    pub state: Option<(SharedString, Icon)>,
    /// What is known of the document's file when it is not a file on disk inside the open
    /// project folder (FX-BRK judgment 3).
    pub file: Option<SharedString>,
}

/// The list asks its host to show this question; the host gives the answer back with
/// [`BreakpointList::answer_remove_all`] (`choice` is the index in the spec's choices: 0
/// cancel, 1 remove all).
#[derive(Clone, Debug)]
pub struct BreakpointPrompt {
    pub id: SharedString,
    pub spec: ModalSpec,
}

/// What the list asks of its host and its panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointListEvent {
    /// Show `document` with the caret on `line`, in the source.
    GoTo { document: DocumentId, line: LineId },
    /// A refused key, button or answer, in both languages.
    Notice(LocalizedText),
}

/// The breakpoint sets a remove-all question counted, by document.
type Counted = Vec<(DocumentId, Arc<Breakpoints>)>;

/// The list's buttons: [줄로 가기], [지우기], [모두 지우기].
const BUTTONS: usize = 3;
/// The places the list takes in the Tab order from the `tab_index` it is given: the list itself,
/// then its buttons (FX-ASK3 F2: the run panel puts its next handles after them).
pub(crate) const TAB_STOPS: isize = 1 + BUTTONS as isize;

/// The breakpoint list. Created by the run panel ([`crate::RunPanel::breakpoints`]).
pub struct BreakpointList {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[BreakpointListRow]>>>,
    /// The focus of [줄로 가기], [지우기], [모두 지우기].
    buttons: [FocusHandle; BUTTONS],
    work: Option<Task<()>>,
    /// The remove-all question shown, with the sets it counted.
    confirm: Option<(SharedString, Counted)>,
    next_prompt: u64,
    language: UiLanguage,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<BreakpointListEvent> for BreakpointList {}
impl EventEmitter<BreakpointPrompt> for BreakpointList {}

impl Focusable for BreakpointList {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.read(cx).focus_handle(cx)
    }
}

fn phrase(phrase: UiPhrase) -> LocalizedText {
    crate::words(|lang| phrase.text(lang))
}

const NONE_SELECTED: UiPhrase = UiPhrase::new("no breakpoint selected", "고른 중단점 없음");
const NO_BREAKPOINTS: UiPhrase = UiPhrase::new("no breakpoints", "중단점 없음");
const CONFIRMING: UiPhrase = UiPhrase::new(
    "removal of all breakpoints awaiting confirmation",
    "중단점 모두 지우기 확인 중",
);

impl BreakpointList {
    pub(crate) fn new(
        services: RunServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = appearance.read(cx).snapshot().language;
        let rows: Rc<RefCell<Arc<[BreakpointListRow]>>> = Rc::new(RefCell::new(Arc::from([])));
        let drawn = rows.clone();
        let look = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                NO_BREAKPOINTS.text(language),
                appearance.clone(),
                tab_index,
                move |index, style, _, _| match drawn.borrow().get(index) {
                    Some(row) => row_element(row, style, &look),
                    None => div().into_any_element(),
                },
                cx,
            );
            let copied = rows.clone();
            list.set_copy_text(move |index, _| {
                copied
                    .borrow()
                    .get(index)
                    .map(|row| format!("{} · {}", row.place, row.text).into())
            });
            list
        });
        let documents = services.documents.clone();
        let mut subscriptions = vec![
            cx.subscribe(&documents, |this, _, _: &BreakpointChange, cx| {
                this.refresh(cx)
            }),
            cx.subscribe(&documents, |this, _, _: &LiveLineChanged, cx| {
                this.refresh(cx)
            }),
            cx.subscribe(&documents, |this, _, event: &DocumentEvent, cx| {
                let id = match event {
                    DocumentEvent::Changed { id, .. }
                    | DocumentEvent::Saved { id, .. }
                    | DocumentEvent::SaveFailed { id, .. }
                    | DocumentEvent::Reloaded { id }
                    | DocumentEvent::ReloadFailed { id, .. }
                    | DocumentEvent::Closed { id } => *id,
                    _ => return,
                };
                if this.concerns(id, cx) {
                    this.refresh(cx);
                }
            }),
            cx.subscribe(&services.analysis, |this, _, event: &AnalysisEvent, cx| {
                let id = match event {
                    AnalysisEvent::Updated { id, .. }
                    | AnalysisEvent::Stale { id }
                    | AnalysisEvent::UnsavedInputs { id, .. } => *id,
                    _ => return,
                };
                if this.concerns(id, cx) {
                    this.refresh(cx);
                }
            }),
            cx.subscribe(&services.project, |this, _, event: &ProjectEvent, cx| {
                if matches!(event, ProjectEvent::Changed(_)) {
                    this.refresh(cx);
                }
            }),
            cx.observe(&appearance, |this, look, cx| {
                let language = look.read(cx).snapshot().language;
                if language != this.language {
                    this.language = language;
                    this.list.update(cx, |list, cx| {
                        list.set_empty_label(NO_BREAKPOINTS.text(language), cx)
                    });
                    this.refresh(cx);
                }
            }),
        ];
        subscriptions.push(
            cx.subscribe(&list, |_, _, _: &hbs_ui::list::ListSelection, cx| {
                cx.notify()
            }),
        );
        let mut this = Self {
            buttons: std::array::from_fn(|i| hbs_ui::focus_handle(tab_index + 1 + i as isize, cx)),
            services,
            appearance,
            list,
            rows,
            work: None,
            confirm: None,
            next_prompt: 1,
            language,
            _subscriptions: subscriptions,
        };
        this.refresh(cx);
        this
    }

    /// The rows as made last, in the order drawn: documents in opening order, in each the
    /// breakpoints by line, lost ones last.
    pub fn rows(&self) -> Arc<[BreakpointListRow]> {
        self.rows.borrow().clone()
    }

    /// The kit list that draws the rows: its selection and focus.
    pub fn list(&self) -> Entity<VirtualList> {
        self.list.clone()
    }

    /// The selected row's index.
    pub fn selected(&self, cx: &App) -> Option<usize> {
        self.list.read(cx).selected()
    }

    /// Whether the list has a remove-all question open.
    pub fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    fn concerns(&self, id: DocumentId, cx: &App) -> bool {
        self.services
            .documents
            .read(cx)
            .breakpoints(id)
            .is_some_and(|set| !set.entries().is_empty())
            || self.rows.borrow().iter().any(|row| row.document == id)
    }

    fn selected_row(&self, cx: &App) -> Option<BreakpointListRow> {
        let index = self.list.read(cx).selected()?;
        self.rows.borrow().get(index).cloned()
    }

    /// Why `action` cannot be done now; `None` when it can.
    pub fn reason(&self, action: BreakpointAction, cx: &App) -> Option<UiPhrase> {
        if self.confirm.is_some() {
            return Some(CONFIRMING);
        }
        match action {
            BreakpointAction::GoTo | BreakpointAction::Remove => {
                let Some(row) = self.selected_row(cx) else {
                    return Some(if self.rows.borrow().is_empty() {
                        NO_BREAKPOINTS
                    } else {
                        NONE_SELECTED
                    });
                };
                (action == BreakpointAction::GoTo && line_of(&row).is_none()).then(|| {
                    let word = StatusWord::BreakpointLocationLost.phrase();
                    UiPhrase::new(word.english, word.korean)
                })
            }
            BreakpointAction::RemoveAll => self
                .services
                .documents
                .read(cx)
                .breakpoint_documents()
                .is_empty()
                .then_some(NO_BREAKPOINTS),
        }
    }

    /// Does `action`, as its key and its button do.
    pub fn perform(
        &mut self,
        action: BreakpointAction,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if let Some(why) = self.reason(action, cx) {
            return Err(error(phrase(why)));
        }
        match action {
            BreakpointAction::GoTo => self.go_to_selected(cx),
            BreakpointAction::Remove => self.remove_selected(cx),
            BreakpointAction::RemoveAll => self.request_remove_all(cx),
        }
    }

    fn go_to_selected(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let row = self
            .selected_row(cx)
            .ok_or_else(|| error(phrase(NONE_SELECTED)))?;
        let line = line_of(&row).ok_or_else(|| {
            error(crate::words(|lang| {
                StatusWord::BreakpointLocationLost.text(crate::model_language(lang))
            }))
        })?;
        cx.emit(BreakpointListEvent::GoTo {
            document: row.document,
            line,
        });
        Ok(())
    }

    /// Takes the selected breakpoint off its document's set: the one the row shows, found in
    /// the set the document holds now. The row goes at once, the next row is selected, and the
    /// rows are made again from the changed set.
    fn remove_selected(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let index = self
            .list
            .read(cx)
            .selected()
            .ok_or_else(|| error(phrase(NONE_SELECTED)))?;
        let row = self
            .rows
            .borrow()
            .get(index)
            .cloned()
            .ok_or_else(|| error(phrase(NONE_SELECTED)))?;
        let refused = |e: BreakpointError| {
            error(crate::words(|lang| {
                e.message_in(crate::model_language(lang))
            }))
        };
        let now = self
            .services
            .documents
            .read(cx)
            .breakpoints(row.document)
            .ok_or(BreakpointError::UnknownDocument)
            .map_err(refused)?;
        let at = now
            .entries()
            .iter()
            .position(|entry| *entry == row.entry)
            .ok_or(BreakpointError::NoLine)
            .map_err(refused)?;
        self.services
            .documents
            .update(cx, |d, cx| d.remove_breakpoint(row.document, &now, at, cx))
            .map_err(refused)?;
        let left: Arc<[BreakpointListRow]> = self
            .rows
            .borrow()
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, row)| row.clone())
            .collect();
        let count = left.len();
        *self.rows.borrow_mut() = left;
        self.list.update(cx, |list, cx| {
            list.set_count(count, cx);
            if count > 0 {
                let _ = list.select(index.min(count - 1), cx);
            }
        });
        cx.notify();
        Ok(())
    }

    /// Opens the remove-all question for the breakpoints the documents hold now; the answer
    /// removes exactly those ([`BreakpointList::answer_remove_all`]).
    fn request_remove_all(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let docs = self.services.documents.read(cx);
        let sets: Counted = docs
            .breakpoint_documents()
            .into_iter()
            .filter_map(|id| Some((id, docs.breakpoints(id)?)))
            .collect();
        if sets.is_empty() {
            return Err(error(phrase(NO_BREAKPOINTS)));
        }
        let root = project_root(&self.services.project.read(cx).state());
        let files: Vec<(String, usize)> = sets
            .iter()
            .filter_map(|(id, set)| {
                let doc = docs.snapshot(*id)?;
                Some((shown_name(&doc.path, root.as_deref()), set.entries().len()))
            })
            .collect();
        let count: usize = sets.iter().map(|(_, set)| set.entries().len()).sum();
        let detail = |lang: UiLanguage| {
            let mut parts: Vec<String> = files
                .iter()
                .take(PROMPT_FILES_MAX)
                .map(|(name, n)| format!("{name}: {n}"))
                .collect();
            let more = files.len().saturating_sub(PROMPT_FILES_MAX);
            if more > 0 {
                let noun = hbs_ui::english_noun(more, "file", "files");
                parts.push(hbs_ui::ui_format!(
                    lang,
                    "{more} more {noun}",
                    "외 파일 {more}개"
                ));
            }
            SharedString::from(parts.join("; "))
        };
        let pair = |p: UiPhrase| [SharedString::from(p.english), SharedString::from(p.korean)];
        let spec = ModalSpec::bilingual(
            pair(UiPhrase::new(
                "Remove all breakpoints",
                "중단점 모두 지우기",
            )),
            [UiLanguage::English, UiLanguage::Korean].map(|lang| {
                let noun = hbs_ui::english_noun(count, "breakpoint", "breakpoints");
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Remove all {count} {noun}?",
                    "중단점 {count}개를 모두 지울까요?"
                ))
            }),
            Some([UiLanguage::English, UiLanguage::Korean].map(detail)),
            vec![
                pair(UiPhrase::new("Cancel", "취소")),
                pair(UiPhrase::new("Remove all", "모두 지우기")),
            ],
            0,
            0,
        )
        .map_err(|e| error(crate::words(|lang| e.detail_in(lang))))?;
        let id: SharedString =
            format!("hbstudio.breakpoints.remove_all.{}", self.next_prompt).into();
        self.next_prompt += 1;
        self.confirm = Some((id.clone(), sets));
        cx.emit(BreakpointPrompt { id, spec });
        cx.notify();
        Ok(())
    }

    /// The answer to the remove-all question `id`; `false` when `id` is not this list's open
    /// question. `1` removes the breakpoints the question counted, when no document changed
    /// them since (else nothing is removed and a notice says why); any other answer removes
    /// nothing.
    pub fn answer_remove_all(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        let Some((_, sets)) = self.confirm.take_if(|(asked, _)| asked.as_ref() == id) else {
            return false;
        };
        cx.notify();
        if choice != 1 {
            return true;
        }
        let cleared = self
            .services
            .documents
            .update(cx, |d, cx| d.clear_breakpoints(&sets, cx));
        if let Err(e) = cleared {
            let reason = match e {
                BreakpointError::Stale => phrase(UiPhrase::new(
                    "Breakpoints changed after the question; nothing was removed",
                    "물은 뒤에 중단점이 바뀌어 아무것도 지우지 않음",
                )),
                other => crate::words(|lang| other.message_in(crate::model_language(lang))),
            };
            cx.emit(BreakpointListEvent::Notice(reason));
        }
        true
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function || m.shift {
            return;
        }
        // Only the list's own keys: a focused button takes its `enter` itself.
        if !self.list.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        let action = match event.keystroke.key.as_str() {
            "backspace" | "delete" => BreakpointAction::Remove,
            "enter" => BreakpointAction::GoTo,
            _ => return,
        };
        cx.stop_propagation();
        if let Err(e) = self.perform(action, cx) {
            cx.emit(BreakpointListEvent::Notice(refusal(&e)));
        }
    }

    /// Makes the rows again on the background executor from what the workspace holds now. A
    /// newer refresh replaces an older one that has not ended. With no breakpoint in any open
    /// document there is nothing to make: the list is emptied at once and no work is started
    /// (no idle work for a workspace without breakpoints).
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.language;
        let docs = self.services.documents.read(cx);
        if docs.breakpoint_documents().is_empty() {
            self.work = None;
            if !self.rows.borrow().is_empty() {
                self.place(Vec::new(), cx);
            }
            return;
        }
        let analysis = self.services.analysis.read(cx);
        let root = project_root(&self.services.project.read(cx).state());
        let mut sources = Vec::new();
        for id in docs.breakpoint_documents() {
            let (Some(doc), Some(shown)) = (
                docs.snapshot(id),
                docs.shown_breakpoints(Some(analysis), id),
            ) else {
                continue;
            };
            let shown: ShownWork = Box::new(shown);
            sources.push(Source {
                document: id,
                name: shown_name(&doc.path, root.as_deref()),
                doc,
                file: docs.document_file(id),
                shown,
            });
        }
        let made = cx.background_spawn(async move { make_rows(lang, root.as_deref(), sources) });
        self.work = Some(cx.spawn(async move |this, cx| {
            let rows = made.await;
            let _ = this.update(cx, |this, cx| this.place(rows, cx));
        }));
    }

    /// Places made rows, keeping the selection on the same breakpoint, or on the row at the
    /// same place when that breakpoint is gone.
    fn place(&mut self, rows: Vec<BreakpointListRow>, cx: &mut Context<Self>) {
        self.work = None;
        let before = self.list.read(cx).selected();
        let kept = before
            .and_then(|i| self.rows.borrow().get(i).map(|r| (r.document, r.entry)))
            .and_then(|key| rows.iter().position(|r| (r.document, r.entry) == key));
        let count = rows.len();
        *self.rows.borrow_mut() = rows.into();
        self.list.update(cx, |list, cx| {
            list.set_count(count, cx);
            match (kept, before) {
                (Some(at), _) => {
                    let _ = list.select(at, cx);
                }
                (None, Some(at)) if count > 0 => {
                    let _ = list.select(at.min(count - 1), cx);
                }
                _ => list.clear_selection(cx),
            }
        });
        cx.notify();
    }

    fn button(
        &self,
        action: BreakpointAction,
        id: &'static str,
        label: UiPhrase,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> Button {
        let lang = self.language;
        let reason = self.reason(action, cx).map(|why| {
            SharedString::from(hbs_ui::ui_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                why.text(lang)
            ))
        });
        let this = cx.weak_entity();
        Button::new(id, label.text(lang), focus, self.appearance.clone())
            .unavailable(reason)
            .on_activate(move |_, cx| {
                let _ = this.update(cx, |list, cx| {
                    if let Err(e) = list.perform(action, cx) {
                        cx.emit(BreakpointListEvent::Notice(refusal(&e)));
                    }
                });
            })
    }
}

/// A refusal of the panel's kind as the words of a notice.
fn refusal(e: &RunPanelError) -> LocalizedText {
    crate::words(|lang| e.text(lang))
}

/// The line a row's breakpoint is set on, when it is on a line of the document now.
fn line_of(row: &BreakpointListRow) -> Option<LineId> {
    match (row.entry, row.row) {
        (Breakpoint::Set(line), Some(_)) => Some(line),
        _ => None,
    }
}

/// The open folder's root, whatever its scan says; `None` without a folder.
fn project_root(state: &ProjectState) -> Option<Arc<Path>> {
    match state {
        ProjectState::NoFolder => None,
        ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
            Some(root.clone())
        }
        ProjectState::Ready(snapshot) => Some(snapshot.root().clone()),
    }
}

/// The name a row shows for a document: its path inside the open folder with `/` between the
/// segments, or the whole path for a document outside it.
fn shown_name(path: &Path, root: Option<&Path>) -> String {
    match root.and_then(|root| path.strip_prefix(root).ok()) {
        Some(inside) if inside.components().next().is_some() => inside
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        _ => path.display().to_string(),
    }
}

/// The work that makes a document's rows as the gutter shows them
/// (`Documents::shown_breakpoints`), run on the background executor.
type ShownWork = Box<dyn FnOnce() -> (Arc<[BreakpointRow]>, Option<BreakpointError>) + Send>;

/// What the rows of one document are made from, taken on the foreground.
struct Source {
    document: DocumentId,
    name: String,
    doc: Arc<hbs_workspace::DocumentSnapshot>,
    file: Option<Arc<Path>>,
    shown: ShownWork,
}

/// The gutter's mark of a breakpoint's own line (`hbs_view_source`'s gutter draws the same).
fn mark_of(target: &BreakpointTarget) -> GutterMark {
    match target {
        BreakpointTarget::Here => GutterMark::Breakpoint,
        BreakpointTarget::Moved { .. } => GutterMark::Relocated,
        BreakpointTarget::Pending => GutterMark::Pending,
        BreakpointTarget::Cleanup | BreakpointTarget::Unavailable(_) => GutterMark::Unavailable,
        BreakpointTarget::Lost => GutterMark::Unresolved,
    }
}

/// Blocking: the rows of `sources`, with the file facts read from the file system.
fn breakpoint_state(
    lang: UiLanguage,
    target: &BreakpointTarget,
    reason: Option<&BreakpointError>,
) -> Option<(String, Icon)> {
    let model = crate::model_language(lang);
    match target {
        BreakpointTarget::Here => None,
        BreakpointTarget::Moved { row } => Some((
            hbs_ui::ui_format!(lang, "Stops at line {}", "{}줄에서 멈춤", row + 1),
            Icon::Info,
        )),
        other => other.reason_in(model).map(|word| {
            let text = match (target, reason) {
                (BreakpointTarget::Pending, Some(why)) => {
                    format!("{word} · {}", why.message_in(model))
                }
                _ => word.to_owned(),
            };
            (text, Icon::Warning)
        }),
    }
}

fn make_rows(
    lang: UiLanguage,
    root: Option<&Path>,
    sources: Vec<Source>,
) -> Vec<BreakpointListRow> {
    let mut made = Vec::new();
    for source in sources {
        let (rows, reason) = (source.shown)();
        let file = source
            .file
            .as_deref()
            .and_then(|file| file_fact(lang, file, root));
        let mut ordered: Vec<(usize, &BreakpointRow)> = rows.iter().enumerate().collect();
        ordered.sort_by_key(|(at, row)| (row.row.is_none(), row.row, *at));
        for (_, row) in ordered {
            let place = match row.row {
                Some(r) => {
                    hbs_ui::ui_format!(lang, "{} · line {}", "{} · {}줄", source.name, r + 1)
                }
                None => source.name.clone(),
            };
            let text = row
                .row
                .and_then(|r| source.doc.text.lines().get(r))
                .map(|line| {
                    let content = &source.doc.text.as_str()[line.content.start..line.content.end];
                    cut(content.trim_start())
                })
                .unwrap_or_default();
            let state = breakpoint_state(lang, &row.target, reason.as_ref());
            made.push(BreakpointListRow {
                document: source.document,
                entry: row.entry,
                row: row.row,
                target: row.target.clone(),
                mark: mark_of(&row.target),
                place: place.into(),
                text: text.into(),
                state: state.map(|(text, icon)| (text.into(), icon)),
                file: file.clone().map(Into::into),
            });
        }
    }
    made
}

/// `text` cut to [`LINE_TEXT_CHARS_MAX`] characters, with `…` when cut.
fn cut(text: &str) -> String {
    match text.char_indices().nth(LINE_TEXT_CHARS_MAX) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

/// Blocking: the fact a row shows about its document's file, when the file is not on disk
/// inside the open folder: not on disk (deleted, moved, or never saved), outside the open
/// folder, or that the system could not say, with its words.
fn file_fact(lang: UiLanguage, file: &Path, root: Option<&Path>) -> Option<String> {
    let model = crate::model_language(lang);
    let cause = |failure: &hbs_workspace::IoFailure| {
        hbs_workspace::document_words::system_text_in(model, failure)
    };
    match Documents::file_on_disk(file) {
        Ok(false) => Some(
            lang.label("File not on disk", "디스크에 파일 없음")
                .to_owned(),
        ),
        Err(failure) => Some(hbs_ui::ui_format!(
            lang,
            "Could not check the file · {}",
            "파일을 확인하지 못함 · {}",
            cause(&failure)
        )),
        Ok(true) => match Documents::file_inside(file, root?) {
            Ok(true) => None,
            Ok(false) => Some(
                lang.label("File outside the project folder", "프로젝트 폴더 밖의 파일")
                    .to_owned(),
            ),
            Err(failure) => Some(hbs_ui::ui_format!(
                lang,
                "Could not check the project folder · {}",
                "프로젝트 폴더를 확인하지 못함 · {}",
                cause(&failure)
            )),
        },
    }
}

/// One drawn row: the gutter's mark, the place, the text, the state and the file's fact.
fn row_element(
    row: &BreakpointListRow,
    style: hbs_ui::UiStyle,
    appearance: &Entity<UiAppearance>,
) -> AnyElement {
    let label = |text: &SharedString, icon: Icon| {
        let tone = match icon {
            Icon::Warning => StatusTone::Warning,
            _ => StatusTone::Info,
        };
        StatusLabel::new(text.clone(), icon, tone, appearance.clone()).ok()
    };
    div()
        .flex()
        .items_center()
        .gap(px(style.metrics.space()))
        .overflow_hidden()
        .child(
            div()
                .text_color(style.theme.color(row.mark.token()))
                .child(row.mark.glyph()),
        )
        .child(hbs_ui::painted_text(row.place.clone()))
        .child(
            hbs_ui::painted_text(row.text.clone())
                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted)),
        )
        .children(
            row.state
                .as_ref()
                .and_then(|(text, icon)| label(text, *icon)),
        )
        .children(
            row.file
                .as_ref()
                .and_then(|text| label(text, Icon::Warning)),
        )
        .into_any_element()
}

impl Render for BreakpointList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.language;
        let style = self.appearance.read(cx).snapshot();
        let count = self.rows.borrow().len();
        let buttons = [
            (
                BreakpointAction::GoTo,
                "breakpoints-go-to",
                UiPhrase::new("Go to line", "줄로 가기"),
            ),
            (
                BreakpointAction::Remove,
                "breakpoints-remove",
                UiPhrase::new("Remove", "지우기"),
            ),
            (
                BreakpointAction::RemoveAll,
                "breakpoints-remove-all",
                UiPhrase::new("Remove all", "모두 지우기"),
            ),
        ];
        let focus = self.buttons.clone();
        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(style.metrics.space()))
            .child(hbs_ui::painted_text(hbs_ui::ui_format!(
                lang,
                "Breakpoints · {count}",
                "중단점 · {count}"
            )));
        for ((action, id, label), focus) in buttons.into_iter().zip(focus.iter()) {
            bar = bar.child(self.button(action, id, label, focus, cx));
        }
        div()
            .id("breakpoint-list")
            .size_full()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(style.metrics.row_height() * 4.))
            .on_key_down(cx.listener(Self::on_key))
            .child(bar)
            .child(
                div()
                    .flex_1()
                    .min_h(px(style.metrics.row_height() * 3.))
                    .child(self.list.clone()),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moved_breakpoint_names_the_one_based_stop_line_in_both_languages() {
        let target = BreakpointTarget::Moved { row: 24 };
        for (language, expected) in [
            (UiLanguage::English, "Stops at line 25"),
            (UiLanguage::Korean, "25줄에서 멈춤"),
        ] {
            assert_eq!(
                breakpoint_state(language, &target, None),
                Some((expected.into(), Icon::Info))
            );
        }
    }
}
