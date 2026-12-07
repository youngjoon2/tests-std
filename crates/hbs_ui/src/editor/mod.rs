//! The document editor widget with its find-and-replace bar (contract 46; `hbs_ui.md` 46.3 to
//! 46.15).
//!
//! The widget is a controlled part without a text model of its own: it takes a read-only
//! [`EditorSource`] and asks an [`EditorHost`] for every change (46.4). It owns the caret, the
//! selection, the scroll position, the composing string and the find bar state.
//!
//! Files: `text` reads the source by rows, caret places and words; `rules` turns the editing
//! rules into byte edits; `layout` is the display text of one row; `element` draws and records
//! the frame; `input` is the input handler on the kit's one input core. Contract 28 (stage 2)
//! adds `decorations`, the owner's token spans and marks over byte ranges; `held`, those
//! decorations with the edits since they were set; `completion`, the menu of completion and
//! quick-fix items at a caret place, drawn by `menu_view`; and `strip`, the line under the
//! text that shows the mark under the caret (`hbs_ui.md` 28). Package FX-AUTH adds
//! `context_menu`, the context menu on that same list (`hbs_ui.md` 28.18).
mod completion;
mod context_menu;
mod decorations;
mod element;
// The indent guides (package UXR-NAV, `ux.md` 4.6).
mod guides;
mod held;
mod input;
mod key_actions;
mod layout;
mod menu_view;
mod rules;
mod strip;
mod text;

use crate::debug_display::{GutterError, GutterMark};
use crate::{
    InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, UiLanguage, UiPhrase,
    focus_handle,
    input_buffer::InputBuffer,
    input_focus::{self, AfterComposition, CompositionInput},
    metrics::CODE_FONT_FAMILY,
    scrollbar::{ScrollAxis, Scrollbar},
    theme::Token,
};
use completion::{Shown, is_trigger};
use element::{Metrics, View};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Keystroke,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, ScrollHandle,
    ScrollStrategy, SharedString, Subscription, TextRun, UniformListScrollHandle, Window, font,
    point, prelude::*, px, size,
};
use held::{Held, Shift};
use layout::RowLayout;
use rules::Plan;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use std::{ops::Range, rc::Rc};

pub use completion::{
    COMPLETION_KEYMAP, EditorMenu, LANGUAGE_KEYMAP, MARK_STALE_LABEL, MENU_ITEMS_MAX,
    MENU_LEFT_OUT, MenuAction, MenuItem, MenuPurpose, mark_more_lines_text,
};
pub use context_menu::{
    CONTEXT_CLIPBOARD_ACTIONS, CONTEXT_COPY, CONTEXT_CUT, CONTEXT_MENU_KEYMAP,
    CONTEXT_NO_CLIPBOARD_TEXT, CONTEXT_NO_SELECTION, CONTEXT_PASTE, CONTEXT_SELECT_ALL,
    ClipboardRefusal, ContextItem,
};
pub use decorations::{
    DECORATION_PENDING_EDITS_MAX, DECORATION_SPANS_MAX, Decorations, MARK_MESSAGE_LINES_MAX, Mark,
    MarkSegment, MarkStyle, TokenKind, TokenSpan,
};
pub use guides::GUIDE_SCAN_ROWS;
pub use key_actions::{
    EDITOR_ACTIONS, EDITOR_KEY_CONTEXTS, EditorActionDecl, EditorDefault, EditorKey,
    RunEditorAction, TOGGLE_COMMENT_CHORD, editor_action_id, editor_default_bindings,
    editor_default_rows, editor_key_binding, set_shown_editor_keys,
};

/// The key context of the text element, set beside [`crate::TEXT_INPUT_CONTEXT`].
pub const EDITOR_CONTEXT: &str = "HbsEditor";
/// The gutter holds at least this many digits (Zed `gutter.min_line_number_digits`, reference
/// 8.9).
pub const EDITOR_GUTTER_MIN_DIGITS: usize = 4;
/// Rows kept between the caret and the upper or lower edge after a keyboard move (Zed
/// `vertical_scroll_margin`, reference 8.10).
pub const EDITOR_SCROLL_MARGIN_ROWS: usize = 3;
/// Space advances kept between the caret and the left or right edge when it is revealed (the
/// value of Zed `horizontal_scroll_margin`, reference 8.10).
pub const EDITOR_HSCROLL_MARGIN_COLUMNS: usize = 5;
/// A tab character reaches the next stop; stops lie every this many space advances (Zed
/// `tab_size`, reference 8.3; `ux.md` 4.6, [출발점]). Not the indent width.
pub const EDITOR_TAB_COLUMNS: usize = 4;
/// The widest indent step [`EditorOptions::new`] accepts (a code limit, `quality-rules.md`
/// ST-3).
pub const EDITOR_INDENT_MAX: u8 = 8;
/// The most match ranges one find answer may hold (ours, `ux.md` 4.4). An owner with more
/// sends the first ones with `complete: false`; the bound keeps the check of an answer
/// bounded.
pub const FIND_MATCHES_MAX: usize = 10_000;

/// Placeholder of the query field.
pub const FIND_QUERY_PLACEHOLDER: UiPhrase = UiPhrase::new("Find", "찾기");
/// Placeholder of the replacement field.
pub const FIND_REPLACEMENT_PLACEHOLDER: UiPhrase = UiPhrase::new("Replace", "바꾸기");
/// Find status while no complete answer for the current query and text has arrived.
pub const FIND_SEARCHING: UiPhrase = UiPhrase::new("Searching", "찾는 중");
/// Find status of a complete answer without a match.
pub const FIND_NO_MATCH: UiPhrase = UiPhrase::new("No matches", "일치 없음");
/// Tooltip of the previous-match button.
pub const FIND_PREVIOUS_TOOLTIP: UiPhrase = UiPhrase::new("Previous match", "이전 일치");
/// Tooltip of the next-match button.
pub const FIND_NEXT_TOOLTIP: UiPhrase = UiPhrase::new("Next match", "다음 일치");
/// Tooltip and label of the case option.
pub const FIND_CASE_TOOLTIP: UiPhrase = UiPhrase::new("Match case", "대소문자 구분");
/// Tooltip of the close button of the bar.
pub const FIND_CLOSE_TOOLTIP: UiPhrase = UiPhrase::new("Close", "닫기");
/// Label of the button that replaces the active match.
pub const REPLACE_BUTTON: UiPhrase = UiPhrase::new("Replace", "바꾸기");
/// Label of the button that replaces every match.
pub const REPLACE_ALL_BUTTON: UiPhrase = UiPhrase::new("Replace all", "모두 바꾸기");
/// Reason of a disabled replace button: the query is empty.
pub const FIND_UNAVAILABLE_NO_QUERY: UiPhrase =
    UiPhrase::new("Unavailable (no search text)", "쓸 수 없음(검색어 없음)");
/// Reason of a disabled replace button: no answer for the current query and text yet.
pub const FIND_UNAVAILABLE_SEARCHING: UiPhrase =
    UiPhrase::new("Unavailable (searching)", "쓸 수 없음(찾는 중)");
/// Reason of a disabled replace button: a complete answer without a match.
pub const FIND_UNAVAILABLE_NO_MATCH: UiPhrase =
    UiPhrase::new("Unavailable (no matches)", "쓸 수 없음(일치 없음)");
/// The words appended to a count that is a lower bound (an answer with `complete: false`).
pub const FIND_LOWER_BOUND_SUFFIX: UiPhrase = UiPhrase::new(" or more", " 이상");
/// The placeholders of the query field and of the replacement field, in that order.
const FIND_PLACEHOLDERS: [UiPhrase; 2] = [FIND_QUERY_PLACEHOLDER, FIND_REPLACEMENT_PLACEHOLDER];

/// The status text of [`FindStatus::Matches`] in `language`: `{active + 1}/{total}`, followed
/// by [`FIND_LOWER_BOUND_SUFFIX`] when the answer was not complete (`ux.md` 4.4).
pub fn find_count_text(
    language: UiLanguage,
    active: usize,
    total: usize,
    complete: bool,
) -> String {
    let count = format!("{}/{}", active + 1, total);
    if complete {
        count
    } else {
        count + FIND_LOWER_BOUND_SUFFIX.text(language)
    }
}

/// One physical line of the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceLine<'a> {
    /// Offset of the first content byte (after a byte order mark on the first line).
    pub start: usize,
    /// The line without its ending and without a byte order mark.
    pub text: &'a str,
    /// `""`, `"\n"` or `"\r\n"`. Only the last line may have `""`.
    pub ending: &'a str,
}

/// A read-only text, as `hbs_text` gives it: physical lines that end with LF or CRLF (a lone
/// carriage return is content), an optional byte order mark at the start of the first line,
/// no line for an empty text and no empty last line after a final line ending.
pub trait EditorSource {
    /// Bytes of the whole text, byte order mark included.
    fn len(&self) -> usize;
    /// Whether the text has no byte. Provided from [`EditorSource::len`].
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Physical lines; an empty text has none.
    fn line_count(&self) -> usize;
    /// The line `index` (0-based); `None` at and above [`EditorSource::line_count`].
    fn line(&self, index: usize) -> Option<SourceLine<'_>>;
    /// The index of the line whose content, ending or byte order mark holds `offset`. For
    /// `offset == len()` it is the last line when that line has no ending, else
    /// `line_count()` (the end row). `None` above `len()`. Must not scan the text.
    fn line_at(&self, offset: usize) -> Option<usize>;
}

/// A selection in byte offsets of the source. `head` is the caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    /// An empty selection at `at`.
    pub fn caret(at: usize) -> Selection {
        Selection {
            anchor: at,
            head: at,
        }
    }
    /// The selected bytes, start before end, whichever end the caret is at.
    pub fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
    /// Whether anchor and caret are at the same offset.
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// One byte replacement in the source the widget holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub text: SharedString,
}

/// What made a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Typing,
    Composition,
    Delete,
    LineBreak,
    Paste,
    Cut,
    Indent,
    Outdent,
    ToggleComment,
    MoveLines,
    DuplicateLines,
    Replace,
    ReplaceAll,
    Program,
}

/// The rows a `MoveLines` request moves (contract 28, `hbs_ui.md` 28.10): `rows` are the
/// touched rows before the edit, `by` is `-1` up or `+1` down. The neighbour row moves the
/// other way. A host can make the move with a call that keeps line identities instead of
/// reading rows out of the replacement text, where equal lines would be ambiguous.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMove {
    pub rows: Range<u32>,
    pub by: i32,
}

/// A change the widget asks its host to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditRequest {
    /// Ascending, not overlapping, on scalar boundaries, in the source the widget holds.
    pub edits: Vec<TextEdit>,
    pub kind: EditKind,
    /// This request continues the previous one as one history step (plan 3.1, `continues`).
    pub continues: bool,
    /// The selection the widget takes afterwards, in the text after the edits.
    pub selection_after: Selection,
    /// `Some` exactly for [`EditKind::MoveLines`] (contract 28). A host may ignore it and
    /// apply `edits`: the bytes are the same.
    pub line_move: Option<LineMove>,
}

/// A step through the host's history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryStep {
    Undo,
    Redo,
}

/// The host's answer to a history step.
pub struct HistoryReply {
    /// The text after the step.
    pub source: Rc<dyn EditorSource>,
    /// The changed range in `source`; the caret goes to its end.
    pub changed: Range<usize>,
}

/// The owner of the text, called synchronously inside the widget's update (plan G-6): it
/// must not read or update the widget entity. `None` means refused; the widget then changes
/// nothing.
pub trait EditorHost {
    /// Applies `request` and returns the next source, or `None` when it refuses.
    fn edit(
        &self,
        request: &EditRequest,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Rc<dyn EditorSource>>;
    /// Undoes or redoes one history step; `None` when there is none or the host refuses.
    fn history(&self, step: HistoryStep, window: &mut Window, cx: &mut App)
    -> Option<HistoryReply>;
}

/// The line break for a text that has none (plan 3.1, "line break of the document").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineBreak {
    Lf,
    CrLf,
}

/// What the owner tells the widget about the text; checked when made (plan G-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorOptions {
    indent_width: u8,
    comment_prefix: Option<SharedString>,
    line_break: LineBreak,
}

