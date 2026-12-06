// In-memory input/draw test patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{app/test_context.rs,elements/div.rs,window.rs} (Apache-2.0),
// via task/T009-shell-theme-spike, e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8,
// spikes/shell/src/shell_tests.rs. See ../NOTICE.md.
// Assertions may panic in this test-only module.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{
    Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers, Pixels, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, size, solid_background,
};
use icons::Icon;
use metrics::FontSize;
use std::{cell::Cell, rc::Rc, time::Duration};
use theme::{Theme, ThemeMode, Token};

const MIXED: &str = "한글 English 혼합 이름 — 길게 표시하는 이름입니다";

struct Controls {
    appearance: Entity<UiAppearance>,
    root: FocusHandle,
    handles: [FocusHandle; 3],
    counts: [Rc<Cell<usize>>; 3],
    hide_first: bool,
}

impl Controls {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let root = cx.focus_handle();
        window.focus(&root, cx);
        Self {
            appearance,
            root,
            handles: [
                focus_handle(1, cx),
                focus_handle(2, cx),
                focus_handle(3, cx),
            ],
            counts: std::array::from_fn(|_| Rc::new(Cell::new(0))),
            hide_first: false,
        }
    }
}

impl Render for Controls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let mut root = focus_scope("root", &self.root, style)
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .bg(style.theme.color(Token::Background));
        if self.hide_first {
            restore_hidden_focus(&self.handles[0], &self.handles[1], window, cx);
        }
        for i in 0..3 {
            if i == 0 && self.hide_first {
                continue;
            }
            let count = self.counts[i].clone();
            let button = Button::new(
                ("button", i),
                MIXED,
                &self.handles[i],
                self.appearance.clone(),
            )
            .disabled(i == 2)
            .on_activate(move |_, _| count.set(count.get() + 1));
            let button = if i == 1 {
                button.icon_only(Icon::Info)
            } else {
                button.icon(Icon::Info)
            };
            let selector = ["first", "icon", "disabled"][i];
            root = root.child(
                div()
                    .id(selector)
                    .debug_selector(move || selector.into())
                    .flex()
                    .child(button),
            );
        }
        root.child(
            div()
                .id("elided")
                .debug_selector(|| "elided".into())
                .w(px(style.metrics.rem_pixels(7.0)))
                .child(TruncatedLabel::new(
                    "long-label",
                    MIXED,
                    self.appearance.clone(),
                )),
        )
    }
}

struct Fixture {
    view: Entity<Controls>,
    cx: VisualTestContext,
}
impl Fixture {
    fn new() -> Self {
        let mut app = TestAppContext::single();
        let window = app.open_window(size(px(900.), px(600.)), Controls::new);
        let view = window.root(&mut app).unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut fixture = Self { view, cx };
        fixture.draw();
        fixture
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn bounds(&mut self, selector: &'static str) -> Bounds<Pixels> {
        self.cx.debug_bounds(selector).expect(selector)
    }
    fn click(&mut self, selector: &'static str) {
        let p = self.bounds(selector).center();
        self.cx.simulate_mouse_move(p, None, Modifiers::none());
        self.cx.simulate_click(p, Modifiers::none());
        self.draw();
    }
    fn count(&mut self, i: usize) -> usize {
        self.cx.update(|_, cx| self.view.read(cx).counts[i].get())
    }
    fn focused(&mut self, i: usize) -> bool {
        self.cx
            .update(|window, cx| self.view.read(cx).handles[i].is_focused(window))
    }
    fn appearance(&mut self) -> Entity<UiAppearance> {
        self.cx
            .update(|_, cx| self.view.read(cx).appearance.clone())
    }
}

#[test]
fn buttons_and_icon_buttons_activate_by_pointer_enter_space_but_disabled_do_not() {
    let mut f = Fixture::new();
    for (i, selector) in ["first", "icon", "disabled"].into_iter().enumerate() {
        f.click(selector);
        f.key("enter");
        f.key("space");
        assert_eq!(f.count(i), if i == 2 { 0 } else { 3 });
    }
    f.click("first");
    let before = f.count(0);
    f.key("alt-space");
    f.key("ctrl-enter");
    assert_eq!(f.count(0), before, "modified keys must propagate");
}

#[test]
fn tab_order_shift_tab_focus_border_and_hidden_subtree_recovery() {
    let mut f = Fixture::new();
    for i in 0..3 {
        f.key("tab");
        assert!(f.focused(i));
    }
    f.key("shift-tab");
    assert!(f.focused(1));
    f.key("shift-tab");
    assert!(f.focused(0));
    let bounds = f.bounds("first");
    f.cx.update(|window, cx| {
        let style = f.view.read(cx).appearance.read(cx).snapshot();
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|q| q.bounds == bounds.scale(window.scale_factor())
                    && q.border_color == style.theme.color(Token::BorderFocused))
        );
        f.view.update(cx, |view, cx| {
            view.hide_first = true;
            cx.notify();
        });
    });
    f.draw();
    assert!(f.focused(1));
    f.key("tab");
    assert!(f.focused(2));
}

