//! The frame record of the editor (plan 1.3, first cell; `hbs_ui.md` 46.12): only the rows of
//! the viewport are made and painted, every rectangle lies in the text viewport, the gutter,
//! the reveal margins, tab stops and control pictures, the horizontal extent, the last row at
//! the top, painted matches only, fonts and themes, the kit scroll bars on both axes, no frame
//! asked for while the text viewport has no height.
//!
//! Expected geometry is computed from the rules and the test platform's glyph advance (0.6 of
//! the font size for every glyph of one UTF-16 unit), not from the widget.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, lines};
use crate::support::WINDOW;
use gpui::{Bounds, Hsla, Modifiers, MouseButton, Pixels, TestAppContext, Window, point, px, size};
use hbs_ui::{
    editor::{
        EDITOR_HSCROLL_MARGIN_COLUMNS, EDITOR_SCROLL_MARGIN_ROWS, EDITOR_TAB_COLUMNS, EditorAction,
        EditorEvent, EditorFrame, FindMatches, FindRequest, Selection, SourceChange,
    },
    fixtures::text::PlainText,
    theme::{ThemeMode, Token},
};
use std::{cell::Cell, rc::Rc};

/// The content font of the default appearance.
const FONT: f32 = 15.;
const ROW: f32 = FONT * 1.5;
const ADVANCE: f32 = FONT * 0.6;
/// `UiMetrics::padding` at the default UI font 14.
const PADDING: f32 = 8.;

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

fn within(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

/// `count` LF lines `행 {n} 내용`, the last without ending.
fn many(count: usize) -> PlainText {
    let contents: Vec<String> = (0..count).map(|n| format!("행 {n} 내용")).collect();
    let pairs: Vec<(&str, &str)> = contents
        .iter()
        .enumerate()
        .map(|(index, content)| (content.as_str(), if index + 1 == count { "" } else { "\n" }))
        .collect();
    PlainText::new(false, &pairs)
}

fn frame(editor: &mut Editor) -> EditorFrame {
    editor.harness.read(|widget, _| widget.frame().clone())
}

fn head_row(editor: &mut Editor) -> usize {
    editor.harness.read(|widget, _| {
        widget
            .source()
            .line_at(widget.selection().head)
            .unwrap_or(0)
    })
}

#[gpui::test]
fn fifty_thousand_rows_paint_and_make_only_the_rows_of_the_viewport(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, many(50_000), &[]);
    let start = frame(&mut editor);
    assert_eq!(start.total_rows, 50_000);
    let text = start.text.unwrap();
    assert_eq!(text.size.height, WINDOW.height);
    let visible = (f32::from(text.size.height) / ROW).ceil() as usize;
    assert_eq!(start.rows.len(), visible);
    assert!(
        start
            .rows
            .iter()
            .enumerate()
            .all(|(index, row)| row.row == index)
    );
    for key in ["ctrl-end", "pageup", "pageup", "ctrl-home", "pagedown"] {
        editor.harness.key(key);
        let shown = frame(&mut editor);
        assert!(
            shown.rows.len() <= visible + 1,
            "{key}: {} rows",
            shown.rows.len()
        );
        assert_eq!(
            shown.constructed,
            shown.rows.len(),
            "{key}: the frame makes the rows it paints and no others"
        );
        let caret = shown.caret.expect("the caret row is revealed");
        assert!(within(caret, text), "{key}: {caret:?}");
    }
    editor.harness.key("ctrl-end");
    assert!(frame(&mut editor).rows.iter().any(|row| row.row == 49_999));
}

#[gpui::test]
fn caret_selection_composition_and_matches_lie_inside_the_text_viewport(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, many(200), &[]);
    let events = editor.events();
    let start_of = |editor: &mut Editor, row: usize| {
        editor
            .harness
            .read(|widget, _| widget.source().line(row).unwrap().start)
    };
    // A selection from a row above the viewport to one below it.
    let (anchor, head) = (start_of(&mut editor, 2), start_of(&mut editor, 150));
    editor.select(Selection { anchor, head });
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
        .unwrap();
    editor.settle();
    let request = events
        .take()
        .into_iter()
        .find_map(|event| match event {
            EditorEvent::FindRequested(request) => Some(request),
            _ => None,
        })
        .expect("the bar asks for a search");
    let ranges: Vec<_> = (0..200)
        .map(|n| {
            let start = editor
                .harness
                .read(|widget, _| widget.source().line(n).unwrap().start);
            start..start + 3
        })
        .collect();
    let answered = editor.harness.update(|widget, _, cx| {
        widget.set_find_matches(
            &request,
            FindMatches {
                ranges,
                complete: true,
            },
            cx,
        )
    });
    assert_eq!(answered, Ok(true));
    let focus = editor.text_focus();
    editor.harness.focus(&focus);
    editor
        .harness
        .wheel(point(px(300.), px(300.)), point(px(0.), px(-500.)));
    let shown = frame(&mut editor);
    let text = shown.text.unwrap();
    assert!(!shown.selection.is_empty());
    assert!(!shown.matches.is_empty());
    for bounds in shown
        .selection
        .iter()
        .chain(shown.matches.iter().map(|found| &found.bounds))
    {
        assert!(within(*bounds, text), "{bounds:?} outside {text:?}");
    }
    assert!(
        shown.matches.len() <= shown.rows.len(),
        "only painted matches: {} for {} rows",
        shown.matches.len(),
        shown.rows.len()
    );
    // A composition and its caret stay inside too.
    let row = shown.rows[5].row;
    let caret = start_of(&mut editor, row);
    editor.select(Selection::caret(caret));
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "한글", Some(2..2));
    editor.harness.draw();
    let shown = frame(&mut editor);
    assert!(!shown.composition.is_empty());
    for bounds in shown.composition.iter().chain(shown.caret.iter()) {
        assert!(within(*bounds, text), "{bounds:?}");
    }
}

