//! Tests of the harness itself: each helper sends what it says, so a part test that fails
//! points at the part. The probe below records the input events that reach it.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `mod.rs` does; the probe part's key, pointer and wheel listeners use the
// element API of crates/gpui/src/elements/div.rs. See ../../NOTICE.md.

use super::*;
use gpui::{Focusable, MouseMoveEvent, div, point};
use hbs_ui::{InputTextStyle, TextInput, TextInputEvent};

#[derive(Clone, Debug, PartialEq)]
enum Seen {
    Key(String),
    Down {
        at: Point<Pixels>,
        count: usize,
        shift: bool,
    },
    Move {
        at: Point<Pixels>,
        pressed: Option<MouseButton>,
    },
    Up {
        at: Point<Pixels>,
        count: usize,
    },
    Wheel(Point<Pixels>),
}

/// A focusable part that records keys and pointer events and takes only `enter`.
struct Probe {
    focus: FocusHandle,
    seen: Rc<RefCell<Vec<Seen>>>,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [keys, downs, moves, ups, wheels] = std::array::from_fn(|_| self.seen.clone());
        div()
            .id("probe")
            .debug_selector(|| "probe".into())
            .track_focus(&self.focus)
            .size_full()
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                keys.borrow_mut()
                    .push(Seen::Key(event.keystroke.key.clone()));
                if event.keystroke.key == "enter" {
                    cx.stop_propagation();
                }
            })
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, _| {
                downs.borrow_mut().push(Seen::Down {
                    at: event.position,
                    count: event.click_count,
                    shift: event.modifiers.shift,
                })
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| {
                moves.borrow_mut().push(Seen::Move {
                    at: event.position,
                    pressed: event.pressed_button,
                })
            })
            .on_mouse_up(MouseButton::Left, move |event: &MouseUpEvent, _, _| {
                ups.borrow_mut().push(Seen::Up {
                    at: event.position,
                    count: event.click_count,
                })
            })
            .on_scroll(move |event: &ScrollEvent, _, _| {
                if let ScrollDelta::Pixels(delta) = event.delta {
                    wheels.borrow_mut().push(Seen::Wheel(delta));
                }
            })
    }
}

fn probe(
    cx: &mut TestAppContext,
    outer_keys: &[&'static str],
) -> (Harness<Probe>, Rc<RefCell<Vec<Seen>>>) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let harness = Harness::new(cx, outer_keys, move |_, _, cx| {
        cx.new(|cx| Probe {
            focus: cx.focus_handle(),
            seen: log,
        })
    });
    (harness, seen)
}

fn input(cx: &mut TestAppContext) -> Harness<TextInput> {
    Harness::new(cx, &[], |appearance, window, cx| {
        cx.new(|cx| TextInput::new(appearance, InputTextStyle::Ui, 0, window, cx))
    })
}

#[gpui::test]
fn keys_reach_the_focused_part_first_and_an_outer_binding_otherwise(cx: &mut TestAppContext) {
    let (mut h, seen) = probe(cx, &["f2"]);
    let focus = h.read(|probe, _| probe.focus.clone());
    assert!(!h.is_focused(&focus));
    h.focus(&focus);
    assert!(h.is_focused(&focus));
    // The probe takes `enter`; nobody takes `f3`; the outer binding takes `f2`, and a key
    // an action took never reaches the key listeners.
    assert!(!h.key("enter"));
    assert!(h.key("f3"));
    assert!(!h.key("f2"));
    assert_eq!(h.outer_actions(), 1);
    h.keys("f2 f3 f2");
    assert_eq!(h.outer_actions(), 3);
    assert_eq!(
        seen.take(),
        ["enter", "f3", "f3"].map(|key| Seen::Key(key.into()))
    );
    // Focus outside the part: the root still lies in the outer context.
    let root = h.root_focus();
    h.focus(&root);
    assert!(!h.is_focused(&focus));
    assert!(!h.key("f2"));
    assert_eq!(h.outer_actions(), 4);
    assert!(seen.take().is_empty());
}

#[gpui::test]
fn the_input_handler_helpers_compose_commit_and_end_like_an_input_method(cx: &mut TestAppContext) {
    let mut h = input(cx);
    let part = h.part.clone();
    let events = h.record::<TextInput, TextInputEvent>(&part);
    let focus = h.read(|input, cx| input.focus_handle(cx));
    h.focus(&focus);
    for step in ["ㅎ", "하", "한"] {
        h.mark(&part, None, step, Some(1..1));
        assert_eq!(
            h.read(|input, _| input.composition().map(str::to_owned)),
            Some(step.into())
        );
    }
    assert!(events.take().is_empty());
    h.commit(&part, None, "한");
    h.mark(&part, None, "ㄱ", Some(1..1));
    h.unmark(&part);
    h.draw();
    assert_eq!(
        h.read(|input, _| (input.value().to_owned(), input.composition().is_none())),
        ("한ㄱ".into(), true)
    );
    // A printable key nobody takes reaches the input handler as text through `keys`, and
    // not through `key`, which sends the key-down event alone.
    h.key("a");
    assert_eq!(h.read(|input, _| input.value().to_owned()), "한ㄱ");
    h.keys("a");
    assert_eq!(h.read(|input, _| input.value().to_owned()), "한ㄱa");
    assert_eq!(
        events.take(),
        ["한", "한ㄱ", "한ㄱa"].map(|value| TextInputEvent::Changed(value.into()))
    );
    // `update` reaches the part's own methods.
    h.update(|input, window, cx| input.set_value("값", window, cx))
        .unwrap();
    assert_eq!(events.take(), [TextInputEvent::Changed("값".into())]);
}

