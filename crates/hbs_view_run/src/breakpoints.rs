//! The breakpoint list of the run and debug panel (package FX-BRK; FR-GAP-23, FR-UXB-30). Zed's
//! debugger panel lists the project's breakpoints (zed-reference §2.11, §20.2, §20.6); this one
//! lists every breakpoint of the project: of the open documents, test files and group files
//! alike, and those the project keeps for files that are not open (package UXR-W3M, contract
//! change UXR-C4, `ux.md` 7.1 and 7.2).
//!
//! - **One truth** (FX-BRK judgment 1). The list keeps no breakpoint. Its rows are made from the
//!   sets `Documents` holds, with the answer the gutter draws (`BreakpointRow::shown`), and from
//!   the kept breakpoints `Documents` holds, so the list and the gutter show the same state.
//!   Removing a row changes that set as the gutter's F9 does; during a debug run the run's own
//!   path sends the new set to the engine, and the rows are `중단점 확인 대기` until the engine
//!   accepts it (judgment 2).
//! - **A row** is the file, the line, the line's text from its first non-blank character, and
//!   the state: the gutter's mark, and the state word of `ux.md` 3's breakpoint axis when there
//!   is one (awaiting confirmation, location lost, the reasons it cannot be set, turned off). A
//!   breakpoint that stops on another line says where. A deleted file, or one outside the open
//!   project folder, is shown with that fact and kept until the person removes it (judgment 3).
//!   A kept breakpoint of a file that is not open is read against the file on disk by the strict
//!   rule of `ux.md` 7.2: one that does not stand is `중단점 위치 잃음` with its kept line and text.
//! - **Keys** (zed-reference §20.6): `backspace` and `delete` remove the selected breakpoint,
//!   `enter` goes to its line, `space` turns it on or off (`debugger::ToggleEnableBreakpoint`);
//!   the kit's list moves the selection. Removing all of them asks first (`BreakpointPrompt`;
//!   the host shows the question and gives the answer back).
//! - Rows are made on the background executor when the sets, the kept breakpoints, the
//!   documents, the analysis, the project or the language change; drawing reads the made rows
//!   only (PF-1).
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
    Breakpoints, DocumentEvent, DocumentId, Documents, KeptBreakpoint, KeptBreakpointsChanged,
    LiveLineChanged, ProjectEvent, ProjectState,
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
    /// Turn the selected breakpoint on or off in its place (`space`, package UXR-W3M).
    Toggle,
}

/// Where the breakpoint of a row is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BreakpointHome {
    /// In the set of an open document: removing the row takes this entry off.
    Set {
        document: DocumentId,
        entry: Breakpoint,
    },
    /// Kept by the project (package UXR-W3M): the `at`-th kept breakpoint of the canonical file
    /// `file`. `document` is the file's open document when it is open (then the kept breakpoint
    /// is one that did not reattach), `None` for a file that is not open.
    Kept {
        file: Arc<Path>,
        at: usize,
        kept: KeptBreakpoint,
        document: Option<DocumentId>,
    },
}

/// One row of the list: one breakpoint of the project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointListRow {
    /// Where the breakpoint is held.
    pub home: BreakpointHome,
    /// The 0-based row of its line in the document, or in the file on disk for a kept breakpoint
    /// of a file that is not open; `None` for a breakpoint whose location is lost.
    pub row: Option<usize>,
    /// What it is now: the gutter's answer (`BreakpointRow::shown`), or for a kept one `Kept`,
    /// `Off` or `Lost`.
    pub target: BreakpointTarget,
    /// The gutter's mark of the row's line.
    pub mark: GutterMark,
    /// The file and the line: `boot.hbt · 17줄`, or the file alone for a lost breakpoint of an
    /// open document; a kept one says its kept line.
    pub place: SharedString,
    /// The line's text from its first non-blank character, at most [`LINE_TEXT_CHARS_MAX`]
    /// characters; empty for a lost breakpoint of an open document, the kept text for a kept
    /// one.
    pub text: SharedString,
    /// The state word, with why the set could not be resolved when there is a reason, or where a
    /// moved breakpoint stops; and its icon. `None` for a breakpoint that stops on its line.
    pub state: Option<(SharedString, Icon)>,
    /// What is known of the document's file when it is not a file on disk inside the open
    /// project folder (FX-BRK judgment 3).
    pub file: Option<SharedString>,
}

