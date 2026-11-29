//! The working functions and value types of contract 28's kit share (S2-CGa row 1; S2-CG
//! plan 5.5), the probe of plan 9, check 4 (the completion menu hosted inside the editor
//! element) and the measurement of check 7 (the tree over 50 000 rows: since package
//! S2-CGa2 a row source, `Tree::set_source`).
//!
//! Here are the parts the contract delivered working before package S2-G1 wrote the rest of
//! the kit share: `Decorations::new`, the line-move rows of a request, the protection of the
//! language keys, and the two probes. The drawing, the menu, the keys, the diagnostic actions
//! and the options are tested in the modules `decorations` and `completion` (S2-G1, S2-G1b),
//! the press on the selected tab in `tabs`. The tab strip's `changed: true` on a change of
//! selection is asserted by `surface/kit.rs`.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. The menu probe uses the deferred, anchored and
// uniform-list elements as `src/menu.rs` does: crates/gpui/src/elements/{deferred.rs,
// anchored.rs,uniform_list.rs}, crates/gpui/src/window.rs (`defer_draw`, `content_mask`).
// See ../../NOTICE.md.

use crate::{
    editor::{Editor, lines},
    support::{Harness, WINDOW},
};
use gpui::{
    Anchor, Bounds, Context, Entity, Focusable, Modifiers, MouseButton, Pixels, Render,
    TestAppContext, Window, anchored, canvas, deferred, div, point, prelude::*, px, size,
    uniform_list,
};
use hbs_ui::{
    editor::{
        DECORATION_SPANS_MAX, Decorations, DocumentEditor, EditKind, EditorAction, EditorError,
        EditorOptions, LANGUAGE_KEYMAP, LineBreak, LineMove, Mark, MarkSegment, MarkStyle,
        Selection, TokenKind, TokenSpan,
    },
    fixtures::{
        rows::RowSource,
        text::{HostCall, RecordingHost},
    },
    tree::{Tree, TreeRow, TreeSource},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

// ---- the value types ----

#[test]
fn there_are_six_token_kinds_and_five_mark_styles() {
    let kinds: HashSet<TokenKind> = TokenKind::ALL.into_iter().collect();
    assert_eq!(kinds.len(), 6);
    let styles: HashSet<MarkStyle> = MarkStyle::ALL.into_iter().collect();
    assert_eq!(styles.len(), 5);
    assert!(styles.contains(&MarkStyle::Unresolved));
}

#[test]
fn the_new_errors_say_what_was_refused() {
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let texts: Vec<String> = [
            EditorError::InvalidSpan { index: 7 },
            EditorError::InvalidMark { index: 9 },
            EditorError::TooManySpans,
            EditorError::TooManyItems,
            EditorError::EmptyMenu,
            EditorError::MenuAnchor,
            EditorError::NoFixUnderCaret,
        ]
        .iter()
        .map(|error| error.message_in(lang))
        .collect();
        assert!(
            texts[0].contains('7') && texts[1].contains('9'),
            "{texts:?}"
        );
        assert!(texts[2].contains(&DECORATION_SPANS_MAX.to_string()));
        let distinct: HashSet<&String> = texts.iter().collect();
        assert_eq!(distinct.len(), texts.len(), "{texts:?}");
        assert!(texts.iter().all(|text| !text.trim().is_empty()));
    }
}

// ---- Decorations::new ----

/// `가b` LF, `cd` CRLF, `ef` LF: rows 0..5, 5..9, 9..12 and the empty end row at 12.
const TEXT: &str = "가b\ncd\r\nef\n";

fn span(range: Range<usize>, kind: TokenKind) -> TokenSpan {
    TokenSpan { range, kind }
}

fn mark(range: Range<usize>, style: MarkStyle) -> Mark {
    Mark {
        range,
        style,
        label: "문제".into(),
        message: "첫 줄\n둘째 줄".into(),
        has_fix: false,
    }
}

fn segment(mark: usize, range: Range<usize>) -> MarkSegment {
    MarkSegment { mark, range }
}