#[gpui::test]
fn the_gutter_numbers_the_painted_rows_and_reserves_at_least_four_digits(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd"]), &[]);
    let shown = frame(&mut editor);
    let gutter = shown.gutter.unwrap();
    assert_eq!(gutter.size.width, px(56.));
    assert_eq!(shown.text.unwrap().left(), gutter.right());
    assert_eq!(shown.rows.len(), 2);
    for row in &shown.rows {
        assert_eq!(row.number, row.row + 1);
        assert_eq!(row.bounds.size.height, px(ROW));
        assert_eq!(
            row.bounds.top(),
            shown.text.unwrap().top() + px(ROW) * row.row as f32
        );
    }
    let mut big = Editor::new(&mut TestAppContext::single(), many(50_000), &[]);
    let gutter = frame(&mut big).gutter.unwrap();
    assert_eq!(gutter.size.width, px(5. * ADVANCE + 14.));
    big.harness.key("ctrl-end");
    let shown = frame(&mut big);
    let last = shown.rows.last().unwrap();
    assert_eq!((last.row, last.number), (49_999, 50_000));
}

#[gpui::test]
fn the_active_row_and_the_row_under_the_pointer_have_their_tokens(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd", "ef", "gh"]), &[]);
    editor.select(Selection::caret(4));
    // The pointer below the last row: no row is under it.
    editor
        .harness
        .cx
        .simulate_mouse_move(point(px(400.), px(500.)), None, Modifiers::none());
    editor.harness.draw();
    let shown = frame(&mut editor);
    for row in &shown.rows {
        assert_eq!(row.active, row.row == 1);
        let token = if row.row == 1 {
            Token::EditorActiveLineNumber
        } else {
            Token::EditorLineNumber
        };
        assert_eq!(row.number_token, token, "row {}", row.row);
    }
    let over = shown.rows[3].bounds.center();
    editor
        .harness
        .cx
        .simulate_mouse_move(over, None, Modifiers::none());
    editor.harness.draw();
    let shown = frame(&mut editor);
    assert_eq!(shown.rows[3].number_token, Token::EditorHoverLineNumber);
    assert_eq!(shown.rows[1].number_token, Token::EditorActiveLineNumber);
    assert_eq!(shown.rows[0].number_token, Token::EditorLineNumber);
    // The active row is highlighted across gutter and text (`current_line_highlight` all).
    let style = editor.harness.style();
    let active = shown.rows[1].bounds;
    editor.harness.cx.update(|window, _| {
        let color = style.theme.color(Token::EditorActiveLineBackground);
        assert!(painted(window, active, color));
    });
}

#[gpui::test]
fn keyboard_moves_keep_the_scroll_margins(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, many(400), &[]);
    let text = frame(&mut editor).text.unwrap();
    let margin = px(ROW) * EDITOR_SCROLL_MARGIN_ROWS as f32;
    for step in 0..60 {
        editor.harness.key("down");
        let caret = frame(&mut editor).caret.unwrap();
        assert!(
            caret.bottom() + margin <= text.bottom() + px(0.01),
            "down {step}: {caret:?} in {text:?}"
        );
    }
    assert!(frame(&mut editor).scroll.y > px(0.));
    for step in 0..40 {
        editor.harness.key("up");
        let caret = frame(&mut editor).caret.unwrap();
        if head_row(&mut editor) >= EDITOR_SCROLL_MARGIN_ROWS {
            assert!(
                caret.top() >= text.top() + margin - px(0.01),
                "up {step}: {caret:?}"
            );
        }
    }
    // A page is the number of whole rows of the viewport.
    editor.harness.key("ctrl-home");
    let page = (f32::from(text.size.height) / ROW).floor() as usize;
    editor.harness.key("pagedown");
    assert_eq!(head_row(&mut editor), page);
    editor.harness.key("pageup");
    assert_eq!(head_row(&mut editor), 0);
    // Horizontal: the caret keeps five space advances from the right edge.
    let long = "가나다라마바사아자차카타파하".repeat(20);
    let mut wide = Editor::new(&mut TestAppContext::single(), lines(&[&long, "x"]), &[]);
    wide.harness.key("end");
    wide.harness.draw();
    let shown = frame(&mut wide);
    let caret = shown.caret.unwrap();
    let text = shown.text.unwrap();
    assert!(shown.scroll.x > px(0.));
    let columns = px(ADVANCE) * EDITOR_HSCROLL_MARGIN_COLUMNS as f32;
    assert!(
        caret.left() + columns <= text.right() + px(0.01),
        "{caret:?} {text:?}"
    );
    assert!(
        caret.left() + columns >= text.right() - px(ADVANCE),
        "revealed, not further"
    );
    wide.harness.key("home");
    assert_eq!(frame(&mut wide).scroll.x, px(0.));
}

