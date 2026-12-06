// Headless GPUI fixture patterns from the existing T058 input tests; GPUI API
// source: https://github.com/zed-industries/zed at
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{window.rs,
// app/test_context.rs} (Apache-2.0). See ../NOTICE.md.
// Only TestPlatform events and the widget's own submitted geometry are read.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

use super::{TEXT_AREA_MAX_BYTES, TextArea, TextAreaEvent, TextAreaFrame};
use crate::{
    FocusRegion, InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_scope,
    install_text_input_keymap, metrics::FontSize, theme::ThemeMode,
};
use gpui::{
    Bounds, ClipboardItem, Context, Entity, EntityInputHandler, FocusHandle, Focusable, InputEvent,
    IntoElement, KeyBinding, KeyContext, KeyDownEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, Render,
    ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, Window, actions, div,
    point, prelude::*, px, size,
};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
    time::Instant,
};

actions!(t110_area_test, [OuterAction]);

struct Root {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    region: FocusRegion,
    areas: [Entity<TextArea>; 2],
    single: Entity<TextInput>,
    events: Rc<RefCell<Vec<(usize, TextAreaEvent)>>>,
    single_events: Rc<RefCell<Vec<TextInputEvent>>>,
    outer: Rc<Cell<usize>>,
    width: Pixels,
}

impl Root {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let areas = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextArea::new(
                    appearance.clone(),
                    if i == 0 {
                        InputTextStyle::Ui
                    } else {
                        InputTextStyle::Ui
                    },
                    (i * 2) as isize,
                    window,
                    cx,
                )
            })
        });
        let single =
            cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 1, window, cx));
        let events = Rc::new(RefCell::new(Vec::new()));
        for (i, area) in areas.iter().enumerate() {
            let events = events.clone();
            cx.subscribe(area, move |_, _, event: &TextAreaEvent, _| {
                events.borrow_mut().push((i, event.clone()));
            })
            .detach();
        }
        let single_events = Rc::new(RefCell::new(Vec::new()));
        let recorded = single_events.clone();
        cx.subscribe(&single, move |_, _, event: &TextInputEvent, _| {
            recorded.borrow_mut().push(event.clone());
        })
        .detach();
        window.focus(&areas[0].read(cx).focus_handle(cx), cx);
        Self {
            appearance,
            focus: cx.focus_handle(),
            region: FocusRegion::new(0, cx),
            areas,
            single,
            events,
            single_events,
            outer: Rc::new(Cell::new(0)),
            width: px(240.),
        }
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let outer = self.outer.clone();
        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.areas[0].clone())
            .child(self.single.clone())
            .child(self.areas[1].clone());
        let style = self.appearance.read(cx).snapshot();
        focus_scope("root", &self.focus, style)
            .size_full()
            .key_context("Shell")
            .on_action(move |_: &OuterAction, _, _| outer.set(outer.get() + 1))
            .child(self.region.element("region", style, content).w(self.width))
    }
}

struct Fixture {
    root: Entity<Root>,
    cx: VisualTestContext,
}

impl Fixture {
    fn new() -> Self {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            cx.bind_keys(
                [
                    "enter",
                    "shift-enter",
                    "escape",
                    "up",
                    "down",
                    "ctrl-home",
                    "ctrl-end",
                    "ctrl-shift-home",
                    "ctrl-shift-end",
                    "ctrl-enter",
                    "pageup",
                    "pagedown",
                    "ctrl-alt-right",
                    "ctrl-alt-left",
                    "ctrl-alt-m",
                    "g g",
                ]
                .map(|key| KeyBinding::new(key, OuterAction, Some("Shell"))),
            );
            install_text_input_keymap(cx).unwrap();
        });
        let window = app.open_window(size(px(500.), px(850.)), Root::new);
        let root = window.root(&mut app).unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut f = Self { root, cx };
        f.draw();
        f
    }
    fn area(&mut self, i: usize) -> Entity<TextArea> {
        self.cx.update(|_, cx| self.root.read(cx).areas[i].clone())
    }
    fn single(&mut self) -> Entity<TextInput> {
        self.cx.update(|_, cx| self.root.read(cx).single.clone())
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    fn set(&mut self, i: usize, text: &str) {
        let area = self.area(i);
        self.cx.update(|window, cx| {
            area.update(cx, |area, cx| area.set_value(text, window, cx).unwrap());
        });
        self.draw();
    }
    fn select(&mut self, i: usize, range: Range<usize>) {
        let area = self.area(i);
        self.cx.update(|window, cx| {
            area.update(cx, |area, cx| {
                area.set_selected_text_range(range, window, cx)
            });
        });
        self.draw();
    }
    fn mark(
        &mut self,
        i: usize,
        text: &str,
        range: Option<Range<usize>>,
        selected: Option<Range<usize>>,
    ) {
        let area = self.area(i);
        self.cx.update(|window, cx| {
            area.update(cx, |area, cx| {
                area.replace_and_mark_text_in_range(range, text, selected, window, cx)
            });
        });
    }
    fn replace(&mut self, i: usize, text: &str, range: Option<Range<usize>>) {
        let area = self.area(i);
        self.cx.update(|window, cx| {
            area.update(cx, |area, cx| {
                area.replace_text_in_range(range, text, window, cx)
            });
        });
    }
    fn state(&mut self, i: usize) -> (String, Option<String>, Range<usize>) {
        let area = self.area(i);
        self.cx.update(|_, cx| {
            let area = area.read(cx);
            (
                area.value().into(),
                area.composition().map(str::to_owned),
                area.selection_utf16(),
            )
        })
    }
    fn frame(&mut self, i: usize) -> TextAreaFrame {
        let area = self.area(i);
        self.cx.update(|_, cx| area.read(cx).frame().clone())
    }
    fn events(&mut self) -> Vec<(usize, TextAreaEvent)> {
        self.cx.run_until_parked();
        self.cx
            .update(|_, cx| std::mem::take(&mut *self.root.read(cx).events.borrow_mut()))
    }
    fn raw_key(&mut self, key: &'static str) -> bool {
        self.cx.update(|window, cx| {
            window
                .dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke::parse(key).unwrap(),
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                )
                .propagate
        })
    }
    fn key(&mut self, key: &'static str) {
        self.raw_key(key);
        self.draw();
    }
    fn mouse_down(&mut self, position: Point<Pixels>, shift: bool) {
        let mut modifiers = Modifiers::none();
        modifiers.shift = shift;
        self.cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers,
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
        });
    }
    fn mouse_up(&mut self, position: Point<Pixels>) {
        self.cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        });
        self.draw();
    }
    fn wheel(&mut self, dy: f32) {
        let position = self.frame(0).viewport.unwrap().center();
        self.cx.update(|window, cx| {
            window.dispatch_event(
                ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                    modifiers: Modifiers::none(),
                    touch_phase: TouchPhase::Moved,
                    source: gpui::ScrollSource::default(),
                }
                .to_platform_input(),
                cx,
            );
        });
        self.draw();
    }
}

