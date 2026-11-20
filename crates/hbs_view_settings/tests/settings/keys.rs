//! The keys of the settings window (49.9; reference 3.2; `ux.md` 11 "키").

use std::cell::Cell;

use super::*;
use gpui::{
    App, EntityInputHandler, FocusHandle, Focusable, IntoElement, Render, TestAppContext, Window,
    div, prelude::*,
};
use hbs_view_settings::{Close, FocusSearch, SettingsView, SettingsViewEvent};
use hbs_workspace::SettingKey;

use crate::support::{SettingsHarness, WINDOW};

/// Catches `ctrl-f` that does not reach the search field from a control, and `escape` or
/// `ctrl-w` that do not ask for the window to close.
#[gpui::test]
fn ctrl_f_searches_and_escape_and_ctrl_w_ask_to_close(cx: &mut TestAppContext) {
    let widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    let search = h.view_focus();
    focus_part(&mut h, SettingKey::ClaudePath, Part::Control);
    assert!(!h.is_focused(&search));
    assert!(widgets.any_focused(&mut h));
    assert!(!h.key("ctrl-f"));
    assert!(h.is_focused(&search));
    assert_eq!(events.take(), []);
    assert!(!h.key("escape"));
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    assert!(!h.key("ctrl-w"));
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    // From a button as well.
    focus_part(&mut h, SettingKey::ClaudePath, Part::Reset);
    assert!(!widgets.any_focused(&mut h));
    assert!(!h.key("escape"));
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    h.finish();
}

/// Catches `escape` that closes the window while the theme mode's list is open (the kit's
/// "Escape, 열림: 목록만 닫음").
#[gpui::test]
fn escape_with_the_mode_list_open_closes_only_the_list(cx: &mut TestAppContext) {
    let widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    focus_part(&mut h, SettingKey::ThemeMode, Part::Control);
    h.key("down");
    assert!(widgets.list_open(&mut h));
    h.key("escape");
    assert!(!widgets.list_open(&mut h));
    assert_eq!(events.take(), []);
    h.key("escape");
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    // `ctrl-w` closes the window with the list open as well.
    h.key("down");
    assert!(widgets.list_open(&mut h));
    h.key("ctrl-w");
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    h.finish();
}

/// Catches a key of the window that acts while an input method composes in the search field
/// or a path field (the kit's protection, 49.9).
#[gpui::test]
fn the_keys_do_nothing_while_hangul_is_composed(cx: &mut TestAppContext) {
    let widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    let search = h.view_focus();
    let search_input = widgets.search(&mut h);
    focus_part(&mut h, SettingKey::ClaudePath, Part::Control);
    let path_input = widgets.focused(&mut h);
    for input in [path_input, search_input] {
        let handle = h.read(|_, cx| input.read(cx).focus_handle(cx));
        h.focus(&handle);
        h.cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "ㅎ", Some(1..1), window, cx)
            })
        });
        h.draw();
        for key in ["ctrl-f", "escape", "ctrl-w"] {
            h.key(key);
            assert!(h.is_focused(&handle), "{key}");
            assert_eq!(events.take(), [], "{key}");
        }
        h.cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "한", window, cx)
            })
        });
        h.draw();
        assert!(h.read(|_, cx| input.read(cx).composition().is_none()));
    }
    // The input method committed: the keys act again.
    assert!(h.is_focused(&search));
    h.key("escape");
    assert_eq!(events.take(), [SettingsViewEvent::CloseRequested]);
    h.finish();
}

/// A window like the main one: a root with the shell's key context that takes the settings
/// window's actions and counts them.
struct Other {
    focus: FocusHandle,
    acted: Rc<Cell<usize>>,
}

impl Focusable for Other {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Other {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .key_context("Shell")
            .track_focus(&self.focus)
            .size_full()
            .on_action(cx.listener(|this, _: &Close, _, _| this.acted.set(this.acted.get() + 1)))
            .on_action(
                cx.listener(|this, _: &FocusSearch, _, _| this.acted.set(this.acted.get() + 1)),
            )
    }
}

/// Catches keys of the settings window bound without its context, or in the main window's:
/// in a window with the shell's context they dispatch no action of the settings window.
#[gpui::test]
fn the_keys_are_bound_only_in_the_settings_window(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    let acted = Rc::new(Cell::new(0));
    let counted = Rc::clone(&acted);
    let other = h.cx.cx.open_window(WINDOW, |_, cx| Other {
        focus: cx.focus_handle(),
        acted: counted,
    });
    let mut other_cx = gpui::VisualTestContext::from_window(other.into(), &h.cx.cx);
    other_cx.update(|window, cx| {
        window.activate_window();
        let root = window.root::<Other>().flatten().unwrap();
        let handle = root.read(cx).focus.clone();
        window.focus(&handle, cx);
    });
    other_cx.update(|window, cx| window.draw(cx).clear(cx));
    for key in ["escape", "ctrl-w", "ctrl-f"] {
        other_cx.simulate_keystrokes(key);
    }
    other_cx.run_until_parked();
    assert_eq!(acted.get(), 0);
    assert_eq!(events.take(), []);
    h.finish();
}
