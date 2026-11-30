//! Decorations of the document editor (contract 28, kit share; S2-CG plan 1.2 "decorations
//! and menu frames"; package S2-G1): token colours and mark styles in the frame record, nested,
//! overlapping, long, multi-row and empty marks, the visited-span bound over 50 000 spans, a
//! late generation, the shift after an insertion before, inside and after a span, after
//! `Replaced` and after a history step, the drop after `Reset` and above the edit bound, given
//! and edited staleness, the mark message strip, the frame of a zero viewport, and
//! `set_options`. The cases are the list of `hbs_ui.md` 28.14.
//!
//! Geometry is computed from the rules and the test platform's glyph advance (0.6 of the font
//! size for every glyph of one UTF-16 unit), as `../editor/frame.rs` does.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::{
    editor::{Editor, lines},
    support::WINDOW,
};
use gpui::{Bounds, Hsla, Pixels, TestAppContext, Window, px, size};
use hbs_ui::{
    editor::{
        DECORATION_PENDING_EDITS_MAX, Decorations, EditKind, EditorAction, EditorEvent,
        EditorFrame, EditorOptions, LineBreak, MARK_MESSAGE_LINES_MAX, Mark, MarkStyle, Selection,
        SourceChange, TextEdit, TokenKind, TokenSpan,
    },
    fixtures::text::{HostCall, PlainText, split_lines},
    theme::Token,
};
use std::{ops::Range, rc::Rc};

/// The content font of the default appearance, its row height and glyph advance.
const FONT: f32 = 15.;
const ROW: f32 = FONT * 1.5;
const ADVANCE: f32 = FONT * 0.6;

fn span(range: Range<usize>, kind: TokenKind) -> TokenSpan {
    TokenSpan { range, kind }
}

fn mark(range: Range<usize>, style: MarkStyle, label: &str) -> Mark {
    Mark {
        range,
        style,
        label: label.to_owned().into(),
        message: "견본 메시지".into(),
        has_fix: false,
    }
}

/// Sets decorations made over the editor's current bytes for its current generation and
/// draws; returns what `set_decorations` answered.
fn set(editor: &mut Editor, tokens: Vec<TokenSpan>, marks: Vec<Mark>, stale: bool) -> bool {
    let text = editor.bytes();
    let decorations = Decorations::new(&text, tokens, marks, stale).unwrap();
    let generation = editor.harness.read(|widget, _| widget.generation());
    let taken = editor
        .harness
        .update(|widget, _, cx| widget.set_decorations(generation, decorations, cx))
        .unwrap();
    editor.settle();
    taken
}

fn frame(editor: &mut Editor) -> EditorFrame {
    editor.harness.read(|widget, _| widget.frame().clone())
}

fn color(editor: &mut Editor, token: Token) -> Hsla {
    editor.harness.style().theme.color(token)
}

/// Whether a quad of `color` was painted over `bounds`; paint snaps quads to device pixels,
/// so each edge may lie up to one device pixel away.
fn painted(window: &Window, bounds: Bounds<Pixels>, color: Hsla) -> bool {
    let scale = window.scale_factor();
    let near = |painted: f32, wanted: Pixels| (painted - f32::from(wanted) * scale).abs() <= 1.;
    window.painted_quads().iter().any(|quad| {
        quad.background == color.into()
            && near(quad.bounds.left().as_f32(), bounds.left())
            && near(quad.bounds.right().as_f32(), bounds.right())
            && near(quad.bounds.top().as_f32(), bounds.top())
            && near(quad.bounds.bottom().as_f32(), bounds.bottom())
    })
}

fn quad_painted(editor: &mut Editor, bounds: Bounds<Pixels>, color: Hsla) -> bool {
    editor
        .harness
        .cx
        .update(|window, _| painted(window, bounds, color))
}

fn near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() < px(0.5)
}

/// Puts the caret at `at` and brings it into view (`set_selection` does not scroll).
fn reveal(editor: &mut Editor, at: usize) {
    editor.select(Selection::caret(at));
    editor
        .harness
        .update(|widget, window, cx| widget.reveal(at..at, window, cx))
        .unwrap();
    editor.settle();
}