fn within(inner: Bounds<Pixels>, outer: Bounds<Pixels>) {
    assert!(
        inner.left() >= outer.left() && inner.right() <= outer.right(),
        "{inner:?}, {outer:?}"
    );
    assert!(
        inner.top() >= outer.top() && inner.bottom() <= outer.bottom(),
        "{inner:?}, {outer:?}"
    );
}

#[test]
fn enter_submits_shift_enter_inserts_and_escape_preserves_value() {
    let mut f = Fixture::new();
    f.set(0, "한글");
    f.select(0, 1..1);
    f.events();
    f.key("shift-enter");
    assert_eq!(f.state(0), ("한\n글".into(), None, 2..2));
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Changed("한\n글".into()))]
    );
    f.key("enter");
    f.key("escape");
    assert_eq!(f.state(0).0, "한\n글");
    assert_eq!(
        f.events(),
        vec![
            (0, TextAreaEvent::Submitted("한\n글".into())),
            (0, TextAreaEvent::Cancelled)
        ]
    );
    f.key("ctrl-enter");
    f.key("pageup");
    f.key("pagedown");
    f.cx.update(|_, cx| assert_eq!(f.root.read(cx).outer.get(), 3));
}

#[test]
fn preedit_enter_and_shift_enter_keep_native_route_without_sending_or_newline() {
    let mut f = Fixture::new();
    f.set(0, "abc\n");
    f.events();
    for text in ["ㅎ", "하", "한"] {
        f.mark(0, text, None, Some(1..1));
        assert_eq!(f.state(0), ("abc\n".into(), Some(text.into()), 5..5));
        assert!(f.events().is_empty());
    }
    f.draw();
    for key in [
        "enter",
        "shift-enter",
        "escape",
        "left",
        "right",
        "up",
        "down",
        "home",
        "end",
        "backspace",
        "delete",
        "ctrl-alt-right",
        "ctrl-alt-left",
        "ctrl-alt-m",
        "g",
    ] {
        assert!(f.raw_key(key), "native route was consumed for {key}");
        assert_eq!(f.state(0), ("abc\n".into(), Some("한".into()), 5..5));
        assert!(f.events().is_empty());
        f.cx.update(|window, cx| {
            assert_eq!(f.root.read(cx).outer.get(), 0);
            assert!(!window.has_pending_keystrokes());
        });
    }
    f.replace(0, "한", None);
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.unmark_text(window, cx);
            area.unmark_text(window, cx);
        })
    });
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Changed("abc\n한".into()))]
    );
    f.draw();
    f.key("enter");
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Submitted("abc\n한".into()))]
    );
    f.key("shift-enter");
    assert_eq!(f.state(0).0, "abc\n한\n");
}