#[gpui::test]
fn a_tab_reaches_its_stop_and_a_lone_carriage_return_has_a_place(cx: &mut TestAppContext) {
    let text = PlainText::new(
        false,
        &[("\tab", "\n"), ("a\rb", "\n"), ("x\u{0}y\u{7f}", "")],
    );
    let mut editor = Editor::new(cx, text, &[]);
    let left = frame(&mut editor).text.unwrap().left();
    let x = |editor: &mut Editor, offset: usize| {
        editor
            .harness
            .read(|widget, _| widget.caret_bounds(offset).unwrap().left())
    };
    let stop = px(ADVANCE) * EDITOR_TAB_COLUMNS as f32;
    assert_eq!(x(&mut editor, 0), left);
    assert_eq!(x(&mut editor, 1), left + stop, "after the tab");
    assert_eq!(x(&mut editor, 2), left + stop + px(ADVANCE));
    // "a\rb" starts at 4: the carriage return is drawn as one control picture.
    assert_eq!(x(&mut editor, 5), left + px(ADVANCE));
    assert_eq!(
        x(&mut editor, 6),
        left + px(2. * ADVANCE),
        "after the lone CR"
    );
    assert_eq!(x(&mut editor, 7), left + px(3. * ADVANCE));
    // U+0000 and U+007F each have a place of their own; "x\0y\x7f" starts at 8.
    assert_eq!(x(&mut editor, 9), left + px(ADVANCE));
    assert_eq!(x(&mut editor, 10), left + px(2. * ADVANCE));
    assert_eq!(x(&mut editor, 12), left + px(4. * ADVANCE));
    // A tab that starts between two stops reaches the next one.
    let mut between = Editor::new(&mut TestAppContext::single(), lines(&["ab\tc"]), &[]);
    let left = frame(&mut between).text.unwrap().left();
    assert_eq!(x(&mut between, 3), left + stop);
}

#[gpui::test]
fn the_horizontal_extent_grows_with_the_widest_row_shaped_and_does_not_shrink(
    cx: &mut TestAppContext,
) {
    let long = "x".repeat(200);
    let mut contents: Vec<&str> = vec!["ab"; 120];
    contents[100] = &long;
    let mut editor = Editor::new(cx, lines(&contents), &[]);
    let margin = ADVANCE * EDITOR_HSCROLL_MARGIN_COLUMNS as f32;
    assert_eq!(frame(&mut editor).content_width, px(2. * ADVANCE + margin));
    editor.harness.key("ctrl-end");
    let wide = frame(&mut editor).content_width;
    assert_eq!(wide, px(200. * ADVANCE + margin));
    editor.harness.key("ctrl-home");
    assert_eq!(frame(&mut editor).content_width, wide, "it does not shrink");
    // A new text starts again from the rows it shapes.
    let source = Rc::new(lines(&["abc"]));
    editor
        .harness
        .update(|widget, window, cx| widget.set_source(source, SourceChange::Reset, window, cx))
        .unwrap();
    editor.harness.draw();
    assert_eq!(frame(&mut editor).content_width, px(3. * ADVANCE + margin));
}

#[gpui::test]
fn the_last_row_can_be_scrolled_to_the_top_of_the_viewport(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, many(300), &[]);
    for _ in 0..4 {
        editor
            .harness
            .wheel(point(px(300.), px(300.)), point(px(0.), px(-100_000.)));
    }
    let shown = frame(&mut editor);
    assert_eq!(shown.scroll.y, px(ROW * 299.));
    assert_eq!(shown.rows.len(), 1);
    assert_eq!(shown.rows[0].row, 299);
    assert_eq!(shown.rows[0].bounds.top(), shown.text.unwrap().top());
}

#[gpui::test]
fn every_font_size_and_both_themes_give_rows_of_one_and_a_half_the_content_font(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd"]), &[]);
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for font in [12, 16, 24] {
            editor.harness.mode(mode);
            editor.harness.fonts(font, font);
            editor.harness.draw();
            let shown = frame(&mut editor);
            let size = font as f32;
            assert_eq!(shown.font_size, px(size));
            assert_eq!(shown.row_height, px(size * 1.5));
            assert_eq!(
                shown.content_width,
                px(2. * 0.6 * size + 0.6 * size * EDITOR_HSCROLL_MARGIN_COLUMNS as f32)
            );
            let caret = shown.caret.unwrap();
            assert_eq!(caret.size.height, px(size * 1.5));
            assert!(within(caret, shown.text.unwrap()));
            assert!(
                shown
                    .rows
                    .iter()
                    .all(|row| row.bounds.size.height == px(size * 1.5))
            );
            let style = editor.harness.style();
            let gutter = shown.gutter.unwrap();
            let active = shown.rows[0].bounds;
            editor.harness.cx.update(|window, _| {
                let color = |token| style.theme.color(token);
                assert!(
                    painted(window, gutter, color(Token::EditorGutterBackground)),
                    "gutter {mode:?} {font}"
                );
                assert!(
                    painted(window, active, color(Token::EditorActiveLineBackground)),
                    "active row {mode:?} {font}"
                );
                assert!(
                    painted(window, caret, color(Token::PlayerCursor)),
                    "caret {mode:?} {font}"
                );
            });
        }
    }
}

#[gpui::test]
fn the_kit_scroll_bars_scroll_both_axes(cx: &mut TestAppContext) {
    let long = "가".repeat(400);
    let mut contents: Vec<&str> = vec!["ab"; 300];
    contents[0] = &long;
    let mut editor = Editor::new(cx, lines(&contents), &[]);
    editor.harness.draw();
    let shown = frame(&mut editor);
    let text = shown.text.unwrap();
    let viewport = Bounds::from_corners(shown.gutter.unwrap().origin, text.bottom_right());
    // The vertical track below its thumb pages down.
    editor.harness.click(
        point(viewport.right() - px(2.), viewport.bottom() - px(40.)),
        Modifiers::none(),
    );
    let paged = frame(&mut editor).scroll;
    assert!(paged.y > px(0.), "{paged:?}");
    // The horizontal track right of its thumb pages right.
    editor.harness.click(
        point(viewport.right() - px(40.), viewport.bottom() - px(2.)),
        Modifiers::none(),
    );
    let paged = frame(&mut editor).scroll;
    assert!(paged.x > px(0.), "{paged:?}");
    // The wheel scrolls too.
    let before = frame(&mut editor).scroll.y;
    editor
        .harness
        .wheel(point(px(300.), px(300.)), point(px(0.), px(-90.)));
    assert_eq!(frame(&mut editor).scroll.y, before + px(90.));
    // No timer runs while the editor is idle: the caret does not blink and an idle frame
    // asks for no next frame.
    editor
        .harness
        .cx
        .update(|window, cx| window.simulate_next_frame(cx));
    editor.harness.draw();
    editor.harness.draw();
    let scheduled = editor
        .harness
        .cx
        .update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(scheduled, 0);
}

