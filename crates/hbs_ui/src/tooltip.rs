// Tooltip/ellipsis primitive usage adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/elements/div.rs
// (Apache-2.0), via task/T009-shell-theme-spike at
// e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8, spikes/shell/src/shell.rs.
// See ../NOTICE.md.
use crate::{UiAppearance, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, Context, ElementId, Entity, IntoElement, Render, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

pub struct Tooltip {
    text: SharedString,
    appearance: Entity<UiAppearance>,
}

impl Tooltip {
    pub fn new(
        text: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            text: text.into(),
            appearance,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        #[cfg(test)]
        RENDERED_TOOLTIPS.with(|texts| texts.borrow_mut().push(self.text.clone()));
        div()
            .id("tooltip")
            .debug_selector(|| "tooltip".into())
            .max_w(px(style.metrics.tooltip_max_width()))
            .p(px(style.metrics.padding()))
            .rounded(px(style.metrics.radius()))
            .border(px(style.metrics.line()))
            .border_color(style.theme.color(Token::Border))
            .bg(style.theme.color(Token::ElevatedSurfaceBackground))
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::Text))
            .child(self.text.clone())
    }
}

/// The original string reaches GPUI unchanged; only its shaped display is elided.
#[derive(IntoElement)]
pub struct TruncatedLabel {
    id: ElementId,
    text: SharedString,
    appearance: Entity<UiAppearance>,
    content: bool,
    color: Token,
}

impl TruncatedLabel {
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            appearance,
            content: false,
            color: Token::Text,
        }
    }

    pub fn content_style(mut self, content: bool) -> Self {
        self.content = content;
        self
    }

    pub fn color(mut self, color: Token) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for TruncatedLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let full = self.text.clone();
        let appearance = self.appearance;
        div()
            .id(self.id)
            .min_w_0()
            .flex_1()
            .flex()
            .overflow_hidden()
            .font_family(FONT_FAMILY)
            .text_size(px(if self.content {
                style.metrics.content_font_size()
            } else {
                style.metrics.ui_font_size()
            }))
            .tooltip(move |_, cx| {
                cx.new(|cx| Tooltip::new(full.clone(), appearance.clone(), cx))
                    .into()
            })
            .child(crate::label_text::elided_text(
                self.text,
                style,
                self.content,
                self.color,
            ))
    }
}

#[cfg(test)]
thread_local! {
    static RENDERED_TOOLTIPS: std::cell::RefCell<Vec<SharedString>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(crate) fn take_rendered_tooltips() -> Vec<SharedString> {
    RENDERED_TOOLTIPS.with(|texts| std::mem::take(&mut *texts.borrow_mut()))
}
