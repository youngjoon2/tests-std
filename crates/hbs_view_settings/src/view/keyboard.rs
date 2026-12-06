//! The category 키보드 of the settings window: the key editor and its recording window (contract
//! change KEY-C, `hbs_view_settings.md` KEY-C 2; `ux.md` 11 「키보드 범주」; ADR 0064, ADR 0065;
//! package KEY-G2).
//!
//! A child module of `view`, so it reads the view's private fields. The rows and the filtered
//! order are built on the background executor when an input or a filter changes (`keys`); the
//! render draws what is prepared (PF-1). The view writes nothing: a change goes to the assembly
//! as [`SettingsViewEvent::KeysWrite`], which calls the key file's model.
//!
//! The recording window and the question of [모두 기본값으로] are in this window's dialog layer,
//! inside the root that carries `HbsSettings`, so the focus path holds the settings context and
//! the locked binding of `Settings` acts there. While the recording window is up (and while the
//! search field takes keys for [키로 찾기]) a keystroke interceptor (`App::intercept_keystrokes`,
//! the Apache-2.0 gpui of ../../NOTICE.md) stops every keystroke before the app's bindings and
//! gives it to the recording, except the locked keystroke `ctrl-shift-f12`: that one goes on to
//! the locked binding and is never recorded (ADR 0065 결정 1; ACC-7.20 (마)).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, SharedString,
    Subscription, Task, Window, div, prelude::*, px,
};
use hbs_keymap::{KeySequence, LOCKED_KEYS};
use hbs_ui::list::{ListSelection, VirtualList};
use hbs_ui::modal::{Modal, ModalChosen, ModalSpec};
use hbs_ui::theme::Token;
use hbs_ui::{Button, ButtonKind, UiAppearance, UiLanguage, UiPhrase, UiStyle, focus_handle};
use hbs_workspace::{KeymapFile, Stored};

use super::{SettingsView, SettingsViewEvent, status};
use crate::frame::{
    BannerButton, KeyBannerFrame, KeyBannerKind, KeyButton, KeyButtonFrame, KeyEditorFrame,
    RecorderFocus, RecorderFrame,
};
use crate::items::SettingsCategory;
use crate::keys::{
    CommandUse, KEY_COMMANDS, KeyCommand, KeyEditorInput, KeyFilter, KeyRow, KeyRows, NO_KEY_LEFT,
    RecordTarget, Verdict, Words, command_use, filtered, in_language, key_error_why,
    key_file_problem_in, key_rows, key_write_failed_in, leaves_no_key, row_still_there,
    stroke_text, verdict, whole_row_words, write_error_in,
};
use crate::text::{SETTINGS_RELOAD, no_folder_text_in, unavailable_in};

/// The Tab places of the key editor, after those of the other categories (49.3 item 4) [ours]:
/// the buttons in the order of [`KEY_BUTTONS`], the list, the banner's button.
const TAB_KEYS: isize = 200;
/// The recording window's three places (the window is modal: the interceptor moves the focus
/// among them).
const TAB_RECORDER: isize = 300;

/// The words of the editor's buttons (`ux.md` 11's Korean; the English [ours]).
fn button_words(button: KeyButton) -> UiPhrase {
    match button {
        KeyButton::Row(KeyCommand::Change) => UiPhrase::new("Change key", "키 바꾸기"),
        KeyButton::Row(KeyCommand::Add) => UiPhrase::new("Add key", "키 더하기"),
        KeyButton::Row(KeyCommand::Remove) => UiPhrase::new("Remove key", "키 없애기"),
        KeyButton::Row(KeyCommand::Reset) => UiPhrase::new("Reset", "기본값으로"),
        KeyButton::ResetAll => UiPhrase::new("Reset all", "모두 기본값으로"),
        KeyButton::OpenFile => UiPhrase::new("Open key file", "키 파일 열기"),
        KeyButton::SearchByKeys => UiPhrase::new("Search by key", "키로 찾기"),
        KeyButton::ConflictsOnly => UiPhrase::new("Conflicts only", "충돌만"),
    }
}

/// The buttons in their order (`KeyEditorFrame::buttons`).
const KEY_BUTTONS: [KeyButton; 8] = [
    KeyButton::Row(KEY_COMMANDS[0]),
    KeyButton::Row(KEY_COMMANDS[1]),
    KeyButton::Row(KEY_COMMANDS[2]),
    KeyButton::Row(KEY_COMMANDS[3]),
    KeyButton::ResetAll,
    KeyButton::OpenFile,
    KeyButton::SearchByKeys,
    KeyButton::ConflictsOnly,
];

/// The column heads of the list (`ux.md` 11 「행」's columns) [ours for the English].
const COLUMNS: [UiPhrase; 5] = [
    UiPhrase::new("Action", "동작"),
    UiPhrase::new("Key", "키"),
    UiPhrase::new("Context", "문맥"),
    UiPhrase::new("Source", "출처"),
    UiPhrase::new("State", "상태"),
];
/// The share of the row's width of each column [ours].
const COLUMN_SHARES: [f32; 5] = [0.3, 0.18, 0.12, 0.1, 0.3];

/// The recording window's words [ours; `받기`, `그래도 묶기` are `ux.md` 11's].
const RECORD_TITLE: UiPhrase = UiPhrase::new("Record keys", "키 녹화");
const RECORD_HINT: UiPhrase = UiPhrase::new("Press the keys", "키를 누르세요");
const ACCEPT: UiPhrase = UiPhrase::new("Accept", "받기");
const ACCEPT_ANYWAY: UiPhrase = UiPhrase::new("Bind anyway", "그래도 묶기");
const CANCEL: UiPhrase = UiPhrase::new("Cancel", "취소");

