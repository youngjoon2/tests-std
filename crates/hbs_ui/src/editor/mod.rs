//! The document editor widget with its find-and-replace bar (contract 46; S1-CG plan 3.1).
//!
//! The widget is a controlled part without a text model of its own: it takes a read-only
//! [`EditorSource`] and asks an [`EditorHost`] for every change (plan 2.2). It owns the caret,
//! the selection, the scroll position, the composing string and the find bar state.
//!
//! Skeleton of contract 46 (plan G-1): value types, constants, key tables, fixed strings, the
//! constructor and the accessors work; the methods that need the widget's body answer
//! [`EditorError::NotInThisStage`], `render` draws only that error's text, and the input
//! handler rejects every change with it. Package S1-G1a fills the body.
use crate::{InputError, InputTextStyle, TextInput, UiAppearance, focus_handle, theme::Token};
use gpui::{
    App, Bounds, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Pixels,
    Point, Render, SharedString, UTF16Selection, Window, div, prelude::*,
};
use std::{fmt, ops::Range, rc::Rc};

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
pub const FIND_QUERY_PLACEHOLDER: &str = "찾기";
/// Placeholder of the replacement field.
pub const FIND_REPLACEMENT_PLACEHOLDER: &str = "바꾸기";
/// Find status while no complete answer for the current query and text has arrived.
pub const FIND_SEARCHING: &str = "찾는 중";
/// Find status of a complete answer without a match.
pub const FIND_NO_MATCH: &str = "일치 없음";
/// Tooltip of the previous-match button.
pub const FIND_PREVIOUS_TOOLTIP: &str = "이전 일치";
/// Tooltip of the next-match button.
pub const FIND_NEXT_TOOLTIP: &str = "다음 일치";
/// Tooltip of the case option.
pub const FIND_CASE_TOOLTIP: &str = "대소문자 구분";
/// Tooltip of the close button of the bar.
pub const FIND_CLOSE_TOOLTIP: &str = "닫기";
/// Label of the button that replaces the active match.
pub const REPLACE_BUTTON: &str = "바꾸기";
/// Label of the button that replaces every match.
pub const REPLACE_ALL_BUTTON: &str = "모두 바꾸기";
/// Reason of a disabled replace button: the query is empty.
pub const FIND_UNAVAILABLE_NO_QUERY: &str = "쓸 수 없음(검색어 없음)";
/// Reason of a disabled replace button: no answer for the current query and text yet.
pub const FIND_UNAVAILABLE_SEARCHING: &str = "쓸 수 없음(찾는 중)";
/// Reason of a disabled replace button: a complete answer without a match.
pub const FIND_UNAVAILABLE_NO_MATCH: &str = "쓸 수 없음(일치 없음)";
/// The words appended to a count that is a lower bound (an answer with `complete: false`).
pub const FIND_LOWER_BOUND_SUFFIX: &str = " 이상";

/// The status text of [`FindStatus::Matches`]: `{active + 1}/{total}`, followed by
/// [`FIND_LOWER_BOUND_SUFFIX`] when the answer was not complete (`ux.md` 4.4).
pub fn find_count_text(active: usize, total: usize, complete: bool) -> String {
    let count = format!("{}/{}", active + 1, total);
    if complete {
        count
    } else {
        count + FIND_LOWER_BOUND_SUFFIX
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
    /// The body of this function is not in this stage (plan G-1).
    NotInThisStage,
}

impl fmt::Display for EditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(error) => error.fmt(f),
            Self::Overlap => f.write_str("편집 범위가 겹치거나 차례대로 있지 않습니다"),
            Self::InvalidMatch { index } => write!(
                f,
                "일치 범위 {index}: 비었거나 글 밖에 있거나 문자를 나눕니다"
            ),
            Self::PositionOutOfRange => f.write_str("위치가 글의 캐럿 자리가 아닙니다"),
            Self::Stale => f.write_str("지난 글에 대해 만든 요청입니다"),
            Self::Options => f.write_str("들여쓰기 폭이나 주석 글머리가 올바르지 않습니다"),
            Self::NoCommentPrefix => f.write_str("주석 글머리가 없어 주석을 켜고 끌 수 없습니다"),
            Self::Refused => f.write_str("글의 주인이 편집을 거부했습니다"),
            Self::SourceChanged => f.write_str("글이 바뀌어 조합 중인 글자를 버렸습니다"),
            Self::TooManyMatches => write!(f, "일치 범위가 {FIND_MATCHES_MAX}개를 넘습니다"),
            Self::ClipboardNul => f.write_str("U+0000이 든 글은 클립보드에 넣을 수 없습니다"),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for EditorError {}

/// Notifications that need no answer (plan 2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorEvent {
    SelectionChanged(Selection),
    FindRequested(FindRequest),
    FindClosed,
    ReplaceRequested(ReplaceRequest),
    Rejected(EditorError),
    RenderFailed(SharedString),
}