/// A range that ends before it starts, written as a struct (clippy refuses the literal).
fn reversed(start: usize, end: usize) -> Range<usize> {
    Range { start, end }
}

#[test]
fn decorations_keep_what_they_were_given_and_split_marks_into_row_segments() {
    let tokens = vec![
        span(0..3, TokenKind::Keyword),
        // Touching the span before is not overlapping it.
        span(3..4, TokenKind::Name),
        span(5..7, TokenKind::Command),
        // A span may go over a line ending.
        span(9..12, TokenKind::Text),
    ];
    let marks = vec![
        mark(0..3, MarkStyle::Error),
        // The same start, over the whole text: it nests the one before and overlaps all.
        mark(0..12, MarkStyle::Warning),
        // Over the end of row 0 into row 1.
        mark(4..6, MarkStyle::Info),
        // Empty, inside row 1.
        mark(6..6, MarkStyle::Hint),
        // Ends at the start of row 2: no bytes there, so no segment there.
        mark(6..9, MarkStyle::Error),
        // Empty, at the end of the text: the end row.
        mark(12..12, MarkStyle::Warning),
    ];
    let decorations = Decorations::new(TEXT, tokens.clone(), marks.clone(), true).unwrap();
    assert_eq!(decorations.tokens(), tokens.as_slice());
    assert_eq!(decorations.marks(), marks.as_slice());
    assert!(decorations.stale());
    assert_eq!(
        decorations.segments(),
        [
            segment(0, 0..3),
            segment(1, 0..5),
            segment(2, 4..5),
            segment(1, 5..9),
            segment(2, 5..6),
            segment(3, 6..6),
            segment(4, 6..9),
            segment(1, 9..12),
            segment(5, 12..12),
        ]
    );
    let fresh = Decorations::new(TEXT, Vec::new(), Vec::new(), false).unwrap();
    assert!(!fresh.stale() && fresh.tokens().is_empty() && fresh.segments().is_empty());
}

#[test]
fn rows_are_cut_after_lf_only_and_a_lone_carriage_return_is_content() {
    // `a` CR `b` LF `c`: two rows, 0..4 and 4..5.
    let decorations = Decorations::new(
        "a\rb\nc",
        Vec::new(),
        vec![mark(0..5, MarkStyle::Hint)],
        false,
    )
    .unwrap();
    assert_eq!(decorations.segments(), [segment(0, 0..4), segment(0, 4..5)]);
    // An empty text has one row, its end row.
    let empty = Decorations::new("", Vec::new(), vec![mark(0..0, MarkStyle::Info)], false).unwrap();
    assert_eq!(empty.segments(), [segment(0, 0..0)]);
}

#[test]
fn a_token_span_that_breaks_a_rule_is_refused_with_its_index() {
    use TokenKind::Keyword as K;
    let cases: Vec<(&str, Vec<TokenSpan>, usize)> = vec![
        ("empty", vec![span(0..3, K), span(4..4, K)], 1),
        ("reversed", vec![span(reversed(4, 3), K)], 0),
        ("past the end", vec![span(10..13, K)], 0),
        ("start inside a scalar", vec![span(1..3, K)], 0),
        ("end inside a scalar", vec![span(0..2, K)], 0),
        ("overlapping", vec![span(0..4, K), span(3..5, K)], 1),
        ("out of order", vec![span(5..7, K), span(0..3, K)], 1),
    ];
    for (name, tokens, index) in cases {
        assert_eq!(
            Decorations::new(TEXT, tokens, Vec::new(), false),
            Err(EditorError::InvalidSpan { index }),
            "{name}"
        );
    }
}

#[test]
fn a_mark_that_breaks_a_rule_is_refused_with_its_index() {
    use MarkStyle::Error as E;
    let cases: Vec<(&str, Vec<Mark>, usize)> = vec![
        ("reversed", vec![mark(0..3, E), mark(reversed(6, 5), E)], 1),
        ("past the end", vec![mark(12..13, E)], 0),
        ("start inside a scalar", vec![mark(1..3, E)], 0),
        ("end inside a scalar", vec![mark(0..1, E)], 0),
        (
            "start before the start before it",
            vec![mark(5..6, E), mark(0..3, E)],
            1,
        ),
    ];
    for (name, marks, index) in cases {
        assert_eq!(
            Decorations::new(TEXT, Vec::new(), marks, false),
            Err(EditorError::InvalidMark { index }),
            "{name}"
        );
    }
}