impl BreakpointListRow {
    /// The open document of the row's breakpoint, when there is one.
    pub fn document(&self) -> Option<DocumentId> {
        match &self.home {
            BreakpointHome::Set { document, .. } => Some(*document),
            BreakpointHome::Kept { document, .. } => *document,
        }
    }

    /// Whether the row's breakpoint is turned off.
    pub fn off(&self) -> bool {
        match &self.home {
            BreakpointHome::Set { entry, .. } => matches!(entry, Breakpoint::Off(_)),
            BreakpointHome::Kept { kept, .. } => !kept.on,
        }
    }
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
    /// Open the file `file`, which is not open, with the caret on its 1-based line `line`
    /// whose text is `text` (a kept breakpoint, package UXR-W3M).
    GoToFile {
        file: Arc<Path>,
        line: u32,
        text: Arc<str>,
    },
    /// A refused key, button or answer, in both languages.
    Notice(LocalizedText),
}

/// The breakpoint sets a remove-all question counted, by document, and the version of the kept
/// breakpoints it counted.
type Counted = (Vec<(DocumentId, Arc<Breakpoints>)>, u64);

/// The list's buttons: [줄로 가기], [켜기] / [끄기], [지우기], [모두 지우기].
const BUTTONS: usize = 4;
/// The places the list takes in the Tab order from the `tab_index` it is given: the list itself,
/// then its buttons (FX-ASK3 F2: the run panel puts its next handles after them).
pub(crate) const TAB_STOPS: isize = 1 + BUTTONS as isize;