/// The painted rows whose bottom edge, where an underline lies, is inside the text viewport.
fn underlined_rows(frame: &EditorFrame) -> Vec<usize> {
    let text = frame.text.unwrap();
    frame
        .rows
        .iter()
        .filter(|row| {
            row.bounds.bottom() > text.top() && row.bounds.bottom() <= text.bottom() + px(0.5)
        })
        .map(|row| row.row)
        .collect()
}

/// The marks of a frame as (mark, range, style, stale).
fn marks_of(frame: &EditorFrame) -> Vec<(usize, Range<usize>, MarkStyle, bool)> {
    frame
        .marks
        .iter()
        .map(|mark| (mark.mark, mark.range.clone(), mark.style, mark.stale))
        .collect()
}

/// `count` LF rows `행 {n:05} 내용` (17 bytes each with the ending), the last without ending.
fn many(count: usize) -> PlainText {
    let rows: Vec<String> = (0..count).map(|n| format!("행 {n:05} 내용")).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    lines(&rows)
}

/// The bytes of one row of [`many`] with its ending.
const MANY_ROW: usize = 17;

/// `key name cmd` LF, `12 "s" # c` LF, `end`: rows at 0, 13 and 24.
fn sample() -> PlainText {
    lines(&["key name cmd", "12 \"s\" # c", "end"])
}

fn sample_tokens() -> Vec<TokenSpan> {
    vec![
        span(0..3, TokenKind::Keyword),
        span(4..8, TokenKind::Name),
        span(9..12, TokenKind::Command),
        span(13..15, TokenKind::Literal),
        span(16..19, TokenKind::Text),
        span(20..23, TokenKind::Comment),
    ]
}

// ---- drawing and the frame record ----

#[gpui::test]
fn token_spans_are_painted_in_the_six_syntax_tokens_and_marks_in_their_status_tokens(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, sample(), &[]);
    let marks = vec![
        mark(0..3, MarkStyle::Error, "문제"),
        mark(4..8, MarkStyle::Warning, "경고"),
        mark(13..15, MarkStyle::Unresolved, "풀리지 않음"),
        mark(20..23, MarkStyle::Info, "정보"),
        mark(24..27, MarkStyle::Hint, "힌트"),
    ];
    // The caret away from every mark: no strip.
    editor.select(Selection::caret(10));
    assert!(set(&mut editor, sample_tokens(), marks, false));
    let shown = frame(&mut editor);
    assert_eq!(
        shown.tokens,
        [
            (0..3, Token::SyntaxKeyword),
            (4..8, Token::SyntaxVariable),
            (9..12, Token::SyntaxFunction),
            (13..15, Token::SyntaxNumber),
            (16..19, Token::SyntaxString),
            (20..23, Token::SyntaxComment),
        ]
    );
    assert_eq!(
        marks_of(&shown),
        [
            (0, 0..3, MarkStyle::Error, false),
            (1, 4..8, MarkStyle::Warning, false),
            (2, 13..15, MarkStyle::Unresolved, false),
            (3, 20..23, MarkStyle::Info, false),
            (4, 24..27, MarkStyle::Hint, false),
        ]
    );
    assert!(shown.decorations.present && !shown.decorations.stale);
    assert_eq!(shown.mark_message, None);
    // Each underline lies along its bytes at the bottom of its row, in its status token.
    let text = shown.text.unwrap();
    for (frame_mark, (token, row, columns)) in shown.marks.iter().zip([
        (Token::Error, 0, 0..3),
        (Token::Warning, 0, 4..8),
        (Token::Error, 1, 0..2),
        (Token::Info, 1, 7..10),
        (Token::Hint, 2, 0..3),
    ]) {
        let bounds = frame_mark.bounds;
        assert!(
            near(
                bounds.left(),
                text.left() + px(ADVANCE * columns.start as f32)
            ),
            "{bounds:?}"
        );
        assert!(
            near(
                bounds.right(),
                text.left() + px(ADVANCE * columns.end as f32)
            ),
            "{bounds:?}"
        );
        assert!(
            near(bounds.bottom(), text.top() + px(ROW * (row + 1) as f32)),
            "{bounds:?}"
        );
        assert!(bounds.size.height > px(0.) && bounds.size.height < px(ROW / 4.));
        let wanted = color(&mut editor, token);
        assert!(quad_painted(&mut editor, bounds, wanted), "{token:?}");
    }
}

