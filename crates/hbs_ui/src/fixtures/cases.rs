//! `editor_cases()` and `utf16_reject_cases()`: the editing, IME, pointer, source-change and
//! find cases of the document editor as bytes (S1-CG plan 4.1).
//!
//! Every expected value is written by hand from the rules of plan 3.1 (`ux.md` 4.2 to 4.6).
//! A case is left out where those rules do not fix one outcome; the contract report names
//! each such gap.
//!
//! # How a case is replayed
//!
//! 1. Each case runs in a test application of its own (`TestAppContext::single()`), so the
//!    clipboard starts without text. A `RecordingHost` over `PlainText::new(case.bom,
//!    &case.lines)` and a `DocumentEditor` over the same text, with `case.options`, in a harness
//!    window. The editor's focus handle gets focus, `set_selection(case.selection)` must return
//!    `Ok`, then one frame is drawn.
//! 2. Each step runs as its doc comment says. Then one frame is drawn and the callbacks that
//!    frame scheduled for the next frame run (`Window::simulate_next_frame`), so a composition
//!    handover that waits for a painted frame (`tab` while composing) has finished.
//! 3. At the end: `host.requests() == case.requests`; the text of `editor.source()` equals
//!    `case.bytes`; `editor.selection() == case.selection_after`;
//!    `editor.composition() == case.composition`; `frame().find_status == case.find_status`;
//!    the clipboard text is `case.clipboard`; and the events the editor emitted since step 1,
//!    filtered by kind, equal `case.rejected` (`Rejected`), `case.finds` (`FindRequested`) and
//!    `case.replaces` (`ReplaceRequested`), in order.
use super::text::HostCall;
use crate::InputError;
use crate::editor::{
    EditKind, EditRequest, EditorAction, EditorError, FindRequest, FindStatus, HistoryStep,
    LineBreak, ReplaceRequest, ReplaceScope, Selection, SourceChange, TextEdit,
};
use gpui::SharedString;
use std::ops::Range;

/// The values for `EditorOptions::new`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaseOptions {
    pub indent_width: u8,
    pub comment_prefix: Option<&'static str>,
    pub line_break: LineBreak,
}

/// Indent width 4, comment prefix `#`, LF: what most cases use.
pub const DEFAULT_OPTIONS: CaseOptions = CaseOptions {
    indent_width: 4,
    comment_prefix: Some("#"),
    line_break: LineBreak::Lf,
};