#[gpui::test]
fn the_pointer_helpers_send_the_platform_events_in_order(cx: &mut TestAppContext) {
    let (mut h, seen) = probe(cx, &[]);
    let area = h.bounds("probe").unwrap();
    let a = area.center();
    let b = point(a.x + px(40.), a.y + px(20.));
    h.click(a, Modifiers::shift());
    assert_eq!(
        seen.take(),
        [
            Seen::Down {
                at: a,
                count: 1,
                shift: true
            },
            Seen::Up { at: a, count: 1 },
        ]
    );
    h.double_click(a);
    assert_eq!(
        seen.take(),
        [
            Seen::Down {
                at: a,
                count: 1,
                shift: false
            },
            Seen::Up { at: a, count: 1 },
            Seen::Down {
                at: a,
                count: 2,
                shift: false
            },
            Seen::Up { at: a, count: 2 },
        ]
    );
    h.drag(a, b);
    assert_eq!(
        seen.take(),
        [
            Seen::Down {
                at: a,
                count: 1,
                shift: false
            },
            Seen::Move {
                at: b,
                pressed: Some(MouseButton::Left)
            },
            Seen::Up { at: b, count: 1 },
        ]
    );
    h.wheel(a, point(px(0.), px(-30.)));
    assert_eq!(seen.take(), [Seen::Wheel(point(px(0.), px(-30.)))]);
}

#[gpui::test]
fn window_size_fonts_theme_activation_and_clipboard_change_as_asked(cx: &mut TestAppContext) {
    let (mut h, _) = probe(cx, &[]);
    assert_eq!(h.bounds("probe").unwrap().size, WINDOW);
    h.resize(size(px(400.), px(300.)));
    assert_eq!(h.bounds("probe").unwrap().size, size(px(400.), px(300.)));
    h.fonts(24, 12);
    let style = h.style();
    assert_eq!(
        (
            style.metrics.rem_pixels(1.),
            style.metrics.content_font_size()
        ),
        (24., 12.)
    );
    h.mode(ThemeMode::Dark);
    assert_eq!(h.style().theme.name(), "One Dark");
    h.mode(ThemeMode::Light);
    assert_eq!(h.style().theme.name(), "One Light");
    assert!(h.is_active());
    h.deactivate();
    assert!(!h.is_active());
    h.activate();
    assert!(h.is_active());
    assert_eq!(h.clipboard(), None);
    h.set_clipboard("한글\r\n둘째 줄");
    assert_eq!(h.clipboard().as_deref(), Some("한글\r\n둘째 줄"));
}

#[test]
fn a_spec_table_is_read_with_escaped_bars_and_its_delimiter_left_out() {
    let document = "# 문서\n\n### 1.1 표\n\n앞 글.\n\n| 키 | 동작 |\n|---|:-:|\n| `ctrl-y`, `ctrl-shift-z` | `a \\|\\| b` |\n|`f1`|열기|\n\n뒤 글.\n\n| 다른 | 표 |\n|---|---|\n";
    assert_eq!(
        spec_table(document, "### 1.1 표"),
        Ok(SpecTable {
            header: vec!["키".into(), "동작".into()],
            rows: vec![
                vec!["`ctrl-y`, `ctrl-shift-z`".into(), "`a || b`".into()],
                vec!["`f1`".into(), "열기".into()],
            ],
        })
    );
    assert_eq!(
        code_spans("`ctrl-y`, `ctrl-shift-z`"),
        ["ctrl-y", "ctrl-shift-z"]
    );
    assert_eq!(code_spans("`a || b`"), ["a || b"]);
    assert_eq!(code_spans("없음"), Vec::<&str>::new());
    assert_eq!(code_spans("`닫힘` `열림"), ["닫힘"]);
}

#[test]
fn a_missing_heading_table_delimiter_or_cell_is_an_error() {
    assert!(spec_table("### 2 표\n| a |\n|---|\n", "### 2").is_err());
    assert!(spec_table("### 2\n\n글뿐.\n\n### 3\n| a |\n|---|\n", "### 2").is_err());
    assert!(spec_table("### 2\n| a | b |\n| c | d |\n", "### 2").is_err());
    assert!(spec_table("### 2\n| a | b |\n|---|---|\n| c |\n", "### 2").is_err());
}

#[test]
fn the_key_tables_the_evidence_tests_read_have_the_expected_columns() {
    let reference = include_str!("../../../../docs/spec/zed-reference.md");
    for heading in [
        "### 8.12 Windows 기본 키",
        "### 9.9 Windows 기본 키",
        "### 10.7 Windows 기본 키",
    ] {
        let table = spec_table(reference, heading).unwrap();
        assert_eq!(
            table.header,
            ["묶음(절)", "동작", "키", "문맥", "줄"],
            "{heading}"
        );
        assert!(!table.rows.is_empty(), "{heading}");
    }
    let ux = include_str!("../../../../docs/spec/ux.md");
    let table = spec_table(ux, "### 7.1 키 [요구]").unwrap();
    assert_eq!(table.header, ["키", "동작", "근거"]);
    assert!(table.rows.iter().any(|row| row[0] == "Ctrl-Shift-P / F1"));
}