/// What the list's renderer reads: the rows, the filtered order, the language.
#[derive(Clone)]
struct ListSource {
    rows: Arc<[KeyRow]>,
    visible: Arc<[usize]>,
    language: UiLanguage,
}

/// The recording window (`ux.md` 11 「녹화」).
struct Recorder {
    target: RecordTarget,
    title: Words,
    /// The keystrokes recorded, as key texts (`keys::stroke_text`); two at most.
    strokes: Vec<String>,
    /// The last key pressed was the locked one: it ran the safety action and was not recorded.
    locked: bool,
    /// A third key was pressed and not taken.
    too_many: bool,
    verdict: Verdict,
    field: FocusHandle,
    accept: FocusHandle,
    cancel: FocusHandle,
    /// Where the focus was before the window opened; it goes back there.
    before: Option<FocusHandle>,
}

impl Recorder {
    fn focus(&self, window: &Window) -> RecorderFocus {
        if self.accept.is_focused(window) {
            RecorderFocus::Accept
        } else if self.cancel.is_focused(window) {
            RecorderFocus::Cancel
        } else {
            RecorderFocus::Field
        }
    }

    fn handle(&self, place: RecorderFocus) -> &FocusHandle {
        match place {
            RecorderFocus::Field => &self.field,
            RecorderFocus::Accept => &self.accept,
            RecorderFocus::Cancel => &self.cancel,
        }
    }
}

/// The key editor's state in the view.
pub(super) struct KeyEditor {
    input: Option<KeyEditorInput>,
    rows: KeyRows,
    visible: Arc<[usize]>,
    /// The selected row, a place in `visible`.
    selection: Option<usize>,
    /// [키로 찾기] is on.
    by_keys: bool,
    /// The keys pressed while [키로 찾기] is on, as key texts.
    typed: Vec<String>,
    conflicts_only: bool,
    list: Entity<VirtualList>,
    source: Rc<RefCell<ListSource>>,
    buttons: Vec<(KeyButton, FocusHandle)>,
    reload: FocusHandle,
    recorder: Option<Recorder>,
    question: Option<(Entity<Modal>, Subscription)>,
    /// The build or filter that runs; a newer one replaces it (dropping a task cancels it).
    build: Option<Task<()>>,
    /// Why the last change asked for was not written at once (judgment J159 F2, F5): the key
    /// file's model refused it, or its row changed when the file was read again. A banner until
    /// the next change is asked for.
    notice: Option<Words>,
    /// The running task builds the rows from a new input: a filter asked meanwhile builds them
    /// too, or the new input would be lost with the task it replaces.
    building: bool,
}

impl KeyEditor {
    pub(super) fn new(
        appearance: &Entity<UiAppearance>,
        cx: &mut Context<SettingsView>,
    ) -> KeyEditor {
        let source = Rc::new(RefCell::new(ListSource {
            rows: Arc::from([]),
            visible: Arc::from([]),
            language: appearance.read(cx).snapshot().language,
        }));
        let list = {
            let source = Rc::clone(&source);
            let row_appearance = appearance.clone();
            let appearance = appearance.clone();
            cx.new(|cx| {
                let mut list = VirtualList::new(
                    0,
                    SharedString::default(),
                    appearance,
                    TAB_KEYS + KEY_BUTTONS.len() as isize,
                    move |index, style, _, _| {
                        let source = source.borrow();
                        let Some(row) = source
                            .visible
                            .get(index)
                            .and_then(|at| source.rows.get(*at))
                        else {
                            // The list's count is set with its source; no such row is asked.
                            return div().into_any_element();
                        };
                        row_element(index, row, source.language, style, &row_appearance)
                    },
                    cx,
                );
                list.set_scrollbar(true, cx);
                list
            })
        };
        let buttons = KEY_BUTTONS
            .iter()
            .enumerate()
            .map(|(n, button)| (*button, focus_handle(TAB_KEYS + n as isize, cx)))
            .collect();
        KeyEditor {
            input: None,
            rows: KeyRows {
                rows: Arc::from([]),
                block: None,
            },
            visible: Arc::from([]),
            selection: None,
            by_keys: false,
            typed: Vec::new(),
            conflicts_only: false,
            list,
            source,
            buttons,
            reload: focus_handle(TAB_KEYS + KEY_BUTTONS.len() as isize + 1, cx),
            recorder: None,
            question: None,
            build: None,
            building: false,
            notice: None,
        }
    }

    /// The subscription to the list's selection.
    pub(super) fn watch(
        &self,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
    ) -> Subscription {
        cx.subscribe_in(
            &self.list,
            window,
            |view: &mut SettingsView, _, selection: &ListSelection, window, cx| {
                view.keys.selection = Some(selection.index);
                view.prepare(window, cx);
            },
        )
    }

    fn focus(&self, button: KeyButton) -> Option<&FocusHandle> {
        self.buttons
            .iter()
            .find(|(listed, _)| *listed == button)
            .map(|(_, focus)| focus)
    }

    fn filter(&self, query: &SharedString) -> KeyFilter {
        KeyFilter {
            query: if self.by_keys {
                SharedString::default()
            } else {
                query.clone()
            },
            keys: if self.by_keys {
                KeySequence::parse(&self.typed.join(" ")).ok()
            } else {
                None
            },
            conflicts_only: self.conflicts_only,
        }
    }