#[test]
fn the_checks_run_in_their_order() {
    // Counts first: more spans than the bound is refused before any span is looked at.
    let too_many = vec![span(4..4, TokenKind::Comment); DECORATION_SPANS_MAX + 1];
    assert_eq!(
        Decorations::new(TEXT, too_many, Vec::new(), false),
        Err(EditorError::TooManySpans)
    );
    let too_many = vec![mark(reversed(6, 5), MarkStyle::Hint); DECORATION_SPANS_MAX + 1];
    assert_eq!(
        Decorations::new(TEXT, Vec::new(), too_many, false),
        Err(EditorError::TooManySpans)
    );
    // Token spans before marks.
    assert_eq!(
        Decorations::new(
            TEXT,
            vec![span(0..13, TokenKind::Name)],
            vec![mark(reversed(6, 5), MarkStyle::Error)],
            false
        ),
        Err(EditorError::InvalidSpan { index: 0 })
    );
}

#[test]
fn the_row_segments_of_all_marks_are_bounded_too() {
    // One mark over `n` rows has `n` segments: exactly the bound is taken, one more is not.
    let at_bound = "\n".repeat(DECORATION_SPANS_MAX);
    let whole = vec![mark(0..at_bound.len(), MarkStyle::Info)];
    let taken = Decorations::new(&at_bound, Vec::new(), whole, false).unwrap();
    assert_eq!(taken.segments().len(), DECORATION_SPANS_MAX);
    let above = "\n".repeat(DECORATION_SPANS_MAX + 1);
    let whole = vec![mark(0..above.len(), MarkStyle::Info)];
    assert_eq!(
        Decorations::new(&above, Vec::new(), whole, false),
        Err(EditorError::TooManySpans)
    );
}

#[test]
fn decorations_can_be_built_on_the_background_executor() {
    fn background<T: Send + Sync + 'static>() {}
    background::<Decorations>();
    background::<EditorError>();
}

// ---- the line-move rows of a request ----

fn moves(editor: &Editor) -> Vec<(EditKind, Option<LineMove>)> {
    editor
        .host
        .requests()
        .into_iter()
        .filter_map(|call| match call {
            HostCall::Edit { request, .. } => Some((request.kind, request.line_move)),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn a_line_move_names_its_rows_and_its_direction_and_no_other_request_does(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd", "ef", "gh"]), &[]);
    // The caret on row 1; up.
    editor.select(Selection::caret(4));
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::MoveLinesUp, window, cx))
        .unwrap();
    // Rows 0 and 1 of the new text ("cd", "ab"); down by one.
    editor.select(Selection { anchor: 0, head: 4 });
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::MoveLinesDown, window, cx))
        .unwrap();
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::Indent, window, cx))
        .unwrap();
    assert_eq!(
        moves(&editor),
        [
            (EditKind::MoveLines, Some(LineMove { rows: 1..2, by: -1 })),
            (EditKind::MoveLines, Some(LineMove { rows: 0..2, by: 1 })),
            (EditKind::Indent, None),
        ]
    );
    assert_eq!(editor.bytes(), "ef\n    cd\n    ab\ngh");
}

// ---- the language keys are the editor's while its text has focus ----

#[gpui::test]
fn the_language_keys_do_not_reach_an_application_binding_from_the_text(cx: &mut TestAppContext) {
    let keys: Vec<&'static str> = LANGUAGE_KEYMAP.iter().map(|(key, _)| *key).collect();
    let mut editor = Editor::new(cx, lines(&["ab"]), &keys);
    for key in &keys {
        editor.harness.key(key);
    }
    assert_eq!(editor.harness.outer_actions(), 0);
    // The same bindings act outside the editor, so the count above is not empty by accident.
    let root = editor.harness.root_focus();
    editor.harness.focus(&root);
    for key in &keys {
        editor.harness.key(key);
    }
    assert_eq!(editor.harness.outer_actions(), keys.len());
}

