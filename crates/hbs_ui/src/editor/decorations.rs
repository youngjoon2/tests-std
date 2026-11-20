//! Decorations over byte ranges (contract 28, kit share; S2-CG plan 5.2): the owner's token
//! spans in the six token colours and its diagnostic marks, checked off the foreground by
//! `Decorations::new` and drawn by the widget for its current generation only.
//!
//! `Decorations::new` is pure and makes no gpui call, so an owner runs it on the background
//! executor over the text it built the spans for (`hbs_ui.md` 28.2). Besides the checks it
//! splits every mark at row ends into per-row segments, so that a frame finds the segments of
//! its painted rows by position, as it finds the find matches, also when a mark starts far
//! above the viewport and is longer than it.
use super::EditorError;
use crate::{StatusTone, icons::Icon, theme::Token};
use gpui::SharedString;
use std::{ops::Range, sync::Arc};

/// The most token spans, the most marks, and the most row segments of the marks one
/// [`Decorations`] holds (ours, S2-CG plan 5.2). More is [`EditorError::TooManySpans`], never a
/// cut.
pub const DECORATION_SPANS_MAX: usize = 1 << 20;
/// The edits the widget remembers between two `set_decorations` to map the spans it paints
/// (ours, S2-CG plan 5.2 item 5). Above it, and after `set_source(Reset)`, the decorations are
/// dropped until the owner's next set.
pub const DECORATION_PENDING_EDITS_MAX: usize = 256;
/// The lines of one mark message the strip under the text shows (ours, `ux.md` 4.8). A longer
/// message ends its last shown line with `외 {n}줄`.
pub const MARK_MESSAGE_LINES_MAX: usize = 4;

/// One of the six token colours of `ux.md` 4 and 9 ("구문 색"). Which language token is which
/// kind is the owner's table (`hbs_view_source`); the widget knows no language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    Keyword,
    Name,
    Command,
    Literal,
    Text,
    Comment,
}

impl TokenKind {
    /// The six kinds, in the order of the table of `ux.md` 9.
    pub const ALL: [TokenKind; 6] = [
        TokenKind::Keyword,
        TokenKind::Name,
        TokenKind::Command,
        TokenKind::Literal,
        TokenKind::Text,
        TokenKind::Comment,
    ];
}

/// A byte range of the text to paint in the colour of `kind`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenSpan {
    pub range: Range<usize>,
    pub kind: TokenKind,
}

/// How a mark is drawn: the status token of `ux.md` 9 of the same name for its underline, and
/// the icon of its strip label. A presentation style; the kit knows no severity (the owner's
/// table maps a severity to a style, `hbs_view_source`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarkStyle {
    Error,
    Warning,
    Info,
    Hint,
}

impl MarkStyle {
    /// The four styles.
    pub const ALL: [MarkStyle; 4] = [
        MarkStyle::Error,
        MarkStyle::Warning,
        MarkStyle::Info,
        MarkStyle::Hint,
    ];
}

/// A painted diagnostic. The widget checks neither `label` nor `message` for meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// May be empty: a mark at one place.
    pub range: Range<usize>,
    pub style: MarkStyle,
    /// The owner's word for this mark (`ux.md` 3, the axis "진단", or `풀리지 않음`), shown with
    /// the icon of `style` in the strip under the text.
    pub label: SharedString,
    /// May hold line breaks; the strip shows it line by line.
    pub message: SharedString,
    /// The owner has at least one quick fix for this mark (`ShowQuickFixes` asks for it).
    pub has_fix: bool,
}

/// The part of one mark that lies in one row: the mark's index in [`Decorations::marks`] and
/// the bytes of the mark in that row (the row's ending included when the mark goes on past
/// it). A mark gets one segment per row it has bytes in; an empty mark gets one empty segment
/// in the row of its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkSegment {
    pub mark: usize,
    pub range: Range<usize>,
}

