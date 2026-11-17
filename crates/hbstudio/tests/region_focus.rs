// Headless fixture API usage follows crates/hbs_ui/src/tests.rs and the
// Apache-2.0 GPUI test APIs at https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/app/test_context.rs and crates/gpui/src/elements/div.rs.
// See ../NOTICE.md and ../LICENSE-GPUI-APACHE.
// T055 acceptance criterion 12: regression coverage for region-local traversal.
// All input stays inside TestPlatform; no native window or input is used.
#![allow(clippy::expect_used)] // Test assertions intentionally fail on a broken contract.

use gpui::{
    Context, Entity, FocusHandle, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px, size,
};
use hbs_ui::{Button, FocusRegion, UiAppearance, focus_handle, focus_scope};

struct TwoRegions {
    appearance: Entity<UiAppearance>,
    root: FocusHandle,
    regions: [FocusRegion; 2],
    buttons: [FocusHandle; 4],
    visible: [bool; 4],
}

impl TwoRegions {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            appearance: cx.new(|cx| UiAppearance::defaults(window, cx)),
            root: cx.focus_handle(),
            regions: std::array::from_fn(|i| FocusRegion::new(i as isize, cx)),
            buttons: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            visible: [true; 4],
        }
    }
}

impl Render for TwoRegions {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        // The existing window scope and the additive local scope compose.
        let mut root = focus_scope("root", &self.root, style).size_full().flex();
        for region_index in 0..2 {
            let mut content = div().flex().flex_col();
            for local_index in 0..2 {
                let index = region_index * 2 + local_index;
                if !self.visible[index] {
                    continue;
                }
                content = content.child(Button::new(
                    ("button", index),
                    ["A1", "A2", "B1", "B2"][index],
                    &self.buttons[index],
                    self.appearance.clone(),
                ));
            }
            root = root.child(
                self.regions[region_index]
                    .element(("region", region_index), style, content)
                    .w(px(240.))
                    .h_full(),
            );
        }
        root
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

fn focused(view: &Entity<TwoRegions>, cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| {
        view.read(cx)
            .buttons
            .iter()
            .position(|handle| handle.is_focused(window))
    })
}

#[gpui::test]
fn tab_wraps_inside_the_current_region(cx: &mut TestAppContext) {
    let window = cx.open_window(size(px(480.), px(240.)), TwoRegions::new);
    let view = window.root(cx).expect("headless fixture root");
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    draw(&mut cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).buttons[0].clone();
        window.focus(&focus, cx);
    });
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    assert_eq!(focused(&view, &mut cx), Some(1), "A1 -> A2");
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    assert_eq!(
        focused(&view, &mut cx),
        Some(0),
        "T055 #12: A2 -> A1; Tab must not enter region B"
    );
}

#[gpui::test]
fn shift_tab_wraps_inside_the_current_region(cx: &mut TestAppContext) {
    let window = cx.open_window(size(px(480.), px(240.)), TwoRegions::new);
    let view = window.root(cx).expect("headless fixture root");
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    draw(&mut cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).buttons[1].clone();
        window.focus(&focus, cx);
    });
    cx.simulate_keystrokes("shift-tab");
    draw(&mut cx);
    assert_eq!(focused(&view, &mut cx), Some(0), "A2 -> A1");
    cx.simulate_keystrokes("shift-tab");
    draw(&mut cx);
    assert_eq!(
        focused(&view, &mut cx),
        Some(1),
        "T055 #12: A1 -> A2; Shift+Tab must not enter region B"
    );
}

#[gpui::test]
fn dynamic_and_empty_regions_do_not_need_a_copied_handle_list(cx: &mut TestAppContext) {
    let window = cx.open_window(size(px(480.), px(240.)), TwoRegions::new);
    let view = window.root(cx).expect("headless fixture root");
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    draw(&mut cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.visible[1] = false;
            window.focus(&view.buttons[0], cx);
            cx.notify();
        });
    });
    draw(&mut cx);
    for key in ["tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        draw(&mut cx);
        assert_eq!(focused(&view, &mut cx), Some(0));
    }
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            hbs_ui::restore_hidden_focus(
                &view.buttons[0],
                &view.regions[0].focus_handle(),
                window,
                cx,
            );
            view.visible[0] = false;
            cx.notify();
        });
    });
    draw(&mut cx);
    for key in ["tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        draw(&mut cx);
        cx.update(|w, cx| assert!(view.read(cx).regions[0].focus_handle().is_focused(w)));
    }
    cx.update(|_, cx| {
        view.update(cx, |v, cx| {
            v.visible[1] = true;
            cx.notify();
        })
    });
    draw(&mut cx);
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    assert_eq!(focused(&view, &mut cx), Some(1));
}