#[gpui::test]
fn nested_and_overlapping_marks_each_draw_their_own_underline(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["abcdefghij"]), &[]);
    let marks = vec![
        // Nests the next one and overlaps the third.
        mark(0..8, MarkStyle::Warning, "경고"),
        mark(2..4, MarkStyle::Error, "문제"),
        mark(6..10, MarkStyle::Hint, "힌트"),
        // The same start as the one before.
        mark(6..7, MarkStyle::Unresolved, "풀리지 않음"),
    ];
    editor.select(Selection::caret(5));
    set(&mut editor, Vec::new(), marks, false);
    let mut drawn = marks_of(&frame(&mut editor));
    drawn.sort_by_key(|(mark, ..)| *mark);
    assert_eq!(
        drawn,
        [
            (0, 0..8, MarkStyle::Warning, false),
            (1, 2..4, MarkStyle::Error, false),
            (2, 6..10, MarkStyle::Hint, false),
            (3, 6..7, MarkStyle::Unresolved, false),
        ]
    );
}

#[gpui::test]
fn a_mark_over_rows_draws_a_segment_per_row_and_an_empty_mark_one_space_advance(
    cx: &mut TestAppContext,
) {
    // `ab` LF `cd` CRLF `ef`: rows at 0, 3 and 7.
    let mut editor = Editor::new(cx, split_lines("ab\ncd\r\nef"), &[]);
    let marks = vec![
        // From the middle of row 0 over its ending into row 2.
        mark(1..8, MarkStyle::Error, "문제"),
        // A place inside row 1.
        mark(4..4, MarkStyle::Hint, "힌트"),
    ];
    editor.select(Selection::caret(9));
    set(&mut editor, Vec::new(), marks, false);
    let shown = frame(&mut editor);
    let mut drawn = marks_of(&shown);
    drawn.sort_by_key(|(mark, range, ..)| (*mark, range.start));
    assert_eq!(
        drawn,
        [
            (0, 1..3, MarkStyle::Error, false),
            (0, 3..7, MarkStyle::Error, false),
            (0, 7..8, MarkStyle::Error, false),
            (1, 4..4, MarkStyle::Hint, false),
        ]
    );
    let text = shown.text.unwrap();
    let bounds_of = |mark: usize, start: usize| {
        shown
            .marks
            .iter()
            .find(|frame| frame.mark == mark && frame.range.start == start)
            .unwrap()
            .bounds
    };
    // A segment that goes on over its row's ending gets one more space advance.
    let row0 = bounds_of(0, 1);
    assert!(near(row0.left(), text.left() + px(ADVANCE)), "{row0:?}");
    assert!(
        near(row0.right(), text.left() + px(ADVANCE * 3.)),
        "{row0:?}"
    );
    // The place is one space advance wide at its offset.
    let place = bounds_of(1, 4);
    assert!(near(place.left(), text.left() + px(ADVANCE)), "{place:?}");
    assert!(near(place.size.width, px(ADVANCE)), "{place:?}");
    assert!(near(place.bottom(), text.top() + px(ROW * 2.)), "{place:?}");
}

#[gpui::test]
fn a_mark_that_starts_above_the_viewport_and_is_longer_than_it_is_drawn_per_painted_row(
    cx: &mut TestAppContext,
) {
    let text = many(400);
    let len = text.bytes().len();
    let mut editor = Editor::new(cx, text, &[]);
    // The caret on row 200, brought into view: the frame shows the rows around it.
    reveal(&mut editor, MANY_ROW * 200);
    set(
        &mut editor,
        Vec::new(),
        vec![mark(0..len, MarkStyle::Warning, "경고")],
        false,
    );
    let shown = frame(&mut editor);
    let painted: Vec<usize> = shown.rows.iter().map(|row| row.row).collect();
    assert!(painted[0] > 150, "{painted:?}");
    let drawn: Vec<Range<usize>> = shown.marks.iter().map(|mark| mark.range.clone()).collect();
    // An underline lies at the bottom of its row: a row cut off by the viewport's bottom
    // edge paints none.
    let wanted: Vec<Range<usize>> = underlined_rows(&shown)
        .into_iter()
        .map(|row| MANY_ROW * row..(MANY_ROW * (row + 1)).min(len))
        .collect();
    assert_eq!(drawn, wanted);
    // One segment per painted row was looked at, and a few more.
    assert!(
        shown.decorations.visited <= painted.len() + 2,
        "{} for {} rows",
        shown.decorations.visited,
        painted.len()
    );
}

