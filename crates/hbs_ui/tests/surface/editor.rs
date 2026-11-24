//! The working functions and value types of `hbs_ui::editor` (row 1a of the contract package),
//! and the probe of plan 5, statement 4: a capture-phase key listener on an element around a
//! `TextInput` sees `enter` before the field does.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::Harness;
use gpui::{
    Context, Entity, FocusHandle, Focusable, InteractiveElement, KeyDownEvent, Render, Window, div,
    prelude::*,
};
use hbs_ui::{
    InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance,
    editor::{
        DocumentEditor, EDITOR_CONTEXT, EDITOR_GUTTER_MIN_DIGITS, EDITOR_HSCROLL_MARGIN_COLUMNS,
        EDITOR_INDENT_MAX, EDITOR_SCROLL_MARGIN_ROWS, EDITOR_TAB_COLUMNS, EditorError, EditorFrame,
        EditorOptions, EditorSource, FIND_MATCHES_MAX, FindStatus, LineBreak, Selection,
        find_count_text,
    },
    fixtures::text::{PlainText, RecordingHost},
};
use std::{cell::RefCell, rc::Rc};

#[test]
fn constants_have_the_values_of_the_plan() {
    assert_eq!(EDITOR_CONTEXT, "HbsEditor");
    assert_eq!(EDITOR_GUTTER_MIN_DIGITS, 4);
    assert_eq!(EDITOR_SCROLL_MARGIN_ROWS, 3);
    assert_eq!(EDITOR_HSCROLL_MARGIN_COLUMNS, 5);
    assert_eq!(EDITOR_TAB_COLUMNS, 4);
    assert_eq!(EDITOR_INDENT_MAX, 8);
    assert_eq!(FIND_MATCHES_MAX, 10_000);
}

#[test]
fn selection_range_is_ordered_whichever_end_the_caret_is_at() {
    let caret = Selection::caret(4);
    assert_eq!(caret, Selection { anchor: 4, head: 4 });
    assert!(caret.is_empty());
    assert_eq!(caret.range(), 4..4);
    let forward = Selection { anchor: 1, head: 3 };
    let backward = Selection { anchor: 3, head: 1 };
    assert!(!forward.is_empty() && !backward.is_empty());
    assert_eq!(forward.range(), 1..3);
    assert_eq!(backward.range(), 1..3);
}

#[test]
fn options_accept_the_indent_widths_and_prefixes_the_rules_allow() {
    for width in 1..=EDITOR_INDENT_MAX {
        let options = EditorOptions::new(width, Some("#".into()), LineBreak::CrLf).unwrap();
        assert_eq!(options.indent_width(), width);
        assert_eq!(options.comment_prefix(), Some("#"));
        assert_eq!(options.line_break(), LineBreak::CrLf);
    }
    let options = EditorOptions::new(4, None, LineBreak::Lf).unwrap();
    assert_eq!(options.comment_prefix(), None);
    assert_eq!(options.line_break(), LineBreak::Lf);
    assert_eq!(
        EditorOptions::new(2, Some("//".into()), LineBreak::Lf)
            .unwrap()
            .comment_prefix(),
        Some("//")
    );
}

#[test]
fn options_refuse_a_width_outside_the_limit_and_a_prefix_that_cannot_be_found() {
    for width in [0, EDITOR_INDENT_MAX + 1, u8::MAX] {
        assert_eq!(
            EditorOptions::new(width, None, LineBreak::Lf),
            Err(EditorError::Options),
            "width {width}"
        );
    }
    for prefix in [
        "",
        " #",
        "# ",
        "#\t",
        "a b",
        "#\n",
        "\r#",
        "\u{3000}#",
        "#\u{0}",
    ] {
        assert_eq!(
            EditorOptions::new(4, Some(prefix.into()), LineBreak::Lf),
            Err(EditorError::Options),
            "prefix {prefix:?}"
        );
    }
}

