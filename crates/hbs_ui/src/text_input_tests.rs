// Headless GPUI event/frame patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{window.rs,app/test_context.rs}
// (Apache-2.0), via task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/input_tests.rs. See ../NOTICE.md. No real OS input/clipboard/window.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]
use super::*;
use crate::{FocusRegion, focus_scope, install_text_input_keymap, metrics::FontSize};
use gpui::{
    KeyBinding, Keystroke, Modifiers, PlatformInput, TestAppContext, VisualTestContext, actions,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

actions!(t058_input_test, [OuterAction]);
struct Root {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    region: FocusRegion,
    fields: [Entity<TextInput>; 3],
    events: Rc<RefCell<Vec<(usize, TextInputEvent)>>>,
    outer: Rc<Cell<usize>>,
}
impl Root {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let fields = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    if i == 1 {
                        InputTextStyle::Ui
                    } else {
                        InputTextStyle::Ui
                    },
                    i as isize,
                    window,
                    cx,
                )
            })
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        for (i, field) in fields.iter().enumerate() {
            let events = events.clone();
            cx.subscribe(field, move |_, _, event: &TextInputEvent, _| {
                events.borrow_mut().push((i, event.clone()))
            })
            .detach();
        }
        fields[2].update(cx, |input, cx| {
            input.set_placeholder("자리표시 한글", window, cx).unwrap();
            input.set_disabled(true, window, cx);
        });
        window.focus(&fields[0].read(cx).focus_handle(cx), cx);
        Self {
            appearance,
            focus: cx.focus_handle(),
            region: FocusRegion::new(0, cx),
            fields,
            events,
            outer: Rc::new(Cell::new(0)),
        }
    }
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let outer = self.outer.clone();
        let mut content = div().flex().flex_col().w_full();
        for (i, field) in self.fields.iter().enumerate() {
            content = content.child(
                div()
                    .id(("input-wrapper", i))
                    .debug_selector(move || format!("input{i}"))
                    .child(field.clone()),
            );
        }
        focus_scope("root", &self.focus, style)
            .size_full()
            .key_context("InputParent")
            .on_action(move |_: &OuterAction, _, _| outer.set(outer.get() + 1))
            .child(self.region.element("region", style, content).w(px(220.)))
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
                    "escape",
                    "left",
                    "right",
                    "up",
                    "down",
                    "backspace",
                    "ctrl-alt-right",
                    "g g",
                ]
                .map(|key| KeyBinding::new(key, OuterAction, Some("InputParent"))),
            );
            install_text_input_keymap(cx).unwrap();
        });
        let window = app.open_window(size(px(400.), px(350.)), Root::new);
        let root = window.root(&mut app).unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut f = Self { root, cx };
        f.draw();
        f
    }
    fn field(&mut self, i: usize) -> Entity<TextInput> {
        self.cx.update(|_, cx| self.root.read(cx).fields[i].clone())
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    fn focus(&mut self, i: usize) {
        let field = self.field(i);
        self.cx
            .update(|window, cx| window.focus(&field.read(cx).focus_handle(cx), cx));
        self.draw();
    }
    fn set(&mut self, i: usize, value: &str) {
        let field = self.field(i);
        self.cx.update(|window, cx| {
            field.update(cx, |input, cx| input.set_value(value, window, cx).unwrap())
        });
        self.draw();
    }
    fn mark(
        &mut self,
        i: usize,
        text: &str,
        range: Option<Range<usize>>,
        selection: Option<Range<usize>>,
    ) {
        let field = self.field(i);
        self.cx.update(|window, cx| {
            field.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(range, text, selection, window, cx)
            })
        });
    }
    fn replace(&mut self, i: usize, text: &str, range: Option<Range<usize>>) {
        let field = self.field(i);
        self.cx.update(|window, cx| {
            field.update(cx, |input, cx| {
                input.replace_text_in_range(range, text, window, cx)
            })
        });
    }
    fn state(&mut self, i: usize) -> (String, Option<String>, Range<usize>) {
        let field = self.field(i);
        self.cx.update(|_, cx| {
            let input = field.read(cx);
            (
                input.value().into(),
                input.composition().map(str::to_owned),
                input.selection_utf16(),
            )
        })
    }
    fn events(&mut self) -> Vec<(usize, TextInputEvent)> {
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
    fn frame(&mut self, i: usize) -> InputFrame {
        let field = self.field(i);
        self.cx.update(|_, cx| field.read(cx).frame().clone())
    }
    fn mouse_down(&mut self, i: usize) {
        let position = self.frame(i).viewport.unwrap().center();
        self.cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
        });
    }
}