#[test]
fn later_line_utf16_overlay_errors_and_empty_composition_are_atomic() {
    let mut f = Fixture::new();
    f.set(0, "abc\nA😀한Z");
    f.events();
    f.mark(0, "글😀", Some(7..8), Some(1..3));
    assert_eq!(
        f.state(0),
        ("abc\nA😀한Z".into(), Some("글😀".into()), 8..10)
    );
    let before = f.state(0);
    f.replace(0, "x", Some(6..7));
    f.mark(0, "😀", None, Some(1..1));
    f.replace(0, "x", Some(999..1000));
    assert_eq!(f.state(0), before);
    assert_eq!(
        f.events(),
        vec![
            (0, TextAreaEvent::Rejected(InputError::SplitSurrogate)),
            (0, TextAreaEvent::Rejected(InputError::SplitSurrogate)),
            (0, TextAreaEvent::Rejected(InputError::InvalidRange)),
        ]
    );
    f.replace(0, "글😀", None);
    assert_eq!(f.state(0), ("abc\nA😀글😀Z".into(), None, 10..10));
    f.select(0, 11..11);
    f.mark(0, "ㅎ", None, None);
    f.mark(0, "", None, Some(0..0));
    f.draw();
    assert_eq!(f.state(0).1, None);
    f.key("backspace");
    assert_eq!(f.state(0).0, "abc\nA😀글😀");
}

#[test]
fn paste_normalizes_only_line_endings_and_rejects_whole_oversized_values() {
    let mut f = Fixture::new();
    f.set(0, "한\r\n글\rA\t\u{1}😀");
    assert_eq!(f.state(0).0, "한\n글\nA\t\u{1}😀");
    f.key("ctrl-a");
    f.key("ctrl-c");
    f.cx.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("한\n글\nA\t\u{1}😀")
        )
    });
    f.key("ctrl-x");
    assert_eq!(f.state(0).0, "");
    f.key("ctrl-v");
    assert_eq!(f.state(0).0, "한\n글\nA\t\u{1}😀");
    f.key("ctrl-a");
    f.cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("abc\r\n한\r글".into())));
    f.key("ctrl-v");
    assert_eq!(f.state(0).0, "abc\n한\n글");
    f.select(0, 0..3);
    let before = f.state(0);
    f.events();
    f.cx.update(|_, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(
            "a".repeat(TEXT_AREA_MAX_BYTES + 1),
        ))
    });
    f.key("ctrl-v");
    assert_eq!(f.state(0), before);
    assert!(matches!(
        f.events().as_slice(),
        [(0, TextAreaEvent::Rejected(InputError::TooLarge { .. }))]
    ));
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            assert!(matches!(
                area.set_value(&"a".repeat(TEXT_AREA_MAX_BYTES + 1), window, cx),
                Err(InputError::TooLarge { .. })
            ));
        })
    });
    assert_eq!(f.state(0), before);
    assert!(matches!(
        f.events().as_slice(),
        [(0, TextAreaEvent::Rejected(InputError::TooLarge { .. }))]
    ));
}

#[test]
fn platform_paste_and_set_during_preedit_keep_composition_and_selection() {
    let mut f = Fixture::new();
    f.set(0, "abc\n");
    f.mark(0, "한", None, Some(0..1));
    let before = f.state(0);
    f.events();
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.paste(ClipboardItem::new_string("x\r\ny".into()), window, cx);
            assert_eq!(
                area.set_value("글\nabc", window, cx),
                Err(InputError::Composing)
            );
        })
    });
    assert_eq!(f.state(0), before);
    assert_eq!(
        f.events(),
        vec![
            (0, TextAreaEvent::Rejected(InputError::Composing)),
            (0, TextAreaEvent::Rejected(InputError::Composing))
        ]
    );
}

#[test]
fn scalar_editing_crosses_newlines_without_splitting_surrogates() {
    let mut f = Fixture::new();
    f.set(0, "A😀\n한Z");
    f.key("ctrl-home");
    f.key("right");
    f.key("shift-right");
    assert_eq!(f.state(0).2, 1..3);
    f.key("delete");
    assert_eq!(f.state(0).0, "A\n한Z");
    f.key("right");
    f.key("backspace");
    assert_eq!(f.state(0).0, "A한Z");
    f.key("ctrl-end");
    f.key("ctrl-shift-home");
    assert_eq!(f.state(0).2, 0..3);
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            assert!(
                area.selected_text_range(false, window, cx)
                    .unwrap()
                    .reversed
            );
        })
    });
    f.key("right");
    assert_eq!(f.state(0).2, 3..3);
    f.key("ctrl-home");
    f.key("ctrl-shift-end");
    assert_eq!(f.state(0).2, 0..3);
}

#[test]
fn vertical_navigation_preserves_column_and_shift_extends_between_rows() {
    let mut f = Fixture::new();
    f.set(0, "abc\nabc\nabc");
    f.select(0, 2..2);
    f.key("down");
    assert_eq!(f.state(0).2, 6..6);
    f.key("down");
    assert_eq!(f.state(0).2, 10..10);
    f.key("up");
    assert_eq!(f.state(0).2, 6..6);
    f.key("shift-up");
    assert_eq!(f.state(0).2, 2..6);
    f.key("home");
    assert_eq!(f.state(0).2, 0..0);
    f.key("end");
    assert_eq!(f.state(0).2, 3..3);
    f.key("down");
    f.key("home");
    assert_eq!(f.state(0).2, 4..4);
    f.key("end");
    assert_eq!(f.state(0).2, 7..7);
}

