// Tooltip/ellipsis primitive usage adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/elements/div.rs
// (Apache-2.0), via task/T009-shell-theme-spike at
// e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8, spikes/shell/src/shell.rs.
// See ../NOTICE.md.
use crate::{UiAppearance, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, Context, ElementId, Entity, FontWeight, IntoElement, Render, RenderOnce, SharedString,
    Window, div, prelude::*, px,
};

pub struct Tooltip {
    text: SharedString,
    /// The English text of a product tooltip; `None` when the text is the same in both
    /// languages (a file name, a user's label).
    english: Option<SharedString>,
    appearance: Entity<UiAppearance>,
}

impl Tooltip {
    /// A tooltip whose text is the same in both languages: a user's or a pack's words.
    pub fn new(
        text: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            text: text.into(),
            english: None,
            appearance,
        }
    }

    /// A product tooltip in both languages. An open tooltip follows a change of the window's
    /// language, since it renders the half of the language it draws with.
    pub fn localized(
        english: impl Into<SharedString>,
        korean: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut tooltip = Self::new(korean, appearance, cx);
        tooltip.english = Some(english.into());
        tooltip
    }

    /// The text drawn in `language`.
    pub fn text_in(&self, language: crate::UiLanguage) -> &str {
        match (language, &self.english) {
            (crate::UiLanguage::English, Some(english)) => english,
            _ => &self.text,
        }
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let text = match (style.language, &self.english) {
            (crate::UiLanguage::English, Some(english)) => english.clone(),
            _ => self.text.clone(),
        };
        #[cfg(test)]
        RENDERED_TOOLTIPS.with(|texts| texts.borrow_mut().push(text.clone()));
        tooltip_surface(style, text)
    }
}

/// A tooltip for lightweight controls that are given a window style snapshot.
pub(crate) struct StyledTooltip(pub(crate) crate::UiStyle, pub(crate) SharedString);
impl Render for StyledTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tooltip_surface(self.0, self.1.clone())
    }
}

fn tooltip_surface(style: crate::UiStyle, text: SharedString) -> impl IntoElement {
    style
        .floating(div())
        .id("tooltip")
        .debug_selector(|| "tooltip".into())
        .max_w(px(style.metrics.tooltip_max_width()))
        .p(px(style.metrics.padding()))
        .border(px(style.metrics.line()))
        .border_color(style.theme.color(Token::Border))
        .bg(style.theme.color(Token::ElevatedSurfaceBackground))
        .font_family(FONT_FAMILY)
        .text_size(px(style.metrics.ui_font_size()))
        .text_color(style.theme.color(Token::Text))
        .child(crate::painted_text(text))
}

/// The original string reaches GPUI unchanged; only its shaped display is elided.
#[derive(IntoElement)]
pub struct TruncatedLabel {
    id: ElementId,
    text: SharedString,
    appearance: Entity<UiAppearance>,
    role: crate::label_text::LabelRole,
    weight: Option<FontWeight>,
    ink: crate::label_text::LabelInk,
    full_text: Option<SharedString>,
    color: Token,
    line: f32,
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
            role: crate::label_text::LabelRole::Body,
            weight: None,
            ink: crate::label_text::LabelInk::Plain,
            full_text: None,
            color: Token::Text,
            line: crate::label_text::LINE_HEIGHT,
        }
    }

    /// The tighter line box of two labels stacked in one row as the mock stacks a Timeline
    /// role's name and its device word ([`crate::metrics::STACKED_LABEL_LINE_HEIGHT`], package
    /// FU3-KIT K3). Every other label keeps the mock's 1.4 em.
    pub fn stacked(mut self) -> Self {
        self.line = crate::label_text::STACKED_LINE_HEIGHT;
        self
    }

    pub fn content_style(mut self, content: bool) -> Self {
        self.role = if content {
            crate::label_text::LabelRole::Code
        } else {
            crate::label_text::LabelRole::Body
        };
        self
    }

    pub fn secondary(mut self) -> Self {
        self.role = crate::label_text::LabelRole::Secondary;
        self
    }

    /// Overrides the role's weight when measuring and painting the text and its ellipsis.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    pub(crate) fn table_heading(
        mut self,
        style: crate::table::TableHeaderStyle,
        right_aligned: bool,
    ) -> Self {
        self.role = crate::label_text::LabelRole::TableHeading {
            style,
            right_aligned,
        };
        self
    }

    /// The code font at the body size: code among a panel's, a section's or a table's labels
    /// is not the source editor's content size (package UXR-VIS, review L1).
    pub fn code(self) -> Self {
        self.content_style(true)
    }

    /// Token ranges refer to the original label, in ascending UTF-8 byte order.
    pub(crate) fn syntax(mut self, spans: std::sync::Arc<[crate::editor::TokenSpan]>) -> Self {
        self.ink = crate::label_text::LabelInk::Syntax(spans);
        self.code()
    }

    /// The matches of a search in the code font: `ranges` of the label, ascending, in
    /// `text.accent` (package UXR-NAV, the 「찾기」 panel's line rows).
    pub(crate) fn matched(mut self, ranges: std::sync::Arc<[std::ops::Range<usize>]>) -> Self {
        self.ink = crate::label_text::LabelInk::Matched(ranges);
        self.code()
    }

    pub(crate) fn muted_prefix(mut self, bytes: usize) -> Self {
        self.ink = crate::label_text::LabelInk::MutedPrefix(bytes);
        self
    }

    /// A muted semibold section heading with 0.06em between shaped clusters.
    pub fn heading(mut self) -> Self {
        self.role = crate::label_text::LabelRole::Heading;
        self.color = Token::TextMuted;
        self
    }

    pub fn with_tooltip(mut self, full_text: impl Into<SharedString>) -> Self {
        self.full_text = Some(full_text.into());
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
        let full = self.full_text.unwrap_or_else(|| self.text.clone());
        let words = self.text.clone();
        let appearance = self.appearance;
        div()
            .id(self.id)
            .debug_selector(move || crate::text_selector(&words))
            .min_w_0()
            .flex_1()
            .flex()
            .overflow_hidden()
            .font_family(self.role.family())
            .text_size(self.role.size(style))
            .tooltip(move |_, cx| {
                cx.new(|cx| Tooltip::new(full.clone(), appearance.clone(), cx))
                    .into()
            })
            .child(crate::label_text::elided_text_with_ink(
                self.text,
                style,
                self.role,
                self.color,
                self.ink,
                self.weight,
                self.line,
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