// ---- plan 9, check 4: a menu over the editor at a caret place, inside the window ----

/// The probe's list: rows of this height, this many shown, this many items, this wide.
const PROBE_ROW: f32 = 24.;
const PROBE_ROWS: usize = 8;
const PROBE_ITEMS: usize = 200;
const PROBE_WIDTH: f32 = 300.;

#[derive(Default)]
struct ProbeRecord {
    /// The menu box as painted, and the content mask it was painted under.
    list: Option<Bounds<Pixels>>,
    mask: Option<Bounds<Pixels>>,
    /// The item indices the list built.
    built: Vec<usize>,
}

/// An editor inside a box that clips its children, as the editor's own root does
/// (`overflow_hidden`), and, as a child of that box, a list of `PROBE_ITEMS` rows anchored at
/// the caret place `anchor`: `deferred(anchored().attach(caret, BottomLeft))`, the pattern the
/// kit's `Menu` uses for its popup. The list takes no focus.
struct MenuProbe {
    editor: Entity<DocumentEditor>,
    host: Bounds<Pixels>,
    anchor: usize,
    record: Rc<RefCell<ProbeRecord>>,
    presses: Rc<Cell<usize>>,
}

impl Render for MenuProbe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let caret = self.editor.read(cx).caret_bounds(self.anchor);
        let mut host = div()
            .absolute()
            .left(self.host.left())
            .top(self.host.top())
            .w(self.host.size.width)
            .h(self.host.size.height)
            .overflow_hidden()
            .child(self.editor.clone());
        if let Some(caret) = caret {
            let built = self.record.clone();
            let presses = self.presses.clone();
            let list = uniform_list("probe-menu", PROBE_ITEMS, move |range, _, _| {
                built.borrow_mut().built.extend(range.clone());
                range
                    .map(|index| {
                        let presses = presses.clone();
                        div()
                            .id(("probe-item", index))
                            .h(px(PROBE_ROW))
                            .w_full()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                presses.set(presses.get() + 1);
                                window.prevent_default();
                                cx.stop_propagation();
                            })
                            .child(format!("항목 {index}"))
                    })
                    .collect()
            })
            .w_full()
            .h(px(PROBE_ROW * PROBE_ROWS as f32));
            let record = self.record.clone();
            let menu = div()
                .id("probe-menu-box")
                .occlude()
                .relative()
                .w(px(PROBE_WIDTH))
                .h(px(PROBE_ROW * PROBE_ROWS as f32))
                .child(list)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let mut record = record.borrow_mut();
                            record.list = Some(bounds);
                            record.mask = Some(window.content_mask().bounds);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            host = host.child(deferred(
                anchored()
                    .anchor(Anchor::TopLeft)
                    .attach(caret, Anchor::BottomLeft)
                    .snap_to_window()
                    .child(menu),
            ));
        }
        div().size_full().relative().child(host)
    }
}

struct Probe {
    harness: Harness<MenuProbe>,
    editor: Entity<DocumentEditor>,
    record: Rc<RefCell<ProbeRecord>>,
    presses: Rc<Cell<usize>>,
}