#[test]
fn handler_hangul_steps_publish_only_committed_values() {
    // WU-6 / interface 4.3: each native preedit step stays out of the value/event.
    let mut f = Fixture::new();
    f.events();
    for text in ["ㅎ", "하", "한"] {
        f.mark(0, text, None, Some(1..1));
        assert_eq!(f.state(0), ("".into(), Some(text.into()), 1..1));
        assert!(f.events().is_empty());
    }
    f.replace(0, "한", None);
    assert_eq!(f.events(), vec![(0, TextInputEvent::Changed("한".into()))]);
    for text in ["ㄱ", "그", "글"] {
        f.mark(0, text, None, Some(1..1));
        assert_eq!(f.state(0), ("한".into(), Some(text.into()), 2..2));
        assert!(f.events().is_empty());
    }
    f.replace(0, "글", None);
    let input = f.field(0);
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.unmark_text(window, cx);
            input.unmark_text(window, cx);
        })
    });
    assert_eq!(f.state(0), ("한글".into(), None, 2..2));
    assert_eq!(
        f.events(),
        vec![(0, TextInputEvent::Changed("한글".into()))]
    );
    f.replace(0, "글", None);
    assert_eq!(f.state(0).0, "한글글"); // T004: repeated normal input isn't filtered.
}

#[test]
fn handler_utf16_errors_preserve_value_preedit_selection_and_emit_reasons() {
    // WU-5 / ER-5: neither surrogate halves nor out-of-range offsets are clamped.
    let mut f = Fixture::new();
    f.set(0, "A😀한Z");
    f.events();
    f.mark(0, "글😀", Some(3..4), Some(1..3));
    let before = f.state(0);
    assert_eq!(before, ("A😀한Z".into(), Some("글😀".into()), 4..6));
    f.replace(0, "x", Some(2..3));
    f.mark(0, "😀", None, Some(1..1));
    f.replace(0, "x", Some(999..1000));
    f.replace(0, "\r\n", None);
    assert_eq!(f.state(0), before);
    assert_eq!(
        f.events(),
        vec![
            (0, TextInputEvent::Rejected(InputError::SplitSurrogate)),
            (0, TextInputEvent::Rejected(InputError::SplitSurrogate)),
            (0, TextInputEvent::Rejected(InputError::InvalidRange)),
            (0, TextInputEvent::Rejected(InputError::Multiline)),
        ]
    );
}