impl EditorOptions {
    /// `indent_width` must lie in `1..=EDITOR_INDENT_MAX`. A comment prefix must not be empty
    /// and must hold no white space and no control character, because the comment rule looks
    /// for it after a row's leading white space and adds the one following space itself.
    /// Otherwise [`EditorError::Options`].
    pub fn new(
        indent_width: u8,
        comment_prefix: Option<SharedString>,
        line_break: LineBreak,
    ) -> Result<EditorOptions, EditorError> {
        if indent_width == 0 || indent_width > EDITOR_INDENT_MAX {
            return Err(EditorError::Options);
        }
        if let Some(prefix) = &comment_prefix
            && (prefix.is_empty() || prefix.chars().any(|c| c.is_whitespace() || c.is_control()))
        {
            return Err(EditorError::Options);
        }
        Ok(EditorOptions {
            indent_width,
            comment_prefix,
            line_break,
        })
    }
    pub fn indent_width(&self) -> u8 {
        self.indent_width
    }
    pub fn comment_prefix(&self) -> Option<&str> {
        self.comment_prefix.as_deref()
    }
    pub fn line_break(&self) -> LineBreak {
        self.line_break
    }
}

/// How a new source relates to the one the widget holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceChange {
    /// Another text.
    Reset,
    /// The same text edited elsewhere: `old` (a range of the held source) became `new` (a
    /// range of the new source).
    Replaced {
        old: Range<usize>,
        new: Range<usize>,
    },
}

/// Caret motions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    PreviousWordStart,
    NextWordEnd,
    LineStart,
    LineEnd,
    PageUp,
    PageDown,
    DocumentStart,
    DocumentEnd,
}

/// Everything the two key tables and [`DocumentEditor::perform`] can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorAction {
    Move(Motion),
    Select(Motion),
    SelectAll,
    DeleteBackward,
    DeleteForward,
    DeleteToPreviousWordStart,
    DeleteToNextWordEnd,
    InsertLineBreak,
    Tab,
    Backtab,
    Indent,
    Outdent,
    ToggleComment,
    MoveLinesUp,
    MoveLinesDown,
    DuplicateLinesUp,
    DuplicateLinesDown,
    Cut,
    Copy,
    Paste,
    Undo,
    Redo,
    OpenFind,
    OpenReplace,
    ToggleReplace,
    FindNext,
    FindPrevious,
    ToggleFindCase,
    ReplaceActive,
    ReplaceAll,
    FocusText,
    CloseFind,
    /// Contract 28: asks the owner for completions at the caret (`CompletionRequested` with
    /// `typed: false`).
    ShowCompletions,
    /// Contract 28: asks the owner for the quick fixes of the first mark under the caret that
    /// has one (`QuickFixRequested`).
    ShowQuickFixes,
    /// Contract 28: the caret to the start of the next mark, wrapping at the end.
    NextDiagnostic,
    /// Contract 28: the caret to the start of the previous mark, wrapping at the start.
    PreviousDiagnostic,
    /// Package FX-AUTH (`hbs_ui.md` 28.18): asks the owner for the context menu at the caret
    /// ([`LineMenuRequest`]).
    OpenContextMenu,
}

/// The two fields of the find bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindField {
    Query,
    Replacement,
}

use EditorAction as A;
use Motion as M;

/// Keys handled while the text itself has focus (plan 3.1, key table 1), in the reference's
/// notation, single keystrokes only. `f3`, `shift-f3`, `alt-c` and `escape` act only while the
/// bar is shown. The Zed binding each row follows is in the hand-written copy of the fixtures,
/// which a test checks against reference 8.12.
pub const EDITOR_KEYMAP: [(&str, EditorAction); 56] = [
    ("left", A::Move(M::Left)),
    ("right", A::Move(M::Right)),
    ("up", A::Move(M::Up)),
    ("down", A::Move(M::Down)),
    ("ctrl-left", A::Move(M::PreviousWordStart)),
    ("ctrl-right", A::Move(M::NextWordEnd)),
    ("home", A::Move(M::LineStart)),
    ("end", A::Move(M::LineEnd)),
    ("pageup", A::Move(M::PageUp)),
    ("pagedown", A::Move(M::PageDown)),
    ("ctrl-home", A::Move(M::DocumentStart)),
    ("ctrl-end", A::Move(M::DocumentEnd)),
    ("shift-left", A::Select(M::Left)),
    ("shift-right", A::Select(M::Right)),
    ("shift-up", A::Select(M::Up)),
    ("shift-down", A::Select(M::Down)),
    ("ctrl-shift-left", A::Select(M::PreviousWordStart)),
    ("ctrl-shift-right", A::Select(M::NextWordEnd)),
    ("shift-home", A::Select(M::LineStart)),
    ("shift-end", A::Select(M::LineEnd)),
    ("shift-pageup", A::Select(M::PageUp)),
    ("shift-pagedown", A::Select(M::PageDown)),
    ("ctrl-shift-home", A::Select(M::DocumentStart)),
    ("ctrl-shift-end", A::Select(M::DocumentEnd)),
    ("ctrl-a", A::SelectAll),
    ("backspace", A::DeleteBackward),
    ("shift-backspace", A::DeleteBackward),
    ("delete", A::DeleteForward),
    ("ctrl-backspace", A::DeleteToPreviousWordStart),
    ("ctrl-delete", A::DeleteToNextWordEnd),
    ("enter", A::InsertLineBreak),
    ("shift-enter", A::InsertLineBreak),
    ("tab", A::Tab),
    ("shift-tab", A::Backtab),
    ("ctrl-]", A::Indent),
    ("ctrl-[", A::Outdent),
    ("ctrl-/", A::ToggleComment),
    ("alt-up", A::MoveLinesUp),
    ("alt-down", A::MoveLinesDown),
    ("shift-alt-up", A::DuplicateLinesUp),
    ("shift-alt-down", A::DuplicateLinesDown),
    ("ctrl-x", A::Cut),
    ("shift-delete", A::Cut),
    ("ctrl-c", A::Copy),
    ("ctrl-insert", A::Copy),
    ("ctrl-v", A::Paste),
    ("shift-insert", A::Paste),
    ("ctrl-z", A::Undo),
    ("ctrl-y", A::Redo),
    ("ctrl-shift-z", A::Redo),
    ("ctrl-f", A::OpenFind),
    ("ctrl-h", A::OpenReplace),
    ("f3", A::FindNext),
    ("shift-f3", A::FindPrevious),
    ("alt-c", A::ToggleFindCase),
    ("escape", A::CloseFind),
];

/// Keys handled while a find field has focus (plan 3.1, key table 2). `None` in the field
/// column means either field. The bar takes these keys before the field does, and none while
/// the field is composing or a focus handover is pending.
pub const FIND_BAR_KEYMAP: [(&str, Option<FindField>, EditorAction); 12] = [
    ("enter", Some(FindField::Query), A::FindNext),
    ("enter", Some(FindField::Replacement), A::ReplaceActive),
    ("ctrl-enter", Some(FindField::Replacement), A::ReplaceAll),
    ("shift-enter", None, A::FindPrevious),
    ("f3", None, A::FindNext),
    ("shift-f3", None, A::FindPrevious),
    ("alt-c", None, A::ToggleFindCase),
    ("ctrl-f", None, A::OpenFind),
    ("ctrl-h", None, A::ToggleReplace),
    ("tab", None, A::FocusText),
    ("shift-tab", None, A::FocusText),
    ("escape", None, A::CloseFind),
];

/// What the widget asks the owner to search for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindRequest {
    /// The [`DocumentEditor::generation`] the search is for.
    pub generation: u64,
    pub query: SharedString,
    pub case_sensitive: bool,
}

/// The owner's answer to a [`FindRequest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindMatches {
    /// Ascending, not overlapping, not empty, on scalar boundaries; at most
    /// [`FIND_MATCHES_MAX`].
    pub ranges: Vec<Range<usize>>,
    /// `false`: the text may hold more matches than `ranges`.
    pub complete: bool,
}

/// Which matches a replace request is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplaceScope {
    Active(Range<usize>),
    All,
}

/// What the widget asks the owner to replace. The owner makes the edit with
/// [`DocumentEditor::edit`] and `find.generation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplaceRequest {
    pub find: FindRequest,
    pub replacement: SharedString,
    pub scope: ReplaceScope,
}

/// The state of the find bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindStatus {
    #[default]
    Hidden,
    EmptyQuery,
    Searching,
    NoMatch,
    /// `active` is an index into the ranges; it is shown as `active + 1`
    /// ([`find_count_text`]).
    Matches {
        active: usize,
        total: usize,
        complete: bool,
    },
}

/// Why the widget refused something. A call that returns one of these sent nothing, emitted
/// nothing and left the widget as it was, the typing run included, so text typed right after
/// it continues the run (the lead's answer e to row 3); [`EditorEvent::Rejected`] carries the
/// ones of input that has no caller to answer (keys, the input method, the pointer) and the
/// host's refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorError {
    /// A range or composition error of the kit's one input core. In the editor also a byte
    /// range argument whose ends are caret places but that does not fit as a range:
    /// `InvalidRange` for a `Replaced` pair of `set_source` that does not fit, and for a
    /// `reveal` range that ends before it starts (answer b to row 3).
    Input(InputError),
    /// Owner-made edits or match ranges overlap or are not in ascending order, or an owner
    /// edit's range ends before it starts.
    Overlap,
    /// The range `index` of a find answer is empty (a reversed range included), leaves the
    /// text or does not lie on scalar boundaries (decision A1.9).
    InvalidMatch { index: usize },
    /// A position argument of `set_selection`, `reveal` or `edit` is not a caret place of the
    /// text: outside it, off a scalar boundary, before or inside the byte order mark, or
    /// between the two bytes of a CRLF ending (decision A1.9).
    PositionOutOfRange,
    /// The call names a generation that is not the current one.
    Stale,
    /// The values given to [`EditorOptions::new`] are refused.
    Options,
    /// Comment toggling needs a comment prefix.
    NoCommentPrefix,
    /// The host refused the request. Only in [`EditorEvent::Rejected`]: a call reports a
    /// refusal as a value, not as an error (decision A1.8).
    Refused,
    /// A new source dropped the composing string.
    SourceChanged,
    /// An answer holds more than [`FIND_MATCHES_MAX`] ranges.
    TooManyMatches,
    /// The selection holds U+0000, which the Windows clipboard cannot carry.
    ClipboardNul,
    /// Contract 28: the token span `index` given to [`Decorations::new`] is empty (a reversed
    /// range included), leaves the text, does not lie on scalar boundaries, or starts before
    /// the end of the span before it.
    InvalidSpan { index: usize },
    /// Contract 28: the mark `index` given to [`Decorations::new`] is reversed, leaves the
    /// text, does not lie on scalar boundaries, or starts before the start of the mark before
    /// it.
    InvalidMark { index: usize },
    /// Contract 28: more than [`DECORATION_SPANS_MAX`] token spans, marks, or row segments of
    /// the marks.
    TooManySpans,
    /// Contract 28: a menu holds more than [`MENU_ITEMS_MAX`] items.
    TooManyItems,
    /// Contract 28: a menu holds no item.
    EmptyMenu,
    /// Contract 28: the anchor of a menu is not a caret place of the text.
    MenuAnchor,
    /// Contract 28: `ShowQuickFixes` found no mark with a fix under the caret.
    NoFixUnderCaret,
}

impl EditorError {
    pub fn message_in(&self, lang: UiLanguage) -> String {
        match self {
            Self::Input(e) => e.message_in(lang),
            Self::Overlap => lang
                .label(
                    "Edits overlap or are out of order",
                    "편집 범위가 겹치거나 차례대로 있지 않음",
                )
                .into(),
            Self::InvalidMatch { index } => crate::ui_format!(
                lang,
                "Invalid match range {index}",
                "일치 범위 {index}: 비었거나 글 밖에 있거나 문자를 나눔"
            ),
            Self::PositionOutOfRange => lang
                .label(
                    "Position is outside the text or splits a character",
                    "위치가 글의 캐럿 자리가 아님",
                )
                .into(),
            // Words for the reader, not the kit's own (FR-UXA-34).
            Self::Stale => lang
                .label(
                    "The text changed before this was done; nothing changed",
                    "글이 그사이 바뀌어 아무것도 바꾸지 않음",
                )
                .into(),
            Self::Options => lang
                .label(
                    "Invalid indentation or comment prefix",
                    "들여쓰기 폭이나 주석 글머리가 올바르지 않음",
                )
                .into(),
            Self::NoCommentPrefix => lang
                .label(
                    "No comment prefix is set",
                    "주석 글머리가 없어 주석을 켜고 끌 수 없음",
                )
                .into(),
            Self::Refused => lang
                .label(
                    "The document did not take the edit",
                    "문서가 이 편집을 받지 않음",
                )
                .into(),
            Self::SourceChanged => lang
                .label(
                    "Composition ended because the document changed",
                    "글이 바뀌어 조합 중인 글자를 버림",
                )
                .into(),
            Self::TooManyMatches => crate::ui_format!(
                lang,
                "More than {FIND_MATCHES_MAX} matches",
                "일치 범위가 {FIND_MATCHES_MAX}개를 넘음"
            ),
            Self::ClipboardNul => lang
                .label(
                    "The Windows clipboard cannot store U+0000",
                    "U+0000이 든 글은 클립보드에 넣을 수 없음",
                )
                .into(),
            Self::InvalidSpan { index } => crate::ui_format!(
                lang,
                "Invalid token range {index}",
                "토큰 범위 {index}: 비었거나 글 밖에 있거나 문자를 나누거나 앞 범위와 겹침"
            ),
            Self::InvalidMark { index } => crate::ui_format!(
                lang,
                "Invalid mark range {index}",
                "표시 {index}: 뒤집혔거나 글 밖에 있거나 문자를 나누거나 차례대로 있지 않음"
            ),
            Self::TooManySpans => crate::ui_format!(
                lang,
                "More than {DECORATION_SPANS_MAX} decorations",
                "장식이 {DECORATION_SPANS_MAX}개를 넘음"
            ),
            Self::TooManyItems => crate::ui_format!(
                lang,
                "More than {MENU_ITEMS_MAX} menu items",
                "메뉴 항목이 {MENU_ITEMS_MAX}개를 넘음"
            ),
            Self::EmptyMenu => lang
                .label("The menu has no items", "메뉴에 항목이 없음")
                .into(),
            Self::MenuAnchor => lang
                .label(
                    "The menu anchor is outside the text or splits a character",
                    "메뉴의 자리가 글의 캐럿 자리가 아님",
                )
                .into(),
            Self::NoFixUnderCaret => lang
                .label(
                    "No fix is available at the caret",
                    "캐럿 아래에 고칠 수 있는 진단이 없음",
                )
                .into(),
        }
    }
}

