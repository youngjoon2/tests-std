//! The one input core and the composition cases of decision A2 (plan 1.3, IME group and the
//! table test): `utf16_reject_cases()` against `TextInput` and the editor, the handover of a
//! composition between the editor and a find field, candidate bounds, keys and paste during a
//! composition.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, lines};
use crate::support::Harness;
use gpui::{
    ClipboardItem, EntityInputHandler, Focusable, Modifiers, TestAppContext, point, prelude::*, px,
};
use hbs_ui::{
    InputError, InputTextStyle, TextInput, TextInputEvent,
    editor::{
        DocumentEditor, EditKind, EditRequest, EditorAction, EditorError, EditorEvent,
        EditorOptions, LineBreak, Selection,
    },
    fixtures::{
        cases::utf16_reject_cases,
        text::{HostCall, PlainText, RecordingHost},
    },
};
use std::{ops::Range, rc::Rc};

/// The four handler calls that take a UTF-16 range, each with `range`.
fn reject_calls<T: EntityInputHandler>(
    harness: &mut Harness<impl Render + 'static>,
    target: &gpui::Entity<T>,
    range: Range<usize>,
) {
    harness.commit(target, Some(range.clone()), "x");
    harness.mark(target, Some(range.clone()), "x", None);
    harness.cx.update(|window, cx| {
        target.update(cx, |target, cx| {
            target.set_selected_text_range(range.clone(), window, cx);
            let mut adjusted = None;
            assert_eq!(
                target.text_for_range(range.clone(), &mut adjusted, window, cx),
                None
            );
        })
    });
}

#[test]
fn the_text_input_and_the_editor_reject_the_same_ranges_with_the_same_error() {
    for case in utf16_reject_cases() {
        // The single-line input.
        let mut harness = Harness::new(
            &mut TestAppContext::single(),
            &[],
            |appearance, window, cx| {
                cx.new(|cx| TextInput::new(appearance, InputTextStyle::Content, 1, window, cx))
            },
        );
        let input = harness.part.clone();
        harness
            .update(|input, window, cx| input.set_value(case.text, window, cx))
            .unwrap();
        harness.update(|input, window, cx| input.set_selected_text_range(0..0, window, cx));
        let events = harness.record::<TextInput, TextInputEvent>(&input);
        reject_calls(&mut harness, &input, case.range.clone());
        let input_errors: Vec<InputError> = events
            .take()
            .into_iter()
            .filter_map(|event| match event {
                TextInputEvent::Rejected(error) => Some(error),
                _ => None,
            })
            .collect();
        assert_eq!(
            input_errors,
            vec![case.error; 4],
            "TextInput, {}",
            case.name
        );
        harness.read(|input, _| {
            assert_eq!(input.value(), case.text, "{}", case.name);
            assert_eq!(input.selection_utf16(), 0..0, "{}", case.name);
            assert_eq!(input.composition(), None, "{}", case.name);
        });
        // The editor, over one line with the same text, caret at 0.
        let mut editor = Editor::new(&mut TestAppContext::single(), lines(&[case.text]), &[]);
        let events = editor.events();
        let part = editor.harness.part.clone();
        reject_calls(&mut editor.harness, &part, case.range.clone());
        let editor_errors: Vec<EditorError> = events
            .take()
            .into_iter()
            .filter_map(|event| match event {
                EditorEvent::Rejected(error) => Some(error),
                _ => None,
            })
            .collect();
        assert_eq!(
            editor_errors,
            vec![EditorError::Input(case.error); 4],
            "editor, {}",
            case.name
        );
        assert_eq!(editor.selection(), Selection::caret(0), "{}", case.name);
        assert_eq!(editor.bytes(), case.text, "{}", case.name);
        assert!(editor.host.requests().is_empty(), "{}", case.name);
        assert_eq!(
            editor
                .harness
                .read(|widget, _| widget.composition().map(str::to_owned)),
            None
        );
    }
}