#[gpui::test]
fn a_click_near_the_edge_does_not_scroll_and_a_drag_past_it_scrolls_on_moves(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, many(300), &[]);
    let shown = frame(&mut editor);
    let text = shown.text.unwrap();
    let last = shown.rows.last().unwrap().bounds;
    editor.harness.click(
        point(text.left() + px(4.), last.top() + px(2.)),
        Modifiers::none(),
    );
    assert_eq!(frame(&mut editor).scroll.y, px(0.));
    assert_eq!(head_row(&mut editor), shown.rows.len() - 1);
    // A drag that leaves the viewport scrolls when the pointer moves, and only then.
    let start = editor.point_of(0);
    editor
        .harness
        .cx
        .simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    editor.harness.draw();
    let below = point(text.left() + px(10.), text.bottom() + px(5. * ROW));
    editor
        .harness
        .cx
        .simulate_mouse_move(below, MouseButton::Left, Modifiers::none());
    editor.harness.draw();
    let moved = frame(&mut editor).scroll.y;
    assert!(moved > px(0.));
    editor.harness.draw();
    editor.harness.draw();
    assert_eq!(
        frame(&mut editor).scroll.y,
        moved,
        "no timer scrolls further"
    );
    editor
        .harness
        .cx
        .simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
    editor.harness.draw();
    let selection = editor.selection();
    assert_eq!(selection.anchor, 0);
    assert!(selection.head > 0);
}

#[gpui::test]
fn the_find_bar_takes_its_place_above_the_text_and_matches_have_their_tokens(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, lines(&["ab ab"]), &[]);
    let before = frame(&mut editor);
    assert_eq!(before.find_bar, None);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
        .unwrap();
    editor.harness.draw();
    let shown = frame(&mut editor);
    let bar = shown.find_bar.unwrap();
    let text = shown.text.unwrap();
    assert!(within(bar, shown.bounds.unwrap()));
    assert!(bar.bottom() <= text.top());
    assert_eq!(
        text.size.height,
        before.text.unwrap().size.height - bar.size.height
    );
    let request = FindRequest {
        generation: 0,
        query: "ab".into(),
        case_sensitive: false,
    };
    let answered = editor.harness.update(|widget, _, cx| {
        widget.set_find_matches(
            &request,
            FindMatches {
                ranges: vec![0..2, 3..5],
                complete: true,
            },
            cx,
        )
    });
    assert_eq!(answered, Ok(true));
    editor.harness.draw();
    let shown = frame(&mut editor);
    assert_eq!(shown.matches.len(), 2);
    assert_eq!(shown.matches.iter().filter(|found| found.active).count(), 1);
    let style = editor.harness.style();
    let (first, second) = (shown.matches[0].bounds, shown.matches[1].bounds);
    editor.harness.cx.update(|window, _| {
        let color = |token| style.theme.color(token);
        assert!(painted(
            window,
            first,
            color(Token::SearchActiveMatchBackground)
        ));
        assert!(painted(window, second, color(Token::SearchMatchBackground)));
    });
}