/// The breakpoint list. Created by the run panel ([`crate::RunPanel::breakpoints`]).
pub struct BreakpointList {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[BreakpointListRow]>>>,
    /// The version of the kept breakpoints the rows were made from.
    kept_version: u64,
    /// The focus of [줄로 가기], [켜기] / [끄기], [지우기], [모두 지우기].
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

/// The words of `중단점 위치 잃음` as a reason.
fn lost_phrase() -> UiPhrase {
    let word = StatusWord::BreakpointLocationLost.phrase();
    UiPhrase::new(word.english, word.korean)
}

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
            cx.subscribe(&documents, |this, _, _: &KeptBreakpointsChanged, cx| {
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
            kept_version: 0,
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
    /// breakpoints by line, lost ones last, then the kept ones of the document that did not
    /// reattach; then the kept breakpoints of the files that are not open, by path, in each by
    /// line, lost ones last.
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
            || self
                .rows
                .borrow()
                .iter()
                .any(|row| row.document() == Some(id))
    }

    fn selected_row(&self, cx: &App) -> Option<BreakpointListRow> {
        let index = self.list.read(cx).selected()?;
        self.rows.borrow().get(index).cloned()
    }

    /// Whether the project holds any breakpoint: of an open document or kept.
    fn any(docs: &Documents) -> bool {
        !docs.breakpoint_documents().is_empty() || !docs.kept_files().is_empty()
    }

    /// Why `action` cannot be done now; `None` when it can.
    pub fn reason(&self, action: BreakpointAction, cx: &App) -> Option<UiPhrase> {
        if self.confirm.is_some() {
            return Some(CONFIRMING);
        }
        match action {
            BreakpointAction::GoTo | BreakpointAction::Remove | BreakpointAction::Toggle => {
                let Some(row) = self.selected_row(cx) else {
                    return Some(if self.rows.borrow().is_empty() {
                        NO_BREAKPOINTS
                    } else {
                        NONE_SELECTED
                    });
                };
                (action != BreakpointAction::Remove && row.row.is_none()).then(lost_phrase)
            }
            BreakpointAction::RemoveAll => {
                (!Self::any(self.services.documents.read(cx))).then_some(NO_BREAKPOINTS)
            }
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
            BreakpointAction::Toggle => self.toggle_selected(cx),
        }
    }

    fn go_to_selected(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let row = self
            .selected_row(cx)
            .ok_or_else(|| error(phrase(NONE_SELECTED)))?;
        let lost = || error(phrase(lost_phrase()));
        match (&row.home, row.row) {
            (BreakpointHome::Set { document, entry }, Some(_)) => {
                let (Breakpoint::Set(line) | Breakpoint::Off(line)) = *entry else {
                    return Err(lost());
                };
                cx.emit(BreakpointListEvent::GoTo {
                    document: *document,
                    line,
                });
            }
            (
                BreakpointHome::Kept {
                    file,
                    kept,
                    document: None,
                    ..
                },
                Some(_),
            ) => cx.emit(BreakpointListEvent::GoToFile {
                file: file.clone(),
                line: kept.line,
                text: kept.text.clone(),
            }),
            _ => return Err(lost()),
        }
        Ok(())
    }

    /// The refusal of a workspace call, in both languages.
    fn refused(e: BreakpointError) -> RunPanelError {
        error(crate::words(|lang| {
            e.message_in(crate::model_language(lang))
        }))
    }

    /// Takes the selected breakpoint away: the one the row shows, found in the set the document
    /// holds now, or the kept one by its place while the kept breakpoints are as the rows saw
    /// them. The row goes at once, the next row is selected, and the rows are made again.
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
        match &row.home {
            BreakpointHome::Set { document, entry } => {
                let now = self
                    .services
                    .documents
                    .read(cx)
                    .breakpoints(*document)
                    .ok_or(BreakpointError::UnknownDocument)
                    .map_err(Self::refused)?;
                let at = now
                    .entries()
                    .iter()
                    .position(|held| held == entry)
                    .ok_or(BreakpointError::NoLine)
                    .map_err(Self::refused)?;
                self.services
                    .documents
                    .update(cx, |d, cx| d.remove_breakpoint(*document, &now, at, cx))
                    .map_err(Self::refused)?;
            }
            BreakpointHome::Kept { file, at, .. } => {
                let version = self.kept_version;
                self.services
                    .documents
                    .update(cx, |d, cx| d.remove_kept_breakpoint(file, *at, version, cx))
                    .map_err(Self::refused)?;
            }
        }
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

    /// Turns the selected breakpoint on or off in its place (`ux.md` 7.2): in its document's set
    /// as the gutter's context menu does, or the kept one by its place. A lost one is refused
    /// with `중단점 위치 잃음` (in `reason`).
    fn toggle_selected(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let row = self
            .selected_row(cx)
            .ok_or_else(|| error(phrase(NONE_SELECTED)))?;
        let on = row.off();
        match &row.home {
            BreakpointHome::Set { document, entry } => {
                let (Breakpoint::Set(line) | Breakpoint::Off(line)) = *entry else {
                    return Err(error(phrase(lost_phrase())));
                };
                self.services
                    .documents
                    .update(cx, |d, cx| {
                        d.set_breakpoint_enabled(*document, line, on, cx)
                    })
                    .map_err(Self::refused)
            }
            BreakpointHome::Kept { file, at, .. } => {
                let version = self.kept_version;
                self.services
                    .documents
                    .update(cx, |d, cx| d.set_kept_enabled(file, *at, on, version, cx))
                    .map_err(Self::refused)
            }
        }
    }

    /// Opens the remove-all question for the breakpoints the documents hold now and those the
    /// project keeps, turned off ones too; the answer removes exactly those
    /// ([`BreakpointList::answer_remove_all`]).
    fn request_remove_all(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let docs = self.services.documents.read(cx);
        let sets: Vec<(DocumentId, Arc<Breakpoints>)> = docs
            .breakpoint_documents()
            .into_iter()
            .filter_map(|id| Some((id, docs.breakpoints(id)?)))
            .collect();
        let kept = docs.kept_files();
        if sets.is_empty() && kept.is_empty() {
            return Err(error(phrase(NO_BREAKPOINTS)));
        }
        let project = self.services.project.read(cx);
        let root = project_root(&project.state());
        let canonical = project.canonical_root().map(Path::to_path_buf);
        let mut files: Vec<(String, usize)> = sets
            .iter()
            .filter_map(|(id, set)| {
                let doc = docs.snapshot(*id)?;
                Some((shown_name(&doc.path, root.as_deref()), set.entries().len()))
            })
            .collect();
        for file in &kept {
            let name = shown_name(&file.file, canonical.as_deref());
            match files.iter_mut().find(|(shown, _)| *shown == name) {
                Some((_, n)) => *n += file.breakpoints.len(),
                None => files.push((name, file.breakpoints.len())),
            }
        }
        let count: usize = files.iter().map(|(_, n)| n).sum();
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
        let version = docs.kept_version();
        let id: SharedString =
            format!("hbstudio.breakpoints.remove_all.{}", self.next_prompt).into();
        self.next_prompt += 1;
        self.confirm = Some((id.clone(), (sets, version)));
        cx.emit(BreakpointPrompt { id, spec });
        cx.notify();
        Ok(())
    }

    /// The answer to the remove-all question `id`; `false` when `id` is not this list's open
    /// question. `1` removes the breakpoints the question counted, when no document and no kept
    /// breakpoint changed since (else nothing is removed and a notice says why); any other
    /// answer removes nothing.
    pub fn answer_remove_all(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        let Some((_, (sets, version))) = self.confirm.take_if(|(asked, _)| asked.as_ref() == id)
        else {
            return false;
        };
        cx.notify();
        if choice != 1 {
            return true;
        }
        let cleared = self.services.documents.update(cx, |d, cx| {
            if d.kept_version() != version {
                return Err(BreakpointError::Stale);
            }
            d.clear_breakpoints(&sets, cx)?;
            d.clear_kept_breakpoints(version, cx)
        });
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
        // Only the list's own keys: a focused button takes its `enter` and `space` itself.
        if !self.list.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        let action = match event.keystroke.key.as_str() {
            "backspace" | "delete" => BreakpointAction::Remove,
            "enter" => BreakpointAction::GoTo,
            "space" => BreakpointAction::Toggle,
            _ => return,
        };
        cx.stop_propagation();
        if let Err(e) = self.perform(action, cx) {
            cx.emit(BreakpointListEvent::Notice(refusal(&e)));
        }
    }

    /// Makes the rows again on the background executor from what the workspace holds now. A
    /// newer refresh replaces an older one that has not ended. With no breakpoint in any open
    /// document and none kept there is nothing to make: the list is emptied at once and no work
    /// is started (no idle work for a workspace without breakpoints).
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.language;
        let docs = self.services.documents.read(cx);
        let version = docs.kept_version();
        if !Self::any(docs) {
            self.work = None;
            self.kept_version = version;
            if !self.rows.borrow().is_empty() {
                self.place(Vec::new(), version, cx);
            }
            return;
        }
        let analysis = self.services.analysis.read(cx);
        let project = self.services.project.read(cx);
        let root = project_root(&project.state());
        let canonical = project.canonical_root().map(Path::to_path_buf);
        let kept_files = docs.kept_files();
        let mut sources = Vec::new();
        let mut open_files = Vec::new();
        for id in docs.ids() {
            let Some(doc) = docs.snapshot(id) else {
                continue;
            };
            let file = docs.document_file(id);
            let lost: Vec<KeptBreakpoint> = file
                .as_ref()
                .and_then(|file| kept_files.iter().find(|kept| kept.file == *file))
                .map(|kept| kept.breakpoints.to_vec())
                .unwrap_or_default();
            if let Some(file) = &file {
                open_files.push(file.clone());
            }
            let set = docs
                .breakpoints(id)
                .is_some_and(|set| !set.entries().is_empty());
            if !set && lost.is_empty() {
                continue;
            }
            let Some(shown) = docs.shown_breakpoints(Some(analysis), id) else {
                continue;
            };
            let shown: ShownWork = Box::new(shown);
            sources.push(Source {
                document: id,
                name: shown_name(&doc.path, root.as_deref()),
                doc,
                file,
                shown,
                lost,
            });
        }
        let closed: Vec<Closed> = kept_files
            .into_iter()
            .filter(|kept| !open_files.contains(&kept.file))
            .map(|kept| Closed {
                name: shown_name(&kept.file, canonical.as_deref()),
                file: kept.file,
                kept: kept.breakpoints,
            })
            .collect();
        let made =
            cx.background_spawn(async move { make_rows(lang, root.as_deref(), sources, closed) });
        self.work = Some(cx.spawn(async move |this, cx| {
            let rows = made.await;
            let _ = this.update(cx, |this, cx| this.place(rows, version, cx));
        }));
    }