/// One thing the replay does. After each step the replay draws a frame and runs the next-frame
/// callbacks (see the module documentation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// One key-down event through the window (`Harness::key`); no text is delivered.
    Key(&'static str),
    /// `replace_text_in_range(None, text)` on the editor: typed text, or the result of the
    /// input method while composing.
    Commit(&'static str),
    /// `replace_and_mark_text_in_range(None, text, Some(caret..caret))` on the editor; `caret`
    /// is in UTF-16 units of `text`.
    Mark { text: &'static str, caret: usize },
    /// `unmark_text` on the editor.
    Unmark,
    /// Focus moves to the harness root, outside the editor.
    Blur,
    /// The window loses activation and then gets it back.
    Deactivate,
    /// Writes the text to the test platform's clipboard.
    Clipboard(&'static str),
    /// `perform(action)`; it must return `Ok(())`.
    Perform(EditorAction),
    /// A click at the middle of the left edge of `caret_bounds(offset)` of the last frame,
    /// with shift when `shift`.
    Click { offset: usize, shift: bool },
    /// A double click at the point of `offset`, found as for `Click`.
    DoubleClick { offset: usize },
    /// A drag from the point of `from` to the point of `to`, found as for `Click`.
    Drag { from: usize, to: usize },
    /// The host refuses its next call.
    RefuseNext,
    /// The owner changed the text elsewhere: the host's text becomes
    /// `PlainText::new(case.bom, &lines)` (`RecordingHost::set_text`), then
    /// `set_source(that text, change)` must return `Ok(())`.
    SetSource {
        lines: Vec<(&'static str, &'static str)>,
        change: SourceChange,
    },
    /// The owner answers the latest `FindRequested` with
    /// `set_find_matches(&request, FindMatches { ranges, complete })`; it must return
    /// `Ok(true)`.
    Answer {
        ranges: Vec<Range<usize>>,
        complete: bool,
    },
    /// The owner calls `edit(editor.generation(), edits, kind, selection_after)`; it must
    /// return `Ok(())`.
    OwnerEdit {
        edits: Vec<TextEdit>,
        kind: EditKind,
        selection_after: Option<Selection>,
    },
}

/// One case: a text, a selection, steps, and what must hold afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorCase {
    pub name: &'static str,
    /// `(content, ending)` pairs, as `PlainText::new` takes them.
    pub lines: Vec<(&'static str, &'static str)>,
    pub bom: bool,
    pub options: CaseOptions,
    /// The selection before the first step.
    pub selection: Selection,
    pub steps: Vec<Step>,
    /// Every call on the host, in order.
    pub requests: Vec<HostCall>,
    /// The text of the editor's source at the end.
    pub bytes: &'static str,
    pub selection_after: Selection,
    /// The errors of the `Rejected` events, in order.
    pub rejected: Vec<EditorError>,
    /// The text on the clipboard at the end; `None`: the clipboard holds no text.
    pub clipboard: Option<&'static str>,
    /// The composing string at the end.
    pub composition: Option<&'static str>,
    /// The `FindRequested` events, in order.
    pub finds: Vec<FindRequest>,
    /// `frame().find_status` at the end.
    pub find_status: FindStatus,
    /// The `ReplaceRequested` events, in order.
    pub replaces: Vec<ReplaceRequest>,
}

impl EditorCase {
    fn new(
        name: &'static str,
        lines: &[(&'static str, &'static str)],
        selection: Selection,
        steps: Vec<Step>,
        bytes: &'static str,
        selection_after: Selection,
    ) -> EditorCase {
        EditorCase {
            name,
            lines: lines.to_vec(),
            bom: false,
            options: DEFAULT_OPTIONS,
            selection,
            steps,
            requests: Vec::new(),
            bytes,
            selection_after,
            rejected: Vec::new(),
            clipboard: None,
            composition: None,
            finds: Vec::new(),
            find_status: FindStatus::Hidden,
            replaces: Vec::new(),
        }
    }
    fn with_bom(mut self) -> EditorCase {
        self.bom = true;
        self
    }
    fn with_options(mut self, options: CaseOptions) -> EditorCase {
        self.options = options;
        self
    }
    fn with_requests(mut self, requests: Vec<HostCall>) -> EditorCase {
        self.requests = requests;
        self
    }
    fn with_rejected(mut self, rejected: Vec<EditorError>) -> EditorCase {
        self.rejected = rejected;
        self
    }
    fn with_clipboard(mut self, text: &'static str) -> EditorCase {
        self.clipboard = Some(text);
        self
    }
    fn with_composition(mut self, text: &'static str) -> EditorCase {
        self.composition = Some(text);
        self
    }
    fn with_finds(mut self, finds: Vec<FindRequest>) -> EditorCase {
        self.finds = finds;
        self
    }
    fn with_status(mut self, status: FindStatus) -> EditorCase {
        self.find_status = status;
        self
    }
    fn with_replaces(mut self, replaces: Vec<ReplaceRequest>) -> EditorCase {
        self.replaces = replaces;
        self
    }
}

/// One UTF-16 range that both kit inputs and the editor must reject, unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utf16RejectCase {
    pub name: &'static str,
    /// The value of the single-line input, and the one line of the editor's text (caret at 0).
    pub text: &'static str,
    /// UTF-16 units from the start of `text`.
    pub range: Range<usize>,
    pub error: InputError,
}

fn c(at: usize) -> Selection {
    Selection::caret(at)
}

fn s(anchor: usize, head: usize) -> Selection {
    Selection { anchor, head }
}

fn key(key: &'static str) -> Step {
    Step::Key(key)
}

fn mark(text: &'static str) -> Step {
    Step::Mark {
        text,
        caret: text.encode_utf16().count(),
    }
}

fn text_edits(edits: &[(usize, usize, &'static str)]) -> Vec<TextEdit> {
    edits
        .iter()
        .map(|&(start, end, text)| TextEdit {
            range: start..end,
            text: SharedString::new_static(text),
        })
        .collect()
}

fn request(
    edits: &[(usize, usize, &'static str)],
    kind: EditKind,
    continues: bool,
    selection_after: Selection,
) -> EditRequest {
    EditRequest {
        edits: text_edits(edits),
        kind,
        continues,
        selection_after,
    }
}

/// A request the host applied.
fn ed(
    edits: &[(usize, usize, &'static str)],
    kind: EditKind,
    continues: bool,
    selection_after: Selection,
) -> HostCall {
    HostCall::Edit {
        request: request(edits, kind, continues, selection_after),
        applied: true,
    }
}

/// A request the host refused.
fn refused(
    edits: &[(usize, usize, &'static str)],
    kind: EditKind,
    continues: bool,
    selection_after: Selection,
) -> HostCall {
    HostCall::Edit {
        request: request(edits, kind, continues, selection_after),
        applied: false,
    }
}

fn history(step: HistoryStep, applied: bool) -> HostCall {
    HostCall::History { step, applied }
}

fn find(generation: u64, query: &'static str) -> FindRequest {
    FindRequest {
        generation,
        query: SharedString::new_static(query),
        case_sensitive: false,
    }
}

/// Every case, grouped as plan 4.1 lists them. Names are unique.
pub fn editor_cases() -> Vec<EditorCase> {
    [
        motion_cases(),
        typing_cases(),
        line_break_cases(),
        delete_cases(),
        word_delete_cases(),
        indent_cases(),
        comment_cases(),
        duplicate_cases(),
        clipboard_cases(),
        history_cases(),
        ime_cases(),
        pointer_cases(),
        source_cases(),
        find_cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn motion_cases() -> Vec<EditorCase> {
    use EditorCase as E;
    vec![
        E::new(
            "motion: right over a Hangul syllable",
            &[("a한b", "")],
            c(1),
            vec![key("right")],
            "a한b",
            c(4),
        ),
        E::new(
            "motion: right over an astral character",
            &[("a😀b", "")],
            c(1),
            vec![key("right")],
            "a😀b",
            c(5),
        ),
        E::new(
            "motion: left over an astral character",
            &[("a😀b", "")],
            c(5),
            vec![key("left")],
            "a😀b",
            c(1),
        ),
        E::new(
            "motion: right over a CRLF ending",
            &[("ab", "\r\n"), ("cd", "")],
            c(2),
            vec![key("right")],
            "ab\r\ncd",
            c(4),
        ),
        E::new(
            "motion: left over a CRLF ending",
            &[("ab", "\r\n"), ("cd", "")],
            c(4),
            vec![key("left")],
            "ab\r\ncd",
            c(2),
        ),
        E::new(
            "motion: right into the end row",
            &[("ab", "\n")],
            c(2),
            vec![key("right")],
            "ab\n",
            c(3),
        ),
        E::new(
            "motion: right over a lone carriage return",
            &[("a\rb", "")],
            c(1),
            vec![key("right")],
            "a\rb",
            c(2),
        ),
        E::new(
            "motion: left stops after the byte order mark",
            &[("ab", "")],
            c(3),
            vec![key("left")],
            "\u{feff}ab",
            c(3),
        )
        .with_bom(),
        E::new(
            "motion: right stops at the end of the text",
            &[("ab", "")],
            c(2),
            vec![key("right")],
            "ab",
            c(2),
        ),
        E::new(
            "motion: home goes to column 0, not to the end of the indentation",
            &[("    ab", "")],
            c(6),
            vec![key("home")],
            "    ab",
            c(0),
        ),
        E::new(
            "motion: home after a byte order mark",
            &[("ab", "")],
            c(5),
            vec![key("home")],
            "\u{feff}ab",
            c(3),
        )
        .with_bom(),
        E::new(
            "motion: end stops before a CRLF ending",
            &[("ab", "\r\n"), ("cd", "")],
            c(0),
            vec![key("end")],
            "ab\r\ncd",
            c(2),
        ),
        E::new(
            "motion: document start",
            &[("ab", "\n"), ("cd", "")],
            c(4),
            vec![key("ctrl-home")],
            "ab\ncd",
            c(0),
        ),
        E::new(
            "motion: document start after a byte order mark",
            &[("ab", "\n"), ("cd", "")],
            c(7),
            vec![key("ctrl-home")],
            "\u{feff}ab\ncd",
            c(3),
        )
        .with_bom(),
        E::new(
            "motion: document end",
            &[("ab", "\n"), ("cd", "")],
            c(0),
            vec![key("ctrl-end")],
            "ab\ncd",
            c(5),
        ),
        E::new(
            "motion: document end is the end row after a final line ending",
            &[("ab", "\n")],
            c(0),
            vec![key("ctrl-end")],
            "ab\n",
            c(3),
        ),
        E::new(
            "motion: down twice keeps the horizontal position over a shorter row",
            &[("abcdef", "\n"), ("ab", "\n"), ("abcdef", "")],
            c(5),
            vec![key("down"), key("down")],
            "abcdef\nab\nabcdef",
            c(15),
        ),
        E::new(
            "motion: up twice keeps the horizontal position over a shorter row",
            &[("abcdef", "\n"), ("ab", "\n"), ("abcdef", "")],
            c(15),
            vec![key("up"), key("up")],
            "abcdef\nab\nabcdef",
            c(5),
        ),
        E::new(
            "motion: down from Hangul keeps the column",
            &[("가나다", "\n"), ("abc", "")],
            c(6),
            vec![key("down")],
            "가나다\nabc",
            c(12),
        ),
        E::new(
            "motion: down onto a row with a tab counts the tab to its stop",
            &[("abcdef", "\n"), ("\tab", "")],
            c(5),
            vec![key("down")],
            "abcdef\n\tab",
            c(9),
        ),
        E::new(
            "motion: down onto a row with a lone carriage return",
            &[("abc", "\n"), ("a\rb", "")],
            c(2),
            vec![key("down")],
            "abc\na\rb",
            c(6),
        ),
        E::new(
            "motion: down from the last line reaches the end row",
            &[("ab", "\n")],
            c(1),
            vec![key("down")],
            "ab\n",
            c(3),
        ),
        E::new(
            "motion: word left to the start of the word",
            &[("foo bar", "")],
            c(7),
            vec![key("ctrl-left")],
            "foo bar",
            c(4),
        ),
        E::new(
            "motion: word left over one space to the previous word",
            &[("foo bar", "")],
            c(4),
            vec![key("ctrl-left")],
            "foo bar",
            c(0),
        ),
        E::new(
            "motion: word right to the end of the word",
            &[("foo bar", "")],
            c(0),
            vec![key("ctrl-right")],
            "foo bar",
            c(3),
        ),
        E::new(
            "motion: word right over one space to the next word end",
            &[("foo bar", "")],
            c(3),
            vec![key("ctrl-right")],
            "foo bar",
            c(7),
        ),
        E::new(
            "motion: word right stops at punctuation, which is a run of its own",
            &[("foo.bar", "")],
            c(0),
            vec![key("ctrl-right"), key("ctrl-right")],
            "foo.bar",
            c(4),
        ),
        E::new(
            "motion: word left over two spaces",
            &[("foo  bar", "")],
            c(5),
            vec![key("ctrl-left")],
            "foo  bar",
            c(0),
        ),
        E::new(
            "motion: word left counts a line ending as white space",
            &[("foo", "\n"), ("bar", "")],
            c(4),
            vec![key("ctrl-left")],
            "foo\nbar",
            c(0),
        ),
        E::new(
            "motion: word right over a CRLF ending",
            &[("foo", "\r\n"), ("bar", "")],
            c(3),
            vec![key("ctrl-right")],
            "foo\r\nbar",
            c(8),
        ),
        E::new(
            "motion: Hangul, digits and underscore are word characters",
            &[("한글_1 b", "")],
            c(0),
            vec![key("ctrl-right")],
            "한글_1 b",
            c(8),
        ),
        E::new(
            "selection: shift-right twice",
            &[("abc", "")],
            c(0),
            vec![key("shift-right"), key("shift-right")],
            "abc",
            s(0, 2),
        ),
        E::new(
            "selection: shift-end",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("shift-end")],
            "ab\ncd",
            s(1, 2),
        ),
        E::new(
            "selection: ctrl-shift-end",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("ctrl-shift-end")],
            "ab\ncd",
            s(1, 5),
        ),
        E::new(
            "selection: ctrl-shift-right selects to the word end",
            &[("foo bar", "")],
            c(0),
            vec![key("ctrl-shift-right")],
            "foo bar",
            s(0, 3),
        ),
        E::new(
            "selection: shift-down keeps the anchor",
            &[("abc", "\n"), ("abc", "")],
            c(1),
            vec![key("shift-down")],
            "abc\nabc",
            s(1, 5),
        ),
        E::new(
            "selection: select all, then delete it",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("ctrl-a"), key("backspace")],
            "",
            c(0),
        )
        .with_requests(vec![ed(&[(0, 5, "")], EditKind::Delete, false, c(0))]),
        E::new(
            "selection: select all leaves the byte order mark out",
            &[("ab", "")],
            c(4),
            vec![key("ctrl-a"), key("delete")],
            "\u{feff}",
            c(3),
        )
        .with_bom()
        .with_requests(vec![ed(&[(3, 5, "")], EditKind::Delete, false, c(3))]),
        E::new(
            "selection: perform does what the key does",
            &[("abc", "")],
            c(0),
            vec![Step::Perform(EditorAction::Select(
                crate::editor::Motion::LineEnd,
            ))],
            "abc",
            s(0, 3),
        ),
    ]
}

fn typing_cases() -> Vec<EditorCase> {
    use EditKind::{Composition, Typing};
    use EditorCase as E;
    vec![
        E::new(
            "typing: one character",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x")],
            "axb",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 1, "x")], Typing, false, c(2))]),
        E::new(
            "typing: a run continues",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x"), Step::Commit("y")],
            "axyb",
            c(3),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            ed(&[(2, 2, "y")], Typing, true, c(3)),
        ]),
        E::new(
            "typing: a caret move ends the run",
            &[("ab", "")],
            c(1),
            vec![
                Step::Commit("x"),
                key("left"),
                key("right"),
                Step::Commit("y"),
            ],
            "axyb",
            c(3),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            ed(&[(2, 2, "y")], Typing, false, c(3)),
        ]),
        E::new(
            "typing: replaces the selection",
            &[("abcd", "")],
            s(1, 3),
            vec![Step::Commit("x")],
            "axd",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 3, "x")], Typing, false, c(2))]),
        E::new(
            "typing: replaces a selection whose caret is at its start",
            &[("abcd", "")],
            s(3, 1),
            vec![Step::Commit("x")],
            "axd",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 3, "x")], Typing, false, c(2))]),
        E::new(
            "typing: text with a line break is refused",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x\ny")],
            "ab",
            c(1),
        )
        .with_rejected(vec![EditorError::Input(InputError::Multiline)]),
        E::new(
            "typing: text with a carriage return is refused",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x\ry")],
            "ab",
            c(1),
        )
        .with_rejected(vec![EditorError::Input(InputError::Multiline)]),
        E::new(
            "typing: after a byte order mark",
            &[("", "")],
            c(3),
            vec![Step::Commit("가")],
            "\u{feff}가",
            c(6),
        )
        .with_bom()
        .with_requests(vec![ed(&[(3, 3, "가")], Typing, false, c(6))]),
        E::new(
            "typing: into an empty text",
            &[],
            c(0),
            vec![Step::Commit("a")],
            "a",
            c(1),
        )
        .with_requests(vec![ed(&[(0, 0, "a")], Typing, false, c(1))]),
        E::new(
            "typing: a composition after typed text continues the run",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x"), mark("ㅎ"), Step::Commit("한")],
            "ax한b",
            c(5),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            ed(&[(2, 2, "한")], Composition, true, c(5)),
        ]),
        E::new(
            "typing: refused by the host",
            &[("ab", "")],
            c(1),
            vec![Step::RefuseNext, Step::Commit("x")],
            "ab",
            c(1),
        )
        .with_requests(vec![refused(&[(1, 1, "x")], Typing, false, c(2))])
        .with_rejected(vec![EditorError::Refused]),
        E::new(
            "typing: a refused request ends the run",
            &[("ab", "")],
            c(1),
            vec![
                Step::Commit("x"),
                Step::RefuseNext,
                Step::Commit("y"),
                Step::Commit("z"),
            ],
            "axzb",
            c(3),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            refused(&[(2, 2, "y")], Typing, true, c(3)),
            ed(&[(2, 2, "z")], Typing, false, c(3)),
        ])
        .with_rejected(vec![EditorError::Refused]),
    ]
}

