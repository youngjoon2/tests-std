//! `PlainText`, `split_lines` and `RecordingHost`: a source and a host for the document editor,
//! written without the widget (S1-CG plan 4.1).
//!
//! These are fixture logic, not hand-written values: the recording host needs a line splitter
//! to build the next source after a request. None of it calls widget code; each has its own
//! table test in the integration target's module `fixture`.
use crate::editor::{EditRequest, EditorHost, EditorSource, HistoryReply, HistoryStep, SourceLine};
use gpui::{App, Window};
use std::{cell::RefCell, ops::Range, rc::Rc};

/// The byte order mark, U+FEFF (three bytes in UTF-8).
pub const BOM: &str = "\u{feff}";

/// An [`EditorSource`] built from `(content, ending)` pairs and a byte-order-mark flag, with the
/// line rules of `hbs_text`: an ending is `"\n"`, `"\r\n"`, or `""` on the last line only; a
/// carriage return inside the content is content; an empty text has no line; a text that is
/// only a byte order mark has one line with empty content and no ending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlainText {
    bom: bool,
    lines: Vec<(String, &'static str)>,
    /// Offset of each line's first content byte.
    starts: Vec<usize>,
    text: String,
}

impl PlainText {
    /// The text of `lines` after an optional byte order mark. Panics, naming the line, when the
    /// pairs break the line rules above, so that a fixture value cannot describe a text that
    /// `hbs_text` would split differently.
    pub fn new(bom: bool, lines: &[(&str, &str)]) -> PlainText {
        if bom && lines.is_empty() {
            panic!("a text with a byte order mark has a first line; write (\"\", \"\")");
        }
        let mut text = String::new();
        if bom {
            text.push_str(BOM);
        }
        let mut owned = Vec::with_capacity(lines.len());
        let mut starts = Vec::with_capacity(lines.len());
        for (index, &(content, ending)) in lines.iter().enumerate() {
            let last = index + 1 == lines.len();
            let ending: &'static str = match ending {
                "\n" => "\n",
                "\r\n" => "\r\n",
                "" if last => "",
                other => panic!("line {index}: ending {other:?} is not LF or CRLF"),
            };
            if content.contains('\n') {
                panic!("line {index}: content {content:?} holds a line feed");
            }
            if ending == "\n" && content.ends_with('\r') {
                panic!("line {index}: content {content:?} and LF make a CRLF ending");
            }
            if content.is_empty() && ending.is_empty() && !(bom && lines.len() == 1) {
                panic!("line {index}: a line has at least one byte");
            }
            if index == 0 && content.starts_with(BOM) {
                panic!("line 0: write a byte order mark with the flag, not in the content");
            }
            starts.push(text.len());
            text.push_str(content);
            text.push_str(ending);
            owned.push((content.to_owned(), ending));
        }
        PlainText {
            bom,
            lines: owned,
            starts,
            text,
        }
    }

    /// The whole text, byte order mark included.
    pub fn bytes(&self) -> &str {
        &self.text
    }

    /// Whether the text starts with a byte order mark.
    pub fn bom(&self) -> bool {
        self.bom
    }

    /// The `(content, ending)` pairs.
    pub fn lines(&self) -> Vec<(&str, &str)> {
        self.lines
            .iter()
            .map(|(content, ending)| (content.as_str(), *ending))
            .collect()
    }
}

impl EditorSource for PlainText {
    fn len(&self) -> usize {
        self.text.len()
    }
    fn line_count(&self) -> usize {
        self.lines.len()
    }
    fn line(&self, index: usize) -> Option<SourceLine<'_>> {
        let (content, ending) = self.lines.get(index)?;
        Some(SourceLine {
            start: self.starts[index],
            text: content,
            ending,
        })
    }
    fn line_at(&self, offset: usize) -> Option<usize> {
        if offset > self.text.len() {
            return None;
        }
        let Some((_, last_ending)) = self.lines.last() else {
            return Some(0);
        };
        if offset == self.text.len() && !last_ending.is_empty() {
            return Some(self.lines.len());
        }
        // The first line also holds the byte order mark before its first content byte.
        Some(
            self.starts
                .partition_point(|&start| start <= offset)
                .saturating_sub(1),
        )
    }
}