/// A text viewport of zero height paints nothing and asks for no frame (S1-R arch-2). The
/// find bar with its replace row fills a window no taller than the bar, so the text, which
/// takes the rest (`flex_1`, `min_h_0`), gets no height. Frames of that unchanged editor
/// notify no observer of it and leave no next-frame callback. A new text is one change and is
/// drawn without starting a run of frames; a taller window brings the rows back. Catches a
/// prepaint that asks for another frame whenever the viewport is zero: the test platform then
/// draws frame after frame inside one update, and the bound on notifications fails the test.
#[gpui::test]
fn a_viewport_of_zero_height_asks_for_no_frame_until_something_changes(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd", "ef"]), &[]);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenReplace, window, cx))
        .unwrap();
    editor.harness.draw();
    let shown = frame(&mut editor);
    let bar = shown.find_bar.unwrap();
    assert_eq!(shown.rows.len(), 3);
    let active = editor
        .harness
        .style()
        .theme
        .color(Token::EditorActiveLineBackground);
    let text_painted = |editor: &mut Editor| {
        editor.harness.cx.update(|window, _| {
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.background == active.into())
        })
    };
    assert!(text_painted(&mut editor));

    // The test platform draws a dirty window as soon as the effects run out, so a frame that
    // asks for the next one would loop inside one update; the bound turns that into a failure.
    // One change notifies a few times.
    const NOTIFICATIONS_MAX: usize = 64;
    let notified = Rc::new(Cell::new(0_usize));
    let count = notified.clone();
    let part = editor.harness.part.clone();
    let _watch = editor.harness.cx.update(|_, cx| {
        cx.observe(&part, move |_, _| {
            count.set(count.get() + 1);
            assert!(
                count.get() <= NOTIFICATIONS_MAX,
                "the editor asked for frame after frame"
            );
        })
    });
    // Runs what earlier frames left for the next one, then draws two frames of the unchanged
    // editor and returns the notifications of the editor and the next-frame callbacks since.
    let idle = |editor: &mut Editor| {
        editor.settle();
        notified.set(0);
        editor.harness.draw();
        editor.harness.draw();
        let scheduled = editor
            .harness
            .cx
            .update(|window, cx| window.simulate_next_frame(cx));
        (notified.get(), scheduled)
    };
    editor
        .harness
        .cx
        .simulate_resize(size(WINDOW.width, bar.bottom()));
    editor.harness.draw();
    assert_eq!(
        editor.harness.bounds("editor-find-bar"),
        Some(bar),
        "the bar fills the window"
    );
    assert!(!text_painted(&mut editor), "the text has no height");
    assert_eq!(idle(&mut editor), (0, 0), "idle frames ask for none");

    // A new text is told; the frames after it ask for none.
    let source = Rc::new(lines(&["gh", "ij"]));
    notified.set(0);
    editor
        .harness
        .update(|widget, window, cx| widget.set_source(source, SourceChange::Reset, window, cx))
        .unwrap();
    editor.harness.draw();
    assert!(notified.get() > 0, "the change was told");
    assert!(!text_painted(&mut editor), "the text has no height");
    assert_eq!(idle(&mut editor), (0, 0), "idle frames ask for none");

    // A taller window: the rows of the new text are painted.
    editor.harness.cx.simulate_resize(WINDOW);
    editor.harness.draw();
    let shown = frame(&mut editor);
    assert_eq!(shown.total_rows, 2);
    assert_eq!(
        shown.rows.iter().map(|row| row.row).collect::<Vec<_>>(),
        [0, 1]
    );
    assert!(shown.text.unwrap().size.height > px(0.));
    assert!(text_painted(&mut editor));
}

#[gpui::test]
fn debug_gutter_keeps_both_marks_and_never_applies_a_stale_row(cx: &mut TestAppContext) {
    use hbs_ui::debug_display::{GutterError, GutterMark::*};
    use std::{collections::BTreeMap, sync::Arc};
    let mut editor = Editor::new(cx, many(50_000), &[]);
    let width = frame(&mut editor).gutter.unwrap().size.width;
    let breaks = Arc::new(BTreeMap::from([
        (1, Breakpoint),
        (2, Relocated),
        (49999, Unresolved),
    ]));
    editor.harness.update(|widget, _, cx| {
        assert_eq!(
            widget.set_debug_gutter(0, breaks.clone(), Some(2), cx),
            Ok(true)
        );
        assert_eq!(
            widget.set_debug_gutter(0, Arc::default(), Some(50_000), cx),
            Err(GutterError::RowOutsideDocument)
        );
        assert_eq!(
            widget.set_debug_gutter(0, Arc::new(BTreeMap::from([(0, Position)])), None, cx),
            Err(GutterError::InvalidBreakpoint)
        );
    });
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(
        shown.gutter.unwrap().size.width,
        width + px(PADDING + 2. * 9.)
    );
    assert_eq!(shown.rows[1].debug_marks, [Some(Breakpoint), None]);
    assert_eq!(shown.rows[2].debug_marks, [Some(Relocated), Some(Position)]);
    assert!(shown.rows.len() < 100);
    editor.harness.key("ctrl-end");
    let end = frame(&mut editor);
    assert_eq!(
        end.rows.last().unwrap().debug_marks,
        [Some(Unresolved), None]
    );
    editor.harness.update(|widget, window, cx| {
        widget
            .set_source(Rc::new(many(3)), SourceChange::Reset, window, cx)
            .unwrap();
        assert_eq!(widget.set_debug_gutter(0, breaks, Some(2), cx), Ok(false));
    });
    editor.settle();
    let reset = frame(&mut editor);
    assert!(reset.rows.iter().all(|row| row.debug_marks == [None, None]));
    assert_eq!(reset.gutter.unwrap().size.width, px(56.));
}

/// FR-UXA-31: catches gutter marks that typing wipes. With a breakpoint on row 2 and the
/// position on row 3, a letter typed on row 0 keeps both where they are, and a line break
/// typed on row 0 moves both one row down; the owner's next marks replace them. Before
/// FX-UI1b every edit cleared the marks until the owner's next answer.
#[gpui::test]
fn gutter_marks_move_with_typed_text(cx: &mut TestAppContext) {
    use hbs_ui::debug_display::GutterMark::*;
    use std::{collections::BTreeMap, sync::Arc};
    let mut editor = Editor::new(cx, super::lines(&["a", "b", "c", "d"]), &[]);
    editor.harness.update(|widget, _, cx| {
        let generation = widget.generation();
        assert_eq!(
            widget.set_debug_gutter(
                generation,
                Arc::new(BTreeMap::from([(2, Breakpoint)])),
                Some(3),
                cx
            ),
            Ok(true)
        );
    });
    editor.settle();
    let marks = |editor: &mut Editor| {
        frame(editor)
            .rows
            .iter()
            .map(|row| row.debug_marks)
            .collect::<Vec<_>>()
    };
    editor.select(hbs_ui::editor::Selection::caret(1));
    editor.harness.keys("x");
    editor.settle();
    assert_eq!(
        editor.bytes(),
        "ax
b
c
d"
    );
    let shown = marks(&mut editor);
    assert_eq!(shown[2], [Some(Breakpoint), None]);
    assert_eq!(shown[3], [None, Some(Position)]);
    editor.harness.key("enter");
    editor.settle();
    assert_eq!(
        editor.bytes(),
        "ax

b
c
d"
    );
    let shown = marks(&mut editor);
    assert_eq!(shown[2], [None, None]);
    assert_eq!(shown[3], [Some(Breakpoint), None]);
    assert_eq!(shown[4], [None, Some(Position)]);
}