#[gpui::test]
fn ranges_count_from_the_start_of_the_caret_row(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["가나다", "😀ab"]), &[]);
    editor.select(Selection::caret(15));
    let part = editor.harness.part.clone();
    let (selected, length, text) = editor.harness.cx.update(|window, cx| {
        part.update(cx, |widget, cx| {
            let mut adjusted = None;
            (
                widget.selected_text_range(false, window, cx).unwrap(),
                widget.text_length_utf16(window, cx),
                widget.text_for_range(0..3, &mut adjusted, window, cx),
            )
        })
    });
    // Row 1 starts at 10: the astral character is two units, the caret after "a" is 3.
    assert_eq!(selected.range, 3..3);
    assert_eq!(length, Some(4));
    assert_eq!(text.as_deref(), Some("😀a"));
    editor.harness.commit(&part, Some(4..4), "Z");
    editor.settle();
    assert_eq!(editor.bytes(), "가나다\n😀abZ");
}

#[gpui::test]
fn candidate_bounds_are_none_before_the_first_paint_and_inside_the_viewport_after(
    cx: &mut TestAppContext,
) {
    let contents: Vec<String> = (0..300).map(|n| format!("행 {n}")).collect();
    let pairs: Vec<&str> = contents.iter().map(String::as_str).collect();
    let mut editor = Editor::new(cx, lines(&pairs), &[]);
    // An editor that was never painted has no bounds yet.
    let unpainted = editor.harness.update(|_, window, cx| {
        let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
        let host = Rc::new(RecordingHost::new(lines(&["ab"])));
        let source = host.source();
        let options = EditorOptions::new(4, None, LineBreak::Lf).unwrap();
        let other =
            cx.new(|cx| DocumentEditor::new(appearance, options, source, host, 2, window, cx));
        other.update(cx, |other, cx| {
            other.bounds_for_range(0..0, Default::default(), window, cx)
        })
    });
    assert_eq!(unpainted, None);
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "한", Some(1..1));
    editor.harness.draw();
    let text = editor
        .harness
        .read(|widget, _| widget.frame().text.unwrap());
    let bounds = editor.harness.cx.update(|window, cx| {
        part.update(cx, |widget, cx| {
            widget.bounds_for_range(0..1, Default::default(), window, cx)
        })
    });
    let bounds = bounds.expect("bounds after the paint");
    assert!(bounds.left() >= text.left() && bounds.right() <= text.right());
    assert!(bounds.top() >= text.top() && bounds.bottom() <= text.bottom());
    // Scrolled far away, the bounds stay inside the viewport.
    editor
        .harness
        .wheel(point(px(300.), px(300.)), point(px(0.), px(-3_000.)));
    let bounds = editor.harness.cx.update(|window, cx| {
        part.update(cx, |widget, cx| {
            widget.bounds_for_range(0..1, Default::default(), window, cx)
        })
    });
    let bounds = bounds.expect("bounds after the paint");
    assert!(bounds.top() >= text.top() && bounds.bottom() <= text.bottom());
}

#[gpui::test]
fn keys_during_a_composition_reach_neither_the_widget_nor_the_application(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &["f5", "ctrl-s"]);
    editor.select(Selection::caret(1));
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "ㅎ", Some(1..1));
    editor.harness.draw();
    for key in [
        "backspace",
        "ctrl-z",
        "enter",
        "left",
        "f5",
        "ctrl-s",
        "ctrl-v",
    ] {
        editor.harness.key(key);
    }
    editor.settle();
    assert_eq!(editor.harness.outer_actions(), 0);
    assert!(editor.host.requests().is_empty());
    assert_eq!(
        editor
            .harness
            .read(|widget, _| widget.composition().map(str::to_owned)),
        Some("ㅎ".to_owned())
    );
    // A paste through the input handler during a composition is refused.
    let events = editor.events();
    editor.harness.cx.update(|window, cx| {
        part.update(cx, |widget, cx| {
            widget.paste(ClipboardItem::new_string("x".to_owned()), window, cx)
        })
    });
    assert_eq!(
        events.take(),
        [EditorEvent::Rejected(EditorError::Input(
            InputError::Composing
        ))]
    );
    // `tab` commits and stays in the editor; the next `tab` indents.
    let focus = editor.text_focus();
    editor.harness.key("tab");
    editor.settle();
    assert!(editor.harness.is_focused(&focus));
    assert_eq!(editor.bytes(), "aㅎb");
    editor.harness.key("tab");
    editor.settle();
    assert_eq!(editor.bytes(), "aㅎ  b");
}