/// The fixture's own line splitter: LF and CRLF are endings, a lone CR is content, a leading
/// byte order mark is kept apart.
pub fn split_lines(text: &str) -> PlainText {
    let (bom, rest) = match text.strip_prefix(BOM) {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let mut lines = Vec::new();
    let mut tail = rest;
    while let Some(at) = tail.find('\n') {
        let (line, after) = tail.split_at(at + 1);
        lines.push(match line.strip_suffix("\r\n") {
            Some(content) => (content, "\r\n"),
            None => (&line[..line.len() - 1], "\n"),
        });
        tail = after;
    }
    if !tail.is_empty() || (bom && lines.is_empty()) {
        lines.push((tail, ""));
    }
    PlainText::new(bom, &lines)
}

/// One call the widget made on a [`RecordingHost`], with whether the host answered `Some`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostCall {
    Edit { request: EditRequest, applied: bool },
    History { step: HistoryStep, applied: bool },
}

#[derive(Clone, Debug)]
struct HistoryEntry {
    before: Rc<PlainText>,
    after: Rc<PlainText>,
}

#[derive(Debug)]
struct HostState {
    text: Rc<PlainText>,
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    /// The newest undo entry is an edit with nothing after it, so `continues` may join it.
    joinable: bool,
    refuse_next: bool,
    calls: Vec<HostCall>,
}

/// An [`EditorHost`] over a [`PlainText`]. It records every call, applies a request by plain
/// byte replacement and [`split_lines`], keeps the texts before and after each step for undo
/// and redo, and joins a request with `continues` to the newest step when that step is an
/// edit with no undo, redo or [`RecordingHost::set_text`] after it.
///
/// It refuses (answers `None`) the call after [`RecordingHost::refuse_next`], a history step
/// with nothing to step to, and a request whose ranges are not ascending, overlap, leave the
/// text, are not on scalar boundaries, or split a byte order mark or a CRLF ending.
#[derive(Debug)]
pub struct RecordingHost {
    state: RefCell<HostState>,
}

impl RecordingHost {
    pub fn new(text: PlainText) -> RecordingHost {
        RecordingHost {
            state: RefCell::new(HostState {
                text: Rc::new(text),
                undo: Vec::new(),
                redo: Vec::new(),
                joinable: false,
                refuse_next: false,
                calls: Vec::new(),
            }),
        }
    }

    /// The current text as a source for the widget.
    pub fn source(&self) -> Rc<PlainText> {
        self.state.borrow().text.clone()
    }

    /// The current text.
    pub fn bytes(&self) -> String {
        self.state.borrow().text.bytes().to_owned()
    }

    /// Every call so far, in order.
    pub fn requests(&self) -> Vec<HostCall> {
        self.state.borrow().calls.clone()
    }

    /// The next call, of either kind, is answered `None`.
    pub fn refuse_next(&self) {
        self.state.borrow_mut().refuse_next = true;
    }

    /// The owner changed the text elsewhere: `text` becomes current and the history is cleared.
    pub fn set_text(&self, text: PlainText) {
        let mut state = self.state.borrow_mut();
        state.text = Rc::new(text);
        state.undo.clear();
        state.redo.clear();
        state.joinable = false;
    }

