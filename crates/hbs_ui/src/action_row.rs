use crate::{Tooltip, UiAppearance, theme::Token};
use gpui::{
    App, Div, ElementId, Entity, FocusHandle, MouseButton, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

/// A full-width action or navigation row. Owners supply the columns and handle availability
/// at activation, so a temporarily unavailable action can still explain its refusal.
pub fn action_row(
    id: impl Into<ElementId>,
    focus: &FocusHandle,
    appearance: Entity<UiAppearance>,
    tooltip: SharedString,
    available: bool,
    cx: &App,
    activate: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let style = appearance.read(cx).snapshot();
    let theme = style.theme;
    let focus = focus.clone();
    let click = Rc::new(activate);
    let key = click.clone();
    div()
        .id(id)
        .track_focus(&focus)
        .flex()
        .items_center()
        .w_full()
        .min_w_0()
        .min_h(px(style.metrics.row_height()))
        .px(px(style.metrics.padding()))
        .gap(style.metrics.gap(crate::metrics::Space::Gap))
        .relative()
        .border_1()
        .border_color(theme.color(Token::BorderTransparent))
        .when(available, |row| {
            row.cursor_pointer()
                .hover(move |s| s.bg(theme.color(Token::GhostHover)))
        })
        .focus_visible(move |s| s.border_color(theme.color(Token::BorderFocused)))
        .tooltip(move |_, cx| {
            cx.new(|cx| Tooltip::new(tooltip.clone(), appearance.clone(), cx))
                .into()
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.focus(&focus, cx)
        })
        .on_click(move |_, window, cx| {
            click(window, cx);
            cx.stop_propagation();
        })
        .on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers == gpui::Modifiers::none()
                && matches!(event.keystroke.key.as_str(), "enter" | "space")
            {
                if !event.is_held {
                    key(window, cx);
                }
                cx.stop_propagation();
            }
        })
}