/// Package UXR-T1 (`ux.md` 7.2): the right button in the gutter of a row with a breakpoint mark
/// asks the owner for that mark's menu and leaves the caret where it is; on a row without a mark
/// it asks for the text's menu. The pointer over the mark's gutter has the owner's words for the
/// row as its tooltip, over the row's text or a row without words none, and the words move with
/// the typed text as the mark does. Catches the text's menu on a mark, a mark's menu on another
/// row, a caret moved by the press, a tooltip of another row, and words left on a row the mark
/// left.
#[gpui::test]
fn a_breakpoint_mark_has_its_menu_and_its_words(cx: &mut TestAppContext) {
    use hbs_ui::debug_display::GutterMark::*;
    use hbs_ui::editor::{DocumentEditor, GutterMenuRequest, LineMenuRequest};
    use std::{cell::RefCell, collections::BTreeMap, sync::Arc};
    let mut editor = Editor::new(cx, lines(&["a", "b", "c", "d"]), &[]);
    let part = editor.harness.part.clone();
    let marks = editor
        .harness
        .record::<DocumentEditor, GutterMenuRequest>(&part);
    let texts = Rc::new(RefCell::new(0));
    let count = texts.clone();
    let _text = editor.harness.cx.update(|_, cx| {
        cx.subscribe(&part, move |_, _: &LineMenuRequest, _| {
            *count.borrow_mut() += 1
        })
    });
    editor.harness.update(|widget, _, cx| {
        widget.enable_breakpoint_clicks();
        let generation = widget.generation();
        let set = BTreeMap::from([(1, Off), (2, Breakpoint)]);
        assert_eq!(
            widget.set_debug_gutter(generation, Arc::new(set), None, cx),
            Ok(true)
        );
        let words = Arc::new(BTreeMap::from([(1, "중단점 꺼 둠".into())]));
        assert!(widget.set_mark_words(generation, words.clone(), cx));
        assert!(!widget.set_mark_words(generation + 1, words, cx));
    });
    editor.settle();
    let shown = frame(&mut editor);
    assert_eq!(shown.rows[1].debug_marks, [Some(Off), None]);
    let gutter = shown.gutter.unwrap();
    let spot = |row: usize| point(gutter.left() + px(4.), shown.rows[row].bounds.center().y);
    let right = |editor: &mut Editor, at| {
        let cx = &mut editor.harness.cx;
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        editor.settle();
    };
    editor.select(Selection::caret(6));
    right(&mut editor, spot(1));
    assert_eq!(
        marks.take(),
        [GutterMenuRequest {
            generation: 0,
            row: 1
        }]
    );
    assert_eq!(*texts.borrow(), 0);
    assert_eq!(editor.selection(), Selection::caret(6));
    right(&mut editor, spot(0));
    assert_eq!((marks.take().len(), *texts.borrow()), (0, 1));
    // The tooltip's place over the mark's gutter.
    let hover = |editor: &mut Editor, at| {
        editor
            .harness
            .cx
            .simulate_mouse_move(at, None::<MouseButton>, Modifiers::none());
        editor.settle();
        editor.harness.cx.debug_bounds("editor-mark-tip")
    };
    let words = |editor: &mut Editor| editor.harness.read(|widget, _| widget.hovered_mark_words());
    let tip = hover(&mut editor, spot(1)).unwrap_or_else(|| panic!("no tooltip place"));
    assert!(within(tip, gutter), "{tip:?} in {gutter:?}");
    assert_eq!(words(&mut editor), Some((1, "중단점 꺼 둠".into())));
    assert!(hover(&mut editor, spot(2)).is_none());
    assert!(hover(&mut editor, shown.rows[1].bounds.center()).is_none());
    // A line break above moves the mark and its words one row down.
    editor.select(Selection::caret(1));
    editor.harness.key("enter");
    editor.settle();
    assert!(hover(&mut editor, spot(1)).is_none());
    hover(&mut editor, spot(2));
    assert_eq!(words(&mut editor), Some((2, "중단점 꺼 둠".into())));
}