fn line_break_cases() -> Vec<EditorCase> {
    use EditKind::LineBreak as K;
    use EditorCase as E;
    vec![
        E::new(
            "line break: the row's LF",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("enter")],
            "a\nb\ncd",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 1, "\n")], K, false, c(2))]),
        E::new(
            "line break: the row's CRLF",
            &[("ab", "\r\n"), ("cd", "")],
            c(1),
            vec![key("enter")],
            "a\r\nb\r\ncd",
            c(3),
        )
        .with_requests(vec![ed(&[(1, 1, "\r\n")], K, false, c(3))]),
        E::new(
            "line break: mixed endings, the row's own",
            &[("ab", "\r\n"), ("cd", "\n"), ("ef", "")],
            c(5),
            vec![key("enter")],
            "ab\r\nc\nd\nef",
            c(6),
        )
        .with_requests(vec![ed(&[(5, 5, "\n")], K, false, c(6))]),
        E::new(
            "line break: a last row without ending takes the row above's",
            &[("ab", "\r\n"), ("cd", "")],
            c(6),
            vec![key("enter")],
            "ab\r\ncd\r\n",
            c(8),
        )
        .with_requests(vec![ed(&[(6, 6, "\r\n")], K, false, c(8))]),
        E::new(
            "line break: a text without endings takes the option LF",
            &[("ab", "")],
            c(2),
            vec![key("enter")],
            "ab\n",
            c(3),
        )
        .with_requests(vec![ed(&[(2, 2, "\n")], K, false, c(3))]),
        E::new(
            "line break: a text without endings takes the option CRLF",
            &[("ab", "")],
            c(2),
            vec![key("enter")],
            "ab\r\n",
            c(4),
        )
        .with_options(CaseOptions {
            line_break: LineBreak::CrLf,
            ..DEFAULT_OPTIONS
        })
        .with_requests(vec![ed(&[(2, 2, "\r\n")], K, false, c(4))]),
        E::new(
            "line break: in the end row, the last line's ending",
            &[("ab", "\r\n")],
            c(4),
            vec![key("enter")],
            "ab\r\n\r\n",
            c(6),
        )
        .with_requests(vec![ed(&[(4, 4, "\r\n")], K, false, c(6))]),
        E::new(
            "line break: keeps the leading spaces",
            &[("    foo", "")],
            c(7),
            vec![key("enter")],
            "    foo\n    ",
            c(12),
        )
        .with_requests(vec![ed(&[(7, 7, "\n    ")], K, false, c(12))]),
        E::new(
            "line break: keeps only the indentation before the caret",
            &[("    foo", "")],
            c(2),
            vec![key("enter")],
            "  \n    foo",
            c(5),
        )
        .with_requests(vec![ed(&[(2, 2, "\n  ")], K, false, c(5))]),
        E::new(
            "line break: keeps a leading tab",
            &[("\tfoo", "")],
            c(4),
            vec![key("enter")],
            "\tfoo\n\t",
            c(6),
        )
        .with_requests(vec![ed(&[(4, 4, "\n\t")], K, false, c(6))]),
        E::new(
            "line break: replaces a selection across rows",
            &[("ab", "\n"), ("cd", "")],
            s(1, 4),
            vec![key("enter")],
            "a\nd",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 4, "\n")], K, false, c(2))]),
        E::new(
            "line break: shift-enter",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("shift-enter")],
            "a\nb\ncd",
            c(2),
        )
        .with_requests(vec![ed(&[(1, 1, "\n")], K, false, c(2))]),
        E::new(
            "line break: after a byte order mark",
            &[("ab", "")],
            c(4),
            vec![key("enter")],
            "\u{feff}a\nb",
            c(5),
        )
        .with_bom()
        .with_requests(vec![ed(&[(4, 4, "\n")], K, false, c(5))]),
    ]
}