/// Notifications that need no answer (plan 2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorEvent {
    ToggleBreakpoint {
        generation: u64,
        row: usize,
    },
    SelectionChanged(Selection),
    FindRequested(FindRequest),
    FindClosed,
    ReplaceRequested(ReplaceRequest),
    Rejected(EditorError),
    RenderFailed(SharedString),
    /// Contract 28: the owner may answer with a completion menu for `generation` at
    /// `offset`. `typed`: an accepted `Typing` or `Composition` request of the widget inserted
    /// one scalar of the trigger set with one edit; `false` for `ShowCompletions`.
    /// `generation` is the widget's generation when the event was sent (after that request),
    /// the one `set_menu` takes.
    CompletionRequested {
        generation: u64,
        offset: usize,
        typed: bool,
    },
    /// Contract 28: the owner may answer with the quick-fix menu of the mark `mark` (an index
    /// into [`Decorations::marks`] of the decorations the widget holds, the last ones the
    /// owner set). `generation` is the widget's generation when the event was sent, the one
    /// `set_menu` takes.
    QuickFixRequested {
        generation: u64,
        mark: usize,
    },
    /// Contract 28: the item `index` of the menu was accepted and the menu closed. The text
    /// is unchanged; the owner makes the edit with [`DocumentEditor::edit`]. `generation` is
    /// the one of the `set_menu` call that showed the menu: the text its items were made for.
    /// When typed text moved the widget on since, `edit` with it is refused as `Stale`.
    MenuAccepted {
        generation: u64,
        purpose: MenuPurpose,
        index: usize,
    },
    /// Contract 28: the menu closed without a choice.
    MenuDismissed,
}

/// One painted row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorRowFrame {
    pub row: usize,
    pub bounds: Bounds<Pixels>,
    pub number: usize,
    pub number_token: Token,
    /// The breakpoint and the independent execution position drawn on this row.
    pub debug_marks: [Option<GutterMark>; 2],
    pub active: bool,
}

/// One painted indent guide (package UXR-NAV, `ux.md` 4.6 「들여쓰기 안내선」): its row, its
/// column (in columns of the code font's space) and whether it is the guide of the caret's
/// block, drawn in `editor.indent_guide_active`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorGuideFrame {
    pub row: usize,
    pub column: usize,
    pub bounds: Bounds<Pixels>,
    pub active: bool,
}

/// One painted match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMatchFrame {
    pub range: Range<usize>,
    pub bounds: Bounds<Pixels>,
    pub active: bool,
}

/// Contract 28: one painted row segment of a mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMarkFrame {
    /// The mark's index in [`Decorations::marks`].
    pub mark: usize,
    /// The segment's bytes in the source the widget holds.
    pub range: Range<usize>,
    /// The underline.
    pub bounds: Bounds<Pixels>,
    pub style: MarkStyle,
    /// Drawn stale: given stale, or after an edit since the owner's last set.
    pub stale: bool,
}

/// Contract 28: the decorations of one frame. `visited`: the token spans and mark segments the
/// frame looked at; it follows the painted rows, not the document (PF-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecorationsFrame {
    /// The widget holds decorations for its source: `false` before the first set, after
    /// `set_source(Reset)` and above [`DECORATION_PENDING_EDITS_MAX`] edits.
    pub present: bool,
    pub stale: bool,
    pub visited: usize,
}

/// Contract 28: one painted row of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMenuRowFrame {
    /// The item's index in [`EditorMenu::items`].
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    /// The row shows the item's note with the warning icon.
    pub note: bool,
    /// The item can be chosen; `false` for a context menu's unavailable item, drawn disabled
    /// with its `쓸 수 없음` note instead of the warning (28.18).
    pub available: bool,
}

/// Contract 28: the menu of one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMenuFrame {
    pub purpose: MenuPurpose,
    pub bounds: Bounds<Pixels>,
    /// The painted rows only: the list is virtualized.
    pub rows: Vec<EditorMenuRowFrame>,
    pub active: Option<usize>,
    /// The help text beside the list, when the active item has one.
    pub help: Option<Bounds<Pixels>>,
    pub left_out: usize,
}

/// Contract 28: the strip under the text that shows the mark under the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkMessageFrame {
    pub bounds: Bounds<Pixels>,
    /// The mark's index in [`Decorations::marks`].
    pub mark: usize,
    /// The owner's wording for the severity icon tooltip.
    pub label: SharedString,
    /// The message lines shown (at most [`MARK_MESSAGE_LINES_MAX`]) and the lines it has.
    pub lines_shown: usize,
    pub lines_total: usize,
    /// The other marks under the caret, counted on their own line with their words in its
    /// tooltip (FR-UXA-32).
    pub others: usize,
    /// The strip shows [`MARK_STALE_LABEL`] before the severity icon.
    pub stale: bool,
}

/// Geometry the widget submitted in its last paint, not a screenshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditorFrame {
    pub bounds: Option<Bounds<Pixels>>,
    pub gutter: Option<Bounds<Pixels>>,
    /// The text viewport.
    pub text: Option<Bounds<Pixels>>,
    pub find_bar: Option<Bounds<Pixels>>,
    pub find_status: FindStatus,
    pub total_rows: usize,
    pub constructed: usize,
    pub rows: Vec<EditorRowFrame>,
    pub scroll: Point<Pixels>,
    pub content_width: Pixels,
    pub row_height: Pixels,
    pub font_size: Pixels,
    pub caret: Option<Bounds<Pixels>>,
    pub selection: Vec<Bounds<Pixels>>,
    pub composition: Vec<Bounds<Pixels>>,
    /// The matches painted in this frame, not all matches.
    pub matches: Vec<EditorMatchFrame>,
    /// The indent guides painted in this frame (the painted rows only).
    pub guides: Vec<EditorGuideFrame>,
    pub focused: bool,
    /// Contract 28: the token spans painted in this frame, with the theme token each was
    /// painted in (the painted rows only).
    pub tokens: Vec<(Range<usize>, Token)>,
    /// Contract 28: one entry per painted mark segment.
    pub marks: Vec<EditorMarkFrame>,
    /// Contract 28: what the frame knew of the decorations.
    pub decorations: DecorationsFrame,
    /// Contract 28: the menu, when one is shown.
    pub menu: Option<EditorMenuFrame>,
    /// Contract 28: the strip of the mark under the caret, when there is one.
    pub mark_message: Option<MarkMessageFrame>,
}

/// The document editor: a gutter, the text and a find-and-replace bar.
pub struct DocumentEditor {
    appearance: Entity<UiAppearance>,
    options: EditorOptions,
    source: Rc<dyn EditorSource>,
    host: Rc<dyn EditorHost>,
    focus: FocusHandle,
    generation: u64,
    breakpoints: Arc<BTreeMap<usize, GutterMark>>,
    debug_position: Option<usize>,
    gutter_clicks: bool,
    painted_gutter: Option<u64>,
    /// The rows of the `test` lines' run markers (package UXR-TEST, `ux.md` 4.8 「실행 표지」),
    /// as the owner gave them ([`DocumentEditor::set_run_marks`]) and moved with the edits since.
    run_marks: Arc<BTreeSet<usize>>,
    /// The run marker column of the gutter as last painted, from its left to its right edge.
    run_column: Option<(Pixels, Pixels)>,
    /// The owner's words for the tooltip of the run marker of a row (package UXR-RUN2, `ux.md`
    /// 4.8: the action's name and why it is off), [`DocumentEditor::set_run_mark_tooltip`].
    run_mark_tooltip: Option<RunMarkTooltip>,
    /// The run marker the pointer is over, with its tooltip's words (`None` when the owner gave
    /// none), asked of the owner when the pointer came onto it (not while drawing).
    hovered_run_mark: Option<(usize, Option<SharedString>)>,
    /// The words of the breakpoint marks' tooltips by row ([`DocumentEditor::set_mark_words`]),
    /// moved with the edits as the marks are.
    mark_words: Arc<BTreeMap<usize, SharedString>>,
    /// The row of the breakpoint mark the pointer is over.
    hovered_mark: Option<usize>,
    selection: Selection,
    /// The composition, held in the kit's row buffer (46.10).
    composition: Option<Composing>,
    /// The typing run the next request may continue (46.7 `continues`).
    run: Option<Run>,
    /// The horizontal position kept over successive vertical moves.
    preferred_x: Option<Pixels>,
    find: Find,
    find_inputs: [Entity<TextInput>; 2],
    /// A focus handover waiting for a painted frame (`input_focus`).
    pending: Option<AfterComposition>,
    handoff_scheduled: bool,
    dragging: bool,
    scroll: ScrollHandle,
    scrollbars: [Scrollbar; 2],
    reveal: Option<Reveal>,
    view: View,
    frame: EditorFrame,
    paint_error: Option<SharedString>,
    /// Contract 28: the decorations of the current generation with the edits since
    /// (`set_decorations`, 28.5); `None` before the first set and after a drop.
    held: Option<Held>,
    /// Contract 28: the menu the owner shows (`set_menu`).
    menu: Option<Shown>,
    menu_scroll: UniformListScrollHandle,
    /// The menu's vertical bar: more items than its eight rows scroll, and the kit's bar shows
    /// it (`ux.md` 4, J57; BB3-UI F1).
    menu_bar: Scrollbar,
    _query: Subscription,
}

/// A composition: the kit's buffer loaded with one row and the composing string in place.
struct Composing {
    buffer: InputBuffer,
    /// Offset of the row's first content byte.
    row_start: usize,
    /// The composing string's range in the buffer text, the string, and the length of the row
    /// text it stands in for; read from the buffer when the composition was made.
    mark: Range<usize>,
    text: String,
    original: usize,
}

impl Composing {
    /// `None` when the buffer holds no composition.
    fn new(buffer: InputBuffer, row_start: usize) -> Option<Self> {
        let mark = buffer.mark_range()?;
        let text = buffer.text().get(mark.clone())?.to_owned();
        let original = buffer.mark_original()?.len();
        Some(Self {
            buffer,
            row_start,
            mark,
            text,
            original,
        })
    }

    /// The source range the composing string stands in for.
    fn source_range(&self) -> Range<usize> {
        let start = self.row_start + self.mark.start;
        start..start + self.original
    }
}

/// The run a request may continue (46.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// Typed text or a commit ended at `end`.
    Insert { end: usize },
    /// A one-scalar deletion in one direction left the caret at `caret`.
    Delete { backward: bool, caret: usize },
    /// The widget deleted a selection across rows before a composition (46.10).
    BeforeComposition { caret: usize },
}

/// What the next frame brings into view.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reveal {
    /// The caret, with the scroll margins (keyboard).
    Caret,
    /// A range, with the scroll margins (`reveal`, a match).
    Range(Range<usize>),
    /// The caret, without margins (a drag).
    Pointer,
    /// This row first in the viewport, as far as the text lets it scroll (package UXR-WORK:
    /// the restored scroll of a document).
    Top(usize),
}

/// The state of the find bar (46.11).
#[derive(Default)]
struct Find {
    shown: bool,
    replace: bool,
    case_sensitive: bool,
    query: SharedString,
    request: Option<FindRequest>,
    answered: bool,
    matches: Vec<Range<usize>>,
    complete: bool,
    active: usize,
}