#[gpui::test]
fn fifty_thousand_spans_are_visited_in_proportion_to_the_painted_rows(cx: &mut TestAppContext) {
    // 10 000 rows of five tokens: 50 000 spans; a mark on every row: 10 000 more.
    let rows: Vec<String> = (0..10_000).map(|_| "aa bb cc dd ee".to_owned()).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut editor = Editor::new(cx, lines(&rows), &[]);
    let mut tokens = Vec::new();
    let mut marks = Vec::new();
    for row in 0..10_000 {
        let start = row * 15;
        for word in 0..5 {
            tokens.push(span(
                start + word * 3..start + word * 3 + 2,
                TokenKind::ALL[word],
            ));
        }
        marks.push(mark(start + 3..start + 5, MarkStyle::Hint, "힌트"));
    }
    assert_eq!(tokens.len(), 50_000);
    set(&mut editor, tokens, marks, false);
    for caret in [0, 15 * 5_000, 15 * 9_999] {
        reveal(&mut editor, caret);
        let shown = frame(&mut editor);
        let painted = shown.rows.len();
        assert!(painted > 0 && painted < 40);
        assert!(
            shown.rows.iter().any(|row| row.row * 15 == caret),
            "caret {caret} in view"
        );
        assert_eq!(shown.tokens.len(), 5 * painted, "caret {caret}");
        assert_eq!(
            shown.marks.len(),
            underlined_rows(&shown).len(),
            "caret {caret}"
        );
        assert!(
            shown.decorations.visited <= 6 * painted + 8,
            "caret {caret}: {} for {painted} rows",
            shown.decorations.visited
        );
    }
}

#[gpui::test]
fn decorations_for_another_generation_are_ignored(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, sample(), &[]);
    let text = editor.bytes();
    let generation = editor.harness.read(|widget, _| widget.generation());
    let late = Decorations::new(&text, sample_tokens(), Vec::new(), false).unwrap();
    for other in [generation + 1, generation.wrapping_sub(1)] {
        let late = late.clone();
        let answer = editor
            .harness
            .update(|widget, _, cx| widget.set_decorations(other, late, cx));
        assert_eq!(answer, Ok(false));
    }
    editor.settle();
    let shown = frame(&mut editor);
    assert!(shown.tokens.is_empty() && !shown.decorations.present);
    // A current set, then a late one: the current ones stay.
    set(&mut editor, sample_tokens(), Vec::new(), false);
    let empty = Decorations::new(&text, Vec::new(), Vec::new(), false).unwrap();
    let answer = editor
        .harness
        .update(|widget, _, cx| widget.set_decorations(generation + 1, empty, cx));
    assert_eq!(answer, Ok(false));
    editor.settle();
    assert_eq!(frame(&mut editor).tokens.len(), 6);
}

// ---- the shift after an edit (28.5) ----

/// `if word then`: a token over `word` (3..7) and a mark over `then` (8..12).
fn shift_case(cx: &mut TestAppContext) -> Editor {
    let mut editor = Editor::new(cx, lines(&["if word then"]), &[]);
    set(
        &mut editor,
        vec![span(3..7, TokenKind::Name)],
        vec![mark(8..12, MarkStyle::Error, "문제")],
        false,
    );
    editor
}

fn type_at(editor: &mut Editor, at: usize, text: &str) {
    editor.select(Selection::caret(at));
    let part = editor.harness.part.clone();
    editor.harness.commit(&part, None, text);
    editor.settle();
}

#[gpui::test]
fn an_insertion_before_a_span_moves_it_and_the_marks_turn_stale(cx: &mut TestAppContext) {
    let mut editor = shift_case(cx);
    type_at(&mut editor, 0, "가");
    let shown = frame(&mut editor);
    assert_eq!(shown.tokens, [(6..10, Token::SyntaxVariable)]);
    assert_eq!(marks_of(&shown), [(0, 11..15, MarkStyle::Error, true)]);
    assert!(shown.decorations.present && shown.decorations.stale);
    let muted = color(&mut editor, Token::TextMuted);
    assert!(quad_painted(&mut editor, shown.marks[0].bounds, muted));
    // The strip of the moved mark says `낡음` too.
    editor.select(Selection::caret(12));
    editor.settle();
    let strip = frame(&mut editor).mark_message.unwrap();
    assert_eq!(strip.mark, 0);
    assert!(strip.stale);
}