fn delete_cases() -> Vec<EditorCase> {
    use EditKind::Delete as K;
    use EditorCase as E;
    vec![
        E::new(
            "delete backward: a Hangul syllable",
            &[("a한b", "")],
            c(4),
            vec![key("backspace")],
            "ab",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 4, "")], K, false, c(1))]),
        E::new(
            "delete backward: an astral character",
            &[("a😀b", "")],
            c(5),
            vec![key("backspace")],
            "ab",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 5, "")], K, false, c(1))]),
        E::new(
            "delete backward: joins two rows",
            &[("ab", "\n"), ("cd", "")],
            c(3),
            vec![key("backspace")],
            "abcd",
            c(2),
        )
        .with_requests(vec![ed(&[(2, 3, "")], K, false, c(2))]),
        E::new(
            "delete backward: a CRLF ending as one",
            &[("ab", "\r\n"), ("cd", "")],
            c(4),
            vec![key("backspace")],
            "abcd",
            c(2),
        )
        .with_requests(vec![ed(&[(2, 4, "")], K, false, c(2))]),
        E::new(
            "delete forward: a CRLF ending as one",
            &[("ab", "\r\n"), ("cd", "")],
            c(2),
            vec![key("delete")],
            "abcd",
            c(2),
        )
        .with_requests(vec![ed(&[(2, 4, "")], K, false, c(2))]),
        E::new(
            "delete backward: a lone carriage return is one scalar",
            &[("a\rb", "")],
            c(2),
            vec![key("backspace")],
            "ab",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 2, "")], K, false, c(1))]),
        E::new(
            "delete backward: nothing at the start",
            &[("ab", "")],
            c(0),
            vec![key("backspace")],
            "ab",
            c(0),
        ),
        E::new(
            "delete backward: nothing after the byte order mark",
            &[("ab", "")],
            c(3),
            vec![key("backspace")],
            "\u{feff}ab",
            c(3),
        )
        .with_bom(),
        E::new(
            "delete forward: nothing at the end",
            &[("ab", "")],
            c(2),
            vec![key("delete")],
            "ab",
            c(2),
        ),
        E::new(
            "delete backward: the selection",
            &[("abcdef", "")],
            s(1, 4),
            vec![key("backspace")],
            "aef",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 4, "")], K, false, c(1))]),
        E::new(
            "delete forward: the selection",
            &[("abcdef", "")],
            s(4, 1),
            vec![key("delete")],
            "aef",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 4, "")], K, false, c(1))]),
        E::new(
            "delete backward: one-scalar deletions in one direction are one run",
            &[("abc", "")],
            c(3),
            vec![key("backspace"), key("backspace")],
            "a",
            c(1),
        )
        .with_requests(vec![
            ed(&[(2, 3, "")], K, false, c(2)),
            ed(&[(1, 2, "")], K, true, c(1)),
        ]),
        E::new(
            "delete forward: one-scalar deletions in one direction are one run",
            &[("abc", "")],
            c(0),
            vec![key("delete"), key("delete")],
            "c",
            c(0),
        )
        .with_requests(vec![
            ed(&[(0, 1, "")], K, false, c(0)),
            ed(&[(0, 1, "")], K, true, c(0)),
        ]),
        E::new(
            "delete: a change of direction ends the run",
            &[("abc", "")],
            c(2),
            vec![key("backspace"), key("delete")],
            "a",
            c(1),
        )
        .with_requests(vec![
            ed(&[(1, 2, "")], K, false, c(1)),
            ed(&[(1, 2, "")], K, false, c(1)),
        ]),
        E::new(
            "delete backward: shift-backspace",
            &[("ab", "")],
            c(2),
            vec![key("shift-backspace")],
            "a",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 2, "")], K, false, c(1))]),
        E::new(
            "delete backward: refused by the host",
            &[("ab", "")],
            c(2),
            vec![Step::RefuseNext, key("backspace")],
            "ab",
            c(2),
        )
        .with_requests(vec![refused(&[(1, 2, "")], K, false, c(1))])
        .with_rejected(vec![EditorError::Refused]),
    ]
}

fn word_delete_cases() -> Vec<EditorCase> {
    use EditKind::Delete as K;
    use EditorCase as E;
    vec![
        E::new(
            "word delete backward: the word before the caret",
            &[("foo bar", "")],
            c(7),
            vec![key("ctrl-backspace")],
            "foo ",
            c(4),
        )
        .with_requests(vec![ed(&[(4, 7, "")], K, false, c(4))]),
        E::new(
            "word delete backward: one space and the word before it",
            &[("foo bar", "")],
            c(4),
            vec![key("ctrl-backspace")],
            "bar",
            c(0),
        )
        .with_requests(vec![ed(&[(0, 4, "")], K, false, c(0))]),
        E::new(
            "word delete backward: two spaces delete only the spaces",
            &[("foo  bar", "")],
            c(5),
            vec![key("ctrl-backspace")],
            "foobar",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 5, "")], K, false, c(3))]),
        E::new(
            "word delete backward: a run of punctuation",
            &[("foo..", "")],
            c(5),
            vec![key("ctrl-backspace")],
            "foo",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 5, "")], K, false, c(3))]),
        E::new(
            "word delete backward: at a row start only the ending",
            &[("foo", "\n"), ("bar", "")],
            c(4),
            vec![key("ctrl-backspace")],
            "foobar",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 4, "")], K, false, c(3))]),
        E::new(
            "word delete backward: at a row start only the CRLF ending",
            &[("foo", "\r\n"), ("bar", "")],
            c(5),
            vec![key("ctrl-backspace")],
            "foobar",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 5, "")], K, false, c(3))]),
        E::new(
            "word delete forward: the word after the caret",
            &[("foo bar", "")],
            c(0),
            vec![key("ctrl-delete")],
            " bar",
            c(0),
        )
        .with_requests(vec![ed(&[(0, 3, "")], K, false, c(0))]),
        E::new(
            "word delete forward: one space and the word after it",
            &[("foo bar", "")],
            c(3),
            vec![key("ctrl-delete")],
            "foo",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 7, "")], K, false, c(3))]),
        E::new(
            "word delete forward: two spaces delete only the spaces",
            &[("foo  bar", "")],
            c(3),
            vec![key("ctrl-delete")],
            "foobar",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 5, "")], K, false, c(3))]),
        E::new(
            "word delete forward: at a row end only the ending",
            &[("foo", "\n"), ("bar", "")],
            c(3),
            vec![key("ctrl-delete")],
            "foobar",
            c(3),
        )
        .with_requests(vec![ed(&[(3, 4, "")], K, false, c(3))]),
    ]
}

