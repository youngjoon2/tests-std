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
    icon_only: bool,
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
            icon_only: false,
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
        self.icon_only = true;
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
        let ghost = self.icon_only;
        let background = if inert {
            if ghost {
                Token::GhostDisabled
            } else {
                Token::ElementDisabled
            }
        } else if self.selected {
            if ghost {
                Token::GhostSelected
            } else {
                Token::ElementSelected
            }
        } else if ghost {
            Token::GhostBackground
        } else {
            Token::ElementBackground
        };
        let click = self.activate.clone();
        let key = self.activate;
        let focus = self.focus.clone();
        let tip = match &self.reason {
            Some(reason) => SharedString::from(format!("{} · {reason}", self.label)),
            None => self.label.clone(),
        };
        let appearance = self.appearance;
        let icon_selector = format!("{}-icon", self.id);
        let label_selector = format!("{}-label", self.id);
        let reason_selector = self
            .reason
            .as_ref()
            .map(|reason| format!("{}-unavailable:{reason}", self.id));
        let mut button = div()
            .id(self.id)
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .min_w_0()
            .h(px(metrics.button_height()))
            .px(px(metrics.padding()))
            .gap(px(metrics.space()))
            .rounded(px(metrics.radius()))
            .border(px(metrics.line()))
            .border_color(theme.color(Token::BorderTransparent))
            .bg(theme.color(background))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.ui_font_size()))
            .text_color(theme.color(if inert {
                Token::TextDisabled
            } else if self.selected {
                Token::TextAccent
            } else {
                Token::Text
            }))
            .focus_visible(move |s| s.border_color(theme.color(Token::BorderFocused)))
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
                    s.bg(theme.color(if ghost {
                        Token::GhostHover
                    } else {
                        Token::ElementHover
                    }))
                })
                .active(move |s| {
                    s.bg(theme.color(if ghost {
                        Token::GhostActive
                    } else {
                        Token::ElementActive
                    }))
                });
        }
        if let Some(icon) = self.icon {
            button = button.child(
                div()
                    .id("button-icon")
                    .debug_selector(move || icon_selector.clone())
                    .flex()
                    .flex_shrink_0()
                    .child(icon.draw(
                        theme,
                        if inert {
                            Token::IconDisabled
                        } else if self.selected {
                            Token::IconAccent
                        } else {
                            Token::Icon
                        },
                        metrics,
                    )),
            );
        }
        if self.icon_only {
            button.w(px(metrics.button_height()))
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
                        .overflow_hidden()
                        .child(crate::label_text::elided_text(
                            self.label,
                            style,
                            false,
                            if inert {
                                Token::TextDisabled
                            } else if self.selected {
                                Token::TextAccent
                            } else {
                                Token::Text
                            },
                        )),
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
        let (foreground, background, border) = match self.tone {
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
        };
        div()
            .debug_selector(|| format!("status:{}:{}", self.icon.file_name(), self.text))
            .flex()
            .items_center()
            .gap(px(style.metrics.space()))
            .px(px(style.metrics.padding()))
            .h(px(style.metrics.button_height()))
            .rounded(px(style.metrics.radius()))
            .border(px(style.metrics.line()))
            .border_color(style.theme.color(border))
            .bg(style.theme.color(background))
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(foreground))
            .child(self.icon.draw(style.theme, foreground, style.metrics))
            .child(self.text)
    }
}