#[gpui::test]
fn a_composition_is_handed_over_between_the_editor_and_the_query_field(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab cd"]), &[]);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
        .unwrap();
    let focus = editor.text_focus();
    editor.harness.focus(&focus);
    editor.select(Selection::caret(2));
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "한", Some(1..1));
    editor.harness.draw();
    // A click into the query field commits the editor's composition first.
    let query = editor
        .harness
        .read(|widget, _| widget.find_inputs()[0].clone());
    let field = editor
        .harness
        .read(|_, cx| query.read(cx).frame().viewport.unwrap());
    editor.harness.click(field.center(), Modifiers::none());
    editor.settle();
    let query_focus = editor.harness.read(|_, cx| query.read(cx).focus_handle(cx));
    assert!(editor.harness.is_focused(&query_focus));
    assert_eq!(editor.bytes(), "ab한 cd");
    assert_eq!(
        editor.host.requests(),
        [HostCall::Edit {
            request: EditRequest {
                edits: vec![hbs_ui::editor::TextEdit {
                    range: 2..2,
                    text: "한".into(),
                }],
                kind: EditKind::Composition,
                continues: false,
                selection_after: Selection::caret(5),
                line_move: None,
            },
            applied: true,
        }]
    );
    // A composition in the query is committed in the query before a click into the text.
    editor.harness.mark(&query, None, "글", Some(1..1));
    editor.harness.draw();
    let caret = editor.point_of(0);
    editor.harness.click(caret, Modifiers::none());
    editor.settle();
    assert!(editor.harness.is_focused(&focus));
    assert_eq!(editor.selection(), Selection::caret(0));
    let value = editor
        .harness
        .read(|_, cx| query.read(cx).value().to_owned());
    assert!(value.ends_with('글'), "{value:?}");
    assert_eq!(
        editor.host.requests().len(),
        1,
        "the query's commit is not an edit"
    );
}

#[gpui::test]
fn the_handler_selection_moves_the_caret_inside_its_row(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, PlainText::new(false, &[("ab", "\n"), ("cd", "")]), &[]);
    editor.select(Selection::caret(4));
    let part = editor.harness.part.clone();
    editor.harness.cx.update(|window, cx| {
        part.update(cx, |widget, cx| {
            widget.set_selected_text_range(0..2, window, cx)
        })
    });
    assert_eq!(editor.selection(), Selection { anchor: 3, head: 5 });
}

/// Package S2-G1b widened the events of the commit: a committed `한` is one scalar of the
/// completion trigger set, so the commit also asks for completions, after its selection event
/// (`hbs_ui.md` 28.6, S2-CG decision 12).
#[gpui::test]
fn composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one(
    cx: &mut TestAppContext,
) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    editor.select(Selection::caret(1));
    let events = editor.events();
    let part = editor.harness.part.clone();
    for step in ["ㅎ", "하", "한"] {
        editor.harness.mark(&part, None, step, Some(1..1));
        editor.harness.draw();
    }
    assert!(events.take().is_empty(), "no event while composing");
    assert!(editor.host.requests().is_empty());
    assert_eq!(editor.selection(), Selection::caret(1));
    editor.harness.commit(&part, None, "한");
    editor.settle();
    assert_eq!(editor.host.requests().len(), 1);
    let generation = editor.harness.read(|widget, _| widget.generation());
    assert_eq!(
        events.take(),
        [
            EditorEvent::SelectionChanged(Selection::caret(4)),
            EditorEvent::CompletionRequested {
                generation,
                offset: 4,
                typed: true,
            },
        ]
    );
}