fn indent_cases() -> Vec<EditorCase> {
    use EditKind::{Indent, Outdent};
    use EditorCase as E;
    vec![
        E::new(
            "indent: ctrl-] on the touched rows",
            &[("ab", "\n"), ("cd", "\n"), ("ef", "")],
            s(1, 4),
            vec![key("ctrl-]")],
            "    ab\n    cd\nef",
            s(5, 12),
        )
        .with_requests(vec![ed(
            &[(0, 0, "    "), (3, 3, "    ")],
            Indent,
            false,
            s(5, 12),
        )]),
        E::new(
            "indent: tab with a selection is indent",
            &[("ab", "\n"), ("cd", "\n"), ("ef", "")],
            s(1, 4),
            vec![key("tab")],
            "    ab\n    cd\nef",
            s(5, 12),
        )
        .with_requests(vec![ed(
            &[(0, 0, "    "), (3, 3, "    ")],
            Indent,
            false,
            s(5, 12),
        )]),
        E::new(
            "indent: a selection ending at a row's content start leaves that row",
            &[("ab", "\n"), ("cd", "")],
            s(0, 3),
            vec![key("ctrl-]")],
            "    ab\ncd",
            s(0, 7),
        )
        .with_requests(vec![ed(&[(0, 0, "    ")], Indent, false, s(0, 7))]),
        E::new(
            "indent: empty rows are skipped",
            &[("ab", "\n"), ("", "\n"), ("cd", "")],
            s(0, 6),
            vec![key("ctrl-]")],
            "    ab\n\n    cd",
            s(0, 14),
        )
        .with_requests(vec![ed(
            &[(0, 0, "    "), (4, 4, "    ")],
            Indent,
            false,
            s(0, 14),
        )]),
        E::new(
            "indent: an empty selection indents the caret row",
            &[("ab", "")],
            c(1),
            vec![key("ctrl-]")],
            "    ab",
            c(5),
        )
        .with_requests(vec![ed(&[(0, 0, "    ")], Indent, false, c(5))]),
        E::new(
            "indent: a caret at the content start stays there",
            &[("ab", "")],
            c(0),
            vec![key("ctrl-]")],
            "    ab",
            c(0),
        )
        .with_requests(vec![ed(&[(0, 0, "    ")], Indent, false, c(0))]),
        E::new(
            "indent: after a byte order mark",
            &[("ab", "")],
            c(4),
            vec![key("ctrl-]")],
            "\u{feff}    ab",
            c(8),
        )
        .with_bom()
        .with_requests(vec![ed(&[(3, 3, "    ")], Indent, false, c(8))]),
        E::new(
            "indent: the indent width of the options",
            &[("ab", "")],
            c(1),
            vec![key("ctrl-]")],
            "  ab",
            c(3),
        )
        .with_options(CaseOptions {
            indent_width: 2,
            ..DEFAULT_OPTIONS
        })
        .with_requests(vec![ed(&[(0, 0, "  ")], Indent, false, c(3))]),
        E::new(
            "outdent: removes one indent width of spaces",
            &[("      ab", "")],
            c(8),
            vec![key("ctrl-[")],
            "  ab",
            c(4),
        )
        .with_requests(vec![ed(&[(0, 4, "")], Outdent, false, c(4))]),
        E::new(
            "outdent: removes fewer spaces than the width",
            &[("  ab", "")],
            c(4),
            vec![key("ctrl-[")],
            "ab",
            c(2),
        )
        .with_requests(vec![ed(&[(0, 2, "")], Outdent, false, c(2))]),
        E::new(
            "outdent: removes one leading tab",
            &[("\t\tab", "")],
            c(4),
            vec![key("ctrl-[")],
            "\tab",
            c(3),
        )
        .with_requests(vec![ed(&[(0, 1, "")], Outdent, false, c(3))]),
        E::new(
            "outdent: rows without leading white space stay",
            &[("    ab", "\n"), ("cd", "")],
            s(0, 9),
            vec![key("ctrl-[")],
            "ab\ncd",
            s(0, 5),
        )
        .with_requests(vec![ed(&[(0, 4, "")], Outdent, false, s(0, 5))]),
        E::new(
            "outdent: two rows",
            &[("    ab", "\n"), ("  cd", "")],
            s(5, 10),
            vec![key("ctrl-[")],
            "ab\ncd",
            s(1, 4),
        )
        .with_requests(vec![ed(&[(0, 4, ""), (7, 9, "")], Outdent, false, s(1, 4))]),
        E::new(
            "outdent: shift-tab is outdent",
            &[("    ab", "")],
            c(6),
            vec![key("shift-tab")],
            "ab",
            c(2),
        )
        .with_requests(vec![ed(&[(0, 4, "")], Outdent, false, c(2))]),
    ]
}

fn comment_cases() -> Vec<EditorCase> {
    use EditKind::ToggleComment as K;
    use EditorCase as E;
    vec![
        E::new(
            "comment: refused without a comment prefix",
            &[("ab", "")],
            c(1),
            vec![key("ctrl-/")],
            "ab",
            c(1),
        )
        .with_options(CaseOptions {
            comment_prefix: None,
            ..DEFAULT_OPTIONS
        })
        .with_rejected(vec![EditorError::NoCommentPrefix]),
        E::new(
            "comment: two rows",
            &[("ab", "\n"), ("cd", "")],
            s(1, 4),
            vec![key("ctrl-/")],
            "# ab\n# cd",
            s(3, 8),
        )
        .with_requests(vec![ed(&[(0, 0, "# "), (3, 3, "# ")], K, false, s(3, 8))]),
        E::new(
            "comment: uncomment removes the prefix and one space",
            &[("# ab", "\n"), ("# cd", "")],
            s(3, 8),
            vec![key("ctrl-/")],
            "ab\ncd",
            s(1, 4),
        )
        .with_requests(vec![ed(&[(0, 2, ""), (5, 7, "")], K, false, s(1, 4))]),
        E::new(
            "comment: uncomment a prefix without a space",
            &[("#ab", "")],
            c(2),
            vec![key("ctrl-/")],
            "ab",
            c(1),
        )
        .with_requests(vec![ed(&[(0, 1, "")], K, false, c(1))]),
        E::new(
            "comment: mixed rows are all commented",
            &[("# ab", "\n"), ("cd", "")],
            s(3, 6),
            vec![key("ctrl-/")],
            "# # ab\n# cd",
            s(5, 10),
        )
        .with_requests(vec![ed(&[(0, 0, "# "), (5, 5, "# ")], K, false, s(5, 10))]),
        E::new(
            "comment: empty rows are ignored",
            &[("ab", "\n"), ("", "\n"), ("cd", "")],
            s(1, 5),
            vec![key("ctrl-/")],
            "# ab\n\n# cd",
            s(3, 9),
        )
        .with_requests(vec![ed(&[(0, 0, "# "), (4, 4, "# ")], K, false, s(3, 9))]),
        E::new(
            "comment: at the smallest indentation of the rows",
            &[("    ab", "\n"), ("  cd", "")],
            s(5, 10),
            vec![key("ctrl-/")],
            "  #   ab\n  # cd",
            s(7, 14),
        )
        .with_requests(vec![ed(&[(2, 2, "# "), (9, 9, "# ")], K, false, s(7, 14))]),
        E::new(
            "comment: uncomment indented rows",
            &[("  # ab", "\n"), ("    # cd", "")],
            s(5, 14),
            vec![key("ctrl-/")],
            "  ab\n    cd",
            s(3, 10),
        )
        .with_requests(vec![ed(&[(2, 4, ""), (11, 13, "")], K, false, s(3, 10))]),
        E::new(
            "comment: an empty selection is the caret row",
            &[("ab", "\n"), ("cd", "")],
            c(4),
            vec![key("ctrl-/")],
            "ab\n# cd",
            c(6),
        )
        .with_requests(vec![ed(&[(3, 3, "# ")], K, false, c(6))]),
        E::new(
            "comment: a selection ending at a row's content start leaves that row",
            &[("ab", "\n"), ("cd", "")],
            s(1, 3),
            vec![key("ctrl-/")],
            "# ab\ncd",
            s(3, 5),
        )
        .with_requests(vec![ed(&[(0, 0, "# ")], K, false, s(3, 5))]),
        E::new(
            "comment: the prefix of the options",
            &[("ab", "")],
            c(1),
            vec![key("ctrl-/")],
            "// ab",
            c(4),
        )
        .with_options(CaseOptions {
            comment_prefix: Some("//"),
            ..DEFAULT_OPTIONS
        })
        .with_requests(vec![ed(&[(0, 0, "// ")], K, false, c(4))]),
        E::new(
            "comment: uncomment after a byte order mark",
            &[("# ab", "")],
            c(6),
            vec![key("ctrl-/")],
            "\u{feff}ab",
            c(4),
        )
        .with_bom()
        .with_requests(vec![ed(&[(3, 5, "")], K, false, c(4))]),
    ]
}

fn duplicate_cases() -> Vec<EditorCase> {
    use EditKind::DuplicateLines as K;
    use EditorCase as E;
    vec![
        E::new(
            "duplicate down: one row, the caret on the copy below",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("shift-alt-down")],
            "ab\nab\ncd",
            c(4),
        )
        .with_requests(vec![ed(&[(3, 3, "ab\n")], K, false, c(4))]),
        E::new(
            "duplicate up: one row, the caret on the copy above",
            &[("ab", "\n"), ("cd", "")],
            c(1),
            vec![key("shift-alt-up")],
            "ab\nab\ncd",
            c(1),
        )
        .with_requests(vec![ed(&[(0, 0, "ab\n")], K, false, c(1))]),
        E::new(
            "duplicate down: a last row without ending",
            &[("ab", "\n"), ("cd", "")],
            c(4),
            vec![key("shift-alt-down")],
            "ab\ncd\ncd",
            c(7),
        )
        .with_requests(vec![ed(&[(5, 5, "\ncd")], K, false, c(7))]),
        E::new(
            "duplicate up: a last row without ending",
            &[("ab", "\n"), ("cd", "")],
            c(4),
            vec![key("shift-alt-up")],
            "ab\ncd\ncd",
            c(4),
        )
        .with_requests(vec![ed(&[(3, 3, "cd\n")], K, false, c(4))]),
        E::new(
            "duplicate down: two rows",
            &[("ab", "\n"), ("cd", "\n"), ("ef", "")],
            s(1, 4),
            vec![key("shift-alt-down")],
            "ab\ncd\nab\ncd\nef",
            s(7, 10),
        )
        .with_requests(vec![ed(&[(6, 6, "ab\ncd\n")], K, false, s(7, 10))]),
        E::new(
            "duplicate down: the CRLF of the row above separates a last row",
            &[("ab", "\r\n"), ("cd", "")],
            c(5),
            vec![key("shift-alt-down")],
            "ab\r\ncd\r\ncd",
            c(9),
        )
        .with_requests(vec![ed(&[(6, 6, "\r\ncd")], K, false, c(9))]),
        E::new(
            "duplicate up: after a byte order mark in a text without endings",
            &[("ab", "")],
            c(4),
            vec![key("shift-alt-up")],
            "\u{feff}ab\nab",
            c(4),
        )
        .with_bom()
        .with_requests(vec![ed(&[(3, 3, "ab\n")], K, false, c(4))]),
    ]
}