fn handoff(mouse: bool, native_result: bool) {
    let mut f = Fixture::new();
    for text in ["ㅎ", "하", "한"] {
        f.mark(0, text, None, Some(1..1));
    }
    f.draw();
    if mouse {
        f.mouse_down(1);
    } else {
        f.raw_key("tab");
    }
    let first = f.field(0);
    let second = f.field(1);
    f.cx.update(|window, cx| {
        first.update(cx, |input, cx| {
            assert!(input.pending.is_some());
            assert!(!input.accepts_text_input(window, cx));
            assert!(input.focus.is_focused(window));
            assert_eq!(input.value(), "");
        })
    });
    f.draw();
    f.cx.update(|window, cx| {
        assert!(first.read(cx).handoff_scheduled);
        assert!(first.read(cx).focus.is_focused(window));
    });
    if native_result {
        f.replace(0, "한", None);
    }
    f.cx.update(|window, cx| {
        assert!(window.simulate_next_frame(cx) > 0);
    });
    // T004 r2/F2: inspect BEFORE a further draw can deliver blur and hide a
    // missing local commit in finish_handoff. No native unmark is supplied.
    f.cx.update(|window, cx| {
        let first = first.read(cx);
        let second = second.read(cx);
        assert_eq!(first.value(), "한");
        assert_eq!(first.composition(), None);
        assert_eq!(first.selection_utf16(), 1..1);
        assert!(first.pending.is_none());
        assert!(!first.focus.is_focused(window));
        assert!(second.focus.is_focused(window));
        assert_eq!(second.value(), "");
        assert_eq!(second.composition(), None);
    });
    f.mark(1, "글", None, None);
    f.replace(1, "글", None);
    assert_eq!(f.state(0).0, "한");
    assert_eq!(f.state(1).0, "글");
}
#[test]
fn tab_handoff_with_result() {
    handoff(false, true);
}
#[test]
fn tab_handoff_without_result() {
    handoff(false, false);
}
#[test]
fn mouse_handoff_with_result() {
    handoff(true, true);
}
#[test]
fn mouse_handoff_without_result() {
    handoff(true, false);
}

#[test]
fn composing_keys_keep_native_route_and_block_parent_actions_and_widget_events() {
    // T058 v2 decision 10: all app bindings were context-qualified and installed first.
    let mut f = Fixture::new();
    f.mark(0, "한", None, None);
    f.events();
    for key in [
        "enter",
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
        "g",
    ] {
        assert!(
            f.raw_key(key),
            "native processing must remain possible for {key}"
        );
        assert_eq!(f.state(0), ("".into(), Some("한".into()), 1..1));
        assert!(f.events().is_empty());
        f.cx.update(|window, cx| {
            assert_eq!(f.root.read(cx).outer.get(), 0);
            assert!(
                !window.has_pending_keystrokes(),
                "IME key must not enter a chord wait"
            );
        });
    }
}

#[test]
fn scalar_navigation_shift_selection_deletion_and_confirmation_events() {
    // WU-7 / acceptance 6: scalar editing, including astral and Hangul syllables.
    let mut f = Fixture::new();
    f.set(0, "A😀한Z");
    f.events();
    f.key("home");
    f.key("right");
    f.key("shift-right");
    assert_eq!(f.state(0).2, 1..3);
    f.key("shift-right");
    assert_eq!(f.state(0).2, 1..4);
    f.key("shift-left");
    assert_eq!(f.state(0).2, 1..3);
    f.key("backspace");
    assert_eq!(f.state(0).0, "A한Z");
    f.key("delete");
    assert_eq!(f.state(0).0, "AZ");
    f.key("end");
    f.key("shift-home");
    assert_eq!(f.state(0).2, 0..2);
    let input = f.field(0);
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            assert!(
                input
                    .selected_text_range(false, window, cx)
                    .unwrap()
                    .reversed
            )
        })
    });
    f.key("right");
    assert_eq!(f.state(0).2, 2..2);
    f.key("ctrl-a");
    f.key("backspace");
    assert_eq!(f.state(0).0, "");
    f.events();
    f.key("enter");
    f.key("escape");
    assert_eq!(
        f.events(),
        vec![
            (0, TextInputEvent::Confirmed("".into())),
            (0, TextInputEvent::Cancelled)
        ]
    );
}

#[test]
fn test_clipboard_copy_cut_paste_and_multiline_rejection() {
    // Decision 7: test platform clipboard only; don't normalize pasted CR/LF.
    let mut f = Fixture::new();
    f.set(0, "한😀");
    f.key("ctrl-a");
    f.key("ctrl-c");
    f.cx.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("한😀")
        )
    });
    f.key("ctrl-x");
    assert_eq!(f.state(0).0, "");
    f.key("ctrl-v");
    assert_eq!(f.state(0).0, "한😀");
    f.events();
    for text in ["a\nb", "a\rb", "a\r\nb"] {
        f.cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.into())));
        f.key("ctrl-v");
        assert_eq!(f.state(0).0, "한😀");
        assert_eq!(
            f.events(),
            vec![(0, TextInputEvent::Rejected(InputError::Multiline))]
        );
    }
    f.mark(0, "글", None, None);
    f.events();
    let input = f.field(0);
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.paste(ClipboardItem::new_string("abc".into()), window, cx)
        })
    });
    assert_eq!(f.state(0).0, "한😀");
    assert_eq!(f.state(0).1.as_deref(), Some("글"));
    assert_eq!(
        f.events(),
        vec![(0, TextInputEvent::Rejected(InputError::Composing))]
    );
}