/// Forty rows `row 0` to `row 39`, the caret at `anchor`, the clipping box at `host`.
fn probe(cx: &mut TestAppContext, host: Bounds<Pixels>, anchor: usize) -> Probe {
    let rows: Vec<String> = (0..40).map(|row| format!("row {row}")).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let text = lines(&rows);
    let record = Rc::new(RefCell::new(ProbeRecord::default()));
    let presses = Rc::new(Cell::new(0));
    let (shared_record, shared_presses) = (record.clone(), presses.clone());
    let mut harness = Harness::new(cx, &[], move |appearance, window, cx| {
        let owner = Rc::new(RecordingHost::new(text));
        let source = owner.source();
        let options = EditorOptions::new(2, None, LineBreak::Lf).unwrap();
        let editor =
            cx.new(|cx| DocumentEditor::new(appearance, options, source, owner, 1, window, cx));
        cx.new(|_| MenuProbe {
            editor,
            host,
            anchor,
            record: shared_record,
            presses: shared_presses,
        })
    });
    let editor = harness.read(|probe, _| probe.editor.clone());
    let focus = harness.cx.update(|_, cx| editor.read(cx).focus_handle(cx));
    harness.focus(&focus);
    harness
        .cx
        .update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.set_selection(Selection::caret(anchor), window, cx)
            })
        })
        .unwrap();
    // The editor paints first; the probe then reads the caret place of that paint.
    harness.draw();
    harness.update(|_, _, cx| cx.notify());
    harness.draw();
    Probe {
        harness,
        editor,
        record,
        presses,
    }
}

impl Probe {
    fn caret(&mut self, offset: usize) -> Bounds<Pixels> {
        let editor = self.editor.clone();
        self.harness
            .cx
            .update(|_, cx| editor.read(cx).caret_bounds(offset))
            .unwrap()
    }
    fn list(&self) -> Bounds<Pixels> {
        self.record.borrow().list.unwrap()
    }
}

fn near(a: Pixels, b: Pixels) -> bool {
    (f32::from(a) - f32::from(b)).abs() <= 1.
}

fn inside_window(bounds: Bounds<Pixels>) -> bool {
    bounds.left() >= px(0.)
        && bounds.top() >= px(0.)
        && bounds.right() <= WINDOW.width
        && bounds.bottom() <= WINDOW.height
}

/// The offset of the start of row `row` of the probe's text (`row N` and LF per row).
fn row_offset(row: usize) -> usize {
    (0..row).map(|r| format!("row {r}\n").len()).sum()
}

#[gpui::test]
fn probe_a_menu_below_the_caret_row_leaves_the_clipping_box_and_stays_in_the_window(
    cx: &mut TestAppContext,
) {
    let host = Bounds::new(point(px(0.), px(0.)), size(px(300.), px(200.)));
    let anchor = row_offset(2) + 2;
    let mut probe = probe(cx, host, anchor);
    let caret = probe.caret(anchor);
    let list = probe.list();
    assert!(near(list.top(), caret.bottom()), "{list:?} under {caret:?}");
    assert!(near(list.left(), caret.left()), "{list:?} at {caret:?}");
    assert!(inside_window(list), "{list:?}");
    // The box clips the editor, the menu goes on past it: drawn later, under the window's
    // content mask and not under the box's.
    assert!(list.bottom() > host.bottom(), "{list:?} in {host:?}");
    let mask = probe.record.borrow().mask.unwrap();
    assert!(mask.contains(&list.origin) && mask.contains(&list.bottom_right()));
    // Virtualized: a frame builds the rows it shows (and the list's measuring row), never
    // the 200 items.
    probe.record.borrow_mut().built.clear();
    probe.harness.update(|_, _, cx| cx.notify());
    probe.harness.draw();
    let built = probe.record.borrow().built.clone();
    let highest = built.iter().copied().max().unwrap();
    assert!(highest < PROBE_ROWS + 2, "{built:?}");
    assert!(built.len() < PROBE_ITEMS / 4, "{built:?}");
}

#[gpui::test]
fn probe_a_menu_goes_above_the_caret_row_when_there_is_no_room_below(cx: &mut TestAppContext) {
    let host = Bounds::new(
        point(px(0.), WINDOW.height - px(200.)),
        size(px(300.), px(200.)),
    );
    let anchor = row_offset(5) + 1;
    let mut probe = probe(cx, host, anchor);
    let caret = probe.caret(anchor);
    let list = probe.list();
    assert!(
        caret.bottom() + px(PROBE_ROW * PROBE_ROWS as f32) > WINDOW.height,
        "the case needs a caret row near the bottom: {caret:?}"
    );
    assert!(near(list.bottom(), caret.top()), "{list:?} above {caret:?}");
    assert!(inside_window(list), "{list:?}");
}