#[gpui::test]
fn an_insertion_inside_a_span_keeps_its_untouched_parts(cx: &mut TestAppContext) {
    let mut editor = shift_case(cx);
    type_at(&mut editor, 5, "xy");
    let shown = frame(&mut editor);
    // `wo` and `rd` keep their colour; the typed `xy` has none.
    assert_eq!(
        shown.tokens,
        [(3..5, Token::SyntaxVariable), (7..9, Token::SyntaxVariable)]
    );
    assert_eq!(marks_of(&shown), [(0, 10..14, MarkStyle::Error, true)]);
}

#[gpui::test]
fn an_insertion_after_a_span_leaves_it_and_an_edit_over_a_mark_hides_that_part(
    cx: &mut TestAppContext,
) {
    let mut editor = shift_case(cx);
    // At the end of `word`: the span keeps its bytes; the typed byte follows it.
    type_at(&mut editor, 7, "s");
    let shown = frame(&mut editor);
    assert_eq!(shown.tokens, [(3..7, Token::SyntaxVariable)]);
    assert_eq!(marks_of(&shown), [(0, 9..13, MarkStyle::Error, true)]);
    // Replace `he` of `then` (now 10..12): the mark keeps `t` and `n`.
    editor.select(Selection {
        anchor: 10,
        head: 12,
    });
    let part = editor.harness.part.clone();
    editor.harness.commit(&part, None, "x");
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(
        marks_of(&shown),
        [
            (0, 9..10, MarkStyle::Error, true),
            (0, 11..12, MarkStyle::Error, true)
        ]
    );
}

#[gpui::test]
fn a_replaced_source_and_a_history_step_shift_the_decorations(cx: &mut TestAppContext) {
    let mut editor = shift_case(cx);
    // Elsewhere, `if` became `when`: 0..2 is now 0..4.
    let source = Rc::new(lines(&["when word then"]));
    editor
        .harness
        .update(|widget, window, cx| {
            widget.set_source(
                source,
                SourceChange::Replaced {
                    old: 0..2,
                    new: 0..4,
                },
                window,
                cx,
            )
        })
        .unwrap();
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(shown.tokens, [(5..9, Token::SyntaxVariable)]);
    assert_eq!(marks_of(&shown), [(0, 10..14, MarkStyle::Error, true)]);
    // The owner's text changed elsewhere; the host takes it, then the widget deletes the `n`
    // of `when` and undoes that: both are remembered edits.
    editor.host.set_text(lines(&["when word then"]));
    editor.select(Selection::caret(4));
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::DeleteBackward, window, cx))
        .unwrap();
    editor.settle();
    assert_eq!(frame(&mut editor).tokens, [(4..8, Token::SyntaxVariable)]);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::Undo, window, cx))
        .unwrap();
    editor.settle();
    assert_eq!(editor.bytes(), "when word then");
    assert_eq!(frame(&mut editor).tokens, [(5..9, Token::SyntaxVariable)]);
}

#[gpui::test]
fn a_reset_drops_the_decorations_until_the_next_set(cx: &mut TestAppContext) {
    let mut editor = shift_case(cx);
    let source = Rc::new(lines(&["if word then"]));
    editor
        .harness
        .update(|widget, window, cx| widget.set_source(source, SourceChange::Reset, window, cx))
        .unwrap();
    editor.settle();
    let shown = frame(&mut editor);
    assert!(!shown.decorations.present && !shown.decorations.stale);
    assert!(shown.tokens.is_empty() && shown.marks.is_empty());
    assert!(set(
        &mut editor,
        vec![span(0..2, TokenKind::Keyword)],
        Vec::new(),
        false
    ));
    assert_eq!(frame(&mut editor).tokens, [(0..2, Token::SyntaxKeyword)]);
}