impl Find {
    fn status(&self) -> FindStatus {
        if !self.shown {
            FindStatus::Hidden
        } else if self.query.is_empty() {
            FindStatus::EmptyQuery
        } else if !self.matches.is_empty() {
            FindStatus::Matches {
                active: self.active,
                total: self.matches.len(),
                complete: self.complete,
            }
        } else if self.answered && self.complete {
            FindStatus::NoMatch
        } else {
            FindStatus::Searching
        }
    }

    fn drop_matches(&mut self) {
        self.matches.clear();
        self.complete = false;
        self.answered = false;
        self.active = 0;
    }
}

/// The owner may answer with the context menu at `offset` (package FX-AUTH, `hbs_ui.md` 28.18):
/// a press of the right button on the text (the caret place under it), or
/// [`EditorAction::OpenContextMenu`] (the caret). `generation` is the one `show_context_menu`
/// takes.
pub struct LineMenuRequest {
    pub generation: u64,
    pub offset: usize,
}
impl EventEmitter<LineMenuRequest> for DocumentEditor {}
impl EventEmitter<RunMarkerPressed> for DocumentEditor {}
impl EventEmitter<GutterMenuRequest> for DocumentEditor {}

/// A press of the right button on a breakpoint's mark in the gutter (package UXR-T1, `ux.md` 7.2:
/// the menu of the gutter's mark): the owner answers with `show_context_menu`. The press is
/// anywhere in the gutter of a row with a mark, but for the run marker's column. `generation` is
/// the one the row was painted for. The text has the focus, so that the menu's keys work; the
/// caret does not move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GutterMenuRequest {
    pub generation: u64,
    pub row: usize,
}

/// A press on the run marker of a `test` line (package UXR-TEST, `ux.md` 4.8 「실행 표지」): the
/// left button asks the owner to run the line's test, the right button for the marker's menu.
/// `generation` is the one the row was painted for; the owner checks it as it checks a
/// breakpoint toggle's. Its own event, so that the owners that match every [`EditorEvent`] are
/// not touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunMarkerPressed {
    pub generation: u64,
    pub row: usize,
    pub menu: bool,
}

/// The owner's words for the tooltip of the run marker of a row ([`DocumentEditor::
/// set_run_mark_tooltip`]); `None` shows none.
pub type RunMarkTooltip = Rc<dyn Fn(usize, &App) -> Option<SharedString>>;
impl EventEmitter<EditorEvent> for DocumentEditor {}

impl Focusable for DocumentEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl CompositionInput for DocumentEditor {
    fn input_focus(&self) -> &FocusHandle {
        &self.focus
    }
    fn blocks_composite_keys(&self) -> bool {
        self.composition.is_some() || self.pending.is_some()
    }
    fn request_handoff(&mut self, action: AfterComposition, cx: &mut Context<Self>) {
        // Keep this handler installed, not accepting text, for one painted frame (T004 G4,
        // G5). A second request replaces only the action.
        self.pending = Some(action);
        cx.notify();
    }
}

/// Whether a keystroke is the one a key table row names (single keystrokes only).
fn keystroke_is(key: &str, keystroke: &Keystroke) -> bool {
    let mut parts: Vec<&str> = key.split('-').collect();
    let Some(name) = parts.pop() else {
        return false;
    };
    let (mut control, mut shift, mut alt) = (false, false, false);
    for part in parts {
        match part {
            "ctrl" => control = true,
            "shift" => shift = true,
            "alt" => alt = true,
            _ => return false,
        }
    }
    let modifiers = keystroke.modifiers;
    keystroke.key == name
        && modifiers.control == control
        && modifiers.shift == shift
        && modifiers.alt == alt
        && !modifiers.platform
        && !modifiers.function
}

/// The actions that act only while the find bar is shown (46.6).
fn needs_bar(action: EditorAction) -> bool {
    matches!(
        action,
        EditorAction::FindNext
            | EditorAction::FindPrevious
            | EditorAction::ToggleFindCase
            | EditorAction::CloseFind
    )
}

