//! Gallery page `토글` (package FU-GA): the kit's `Toggle` (package AIC-TGL, `hbs_ui.md`
//! 「꾸러미 AIC-TGL: 토글」) off, on, and disabled in each state, with the line that says why the
//! disabled ones are off. The page keeps the states: a press, `Enter` or `Space` asks it for the
//! other state, and it takes what an enabled toggle asks. The two themes are the toolbar's
//! `light` and `dark`; this page's tests draw it in both.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{AnyView, App, Context, Entity, FocusHandle, SharedString, Window, div, prelude::*, px};
use hbs_ui::{Toggle, UiAppearance, focus_handle, painted_text};

pub(crate) const TITLE: &str = "토글";

/// The page's toggles in Tab order: the name, whether it is enabled, and the state it starts in.
const TOGGLES: [(&str, bool, bool); 4] = [
    ("견본 기능 가", true, false),
    ("견본 기능 나", true, true),
    ("쓸 수 없는 견본 다", false, false),
    ("쓸 수 없는 견본 라", false, true),
];

/// The owner's line beside the disabled toggles: why they are off (`ux.md` 3, "이유와 함께 꺼
/// 둔다"; `hbs_ui.md`, the toggle's 「꺼진 토글」).
const DISABLED_REASON: &str = "다·라: 쓸 수 없음(견본이 꺼 둠) · 누르기와 Enter·Space가 아무도 부르지 않고 모양은 그 상태 그대로";

/// The page's first line.
const HEAD: &str = "상태는 쪽이 지닌다: 토글은 받은 상태를 그리고 누르기·Enter·Space에 다른 상태를 청한다 · 테마는 위의 light와 dark";

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| TogglePage::new(appearance, tab_base, cx))
        .into()
}

/// The toggles' states, their focus handles, and what the page took last.
struct TogglePage {
    appearance: Entity<UiAppearance>,
    focus: [FocusHandle; TOGGLES.len()],
    on: [bool; TOGGLES.len()],
    status: SharedString,
}

impl TogglePage {
    fn new(appearance: Entity<UiAppearance>, tab_base: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            appearance,
            focus: std::array::from_fn(|index| focus_handle(tab_base + index as isize, cx)),
            on: TOGGLES.map(|(_, _, on)| on),
            status: "아직 청한 상태 없음".into(),
        }
    }

    /// The toggle `index` asked for `on`: the page takes it and says so.
    fn asked(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        self.on[index] = on;
        let state = if on { "켜짐" } else { "꺼짐" };
        self.status = format!("{}: {state}을 청함 · 쪽이 받음", TOGGLES[index].0).into();
        cx.notify();
    }
}

impl Render for TogglePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = self.appearance.read(cx).snapshot().metrics;
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .w_full()
            .child(HEAD);
        for (index, (name, enabled, _)) in TOGGLES.into_iter().enumerate() {
            let owner = cx.weak_entity();
            page = page.child(
                div().flex().child(
                    Toggle::new(
                        ("toggle", index),
                        name,
                        self.on[index],
                        &self.focus[index],
                        self.appearance.clone(),
                    )
                    .disabled(!enabled)
                    .on_toggle(move |on, _, cx| {
                        // A page that has gone takes nothing.
                        let _ = owner.update(cx, |page, cx| page.asked(index, on, cx));
                    }),
                ),
            );
        }
        page.child(painted_text(DISABLED_REASON))
            .child(painted_text(self.status.clone()))
    }
}