    /// What [`EditorHost::edit`] does, without a window.
    pub fn apply_edit(&self, request: &EditRequest) -> Option<Rc<PlainText>> {
        let mut state = self.state.borrow_mut();
        let refused = std::mem::take(&mut state.refuse_next);
        let next = if refused {
            None
        } else {
            apply(&state.text, request)
        };
        state.calls.push(HostCall::Edit {
            request: request.clone(),
            applied: next.is_some(),
        });
        let next = Rc::new(next?);
        let before = state.text.clone();
        let join = request.continues && state.joinable;
        match state.undo.last_mut() {
            Some(entry) if join => entry.after = next.clone(),
            _ => state.undo.push(HistoryEntry {
                before,
                after: next.clone(),
            }),
        }
        state.redo.clear();
        state.joinable = true;
        state.text = next.clone();
        Some(next)
    }

    /// What [`EditorHost::history`] does, without a window: the text after the step and the
    /// changed range in it.
    pub fn apply_history(&self, step: HistoryStep) -> Option<(Rc<PlainText>, Range<usize>)> {
        let mut state = self.state.borrow_mut();
        let refused = std::mem::take(&mut state.refuse_next);
        let entry = if refused {
            None
        } else {
            match step {
                HistoryStep::Undo => state.undo.pop(),
                HistoryStep::Redo => state.redo.pop(),
            }
        };
        state.calls.push(HostCall::History {
            step,
            applied: entry.is_some(),
        });
        let entry = entry?;
        let (from, to) = match step {
            HistoryStep::Undo => (entry.after.clone(), entry.before.clone()),
            HistoryStep::Redo => (entry.before.clone(), entry.after.clone()),
        };
        match step {
            HistoryStep::Undo => state.redo.push(entry),
            HistoryStep::Redo => state.undo.push(entry),
        }
        state.joinable = false;
        state.text = to.clone();
        let changed = changed_range(from.bytes(), to.bytes());
        Some((to, changed))
    }
}

impl EditorHost for RecordingHost {
    fn edit(
        &self,
        request: &EditRequest,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Rc<dyn EditorSource>> {
        self.apply_edit(request)
            .map(|text| text as Rc<dyn EditorSource>)
    }
    fn history(&self, step: HistoryStep, _: &mut Window, _: &mut App) -> Option<HistoryReply> {
        self.apply_history(step)
            .map(|(text, changed)| HistoryReply {
                source: text,
                changed,
            })
    }
}

/// Whether `offset` is a place a request or a caret may name in `text`: inside the text, on a
/// scalar boundary, not before or inside the byte order mark and not between the two bytes of
/// a CRLF ending.
pub fn valid_offset(text: &PlainText, offset: usize) -> bool {
    let bytes = text.bytes();
    if offset > bytes.len() || !bytes.is_char_boundary(offset) {
        return false;
    }
    if text.bom() && offset < BOM.len() {
        return false;
    }
    let raw = bytes.as_bytes();
    !(offset > 0 && offset < raw.len() && raw[offset - 1] == b'\r' && raw[offset] == b'\n')
}

/// The text after `request`, or `None` when its ranges break the rules of [`EditRequest`].
fn apply(text: &PlainText, request: &EditRequest) -> Option<PlainText> {
    let mut end = 0;
    for edit in &request.edits {
        let range = &edit.range;
        if range.start < end
            || range.start > range.end
            || !valid_offset(text, range.start)
            || !valid_offset(text, range.end)
        {
            return None;
        }
        end = range.end;
    }
    let mut next = text.bytes().to_owned();
    for edit in request.edits.iter().rev() {
        next.replace_range(edit.range.clone(), &edit.text);
    }
    Some(split_lines(&next))
}

/// The smallest range of `to` that, put in place of the matching range of `from`, turns `from`
/// into `to`: the two texts compared from both ends, stopping at scalar boundaries.
pub fn changed_range(from: &str, to: &str) -> Range<usize> {
    let prefix: usize = from
        .chars()
        .zip(to.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let room = from.len().min(to.len()) - prefix;
    let mut suffix = 0;
    for (a, b) in from.chars().rev().zip(to.chars().rev()) {
        if a != b || suffix + a.len_utf8() > room {
            break;
        }
        suffix += a.len_utf8();
    }
    prefix..to.len() - suffix
}