impl DocumentEditor {
    /// An idle editor over `source`: generation 0, the caret at the first offset of the text
    /// (`line(0).start`, 0 for an empty text), no composition, the find bar hidden. Install
    /// the kit keymap after the application's bindings, before constructing the editor. The
    /// two find fields take the same `tab_index`.
    pub fn new(
        appearance: Entity<UiAppearance>,
        options: EditorOptions,
        source: Rc<dyn EditorSource>,
        host: Rc<dyn EditorHost>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = focus_handle(tab_index, cx);
        let language = appearance.read(cx).snapshot().language;
        let fields = [
            (FIND_PLACEHOLDERS[0], key_actions::FIND_FIELD_CONTEXTS[0]),
            (FIND_PLACEHOLDERS[1], key_actions::FIND_FIELD_CONTEXTS[1]),
        ];
        let find_inputs = fields.map(|(placeholder, contexts)| {
            cx.new(|cx| {
                // The field's element carries the bar's key contexts beside its own (KEY-G3).
                let mut input = TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    tab_index,
                    window,
                    cx,
                )
                .with_key_contexts(contexts);
                // `set_placeholder` refuses only text with a line break, and reports that
                // itself as `Rejected`; these are fixed one-line strings whose text the
                // fixture copy test pins.
                let _ = input.set_placeholder(placeholder.text(language), window, cx);
                input
            })
        });
        cx.observe_in(&appearance, window, |this, appearance, window, cx| {
            this.view.metrics = None;
            this.reveal = Some(Reveal::Caret);
            // The two fields keep their values; only their placeholders follow the language.
            let language = appearance.read(cx).snapshot().language;
            for (input, placeholder) in this.find_inputs.clone().into_iter().zip(FIND_PLACEHOLDERS)
            {
                input.update(cx, |input, cx| {
                    let _ = input.set_placeholder(placeholder.text(language), window, cx);
                });
            }
            cx.notify();
        })
        .detach();
        cx.on_focus(&focus, window, |_, window, cx| {
            input_focus::register_input(window, cx.weak_entity(), cx);
            cx.notify();
        })
        .detach();
        cx.on_blur(&focus, window, |this, window, cx| {
            this.pending = None;
            this.dragging = false;
            this.commit_local(window, cx);
            this.run = None;
            // Contract 28: losing focus closes the menu (28.6).
            this.dismiss_menu(cx);
            cx.notify();
        })
        .detach();
        crate::clipboard::install(cx);
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                // Another program may have written the clipboard while the window was not
                // active: the next ask of a paste's availability reads it (BB3-UI F11).
                crate::clipboard::forget(cx);
            } else if this.focus.is_focused(window) {
                this.pending = None;
                // T058 decision 6: a late native result after this can repeat a syllable.
                this.commit_local(window, cx);
            }
        })
        .detach();
        let window_id = window.window_handle().window_id();
        let entity_id = cx.entity_id();
        cx.on_release(move |_, cx| input_focus::remove_input(window_id, entity_id, cx))
            .detach();
        // The query drives the search; the replacement is read when a replace is asked for.
        let query = cx.subscribe(&find_inputs[0], |this, _, event: &TextInputEvent, cx| {
            if let TextInputEvent::Changed(value) = event {
                this.find.query = value.clone();
                this.search(cx);
                cx.notify();
            }
        });
        let scroll = ScrollHandle::new();
        let menu_scroll = UniformListScrollHandle::new();
        let start = text::first_offset(source.as_ref());
        Self {
            appearance,
            options,
            source,
            host,
            focus,
            generation: 0,
            breakpoints: Arc::default(),
            debug_position: None,
            gutter_clicks: false,
            painted_gutter: None,
            run_marks: Arc::default(),
            run_column: None,
            run_mark_tooltip: None,
            hovered_run_mark: None,
            mark_words: Arc::default(),
            hovered_mark: None,
            selection: Selection::caret(start),
            composition: None,
            run: None,
            preferred_x: None,
            find: Find::default(),
            find_inputs,
            pending: None,
            handoff_scheduled: false,
            dragging: false,
            scrollbars: [
                Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
                Scrollbar::new(ScrollAxis::Horizontal, scroll.clone()),
            ],
            scroll,
            reveal: None,
            view: View::default(),
            frame: EditorFrame::default(),
            paint_error: None,
            held: None,
            menu: None,
            menu_bar: Scrollbar::new(ScrollAxis::Vertical, menu_scroll.clone()),
            menu_scroll,
            _query: query,
        }
    }
    /// The source the widget shows.
    pub fn source(&self) -> Rc<dyn EditorSource> {
        self.source.clone()
    }
    /// The widget's own count of the sources it took: 0 for the source given to
    /// [`DocumentEditor::new`], one more for every source taken since. Not a document revision.
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn selection(&self) -> Selection {
        self.selection
    }
    /// The composing string: display state, not in the source.
    pub fn composition(&self) -> Option<&str> {
        self.composition
            .as_ref()
            .map(|composing| composing.text.as_str())
    }
    /// The query field and the replacement field of the find bar, in that order.
    pub fn find_inputs(&self) -> [Entity<TextInput>; 2] {
        self.find_inputs.clone()
    }
    /// What the last paint submitted.
    pub fn frame(&self) -> &EditorFrame {
        &self.frame
    }
    /// The menu's bar as last painted: `None` while its items fit its rows or no menu is shown.
    pub fn menu_scrollbar_frame(&self) -> Option<crate::scrollbar::ScrollbarFrame> {
        self.menu_bar.frame()
    }
    /// The caret rectangle at `offset` from the last paint; `None` for a row that was not
    /// painted and for an offset that is not a caret place. Not clipped to the viewport.
    pub fn caret_bounds(&self, offset: usize) -> Option<Bounds<Pixels>> {
        if !self.view.painted || !text::is_caret_place(self.source.as_ref(), offset) {
            return None;
        }
        let row = text::row_of(self.source.as_ref(), offset);
        let local = self.display_offset(row, offset)?;
        let cached = self.view.cached(row)?;
        let metrics = self.view.metrics.as_ref()?;
        let x = self.view.origin.x + cached.layout.x_for(local);
        let top = self.view.origin.y + metrics.row_height * row as f32;
        Some(Bounds::new(point(x, top), size(px(1.), metrics.row_height)))
    }
    /// Replaces the source (46.9). `Reset`: another text; caret to the first offset, scroll to
    /// the start. `Replaced { old, new }`: the same text edited elsewhere; a pair that does
    /// not fit is `Err(Input(InvalidRange))` and the widget keeps its source.
    pub fn set_source(
        &mut self,
        source: Rc<dyn EditorSource>,
        change: SourceChange,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        match change {
            SourceChange::Reset => {
                if self.composition.take().is_some() {
                    cx.emit(EditorEvent::Rejected(EditorError::SourceChanged));
                }
                // Contract 28: another text closes the menu and drops the decorations (28.5,
                // 28.6).
                self.dismiss_menu(cx);
                let start = text::first_offset(source.as_ref());
                self.take_source(source, None, cx);
                self.view.content_right = px(0.);
                self.scroll.set_offset(point(px(0.), px(0.)));
                self.reveal = None;
                self.run = None;
                self.preferred_x = None;
                self.set_selection_internal(Selection::caret(start), cx);
            }
            SourceChange::Replaced { old, new } => {
                let held = self.source.as_ref();
                let fits = old.start <= old.end
                    && new.start <= new.end
                    && old.start == new.start
                    && old.end <= held.len()
                    && new.end <= source.len()
                    && text::is_char_boundary(held, old.start)
                    && text::is_char_boundary(held, old.end)
                    && text::is_char_boundary(source.as_ref(), new.start)
                    && text::is_char_boundary(source.as_ref(), new.end)
                    && held.len() - old.len() + new.len() == source.len();
                if !fits {
                    return Err(EditorError::Input(InputError::InvalidRange));
                }
                let delta = new.len() as isize - old.len() as isize;
                let map = |end: usize| {
                    if end < old.start {
                        end
                    } else if end > old.end {
                        end.saturating_add_signed(delta)
                    } else {
                        new.end
                    }
                };
                let selection = Selection {
                    anchor: map(self.selection.anchor),
                    head: map(self.selection.head),
                };
                if let Some(composing) = self.composition.take() {
                    let place = composing.source_range();
                    if old.start <= place.end && old.end >= place.start {
                        cx.emit(EditorEvent::Rejected(EditorError::SourceChanged));
                    } else {
                        let shift = if old.end < place.start { delta } else { 0 };
                        self.composition = recompose(&composing, source.as_ref(), place, shift);
                        if self.composition.is_none() {
                            cx.emit(EditorEvent::Rejected(EditorError::SourceChanged));
                        }
                    }
                }
                let snapped = Selection {
                    anchor: snap_to_caret_place(source.as_ref(), selection.anchor),
                    head: snap_to_caret_place(source.as_ref(), selection.head),
                };
                // Contract 28: the menu closes; the decorations remember the change (28.5).
                self.dismiss_menu(cx);
                let shift = Shift {
                    start: old.start,
                    old_end: old.end,
                    new_end: new.end,
                };
                self.take_source(source, Some(shift), cx);
                self.run = None;
                self.preferred_x = None;
                self.set_selection_internal(snapped, cx);
            }
        }
        cx.notify();
        Ok(())
    }
    /// Both ends must be caret places (else `Err(PositionOutOfRange)`).
    pub fn set_selection(
        &mut self,
        selection: Selection,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        if self.composition.is_some() {
            return Err(EditorError::Input(InputError::Composing));
        }
        let source = self.source.as_ref();
        if !text::is_caret_place(source, selection.anchor)
            || !text::is_caret_place(source, selection.head)
        {
            return Err(EditorError::PositionOutOfRange);
        }
        self.run = None;
        self.preferred_x = None;
        self.set_selection_internal(selection, cx);
        Ok(())
    }
    /// Both ends must be caret places (else `Err(PositionOutOfRange)`), checked first; a range
    /// that ends before it starts is `Err(Input(InvalidRange))` and nothing scrolls. An empty
    /// range reveals that caret place (answer b to row 3).
    pub fn reveal(
        &mut self,
        range: Range<usize>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        let source = self.source.as_ref();
        if !text::is_caret_place(source, range.start) || !text::is_caret_place(source, range.end) {
            return Err(EditorError::PositionOutOfRange);
        }
        if range.end < range.start {
            return Err(EditorError::Input(InputError::InvalidRange));
        }
        self.reveal = Some(Reveal::Range(range));
        cx.notify();
        Ok(())
    }
    /// Scrolls so that `row` (from 0) is the first row of the viewport at the next frame, as far
    /// as the text scrolls (package UXR-WORK: the restored scroll of a document, `ux.md` 2.1.1).
    /// A row the text does not have is `Err(PositionOutOfRange)` and nothing scrolls; the caret
    /// stays where it is. A later reveal or caret move replaces it.
    pub fn scroll_to_row(&mut self, row: usize, cx: &mut Context<Self>) -> Result<(), EditorError> {
        if row >= text::total_rows(self.source.as_ref()) {
            return Err(EditorError::PositionOutOfRange);
        }
        self.reveal = Some(Reveal::Top(row));
        cx.notify();
        Ok(())
    }
    /// The first row of the viewport (from 0): the one a pending `scroll_to_row` asked for, else
    /// the one the last frame painted first; 0 before the first frame.
    pub fn top_row(&self) -> usize {
        if let Some(Reveal::Top(row)) = &self.reveal {
            return *row;
        }
        let height = self.frame.row_height;
        if height <= px(0.) {
            return 0;
        }
        (self.frame.scroll.y / height).floor().max(0.) as usize
    }
    /// Does what the key of `action` does. A request the host refuses is reported as for the
    /// key, with `Rejected(Refused)`, and the call returns `Ok(())`.
    pub fn perform(
        &mut self,
        action: EditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        if self.composition.is_some() {
            return Err(EditorError::Input(InputError::Composing));
        }
        self.act(action, false, window, cx)
    }
    /// The owner's way to change the text through the widget. `generation` is the one the
    /// edits were computed for; `selection_after: None` collapses the caret at the end of the
    /// last edit. `Ok(true)`: the host applied the edits (or `edits` is empty and nothing was
    /// sent); `Ok(false)`: the host refused them, the widget kept its source and selection and
    /// emitted `Rejected(Refused)` (decision A1.8). An error sends nothing.
    pub fn edit(
        &mut self,
        generation: u64,
        edits: Vec<TextEdit>,
        kind: EditKind,
        selection_after: Option<Selection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if self.composition.is_some() {
            return Err(EditorError::Input(InputError::Composing));
        }
        if generation != self.generation {
            return Err(EditorError::Stale);
        }
        if edits.is_empty() {
            return Ok(true);
        }
        let selection_after =
            rules::check_owner_edits(self.source.as_ref(), &edits, selection_after)?;
        Ok(self.send(
            Plan {
                edits,
                kind,
                selection_after,
                one_scalar: None,
                line_move: None,
                owner: true,
            },
            window,
            cx,
        ))
    }
    /// Commits the composing string once. A commit the host refuses is reported as for the
    /// input method, with `Rejected(Refused)`, and the call returns `Ok(())`.
    pub fn commit_composition(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        self.commit_local(window, cx);
        Ok(())
    }
    /// `Ok(true)` when `request` is the current one and the matches were taken, `Ok(false)`
    /// when it is late and was ignored unchecked (its ranges belong to a text the widget no
    /// longer holds). A current answer is checked first for its count (`TooManyMatches`), then
    /// range by range in order: a bad range is `InvalidMatch { index }`, one that starts
    /// before the end of the one before is `Overlap`. A refused answer changes nothing.
    /// A second answer to a request that was answered already (an answer to it returned
    /// `Ok(true)`, also one with `complete: false`) is ignored unchecked like a late one:
    /// `Ok(false)` (answer c to row 3). An answer refused with an error took nothing, so the
    /// request still waits for its answer.
    pub fn set_find_matches(
        &mut self,
        request: &FindRequest,
        matches: FindMatches,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if !self.find.shown || self.find.answered || self.find.request.as_ref() != Some(request) {
            return Ok(false);
        }
        if matches.ranges.len() > FIND_MATCHES_MAX {
            return Err(EditorError::TooManyMatches);
        }
        let source = self.source.as_ref();
        let mut end = 0;
        for (index, range) in matches.ranges.iter().enumerate() {
            if range.is_empty()
                || range.end > source.len()
                || !text::is_char_boundary(source, range.start)
                || !text::is_char_boundary(source, range.end)
            {
                return Err(EditorError::InvalidMatch { index });
            }
            if range.start < end {
                return Err(EditorError::Overlap);
            }
            end = range.end;
        }
        let start = self.selection.range().start;
        self.find.active = matches
            .ranges
            .iter()
            .position(|range| range.start >= start)
            .unwrap_or(0);
        self.find.matches = matches.ranges;
        self.find.complete = matches.complete;
        self.find.answered = true;
        cx.notify();
        Ok(true)
    }
    /// Contract 28 (`hbs_ui.md` 28.9): replaces the options given to `new` from the next
    /// action on (indent width, comment prefix, line break of a text without one). Changes no
    /// text, keeps the caret, the scroll, the composition and the typing run, and sends no
    /// event.
    pub fn set_options(&mut self, options: EditorOptions, cx: &mut Context<Self>) {
        self.options = options;
        cx.notify();
    }
    /// Replace both debug columns together for this exact generation. An invalid
    /// row or a position in the breakpoint column leaves the prior snapshot intact.
    pub fn enable_breakpoint_clicks(&mut self) {
        self.gutter_clicks = true;
    }
    /// A click refers to the generation of the painted row. A delayed input
    /// cannot toggle a row in a replacement document.
    pub fn request_gutter_breakpoint(
        &self,
        generation: u64,
        row: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.gutter_clicks || generation != self.generation || row >= self.source.line_count() {
            return false;
        }
        cx.emit(EditorEvent::ToggleBreakpoint { generation, row });
        true
    }
    /// The rows of the `test` lines' run markers for this exact generation (package UXR-TEST,
    /// `ux.md` 4.8 「실행 표지」): the owner finds them in its analysis; the widget does not look
    /// for them in the text. The markers take their own column of the gutter, apart from the
    /// line numbers and the breakpoint column. Until the owner gives the rows of a newer text,
    /// they move with the edits as the breakpoints do. `Ok(false)`: another generation.
    pub fn set_run_marks(
        &mut self,
        generation: u64,
        rows: Arc<BTreeSet<usize>>,
        cx: &mut Context<Self>,
    ) -> Result<bool, GutterError> {
        if generation != self.generation {
            return Ok(false);
        }
        if rows
            .last()
            .is_some_and(|&row| row >= self.source.line_count())
        {
            return Err(GutterError::RowOutsideDocument);
        }
        if self.run_marks != rows {
            self.run_marks = rows;
            cx.notify();
        }
        Ok(true)
    }
    /// The rows of the run markers held.
    pub fn run_marks(&self) -> &BTreeSet<usize> {
        &self.run_marks
    }
    /// Gives the words of the run markers' tooltip (package UXR-RUN2, `ux.md` 4.8 「실행
    /// 표지」: the action's name and why it is off): asked with the row once, when the pointer
    /// comes onto a marker, and shown over the marker's place in the gutter. `None` from it shows
    /// no tooltip. The widget knows nothing of what the marker does.
    pub fn set_run_mark_tooltip(&mut self, words: RunMarkTooltip) {
        self.run_mark_tooltip = Some(words);
    }
    /// The run marker the pointer is over and its tooltip's words, as the owner gave them when
    /// the pointer came onto it.
    pub fn hovered_run_mark(&self) -> Option<(usize, SharedString)> {
        let (row, words) = self.hovered_run_mark.as_ref()?;
        Some((*row, words.clone()?))
    }
    /// Asks the owner again for the words of the run marker the pointer is over, when it is over
    /// one (review UXR-RUN2 F2, package UXR-FIN): the owner calls it when what its words say may
    /// have changed (a run started or ended, a choice made), so that an open tooltip says the
    /// judgment of now and not the one of when the pointer came. Nothing is asked while the
    /// pointer is over no marker; nothing changes when the words are the same.
    pub fn refresh_run_mark_tooltip(&mut self, cx: &mut Context<Self>) {
        let Some((row, shown)) = &self.hovered_run_mark else {
            return;
        };
        let row = *row;
        let words = self
            .run_mark_tooltip
            .as_ref()
            .and_then(|words| words(row, cx));
        if words != *shown {
            self.hovered_run_mark = Some((row, words));
            cx.notify();
        }
    }
    /// The pointer moved to `position`: the run marker under it, with the owner's words, when it
    /// is another than the one it was over.
    fn hover_run_mark(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let row = self.run_marker_at(position);
        if row == self.hovered_run_mark.as_ref().map(|(row, _)| *row) {
            return;
        }
        self.hovered_run_mark = row.map(|row| {
            let words = self
                .run_mark_tooltip
                .as_ref()
                .and_then(|words| words(row, cx));
            (row, words)
        });
        cx.notify();
    }
    /// The words of the breakpoint marks' tooltips by row, in the window's language, for this
    /// exact generation (package UXR-T1, `ux.md` 7.2: the word of a breakpoint turned off is in
    /// its mark's tooltip). A row without words has no tooltip. `false`: another generation,
    /// nothing changes. The owner gives them with the marks (`set_debug_gutter`).
    pub fn set_mark_words(
        &mut self,
        generation: u64,
        words: Arc<BTreeMap<usize, SharedString>>,
        cx: &mut Context<Self>,
    ) -> bool {
        if generation != self.generation {
            return false;
        }
        if self.mark_words != words {
            self.mark_words = words;
            cx.notify();
        }
        true
    }
    /// The row of the breakpoint mark the pointer is over and its tooltip's words.
    pub fn hovered_mark_words(&self) -> Option<(usize, SharedString)> {
        let row = self
            .hovered_mark
            .filter(|r| self.breakpoints.contains_key(r))?;
        Some((row, self.mark_words.get(&row)?.clone()))
    }
    /// The row of the breakpoint mark whose gutter is under `position` as last painted; not in
    /// the run marker's column.
    fn mark_at(&self, position: Point<Pixels>) -> Option<usize> {
        let gutter = self.frame.gutter.filter(|g| g.contains(&position))?;
        let left = self.run_column.map_or(gutter.left(), |(_, right)| right);
        if position.x < left {
            return None;
        }
        let row = self
            .frame
            .rows
            .iter()
            .find(|r| r.bounds.contains(&position))?
            .row;
        self.breakpoints.contains_key(&row).then_some(row)
    }
    /// The row of the run marker under `position` in the last painted gutter, when there is one.
    fn run_marker_at(&self, position: Point<Pixels>) -> Option<usize> {
        let (left, right) = self.run_column?;
        if !self.frame.gutter.is_some_and(|g| g.contains(&position))
            || position.x < left
            || position.x >= right
        {
            return None;
        }
        let row = self
            .frame
            .rows
            .iter()
            .find(|r| r.bounds.contains(&position))?
            .row;
        self.run_marks.contains(&row).then_some(row)
    }
    /// A press on the run marker of `row` as painted for `generation`, the left button's
    /// (`menu` false) or the right one's: [`RunMarkerPressed`] when `row` has a marker of this
    /// generation's text; `false` otherwise.
    pub fn press_run_marker(
        &self,
        generation: u64,
        row: usize,
        menu: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if generation != self.generation || !self.run_marks.contains(&row) {
            return false;
        }
        cx.emit(RunMarkerPressed {
            generation,
            row,
            menu,
        });
        true
    }
    pub fn set_debug_gutter(
        &mut self,
        generation: u64,
        breakpoints: Arc<BTreeMap<usize, GutterMark>>,
        position: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Result<bool, GutterError> {
        if generation != self.generation {
            return Ok(false);
        }
        let rows = self.source.line_count();
        if position.is_some_and(|row| row >= rows)
            || breakpoints
                .last_key_value()
                .is_some_and(|(&row, _)| row >= rows)
        {
            return Err(GutterError::RowOutsideDocument);
        }
        if !Arc::ptr_eq(&self.breakpoints, &breakpoints)
            && breakpoints
                .values()
                .any(|mark| *mark == GutterMark::Position)
        {
            return Err(GutterError::InvalidBreakpoint);
        }
        self.breakpoints = breakpoints;
        self.debug_position = position;
        cx.notify();
        Ok(true)
    }

    /// Contract 28 (`hbs_ui.md` 28.2 to 28.5): the decorations to draw for `generation`, made
    /// by the owner with [`Decorations::new`] over the text of that generation. `Ok(true)`:
    /// taken, in place of the ones held and of the edits remembered since; `Ok(false)`:
    /// another generation, nothing changes. The widget checks nothing else (`new` did).
    pub fn set_decorations(
        &mut self,
        generation: u64,
        decorations: Decorations,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if generation != self.generation {
            return Ok(false);
        }
        self.held = Some(Held::new(decorations));
        cx.notify();
        Ok(true)
    }
    /// Contract 28 (`hbs_ui.md` 28.6): shows `menu` for `generation` at its anchor, in place
    /// of a menu shown, with its first item active; or closes the menu with `None`, without
    /// an event. Checked in this order: another generation is `Ok(false)` and nothing changes;
    /// more than [`MENU_ITEMS_MAX`] items is `Err(TooManyItems)`, no item `Err(EmptyMenu)`, an
    /// anchor that is not a caret place `Err(MenuAnchor)`. Also taken while composing. The
    /// menu takes no focus.
    pub fn set_menu(
        &mut self,
        generation: u64,
        menu: Option<EditorMenu>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if generation != self.generation {
            return Ok(false);
        }
        let Some(menu) = menu else {
            self.menu = None;
            cx.notify();
            return Ok(true);
        };
        self.show_menu(generation, menu, Arc::from([]), cx)
    }

    /// Shows `menu` after the checks of `set_menu` (28.6) at the current generation, with the
    /// items `unavailable` marks as ones that cannot be chosen (28.18).
    fn show_menu(
        &mut self,
        generation: u64,
        menu: EditorMenu,
        unavailable: Arc<[bool]>,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if menu.items.len() > MENU_ITEMS_MAX {
            return Err(EditorError::TooManyItems);
        }
        if menu.items.is_empty() {
            return Err(EditorError::EmptyMenu);
        }
        if !text::is_caret_place(self.source.as_ref(), menu.anchor) {
            return Err(EditorError::MenuAnchor);
        }
        let mut shown = Shown {
            anchor: menu.anchor,
            generation,
            active: 0,
            menu,
            unavailable,
        };
        shown.active = shown.first_available();
        let active = shown.active;
        self.menu = Some(shown);
        self.menu_scroll.scroll_to_item(active, ScrollStrategy::Top);
        cx.notify();
        Ok(true)
    }
    /// Contract 28: the menu shown, as the owner gave it (its `anchor` too, also after typed
    /// text moved the place the menu is drawn at).
    pub fn menu(&self) -> Option<&EditorMenu> {
        self.menu.as_ref().map(|shown| &shown.menu)
    }

    fn set_selection_internal(&mut self, selection: Selection, cx: &mut Context<Self>) {
        self.change_selection(selection, true, cx);
    }

    /// Takes `selection`. A change closes the menu when `closes` (28.6: every change of the
    /// selection but the one of an accepted typed text).
    fn change_selection(&mut self, selection: Selection, closes: bool, cx: &mut Context<Self>) {
        if self.selection != selection {
            if closes {
                self.dismiss_menu(cx);
            }
            self.selection = selection;
            cx.emit(EditorEvent::SelectionChanged(selection));
        }
        cx.notify();
    }

    /// Closes the menu with `MenuDismissed` when one is shown.
    fn dismiss_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.emit(EditorEvent::MenuDismissed);
            cx.notify();
        }
    }

    /// One action of the menu's key table, or of a press on a row (28.6).
    fn menu_action(&mut self, action: MenuAction, cx: &mut Context<Self>) {
        match action {
            MenuAction::Accept => {
                // An item that cannot be chosen is not accepted: the menu stays (28.18).
                if self
                    .menu
                    .as_ref()
                    .is_some_and(|shown| shown.available(shown.active))
                    && let Some(shown) = self.menu.take()
                {
                    cx.emit(EditorEvent::MenuAccepted {
                        generation: shown.generation,
                        purpose: shown.menu.purpose,
                        index: shown.active,
                    });
                }
            }
            MenuAction::Dismiss => self.dismiss_menu(cx),
            MenuAction::Next | MenuAction::Previous | MenuAction::First | MenuAction::Last => {
                if let Some(shown) = &mut self.menu
                    && let Some(active) = shown.moved(action)
                {
                    shown.active = active;
                    self.menu_scroll
                        .scroll_to_item(active, ScrollStrategy::Nearest);
                }
            }
        }
        cx.notify();
    }

    /// A press on the row `index` of the menu: the item becomes active; a second press of a
    /// double press accepts it ([출발점], 28.6). In a context menu one press accepts an item
    /// that can be chosen, and a press on one that cannot does nothing (28.18).
    fn menu_press(&mut self, index: usize, clicks: usize, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.menu else {
            return;
        };
        if !shown.available(index) {
            return;
        }
        shown.active = index;
        if clicks >= 2 || shown.menu.purpose == MenuPurpose::Context {
            self.menu_action(MenuAction::Accept, cx);
        }
        cx.notify();
    }

    /// After a request the host applied: a completion menu follows typed text (its anchor
    /// moves as an end of the selection does in 46.9, and an edit over it closes it); every
    /// other edit, and typed text with a quick-fix menu, closes the menu. Returns whether a
    /// menu is still shown.
    fn menu_after_edit(&mut self, edits: &[TextEdit], typed: bool, cx: &mut Context<Self>) -> bool {
        let follows = typed
            && self
                .menu
                .as_ref()
                .is_some_and(|shown| shown.menu.purpose == MenuPurpose::Completion);
        let Some(at) = self
            .menu
            .as_ref()
            .filter(|_| follows)
            .map(|shown| shown.anchor)
        else {
            self.dismiss_menu(cx);
            return false;
        };
        // The edits are ascending in the text before them; `growth` is the change of length
        // of the ones wholly before the anchor.
        let mut growth: isize = 0;
        let mut landed: Option<Option<usize>> = None;
        for edit in edits {
            let range = &edit.range;
            let inserted = edit.text.len();
            if at < range.start {
                break;
            }
            if at > range.end {
                growth += inserted as isize - range.len() as isize;
                continue;
            }
            landed = Some(if range.start < at && at < range.end {
                // The edit replaced the anchor's place.
                None
            } else {
                // The end of the inserted text, as `Replaced` moves an end of the selection.
                (range.start + inserted).checked_add_signed(growth)
            });
            break;
        }
        let anchor = landed.unwrap_or_else(|| at.checked_add_signed(growth));
        match (anchor, &mut self.menu) {
            (Some(at), Some(shown)) => {
                shown.anchor = at;
                true
            }
            _ => {
                self.dismiss_menu(cx);
                false
            }
        }
    }

    /// Takes a new source: the generation rises, row layouts and matches of the old one go.
    /// Contract 28: the decorations remember `shift` (the bytes the change replaced) or, with
    /// `None` or above the bound of remembered edits, are dropped (28.5).
    fn take_source(
        &mut self,
        source: Rc<dyn EditorSource>,
        shift: Option<Shift>,
        cx: &mut Context<Self>,
    ) {
        if let Some(held) = &mut self.held
            && !shift.is_some_and(|shift| held.remember(shift))
        {
            self.held = None;
        }
        // The gutter's marks move with the edit, as the decorations do, until the owner gives
        // the marks of the new text (FR-UXA-31): a row above the edit stays, a row below it
        // moves by the lines the edit added or took, and the edit's first row keeps its mark.
        // A mark inside the replaced rows goes; without a shift every mark goes.
        let rows = shift.and_then(|shift| {
            let first = self.source.line_at(shift.start)?;
            let last = self.source.line_at(shift.old_end)?;
            let new_last = source.line_at(shift.new_end)?;
            let delta = isize::try_from(new_last).ok()? - isize::try_from(last).ok()?;
            Some((first, last, delta, source.line_count()))
        });
        let moved = |row: usize| -> Option<usize> {
            let (first, last, delta, count) = rows?;
            let row = if row <= first {
                row
            } else if row > last {
                row.checked_add_signed(delta)?
            } else {
                return None;
            };
            (row < count).then_some(row)
        };
        self.breakpoints = Arc::new(
            self.breakpoints
                .iter()
                .filter_map(|(&row, &mark)| Some((moved(row)?, mark)))
                .collect(),
        );
        self.mark_words = Arc::new(
            self.mark_words
                .iter()
                .filter_map(|(&row, words)| Some((moved(row)?, words.clone())))
                .collect(),
        );
        self.debug_position = self.debug_position.and_then(moved);
        self.run_marks = Arc::new(
            self.run_marks
                .iter()
                .filter_map(|&row| moved(row))
                .collect(),
        );
        self.source = source;
        self.generation += 1;
        self.view.rows.clear();
        self.search(cx);
        cx.notify();
    }

    /// Sends a plan to the host; `true` when it applied it (46.4).
    fn send(&mut self, plan: Plan, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let continues = self.continues(&plan);
        let request = EditRequest {
            edits: plan.edits,
            kind: plan.kind,
            continues,
            selection_after: plan.selection_after,
            line_move: plan.line_move,
        };
        let host = self.host.clone();
        match host.edit(&request, window, cx) {
            Some(source) => {
                // Contract 28: the widget's own typed text keeps a completion menu and may ask
                // for completions; every other edit, the owner's ones too, closes the menu
                // (28.6). The decorations remember the bytes the request replaced (28.5).
                let typed =
                    !plan.owner && matches!(request.kind, EditKind::Typing | EditKind::Composition);
                let kept = self.menu_after_edit(&request.edits, typed, cx);
                let shift = Shift::covering(
                    request
                        .edits
                        .iter()
                        .map(|edit| (edit.range.clone(), edit.text.len())),
                );
                self.take_source(source, shift, cx);
                self.run = match (request.kind, plan.one_scalar) {
                    (EditKind::Typing | EditKind::Composition, _) => Some(Run::Insert {
                        end: request.selection_after.head,
                    }),
                    (EditKind::Delete, Some(backward)) => Some(Run::Delete {
                        backward,
                        caret: request.selection_after.head,
                    }),
                    _ => None,
                };
                self.preferred_x = None;
                self.change_selection(request.selection_after, !kept, cx);
                self.reveal = Some(Reveal::Caret);
                // Typed text, a committed composition too, that put in one scalar of the
                // trigger set asks for completions (28.6); a composing string never comes
                // here (46.10).
                if typed
                    && let [edit] = request.edits.as_slice()
                    && is_trigger(&edit.text)
                {
                    cx.emit(EditorEvent::CompletionRequested {
                        generation: self.generation,
                        offset: self.selection.head,
                        typed: true,
                    });
                }
                true
            }
            None => {
                self.run = None;
                cx.emit(EditorEvent::Rejected(EditorError::Refused));
                false
            }
        }
    }

    fn continues(&self, plan: &Plan) -> bool {
        let single = |at: usize| matches!(plan.edits.as_slice(), [edit] if edit.range == (at..at));
        match (self.run, plan.kind) {
            (Some(Run::Insert { end }), EditKind::Typing | EditKind::Composition) => single(end),
            (Some(Run::BeforeComposition { caret }), EditKind::Composition) => single(caret),
            (Some(Run::Delete { backward, caret }), EditKind::Delete) => {
                plan.one_scalar == Some(backward) && caret == self.selection.head
            }
            _ => false,
        }
    }

    fn send_plan(&mut self, plan: Option<Plan>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(plan) = plan {
            self.send(plan, window, cx);
        }
    }

    /// One action of a key table (46.6, 46.7, 46.11). `from_field`: a find field has focus.
    fn act(
        &mut self,
        action: EditorAction,
        from_field: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        use EditorAction as A;
        let source = self.source.clone();
        let source = source.as_ref();
        let selection = self.selection;
        match action {
            A::Move(motion) => self.motion(motion, false, window, cx),
            A::Select(motion) => self.motion(motion, true, window, cx),
            A::SelectAll => {
                self.run = None;
                self.preferred_x = None;
                self.set_selection_internal(rules::select_all(source), cx);
                self.reveal = Some(Reveal::Caret);
            }
            A::DeleteBackward => self.send_plan(rules::delete(source, selection, true), window, cx),
            A::DeleteForward => self.send_plan(rules::delete(source, selection, false), window, cx),
            A::DeleteToPreviousWordStart => {
                self.send_plan(rules::delete_word(source, selection, true), window, cx)
            }
            A::DeleteToNextWordEnd => {
                self.send_plan(rules::delete_word(source, selection, false), window, cx)
            }
            A::InsertLineBreak => {
                let plan = rules::line_break(source, &self.options, selection);
                self.send_plan(plan, window, cx)
            }
            A::Tab => {
                let plan = if selection.is_empty() {
                    rules::tab_spaces(source, &self.options, selection.head)
                } else {
                    rules::indent(source, &self.options, selection)
                };
                self.send_plan(plan, window, cx)
            }
            A::Indent => {
                let plan = rules::indent(source, &self.options, selection);
                self.send_plan(plan, window, cx)
            }
            A::Backtab | A::Outdent => {
                let plan = rules::outdent(source, &self.options, selection);
                self.send_plan(plan, window, cx)
            }
            A::ToggleComment => {
                let plan = rules::toggle_comment(source, &self.options, selection)?;
                self.send_plan(plan, window, cx)
            }
            A::MoveLinesUp | A::MoveLinesDown => {
                let plan = rules::move_lines(source, selection, action == A::MoveLinesUp);
                self.send_plan(plan, window, cx)
            }
            A::DuplicateLinesUp | A::DuplicateLinesDown => {
                let up = action == A::DuplicateLinesUp;
                let plan = rules::duplicate_lines(source, &self.options, selection, up);
                self.send_plan(plan, window, cx)
            }
            A::Cut | A::Copy => {
                let range = selection.range();
                if range.is_empty() {
                    return Ok(());
                }
                let text = text::text_of(source, range.clone());
                if text.contains('\u{0}') {
                    return Err(EditorError::ClipboardNul);
                }
                if action == A::Copy {
                    crate::clipboard::write_text(text, cx);
                } else if let Some(plan) = rules::replace(source, range, "", EditKind::Cut)
                    && self.send(plan, window, cx)
                {
                    crate::clipboard::write_text(text, cx);
                }
            }
            A::Paste => {
                if let Some(clipboard) = crate::clipboard::paste_text(cx) {
                    let plan = rules::paste(source, &self.options, selection, &clipboard);
                    self.send_plan(plan, window, cx);
                }
            }
            A::Undo | A::Redo => {
                let step = if action == A::Undo {
                    HistoryStep::Undo
                } else {
                    HistoryStep::Redo
                };
                let host = self.host.clone();
                if let Some(reply) = host.history(step, window, cx) {
                    let caret = snap_to_caret_place(reply.source.as_ref(), reply.changed.end);
                    // Contract 28: a history step is another edit: it closes the menu, and the
                    // decorations remember the range it changed (28.5, 28.6).
                    self.dismiss_menu(cx);
                    let shift =
                        history_shift(self.source.len(), reply.source.len(), reply.changed.clone());
                    self.take_source(reply.source, shift, cx);
                    self.run = None;
                    self.preferred_x = None;
                    self.set_selection_internal(Selection::caret(caret), cx);
                    self.reveal = Some(Reveal::Caret);
                }
            }
            A::OpenFind => self.open_find(false, from_field, window, cx),
            A::OpenReplace => self.open_find(true, from_field, window, cx),
            A::ToggleReplace => {
                if self.find.shown {
                    self.find.replace = !self.find.replace;
                    let field = usize::from(self.find.replace);
                    self.focus_field(field, window, cx);
                }
            }
            A::FindNext | A::FindPrevious => self.step_match(action == A::FindNext, cx),
            A::ToggleFindCase => {
                if self.find.shown {
                    self.find.case_sensitive = !self.find.case_sensitive;
                    self.search(cx);
                }
            }
            A::ReplaceActive | A::ReplaceAll => self.request_replace(action == A::ReplaceAll, cx),
            A::FocusText => window.focus(&self.focus, cx),
            A::CloseFind => {
                if self.find.shown {
                    self.find.shown = false;
                    self.find.replace = false;
                    self.find.request = None;
                    self.find.drop_matches();
                    window.focus(&self.focus, cx);
                    cx.emit(EditorEvent::FindClosed);
                }
            }
            // Contract 28 (28.7): the four language actions.
            A::ShowCompletions => cx.emit(EditorEvent::CompletionRequested {
                generation: self.generation,
                offset: selection.head,
                typed: false,
            }),
            A::ShowQuickFixes => {
                let mark = self.held.as_ref().and_then(|held| {
                    let marks = held.decorations.marks();
                    held.under(selection.head)
                        .into_iter()
                        .find(|&index| marks.get(index).is_some_and(|mark| mark.has_fix))
                });
                let Some(mark) = mark else {
                    return Err(EditorError::NoFixUnderCaret);
                };
                cx.emit(EditorEvent::QuickFixRequested {
                    generation: self.generation,
                    mark,
                });
            }
            A::NextDiagnostic | A::PreviousDiagnostic => {
                let forward = action == A::NextDiagnostic;
                let target = self
                    .held
                    .as_ref()
                    .and_then(|held| held.step(selection.head, forward));
                if let Some(target) = target {
                    let caret = snap_to_caret_place(source, target);
                    self.run = None;
                    self.preferred_x = None;
                    self.set_selection_internal(Selection::caret(caret), cx);
                    self.reveal = Some(Reveal::Caret);
                }
            }
            // Package FX-AUTH (28.18): the menu opens at the caret, which is shown first.
            A::OpenContextMenu => {
                self.reveal = Some(Reveal::Caret);
                cx.emit(LineMenuRequest {
                    generation: self.generation,
                    offset: selection.head,
                });
            }
        }
        cx.notify();
        Ok(())
    }

    /// Caret motions and selection extensions (46.7).
    fn motion(
        &mut self,
        motion: Motion,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self.source.clone();
        let source = source.as_ref();
        let selection = self.selection;
        let head = selection.head;
        let row = text::row_of(source, head);
        let vertical = matches!(
            motion,
            Motion::Up | Motion::Down | Motion::PageUp | Motion::PageDown
        );
        let target = match motion {
            Motion::Left if !extend && !selection.is_empty() => selection.range().start,
            Motion::Right if !extend && !selection.is_empty() => selection.range().end,
            Motion::Left => text::previous_place(source, head),
            Motion::Right => text::next_place(source, head),
            Motion::PreviousWordStart => text::previous_word_start(source, head),
            Motion::NextWordEnd => text::next_word_end(source, head),
            Motion::LineStart => text::row_start(source, row),
            Motion::LineEnd => text::row_end(source, row),
            Motion::DocumentStart => text::first_offset(source),
            Motion::DocumentEnd => source.len(),
            Motion::Up | Motion::Down | Motion::PageUp | Motion::PageDown => {
                let rows = match motion {
                    Motion::PageUp | Motion::PageDown => self.view.page_rows(),
                    _ => 1,
                };
                let down = matches!(motion, Motion::Down | Motion::PageDown);
                self.vertical_target(row, rows, down, window, cx)
            }
        };
        if !vertical {
            self.preferred_x = None;
        }
        let selection = if extend {
            Selection {
                anchor: selection.anchor,
                head: target,
            }
        } else {
            Selection::caret(target)
        };
        self.run = None;
        self.set_selection_internal(selection, cx);
        self.reveal = Some(Reveal::Caret);
    }

    /// The offset `rows` rows up or down at the kept horizontal position (A1.5).
    fn vertical_target(
        &mut self,
        row: usize,
        rows: usize,
        down: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let source = self.source.clone();
        let source = source.as_ref();
        let last = text::total_rows(source).saturating_sub(1);
        let head = self.selection.head;
        let x = match self.preferred_x {
            Some(x) => x,
            None => {
                let local = head - text::row_start(source, row);
                self.row_layout(row, window, cx).x_for(local)
            }
        };
        self.preferred_x = Some(x);
        if !down && row == 0 {
            return text::row_start(source, 0);
        }
        if down && row >= last {
            return text::row_end(source, last);
        }
        let target = if down {
            (row + rows).min(last)
        } else {
            row.saturating_sub(rows)
        };
        text::row_start(source, target) + self.row_layout(target, window, cx).offset_for(x)
    }

    /// The layout of a source row: from the last paint when it holds it, else made now.
    fn row_layout(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) -> RowLayout {
        if let Some(cached) = self.view.cached(row)
            && cached.composing.is_none()
        {
            return cached.layout.clone();
        }
        let metrics = self.metrics(window, cx);
        let text = text::row_text(self.source.as_ref(), row);
        RowLayout::new(
            text,
            metrics.font_size,
            metrics.tab,
            metrics.foreground,
            metrics.muted,
            &[],
            window,
        )
    }

    /// The metrics of the content font, made again after a change of appearance.
    fn metrics(&mut self, window: &mut Window, cx: &App) -> Metrics {
        let style = self.appearance.read(cx).snapshot();
        let font_size = px(style.metrics.content_font_size());
        if let Some(metrics) = self.view.metrics
            && metrics.font_size == font_size
            && metrics.theme == style.theme
            && metrics.ui == style.metrics
        {
            return metrics;
        }
        let measure = |text: &str| {
            window
                .text_system()
                .shape_line(
                    SharedString::from(text.to_owned()),
                    font_size,
                    &[TextRun {
                        len: text.len(),
                        font: font(CODE_FONT_FAMILY),
                        color: style.theme.color(Token::EditorForeground),
                        ..Default::default()
                    }],
                    None,
                )
                .width()
        };
        let space = measure(" ");
        let metrics = Metrics {
            font_size,
            ui: style.metrics,
            theme: style.theme,
            row_height: font_size * 1.5,
            space,
            digit: measure("0"),
            tab: space * EDITOR_TAB_COLUMNS as f32,
            padding: px(style.metrics.padding()),
            foreground: style.theme.color(Token::EditorForeground),
            muted: style.theme.color(Token::TextMuted),
        };
        self.view.metrics = Some(metrics);
        self.view.rows.clear();
        self.view.content_right = px(0.);
        metrics
    }

    /// A row offset of the drawn row text: the source offset itself, or on the composing row
    /// the offset in the buffer text with the composing string in place.
    fn display_offset(&self, row: usize, offset: usize) -> Option<usize> {
        let source = self.source.as_ref();
        let start = text::row_start(source, row);
        let local = offset.checked_sub(start)?;
        match &self.composition {
            Some(composing) if composing.row_start == start => {
                let place = composing.source_range();
                let mark = composing.mark.clone();
                Some(if offset <= place.start {
                    local
                } else if offset >= place.end {
                    local - place.len() + mark.len()
                } else {
                    mark.end
                })
            }
            _ => Some(local),
        }
    }

    fn open_find(
        &mut self,
        replace: bool,
        from_field: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from_field && !replace {
            self.focus_field(0, window, cx);
            return;
        }
        let was_shown = self.find.shown;
        self.find.shown = true;
        if replace {
            self.find.replace = true;
        }
        let source = self.source.as_ref();
        let range = self.selection.range();
        let seed = if !range.is_empty()
            && text::row_of(source, range.start) == text::row_of(source, range.end)
        {
            Some(text::text_of(source, range))
        } else {
            let word = text::word_at(source, self.selection.head);
            (!word.is_empty()).then(|| text::text_of(source, word))
        };
        if let Some(seed) = seed
            && seed != self.find.query.as_ref()
        {
            let query = self.find_inputs[0].clone();
            let taken = query.update(cx, |input, cx| input.set_value(&seed, window, cx));
            if taken.is_ok() {
                self.find.query = seed.into();
            }
        }
        let field = usize::from(replace && was_shown);
        self.focus_field(field, window, cx);
        self.search(cx);
    }

    fn focus_field(&mut self, field: usize, window: &mut Window, cx: &mut Context<Self>) {
        let handle = self.find_inputs[field].read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    }

    /// Asks for a search when the bar is shown and the query, the case option or the
    /// generation changed; the matches of an older request go at once (46.11).
    fn search(&mut self, cx: &mut Context<Self>) {
        if !self.find.shown {
            return;
        }
        if self.find.query.is_empty() {
            self.find.request = None;
            self.find.drop_matches();
            return;
        }
        let request = FindRequest {
            generation: self.generation,
            query: self.find.query.clone(),
            case_sensitive: self.find.case_sensitive,
        };
        if self.find.request.as_ref() != Some(&request) {
            self.find.drop_matches();
            self.find.request = Some(request.clone());
            cx.emit(EditorEvent::FindRequested(request));
        }
    }

    fn step_match(&mut self, forward: bool, cx: &mut Context<Self>) {
        let count = self.find.matches.len();
        if !self.find.shown || count == 0 {
            return;
        }
        self.find.active = if forward {
            (self.find.active + 1) % count
        } else {
            (self.find.active + count - 1) % count
        };
        let range = self.find.matches[self.find.active].clone();
        self.run = None;
        self.preferred_x = None;
        self.set_selection_internal(
            Selection {
                anchor: range.start,
                head: range.end,
            },
            cx,
        );
        self.reveal = Some(Reveal::Range(range));
    }

    fn request_replace(&mut self, all: bool, cx: &mut Context<Self>) {
        if !matches!(self.find.status(), FindStatus::Matches { .. }) {
            return;
        }
        let Some(find) = self.find.request.clone() else {
            return;
        };
        let scope = if all {
            ReplaceScope::All
        } else {
            ReplaceScope::Active(self.find.matches[self.find.active].clone())
        };
        let replacement = SharedString::from(self.find_inputs[1].read(cx).value().to_owned());
        cx.emit(EditorEvent::ReplaceRequested(ReplaceRequest {
            find,
            replacement,
            scope,
        }));
    }

    /// Commits the composing string as it stands (unmark, focus loss, deactivation, the end of
    /// a handover, `commit_composition`). A second call finds nothing to commit.
    fn commit_local(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(composing) = self.composition.take() else {
            return;
        };
        let place = composing.source_range();
        let mut committed = composing.buffer.clone();
        committed.unmark();
        let inserted = composing.text.clone();
        let selection_after = Selection {
            anchor: composing.row_start + committed.anchor(),
            head: composing.row_start + committed.caret(),
        };
        self.send_commit(place, inserted, selection_after, window, cx);
        cx.notify();
    }

    /// Sends the end of a composition: one `Composition` request, a `Delete` request when the
    /// composition ended empty over selected text, nothing when it replaced nothing with
    /// nothing (46.10).
    fn send_commit(
        &mut self,
        place: Range<usize>,
        inserted: String,
        selection_after: Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if place.is_empty() && inserted.is_empty() {
            return;
        }
        let kind = if inserted.is_empty() {
            EditKind::Delete
        } else {
            EditKind::Composition
        };
        let edits = vec![TextEdit {
            range: place,
            text: inserted.into(),
        }];
        self.send(
            Plan {
                edits,
                kind,
                selection_after,
                one_scalar: None,
                line_move: None,
                owner: false,
            },
            window,
            cx,
        );
    }

    fn finish_handoff(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AfterComposition> {
        self.handoff_scheduled = false;
        let action = self.pending.take()?;
        self.commit_local(window, cx);
        Some(action)
    }

    /// The raw key of the text while it composes or a focus handover is pending (46.10): the
    /// keys of a composition go the native way; only `tab` and `shift-tab` are taken, to commit
    /// through the handover and stay. Every other key of the text is a registered binding's
    /// ([`DocumentEditor::text_action`]; package KEY-G3).
    fn text_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if (self.composition.is_some() || self.pending.is_some())
            && (keystroke_is("tab", keystroke) || keystroke_is("shift-tab", keystroke))
        {
            self.request_handoff(Box::new(|_, _| {}), cx);
            cx.stop_propagation();
        }
    }

    /// A registered key of `Editor` or `EditorMenu` while the text has focus (`hbs_ui.md`
    /// KEY-C 3, 46.6, 28.6; package KEY-G3). The action goes on to the next binding, and then to
    /// the raw key listeners, unchanged, when the widget does not take it: while the text
    /// composes or a focus handover is pending, a menu action without a menu, and the four
    /// actions that act only while the find bar is shown when it is hidden. The kit's protection
    /// keeps an application binding of the same keys from running there (`replace_key_bindings`).
    fn text_action(
        &mut self,
        action: &RunEditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.composition.is_some() || self.pending.is_some() {
            cx.propagate();
            return;
        }
        match action.action {
            EditorKey::Menu(menu) => {
                if self.menu.is_some() {
                    self.menu_action(menu, cx);
                } else {
                    cx.propagate();
                }
            }
            EditorKey::Editor(action) => {
                if needs_bar(action) && !self.find.shown {
                    cx.propagate();
                    return;
                }
                if let Err(error) = self.act(action, false, window, cx) {
                    cx.emit(EditorEvent::Rejected(error));
                }
            }
        }
    }

    /// A registered key of `FindBar`, `FindQuery` or `FindReplacement` while a find field has
    /// focus (`hbs_ui.md` KEY-C 3, 46.6; package KEY-G3). Its binding is on the field's own
    /// element beside `HbsTextInput`, so it runs before the field's own keys; not while the field
    /// composes or a focus handover is pending (the action then goes on unchanged).
    fn bar_action(
        &mut self,
        action: &RunEditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = self
            .find_inputs
            .iter()
            .position(|input| input.read(cx).focus_handle(cx).is_focused(window));
        let (Some(index), EditorKey::Editor(action)) = (focused, action.action) else {
            cx.propagate();
            return;
        };
        if self.find_inputs[index].read(cx).blocks_composite_keys() {
            cx.propagate();
            return;
        }
        if let Err(error) = self.act(action, true, window, cx) {
            cx.emit(EditorEvent::Rejected(error));
        }
    }

    /// The source offset under a window point, from the geometry of the last paint.
    fn offset_at(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let metrics = self.view.metrics?;
        let text_bounds = self.view.text?;
        let source = self.source.clone();
        let source = source.as_ref();
        let rows = text::total_rows(source);
        let y = position.y - self.view.origin.y;
        let row = ((y / metrics.row_height).floor().max(0.) as usize).min(rows.saturating_sub(1));
        let x = position.x.max(text_bounds.left()) - self.view.origin.x;
        Some(text::row_start(source, row) + self.row_layout(row, window, cx).offset_for(x))
    }

    fn place_pointer(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        clicks: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(offset) = self.offset_at(position, window, cx) {
            let selection = if clicks >= 2 {
                let run = text::run_at(self.source.as_ref(), offset);
                Selection {
                    anchor: run.start,
                    head: run.end,
                }
            } else if extend {
                Selection {
                    anchor: self.selection.anchor,
                    head: offset,
                }
            } else {
                Selection::caret(offset)
            };
            self.run = None;
            self.preferred_x = None;
            self.set_selection_internal(selection, cx);
        }
        window.focus(&self.focus, cx);
        input_focus::register_input(window, cx.weak_entity(), cx);
    }

    /// A press of the right button on the text (28.18): the caret moves to the place under the
    /// pointer unless that place is inside a selection that is not empty (the selection stays,
    /// so that its cut and copy can be chosen), the text takes the focus, and the owner is asked
    /// for the context menu there. Nothing happens while this text or another field composes.
    fn line_menu(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Defeat track_focus's immediate focus, as a press of the left button does (T004 G10).
        window.prevent_default();
        // The right button on a run marker asks for the marker's menu, not the text's.
        if let (Some(row), Some(generation)) =
            (self.run_marker_at(event.position), self.painted_gutter)
        {
            self.press_run_marker(generation, row, true, cx);
            return;
        }
        if self.composition.is_some() || self.pending.is_some() {
            return;
        }
        if input_focus::active_input(window, cx, Some(cx.entity_id()))
            .is_some_and(|other| other.blocks(cx))
        {
            return;
        }
        // The right button on a breakpoint's mark asks for that line's menu; the caret stays.
        if self.gutter_clicks
            && let (Some(row), Some(generation)) =
                (self.mark_at(event.position), self.painted_gutter)
        {
            window.focus(&self.focus, cx);
            input_focus::register_input(window, cx.weak_entity(), cx);
            cx.emit(GutterMenuRequest { generation, row });
            return;
        }
        let Some(offset) = self.offset_at(event.position, window, cx) else {
            return;
        };
        let range = self.selection.range();
        if range.is_empty() || offset < range.start || offset > range.end {
            self.run = None;
            self.preferred_x = None;
            self.set_selection_internal(Selection::caret(offset), cx);
        }
        window.focus(&self.focus, cx);
        input_focus::register_input(window, cx.weak_entity(), cx);
        cx.emit(LineMenuRequest {
            generation: self.generation,
            offset,
        });
    }
    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Defeat track_focus's immediate focus, so that a composition elsewhere is committed
        // first (T004 G10).
        window.prevent_default();
        let position = event.position;
        // A press on a run marker runs its test (package UXR-TEST), before the breakpoint
        // column's press.
        if let (Some(row), Some(generation)) = (self.run_marker_at(position), self.painted_gutter) {
            if event.click_count == 1 {
                self.press_run_marker(generation, row, false, cx);
            }
            return;
        }
        if self.gutter_clicks && self.frame.gutter.is_some_and(|g| g.contains(&position)) {
            if event.click_count == 1
                && let Some(generation) = self.painted_gutter
                && let Some(row) = self
                    .frame
                    .rows
                    .iter()
                    .find(|r| r.bounds.contains(&position))
            {
                self.request_gutter_breakpoint(generation, row.row, cx);
            }
            return;
        }

        let extend = event.modifiers.shift;
        let clicks = event.click_count;
        self.dragging = true;
        let target = cx.entity();
        let action: AfterComposition = Box::new(move |window, cx| {
            target.update(cx, |editor, cx| {
                editor.place_pointer(position, extend, clicks, window, cx)
            });
        });
        if self.composition.is_some() || self.pending.is_some() {
            self.request_handoff(action, cx);
        } else if let Some(other) = input_focus::active_input(window, cx, Some(cx.entity_id()))
            && other.blocks(cx)
        {
            other.request(action, cx);
        } else {
            self.place_pointer(position, extend, clicks, window, cx);
        }
    }

    pub(super) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hover_run_mark(event.position, cx);
        let mark = self.mark_at(event.position);
        if mark != self.hovered_mark {
            self.hovered_mark = mark;
            cx.notify();
        }
        if self.dragging
            && event.pressed_button == Some(MouseButton::Left)
            && self.composition.is_none()
            && self.pending.is_none()
            && self.focus.is_focused(window)
            && let Some(offset) = self.offset_at(event.position, window, cx)
        {
            let selection = Selection {
                anchor: self.selection.anchor,
                head: offset,
            };
            self.run = None;
            self.preferred_x = None;
            self.set_selection_internal(selection, cx);
            // A drag past the edge scrolls only on this event: no timer (PF-4).
            self.reveal = Some(Reveal::Pointer);
        }
    }
}

