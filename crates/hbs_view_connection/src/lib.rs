//! Explicit connection controls for a shell status item. No global key bindings.
mod presentation;

use gpui::{
    Anchor, Bounds, Context, Entity, FocusHandle, IntoElement, Pixels, Render, ScrollHandle,
    Window, anchored, canvas, deferred, div, prelude::*, px,
};
use hbs_project::connection::{ConnectionAction, ConnectionService};
use hbs_ui::{Button, UiAppearance, focus_handle, metrics::FONT_FAMILY, theme::Token};
pub use presentation::ConnectionPresentation;
use std::{cell::Cell, rc::Rc};

pub struct ConnectionStatusView {
    connection: Entity<ConnectionService>,
    appearance: Entity<UiAppearance>,
    presentation: ConnectionPresentation,
    rejection: Option<String>,
    details_focus: FocusHandle,
    connect_focus: FocusHandle,
    disconnect_focus: FocusHandle,
    popup_focus: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: ScrollHandle,
    open: bool,
    #[cfg(test)]
    painted: Option<ConnectionPresentation>,
}

impl ConnectionStatusView {
    /// The caller keeps the service alive independently of this view.
    pub fn new(
        connection: Entity<ConnectionService>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&connection, |this, _, cx| this.refresh(cx))
            .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let presentation = ConnectionPresentation::new(connection.read(cx).snapshot(), None);
        Self {
            connection,
            appearance,
            presentation,
            rejection: None,
            details_focus: focus_handle(2, cx),
            connect_focus: focus_handle(0, cx),
            disconnect_focus: focus_handle(1, cx),
            popup_focus: cx.focus_handle(),
            bounds: Rc::new(Cell::new(None)),
            scroll: ScrollHandle::new(),
            open: false,
            #[cfg(test)]
            painted: None,
        }
    }

    pub fn presentation(&self) -> &ConnectionPresentation {
        &self.presentation
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.presentation = ConnectionPresentation::new(
            self.connection.read(cx).snapshot(),
            self.rejection.as_deref(),
        );
        cx.notify();
    }

    fn request(&mut self, action: ConnectionAction, cx: &mut Context<Self>) {
        // Only button activation reaches this method. The model rechecks current
        // conditions even when a notification raced the already-painted button.
        let result = self.connection.update(cx, |connection, cx| match action {
            ConnectionAction::Connect => connection.connect(cx),
            ConnectionAction::Disconnect => connection.disconnect(cx),
        });
        self.rejection = result.err().map(|reason| reason.to_string());
        self.refresh(cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        window.focus(&self.details_focus, cx);
        cx.notify();
    }
}

impl Render for ConnectionStatusView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        #[cfg(test)]
        {
            self.painted = Some(self.presentation.clone());
        }
        let weak = cx.weak_entity();
        let details = Button::new(
            "connection-details",
            self.presentation.summary.clone(),
            &self.details_focus,
            self.appearance.clone(),
        )
        .icon(self.presentation.icon)
        .selected(self.open)
        .on_activate(move |window, cx| {
            let _ = weak.update(cx, |this, cx| {
                if this.open {
                    this.close(window, cx);
                } else {
                    this.open = true;
                    window.focus(&this.popup_focus, cx);
                    cx.notify();
                }
            });
        });
        let weak = cx.weak_entity();
        let connect = Button::new(
            "connection-connect",
            self.presentation.connect_label.clone(),
            &self.connect_focus,
            self.appearance.clone(),
        )
        .disabled(!self.presentation.connect_enabled)
        .on_activate(move |_, cx| {
            let _ = weak.update(cx, |this, cx| this.request(ConnectionAction::Connect, cx));
        });
        let weak = cx.weak_entity();
        let disconnect = Button::new(
            "connection-disconnect",
            "끊기",
            &self.disconnect_focus,
            self.appearance.clone(),
        )
        .disabled(!self.presentation.disconnect_enabled)
        .on_activate(move |_, cx| {
            let _ = weak.update(cx, |this, cx| {
                this.request(ConnectionAction::Disconnect, cx)
            });
        });
        let bounds = self.bounds.clone();
        let mut root = div()
            .id("connection-status")
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(metrics.space()))
            .child(
                canvas(move |rect, _, _| bounds.set(Some(rect)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            // The shell reveals an oversized status item from its left edge.
            // Keep both actions before an arbitrarily long reason or path.
            .child(connect)
            .child(disconnect)
            .child(details);
        if self.open {
            // The popup is an overlay. It cannot increase the status row height.
            let width = (f32::from(window.viewport_size().width) - metrics.space() * 2.)
                .clamp(0., metrics.ui_font_size() * 40.);
            let height = (f32::from(window.viewport_size().height)
                - metrics.button_height()
                - metrics.space() * 2.)
                .clamp(0., metrics.ui_font_size() * 22.);
            let scroll = self.scroll.clone();
            let popup = div()
                .id("connection-popup")
                .occlude()
                .track_focus(&self.popup_focus)
                .w(px(width))
                .h(px(height))
                .p(px(metrics.padding()))
                .border(px(metrics.line()))
                .border_color(theme.color(Token::Border))
                .bg(theme.color(Token::ElevatedSurfaceBackground))
                .font_family(FONT_FAMILY)
                .text_size(px(metrics.ui_font_size()))
                .text_color(theme.color(Token::Text))
                .overflow_scroll()
                .track_scroll(&self.scroll)
                .on_key_down(
                    cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                        let modifiers = event.keystroke.modifiers;
                        if modifiers.control
                            || modifiers.alt
                            || modifiers.platform
                            || modifiers.function
                            || modifiers.shift
                        {
                            return;
                        }
                        let mut offset = scroll.offset();
                        match event.keystroke.key.as_str() {
                            "escape" | "tab" => this.close(window, cx),
                            "down" => offset.y -= px(metrics.row_height()),
                            "up" => offset.y += px(metrics.row_height()),
                            "right" => offset.x -= px(metrics.row_height()),
                            "left" => offset.x += px(metrics.row_height()),
                            "pagedown" => offset.y -= px(height),
                            "pageup" => offset.y += px(height),
                            "home" => offset = gpui::point(px(0.), px(0.)),
                            _ => return,
                        }
                        scroll.set_offset(offset);
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_down_out(
                    cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                        if !this
                            .bounds
                            .get()
                            .is_some_and(|bounds| bounds.contains(&event.position))
                        {
                            this.close(window, cx);
                            cx.stop_propagation();
                        }
                    }),
                )
                .child(div().child(self.presentation.details.clone()));
            let mut anchor = anchored()
                .anchor(Anchor::BottomLeft)
                .snap_to_window_with_margin(px(metrics.space()));
            if let Some(bounds) = self.bounds.get() {
                anchor = anchor.attach(bounds, Anchor::TopLeft);
            }
            root = root.child(deferred(anchor.child(popup)).priority(1));
        }
        root
    }
}

#[cfg(test)]
mod tests;