/// Package UXR-RUN2 (`ux.md` 4.8 「실행 표지」: the marker's tooltip is the action's name and why it
/// is off): the pointer over a run marker asks the owner for that row's words once and puts a
/// place with them as its tooltip over the marker in the gutter; over another marker it asks for
/// that one, and the owner's `None` shows no place; over the text of a marker's row, nothing.
/// Catches a marker without its tooltip, the words of another row, the owner asked again while
/// the pointer stays, and a tooltip's place left over the gutter after the pointer moved off.
#[gpui::test]
fn a_run_markers_tooltip_is_the_owners_words_over_the_marker(cx: &mut TestAppContext) {
    use gpui::SharedString;
    use std::{cell::RefCell, collections::BTreeSet, sync::Arc};
    let mut editor = Editor::new(cx, lines(&["a", "test t", "b", "test u"]), &[]);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    editor.harness.update(|widget, _, cx| {
        let generation = widget.generation();
        assert_eq!(
            widget.set_run_marks(generation, Arc::new(BTreeSet::from([1, 3])), cx),
            Ok(true)
        );
        widget.set_run_mark_tooltip(Rc::new(move |row, _| {
            log.borrow_mut().push(row);
            (row == 1).then(|| SharedString::from("실행 · 쓸 수 없음(기록 없음)"))
        }));
    });
    editor.settle();
    let shown = frame(&mut editor);
    let gutter = shown.gutter.unwrap();
    let marker = |row: usize| {
        let bounds = shown.rows.iter().find(|r| r.row == row).unwrap().bounds;
        point(
            gutter.left() + px(PADDING / 2.),
            bounds.top() + bounds.size.height / 2.,
        )
    };
    let tip = |editor: &mut Editor| {
        editor.harness.draw();
        editor.harness.cx.debug_bounds("editor-run-marker-tip")
    };
    let hovered = |editor: &mut Editor| editor.harness.read(|widget, _| widget.hovered_run_mark());
    let move_to = |editor: &mut Editor, at| {
        editor
            .harness
            .cx
            .simulate_mouse_move(at, None::<MouseButton>, Modifiers::none());
        editor.settle();
    };
    move_to(&mut editor, marker(1));
    assert_eq!(
        hovered(&mut editor),
        Some((1, SharedString::from("실행 · 쓸 수 없음(기록 없음)")))
    );
    let place = tip(&mut editor).unwrap_or_else(|| panic!("no tooltip place over the marker"));
    let row = shown.rows.iter().find(|r| r.row == 1).unwrap().bounds;
    assert_eq!(
        (place.top(), place.size.height),
        (row.top(), row.size.height)
    );
    assert!(within(place, gutter), "{place:?} in {gutter:?}");
    // The pointer stays on the marker: the owner is not asked again.
    move_to(&mut editor, marker(1) + point(px(1.), px(1.)));
    assert_eq!(*asked.borrow(), [1]);
    // Another marker whose owner gives no words: no place, and not asked again while there.
    move_to(&mut editor, marker(3));
    move_to(&mut editor, marker(3) + point(px(1.), px(1.)));
    assert_eq!(*asked.borrow(), [1, 3]);
    assert_eq!(hovered(&mut editor), None);
    assert!(tip(&mut editor).is_none());
    // The text of the marker's row: no marker under the pointer, no place.
    move_to(&mut editor, marker(1));
    move_to(
        &mut editor,
        point(gutter.right() + px(4. * ADVANCE), marker(1).y),
    );
    assert_eq!(hovered(&mut editor), None);
    assert!(tip(&mut editor).is_none());
}

/// Review UXR-RUN2 F2 (package UXR-FIN): while the pointer stays on a run marker, the owner's
/// refresh asks its words again and the tooltip's words become the new ones (a run started
/// elsewhere, an off reason that went away); with the pointer on no marker a refresh asks
/// nothing. Catches the words asked once when the pointer came and kept after the judgment
/// changed, and a refresh that asks for a marker the pointer is not over.
#[gpui::test]
fn a_run_markers_tooltip_follows_the_owners_refreshed_words(cx: &mut TestAppContext) {
    use gpui::SharedString;
    use std::{cell::RefCell, collections::BTreeSet, sync::Arc};
    let mut editor = Editor::new(cx, lines(&["a", "test t"]), &[]);
    let busy = Rc::new(Cell::new(false));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let (state, log) = (busy.clone(), asked.clone());
    editor.harness.update(|widget, _, cx| {
        let generation = widget.generation();
        assert_eq!(
            widget.set_run_marks(generation, Arc::new(BTreeSet::from([1])), cx),
            Ok(true)
        );
        widget.set_run_mark_tooltip(Rc::new(move |row, _| {
            log.borrow_mut().push(row);
            Some(SharedString::from(if state.get() {
                "실행 · 쓸 수 없음(다른 실행이 진행 중임)"
            } else {
                "실행"
            }))
        }));
    });
    editor.settle();
    let shown = frame(&mut editor);
    let gutter = shown.gutter.unwrap();
    let row = shown.rows.iter().find(|r| r.row == 1).unwrap().bounds;
    let marker = point(
        gutter.left() + px(PADDING / 2.),
        row.top() + row.size.height / 2.,
    );
    let hovered = |editor: &mut Editor| editor.harness.read(|widget, _| widget.hovered_run_mark());
    let refresh = |editor: &mut Editor| {
        editor
            .harness
            .update(|widget, _, cx| widget.refresh_run_mark_tooltip(cx));
        editor.settle();
    };
    // No marker under the pointer: a refresh asks nothing.
    refresh(&mut editor);
    assert!(asked.borrow().is_empty());
    editor
        .harness
        .cx
        .simulate_mouse_move(marker, None::<MouseButton>, Modifiers::none());
    editor.settle();
    assert_eq!(hovered(&mut editor), Some((1, SharedString::from("실행"))));
    busy.set(true);
    refresh(&mut editor);
    assert_eq!(
        hovered(&mut editor),
        Some((
            1,
            SharedString::from("실행 · 쓸 수 없음(다른 실행이 진행 중임)")
        ))
    );
    busy.set(false);
    refresh(&mut editor);
    assert_eq!(hovered(&mut editor), Some((1, SharedString::from("실행"))));
    assert_eq!(*asked.borrow(), [1, 1, 1]);
}