#[gpui::test]
fn more_edits_than_the_bound_drop_the_decorations(cx: &mut TestAppContext) {
    let mut editor = shift_case(cx);
    let part = editor.harness.part.clone();
    editor.select(Selection::caret(0));
    // Exactly the bound: still drawn, stale.
    for _ in 0..DECORATION_PENDING_EDITS_MAX {
        editor.harness.commit(&part, None, " ");
    }
    editor.settle();
    let shown = frame(&mut editor);
    let moved = DECORATION_PENDING_EDITS_MAX;
    assert!(shown.decorations.present && shown.decorations.stale);
    assert_eq!(
        shown.tokens,
        [(3 + moved..7 + moved, Token::SyntaxVariable)]
    );
    // One more: dropped, no colour and no mark.
    editor.harness.commit(&part, None, " ");
    editor.settle();
    let shown = frame(&mut editor);
    assert!(!shown.decorations.present);
    assert!(shown.tokens.is_empty() && shown.marks.is_empty());
    assert_eq!(shown.mark_message, None);
}

#[gpui::test]
fn the_owners_stale_flag_draws_muted_underlines_and_keeps_the_token_colours(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, sample(), &[]);
    editor.select(Selection::caret(1));
    set(
        &mut editor,
        sample_tokens(),
        vec![mark(0..3, MarkStyle::Error, "문제")],
        true,
    );
    let shown = frame(&mut editor);
    assert!(shown.decorations.present && shown.decorations.stale);
    assert_eq!(shown.tokens.len(), 6);
    assert_eq!(marks_of(&shown), [(0, 0..3, MarkStyle::Error, true)]);
    let muted = color(&mut editor, Token::TextMuted);
    let error = color(&mut editor, Token::Error);
    assert!(quad_painted(&mut editor, shown.marks[0].bounds, muted));
    assert!(!quad_painted(&mut editor, shown.marks[0].bounds, error));
    // The strip says so: `낡음` before the label.
    assert!(shown.mark_message.unwrap().stale);
    // Set fresh: the same marks, not stale.
    set(
        &mut editor,
        sample_tokens(),
        vec![mark(0..3, MarkStyle::Error, "문제")],
        false,
    );
    let shown = frame(&mut editor);
    assert!(!shown.decorations.stale && !shown.mark_message.unwrap().stale);
    assert!(quad_painted(&mut editor, shown.marks[0].bounds, error));
}

// ---- the mark message strip (28.4) ----

#[gpui::test]
fn the_strip_shows_the_first_mark_under_the_caret_and_takes_its_height_from_the_text(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, sample(), &[]);
    let without = frame(&mut editor).text.unwrap();
    let mut first = mark(4..8, MarkStyle::Warning, "경고");
    first.message = "한 줄".into();
    let mut second = mark(6..12, MarkStyle::Error, "문제");
    second.message = "둘째".into();
    editor.select(Selection::caret(6));
    set(&mut editor, Vec::new(), vec![first, second], false);
    let shown = frame(&mut editor);
    let strip = shown.mark_message.clone().unwrap();
    // Both are under the caret; the one with the lower index wins.
    assert_eq!(strip.mark, 0);
    assert_eq!(strip.label.as_ref(), "경고");
    assert_eq!((strip.lines_shown, strip.lines_total), (1, 1));
    assert!(!strip.stale);
    let with = shown.text.unwrap();
    assert!(with.size.height < without.size.height);
    let bounds = editor.harness.bounds("editor-mark-message").unwrap();
    // The record is the strip's box inside its top line.
    assert!(
        near(strip.bounds.left(), bounds.left()) && near(strip.bounds.bottom(), bounds.bottom())
    );
    assert!(strip.bounds.top() >= bounds.top() && strip.bounds.top() <= bounds.top() + px(1.));
    assert!(bounds.top() >= with.bottom() - px(0.5));
    assert!(bounds.bottom() <= WINDOW.height + px(0.5));
    // The end of a mark is under the caret too (closed).
    editor.select(Selection::caret(12));
    editor.settle();
    assert_eq!(frame(&mut editor).mark_message.unwrap().mark, 1);
    // No mark under the caret: no strip, and the text has its height back.
    editor.select(Selection::caret(2));
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(shown.mark_message, None);
    assert!(editor.harness.bounds("editor-mark-message").is_none());
    assert_eq!(shown.text.unwrap().size.height, without.size.height);
}

