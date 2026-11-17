// Tab traversal adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/tab_stop.rs
// (Apache-2.0), via task/T009-shell-theme-spike at
// e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8, spikes/shell/src/shell.rs.
// See ../NOTICE.md. No native input is synthesized.
use crate::{UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{App, Div, ElementId, FocusHandle, Stateful, Window, div, prelude::*, px};

pub fn focus_handle(tab_index: isize, cx: &mut App) -> FocusHandle {
    cx.focus_handle().tab_index(tab_index).tab_stop(true)
}

/// Wrap the window content once. Tab order is the visible handles' tab_index.
pub fn focus_scope(id: impl Into<ElementId>, focus: &FocusHandle, style: UiStyle) -> Stateful<Div> {
    div()
        .id(id)
        .track_focus(focus)
        .font_family(FONT_FAMILY)
        .text_size(px(style.metrics.ui_font_size()))
        .text_color(style.theme.color(Token::Text))
        .on_key_down(|event, window, cx| {
            let modifiers = event.keystroke.modifiers;
            if event.keystroke.key == "tab"
                && !modifiers.control
                && !modifiers.alt
                && !modifiers.platform
                && !modifiers.function
            {
                if modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
        })
}

/// Call before removing a subtree, with the handle tracking that subtree.
pub fn restore_hidden_focus(
    hidden: &FocusHandle,
    destination: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    if hidden.contains_focused(window, cx) {
        window.focus(destination, cx);
    }
}