#[cfg(test)]
// In-memory events and frames only; no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext, size};
    use hbs_ui::theme::ThemeMode;

    /// The selectors of the switches for each toggle in `TOGGLES` order, off then on
    /// (`hbs_ui::toggle_selector`, written by hand).
    const SWITCHES: [(&str, &str); 4] = [
        ("toggle:off:견본 기능 가", "toggle:on:견본 기능 가"),
        ("toggle:off:견본 기능 나", "toggle:on:견본 기능 나"),
        (
            "toggle:off:쓸 수 없는 견본 다",
            "toggle:on:쓸 수 없는 견본 다",
        ),
        (
            "toggle:off:쓸 수 없는 견본 라",
            "toggle:on:쓸 수 없는 견본 라",
        ),
    ];
    /// The painted names of the toggles, for a press (`hbs_ui::text_selector`).
    const NAMES: [&str; 4] = [
        "text:견본 기능 가",
        "text:견본 기능 나",
        "text:쓸 수 없는 견본 다",
        "text:쓸 수 없는 견본 라",
    ];

    fn open(cx: &mut TestAppContext) -> (Entity<TogglePage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TogglePage::new(appearance, 100, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, _| window.activate_window());
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    /// The state the last frame drew for each toggle; it fails when a toggle drew neither state
    /// or both.
    fn drawn(cx: &mut VisualTestContext) -> [bool; 4] {
        SWITCHES.map(|(off, on)| {
            let (off_drawn, on_drawn) = (
                cx.debug_bounds(off).is_some(),
                cx.debug_bounds(on).is_some(),
            );
            assert_ne!(off_drawn, on_drawn, "{off} / {on}");
            on_drawn
        })
    }

    fn status(page: &Entity<TogglePage>, cx: &mut VisualTestContext) -> String {
        cx.update(|_, cx| page.read(cx).status.to_string())
    }

    fn press(index: usize, cx: &mut VisualTestContext) {
        let name = cx.debug_bounds(NAMES[index]).unwrap();
        cx.simulate_click(name.center(), Modifiers::none());
        draw(cx);
    }

    fn key(page: &Entity<TogglePage>, index: usize, key: &str, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let focus = page.read(cx).focus[index].clone();
            window.focus(&focus, cx);
        });
        draw(cx);
        cx.simulate_keystrokes(key);
        draw(cx);
    }

    /// Catches a page that draws another state than it keeps, or another set of toggles, in one
    /// of the themes: in `light` and `dark` the four toggles draw off, on, off and on, and the
    /// reason line of the disabled ones is painted.
    #[gpui::test]
    fn the_toggles_draw_the_states_the_page_keeps_in_both_themes(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        for (mode, theme) in [
            (ThemeMode::Light, "One Light"),
            (ThemeMode::Dark, "One Dark"),
        ] {
            cx.update(|_, cx| {
                let appearance = page.read(cx).appearance.clone();
                appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx));
            });
            draw(&mut cx);
            let name = cx.update(|_, cx| page.read(cx).appearance.read(cx).snapshot().theme.name());
            assert_eq!(name, theme);
            assert_eq!(drawn(&mut cx), [false, true, false, true], "{theme}");
            assert!(
                cx.debug_bounds(
                    "text:다·라: 쓸 수 없음(견본이 꺼 둠) · 누르기와 Enter·Space가 아무도 부르지 않고 모양은 그 상태 그대로"
                )
                .is_some(),
                "{theme}"
            );
        }
    }

    /// Catches a page that does not take the state an enabled toggle asks for (the switch would
    /// not turn over), and disabled toggles that ask (they would turn over too): a press turns
    /// `가` on and a second press off, `Space` and `Enter` turn `나` off and on, and a press,
    /// `Space` and `Enter` leave `다` and `라` as they are and the page's line as it was.
    #[gpui::test]
    fn an_enabled_toggle_asks_the_page_and_a_disabled_one_asks_nothing(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        press(0, &mut cx);
        assert_eq!(drawn(&mut cx), [true, true, false, true]);
        assert_eq!(
            status(&page, &mut cx),
            "견본 기능 가: 켜짐을 청함 · 쪽이 받음"
        );
        press(0, &mut cx);
        assert_eq!(drawn(&mut cx), [false, true, false, true]);
        key(&page, 1, "space", &mut cx);
        assert_eq!(drawn(&mut cx), [false, false, false, true]);
        key(&page, 1, "enter", &mut cx);
        assert_eq!(drawn(&mut cx), [false, true, false, true]);
        let before = status(&page, &mut cx);
        assert_eq!(before, "견본 기능 나: 켜짐을 청함 · 쪽이 받음");
        for index in [2, 3] {
            press(index, &mut cx);
            key(&page, index, "space", &mut cx);
            key(&page, index, "enter", &mut cx);
        }
        assert_eq!(drawn(&mut cx), [false, true, false, true]);
        assert_eq!(status(&page, &mut cx), before);
    }
}