fn clipboard_cases() -> Vec<EditorCase> {
    use EditKind::{Cut, Paste};
    use EditorCase as E;
    vec![
        E::new(
            "paste: CRLF in the clipboard into an LF row",
            &[("ab", "\n")],
            c(1),
            vec![Step::Clipboard("x\r\ny"), key("ctrl-v")],
            "ax\nyb\n",
            c(4),
        )
        .with_clipboard("x\r\ny")
        .with_requests(vec![ed(&[(1, 1, "x\ny")], Paste, false, c(4))]),
        E::new(
            "paste: LF in the clipboard into a CRLF row",
            &[("ab", "\r\n")],
            c(1),
            vec![Step::Clipboard("x\ny\nz"), key("ctrl-v")],
            "ax\r\ny\r\nzb\r\n",
            c(9),
        )
        .with_clipboard("x\ny\nz")
        .with_requests(vec![ed(&[(1, 1, "x\r\ny\r\nz")], Paste, false, c(9))]),
        E::new(
            "paste: a lone carriage return stays",
            &[("ab", "\n")],
            c(1),
            vec![Step::Clipboard("x\ry"), key("ctrl-v")],
            "ax\ryb\n",
            c(4),
        )
        .with_clipboard("x\ry")
        .with_requests(vec![ed(&[(1, 1, "x\ry")], Paste, false, c(4))]),
        E::new(
            "paste: into the end row takes the last line's ending",
            &[("ab", "\n")],
            c(3),
            vec![Step::Clipboard("x\r\ny"), key("ctrl-v")],
            "ab\nx\ny",
            c(6),
        )
        .with_clipboard("x\r\ny")
        .with_requests(vec![ed(&[(3, 3, "x\ny")], Paste, false, c(6))]),
        E::new(
            "paste: replaces the selection",
            &[("abcd", "")],
            s(1, 3),
            vec![Step::Clipboard("x"), key("ctrl-v")],
            "axd",
            c(2),
        )
        .with_clipboard("x")
        .with_requests(vec![ed(&[(1, 3, "x")], Paste, false, c(2))]),
        E::new(
            "paste: shift-insert",
            &[("ab", "")],
            c(1),
            vec![Step::Clipboard("x"), key("shift-insert")],
            "axb",
            c(2),
        )
        .with_clipboard("x")
        .with_requests(vec![ed(&[(1, 1, "x")], Paste, false, c(2))]),
        E::new(
            "paste: refused by the host",
            &[("ab", "")],
            c(1),
            vec![Step::Clipboard("x"), Step::RefuseNext, key("ctrl-v")],
            "ab",
            c(1),
        )
        .with_clipboard("x")
        .with_requests(vec![refused(&[(1, 1, "x")], Paste, false, c(2))])
        .with_rejected(vec![EditorError::Refused]),
        E::new(
            "copy: the selection with its CRLF ending",
            &[("ab", "\r\n"), ("cd", "")],
            s(1, 5),
            vec![key("ctrl-c")],
            "ab\r\ncd",
            s(1, 5),
        )
        .with_clipboard("b\r\nc"),
        E::new(
            "copy: ctrl-insert",
            &[("abc", "")],
            s(0, 2),
            vec![key("ctrl-insert")],
            "abc",
            s(0, 2),
        )
        .with_clipboard("ab"),
        E::new(
            "cut: removes the selection",
            &[("abc", "")],
            s(0, 2),
            vec![key("ctrl-x")],
            "c",
            c(0),
        )
        .with_clipboard("ab")
        .with_requests(vec![ed(&[(0, 2, "")], Cut, false, c(0))]),
        E::new(
            "cut: shift-delete",
            &[("abc", "")],
            s(2, 0),
            vec![key("shift-delete")],
            "c",
            c(0),
        )
        .with_clipboard("ab")
        .with_requests(vec![ed(&[(0, 2, "")], Cut, false, c(0))]),
        E::new(
            "copy: an empty selection writes nothing",
            &[("abc", "")],
            c(1),
            vec![Step::Clipboard("keep"), key("ctrl-c")],
            "abc",
            c(1),
        )
        .with_clipboard("keep"),
        E::new(
            "cut: an empty selection does nothing",
            &[("abc", "")],
            c(1),
            vec![Step::Clipboard("keep"), key("ctrl-x")],
            "abc",
            c(1),
        )
        .with_clipboard("keep"),
        E::new(
            "copy: a selection with U+0000 is refused",
            &[("a\u{0}b", "")],
            s(0, 3),
            vec![Step::Clipboard("keep"), key("ctrl-c")],
            "a\u{0}b",
            s(0, 3),
        )
        .with_clipboard("keep")
        .with_rejected(vec![EditorError::ClipboardNul]),
        E::new(
            "cut: a selection with U+0000 is refused",
            &[("a\u{0}b", "")],
            s(0, 3),
            vec![Step::Clipboard("keep"), key("ctrl-x")],
            "a\u{0}b",
            s(0, 3),
        )
        .with_clipboard("keep")
        .with_rejected(vec![EditorError::ClipboardNul]),
    ]
}

fn history_cases() -> Vec<EditorCase> {
    use EditKind::{Delete, Typing};
    use EditorCase as E;
    use HistoryStep::{Redo, Undo};
    vec![
        E::new(
            "undo: the caret goes to the end of the changed range",
            &[("ab", "")],
            c(2),
            vec![Step::Commit("x"), key("ctrl-z")],
            "ab",
            c(2),
        )
        .with_requests(vec![
            ed(&[(2, 2, "x")], Typing, false, c(3)),
            history(Undo, true),
        ]),
        E::new(
            "redo: ctrl-y after undo",
            &[("ab", "")],
            c(2),
            vec![Step::Commit("x"), key("ctrl-z"), key("ctrl-y")],
            "abx",
            c(3),
        )
        .with_requests(vec![
            ed(&[(2, 2, "x")], Typing, false, c(3)),
            history(Undo, true),
            history(Redo, true),
        ]),
        E::new(
            "redo: ctrl-shift-z after undo",
            &[("ab", "")],
            c(2),
            vec![Step::Commit("x"), key("ctrl-z"), key("ctrl-shift-z")],
            "abx",
            c(3),
        )
        .with_requests(vec![
            ed(&[(2, 2, "x")], Typing, false, c(3)),
            history(Undo, true),
            history(Redo, true),
        ]),
        E::new(
            "undo: an empty history changes nothing",
            &[("ab", "")],
            c(1),
            vec![key("ctrl-z")],
            "ab",
            c(1),
        )
        .with_requests(vec![history(Undo, false)]),
        E::new(
            "undo: a refused step changes nothing and reports nothing",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x"), Step::RefuseNext, key("ctrl-z")],
            "axb",
            c(2),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            history(Undo, false),
        ]),
        E::new(
            "undo: a typing run is one step",
            &[("ab", "")],
            c(1),
            vec![Step::Commit("x"), Step::Commit("y"), key("ctrl-z")],
            "ab",
            c(1),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            ed(&[(2, 2, "y")], Typing, true, c(3)),
            history(Undo, true),
        ]),
        E::new(
            "undo: a deletion puts the caret after the restored text",
            &[("abc", "")],
            s(1, 2),
            vec![key("backspace"), key("ctrl-z")],
            "abc",
            c(2),
        )
        .with_requests(vec![
            ed(&[(1, 2, "")], Delete, false, c(1)),
            history(Undo, true),
        ]),
    ]
}

