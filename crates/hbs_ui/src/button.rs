// Button/focus/tooltip primitive usage adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/tab_stop.rs and crates/gpui/src/elements/div.rs (Apache-2.0),
// via task/T009-shell-theme-spike at e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8,
// spikes/shell/src/shell.rs. See ../NOTICE.md.
use crate::{Tooltip, UiAppearance, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, ElementId, Entity, FocusHandle, IntoElement, MouseButton, RenderOnce, SharedString,
    Window, div, prelude::*, px,
};
use std::rc::Rc;

type Activate = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
    icon: Option<Icon>,
    kind: crate::ButtonKind,
    hide_label: bool,
    compact_padding: bool,
    tooltip_label: Option<SharedString>,
    icon_color: Option<Token>,
    disabled: bool,
    /// Drawn as disabled with this reason in the tooltip, and still activated: the owner says
    /// why it cannot run (`ux.md` 3).
    reason: Option<SharedString>,
    selected: bool,
    activate: Option<Activate>,
}

impl Button {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        focus: &FocusHandle,
        appearance: Entity<UiAppearance>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            focus: focus.clone(),
            appearance,
            icon: None,
            kind: crate::ButtonKind::Text,
            hide_label: false,
            compact_padding: false,
            tooltip_label: None,
            icon_color: None,
            disabled: false,
            reason: None,
            selected: false,
            activate: None,
        }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// The required label is retained in the tooltip.
    pub fn icon_only(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.kind = crate::ButtonKind::Icon;
        self.hide_label = true;
        self
    }
    pub fn kind(mut self, kind: crate::ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    /// Quiet text control in the status bar, styled independently of raised actions.
    pub fn status_item(self) -> Self {
        self.kind(crate::ButtonKind::Status)
    }
    /// Full accessible wording when the face shows a count or another compact value.
    pub fn tooltip_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tooltip_label = Some(label.into());
        self
    }
    pub fn icon_color(mut self, color: Token) -> Self {
        self.icon_color = Some(color);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Draws the button as disabled, its tooltip the label and `reason` (the owner's
    /// `쓸 수 없음(이유)`, `ux.md` 3), while a press or Enter still calls the owner: what it
    /// cannot do now is told, not silently dropped. `None` leaves the button as it is.
    pub fn unavailable(mut self, reason: Option<SharedString>) -> Self {
        self.reason = reason;
        self
    }
    /// An unavailable action with a visible focus target and an explanatory tooltip.
    pub fn disabled_reason(self, reason: Option<SharedString>) -> Self {
        self.disabled(reason.is_some()).unavailable(reason)
    }
    /// Uses the small horizontal inset in a crowded group without reducing the control height.
    pub fn compact_padding(mut self) -> Self {
        self.compact_padding = true;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_activate(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.activate = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        // `disabled` stops the owner's call; `inert` is the look of either.
        let disabled = self.disabled;
        let inert = disabled || self.reason.is_some();
        use crate::surface::Press;
        let kind = self.kind;
        let selected = self.selected;
        let status = kind == crate::ButtonKind::Status;
        let ink = if inert {
            theme.color(Token::TextDisabled)
        } else if kind == crate::ButtonKind::Primary
            && matches!(
                style.depth,
                crate::ButtonDepth::SoftShadow | crate::ButtonDepth::Gradient
            )
        {
            theme.control_colors().on_primary
        } else if kind == crate::ButtonKind::Segment {
            theme.color(if selected {
                Token::Text
            } else {
                Token::TextMuted
            })
        } else if selected {
            theme.color(Token::TextAccent)
        } else if status {
            theme.color(Token::TextMuted)
        } else {
            theme.color(Token::Text)
        };
        let click = self.activate.clone();
        let key = self.activate;
        let focus = self.focus.clone();
        let title = self.tooltip_label.unwrap_or_else(|| self.label.clone());
        let tip = match &self.reason {
            Some(reason) => SharedString::from(format!("{title} · {reason}")),
            None => title,
        };
        let appearance = self.appearance;
        let icon_selector = format!("{}-icon", self.id);
        let label_selector = format!("{}-label", self.id);
        let reason_selector = self
            .reason
            .as_ref()
            .map(|reason| format!("{}-unavailable:{reason}", self.id));
        let ring_focus = self.focus.clone();
        // A flat primary action already has the focus colour on its resting border.
        let ring_outset =
            if style.depth == crate::ButtonDepth::Flat && kind == crate::ButtonKind::Primary {
                3.
            } else {
                1.
            };
        let mut button = style
            .control(div(), kind, selected, inert, Press::Rest)
            .id(self.id)
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .min_w_0()
            .h(px(if status {
                metrics.rem_pixels(1.35)
            } else if kind == crate::ButtonKind::Segment {
                metrics.segment_height()
            } else {
                metrics.button_height()
            }))
            .px(px(if self.hide_label {
                0.
            } else if status || self.compact_padding {
                metrics.space()
            } else {
                metrics.padding()
            }))
            .gap(px(if status { 5. } else { metrics.space() }))
            .font_family(FONT_FAMILY)
            .text_size(px(if status {
                metrics.secondary_size()
            } else {
                metrics.ui_font_size()
            }))
            .text_color(ink)
            .relative()
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if ring_focus.is_focused(window) && window.last_input_was_keyboard() {
                            window.paint_quad(gpui::outline(
                                bounds.dilate(px(ring_outset)),
                                theme.color(Token::BorderFocused),
                                gpui::BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .absolute()
                .left_0()
                .top_0()
                .size_full(),
            )
            .tooltip(move |_, cx| {
                cx.new(|cx| Tooltip::new(tip.clone(), appearance.clone(), cx))
                    .into()
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
            })
            .on_click(move |_, window, cx| {
                if !disabled {
                    if let Some(callback) = &click {
                        callback(window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .on_key_down(move |event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                    && !modifiers.function
                    && !modifiers.shift
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    if !disabled
                        && !event.is_held
                        && let Some(callback) = &key
                    {
                        callback(window, cx);
                    }
                    cx.stop_propagation();
                }
            });
        if let Some(selector) = reason_selector {
            button = button.child(
                div()
                    .debug_selector(move || selector.clone())
                    .absolute()
                    .size_0(),
            );
        }
        if !inert {
            button = button
                .cursor_pointer()
                .hover(move |s| {
                    let hover = style.control(s, kind, selected, false, Press::Hover);
                    if status {
                        hover.text_color(theme.color(Token::Text))
                    } else {
                        hover
                    }
                })
                .active(move |s| style.control(s, kind, selected, false, Press::Down));
        }
        if let Some(icon) = self.icon {
            let token = if inert {
                Token::IconDisabled
            } else if let Some(token) = self.icon_color {
                token
            } else if selected {
                Token::IconAccent
            } else if status {
                Token::TextMuted
            } else {
                Token::Icon
            };
            let glyph = if status {
                icon.draw_status(theme, token, metrics)
            } else {
                icon.draw(theme, token, metrics)
            };
            button = button.child(
                div()
                    .id("button-icon")
                    .debug_selector(move || icon_selector.clone())
                    .flex()
                    .flex_shrink_0()
                    .child(glyph),
            );
        }
        if self.hide_label || kind == crate::ButtonKind::Icon {
            button.w(px(if status {
                metrics.rem_pixels(1.35)
            } else {
                metrics.button_height()
            }))
        } else {
            let words = self.label.clone();
            button
                .debug_selector(move || crate::text_selector(&words))
                .child(
                    div()
                        .id("button-label")
                        .debug_selector(move || label_selector.clone())
                        .min_w_0()
                        .flex()
                        .whitespace_nowrap()
                        .child(self.label),
                )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTone {
    Error,
    Warning,
    Success,
    Info,
    Hint,
}

impl StatusTone {
    pub(crate) fn colors(self) -> (Token, Token, Token) {
        match self {
            StatusTone::Error => (Token::Error, Token::ErrorBackground, Token::ErrorBorder),
            StatusTone::Warning => (
                Token::Warning,
                Token::WarningBackground,
                Token::WarningBorder,
            ),
            StatusTone::Success => (
                Token::Success,
                Token::SuccessBackground,
                Token::SuccessBorder,
            ),
            StatusTone::Info => (Token::Info, Token::InfoBackground, Token::InfoBorder),
            StatusTone::Hint => (Token::Hint, Token::HintBackground, Token::HintBorder),
        }
    }
}

type StatusStyle = (Icon, StatusTone);
/// Status icons and tones for searching, current, stale and unavailable derived views.
pub const DERIVED_STYLES: (StatusStyle, StatusStyle, StatusStyle, StatusStyle) = (
    (Icon::Search, StatusTone::Info),
    (Icon::Success, StatusTone::Info),
    (Icon::Refresh, StatusTone::Warning),
    (Icon::Warning, StatusTone::Warning),
);

/// Both a nonblank label and an icon are mandatory.
#[derive(IntoElement)]
pub struct StatusLabel {
    text: SharedString,
    icon: Icon,
    tone: StatusTone,
    appearance: Entity<UiAppearance>,
}

impl StatusLabel {
    pub fn new(
        text: impl Into<SharedString>,
        icon: Icon,
        tone: StatusTone,
        appearance: Entity<UiAppearance>,
    ) -> Result<Self, &'static str> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err("status label must contain text");
        }
        Ok(Self {
            text,
            icon,
            tone,
            appearance,
        })
    }
}

impl RenderOnce for StatusLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let (foreground, background, border) = self.tone.colors();
        let metrics = style.metrics;
        let line_height = metrics.rem_pixels(1.2);
        let icon_size = metrics.secondary_size();
        div()
            .debug_selector(|| format!("status:{}:{}", self.icon.file_name(), self.text))
            .flex()
            .items_start()
            .self_start()
            .flex_initial()
            .max_w_full()
            .min_w_0()
            .gap(px(metrics.space()))
            .px(px(metrics.padding()))
            .py(px(metrics.line()))
            .border(px(metrics.line()))
            .border_color(style.theme.color(border))
            .bg(style.theme.color(background))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.secondary_size()))
            .line_height(px(line_height))
            .text_color(style.theme.color(foreground))
            .child(
                div()
                    .debug_selector(|| "status-label-icon".into())
                    .flex_none()
                    .size(px(icon_size))
                    .mt(px((line_height - icon_size) / 2.))
                    .child(
                        self.icon
                            .draw(style.theme, foreground, metrics)
                            .size(px(icon_size)),
                    ),
            )
            .child(crate::painted_text(self.text).min_w_0().whitespace_normal())
    }
}

#[cfg(test)]
mod status_tests {
    use super::*;
    use gpui::{AppContext, Context, Render, TestAppContext, size};

    struct StatusPanel {
        words: &'static str,
        appearance: Entity<UiAppearance>,
    }

    impl Render for StatusPanel {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .whitespace_nowrap()
                .child(
                    StatusLabel::new(
                        self.words,
                        Icon::Warning,
                        StatusTone::Warning,
                        self.appearance.clone(),
                    )
                    .unwrap(),
                )
        }
    }

    #[test]
    fn status_diagnostic_svgs_supply_an_explicit_severity_color_at_the_compact_size() {
        let metrics = crate::metrics::UiMetrics::default();
        for theme in [crate::theme::Theme::Dark, crate::theme::Theme::Light] {
            for (icon, color) in [(Icon::Error, Token::Error), (Icon::Warning, Token::Warning)] {
                let mut svg = icon.draw_status(theme, color, metrics);
                assert_eq!(svg.style().text.color, Some(theme.color(color)));
                let mut expected = gpui::svg().size(px(metrics.rem_pixels(0.85)));
                assert_eq!(svg.style().size, expected.style().size);
            }
        }
    }

    #[gpui::test]
    fn status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel(
        cx: &mut TestAppContext,
    ) {
        for words in [
            "Ready",
            "Energization ledger · Unavailable (the last reading could not be recovered)",
            "통전 기록부 · 쓸 수 없음(저장소에서 마지막 기록을 읽지 못함)",
            "EXAMPLE0001000200030004000500060007000800090010001100120013001400150016",
        ] {
            let (panel, cx) = cx.add_window_view(|window, cx| StatusPanel {
                words,
                appearance: cx.new(|cx| UiAppearance::defaults(window, cx)),
            });
            let metrics = cx.update(|_, cx| panel.read(cx).appearance.read(cx).snapshot().metrics);
            let selector: &'static str =
                Box::leak(format!("status:{}:{words}", Icon::Warning.file_name()).into_boxed_str());
            let text: &'static str = Box::leak(crate::text_selector(words).into_boxed_str());
            for width in [900., 138.] {
                cx.simulate_resize(size(px(width), px(500.)));
                cx.update(|w, cx| w.draw(cx).clear(cx));
                let chip = cx.debug_bounds(selector).unwrap();
                let body = cx.debug_bounds(text).unwrap();
                let icon = cx.debug_bounds("status-label-icon").unwrap();
                assert!(chip.right() <= px(width));
                assert!(body.left() >= icon.right() && body.right() <= chip.right());
                assert!(body.bottom() <= chip.bottom());
                assert!((icon.size.width - px(metrics.secondary_size())).abs() <= px(1.));
                assert!((icon.size.height - px(metrics.secondary_size())).abs() <= px(1.));
                assert!(
                    icon.top() >= body.top()
                        && icon.bottom() <= body.top() + px(metrics.rem_pixels(1.2))
                );
                if width == 138. && words != "Ready" {
                    assert!(
                        body.size.height >= px(2. * metrics.rem_pixels(1.2) - 1.),
                        "{words}"
                    );
                } else {
                    assert!(
                        (chip.size.height - px(metrics.rem_pixels(1.2) + 4. * metrics.line()))
                            .abs()
                            <= px(1.),
                        "{words}"
                    );
                }
            }
        }
    }
}