    fn selected(&self) -> Option<&KeyRow> {
        self.selection
            .and_then(|place| self.visible.get(place))
            .and_then(|at| self.rows.rows.get(*at))
    }

    /// Whether the window takes keystrokes itself now: the recording window is up.
    pub(super) fn modal(&self) -> bool {
        self.recorder.is_some() || self.question.is_some()
    }
}

/// One row of the list: the five columns, each clipped to its share [ours].
fn row_element(
    index: usize,
    row: &KeyRow,
    language: UiLanguage,
    style: UiStyle,
    appearance: &Entity<UiAppearance>,
) -> AnyElement {
    let metrics = style.metrics;
    let muted = style.theme.color(Token::TextMuted);
    let cell = |share: f32, text: SharedString, muted_text: bool| {
        div()
            .w(gpui::relative(share))
            .flex_shrink_0()
            .overflow_hidden()
            .pr(px(metrics.space()))
            .when(muted_text, |cell| cell.text_color(muted))
            .child(hbs_ui::painted_text(text))
    };
    let source: SharedString = row
        .source
        .map(|source| crate::keys::source_word(source).text(language).into())
        .unwrap_or_default();
    let states = match row.states.first() {
        Some(state) => {
            let text = in_language(&state.text, language).clone();
            let more = row.states.len() - 1;
            let text: SharedString = if more > 0 {
                format!("{text} (+{more})").into()
            } else {
                text
            };
            status(("settings-key-state", index), &text, state.icon, appearance)
        }
        None => div().into_any_element(),
    };
    div()
        .debug_selector(move || format!("settings-key-row-{index}"))
        .flex()
        .w_full()
        .items_center()
        .child(cell(
            COLUMN_SHARES[0],
            in_language(&row.title, language).clone(),
            false,
        ))
        .child(cell(COLUMN_SHARES[1], row.keys_text.clone(), false))
        .child(cell(COLUMN_SHARES[2], row.context_text.clone(), true))
        .child(cell(COLUMN_SHARES[3], source, true))
        .child(
            div()
                .w(gpui::relative(COLUMN_SHARES[4]))
                .overflow_hidden()
                .child(states),
        )
        .into_any_element()
}

/// The key text of a gpui keystroke (`keys::stroke_text`).
fn text_of(stroke: &gpui::Keystroke) -> String {
    let m = stroke.modifiers;
    stroke_text(
        m.control,
        m.shift,
        m.alt,
        m.platform,
        m.function,
        &stroke.key,
    )
}

/// Whether a keystroke is a modifier key pressed alone (gpui reports it on release).
fn modifier_alone(stroke: &gpui::Keystroke) -> bool {
    matches!(
        stroke.key.as_str(),
        "shift" | "control" | "alt" | "platform" | "function"
    )
}

/// The key text of a keystroke with no modifier but `shift` (`tab`, `shift-tab`, `enter`, …),
/// `None` with another.
fn plain(stroke: &gpui::Keystroke) -> Option<String> {
    let m = stroke.modifiers;
    (!m.control && !m.alt && !m.platform && !m.function).then(|| text_of(stroke))
}

impl SettingsView {
    /// What the assembly gives the key editor (`hbs_view_settings.md` KEY-C 2): the registered
    /// table, the catalog, the titles, the key file's snapshot and the last refusal. The rows are
    /// built on the background executor; an open recording window is judged again against it.
    pub fn set_keys(&mut self, input: KeyEditorInput, window: &mut Window, cx: &mut Context<Self>) {
        // A recording of a user row whose row the file no longer holds as it was (read again,
        // judgment J159 F2) is closed: its keys would go to another row.
        let gone = self
            .keys
            .recorder
            .as_ref()
            .is_some_and(|recorder| match &recorder.target {
                RecordTarget::User { row, .. } => !input
                    .file
                    .user
                    .as_deref()
                    .is_some_and(|user| user.rows.iter().any(|r| row.matches(r))),
                RecordTarget::Add { .. } | RecordTarget::Default { .. } => false,
            });
        self.keys.input = Some(input);
        if gone {
            self.keys.notice = Some(row_changed());
            self.close_recorder(window, cx);
        }
        self.rebuild_keys(window, cx);
        self.judge_recording();
        self.prepare(window, cx);
    }

    /// The key file's model refused at once the change the editor asked for: `words` (`저장하지
    /// 못함: {원인}`, both languages) stay in a banner of the editor until the next change is
    /// asked for (judgment J159 F5).
    pub fn key_write_refused(&mut self, words: Words, window: &mut Window, cx: &mut Context<Self>) {
        self.keys.notice = Some(words);
        self.prepare(window, cx);
    }

    /// Asks the assembly for `edits`; a notice of the change before ends.
    fn ask_write(&mut self, edits: Vec<hbs_workspace::KeymapEdit>, cx: &mut Context<Self>) {
        self.keys.notice = None;
        cx.emit(SettingsViewEvent::KeysWrite(edits));
    }