/// A diagnosis can begin with its severity. The message keeps those exact words;
/// the dedicated glyph supplies the separate severity only on hover.
#[gpui::test]
fn unresolved_uses_its_own_icon_and_keeps_the_severity_word_in_the_tooltip(
    cx: &mut TestAppContext,
) {
    for (tip_text, message_text) in [
        (
            "text:Unresolved",
            "text:Unresolved. main.BOOST is not declared.",
        ),
        (
            "text:풀리지 않음",
            "text:풀리지 않음: main.BOOST 선언이 없습니다.",
        ),
    ] {
        let severity = tip_text.strip_prefix("text:").unwrap();
        let message = message_text.strip_prefix("text:").unwrap();
        let mut editor = Editor::new(cx, sample(), &[]);
        editor.select(Selection::caret(0));
        let mut diagnostic = mark(0..3, MarkStyle::Unresolved, severity);
        diagnostic.message = message.into();
        set(&mut editor, Vec::new(), vec![diagnostic], false);
        let harness = &mut editor.harness;
        let icon = harness
            .bounds("editor-mark-severity-circle-question-mark.svg")
            .unwrap();
        let words = harness.bounds(message_text).unwrap();
        assert!(icon.right() <= words.left());
        assert!(harness.bounds(tip_text).is_none());
        harness
            .cx
            .simulate_mouse_move(icon.center(), None, gpui::Modifiers::none());
        harness.draw();
        harness
            .cx
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        harness.draw();
        let tip = harness.bounds("tooltip").unwrap();
        let label = harness.bounds(tip_text).unwrap();
        assert!(tip.contains(&label.center()));
    }
}

#[gpui::test]
fn a_message_with_more_lines_than_the_strip_shows_ends_with_the_rest_counted(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, sample(), &[]);
    let mut long = mark(0..3, MarkStyle::Error, "문제");
    long.message = "하나\n둘\n셋\n넷\n다섯\n여섯".into();
    editor.select(Selection::caret(0));
    set(&mut editor, Vec::new(), vec![long], false);
    let strip = frame(&mut editor).mark_message.unwrap();
    assert_eq!(strip.lines_shown, MARK_MESSAGE_LINES_MAX);
    assert_eq!(strip.lines_total, 6);
    let more = editor.harness.bounds("editor-mark-more").unwrap();
    assert!(more.top() >= strip.bounds.top() && more.bottom() <= strip.bounds.bottom());
    // Exactly the bound: no count.
    let mut four = mark(0..3, MarkStyle::Error, "문제");
    four.message = "하나\n둘\n셋\n넷".into();
    set(&mut editor, Vec::new(), vec![four], false);
    let strip = frame(&mut editor).mark_message.unwrap();
    assert_eq!((strip.lines_shown, strip.lines_total), (4, 4));
    assert!(editor.harness.bounds("editor-mark-more").is_none());
}

/// FR-UXA-32: catches a second mark under the caret that the strip leaves out. Two marks on
/// the same token: the strip shows the first and a row that counts the other, which is in the
/// frame as `others` (before FX-UI1b the second was nowhere in the editor).
#[gpui::test]
fn a_second_mark_under_the_caret_is_counted_in_the_strip(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, sample(), &[]);
    let first = mark(0..3, MarkStyle::Error, "문제");
    let mut second = mark(0..3, MarkStyle::Warning, "경고");
    second.message = "둘째 진단".into();
    editor.select(Selection::caret(0));
    set(&mut editor, Vec::new(), vec![first, second], false);
    let strip = frame(&mut editor).mark_message.unwrap();
    assert_eq!(strip.others, 1);
    assert!(editor.harness.bounds("editor-mark-others").is_some());
    // One mark: no row of others.
    set(
        &mut editor,
        Vec::new(),
        vec![mark(0..3, MarkStyle::Error, "문제")],
        false,
    );
    let strip = frame(&mut editor).mark_message.unwrap();
    assert_eq!(strip.others, 0);
    assert!(editor.harness.bounds("editor-mark-others").is_none());
}

// ---- a frame of a zero viewport (28.4) ----