#[test]
fn disabled_input_rejects_handlers_and_does_not_edit_on_keys_or_paste() {
    let mut f = Fixture::new();
    f.set(2, "보존");
    f.focus(2);
    f.events();
    f.key("ctrl-a");
    f.key("backspace");
    f.key("delete");
    f.key("enter");
    f.key("escape");
    assert_eq!(f.state(2).0, "보존");
    assert!(f.events().is_empty());
    f.replace(2, "X", None);
    f.mark(2, "한", None, None);
    assert_eq!(
        f.events(),
        vec![
            (2, TextInputEvent::Rejected(InputError::Disabled)),
            (2, TextInputEvent::Rejected(InputError::Disabled))
        ]
    );
    let field = f.field(2);
    f.cx.update(|window, cx| {
        field.update(cx, |input, cx| {
            assert!(!input.accepts_text_input(window, cx))
        })
    });
}

#[test]
fn empty_preedit_releases_native_key_delegation() {
    let mut f = Fixture::new();
    f.mark(0, "ㅎ", None, None);
    f.mark(0, "", None, Some(0..0));
    f.replace(0, "abc", None);
    f.key("backspace");
    assert_eq!(f.state(0), ("ab".into(), None, 2..2));
}

#[test]
fn font_roles_scale_actual_bounds_placeholder_and_caret_and_reuse_shaping() {
    // Acceptance 9 / T054 font bounds: real test-platform layout, not just metrics.
    let mut f = Fixture::new();
    f.set(0, "한글");
    f.set(1, "A😀");
    for (ui, content) in [(12, 24), (16, 16), (24, 12)] {
        f.cx.update(|_, cx| {
            let appearance = f.root.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| {
                a.set_fonts(
                    FontSize::new(ui).unwrap(),
                    FontSize::new(content).unwrap(),
                    cx,
                )
            });
        });
        f.draw();
        let device_pixel = f.cx.update(|w, _| px(1. / w.scale_factor()));
        // Both fields are body size (review L1) and a control's height, the buttons' beside
        // them (review L6); the words start a gap step inside the border.
        let _ = content;
        let control = px((24. * ui as f32 / 14.).round());
        let inset = px((8. * ui as f32 / 14.).round() + 1.);
        for (i, font) in [(0, ui as f32 * 0.875), (1, ui as f32 * 0.875)] {
            let frame = f.frame(i);
            let viewport = frame.viewport.unwrap();
            let selector = if i == 0 { "input0" } else { "input1" };
            let actual = f.cx.debug_bounds(selector).unwrap();
            assert_eq!(frame.font_size, px(font));
            assert!((viewport.size.height - px(font * 1.5)).abs() <= device_pixel);
            assert_eq!(frame.caret.unwrap().size.height, viewport.size.height);
            assert_eq!(frame.bounds, Some(actual));
            assert!((actual.size.height - control).abs() <= device_pixel);
            assert!((viewport.left() - actual.left() - inset).abs() <= device_pixel);
        }
        assert!(f.frame(0).focused);
        assert!(f.frame(2).placeholder && f.frame(2).disabled);
    }
    let field = f.field(0);
    let shapes = f.cx.update(|_, cx| field.read(cx).shapes);
    f.draw();
    f.draw();
    f.key("left");
    assert_eq!(
        f.cx.update(|_, cx| field.read(cx).shapes),
        shapes,
        "idle/selection rendering must not shape text"
    );
}