fn cross_kind_handoff(mouse: bool, native_result: bool) {
    let mut f = Fixture::new();
    f.set(0, "abc\n");
    f.mark(0, "한", None, None);
    f.events();
    f.draw();
    let area = f.area(0);
    let single = f.single();
    if mouse {
        let position =
            f.cx.update(|_, cx| single.read(cx).frame().viewport.unwrap().center());
        f.mouse_down(position, false);
    } else {
        f.raw_key("tab");
    }
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            assert!(!area.accepts_text_input(window, cx));
            assert!(area.focus_handle(cx).is_focused(window));
            assert_eq!(area.value(), "abc\n");
        })
    });
    f.draw();
    if native_result {
        f.replace(0, "한", None);
    }
    f.cx.update(|window, cx| {
        assert!(window.simulate_next_frame(cx) > 0);
    });
    // Observe before a subsequent blur callback could hide a missing handoff commit.
    f.cx.update(|window, cx| {
        assert_eq!(area.read(cx).value(), "abc\n한");
        assert_eq!(area.read(cx).composition(), None);
        assert!(!area.read(cx).focus_handle(cx).is_focused(window));
        assert!(single.read(cx).focus_handle(cx).is_focused(window));
    });
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Changed("abc\n한".into()))]
    );
    f.draw();
    f.cx.update(|window, cx| {
        single.update(cx, |single, cx| {
            single.replace_and_mark_text_in_range(None, "글", None, window, cx);
        })
    });
    f.draw();
    if mouse {
        let position = f.frame(0).viewport.unwrap().origin;
        f.mouse_down(position, false);
    } else {
        f.raw_key("shift-tab");
    }
    f.draw();
    if native_result {
        f.cx.update(|window, cx| {
            single.update(cx, |single, cx| {
                single.replace_text_in_range(None, "글", window, cx);
            })
        });
    }
    f.cx.update(|window, cx| {
        assert!(window.simulate_next_frame(cx) > 0);
    });
    f.cx.update(|window, cx| {
        assert_eq!(single.read(cx).value(), "글");
        assert_eq!(single.read(cx).composition(), None);
        assert!(area.read(cx).focus_handle(cx).is_focused(window));
    });
    f.cx.run_until_parked();
    f.cx.update(|_, cx| {
        assert_eq!(
            *f.root.read(cx).single_events.borrow(),
            vec![TextInputEvent::Changed("글".into())]
        )
    });
}

#[test]
fn tab_crosses_single_and_multiline_after_native_result() {
    cross_kind_handoff(false, true);
}

#[test]
fn tab_crosses_single_and_multiline_without_native_result() {
    cross_kind_handoff(false, false);
}

#[test]
fn click_crosses_single_and_multiline_after_native_result() {
    cross_kind_handoff(true, true);
}

#[test]
fn click_crosses_single_and_multiline_without_native_result() {
    cross_kind_handoff(true, false);
}

#[test]
fn keyboard_only_region_entry_submit_and_exit_keeps_tabs_out_of_value() {
    let mut f = Fixture::new();
    f.key("shift-tab");
    assert!(f.frame(1).focused);
    f.key("tab");
    assert!(f.frame(0).focused);
    f.replace(0, "abc", None);
    f.draw();
    f.events();
    f.key("enter");
    f.key("tab");
    let single = f.single();
    f.cx.update(|window, cx| assert!(single.read(cx).focus_handle(cx).is_focused(window)));
    assert_eq!(f.state(0).0, "abc");
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Submitted("abc".into()))]
    );
}

#[test]
fn disabling_commits_preedit_once_then_rejects_all_native_edits() {
    let mut f = Fixture::new();
    f.set(0, "abc\n");
    f.mark(0, "한", None, None);
    f.events();
    let area = f.area(0);
    f.cx.update(|window, cx| area.update(cx, |area, cx| area.set_disabled(true, window, cx)));
    f.draw();
    assert_eq!(f.state(0), ("abc\n한".into(), None, 5..5));
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Changed("abc\n한".into()))]
    );
    assert!(f.frame(0).disabled && f.frame(0).focused);
    for key in [
        "enter",
        "shift-enter",
        "escape",
        "backspace",
        "delete",
        "ctrl-x",
        "ctrl-v",
    ] {
        f.key(key);
    }
    assert!(f.events().is_empty());
    f.replace(0, "X", None);
    f.mark(0, "글", None, None);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.paste(ClipboardItem::new_string("X\nY".into()), window, cx);
            area.set_selected_text_range(0..0, window, cx);
            assert!(!area.accepts_text_input(window, cx));
            assert!(area.selected_text_range(false, window, cx).is_none());
            assert!(area.selected_text_range(true, window, cx).is_some());
        })
    });
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Rejected(InputError::Disabled)); 4]
    );
    assert_eq!(f.state(0), ("abc\n한".into(), None, 5..5));
    f.key("tab");
    assert!(!f.frame(0).focused);
}