fn ime_cases() -> Vec<EditorCase> {
    use EditKind::{Composition, Delete};
    use EditorCase as E;
    vec![
        E::new(
            "IME: composing steps make no request",
            &[("ab", "")],
            c(1),
            vec![mark("ㅎ"), mark("하"), mark("한")],
            "ab",
            c(1),
        )
        .with_composition("한"),
        E::new(
            "IME: a commit is one request",
            &[("ab", "")],
            c(1),
            vec![mark("ㅎ"), mark("하"), mark("한"), Step::Commit("한")],
            "a한b",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 1, "한")], Composition, false, c(4))]),
        E::new(
            "IME: a result followed by the next syllable continues the run",
            &[("ab", "")],
            c(1),
            vec![
                mark("ㅎ"),
                mark("하"),
                mark("한"),
                Step::Commit("한"),
                mark("ㄱ"),
                mark("그"),
                mark("글"),
                Step::Commit("글"),
            ],
            "a한글b",
            c(7),
        )
        .with_requests(vec![
            ed(&[(1, 1, "한")], Composition, false, c(4)),
            ed(&[(4, 4, "글")], Composition, true, c(7)),
        ]),
        E::new(
            "IME: a composition over a selection inside one row",
            &[("abcd", "")],
            s(1, 3),
            vec![mark("ㅎ"), mark("한"), Step::Commit("한")],
            "a한d",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 3, "한")], Composition, false, c(4))]),
        E::new(
            "IME: a composition over a selection keeps the source until the commit",
            &[("abcd", "")],
            s(1, 3),
            vec![mark("ㅎ")],
            "abcd",
            s(1, 3),
        )
        .with_composition("ㅎ"),
        E::new(
            "IME: an empty composing string over a selection deletes it",
            &[("abcd", "")],
            s(1, 3),
            vec![mark("ㅎ"), Step::Mark { text: "", caret: 0 }],
            "ad",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 3, "")], Delete, false, c(1))]),
        E::new(
            "IME: an empty commit over a selection deletes it",
            &[("abcd", "")],
            s(1, 3),
            vec![mark("ㅎ"), Step::Commit("")],
            "ad",
            c(1),
        )
        .with_requests(vec![ed(&[(1, 3, "")], Delete, false, c(1))]),
        E::new(
            "IME: an empty commit without a selection makes no request",
            &[("ab", "")],
            c(1),
            vec![mark("ㅎ"), Step::Commit("")],
            "ab",
            c(1),
        ),
        E::new(
            "IME: a composition over a selection across rows deletes it first",
            &[("ab", "\n"), ("cd", "")],
            s(1, 4),
            vec![mark("ㅎ"), mark("한"), Step::Commit("한")],
            "a한d",
            c(4),
        )
        .with_requests(vec![
            ed(&[(1, 4, "")], Delete, false, c(1)),
            ed(&[(1, 1, "한")], Composition, true, c(4)),
        ]),
        E::new(
            "IME: a refused deletion before a composition starts none",
            &[("ab", "\n"), ("cd", "")],
            s(1, 4),
            vec![Step::RefuseNext, mark("ㅎ")],
            "ab\ncd",
            s(1, 4),
        )
        .with_requests(vec![refused(&[(1, 4, "")], Delete, false, c(1))])
        .with_rejected(vec![EditorError::Refused]),
        E::new(
            "IME: a refused commit ends the composition",
            &[("ab", "")],
            c(1),
            vec![mark("한"), Step::RefuseNext, Step::Commit("한")],
            "ab",
            c(1),
        )
        .with_requests(vec![refused(&[(1, 1, "한")], Composition, false, c(4))])
        .with_rejected(vec![EditorError::Refused]),
        E::new(
            "IME: unmark commits once",
            &[("ab", "")],
            c(1),
            vec![mark("한"), Step::Unmark, Step::Unmark],
            "a한b",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 1, "한")], Composition, false, c(4))]),
        E::new(
            "IME: losing focus commits once",
            &[("ab", "")],
            c(1),
            vec![mark("한"), Step::Blur, Step::Unmark],
            "a한b",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 1, "한")], Composition, false, c(4))]),
        E::new(
            "IME: window deactivation commits once",
            &[("ab", "")],
            c(1),
            vec![mark("한"), Step::Deactivate, Step::Unmark],
            "a한b",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 1, "한")], Composition, false, c(4))]),
        E::new(
            "IME: tab during a composition only commits",
            &[("ab", "")],
            c(1),
            vec![mark("ㅎ"), key("tab")],
            "aㅎb",
            c(4),
        )
        .with_requests(vec![ed(&[(1, 1, "ㅎ")], Composition, false, c(4))]),
        E::new(
            "IME: shift-tab during a composition only commits",
            &[("    ab", "")],
            c(5),
            vec![mark("ㅎ"), key("shift-tab")],
            "    aㅎb",
            c(8),
        )
        .with_requests(vec![ed(&[(5, 5, "ㅎ")], Composition, false, c(8))]),
        E::new(
            "IME: editor keys during a composition do nothing",
            &[("ab", "")],
            c(1),
            vec![
                Step::Clipboard("x"),
                mark("ㅎ"),
                key("ctrl-v"),
                key("backspace"),
                key("ctrl-z"),
            ],
            "ab",
            c(1),
        )
        .with_clipboard("x")
        .with_composition("ㅎ"),
        E::new(
            "IME: an astral character before the caret",
            &[("😀a", "")],
            c(5),
            vec![mark("한"), Step::Commit("한")],
            "😀a한",
            c(8),
        )
        .with_requests(vec![ed(&[(5, 5, "한")], Composition, false, c(8))]),
        E::new(
            "IME: a new source elsewhere keeps the composition at its shifted place",
            &[("ab", "\n"), ("cd", "")],
            c(4),
            vec![
                mark("ㅎ"),
                Step::SetSource {
                    lines: vec![("xab", "\n"), ("cd", "")],
                    change: SourceChange::Replaced {
                        old: 0..0,
                        new: 0..1,
                    },
                },
                mark("한"),
                Step::Commit("한"),
            ],
            "xab\nc한d",
            c(8),
        )
        .with_requests(vec![ed(&[(5, 5, "한")], Composition, false, c(8))]),
        E::new(
            "IME: a new source over the composition drops it",
            &[("ab", "")],
            c(1),
            vec![
                mark("ㅎ"),
                Step::SetSource {
                    lines: vec![("xy", "")],
                    change: SourceChange::Replaced {
                        old: 0..2,
                        new: 0..2,
                    },
                },
            ],
            "xy",
            c(2),
        )
        .with_rejected(vec![EditorError::SourceChanged]),
        E::new(
            "IME: a reset drops the composition",
            &[("ab", "")],
            c(1),
            vec![
                mark("ㅎ"),
                Step::SetSource {
                    lines: vec![("cd", "")],
                    change: SourceChange::Reset,
                },
            ],
            "cd",
            c(0),
        )
        .with_rejected(vec![EditorError::SourceChanged]),
    ]
}

fn pointer_cases() -> Vec<EditorCase> {
    use EditorCase as E;
    vec![
        E::new(
            "pointer: a click places the caret",
            &[("abcdef", "")],
            c(0),
            vec![Step::Click {
                offset: 3,
                shift: false,
            }],
            "abcdef",
            c(3),
        ),
        E::new(
            "pointer: shift-click extends the selection",
            &[("abcdef", "")],
            c(1),
            vec![Step::Click {
                offset: 4,
                shift: true,
            }],
            "abcdef",
            s(1, 4),
        ),
        E::new(
            "pointer: drag selects from the press to the release",
            &[("abcdef", "")],
            c(0),
            vec![Step::Drag { from: 1, to: 4 }],
            "abcdef",
            s(1, 4),
        ),
        E::new(
            "pointer: drag across rows",
            &[("ab", "\n"), ("cd", "")],
            c(0),
            vec![Step::Drag { from: 4, to: 1 }],
            "ab\ncd",
            s(4, 1),
        ),
        E::new(
            "pointer: a click after a tab",
            &[("\tab", "")],
            c(0),
            vec![Step::Click {
                offset: 1,
                shift: false,
            }],
            "\tab",
            c(1),
        ),
        E::new(
            "pointer: a click after a lone carriage return",
            &[("a\rb", "")],
            c(0),
            vec![Step::Click {
                offset: 2,
                shift: false,
            }],
            "a\rb",
            c(2),
        ),
        E::new(
            "pointer: a click on the end row",
            &[("ab", "\n")],
            c(0),
            vec![Step::Click {
                offset: 3,
                shift: false,
            }],
            "ab\n",
            c(3),
        ),
        E::new(
            "pointer: a click after Hangul",
            &[("가나다", "")],
            c(0),
            vec![Step::Click {
                offset: 6,
                shift: false,
            }],
            "가나다",
            c(6),
        ),
    ]
}