#[test]
fn every_error_has_its_own_text() {
    let errors = [
        EditorError::Input(InputError::InvalidRange),
        EditorError::Input(InputError::Multiline),
        EditorError::Overlap,
        EditorError::Stale,
        EditorError::Options,
        EditorError::NoCommentPrefix,
        EditorError::Refused,
        EditorError::SourceChanged,
        EditorError::TooManyMatches,
        EditorError::ClipboardNul,
        EditorError::InvalidMatch { index: 7 },
        EditorError::PositionOutOfRange,
    ];
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let texts: Vec<String> = errors.iter().map(|error| error.message_in(lang)).collect();
        for (error, text) in errors.iter().zip(&texts) {
            assert!(!text.is_empty(), "{error:?}");
            assert_eq!(
                texts.iter().filter(|other| *other == text).count(),
                1,
                "{text}"
            );
        }
        assert_eq!(texts[0], InputError::InvalidRange.message_in(lang));
        assert_eq!(texts[1], InputError::Multiline.message_in(lang));
        assert!(texts[8].contains("10000"), "{}", texts[8]);
        assert!(texts[10].contains('7'), "{}", texts[10]);
    }
}

#[test]
fn count_text_shows_the_active_match_from_one_and_marks_a_lower_bound() {
    use hbs_ui::UiLanguage::{English, Korean};
    assert_eq!(find_count_text(English, 0, 1, true), "1/1");
    assert_eq!(find_count_text(Korean, 4, 7, true), "5/7");
    assert_eq!(
        find_count_text(English, 0, 10_000, false),
        "1/10000 or more"
    );
    assert_eq!(find_count_text(Korean, 0, 10_000, false), "1/10000 이상");
}

#[test]
fn an_empty_frame_and_a_hidden_bar_are_the_defaults() {
    assert_eq!(FindStatus::default(), FindStatus::Hidden);
    let frame = EditorFrame::default();
    assert_eq!(frame.find_status, FindStatus::Hidden);
    assert!(frame.bounds.is_none() && frame.text.is_none() && frame.caret.is_none());
    assert!(frame.rows.is_empty() && frame.matches.is_empty());
    assert_eq!((frame.total_rows, frame.constructed), (0, 0));
}

fn editor(
    cx: &mut gpui::TestAppContext,
    text: PlainText,
) -> (Harness<DocumentEditor>, Rc<PlainText>) {
    let host = Rc::new(RecordingHost::new(text));
    let source = host.source();
    let shown = source.clone();
    let harness = Harness::new(cx, &[], move |appearance, window, cx| {
        let options = EditorOptions::new(4, Some("#".into()), LineBreak::Lf).unwrap();
        cx.new(|cx| DocumentEditor::new(appearance, options, shown, host, 1, window, cx))
    });
    (harness, source)
}

#[gpui::test]
fn a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset(
    cx: &mut gpui::TestAppContext,
) {
    let (mut harness, source) = editor(cx, PlainText::new(false, &[("ab", "\n"), ("cd", "")]));
    let held = harness.read(|editor, _| editor.source());
    assert!(Rc::ptr_eq(&held, &(source.clone() as Rc<dyn EditorSource>)));
    // Built in the open window but never painted: no frame and no caret bounds yet.
    let (unpainted, unpainted_caret) = harness.update(|_, window, cx| {
        let host = Rc::new(RecordingHost::new(PlainText::new(
            false,
            &[("ab", "\n"), ("cd", "")],
        )));
        let source = host.source();
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let options = EditorOptions::new(4, Some("#".into()), LineBreak::Lf).unwrap();
        let other =
            cx.new(|cx| DocumentEditor::new(appearance, options, source, host, 2, window, cx));
        let other = other.read(cx);
        (other.frame().clone(), other.caret_bounds(0))
    });
    assert_eq!(unpainted, EditorFrame::default());
    assert_eq!(unpainted_caret, None);
    // `Harness::new` painted one frame: the record is that frame's, with the caret in it.
    harness.read(|editor, _| {
        assert_eq!(editor.generation(), 0);
        assert_eq!(editor.selection(), Selection::caret(0));
        assert_eq!(editor.composition(), None);
        let frame = editor.frame();
        assert!(frame.bounds.is_some() && frame.gutter.is_some());
        assert_eq!(frame.find_bar, None);
        assert_eq!(frame.find_status, FindStatus::Hidden);
        assert_eq!(frame.total_rows, 2);
        let rows: Vec<usize> = frame.rows.iter().map(|row| row.row).collect();
        assert_eq!(rows, [0, 1]);
        assert!(!frame.focused);
        assert!(frame.composition.is_empty() && frame.matches.is_empty());
        let text = frame.text.unwrap();
        let caret = editor.caret_bounds(0).unwrap();
        assert!(caret.left() >= text.left() && caret.right() <= text.right());
        assert!(caret.top() >= text.top() && caret.bottom() <= text.bottom());
    });
}