    /// Shows the category 키보드 (the command `키: 키 편집기 열기`, `Ctrl+K Ctrl+S`, the Help key
    /// list's button): it is chosen and the search field takes the focus.
    pub fn show_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.category != SettingsCategory::Keyboard {
            self.choose(SettingsCategory::Keyboard, window, cx);
        }
        self.focus_search(window, cx);
    }

    /// The press of a button of the key editor, as a click or `Enter` on it does.
    pub fn press_key_button(
        &mut self,
        button: KeyButton,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match button {
            KeyButton::Row(command) => self.row_command(command, window, cx),
            KeyButton::ResetAll => self.ask_reset_all(window, cx),
            KeyButton::OpenFile => cx.emit(SettingsViewEvent::KeyFileOpenRequested),
            KeyButton::SearchByKeys => {
                self.keys.by_keys = !self.keys.by_keys;
                self.keys.typed.clear();
                self.clear_search(window, cx);
                self.refilter_keys(window, cx);
                self.focus_search(window, cx);
            }
            KeyButton::ConflictsOnly => {
                self.keys.conflicts_only = !self.keys.conflicts_only;
                self.refilter_keys(window, cx);
            }
        }
    }

    /// Selects the row at `place` of the list (a place among the rows the filters keep) and
    /// gives the list the focus, as a click on the row does.
    pub fn select_key_row(&mut self, place: usize, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self
            .keys
            .list
            .update(cx, |list, cx| list.select(place, cx))
            .is_ok();
        if selected {
            self.keys.selection = Some(place);
            let list = self.keys.list.read(cx).focus_handle(cx);
            window.focus(&list, cx);
        }
        self.prepare(window, cx);
    }

    /// Empties the search field; a composition in it refuses, and the field keeps its text.
    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .search
            .update(cx, |field, cx| field.set_value("", window, cx))
            .is_ok()
        {
            self.query = SharedString::default();
        }
    }

    /// The rows are built again from the input, then filtered, on the background executor.
    fn rebuild_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.keys.input.clone() else {
            return;
        };
        let filter = self.keys.filter(&self.query);
        let building = cx.background_spawn(async move {
            let rows = key_rows(&input);
            let visible: Arc<[usize]> = filtered(&rows.rows, &filter).into();
            (rows, visible)
        });
        self.keys.building = true;
        self.keys.build = Some(cx.spawn_in(window, async move |this, cx| {
            let (rows, visible) = building.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.keys.building = false;
                view.place_keys(rows, visible, window, cx)
            });
        }));
    }

    /// The filters changed: the rows are filtered again on the background executor.
    pub(super) fn refilter_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.keys.input.is_none() {
            self.prepare(window, cx);
            return;
        }
        if self.keys.building {
            self.rebuild_keys(window, cx);
            self.prepare(window, cx);
            return;
        }
        let rows = self.keys.rows.clone();
        let filter = self.keys.filter(&self.query);
        let filtering = cx.background_spawn(async move {
            let visible: Arc<[usize]> = filtered(&rows.rows, &filter).into();
            (rows, visible)
        });
        self.keys.build = Some(cx.spawn_in(window, async move |this, cx| {
            let (rows, visible) = filtering.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.place_keys(rows, visible, window, cx)
            });
        }));
        self.prepare(window, cx);
    }

    /// Places built rows: the list shows them, and the selection follows its row when it is
    /// still listed.
    fn place_keys(
        &mut self,
        rows: KeyRows,
        visible: Arc<[usize]>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.keys.selected().cloned();
        self.keys.rows = rows;
        self.keys.visible = visible;
        let language = self.appearance.read(cx).snapshot().language;
        *self.keys.source.borrow_mut() = ListSource {
            rows: Arc::clone(&self.keys.rows.rows),
            visible: Arc::clone(&self.keys.visible),
            language,
        };
        let again = selected.and_then(|row| {
            self.keys.visible.iter().position(|at| {
                self.keys.rows.rows.get(*at).is_some_and(|listed| {
                    listed.action == row.action
                        && listed.keys == row.keys
                        && listed.context == row.context
                        && listed.kind == row.kind
                })
            })
        });
        let count = self.keys.visible.len();
        self.keys.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
            if let Some(place) = again {
                let _ = list.select(place, cx);
            }
        });
        self.keys.selection = again;
        self.prepare(window, cx);
    }

    /// The language of the window changed: the list's rows are drawn in it.
    pub(super) fn keys_language(&mut self, language: UiLanguage) {
        self.keys.source.borrow_mut().language = language;
    }

    /// A command of the selected row (`ux.md` 11 「행의 동작」): a change or an addition opens
    /// the recording window; a removal or a reset is written; a command that cannot run does
    /// nothing (its button says why).
    fn row_command(&mut self, command: KeyCommand, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(input), Some(row)) = (self.keys.input.clone(), self.keys.selected().cloned())
        else {
            return;
        };
        // The list may still show rows of the file before a read (they are built on the
        // background executor): a row the file no longer holds as it was is not written.
        if !row_still_there(&input, &row) {
            self.keys.notice = Some(row_changed());
            self.prepare(window, cx);
            return;
        }
        match command_use(&input, &self.keys.rows, &row, command) {
            CommandUse::Off(_) => {}
            CommandUse::Write(edits) => self.ask_write(edits, cx),
            CommandUse::Record(target) => self.open_recorder(target, row.title, window, cx),
        }
    }

    fn open_recorder(
        &mut self,
        target: RecordTarget,
        title: Words,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = &self.keys.input else {
            return;
        };
        let field = focus_handle(TAB_RECORDER, cx);
        let verdict = verdict(input, &target, &[]);
        let recorder = Recorder {
            target,
            title,
            strokes: Vec::new(),
            locked: false,
            too_many: false,
            verdict,
            accept: focus_handle(TAB_RECORDER + 1, cx),
            cancel: focus_handle(TAB_RECORDER + 2, cx),
            before: window.focused(cx),
            field,
        };
        window.focus(&recorder.field, cx);
        self.keys.recorder = Some(recorder);
        self.prepare(window, cx);
    }

    /// The recording is judged again against the present input.
    fn judge_recording(&mut self) {
        let Some(input) = &self.keys.input else {
            return;
        };
        if let Some(recorder) = &mut self.keys.recorder {
            recorder.verdict = verdict(input, &recorder.target, &recorder.strokes);
        }
    }

    /// Closes the recording window; the focus goes back where it was.
    fn close_recorder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(recorder) = self.keys.recorder.take()
            && let Some(before) = recorder.before
        {
            window.focus(&before, cx);
        }
        self.prepare(window, cx);
    }

    /// [받기] / [그래도 묶기]: the keys are written for the target, when they can be.
    fn accept_recording(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(recorder) = &self.keys.recorder else {
            return;
        };
        if recorder.verdict.refused.is_some() || recorder.locked {
            return;
        }
        let Some(keys) = recorder.verdict.keys.clone() else {
            return;
        };
        let edits = recorder.target.edits(keys);
        self.close_recorder(window, cx);
        self.ask_write(edits, cx);
    }

    /// A keystroke reached the settings window while the window takes keys itself (the
    /// recording window, or the search field with [키로 찾기]); `true` stops it before every
    /// binding. The locked keystroke is never stopped and never recorded: it goes on to the
    /// locked binding (ADR 0065 결정 1).
    pub(super) fn intercepted(
        &mut self,
        stroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let locked = text_of(stroke) == LOCKED_KEYS;
        if self.keys.recorder.is_some() {
            return self.record_key(stroke, locked, window, cx);
        }
        let searching = self.keys.by_keys
            && self.category == SettingsCategory::Keyboard
            && self.keys.question.is_none()
            && self.search.read(cx).focus_handle(cx).is_focused(window);
        if !searching || locked || modifier_alone(stroke) {
            return false;
        }
        match plain(stroke).as_deref() {
            // Focus moves and the window closes as elsewhere in the field.
            Some("tab" | "shift-tab" | "escape") => return false,
            Some("backspace") => {
                self.keys.typed.pop();
            }
            _ => {
                if self.keys.typed.len() >= hbs_keymap::KEY_SEQUENCE_MAX {
                    self.keys.typed.clear();
                }
                self.keys.typed.push(text_of(stroke));
            }
        }
        self.refilter_keys(window, cx);
        true
    }

    /// A keystroke in the recording window (`ux.md` 11 「녹화」): `Escape` cancels, and in the
    /// field `Enter` accepts, `Backspace` removes the last key, `Tab` goes to the buttons, any
    /// other key is recorded (two at most); on a button `Enter` or `Space` presses it and `Tab`
    /// moves on. Every keystroke but the locked one is stopped.
    fn record_key(
        &mut self,
        stroke: &gpui::Keystroke,
        locked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(recorder) = &mut self.keys.recorder else {
            return false;
        };
        if locked {
            // Not recorded: the field says `잠긴 키`, and the safety action runs once.
            recorder.strokes.clear();
            recorder.locked = true;
            recorder.too_many = false;
            self.judge_recording();
            self.prepare(window, cx);
            return false;
        }
        if modifier_alone(stroke) {
            return true;
        }
        let place = recorder.focus(window);
        let order = [
            RecorderFocus::Field,
            RecorderFocus::Accept,
            RecorderFocus::Cancel,
        ];
        let at = order.iter().position(|p| *p == place).unwrap_or(0);
        match (place, plain(stroke).as_deref()) {
            (_, Some("escape")) => {
                self.close_recorder(window, cx);
                return true;
            }
            (_, Some("tab")) => {
                let next = recorder.handle(order[(at + 1) % 3]).clone();
                window.focus(&next, cx);
            }
            (_, Some("shift-tab")) => {
                let next = recorder.handle(order[(at + 2) % 3]).clone();
                window.focus(&next, cx);
            }
            (RecorderFocus::Field, Some("enter"))
            | (RecorderFocus::Accept, Some("enter" | "space")) => {
                self.accept_recording(window, cx);
                return true;
            }
            (RecorderFocus::Cancel, Some("enter" | "space")) => {
                self.close_recorder(window, cx);
                return true;
            }
            (RecorderFocus::Field, Some("backspace")) => {
                recorder.strokes.pop();
                recorder.locked = false;
                recorder.too_many = false;
            }
            (RecorderFocus::Field, _) => {
                recorder.locked = false;
                if recorder.strokes.len() >= hbs_keymap::KEY_SEQUENCE_MAX {
                    recorder.too_many = true;
                } else {
                    recorder.too_many = false;
                    recorder.strokes.push(text_of(stroke));
                }
            }
            // A button takes nothing else.
            _ => {}
        }
        self.judge_recording();
        self.prepare(window, cx);
        true
    }

    /// [모두 기본값으로]: the question (the kit's modal box, its default answer `취소`), in this
    /// window's dialog layer; its first answer writes the removal of every row.
    fn ask_reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.keys.question.is_some() || self.reset_all_off().is_some() {
            return;
        }
        let spec = ModalSpec::bilingual(
            [
                "Reset all keys".into(),
                "모든 키를 기본값으로".into(),
            ],
            [
                "Every [[bind]] and [[unbind]] row of the key file is removed. Its version, comments and other entries stay.".into(),
                "키 파일의 모든 [[bind]]·[[unbind]] 행을 지웁니다. 판, 주석, 다른 항목은 그대로입니다.".into(),
            ],
            None,
            vec![
                ["Reset all".into(), "모두 기본값으로".into()],
                ["Cancel".into(), "취소".into()],
            ],
            1,
            1,
        );
        let Ok(spec) = spec else {
            return;
        };
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        let answered = cx.subscribe_in(
            &modal,
            window,
            |view, _, chosen: &ModalChosen, window, cx| {
                let reset = chosen.index == 0;
                view.close_question(window, cx);
                if reset {
                    view.ask_write(vec![hbs_workspace::KeymapEdit::ResetAll], cx);
                }
            },
        );
        let focus = modal.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.keys.question = Some((modal, answered));
        self.prepare(window, cx);
    }

    fn close_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.keys.question.take().is_some()
            && let Some(focus) = self.keys.focus(KeyButton::ResetAll).cloned()
        {
            window.focus(&focus, cx);
        }
        self.prepare(window, cx);
    }

    /// `escape` or `ctrl-w` while a dialog of the key editor is up: it closes, the window stays
    /// (`true`); `false` when none is up.
    pub(super) fn close_key_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.keys.recorder.is_some() {
            self.close_recorder(window, cx);
            true
        } else if self.keys.question.is_some() {
            self.close_question(window, cx);
            true
        } else {
            false
        }
    }

    /// The keys of the editor's area (`ux.md` 11): `Alt+C` turns [충돌만] on and off, `Enter`
    /// on a row is [키 바꾸기] [ours: component keys of the editor, not bindings].
    pub(super) fn key_editor_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.category != SettingsCategory::Keyboard || self.keys.modal() {
            return;
        }
        let stroke = text_of(&event.keystroke);
        if stroke == "alt-c" {
            self.press_key_button(KeyButton::ConflictsOnly, window, cx);
            cx.stop_propagation();
        } else if stroke == "enter" && self.keys.list.read(cx).focus_handle(cx).is_focused(window) {
            self.row_command(KeyCommand::Change, window, cx);
            cx.stop_propagation();
        }
    }

    /// Why [모두 기본값으로] is off, `None` when it is on: it does not need the rows to map to
    /// the table, so it can clear a file whose table was refused.
    fn reset_all_off(&self) -> Option<Words> {
        let input = self.keys.input.as_ref()?;
        let both = |reason: UiPhrase| -> Words {
            [UiLanguage::English, UiLanguage::Korean]
                .map(|lang| unavailable_in(lang, reason.text(lang)).into())
        };
        match (&self.keys.rows.block, &input.file.file) {
            (Some(_), KeymapFile::Read | KeymapFile::Missing)
                if input.file.stored != Stored::Writing && !input.file.changed_on_disk => {}
            (Some(block), _) => return Some(block.clone()),
            (None, _) => {}
        }
        let rows = input
            .file
            .user
            .as_deref()
            .is_some_and(|user| !user.rows.is_empty());
        (!rows).then(|| both(UiPhrase::new("already the default", "기본값임")))
    }

    /// Prepares the key editor's frame (49.3 item 5): banners, buttons with why each is off, the
    /// lines, the recording window and its judgment.
    pub(super) fn prepare_keys(&self, language: UiLanguage, window: &Window) -> KeyEditorFrame {
        let text = |words: &Words| in_language(words, language).clone();
        let mut banners = Vec::new();
        let mut buttons = Vec::new();
        let mut lines = Vec::new();
        if let Some(input) = &self.keys.input {
            let file = &input.file;
            match &file.file {
                KeymapFile::NotRead => banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::NotRead,
                    text: language.label("Searching", "찾는 중").into(),
                    button: None,
                }),
                KeymapFile::NoFolder(error) => banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::FileNotUsable,
                    text: unavailable_in(language, &no_folder_text_in(language, error)).into(),
                    button: None,
                }),
                other => {
                    if let Some(problem) = key_file_problem_in(language, other) {
                        banners.push(KeyBannerFrame {
                            kind: KeyBannerKind::FileNotUsable,
                            text: problem.into(),
                            button: None,
                        });
                    }
                }
            }
            if file.changed_on_disk {
                banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::ChangedOnDisk,
                    text: language
                        .label("The key file changed on disk", "디스크의 키 파일이 바뀜")
                        .into(),
                    button: Some(BannerButton::Reload),
                });
            }
            if let Some(refusal) = &input.refusal {
                let cause = in_language(refusal, language);
                banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::NotApplied,
                    text: hbs_ui::ui_format!(
                        language,
                        "Keys not applied: {cause}",
                        "키를 적용하지 못함: {cause}"
                    )
                    .into(),
                    button: None,
                });
            }
            match &file.stored {
                Stored::Yes => {}
                Stored::Writing => banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::Writing,
                    text: language.label("Saving", "저장 중").into(),
                    button: None,
                }),
                // The changed-on-disk banner says it already.
                Stored::No(hbs_workspace::WriteRefusal::ChangedOnDisk) if file.changed_on_disk => {}
                Stored::No(refusal) => banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::NotStored,
                    text: key_write_failed_in(language, refusal, input.write_failure.as_ref())
                        .into(),
                    button: None,
                }),
            }
            let selected = self.keys.selected();
            for button in KEY_BUTTONS {
                let disabled = match button {
                    KeyButton::Row(command) => match selected {
                        None => Some(
                            unavailable_in(
                                language,
                                language.label("no row selected", "고른 행 없음"),
                            )
                            .into(),
                        ),
                        Some(row) => match command_use(input, &self.keys.rows, row, command) {
                            CommandUse::Off(why) => Some(text(&why)),
                            CommandUse::Write(_) | CommandUse::Record(_) => None,
                        },
                    },
                    KeyButton::ResetAll => self.reset_all_off().map(|why| text(&why)),
                    KeyButton::OpenFile => match &file.file {
                        KeymapFile::NotRead => Some(
                            unavailable_in(language, language.label("Searching", "찾는 중")).into(),
                        ),
                        KeymapFile::Missing => Some(
                            unavailable_in(language, language.label("no key file", "키 파일 없음"))
                                .into(),
                        ),
                        KeymapFile::NoFolder(error) => Some(
                            unavailable_in(language, &no_folder_text_in(language, error)).into(),
                        ),
                        _ => None,
                    },
                    KeyButton::SearchByKeys | KeyButton::ConflictsOnly => None,
                };
                buttons.push(KeyButtonFrame { button, disabled });
            }
            if let Some(row) = selected
                && matches!(
                    command_use(input, &self.keys.rows, row, KeyCommand::Remove),
                    CommandUse::Write(_)
                )
                && leaves_no_key(input, row)
            {
                lines.push(NO_KEY_LEFT.text(language).into());
            }
            if let Some(row) = selected
                && matches!(
                    command_use(input, &self.keys.rows, row, KeyCommand::Remove),
                    CommandUse::Write(_)
                )
                && let Some(words) = whole_row_words(input, row)
            {
                lines.push(text(&words));
            }
            if let Some(notice) = &self.keys.notice {
                banners.push(KeyBannerFrame {
                    kind: KeyBannerKind::NotStored,
                    text: text(notice),
                    button: None,
                });
            }
        }
        let recorder = self.keys.recorder.as_ref().map(|recorder| {
            let verdict = &recorder.verdict;
            let mut lines: Vec<SharedString> =
                verdict.lines.iter().map(|line| text(&line.text)).collect();
            if recorder.too_many {
                lines.push(text(&key_error_why(&hbs_keymap::KeyError::TooLong {
                    count: 3,
                })));
            }
            let refused = if recorder.locked {
                Some(text(&crate::keys::reason_words(
                    &hbs_keymap::RowReason::LockedKey,
                )))
            } else {
                verdict.refused.as_ref().map(text)
            };
            let shown: SharedString = if recorder.locked {
                text(&crate::keys::reason_words(
                    &hbs_keymap::RowReason::LockedKey,
                ))
            } else if recorder.strokes.is_empty() {
                SharedString::default()
            } else {
                text(&verdict.shown)
            };
            RecorderFrame {
                action: text(&recorder.title),
                shown,
                accept: if verdict.conflicts.is_empty() {
                    ACCEPT.text(language).into()
                } else {
                    ACCEPT_ANYWAY.text(language).into()
                },
                refused,
                conflicts: verdict.conflicts.iter().map(text).collect(),
                lines,
                focus: recorder.focus(window),
            }
        });
        KeyEditorFrame {
            banners,
            rows: Arc::clone(&self.keys.rows.rows),
            visible: Arc::clone(&self.keys.visible),
            selected: self.keys.selection,
            by_keys: self.keys.by_keys.then(|| {
                KeySequence::parse(&self.keys.typed.join(" "))
                    .map(|keys| hbs_ui::key_label(&keys.canonical()))
                    .unwrap_or_else(|_| self.keys.typed.join(" "))
                    .into()
            }),
            conflicts_only: self.keys.conflicts_only,
            buttons,
            lines,
            recorder,
            question: self.keys.question.is_some(),
            language,
        }
    }

    /// The right column of the category 키보드 (`ux.md` 11): the head's buttons, the banners, the
    /// filters, the row's buttons and lines, the column heads and the list.
    pub(super) fn keys_element(
        &self,
        frame: &KeyEditorFrame,
        style: UiStyle,
        cx: &Context<Self>,
    ) -> AnyElement {
        let metrics = style.metrics;
        let theme = style.theme;
        let language = style.language;
        let button = |button: KeyButton| -> AnyElement {
            let Some(focus) = self.keys.focus(button) else {
                return div().into_any_element();
            };
            let disabled = frame.button(button).and_then(|b| b.disabled.clone());
            let selected = match button {
                KeyButton::SearchByKeys => frame.by_keys.is_some(),
                KeyButton::ConflictsOnly => frame.conflicts_only,
                _ => false,
            };
            let mut widget = Button::new(
                (
                    "settings-key-button",
                    KEY_BUTTONS.iter().position(|b| *b == button).unwrap_or(0),
                ),
                button_words(button).text(language),
                focus,
                self.appearance.clone(),
            )
            .disabled_reason(disabled)
            .on_activate(Self::on_press(cx, move |this, window, cx| {
                this.press_key_button(button, window, cx)
            }));
            if matches!(button, KeyButton::SearchByKeys | KeyButton::ConflictsOnly) {
                widget = widget.kind(ButtonKind::Segment).selected(selected);
            }
            widget.into_any_element()
        };
        let mut column = div()
            .debug_selector(|| "settings-keys".into())
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(metrics.space()))
            .px(metrics.gap(hbs_ui::metrics::Space::Wide))
            .py(metrics.gap(hbs_ui::metrics::Space::Inset))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(metrics.space()))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(metrics.body_size()))
                            .child(hbs_ui::painted_text(language.label("Keyboard", "키보드"))),
                    )
                    .child(button(KeyButton::ResetAll))
                    .child(button(KeyButton::OpenFile)),
            );
        for (index, banner) in frame.banners.iter().enumerate() {
            let mut line = div()
                .flex()
                .items_center()
                .gap(px(metrics.space()))
                .child(status(
                    ("settings-key-banner", index),
                    &banner.text,
                    banner.kind.icon(),
                    &self.appearance,
                ));
            if banner.button == Some(BannerButton::Reload) {
                line = line.child(
                    Button::new(
                        ("settings-key-reload", index),
                        language.label("Reload", SETTINGS_RELOAD),
                        &self.keys.reload,
                        self.appearance.clone(),
                    )
                    .on_activate(Self::on_press(cx, |_, _, cx| {
                        cx.emit(SettingsViewEvent::KeysReloadRequested)
                    })),
                );
            }
            column = column.child(line);
        }
        column = column.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(metrics.space()))
                .child(button(KeyButton::SearchByKeys))
                .child(button(KeyButton::ConflictsOnly))
                .children(frame.by_keys.clone().map(|keys| {
                    div()
                        .text_color(theme.color(Token::TextMuted))
                        .child(hbs_ui::painted_text(keys))
                }))
                .child(div().flex_1())
                .children(KEY_COMMANDS.map(|command| button(KeyButton::Row(command)))),
        );
        for (index, line) in frame.lines.iter().enumerate() {
            column = column.child(status(
                ("settings-key-line", index),
                line,
                hbs_ui::icons::Icon::Info,
                &self.appearance,
            ));
        }
        let mut heads = div()
            .flex()
            .w_full()
            .px(metrics.start_line())
            .text_size(px(metrics.secondary_size()))
            .text_color(theme.color(Token::TextMuted));
        for (head, share) in COLUMNS.iter().zip(COLUMN_SHARES) {
            heads = heads.child(
                div()
                    .w(gpui::relative(share))
                    .flex_shrink_0()
                    .child(hbs_ui::painted_text(head.text(language))),
            );
        }
        column
            .child(heads)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.keys.list.clone()),
            )
            .into_any_element()
    }

    /// The dialog layer of the key editor: the recording window or the question, over the whole
    /// window, inside its root.
    pub(super) fn keys_overlay(
        &self,
        frame: &KeyEditorFrame,
        style: UiStyle,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if let Some((modal, _)) = &self.keys.question {
            return Some(
                hbs_ui::modal::overlay_layer(style, modal.clone(), |_, _, _| {}).into_any_element(),
            );
        }
        let (Some(recorder), Some(shown)) = (&self.keys.recorder, &frame.recorder) else {
            return None;
        };
        let metrics = style.metrics;
        let theme = style.theme;
        let language = style.language;
        let focused = shown.focus == RecorderFocus::Field;
        let field = div()
            .id("settings-key-recorder-field")
            .debug_selector(|| "settings-key-recorder-field".into())
            .track_focus(&recorder.field)
            .w_full()
            .h(px(metrics.button_height()))
            .px(px(metrics.padding()))
            .flex()
            .items_center()
            .border(px(metrics.line()))
            .border_color(theme.color(if focused {
                Token::BorderFocused
            } else {
                Token::Border
            }))
            .bg(theme.color(Token::EditorBackground))
            .child(if shown.shown.is_empty() {
                hbs_ui::painted_text(RECORD_HINT.text(language))
                    .text_color(theme.color(Token::TextMuted))
                    .into_any_element()
            } else {
                hbs_ui::painted_text(shown.shown.clone()).into_any_element()
            });
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .child(hbs_ui::painted_text(shown.action.clone()))
            .child(field);
        if let Some(refused) = &shown.refused {
            body = body.child(status(
                ("settings-key-recorder-refused", 0),
                refused,
                hbs_ui::icons::Icon::Error,
                &self.appearance,
            ));
        }
        for (index, line) in shown.conflicts.iter().enumerate() {
            body = body.child(status(
                ("settings-key-recorder-conflict", index),
                line,
                hbs_ui::icons::Icon::Warning,
                &self.appearance,
            ));
        }
        for (index, line) in shown.lines.iter().enumerate() {
            body = body.child(status(
                ("settings-key-recorder-line", index),
                line,
                hbs_ui::icons::Icon::Info,
                &self.appearance,
            ));
        }
        let answers = div()
            .flex()
            .justify_end()
            .gap(px(metrics.space()))
            .child(
                Button::new(
                    "settings-key-recorder-accept",
                    shown.accept.clone(),
                    &recorder.accept,
                    self.appearance.clone(),
                )
                .kind(ButtonKind::Primary)
                .disabled_reason(shown.refused.clone())
                .on_activate(Self::on_press(cx, |this, window, cx| {
                    this.accept_recording(window, cx)
                })),
            )
            .child(
                Button::new(
                    "settings-key-recorder-cancel",
                    CANCEL.text(language),
                    &recorder.cancel,
                    self.appearance.clone(),
                )
                .on_activate(Self::on_press(cx, |this, window, cx| {
                    this.close_recorder(window, cx)
                })),
            );
        let close = Self::on_press(cx, |this, window, cx| this.close_recorder(window, cx));
        let dialog = div()
            .debug_selector(|| "settings-key-recorder".into())
            .w(px(metrics.rem_pixels(RECORDER_WIDTH_REM)))
            .max_w_full()
            .child(
                hbs_ui::modal::DialogFrame::new(style, RECORD_TITLE.text(language), body, close)
                    .right(answers),
            );
        Some(hbs_ui::modal::overlay_layer(style, dialog, |_, _, _| {}).into_any_element())
    }
}

/// `저장하지 못함: 행이 바뀌어 다시 고르기` (judgment J159 F2).
fn row_changed() -> Words {
    [UiLanguage::English, UiLanguage::Korean].map(|lang| {
        write_error_in(
            lang,
            &hbs_workspace::KeymapWriteError::RowChanged { edit: 0 },
        )
        .into()
    })
}

/// The key recorder dialog's width in rem: a dialog width, not a spacing step.
const RECORDER_WIDTH_REM: f32 = 26.;