/// One painted row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorRowFrame {
    pub row: usize,
    pub bounds: Bounds<Pixels>,
    pub number: usize,
    pub number_token: Token,
    pub active: bool,
}

/// One painted match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMatchFrame {
    pub range: Range<usize>,
    pub bounds: Bounds<Pixels>,
    pub active: bool,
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
    pub focused: bool,
}

/// The document editor: a gutter, the text and a find-and-replace bar.
pub struct DocumentEditor {
    appearance: Entity<UiAppearance>,
    #[expect(dead_code, reason = "read by the body of package S1-G1a (plan G-1)")]
    options: EditorOptions,
    source: Rc<dyn EditorSource>,
    #[expect(dead_code, reason = "called by the body of package S1-G1a (plan G-1)")]
    host: Rc<dyn EditorHost>,
    focus: FocusHandle,
    generation: u64,
    selection: Selection,
    composition: Option<SharedString>,
    find_inputs: [Entity<TextInput>; 2],
    frame: EditorFrame,
}

impl EventEmitter<EditorEvent> for DocumentEditor {}

impl Focusable for DocumentEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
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
        let find_inputs = [(); 2].map(|()| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    tab_index,
                    window,
                    cx,
                )
            })
        });
        let start = source.line(0).map_or(0, |line| line.start);
        Self {
            appearance,
            options,
            source,
            host,
            focus,
            generation: 0,
            selection: Selection::caret(start),
            composition: None,
            find_inputs,
            frame: EditorFrame::default(),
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
        self.composition.as_deref()
    }
    /// The query field and the replacement field of the find bar, in that order.
    pub fn find_inputs(&self) -> [Entity<TextInput>; 2] {
        self.find_inputs.clone()
    }
    /// What the last paint submitted.
    pub fn frame(&self) -> &EditorFrame {
        &self.frame
    }
    /// The caret rectangle at `offset` from the last paint; `None` for a row that was not
    /// painted.
    pub fn caret_bounds(&self, _offset: usize) -> Option<Bounds<Pixels>> {
        // The skeleton paints no row (plan G-1), so no offset has a place yet.
        None
    }
    pub fn set_source(
        &mut self,
        _source: Rc<dyn EditorSource>,
        _change: SourceChange,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        Err(EditorError::NotInThisStage)
    }
    /// Both ends must be caret places (else `Err(PositionOutOfRange)`).
    pub fn set_selection(
        &mut self,
        _selection: Selection,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        Err(EditorError::NotInThisStage)
    }
    /// Both ends must be caret places (else `Err(PositionOutOfRange)`), checked first; a range
    /// that ends before it starts is `Err(Input(InvalidRange))` and nothing scrolls. An empty
    /// range reveals that caret place (answer b to row 3).
    pub fn reveal(
        &mut self,
        _range: Range<usize>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        Err(EditorError::NotInThisStage)
    }
    /// Does what the key of `action` does. A request the host refuses is reported as for the
    /// key, with `Rejected(Refused)`, and the call returns `Ok(())`.
    pub fn perform(
        &mut self,
        _action: EditorAction,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        Err(EditorError::NotInThisStage)
    }
    /// The owner's way to change the text through the widget. `generation` is the one the
    /// edits were computed for; `selection_after: None` collapses the caret at the end of the
    /// last edit. `Ok(true)`: the host applied the edits (or `edits` is empty and nothing was
    /// sent); `Ok(false)`: the host refused them, the widget kept its source and selection and
    /// emitted `Rejected(Refused)` (decision A1.8). An error sends nothing.
    pub fn edit(
        &mut self,
        _generation: u64,
        _edits: Vec<TextEdit>,
        _kind: EditKind,
        _selection_after: Option<Selection>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        Err(EditorError::NotInThisStage)
    }
    /// Commits the composing string once. A commit the host refuses is reported as for the
    /// input method, with `Rejected(Refused)`, and the call returns `Ok(())`.
    pub fn commit_composition(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        Err(EditorError::NotInThisStage)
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
        _request: &FindRequest,
        _matches: FindMatches,
        _cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        Err(EditorError::NotInThisStage)
    }
}

impl EntityInputHandler for DocumentEditor {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        None
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        None
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}
    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.emit(EditorEvent::Rejected(EditorError::NotInThisStage));
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.emit(EditorEvent::Rejected(EditorError::NotInThisStage));
    }
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        None
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

impl Render for DocumentEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.appearance.read(cx).snapshot().theme;
        div()
            .track_focus(&self.focus)
            .size_full()
            .bg(theme.color(Token::EditorBackground))
            .text_color(theme.color(Token::EditorForeground))
            .child(EditorError::NotInThisStage.to_string())
    }
}