#[gpui::test]
fn probe_a_menu_at_the_right_edge_is_moved_into_the_window(cx: &mut TestAppContext) {
    let host = Bounds::new(
        point(WINDOW.width - px(200.), px(0.)),
        size(px(200.), px(300.)),
    );
    let anchor = row_offset(1) + 5;
    let mut probe = probe(cx, host, anchor);
    let caret = probe.caret(anchor);
    let list = probe.list();
    assert!(
        caret.left() + px(PROBE_WIDTH) > WINDOW.width,
        "the case needs a caret near the right edge: {caret:?}"
    );
    assert!(inside_window(list), "{list:?}");
    assert!(near(list.right(), WINDOW.width), "{list:?}");
    assert!(near(list.top(), caret.bottom()), "{list:?} under {caret:?}");
}

#[gpui::test]
fn probe_a_press_on_the_menu_does_not_reach_the_text_under_it_and_keeps_the_focus(
    cx: &mut TestAppContext,
) {
    let host = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(400.)));
    let anchor = row_offset(2) + 1;
    let mut probe = probe(cx, host, anchor);
    let list = probe.list();
    let editor = probe.editor.clone();
    let (text, selection, focus) = probe.harness.cx.update(|_, cx| {
        let editor = editor.read(cx);
        (
            editor.frame().text.unwrap(),
            editor.selection(),
            editor.focus_handle(cx),
        )
    });
    let press = point(list.left() + px(20.), list.top() + px(PROBE_ROW / 2.));
    assert!(
        text.contains(&press),
        "the first row lies over the text: {press:?}"
    );
    probe.harness.click(press, Modifiers::none());
    assert_eq!(probe.presses.get(), 1);
    let after = probe.harness.cx.update(|_, cx| editor.read(cx).selection());
    assert_eq!(after, selection, "the press did not move the caret");
    assert!(probe.harness.is_focused(&focus));
}

// ---- plan 9, check 7: the tree over 50 000 rows ----

const TREE_ROWS: usize = 50_000;
const TREE_RUNS: usize = 7;

/// Fifty folders of nine folders of 110 test files: 50 * (1 + 9 * (1 + 110)) = 50 000 rows,
/// every folder expanded, with path-like ids as an explorer makes them.
fn explorer_rows() -> Vec<TreeRow> {
    let mut rows = Vec::with_capacity(TREE_ROWS);
    for top in 0..50 {
        let top_id = format!("bench-{top:02}");
        rows.push(TreeRow {
            id: top_id.clone().into(),
            depth: 0,
            label: top_id.clone().into(),
            detail: None,
            icon: None,
            expanded: Some(true),
        });
        for sub in 0..9 {
            let sub_id = format!("{top_id}/group-{sub}");
            rows.push(TreeRow {
                id: sub_id.clone().into(),
                depth: 1,
                label: format!("group-{sub}").into(),
                detail: None,
                icon: None,
                expanded: Some(true),
            });
            for file in 0..110 {
                rows.push(TreeRow {
                    id: format!("{sub_id}/test-{file:03}.hbt").into(),
                    depth: 2,
                    label: format!("test-{file:03}.hbt").into(),
                    detail: Some("2 tests".into()),
                    icon: None,
                    expanded: None,
                });
            }
        }
    }
    rows
}

/// Min, median and max of `times` in microseconds, and all of them in order.
fn spread(mut times: Vec<Duration>) -> String {
    times.sort();
    let micros: Vec<u128> = times.iter().map(Duration::as_micros).collect();
    format!(
        "min {} us, median {} us, max {} us (all: {micros:?})",
        micros[0],
        micros[micros.len() / 2],
        micros[micros.len() - 1]
    )
}

