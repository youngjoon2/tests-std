//! Shared dialog chrome. The caller owns form state, button availability and cancellation.
use crate::{UiStyle, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    AnyElement, App, FontWeight, IntoElement, Modifiers, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};
use std::rc::Rc;

type Cancel = Rc<dyn Fn(&mut Window, &mut App)>;

/// A titled form with a dismiss control, a padded body and separate footer controls.
#[derive(IntoElement)]
pub struct DialogFrame {
    style: UiStyle,
    title: SharedString,
    body: AnyElement,
    status: Option<SharedString>,
    left: Vec<AnyElement>,
    right: Vec<AnyElement>,
    cancel: Cancel,
    standalone: bool,
}

impl DialogFrame {
    pub fn new(
        style: UiStyle,
        title: impl Into<SharedString>,
        body: impl IntoElement,
        on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            style,
            title: title.into(),
            body: body.into_any_element(),
            status: None,
            left: Vec::new(),
            right: Vec::new(),
            cancel: Rc::new(on_cancel),
            standalone: false,
        }
    }

    /// A separately sized window owns its shortcuts, scrolling and body padding.
    pub fn standalone(mut self) -> Self {
        self.standalone = true;
        self
    }

    pub fn status(mut self, text: impl Into<SharedString>) -> Self {
        self.status = Some(text.into());
        self
    }

    pub fn left(mut self, element: impl IntoElement) -> Self {
        self.left.push(element.into_any_element());
        self
    }

    pub fn right(mut self, element: impl IntoElement) -> Self {
        self.right.push(element.into_any_element());
        self
    }
}

impl RenderOnce for DialogFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let metrics = self.style.metrics;
        let theme = self.style.theme;
        let cancel = self.cancel;
        let click = cancel.clone();
        let style = self.style;
        let close_tip = if self.standalone {
            style.language.label("Close", "닫기")
        } else {
            style.language.label("Close  Esc", "닫기  Esc")
        };
        let side = px(metrics.rem_pixels(1.15));
        let gutter = px(metrics.rem_pixels(0.5));
        div()
            .id("dialog-frame")
            .flex()
            .flex_col()
            .when(self.standalone, |frame| frame.size_full())
            .max_h_full()
            .min_h_0()
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            .text_color(theme.color(Token::Text))
            .on_key_down(move |event, window, cx| {
                if !self.standalone
                    && event.keystroke.key == "escape"
                    && event.keystroke.modifiers == Modifiers::default()
                {
                    if !event.is_held {
                        cancel(window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .debug_selector(|| "dialog-header".into())
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_between()
                    .gap(gutter)
                    .px(side)
                    .h(px(metrics.rem_pixels(2.3)))
                    .border_b_1()
                    .border_color(theme.color(Token::BorderVariant))
                    .child(crate::painted_text(self.title).font_weight(FontWeight::SEMIBOLD))
                    .child(
                        div()
                            .id("dialog-dismiss")
                            .debug_selector(|| "dialog-dismiss".into())
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(metrics.button_height()))
                            .tooltip(move |_, cx| {
                                cx.new(|_| crate::tooltip::StyledTooltip(style, close_tip.into()))
                                    .into()
                            })
                            .text_color(theme.color(Token::TextMuted))
                            .cursor_pointer()
                            .hover(|d| d.bg(theme.color(Token::GhostHover)))
                            .on_click(move |_, window, cx| {
                                click(window, cx);
                                cx.stop_propagation();
                            })
                            .child(Icon::Close.draw(theme, Token::TextMuted, metrics)),
                    ),
            )
            .child(
                div()
                    .debug_selector(|| "dialog-body".into())
                    .min_h_0()
                    .flex_shrink(1.)
                    .when(self.standalone, |body| body.flex_1().flex().flex_col())
                    .when(!self.standalone, |body| {
                        body.px(side).py(px(metrics.rem_pixels(1.)))
                    })
                    .child(self.body),
            )
            .child(
                div()
                    .debug_selector(|| "dialog-footer".into())
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(gutter)
                    .px(side)
                    .py(gutter)
                    .border_t_1()
                    .border_color(theme.color(Token::BorderVariant))
                    .children(self.status.map(|text| {
                        crate::painted_text(text)
                            .text_color(theme.color(Token::TextMuted))
                            .text_size(px(metrics.secondary_size()))
                    }))
                    .children(self.left)
                    .child(div().flex_1().min_w_0())
                    .children(self.right),
            )
    }
}