/// Checked token spans and marks of one text, with the marks split into row segments. Made by
/// [`Decorations::new`] only; cheap to clone (the arrays are shared) and `Send`, so an owner
/// can build it on the background executor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decorations {
    tokens: Arc<[TokenSpan]>,
    marks: Arc<[Mark]>,
    segments: Arc<[MarkSegment]>,
    /// The start of the row each segment lies in, in the order of `segments`: a frame finds
    /// the first segment of a row by position without the rows of the text.
    segment_rows: Arc<[usize]>,
    stale: bool,
}

impl Decorations {
    /// Checks `tokens` and `marks` against `text`, the text the owner made them for, and splits
    /// the marks into row segments. Pure: no gpui call, so it runs off the foreground; its
    /// cost follows the length of `text` and the number of spans.
    ///
    /// The checks, in this order (`hbs_ui.md` 28.2):
    /// 1. more than [`DECORATION_SPANS_MAX`] token spans or marks: `TooManySpans`;
    /// 2. token spans in order: the first one that is empty (a reversed range included),
    ///    leaves the text, does not lie on scalar boundaries, or starts before the end of the
    ///    one before it: `InvalidSpan { index }`;
    /// 3. marks in order: the first one that is reversed, leaves the text, does not lie on
    ///    scalar boundaries, or starts before the start of the one before it:
    ///    `InvalidMark { index }`. Marks may be empty, overlap and nest;
    /// 4. more than [`DECORATION_SPANS_MAX`] row segments of all marks together:
    ///    `TooManySpans`.
    ///
    /// Rows are the lines of `text` as `hbs_text` cuts them: a line ends after LF (so CRLF
    /// ends a line and a lone CR is content); a text that is empty or ends with a line ending
    /// has an empty end row. The segments are ordered by their start and, for equal starts, by
    /// the mark's index, so a frame finds the first segment of its first painted row by
    /// position.
    pub fn new(
        text: &str,
        tokens: Vec<TokenSpan>,
        marks: Vec<Mark>,
        stale: bool,
    ) -> Result<Decorations, EditorError> {
        if tokens.len() > DECORATION_SPANS_MAX || marks.len() > DECORATION_SPANS_MAX {
            return Err(EditorError::TooManySpans);
        }
        let on_text = |range: &Range<usize>| {
            range.start <= range.end
                && range.end <= text.len()
                && text.is_char_boundary(range.start)
                && text.is_char_boundary(range.end)
        };
        let mut end = 0;
        for (index, span) in tokens.iter().enumerate() {
            if span.range.is_empty() || !on_text(&span.range) || span.range.start < end {
                return Err(EditorError::InvalidSpan { index });
            }
            end = span.range.end;
        }
        let mut start = 0;
        for (index, mark) in marks.iter().enumerate() {
            if !on_text(&mark.range) || mark.range.start < start {
                return Err(EditorError::InvalidMark { index });
            }
            start = mark.range.start;
        }
        let rows = row_starts(text);
        let count = marks.iter().fold(0usize, |count, mark| {
            count.saturating_add(touched_rows(&rows, &mark.range).len())
        });
        if count > DECORATION_SPANS_MAX {
            return Err(EditorError::TooManySpans);
        }
        let mut segments = Vec::with_capacity(count);
        for (index, mark) in marks.iter().enumerate() {
            for row in touched_rows(&rows, &mark.range) {
                let row_start = rows.get(row).copied().unwrap_or(text.len());
                let row_end = rows.get(row + 1).copied().unwrap_or(text.len());
                segments.push((
                    row_start,
                    MarkSegment {
                        mark: index,
                        range: mark.range.start.max(row_start)..mark.range.end.min(row_end),
                    },
                ));
            }
        }
        segments.sort_by_key(|(_, segment)| (segment.range.start, segment.mark));
        let segment_rows: Arc<[usize]> = segments.iter().map(|(row, _)| *row).collect();
        let segments: Arc<[MarkSegment]> =
            segments.into_iter().map(|(_, segment)| segment).collect();
        Ok(Decorations {
            tokens: tokens.into(),
            marks: marks.into(),
            segments,
            segment_rows,
            stale,
        })
    }