/// The check of plan 9, check 7, again over the row source that replaced the batch (S2-CG
/// decisions 8, OD-46 (b); package S2-CGa2, `hbs_ui.md` 28.13). The time is printed and not
/// judged: the test asserts what the tree asks and keeps.
#[gpui::test]
fn probe_tree_source_of_50_000_rows_asks_for_the_painted_rows_and_reports_the_time_of_a_new_source(
    cx: &mut TestAppContext,
) {
    let mut harness = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| Tree::new("행 없음", appearance, 1, cx))
    });
    let sources: Vec<Rc<RowSource>> = (0..2)
        .map(|_| Rc::new(RowSource::new(explorer_rows())))
        .collect();
    assert!(sources.iter().all(|source| source.len() == TREE_ROWS));
    // A selection in the middle, so that every new source has an id to follow.
    let middle = "bench-25/group-4/test-055.hbt";
    let first: Rc<dyn TreeSource> = sources[0].clone();
    harness.update(|tree, _, cx| tree.set_source(first, cx));
    harness.draw();
    assert_eq!(
        harness.update(|tree, _, cx| tree.select(middle, cx)),
        Ok(())
    );
    // The owner keeps every source it gives, so the call frees no row (46.18: the owner
    // frees rows off the foreground). The sources are built before the clock starts. Two
    // times per run: the call alone, measured inside the update, and the whole update as
    // S2-CGa row 1 measured `set_rows`, which includes the frame gpui's test platform draws
    // when an update that notified ends.
    let mut kept = Vec::with_capacity(TREE_RUNS);
    let mut kept_with_frame = Vec::with_capacity(TREE_RUNS);
    for run in 0..TREE_RUNS {
        let source = sources[(run + 1) % 2].clone();
        source.forget_asked();
        let given: Rc<dyn TreeSource> = source.clone();
        let counted = source.clone();
        let started = Instant::now();
        let (call, asked) = harness.update(move |tree, _, cx| {
            let started = Instant::now();
            tree.set_source(given, cx);
            (
                started.elapsed(),
                (counted.rows_asked(), counted.positions_asked()),
            )
        });
        kept_with_frame.push(started.elapsed());
        kept.push(call);
        assert!(asked.0 <= 2 && asked.1 <= 2, "{asked:?}");
    }
    // One frame asks for the painted rows only.
    let current = &sources[TREE_RUNS % 2];
    current.forget_asked();
    harness.draw();
    let frame = harness.read(|tree, _| tree.frame());
    let asked = current.rows_asked();
    assert!(
        frame.constructed > 0 && frame.constructed < 100,
        "{}",
        frame.constructed
    );
    assert!(
        asked >= frame.rows.len() && asked <= frame.constructed + 1,
        "asked {asked} for {} built",
        frame.constructed
    );
    assert_eq!(
        harness.read(|tree, _| tree.selected()).as_deref(),
        Some(middle)
    );
    // The tree holds the last handle of the source it replaces, so the call also frees its
    // 50 000 rows on the foreground.
    drop(sources);
    let mut freed = Vec::with_capacity(TREE_RUNS);
    for _ in 0..TREE_RUNS {
        let fresh: Rc<dyn TreeSource> = Rc::new(RowSource::new(explorer_rows()));
        let call = harness.update(move |tree, _, cx| {
            let started = Instant::now();
            tree.set_source(fresh, cx);
            started.elapsed()
        });
        freed.push(call);
    }
    assert_eq!(
        harness.read(|tree, _| tree.selected()).as_deref(),
        Some(middle)
    );
    let build = if cfg!(debug_assertions) {
        "debug (test profile)"
    } else {
        "optimized"
    };
    eprintln!(
        "S2-CG plan 9 check 7 (S2-CGa2): Tree::set_source over {TREE_ROWS} rows, {TREE_RUNS} runs \
         each on the gpui test platform, {build} build, a selection to follow. The owner keeps \
         the old source, the call alone: {}. The same, the whole update with the frame it \
         draws: {}. The tree frees the old source, the call alone: {}. One frame asked {asked} \
         rows ({} built, {} painted).",
        spread(kept),
        spread(kept_with_frame),
        spread(freed),
        frame.constructed,
        frame.rows.len(),
    );
}