#[test]
fn key_protection_is_narrow_and_shell_bindings_survive_noncomposing_area() {
    let app = TestAppContext::single();
    app.update(|cx| {
        let shell_keys = ["ctrl-alt-right", "ctrl-alt-left", "ctrl-alt-m"];
        let area_keys = [
            "shift-enter",
            "ctrl-home",
            "ctrl-end",
            "ctrl-shift-home",
            "ctrl-shift-end",
        ];
        cx.bind_keys(
            shell_keys
                .into_iter()
                .chain(area_keys)
                .map(|key| KeyBinding::new(key, OuterAction, Some("Shell"))),
        );
        install_text_input_keymap(cx).unwrap();
        let map = cx.key_bindings();
        let map = map.borrow();
        let contexts = |input: &str| {
            [
                KeyContext::parse("Shell").unwrap(),
                KeyContext::parse(input).unwrap(),
            ]
        };
        for key in shell_keys {
            let keys = [Keystroke::parse(key).unwrap()];
            assert_eq!(
                map.bindings_for_input(&keys, &contexts("HbsTextInput HbsTextArea"))
                    .0
                    .len(),
                1
            );
            let (actions, pending) =
                map.bindings_for_input(&keys, &contexts("HbsTextInput HbsTextArea composing"));
            assert!(actions.is_empty() && !pending);
        }
        for key in area_keys {
            let keys = [Keystroke::parse(key).unwrap()];
            assert_eq!(
                map.bindings_for_input(&keys, &contexts("HbsTextInput"))
                    .0
                    .len(),
                1,
                "single-line protection changed for {key}"
            );
            assert!(
                map.bindings_for_input(&keys, &contexts("HbsTextInput HbsTextArea"))
                    .0
                    .is_empty(),
                "multiline edit is unprotected: {key}"
            );
        }
    });
}

#[test]
fn height_grows_from_four_to_twelve_rows_then_scrolls_and_reveals_caret() {
    let mut f = Fixture::new();
    let device_pixel = f.cx.update(|w, _| px(1. / w.scale_factor()));
    let empty = f.frame(0);
    assert_eq!(empty.visual_lines, 1);
    assert!((empty.viewport.unwrap().size.height - empty.font_size * 6.).abs() <= device_pixel);
    f.set(0, "a\na\na\na\na\na");
    let six = f.frame(0);
    assert_eq!(six.visual_lines, 6);
    assert!((six.viewport.unwrap().size.height - six.font_size * 9.).abs() <= device_pixel);
    f.set(0, &"abc\n".repeat(39));
    let large = f.frame(0);
    assert_eq!(large.visual_lines, 40);
    assert!((large.viewport.unwrap().size.height - large.font_size * 18.).abs() <= device_pixel);
    assert!(large.scroll > px(0.));
    assert!(large.visible_lines.start > 0 && large.visible_lines.end == 40);
    within(large.caret.unwrap(), large.viewport.unwrap());
    f.key("ctrl-home");
    assert_eq!(f.frame(0).scroll, px(0.));
    f.wheel(-96.);
    assert!(f.frame(0).scroll > px(0.));
    f.replace(0, "한", None);
    f.draw();
    let frame = f.frame(0);
    assert_eq!(frame.scroll, px(0.));
    within(frame.caret.unwrap(), frame.viewport.unwrap());
}

#[test]
fn wrapped_rows_drive_navigation_selection_and_scrolled_ime_coordinates() {
    let mut f = Fixture::new();
    f.set(0, &"abc한😀".repeat(100));
    assert!(f.frame(0).visual_lines > 12);
    f.key("ctrl-home");
    let first = f.frame(0).caret.unwrap();
    f.key("down");
    let next = f.frame(0).caret.unwrap();
    assert_eq!(next.top() - first.top(), first.size.height);
    assert_eq!(next.left(), first.left());
    assert!(f.state(0).2.start > 0);
    f.key("shift-down");
    let selected = f.state(0).2;
    assert!(!selected.is_empty());
    assert!(!f.frame(0).selection.is_empty());
    f.key("ctrl-end");
    f.mark(0, "한글😀", None, Some(4..4));
    f.draw();
    let frame = f.frame(0);
    let viewport = frame.viewport.unwrap();
    let caret = frame.caret.unwrap();
    within(caret, viewport);
    assert!(!frame.composition.is_empty());
    for bounds in frame.composition {
        within(bounds, viewport);
    }
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            let range = area.selection_utf16();
            let candidate = area
                .bounds_for_range(range.clone(), Bounds::default(), window, cx)
                .unwrap();
            assert_eq!(candidate.top(), caret.top());
            assert_eq!(candidate.left(), caret.left());
            assert_eq!(candidate.size.height, caret.size.height);
            within(candidate, viewport);
            assert_eq!(
                area.character_index_for_point(
                    point(caret.left(), caret.top() + px(1.)),
                    window,
                    cx
                ),
                Some(range.start)
            );
        })
    });
}

