// Tab traversal adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/tab_stop.rs
// (Apache-2.0), via task/T009-shell-theme-spike at
// e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8, spikes/shell/src/shell.rs.
// See ../NOTICE.md. No native input is synthesized.
// FocusRegion also uses crates/gpui/src/window.rs and elements/canvas.rs at
// the same pinned commit (Apache-2.0) for a layout-neutral focus outline.
use crate::{UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, BorderStyle, Div, ElementId, FocusHandle, Stateful, Window, canvas, div, prelude::*, px,
    quad,
};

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
                let reverse = modifiers.shift;
                crate::text_input::after_composition(window, cx, move |window, cx| {
                    if reverse {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                });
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

/// A local Tab cycle over the children rendered in the current frame. The two
/// internal boundary stops are ordered outside a nested content group, so even
/// dynamically added controls need not expose their handles to the parent.
#[derive(Clone)]
pub struct FocusRegion {
    order: isize,
    focus: FocusHandle,
    before: FocusHandle,
    after: FocusHandle,
}

impl FocusRegion {
    pub fn new(order: isize, cx: &mut App) -> Self {
        Self {
            order,
            focus: cx.focus_handle(),
            before: focus_handle(-1, cx),
            after: focus_handle(1, cx),
        }
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// Children may consume Tab themselves (for example an open menu). An empty
    /// region keeps focus on its visible container. Modified Tab propagates.
    pub fn element(
        &self,
        id: impl Into<ElementId>,
        style: UiStyle,
        content: impl IntoElement,
    ) -> Stateful<Div> {
        let region = self.clone();
        let painted_focus = self.focus.clone();
        div()
            .id(id)
            .relative()
            .track_focus(&self.focus)
            .tab_index(self.order)
            .tab_stop(false)
            .tab_group()
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::Text))
            .on_key_down(move |event, window, cx| {
                let m = event.keystroke.modifiers;
                if event.keystroke.key != "tab" || m.control || m.alt || m.platform || m.function {
                    return;
                }
                let reverse = m.shift;
                let region = region.clone();
                crate::text_input::after_composition(window, cx, move |window, cx| {
                    if region.focus.is_focused(window) {
                        window.focus(
                            if reverse {
                                &region.after
                            } else {
                                &region.before
                            },
                            cx,
                        );
                    }
                    if reverse {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    if region.before.is_focused(window) || region.after.is_focused(window) {
                        window.focus(
                            if reverse {
                                &region.after
                            } else {
                                &region.before
                            },
                            cx,
                        );
                        if reverse {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    }
                    if region.before.is_focused(window) || region.after.is_focused(window) {
                        window.focus(&region.focus, cx);
                    }
                });
                cx.stop_propagation();
            })
            .child(div().track_focus(&self.before).size_0())
            .child(div().tab_group().size_full().child(content))
            .child(div().track_focus(&self.after).size_0())
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        // Paint an inset focus outline without taking space away from
                        // fixed-height controls (for example a two-rem status row).
                        window.paint_quad(quad(
                            bounds,
                            px(0.),
                            style.theme.color(Token::GhostBackground),
                            px(style.metrics.line()),
                            style.theme.color(
                                if window.last_input_was_keyboard()
                                    && painted_focus.contains_focused(window, cx)
                                {
                                    Token::BorderFocused
                                } else {
                                    Token::BorderTransparent
                                },
                            ),
                            BorderStyle::Solid,
                        ));
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}