    /// The token spans, ascending and not overlapping, as given.
    pub fn tokens(&self) -> &[TokenSpan] {
        &self.tokens
    }
    /// The marks, ascending by start, as given.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }
    /// The row segments of the marks, ordered by start and then by mark index.
    pub fn segments(&self) -> &[MarkSegment] {
        &self.segments
    }
    /// The owner said the marks are stale. The widget also draws them stale after an edit of
    /// its own (`hbs_ui.md` 28.4).
    pub fn stale(&self) -> bool {
        self.stale
    }

    /// The index of the first segment that may hold a byte or a place at or after `at`: the
    /// first segment of the row of the last segment that starts before `at` (a segment of an
    /// earlier row ends before `at`). A frame starts there and looks at the rows it paints.
    pub(super) fn segments_from(&self, at: usize) -> usize {
        let before = self
            .segments
            .partition_point(|segment| segment.range.start < at);
        let Some(last) = before.checked_sub(1) else {
            return 0;
        };
        let row = self.segment_rows[last];
        self.segment_rows[..before].partition_point(|&start| start < row)
    }
}

/// The theme token a token kind is painted in (`hbs_ui.md` 28.4; `ux.md` 9, "구문 색"): the One
/// theme's `syntax` key of the same meaning.
pub(super) fn kind_token(kind: TokenKind) -> Token {
    match kind {
        TokenKind::Keyword => Token::SyntaxKeyword,
        TokenKind::Name => Token::SyntaxVariable,
        TokenKind::Command => Token::SyntaxFunction,
        TokenKind::Literal => Token::SyntaxNumber,
        TokenKind::Text => Token::SyntaxString,
        TokenKind::Comment => Token::SyntaxComment,
    }
}

/// The status token of a mark's underline and of its strip label (`hbs_ui.md` 28.4; `ux.md`
/// 9, the status tokens): the token of the same name.
pub(super) fn style_token(style: MarkStyle) -> Token {
    match style {
        MarkStyle::Error => Token::Error,
        MarkStyle::Warning => Token::Warning,
        MarkStyle::Info => Token::Info,
        MarkStyle::Hint => Token::Hint,
    }
}

/// The icon of a mark style in the strip (`hbs_ui.md` 28.4, [출발점]): `Info` and `Hint` share
/// an icon and differ by their word.
pub(super) fn style_icon(style: MarkStyle) -> Icon {
    match style {
        MarkStyle::Error => Icon::Error,
        MarkStyle::Warning => Icon::Warning,
        MarkStyle::Info | MarkStyle::Hint => Icon::Info,
    }
}

/// The tone of the kit's status label for a mark style.
pub(super) fn style_tone(style: MarkStyle) -> StatusTone {
    match style {
        MarkStyle::Error => StatusTone::Error,
        MarkStyle::Warning => StatusTone::Warning,
        MarkStyle::Info => StatusTone::Info,
        MarkStyle::Hint => StatusTone::Hint,
    }
}

/// The offset where each row starts: 0, and the offset after every LF. A text that is empty
/// or ends with LF thus ends with its empty end row.
fn row_starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(
            text.bytes()
                .enumerate()
                .filter(|(_, byte)| *byte == b'\n')
                .map(|(at, _)| at + 1),
        )
        .collect()
}

/// The row that holds `offset`: the last row that starts at or before it.
fn row_at(rows: &[usize], offset: usize) -> usize {
    rows.partition_point(|&start| start <= offset)
        .saturating_sub(1)
}

/// The rows a mark has bytes in; for an empty mark, the row of its place. A mark that ends at
/// the start of a row has no bytes in that row.
fn touched_rows(rows: &[usize], range: &Range<usize>) -> Range<usize> {
    let first = row_at(rows, range.start);
    if range.is_empty() {
        return first..first + 1;
    }
    first..row_at(rows, range.end - 1) + 1
}