#[test]
fn caret_range_is_unavailable_until_new_geometry_is_painted() {
    let mut f = Fixture::new();
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.set_value("abc\n한", window, cx).unwrap();
            assert!(
                area.bounds_for_range(4..5, Bounds::default(), window, cx)
                    .is_none()
            );
        })
    });
    f.draw();
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            let viewport = area.frame().viewport.unwrap();
            let bounds = area
                .bounds_for_range(4..5, Bounds::default(), window, cx)
                .unwrap();
            within(bounds, viewport);
            assert_eq!(bounds.top(), viewport.top() + area.frame().font_size * 1.5);
        })
    });
}

#[test]
fn click_shift_click_drag_and_composition_handoff_follow_visual_rows() {
    let mut f = Fixture::new();
    f.set(0, "abc\nabc\nabc");
    let viewport = f.frame(0).viewport.unwrap();
    let line = f.frame(0).font_size * 1.5;
    let first = point(viewport.left(), viewport.top() + px(1.));
    let third = point(viewport.left(), viewport.top() + line * 2. + px(1.));
    f.mouse_down(first, false);
    f.mouse_up(first);
    assert_eq!(f.state(0).2, 0..0);
    f.mouse_down(third, true);
    f.mouse_up(third);
    assert_eq!(f.state(0).2, 0..8);
    f.mouse_down(first, false);
    f.cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: third,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }),
            cx,
        );
    });
    f.mouse_up(third);
    assert_eq!(f.state(0).2, 0..8);
    f.select(0, 11..11);
    f.mark(0, "한", None, None);
    f.draw();
    f.events();
    f.mouse_down(first, false);
    f.draw();
    f.cx.update(|window, cx| {
        assert!(window.simulate_next_frame(cx) > 0);
    });
    assert_eq!(f.state(0), ("abc\nabc\nabc한".into(), None, 0..0));
    assert_eq!(
        f.events(),
        vec![(0, TextAreaEvent::Changed("abc\nabc\nabc한".into()))]
    );
}

#[test]
fn the_composer_paints_the_editor_surface_and_distinguishes_disabled_input() {
    use crate::theme::Token;
    let mut f = Fixture::new();
    let disabled = f.area(1);
    f.cx.update(|window, cx| {
        disabled.update(cx, |area, cx| area.set_disabled(true, window, cx));
    });
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        f.cx.update(|_, cx| {
            let appearance = f.root.read(cx).appearance.clone();
            appearance.update(cx, |look, cx| look.set_mode(mode, cx));
        });
        f.draw();
        for index in 0..2 {
            let bounds = f.frame(index).bounds.expect("multiline field");
            f.cx.update(|window, cx| {
                let scale = window.scale_factor();
                let theme = f.root.read(cx).appearance.read(cx).snapshot().theme;
                let expected = bounds.scale(scale);
                let quads = window.painted_quads();
                let mut field = quads.iter().filter(|quad| {
                    let actual = quad.bounds;
                    actual.contains(&expected.center())
                        && (actual.size.width.0 - expected.size.width.0).abs() <= scale
                        && (actual.size.height.0 - expected.size.height.0).abs() <= scale
                });
                assert!(
                    field.clone().any(|quad| {
                        quad.background
                            == gpui::solid_background(theme.color(Token::EditorBackground))
                    }),
                    "{mode:?}: field {index} must paint the editor background"
                );
                if index == 1 {
                    assert!(
                        field.any(|quad| {
                            quad.border_color == theme.color(Token::BorderDisabled)
                                && quad.border_widths.top == px(1.).scale(scale)
                        }),
                        "{mode:?}: disabled field must paint its muted border"
                    );
                }
            });
        }
    }
}

#[test]
fn appearance_and_width_reflow_while_idle_selection_and_scroll_reuse_layout() {
    let mut f = Fixture::new();
    f.set(0, &"abc한😀".repeat(80));
    f.set(1, "한글");
    let area = f.area(0);
    let shapes = f.cx.update(|_, cx| area.read(cx).layout.shapes);
    f.draw();
    f.key("left");
    f.key("shift-left");
    f.wheel(48.);
    assert_eq!(f.cx.update(|_, cx| area.read(cx).layout.shapes), shapes);
    let previous_lines = f.frame(0).visual_lines;
    f.root.update(&mut f.cx, |root, cx| {
        root.width = px(360.);
        cx.notify();
    });
    f.draw();
    assert!(f.frame(0).visual_lines < previous_lines);
    for (ui, content, mode) in [(12, 24, ThemeMode::Light), (24, 12, ThemeMode::Dark)] {
        f.cx.update(|_, cx| {
            let appearance = f.root.read(cx).appearance.clone();
            appearance.update(cx, |appearance, cx| {
                appearance.set_fonts(
                    FontSize::new(ui).unwrap(),
                    FontSize::new(content).unwrap(),
                    cx,
                );
                appearance.set_mode(mode, cx);
            });
        });
        f.draw();
        // Both fields are body size: chrome text is not the content size (review L1).
        let _ = content;
        for (i, font) in [(0, ui as f32 * 0.875), (1, ui as f32 * 0.875)] {
            let frame = f.frame(i);
            assert_eq!(frame.font_size, px(font));
            assert_eq!(frame.caret.unwrap().size.height, px(font * 1.5));
            within(frame.caret.unwrap(), frame.viewport.unwrap());
        }
    }
}