#[test]
fn long_value_scroll_and_ime_geometry_use_current_caret() {
    let mut f = Fixture::new();
    f.set(0, &"한abc😀".repeat(100));
    f.mark(0, "글", None, None);
    f.draw();
    let frame = f.frame(0);
    let viewport = frame.viewport.unwrap();
    let caret = frame.caret.unwrap();
    assert!(frame.scroll > px(0.));
    assert!(caret.left() >= viewport.left() && caret.right() <= viewport.right());
    let mark = frame.composition.unwrap();
    assert!(mark.left() >= viewport.left() && mark.right() <= viewport.right());
    let field = f.field(0);
    f.cx.update(|window, cx| {
        field.update(cx, |input, cx| {
            let range = input.selection_utf16();
            let bounds = input
                .bounds_for_range(range, Bounds::default(), window, cx)
                .unwrap();
            assert_eq!(bounds.left(), caret.left());
            assert_eq!(bounds.top(), caret.top());
            assert_eq!(bounds.size.height, caret.size.height);
            assert_eq!(
                input.character_index_for_point(point(caret.left(), caret.top()), window, cx),
                Some(input.selection_utf16().start)
            );
        })
    });
    f.replace(0, "글", None);
    f.key("home");
    assert_eq!(f.frame(0).scroll, px(0.));
}

#[test]
fn region_tab_and_shift_tab_cycle_with_input_handoff() {
    // T055 + T058: deferred traversal uses the existing region's boundary logic.
    let mut f = Fixture::new();
    f.focus(2);
    f.key("tab");
    assert!(f.frame(0).focused);
    f.mark(0, "한", None, None);
    f.raw_key("shift-tab");
    f.draw();
    f.cx.update(|window, cx| {
        window.simulate_next_frame(cx);
    });
    assert_eq!(f.state(0), ("한".into(), None, 1..1));
    f.draw();
    assert!(f.frame(2).focused);
}

#[test]
fn measure_one_character_input_after_ten_thousand_characters() {
    let mut f = Fixture::new();
    f.set(0, &"가".repeat(10_000));
    let start = Instant::now();
    f.replace(0, "나", None);
    f.draw();
    let elapsed = start.elapsed();
    assert_eq!(f.state(0).0.chars().count(), 10_001);
    eprintln!(
        "T058 10000 chars, handler + draw: {} us (TestPlatform; no performance target asserted)",
        elapsed.as_micros()
    );
}

#[test]
fn context_free_registration_is_rejected_before_installing_protection() {
    // T058 v2 decision 10: fail initialization, don't silently accept bad registration.
    let app = TestAppContext::single();
    app.update(|cx| {
        cx.bind_keys([KeyBinding::new("enter", OuterAction, None)]);
        let before = cx.key_bindings().borrow().bindings().count();
        assert!(install_text_input_keymap(cx).is_err());
        assert_eq!(cx.key_bindings().borrow().bindings().count(), before);
    });
}

#[test]
fn violating_late_contextual_registration_breaks_protection() {
    // Decision 10 explicitly requires demonstrating violations, not promising to
    // protect arbitrary late bindings. This is not the deactivation counterexample.
    let mut f = Fixture::new();
    f.cx.update(|_, cx| {
        cx.bind_keys([KeyBinding::new("enter", OuterAction, Some("HbsTextInput"))])
    });
    f.mark(0, "한", None, None);
    assert!(!f.raw_key("enter"));
    f.cx.update(|_, cx| assert_eq!(f.root.read(cx).outer.get(), 1));
}

#[test]
fn violating_late_context_free_registration_breaks_protection() {
    let mut f = Fixture::new();
    f.cx.update(|_, cx| cx.bind_keys([KeyBinding::new("enter", OuterAction, None)]));
    f.mark(0, "한", None, None);
    assert!(!f.raw_key("enter"));
    f.cx.update(|_, cx| assert_eq!(f.root.read(cx).outer.get(), 1));
}