/// `offset` when it is a caret place of `source`; else the nearest place before it (after the
/// byte order mark at least).
fn snap_to_caret_place(source: &dyn EditorSource, offset: usize) -> usize {
    let first = text::first_offset(source);
    let mut at = offset.clamp(first, source.len());
    while at > first && !text::is_caret_place(source, at) {
        at -= 1;
    }
    at
}

/// The shift of a history step (contract 28, 28.5): the host names the changed range of the
/// new text; the text around it is the same, so the replaced range of the old text ends where
/// the old text's length puts it. `None` when the reply does not fit the two lengths.
fn history_shift(old_len: usize, new_len: usize, changed: Range<usize>) -> Option<Shift> {
    if changed.start > changed.end || changed.end > new_len {
        return None;
    }
    let old_end = (changed.end + old_len).checked_sub(new_len)?;
    (changed.start <= old_end && old_end <= old_len).then_some(Shift {
        start: changed.start,
        old_end,
        new_end: changed.end,
    })
}

/// The composition again over a new source whose change lies wholly before or after it:
/// the same composing string over the same original text at its shifted place. `None` when
/// the row no longer holds that text there.
fn recompose(
    composing: &Composing,
    source: &dyn EditorSource,
    place: Range<usize>,
    shift: isize,
) -> Option<Composing> {
    let start = place.start.saturating_add_signed(shift);
    let end = place.end.saturating_add_signed(shift);
    let row = text::row_of(source, start);
    let row_start = text::row_start(source, row);
    let row_text = text::row_text(source, row);
    let local = start.checked_sub(row_start)?..end.checked_sub(row_start)?;
    if row_text.get(local.clone())? != composing.buffer.mark_original()? {
        return None;
    }
    let mark = composing.mark.clone();
    let caret = composing.buffer.caret().clamp(mark.start, mark.end) - mark.start;
    let anchor = composing.buffer.anchor().clamp(mark.start, mark.end) - mark.start;
    let utf16 = |bytes: usize| {
        composing
            .text
            .get(..bytes)
            .map(|before| before.encode_utf16().count())
    };
    let selected = utf16(anchor.min(caret))?..utf16(anchor.max(caret))?;
    let mut buffer = InputBuffer::load_row(row_text, local.start, local.end);
    buffer.mark(None, &composing.text, Some(selected)).ok()?;
    Composing::new(buffer, row_start)
}

impl Render for DocumentEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        element::render(self, window, cx)
    }
}