#[gpui::test]
fn strip_paints_only_neighbors_and_keeps_an_isolated_measurement(cx: &mut TestAppContext) {
    use gpui::{AppContext, Context, Entity, IntoElement, Render};
    use hbs_ui::{
        UiAppearance,
        debug_display::{StripChart, StripSample::*, StripSeries, StripStroke},
    };
    struct Chart {
        look: Entity<UiAppearance>,
        trace: StripChart,
    }
    impl Render for Chart {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.trace.element(self.look.read(cx).snapshot())
        }
    }
    let series =
        StripSeries::new([Level(-f64::MAX), Level(f64::MAX), Gap, Level(0.), Gap].into()).unwrap();
    let trace = StripChart::new(series);
    let mut h = crate::support::Harness::new(cx, &[], |look, _, cx| {
        cx.new(|_| Chart {
            look,
            trace: trace.clone(),
        })
    });
    h.draw();
    let shown = trace.frame().unwrap();
    assert!(shown.bounds.size.width > px(0.) && shown.bounds.size.height > px(0.));
    assert_eq!(shown.token, Token::IconAccent);
    assert_eq!(
        &*shown.strokes,
        &[
            StripStroke {
                from: point(0., 1.),
                to: point(0.25, 0.)
            },
            StripStroke {
                from: point(0.75, 0.5),
                to: point(0.75, 0.5)
            },
        ]
    );
    for (samples, expected) in [
        (vec![Gap, Gap], vec![]),
        (
            vec![Level(7.)],
            vec![StripStroke {
                from: point(0.5, 0.5),
                to: point(0.5, 0.5),
            }],
        ),
    ] {
        let trace = StripChart::new(StripSeries::new(samples.into()).unwrap());
        h.update(|chart, _, cx| {
            chart.trace = trace.clone();
            cx.notify();
        });
        h.draw();
        assert_eq!(&*trace.frame().unwrap().strokes, &expected);
    }
}

/// FR-UXA-34: catches the kit's own words in the notices a reader gets. A request made for a
/// text that changed meanwhile and an edit the document did not take say so in plain words
/// (before FX-UI1b: `지난 글에 대해 만든 요청입니다`, `글의 주인이 편집을 거부했습니다`).
#[test]
fn the_stale_and_refused_edits_are_said_in_plain_words() {
    use hbs_ui::UiLanguage::{English, Korean};
    use hbs_ui::editor::EditorError;
    assert_eq!(
        EditorError::Stale.message_in(Korean),
        "글이 그사이 바뀌어 아무것도 바꾸지 않음"
    );
    assert_eq!(
        EditorError::Stale.message_in(English),
        "The text changed before this was done; nothing changed"
    );
    assert_eq!(
        EditorError::Refused.message_in(Korean),
        "문서가 이 편집을 받지 않음"
    );
    assert_eq!(
        EditorError::Refused.message_in(English),
        "The document did not take the edit"
    );
}

/// Package UXR-NAV (`ux.md` 4.6 「들여쓰기 안내선」): a guide 1 DIP wide at each multiple of the
/// indent width below a row's indent, a blank row joining the guides around it, the caret's
/// block in `editor.indent_guide_active` and the other guides in `editor.indent_guide`, each at
/// the x of its column; a press where a guide is drawn still places the caret by the glyphs.
/// Catches a guide at the row's own indent, a blank row breaking the block, the outer guide made
/// active, a guide that moves the text or takes a press.
#[gpui::test]
fn indent_guides_follow_the_indent_and_the_caret_block(cx: &mut TestAppContext) {
    let text = PlainText::new(
        false,
        &[
            ("test A", "\n"),
            ("    x", "\n"),
            ("        y", "\n"),
            ("", "\n"),
            ("        z", "\n"),
            ("    w", "\n"),
            ("b", ""),
        ],
    );
    let mut editor = Editor::new(cx, text, &[]);
    // The caret on `y` (row 2, indent 8, width 4): the block of the guide at column 4.
    let at = editor
        .harness
        .read(|widget, _| widget.source().line(2).unwrap().start + 8);
    editor.select(Selection {
        anchor: at,
        head: at,
    });
    editor.harness.draw();
    let shown = frame(&mut editor);
    let guides: Vec<(usize, usize, bool)> = shown
        .guides
        .iter()
        .map(|guide| (guide.row, guide.column, guide.active))
        .collect();
    assert_eq!(
        guides,
        [
            (1, 0, false),
            (2, 0, false),
            (2, 4, true),
            (3, 0, false),
            (3, 4, true),
            (4, 0, false),
            (4, 4, true),
            (5, 0, false),
        ]
    );
    let text = shown.text.unwrap();
    let left = text.left() - shown.scroll.x;
    // The default appearance is One Dark.
    let (dark, light) = (
        hbs_ui::theme::Theme::Dark.color(Token::EditorIndentGuideActive),
        hbs_ui::theme::Theme::Dark.color(Token::EditorIndentGuide),
    );
    for guide in &shown.guides {
        assert_eq!(guide.bounds.size.width, px(1.));
        assert_eq!(guide.bounds.size.height, px(ROW));
        let x = left + px(ADVANCE * guide.column as f32);
        assert!(
            (f32::from(guide.bounds.left()) - f32::from(x)).abs() < 0.01,
            "{guide:?}"
        );
        let color = if guide.active { dark } else { light };
        let painted_here = editor
            .harness
            .cx
            .update(|window, _| painted(window, guide.bounds, color));
        assert!(painted_here, "{guide:?}");
    }
    // A press on the guide of row 4 at column 4 puts the caret between the glyphs there.
    let guide = shown
        .guides
        .iter()
        .find(|guide| guide.row == 4 && guide.column == 4)
        .unwrap();
    editor
        .harness
        .cx
        .simulate_click(guide.bounds.center(), Modifiers::none());
    editor.harness.draw();
    assert_eq!(head_row(&mut editor), 4);
    // The caret on `b` (indent 0): no guide is active.
    let end = editor.harness.read(|widget, _| widget.source().len());
    editor.select(Selection {
        anchor: end,
        head: end,
    });
    editor.harness.draw();
    assert!(frame(&mut editor).guides.iter().all(|guide| !guide.active));
}
