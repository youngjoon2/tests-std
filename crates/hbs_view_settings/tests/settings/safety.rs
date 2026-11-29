//! The window's safety button `안전 상태로` (package FX-SAFE3): drawn when the assembly says the
//! main window's status bar draws its own, with or without the bench's state words; drawn off
//! with its reason; a press asks the assembly.

use gpui::{Modifiers, TestAppContext};
use hbs_view_settings::{SettingsView, SettingsViewEvent};

use crate::support::SettingsHarness;

/// The button's label.
const SAFE: &str = "settings-bench-safe-label";
/// The bench's state words beside it.
const WORDS: &str = "bench-status-무장됨";
/// The button drawn off with a reason.
const OFF: &str = "settings-bench-safe-unavailable:쓸 수 없음(통전 기록부를 읽지 못함: 예시)";

/// Whether the window, drawn once more, has `selector`.
fn drawn(h: &mut SettingsHarness, selector: &'static str) -> bool {
    h.draw();
    h.cx.debug_bounds(selector).is_some()
}

/// Catches a button drawn by the bench's state words instead of the status bar's condition
/// (none without words, one beside any words), a button drawn enabled while it has a reason, a
/// press that does not ask the assembly, and focus left on the button once it is gone. Before
/// FX-SAFE3 the button was drawn exactly when there were state words.
#[gpui::test]
fn the_safety_button_is_drawn_by_the_status_bars_condition_and_asks(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    assert!(!drawn(&mut h, SAFE));
    // Offered without state words.
    h.update(|v, window, cx| v.set_safety_drawn(true, window, cx));
    assert!(drawn(&mut h, SAFE) && !drawn(&mut h, WORDS));
    let at = h.cx.debug_bounds(SAFE).unwrap();
    h.cx.simulate_click(at.center(), Modifiers::none());
    h.draw();
    assert_eq!(events.take(), [SettingsViewEvent::MakeSafe]);
    // Off with its reason, and a press still asks: the assembly says why nothing went.
    h.update(|v, _, cx| v.set_safety_unavailable(Some("통전 기록부를 읽지 못함: 예시".into()), cx));
    assert!(drawn(&mut h, OFF));
    h.cx.simulate_click(at.center(), Modifiers::none());
    h.draw();
    assert_eq!(events.take(), [SettingsViewEvent::MakeSafe]);
    // Taken away while it has focus: focus goes to the search field.
    let search = h.view_focus();
    assert!(!h.is_focused(&search));
    h.update(|v, window, cx| v.set_safety_drawn(false, window, cx));
    assert!(!drawn(&mut h, SAFE));
    assert!(h.is_focused(&search));
    // State words alone draw no button.
    h.update(|v, _, cx| v.set_bench_status(Some("무장됨".into()), cx));
    assert!(drawn(&mut h, WORDS) && !drawn(&mut h, SAFE));
    h.update(|v, window, cx| v.set_safety_drawn(true, window, cx));
    assert!(drawn(&mut h, WORDS) && drawn(&mut h, SAFE));
    h.finish();
}

/// The footer's actual value has the same secondary type role as its caption on both sides
/// of a language change. A body-size StatusLabel would make the shaped value wider.
#[gpui::test]
fn the_footer_paints_the_bench_state_at_secondary_size(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    for (language, text, base) in [
        (hbs_ui::UiLanguage::English, "Disconnected", 14),
        (hbs_ui::UiLanguage::Korean, "연결 안 됨", 18),
    ] {
        let appearance = h.appearance.clone();
        h.update(|view, _, cx| {
            appearance.update(cx, |look, cx| look.set_language(language, cx));
            view.set_bench_status(Some(text.into()), cx);
        });
        h.fonts(base, 14);
        h.draw();
        let selector = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        let drawn = h.cx.debug_bounds(selector).expect("visible bench state");
        let size = gpui::px(h.style().metrics.secondary_size());
        let expected = h.cx.update(|w, _| {
            w.text_system()
                .shape_line(
                    text.into(),
                    size,
                    &[gpui::TextRun {
                        len: text.len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width()
        });
        assert!(
            (drawn.size.width - expected).abs() <= gpui::px(1.),
            "{language:?}: drawn {drawn:?}, expected {expected:?}"
        );
    }
    h.finish();
}