#[test]
fn actual_bounds_scale_at_12_16_24_while_border_stays_one_dip() {
    let mut f = Fixture::new();
    f.key("tab");
    // The control height step, the mock's 0.75 rem text-button inset (review L26), the tight
    // spacing step and the regular icon step.
    for (font, height, padding, gap, icon) in [
        (12, 21., 9., 3., 12.),
        (14, 24., 10.5, 4., 14.),
        (16, 27., 12., 5., 16.),
        (18, 31., 13.5, 5., 18.),
        (24, 41., 18., 7., 24.),
    ] {
        let appearance = f.appearance();
        f.cx.update(|_, cx| {
            appearance.update(cx, |appearance, cx| {
                appearance.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
            })
        });
        f.draw();
        let button = f.bounds("first");
        let icon_bounds = f.bounds("button-0-icon");
        let label = f.bounds("button-0-label");
        assert!((button.size.height - px(height)).abs() <= px(1.));
        assert_eq!(icon_bounds.size, size(px(icon), px(icon)));
        assert_eq!(icon_bounds.origin.x - button.origin.x, px(padding + 1.));
        assert_eq!(label.origin.x - icon_bounds.right(), px(gap));
        f.cx.update(|window, cx| {
            let quad = window
                .painted_quads()
                .into_iter()
                .find(|q| {
                    q.bounds == button.scale(window.scale_factor())
                        && q.border_color
                            == f.view
                                .read(cx)
                                .appearance
                                .read(cx)
                                .snapshot()
                                .theme
                                .color(Token::BorderFocused)
                })
                .unwrap();
            assert_eq!(quad.border_widths.top, px(1.).scale(window.scale_factor()));
        });
    }
}

#[test]
fn tooltip_keeps_full_mixed_name_and_repaints_when_theme_changes() {
    let mut f = Fixture::new();
    tooltip::take_rendered_tooltips();
    let position = f.bounds("elided").center();
    f.cx.simulate_mouse_move(position, None, Modifiers::none());
    f.draw();
    f.cx.executor().advance_clock(Duration::from_secs(1));
    f.draw();
    assert!(
        f.cx.debug_bounds("tooltip").is_some(),
        "elided label must expose tooltip"
    );
    let appearance = f.appearance();
    let rendered = tooltip::take_rendered_tooltips();
    assert!(!rendered.is_empty());
    assert!(rendered.iter().all(|text| text.as_ref() == MIXED));
    for (mode, theme) in [
        (ThemeMode::Dark, Theme::Dark),
        (ThemeMode::Light, Theme::Light),
    ] {
        f.cx.update(|_, cx| appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx)));
        f.draw();
        let tooltip = f.bounds("tooltip");
        f.cx.update(|window, _| {
            assert!(window.painted_quads().iter().any(|q| q.bounds
                == tooltip.scale(window.scale_factor())
                && q.background == solid_background(theme.color(Token::ElevatedSurfaceBackground))))
        });
    }
}

#[test]
fn actual_elision_preserves_complete_korean_syllables_and_token_text_style() {
    struct Names {
        appearance: Entity<UiAppearance>,
        width: f32,
    }
    impl Render for Names {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().children(
                ["가나다 English", "각나 English", "각 English"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, text)| {
                        div()
                            .w(px(self.width))
                            .h(px(16.))
                            .flex()
                            .child(TruncatedLabel::new(
                                ("name", i),
                                text,
                                self.appearance.clone(),
                            ))
                    }),
            )
        }
    }
    let mut app = TestAppContext::single();
    let window = app.open_window(size(px(300.), px(200.)), |window, cx| Names {
        appearance: cx.new(|cx| {
            UiAppearance::new(
                ThemeMode::Dark,
                FontSize::UI_DEFAULT,
                FontSize::CONTENT_DEFAULT,
                window,
                cx,
            )
        }),
        width: 40.,
    });
    let view = window.root(&mut app).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    let mut shortened = 0;
    for width in [5., 12., 20., 32., 48., 80.] {
        cx.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.width = width;
                cx.notify();
            })
        });
        cx.run_until_parked();
        label_text::take_painted_labels();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let painted = label_text::take_painted_labels();
        assert_eq!(painted.len(), 3);
        for label in painted {
            assert_eq!(label.font_size, FontSize::UI_DEFAULT.px() * 0.875);
            assert_eq!(
                label.line_height,
                FontSize::UI_DEFAULT.px() * 0.875 * label_text::LINE_HEIGHT
            );
            assert_eq!(label.color, Theme::Dark.color(Token::Text));
            assert!(label.bounds.size.width <= px(width));
            if label.painted.is_empty() {
                continue;
            }
            if let Some(prefix) = label.painted.strip_suffix('…') {
                shortened += 1;
                assert!(label.source.starts_with(prefix));
                let boundary = prefix.len();
                let boundaries: &[usize] = match label.source.as_ref() {
                    "가나다 English" => &[0, 3, 6, 9, 10, 11, 12, 13, 14, 15, 16, 17],
                    "각나 English" => &[0, 9, 15, 16, 17, 18, 19, 20, 21, 22, 23],
                    "각 English" => &[0, 6, 7, 8, 9, 10, 11, 12, 13, 14],
                    text => panic!("unexpected source {text}"),
                };
                assert!(
                    boundaries.contains(&boundary),
                    "split syllable in {:?}",
                    label.painted
                );
            } else {
                assert_eq!(label.painted, label.source);
            }
        }
    }
    assert!(shortened > 0);
}

#[test]
fn status_label_rejects_missing_text_and_accepts_explicit_icon_and_words() {
    let mut f = Fixture::new();
    let appearance = f.appearance();
    assert!(StatusLabel::new(" \t", Icon::Info, StatusTone::Info, appearance.clone()).is_err());
    assert!(StatusLabel::new("정보 견본", Icon::Info, StatusTone::Info, appearance).is_ok());
}