    /// Places made rows, keeping the selection on the same breakpoint, or on the row at the
    /// same place when that breakpoint is gone.
    fn place(&mut self, rows: Vec<BreakpointListRow>, version: u64, cx: &mut Context<Self>) {
        self.work = None;
        self.kept_version = version;
        let before = self.list.read(cx).selected();
        let key = |row: &BreakpointListRow| match &row.home {
            BreakpointHome::Set { document, entry } => (Some(*document), Some(*entry), None),
            BreakpointHome::Kept { file, kept, .. } => (
                None,
                None,
                Some((file.clone(), kept.line, kept.text.clone())),
            ),
        };
        let kept = before
            .and_then(|i| self.rows.borrow().get(i).map(key))
            .and_then(|was| rows.iter().position(|row| key(row) == was));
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
/// segments, or the whole path for a document outside it. A kept file's canonical path is
/// named against the folder's canonical root.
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

/// What the rows of one open document are made from, taken on the foreground.
struct Source {
    document: DocumentId,
    name: String,
    doc: Arc<hbs_workspace::DocumentSnapshot>,
    file: Option<Arc<Path>>,
    shown: ShownWork,
    /// The kept breakpoints of its file that did not reattach.
    lost: Vec<KeptBreakpoint>,
}

/// The kept breakpoints of a file that is not open, taken on the foreground.
struct Closed {
    name: String,
    file: Arc<Path>,
    kept: Arc<[KeptBreakpoint]>,
}

/// The gutter's mark of a breakpoint's own line (`hbs_view_source`'s gutter draws the same).
fn mark_of(target: &BreakpointTarget) -> GutterMark {
    match target {
        BreakpointTarget::Here | BreakpointTarget::Kept => GutterMark::Breakpoint,
        BreakpointTarget::Moved { .. } => GutterMark::Relocated,
        BreakpointTarget::Pending => GutterMark::Pending,
        BreakpointTarget::Cleanup | BreakpointTarget::Unavailable(_) => GutterMark::Unavailable,
        // The empty mark: a turned-off breakpoint, and one with no line (`ux.md` 7.2); the
        // state word tells the two apart, not the shape alone.
        BreakpointTarget::Lost | BreakpointTarget::Off => GutterMark::Unresolved,
    }
}

/// The state word and icon of a row.
fn breakpoint_state(
    lang: UiLanguage,
    target: &BreakpointTarget,
    reason: Option<&BreakpointError>,
) -> Option<(String, Icon)> {
    let model = crate::model_language(lang);
    match target {
        BreakpointTarget::Here | BreakpointTarget::Kept => None,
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
            let icon = match target {
                BreakpointTarget::Off => Icon::Info,
                _ => Icon::Warning,
            };
            (text, icon)
        }),
    }
}

