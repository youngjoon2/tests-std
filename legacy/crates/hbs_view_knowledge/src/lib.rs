//! A shell status factory-compatible view. No IO or global key bindings.
mod presentation;
use gpui::{
    Anchor, Bounds, Context, Entity, FocusHandle, IntoElement, Pixels, Render, ScrollHandle,
    Window, anchored, canvas, deferred, div, prelude::*, px,
};
use hbs_project::knowledge::KnowledgeSupply;
use hbs_ui::{Button, UiAppearance, focus_handle, icons::Icon, metrics::FONT_FAMILY, theme::Token};
pub use presentation::KnowledgePresentation;
use std::{cell::Cell, rc::Rc};

pub struct KnowledgeStatus {
    supply: Entity<KnowledgeSupply>,
    appearance: Entity<UiAppearance>,
    presentation: KnowledgePresentation,
    details_focus: FocusHandle,
    reload_focus: FocusHandle,
    popup_focus: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: ScrollHandle,
    open: bool,
    #[cfg(test)]
    painted: Option<KnowledgePresentation>,
}
impl KnowledgeStatus {
    pub fn new(
        supply: Entity<KnowledgeSupply>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&supply, |this, _, cx| {
            this.presentation = KnowledgePresentation::new(this.supply.read(cx).snapshot());
            cx.notify();
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let presentation = KnowledgePresentation::new(supply.read(cx).snapshot());
        Self {
            supply,
            appearance,
            presentation,
            details_focus: focus_handle(0, cx),
            reload_focus: focus_handle(1, cx),
            popup_focus: cx.focus_handle(),
            bounds: Rc::new(Cell::new(None)),
            scroll: ScrollHandle::new(),
            open: false,
            #[cfg(test)]
            painted: None,
        }
    }
    pub fn presentation(&self) -> &KnowledgePresentation {
        &self.presentation
    }
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        window.focus(&self.details_focus, cx);
        cx.notify();
    }
}
impl Render for KnowledgeStatus {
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
            "knowledge-details",
            self.presentation.summary.clone(),
            &self.details_focus,
            self.appearance.clone(),
        )
        .icon(self.presentation.icon)
        .selected(self.open)
        .on_activate(move |window, cx| {
            if let Some(view) = weak.upgrade() {
                view.update(cx, |this, cx| {
                    if this.open {
                        this.close(window, cx);
                    } else {
                        this.open = true;
                        window.focus(&this.popup_focus, cx);
                        cx.notify();
                    }
                });
            }
        });
        let supply = self.supply.clone();
        let reload = Button::new(
            "knowledge-reload",
            self.presentation.reload_reason.clone(),
            &self.reload_focus,
            self.appearance.clone(),
        )
        .icon(Icon::Next)
        .disabled(!self.presentation.reload_enabled)
        .on_activate(move |_, cx| {
            // A concurrent path/workspace notification is rechecked by the model.
            let _ = supply.update(cx, |s, cx| s.reload(cx));
        });
        let bounds = self.bounds.clone();
        let mut root = div()
            .id("knowledge-status")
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
            .child(details)
            .child(reload);
        if self.open {
            // This detail pane is bounded by the window, scrollable by mouse and
            // keyboard. The shell status strip itself stays one row tall.
            let width = (f32::from(window.viewport_size().width) - metrics.space() * 2.)
                .clamp(0., metrics.ui_font_size() * 40.);
            let height = (f32::from(window.viewport_size().height)
                - metrics.button_height()
                - metrics.space() * 2.)
                .clamp(0., metrics.ui_font_size() * 22.);
            let scroll = self.scroll.clone();
            let popup = div()
                .id("knowledge-popup")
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
                            .is_some_and(|b| b.contains(&event.position))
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