#[gpui::test]
fn a_frame_with_a_text_viewport_of_zero_height_records_nothing_painted(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, sample(), &[]);
    editor.select(Selection::caret(1));
    set(
        &mut editor,
        sample_tokens(),
        vec![mark(0..3, MarkStyle::Error, "문제")],
        false,
    );
    let painted = frame(&mut editor);
    assert!(!painted.rows.is_empty() && !painted.tokens.is_empty());
    assert!(painted.caret.is_some() && painted.mark_message.is_some());
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenReplace, window, cx))
        .unwrap();
    editor.harness.draw();
    let bar = frame(&mut editor).find_bar.unwrap();
    editor
        .harness
        .cx
        .simulate_resize(size(WINDOW.width, bar.bottom()));
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(shown.text.unwrap().size.height, px(0.));
    assert!(shown.rows.is_empty());
    assert_eq!(shown.constructed, 0);
    assert_eq!(shown.caret, None);
    assert!(shown.selection.is_empty() && shown.composition.is_empty());
    assert!(shown.matches.is_empty() && shown.tokens.is_empty() && shown.marks.is_empty());
    assert_eq!(shown.menu, None);
    assert_eq!(shown.mark_message, None);
    // The values of this frame stay: bounds, find status, decorations.
    assert_eq!(shown.find_bar, Some(bar));
    assert!(shown.decorations.present);
    assert_eq!(shown.decorations.visited, 0);
    assert_eq!(shown.total_rows, 3);
    // Room again: painted again.
    editor.harness.cx.simulate_resize(WINDOW);
    editor.settle();
    let shown = frame(&mut editor);
    assert!(!shown.rows.is_empty() && shown.tokens.len() == 6);
}

// ---- options (28.9) ----

#[gpui::test]
fn set_options_changes_the_indent_and_the_comment_prefix_and_keeps_the_rest(
    cx: &mut TestAppContext,
) {
    let rows: Vec<String> = (0..80).map(|n| format!("row {n}")).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut editor = Editor::new(cx, lines(&rows), &[]);
    let part = editor.harness.part.clone();
    // A typing run at the end of row 40, scrolled there.
    let row_start = rows[..40].iter().map(|row| row.len() + 1).sum::<usize>();
    let at = row_start + rows[40].len();
    editor.select(Selection::caret(at));
    editor.harness.commit(&part, None, "a");
    editor.settle();
    let events = editor.events();
    let before = frame(&mut editor);
    let options = EditorOptions::new(2, Some("//".into()), LineBreak::Lf).unwrap();
    editor
        .harness
        .update(|widget, _, cx| widget.set_options(options, cx));
    editor.settle();
    assert!(events.take().is_empty(), "set_options sends no event");
    let after = frame(&mut editor);
    assert_eq!(after.scroll, before.scroll);
    assert_eq!(after.caret, before.caret);
    assert_eq!(editor.selection(), Selection::caret(at + 1));
    // The run goes on: the next typed text continues the request before.
    editor.harness.commit(&part, None, "b");
    // The new indent width and comment prefix act.
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::Indent, window, cx))
        .unwrap();
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::ToggleComment, window, cx))
        .unwrap();
    let requests: Vec<(EditKind, bool, Vec<TextEdit>)> = editor
        .host
        .requests()
        .into_iter()
        .filter_map(|call| match call {
            HostCall::Edit { request, .. } => {
                Some((request.kind, request.continues, request.edits))
            }
            HostCall::History { .. } => None,
        })
        .collect();
    assert_eq!(requests.len(), 4);
    assert_eq!((requests[1].0, requests[1].1), (EditKind::Typing, true));
    assert_eq!(
        (requests[2].0, requests[2].2.clone()),
        (
            EditKind::Indent,
            vec![TextEdit {
                range: row_start..row_start,
                text: "  ".into()
            }]
        )
    );
    assert_eq!(requests[3].0, EditKind::ToggleComment);
    let row = editor.bytes().lines().nth(40).map(str::to_owned);
    assert_eq!(row.as_deref(), Some("  // row 40ab"));
}

#[gpui::test]
fn set_options_keeps_a_composition(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    let part = editor.harness.part.clone();
    editor.select(Selection::caret(2));
    editor.harness.mark(&part, None, "한", Some(1..1));
    editor.harness.draw();
    let options = EditorOptions::new(8, None, LineBreak::CrLf).unwrap();
    editor
        .harness
        .update(|widget, _, cx| widget.set_options(options, cx));
    editor.settle();
    assert_eq!(
        editor
            .harness
            .read(|widget, _| widget.composition().map(str::to_owned)),
        Some("한".to_owned())
    );
    assert!(editor.host.requests().is_empty());
    assert!(!frame(&mut editor).composition.is_empty());
    let events = editor.events();
    editor.harness.unmark(&part);
    editor.settle();
    assert!(
        events
            .take()
            .iter()
            .any(|event| matches!(event, EditorEvent::SelectionChanged(_)))
    );
    assert_eq!(editor.bytes(), "ab한");
}