fn source_cases() -> Vec<EditorCase> {
    use EditKind::Typing;
    use EditorCase as E;
    vec![
        E::new(
            "source: a change before the selection shifts it",
            &[("abcd", "")],
            s(2, 3),
            vec![Step::SetSource {
                lines: vec![("xabcd", "")],
                change: SourceChange::Replaced {
                    old: 0..0,
                    new: 0..1,
                },
            }],
            "xabcd",
            s(3, 4),
        ),
        E::new(
            "source: a change after the selection keeps it",
            &[("abcd", "")],
            s(0, 1),
            vec![Step::SetSource {
                lines: vec![("abcdx", "")],
                change: SourceChange::Replaced {
                    old: 4..4,
                    new: 4..5,
                },
            }],
            "abcdx",
            s(0, 1),
        ),
        E::new(
            "source: a change across the selection moves the end inside it",
            &[("abcd", "")],
            s(1, 3),
            vec![Step::SetSource {
                lines: vec![("xyzcd", "")],
                change: SourceChange::Replaced {
                    old: 0..2,
                    new: 0..3,
                },
            }],
            "xyzcd",
            s(3, 4),
        ),
        E::new(
            "source: a reset puts the caret at the start",
            &[("abcd", "")],
            c(3),
            vec![Step::SetSource {
                lines: vec![("xy", "\n"), ("z", "")],
                change: SourceChange::Reset,
            }],
            "xy\nz",
            c(0),
        ),
        E::new(
            "source: a reset puts the caret after the byte order mark",
            &[("ab", "")],
            c(5),
            vec![Step::SetSource {
                lines: vec![("cd", "")],
                change: SourceChange::Reset,
            }],
            "\u{feff}cd",
            c(3),
        )
        .with_bom(),
        E::new(
            "source: a new source ends a typing run",
            &[("ab", "")],
            c(1),
            vec![
                Step::Commit("x"),
                Step::SetSource {
                    lines: vec![("axbz", "")],
                    change: SourceChange::Replaced {
                        old: 3..3,
                        new: 3..4,
                    },
                },
                Step::Commit("y"),
            ],
            "axybz",
            c(3),
        )
        .with_requests(vec![
            ed(&[(1, 1, "x")], Typing, false, c(2)),
            ed(&[(2, 2, "y")], Typing, false, c(3)),
        ]),
    ]
}

fn find_cases() -> Vec<EditorCase> {
    use EditKind::{Replace, ReplaceAll};
    use EditorCase as E;
    use FindStatus::{EmptyQuery, Hidden, Matches, NoMatch, Searching};
    vec![
        E::new(
            "find: ctrl-f seeds the word at the caret and asks for a search",
            &[("ab ab ab", "")],
            c(3),
            vec![key("ctrl-f")],
            "ab ab ab",
            c(3),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Searching),
        E::new(
            "find: the active match is the first at or after the selection start",
            &[("ab ab ab", "")],
            c(3),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![0..2, 3..5, 6..8],
                    complete: true,
                },
            ],
            "ab ab ab",
            c(3),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Matches {
            active: 1,
            total: 3,
            complete: true,
        }),
        E::new(
            "find: with no match after the selection start the first is active",
            &[("ab ab ab", "")],
            c(7),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![0..2, 3..5],
                    complete: false,
                },
            ],
            "ab ab ab",
            c(7),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Matches {
            active: 0,
            total: 2,
            complete: false,
        }),
        E::new(
            "find: a complete answer without ranges is no match",
            &[("ab ab", "")],
            c(0),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![],
                    complete: true,
                },
            ],
            "ab ab",
            c(0),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(NoMatch),
        E::new(
            "find: an incomplete answer without ranges stays searching",
            &[("ab ab", "")],
            c(0),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![],
                    complete: false,
                },
            ],
            "ab ab",
            c(0),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Searching),
        E::new(
            "find: a selection inside one row seeds the query",
            &[("foo bar", "")],
            s(4, 7),
            vec![key("ctrl-f")],
            "foo bar",
            s(4, 7),
        )
        .with_finds(vec![find(0, "bar")])
        .with_status(Searching),
        E::new(
            "find: a selection across rows seeds the word at the caret",
            &[("foo", "\n"), ("bar", "")],
            s(1, 5),
            vec![key("ctrl-f")],
            "foo\nbar",
            s(1, 5),
        )
        .with_finds(vec![find(0, "bar")])
        .with_status(Searching),
        E::new(
            "find: without a word at the caret the empty query stays",
            &[("a  b", "")],
            c(2),
            vec![key("ctrl-f")],
            "a  b",
            c(2),
        )
        .with_status(EmptyQuery),
        E::new(
            "find: escape closes the bar",
            &[("ab ab", "")],
            c(0),
            vec![key("ctrl-f"), key("escape")],
            "ab ab",
            c(0),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Hidden),
        E::new(
            "find: a new source drops the matches and asks again",
            &[("ab ab ab", "")],
            c(3),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![0..2, 3..5, 6..8],
                    complete: true,
                },
                Step::SetSource {
                    lines: vec![("xab ab ab", "")],
                    change: SourceChange::Replaced {
                        old: 0..0,
                        new: 0..1,
                    },
                },
            ],
            "xab ab ab",
            c(4),
        )
        .with_finds(vec![find(0, "ab"), find(1, "ab")])
        .with_status(Searching),
        E::new(
            "find: replace is refused while searching",
            &[("ab ab", "")],
            c(0),
            vec![
                key("ctrl-f"),
                key("ctrl-h"),
                key("ctrl-enter"),
                key("enter"),
            ],
            "ab ab",
            c(0),
        )
        .with_finds(vec![find(0, "ab")])
        .with_status(Searching),
        E::new(
            "find: replace the active match through the owner",
            &[("ab ab", "")],
            c(0),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![0..2, 3..5],
                    complete: true,
                },
                key("ctrl-h"),
                key("enter"),
                Step::OwnerEdit {
                    edits: text_edits(&[(0, 2, "")]),
                    kind: Replace,
                    selection_after: None,
                },
            ],
            " ab",
            c(0),
        )
        .with_requests(vec![ed(&[(0, 2, "")], Replace, false, c(0))])
        .with_finds(vec![find(0, "ab"), find(1, "ab")])
        .with_replaces(vec![ReplaceRequest {
            find: find(0, "ab"),
            replacement: SharedString::new_static(""),
            scope: ReplaceScope::Active(0..2),
        }])
        .with_status(Searching),
        E::new(
            "find: replace all is one request",
            &[("ab ab", "")],
            c(0),
            vec![
                key("ctrl-f"),
                Step::Answer {
                    ranges: vec![0..2, 3..5],
                    complete: true,
                },
                key("ctrl-h"),
                key("ctrl-enter"),
                Step::OwnerEdit {
                    edits: text_edits(&[(0, 2, ""), (3, 5, "")]),
                    kind: ReplaceAll,
                    selection_after: None,
                },
            ],
            " ",
            c(1),
        )
        .with_requests(vec![ed(&[(0, 2, ""), (3, 5, "")], ReplaceAll, false, c(1))])
        .with_finds(vec![find(0, "ab"), find(1, "ab")])
        .with_replaces(vec![ReplaceRequest {
            find: find(0, "ab"),
            replacement: SharedString::new_static(""),
            scope: ReplaceScope::All,
        }])
        .with_status(Searching),
    ]
}

/// Ranges both inputs reject with the same error, changing nothing.
pub fn utf16_reject_cases() -> Vec<Utf16RejectCase> {
    let case = |name, text, range, error| Utf16RejectCase {
        name,
        text,
        range,
        error,
    };
    vec![
        // Written as a struct: a reversed range literal is what the case is about.
        case(
            "reversed",
            "ab",
            Range { start: 2, end: 1 },
            InputError::InvalidRange,
        ),
        case("end outside", "ab", 0..3, InputError::InvalidRange),
        case("start outside", "ab", 3..3, InputError::InvalidRange),
        case(
            "inside a surrogate pair",
            "a😀b",
            2..2,
            InputError::SplitSurrogate,
        ),
        case(
            "end inside a surrogate pair",
            "a😀b",
            1..2,
            InputError::SplitSurrogate,
        ),
        case(
            "start inside a surrogate pair after Hangul",
            "한😀",
            2..3,
            InputError::SplitSurrogate,
        ),
    ]
}