#[test]
fn upper_bound_character_replacement_and_visible_paint_measurement() {
    let mut f = Fixture::new();
    // Exactly 64 KiB, bounded irrespective of machine memory; many independent
    // short paragraphs expose accidental full-document painting.
    let text = "abc\n".repeat(TEXT_AREA_MAX_BYTES / 4);
    f.set(0, &text);
    let start = Instant::now();
    f.replace(0, "Z", Some(0..1));
    let handler = start.elapsed();
    let start = Instant::now();
    f.draw();
    let paint = start.elapsed();
    assert_eq!(f.state(0).0.len(), TEXT_AREA_MAX_BYTES);
    assert!(f.state(0).0.starts_with("Zbc\n"));
    let frame = f.frame(0);
    assert_eq!(frame.visual_lines, TEXT_AREA_MAX_BYTES / 4 + 1);
    assert!(frame.visible_lines.len() <= 13);
    assert_eq!(frame.painted_lines, frame.visible_lines.len());
    eprintln!(
        "T110 65536 bytes, one scalar replacement: handler={} us, draw={} us (TestPlatform/debug; no performance target asserted)",
        handler.as_micros(),
        paint.as_micros()
    );
}

#[test]
fn scrollbar_track_and_drag_move_the_same_viewport_without_moving_focus() {
    let mut f = Fixture::new();
    f.set(0, &"abc\n".repeat(79));
    let area = f.area(0);
    let bar =
        f.cx.update(|_, cx| area.read(cx).scrollbar.frame().unwrap());
    let before = f.frame(0).scroll;
    let top = point(bar.track.center().x, bar.track.top() + px(1.));
    f.mouse_down(top, false);
    f.mouse_up(top);
    assert!(f.frame(0).scroll < before);
    assert!(f.frame(0).focused);
    let bar =
        f.cx.update(|_, cx| area.read(cx).scrollbar.frame().unwrap());
    let before = f.frame(0).scroll;
    let from = bar.thumb_hit.center();
    let to = point(from.x, from.y - px(12.));
    f.mouse_down(from, false);
    f.cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: to,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }),
            cx,
        );
    });
    f.mouse_up(to);
    assert!(f.frame(0).scroll < before);
    assert!(f.frame(0).focused);
    let frame = f.frame(0);
    let bar =
        f.cx.update(|_, cx| area.read(cx).scrollbar.frame().unwrap());
    assert!((f32::from(frame.scroll) - bar.offset).abs() < 0.1);
    f.key("ctrl-end");
    within(f.frame(0).caret.unwrap(), f.frame(0).viewport.unwrap());
}

#[test]
fn composition_spanning_wrapped_rows_has_each_visible_range_and_candidate_bounds() {
    let mut f = Fixture::new();
    f.set(0, "abc\n");
    f.mark(0, &"한".repeat(40), None, Some(40..40));
    f.draw();
    let frame = f.frame(0);
    let viewport = frame.viewport.unwrap();
    assert!(frame.composition.len() >= 2);
    assert!(
        frame
            .composition
            .windows(2)
            .all(|pair| pair[0].top() < pair[1].top())
    );
    for bounds in &frame.composition {
        within(*bounds, viewport);
    }
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            let bounds = area
                .bounds_for_range(4..44, Bounds::default(), window, cx)
                .unwrap();
            within(bounds, viewport);
            let pieces = area.selection_bounds_for_range(4..44, Bounds::default(), window, cx);
            assert!(pieces.len() >= 2);
            for piece in pieces {
                within(piece, viewport);
            }
        })
    });
    assert_eq!(f.state(0).0, "abc\n");
    f.replace(0, &"한".repeat(40), None);
    assert_eq!(f.state(0).0, format!("abc\n{}", "한".repeat(40)));
}

#[test]
fn placeholder_is_display_only_and_has_minimum_height_in_both_font_roles() {
    let mut f = Fixture::new();
    for i in 0..2 {
        let area = f.area(i);
        f.cx.update(|window, cx| {
            area.update(cx, |area, cx| {
                area.set_placeholder("한글 abc", window, cx).unwrap();
            })
        });
    }
    f.draw();
    for i in 0..2 {
        let frame = f.frame(i);
        assert!(frame.placeholder);
        assert_eq!(frame.viewport.unwrap().size.height, frame.font_size * 6.);
        assert_eq!(f.state(i).0, "");
    }
    f.set(0, "한");
    assert!(!f.frame(0).placeholder);
    f.key("ctrl-a");
    f.key("backspace");
    assert!(f.frame(0).placeholder);
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.set_placeholder("한글 abc ".repeat(80), window, cx)
                .unwrap();
        })
    });
    f.draw();
    let frame = f.frame(0);
    assert_eq!(frame.viewport.unwrap().size.height, frame.font_size * 6.);
    assert_eq!(frame.scroll, px(0.));
    assert!(frame.painted_lines <= 4);
}