#[gpui::test]
fn a_new_editor_puts_the_caret_after_a_byte_order_mark(cx: &mut gpui::TestAppContext) {
    let (mut harness, _) = editor(cx, PlainText::new(true, &[("ab", "")]));
    assert_eq!(
        harness.read(|editor, _| editor.selection()),
        Selection::caret(3)
    );
}

#[gpui::test]
fn a_new_editor_over_an_empty_text_puts_the_caret_at_zero(cx: &mut gpui::TestAppContext) {
    let (mut harness, _) = editor(cx, PlainText::new(false, &[]));
    assert_eq!(
        harness.read(|editor, _| editor.selection()),
        Selection::caret(0)
    );
}

#[gpui::test]
fn the_editor_and_its_two_find_fields_have_their_own_focus(cx: &mut gpui::TestAppContext) {
    let (mut harness, _) = editor(cx, PlainText::new(false, &[("ab", "")]));
    let (text, fields): (FocusHandle, Vec<Entity<TextInput>>) =
        harness.read(|editor, cx| (editor.focus_handle(cx), editor.find_inputs().to_vec()));
    let [query, replacement] = [fields[0].clone(), fields[1].clone()];
    assert_ne!(query.entity_id(), replacement.entity_id());
    let handles: Vec<FocusHandle> = harness.read(|_, cx| {
        vec![
            query.read(cx).focus_handle(cx),
            replacement.read(cx).focus_handle(cx),
        ]
    });
    assert!(handles.iter().all(|handle| handle != &text));
    assert_ne!(handles[0], handles[1]);
    harness.focus(&text);
    assert!(harness.is_focused(&text));
    harness.read(|_, cx| {
        assert_eq!(query.read(cx).value(), "");
        assert_eq!(replacement.read(cx).value(), "");
    });
}

/// A `TextInput` inside an element that listens to keys in the capture phase.
struct CaptureProbe {
    field: Entity<TextInput>,
    seen: Rc<RefCell<Vec<&'static str>>>,
    take_enter: bool,
}

impl Render for CaptureProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let seen = self.seen.clone();
        let take_enter = self.take_enter;
        div()
            .size_full()
            .capture_key_down(move |event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "enter" {
                    seen.borrow_mut().push("capture");
                    if take_enter {
                        cx.stop_propagation();
                    }
                }
            })
            .child(self.field.clone())
    }
}

fn capture_probe(
    cx: &mut gpui::TestAppContext,
    take_enter: bool,
) -> (Harness<CaptureProbe>, Rc<RefCell<Vec<&'static str>>>) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let mut harness = Harness::new(cx, &[], move |appearance, window, cx| {
        cx.new(|cx| {
            let field =
                cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 1, window, cx));
            let field_log = log.clone();
            cx.subscribe(&field, move |_, _, event: &TextInputEvent, _| {
                if let TextInputEvent::Confirmed(_) = event {
                    field_log.borrow_mut().push("field");
                }
            })
            .detach();
            CaptureProbe {
                field,
                seen: log,
                take_enter,
            }
        })
    });
    let focus = harness.read(|probe, cx| probe.field.read(cx).focus_handle(cx));
    harness.focus(&focus);
    (harness, seen)
}

#[gpui::test]
fn a_capture_listener_around_a_text_input_sees_enter_first(cx: &mut gpui::TestAppContext) {
    let (mut harness, seen) = capture_probe(cx, false);
    harness.key("enter");
    assert_eq!(*seen.borrow(), ["capture", "field"]);
}

#[gpui::test]
fn a_capture_listener_that_takes_enter_keeps_it_from_the_text_input(cx: &mut gpui::TestAppContext) {
    let (mut harness, seen) = capture_probe(cx, true);
    assert!(!harness.key("enter"));
    assert_eq!(*seen.borrow(), ["capture"]);
}