/// A kept breakpoint's row: `row` is where it stands now, `None` when it does not.
fn kept_row(
    lang: UiLanguage,
    name: &str,
    (file, at, kept, document): (Arc<Path>, usize, KeptBreakpoint, Option<DocumentId>),
    row: Option<usize>,
    fact: Option<String>,
) -> BreakpointListRow {
    let target = match (row, kept.on) {
        (None, _) => BreakpointTarget::Lost,
        (Some(_), true) => BreakpointTarget::Kept,
        (Some(_), false) => BreakpointTarget::Off,
    };
    let place = hbs_ui::ui_format!(lang, "{} · line {}", "{} · {}줄", name, kept.line);
    let text = cut(kept.text.trim_start());
    let state = breakpoint_state(lang, &target, None);
    BreakpointListRow {
        mark: mark_of(&target),
        place: place.into(),
        text: text.into(),
        state: state.map(|(text, icon)| (text.into(), icon)),
        file: fact.map(Into::into),
        home: BreakpointHome::Kept {
            file,
            at,
            kept,
            document,
        },
        row,
        target,
    }
}

/// Blocking: the rows of `sources` and `closed`, with the file facts and the kept breakpoints'
/// lines read from the file system.
fn make_rows(
    lang: UiLanguage,
    root: Option<&Path>,
    sources: Vec<Source>,
    closed: Vec<Closed>,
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
                home: BreakpointHome::Set {
                    document: source.document,
                    entry: row.entry,
                },
                row: row.row,
                target: row.target.clone(),
                mark: mark_of(&row.target),
                place: place.into(),
                text: text.into(),
                state: state.map(|(text, icon)| (text.into(), icon)),
                file: file.clone().map(Into::into),
            });
        }
        if let Some(path) = &source.file {
            for (at, kept) in source.lost.into_iter().enumerate() {
                let held = (path.clone(), at, kept, Some(source.document));
                made.push(kept_row(lang, &source.name, held, None, file.clone()));
            }
        }
    }
    for kept in closed {
        let file = file_fact(lang, &kept.file, root);
        // A file that cannot be read holds none of its kept breakpoints; the file's fact says
        // why (not on disk, or the system's words).
        let lines = Documents::kept_lines(&kept.file, &kept.kept)
            .unwrap_or_else(|_| vec![None; kept.kept.len()]);
        let mut ordered: Vec<(usize, Option<usize>)> = lines.into_iter().enumerate().collect();
        ordered.sort_by_key(|(at, row)| (row.is_none(), *row, *at));
        for (at, row) in ordered {
            let held = (kept.file.clone(), at, kept.kept[at].clone(), None);
            made.push(kept_row(lang, &kept.name, held, row, file.clone()));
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

/// The label of [켜기] / [끄기] for the selected row: [켜기] when it is off.
fn toggle_label(row: Option<&BreakpointListRow>) -> UiPhrase {
    if row.is_some_and(BreakpointListRow::off) {
        UiPhrase::new("Enable", "켜기")
    } else {
        UiPhrase::new("Disable", "끄기")
    }
}

impl Render for BreakpointList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.language;
        let style = self.appearance.read(cx).snapshot();
        let count = self.rows.borrow().len();
        let selected = self.selected_row(cx);
        let buttons = [
            (
                BreakpointAction::GoTo,
                "breakpoints-go-to",
                UiPhrase::new("Go to line", "줄로 가기"),
            ),
            (
                BreakpointAction::Toggle,
                "breakpoints-toggle",
                toggle_label(selected.as_ref()),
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