#[test]
fn native_paste_after_vertical_motion_uses_the_new_column_on_next_down() {
    let mut f = Fixture::new();
    f.set(0, "aaaaaa\naaaaaa\naaaaaa");
    f.select(0, 16..16); // Third row, column two.
    f.key("up");
    assert_eq!(f.state(0).2, 9..9);
    let area = f.area(0);
    // Exercise the platform callback directly: no Ctrl+V keydown can reset the
    // previous vertical goal before this edit changes the caret column.
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            area.paste(ClipboardItem::new_string("aa".into()), window, cx);
        });
    });
    f.draw();
    assert_eq!(f.state(0).2, 11..11); // Second row, new column four.
    f.key("down");
    assert_eq!(f.state(0).0, "aaaaaa\naaaaaaaa\naaaaaa");
    assert_eq!(f.state(0).2, 20..20); // Third row now begins at 16, plus four.
}

#[test]
fn shift_enter_after_vertical_motion_resets_the_next_down_column() {
    let mut f = Fixture::new();
    f.set(0, "aaaaaa\naaaaaa\naaaaaa");
    f.select(0, 16..16);
    f.key("up");
    assert_eq!(f.state(0).2, 9..9);
    f.key("shift-enter");
    assert_eq!(f.state(0).0, "aaaaaa\naa\naaaa\naaaaaa");
    assert_eq!(f.state(0).2, 10..10); // Newly split row starts at column zero.
    f.key("down");
    assert_eq!(f.state(0).2, 15..15); // Next logical row, also column zero.
}

#[test]
fn native_selection_at_wrap_end_has_downstream_caret_and_matching_empty_bounds() {
    let mut f = Fixture::new();
    f.set(0, &"a".repeat(80));
    assert!(f.frame(0).visual_lines > 1);
    f.key("ctrl-home");
    f.key("end");
    let upstream = f.frame(0).caret.unwrap();
    let range = f.state(0).2;
    assert!(range.is_empty() && range.start > 0 && range.start < 80);
    // A native UTF-16 selection has no soft-wrap affinity. Setting the same
    // byte boundary therefore selects the following visual row's start.
    f.select(0, range.clone());
    let frame = f.frame(0);
    let downstream = frame.caret.unwrap();
    assert_eq!(f.state(0).2, range);
    assert_eq!(downstream.top(), upstream.top() + upstream.size.height);
    assert_eq!(downstream.left(), frame.viewport.unwrap().left());
    let area = f.area(0);
    f.cx.update(|window, cx| {
        area.update(cx, |area, cx| {
            let candidate = area
                .bounds_for_range(range.clone(), Bounds::default(), window, cx)
                .unwrap();
            assert_eq!(candidate.origin, downstream.origin);
            assert_eq!(candidate.size.width, px(0.));
            assert_eq!(candidate.size.height, downstream.size.height);
            assert_eq!(
                area.selection_bounds_for_range(range, Bounds::default(), window, cx),
                vec![candidate]
            );
        });
    });
}

#[test]
fn viewport_narrower_than_one_scalar_keeps_caret_and_candidate_inside() {
    let mut f = Fixture::new();
    f.root.update(&mut f.cx, |root, cx| {
        root.width = px(30.);
        cx.notify();
    });
    f.draw();
    f.set(0, "한😀");
    let area = f.area(0);
    for _ in 0..3 {
        let frame = f.frame(0);
        let viewport = frame.viewport.unwrap();
        let caret = frame.caret.unwrap();
        within(caret, viewport);
        f.cx.update(|window, cx| {
            area.update(cx, |area, cx| {
                let candidate = area
                    .bounds_for_range(area.selection_utf16(), Bounds::default(), window, cx)
                    .unwrap();
                within(candidate, viewport);
                assert_eq!(candidate.origin, caret.origin);
            });
        });
        f.key("left");
    }
    assert_eq!(f.state(0).0, "한😀");
}

#[test]
fn submit_cancel_and_copy_preserve_wrap_end_affinity_and_selection() {
    let mut f = Fixture::new();
    f.set(0, &"a".repeat(80));
    f.key("ctrl-home");
    f.key("shift-end");
    let before = f.frame(0);
    let selection = f.state(0).2;
    assert!(!selection.is_empty() && selection.end < 80);
    assert_eq!(before.caret.unwrap().top(), before.viewport.unwrap().top());
    f.events();
    for key in ["enter", "escape", "ctrl-c"] {
        f.key(key);
        let after = f.frame(0);
        assert_eq!(f.state(0).2, selection, "selection changed after {key}");
        assert_eq!(
            after.caret, before.caret,
            "wrap affinity changed after {key}"
        );
        assert_eq!(
            after.selection, before.selection,
            "selection geometry changed after {key}"
        );
        assert_eq!(after.scroll, before.scroll, "scroll changed after {key}");
    }
    assert_eq!(f.state(0).0, "a".repeat(80));
    assert_eq!(
        f.events(),
        vec![
            (0, TextAreaEvent::Submitted("a".repeat(80).into())),
            (0, TextAreaEvent::Cancelled),
        ]
    );
    f.cx.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("a".repeat(selection.len()).as_str())
        );
    });
}
