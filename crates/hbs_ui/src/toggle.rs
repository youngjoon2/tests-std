//! The kit's toggle (package AIC-TGL, `hbs_ui.md` 「꾸러미 AIC-TGL: 토글」): a switch with two
//! states, on and off, and the name of what it turns on. The state is the switch's shape, not
//! only its colours: the knob stands at the track's start and is hollow while off, and stands at
//! its end and is filled while on [출발점: Zed's public documents do not show its toggle's
//! shape, `zed-reference.md` 2.9 (다)]. The track and the knob have slightly rounded corners,
//! the owner's choice (ADR 0050): they are the one pair of boxes the kit rounds, and their radii
//! live here alone. Every other box of the kit is square (ADR 0046), the toggle's own outer box
//! (its hover and focus box) too.
//
// The focus, key and pointer handling uses the public GPUI element API from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/tab_stop.rs and crates/gpui/src/elements/div.rs (Apache-2.0), as this
// kit's `button.rs` does. See ../NOTICE.md. The switch and its states are original.
use crate::{Tooltip, UiAppearance, UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, Div, ElementId, Entity, FocusHandle, IntoElement, MouseButton, RenderOnce, SharedString,
    Window, div, prelude::*, px,
};
use std::rc::Rc;

type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The corner radius of a switch's track, in rem of the UI font (4 DIP at UI 16; ADR 0050). It
/// is private to this file: no other part takes it to round a box of its own.
const TRACK_RADIUS_REM: f32 = 0.25;
/// The corner radius of a switch's knob, in rem of the UI font (2 DIP at UI 16; ADR 0050).
const KNOB_RADIUS_REM: f32 = 0.125;

/// The debug selector of a drawn switch: `toggle:on:{label}` or `toggle:off:{label}`, the state
/// it shows and the name beside it. A windowless test reads `VisualTestContext::debug_bounds`
/// with it to learn which state the last frame drew.
pub fn toggle_selector(on: bool, label: &str) -> String {
    let state = if on { "on" } else { "off" };
    format!("toggle:{state}:{label}")
}

/// A toggle: the switch, then its name. It takes focus by the caller's handle (so a disabled
/// toggle keeps its place in the Tab order), and a press, `Enter` or `Space` asks the owner for
/// the other state. The owner keeps the state: the toggle draws the `on` it is given.
///
/// A disabled toggle is drawn inert and calls nobody; why it is off is the owner's line beside
/// it (`ux.md` 3: "이유와 함께 꺼 둔다").
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    label: SharedString,
    on: bool,
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
    disabled: bool,
    change: Option<Change>,
}

impl Toggle {
    /// A toggle named `label` that shows `on`. The name is required: it is what the state is
    /// of, and it stays the same in both states.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on: bool,
        focus: &FocusHandle,
        appearance: Entity<UiAppearance>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on,
            focus: focus.clone(),
            appearance,
            disabled: false,
            change: None,
        }
    }

    /// Draws the toggle inert; a press and the keys then call nobody.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called on a press, `Enter` or `Space` with the state asked for: the other one than the
    /// toggle shows.
    pub fn on_toggle(mut self, callback: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(callback));
        self
    }
}

/// The switch of a toggle and of a tree row that carries one (`hbs_ui.md` 46.18): a track of
/// two rem by one rem with a knob of half a rem square inside it, the knob at the start and
/// hollow (its border only) while off, at the end and filled while on. The track's corners are
/// rounded by `TRACK_RADIUS_REM` and the knob's by `KNOB_RADIUS_REM` (ADR 0050), in every
/// state. `inert` draws it disabled; the shape keeps the state then too. The track carries
/// [`toggle_selector`] for `label`; the caller gives the knob's selector.
pub(crate) fn switch(on: bool, inert: bool, label: &str, knob: String, style: UiStyle) -> Div {
    let metrics = style.metrics;
    let theme = style.theme;
    // `ux.md` 9: a chosen check is `border.selected` and `text.accent`; the rest are the
    // element tokens of a control.
    let (track, border, mark) = if inert {
        (
            Token::ElementDisabled,
            Token::BorderDisabled,
            Token::TextDisabled,
        )
    } else if on {
        (
            Token::ElementSelected,
            Token::BorderSelected,
            Token::TextAccent,
        )
    } else {
        (Token::ElementBackground, Token::Border, Token::TextMuted)
    };
    // The knob is a square of half a rem with slightly rounded corners: its border alone while
    // off, filled while on.
    let mut knob_box = div()
        .debug_selector(move || knob)
        .flex_shrink_0()
        .size(px(metrics.icon_size() - 2.0 * metrics.space()))
        .rounded(px(metrics.rem_pixels(KNOB_RADIUS_REM)))
        .border(px(metrics.line()))
        .border_color(theme.color(mark));
    if on {
        knob_box = knob_box.bg(theme.color(mark));
    }
    let selector = toggle_selector(on, label);
    let track = div()
        .debug_selector(move || selector)
        .flex()
        .flex_shrink_0()
        .items_center()
        .w(px(metrics.row_height()))
        .h(px(metrics.icon_size()))
        .px(px(metrics.space()))
        .rounded(px(metrics.rem_pixels(TRACK_RADIUS_REM)))
        .border(px(metrics.line()))
        .border_color(theme.color(border))
        .bg(theme.color(track));
    if on {
        track.justify_end().child(knob_box)
    } else {
        track.justify_start().child(knob_box)
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let disabled = self.disabled;
        let on = self.on;
        let click = self.change.clone();
        let key = self.change;
        let focus = self.focus.clone();
        let tip = self.label.clone();
        let appearance = self.appearance;
        let words = self.label.clone();
        let text = if disabled {
            Token::TextDisabled
        } else {
            Token::Text
        };
        let mut toggle = div()
            .id(self.id.clone())
            .debug_selector(move || crate::text_selector(&words))
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .flex_shrink_0()
            .min_w_0()
            .h(px(metrics.row_height()))
            .px(px(metrics.padding()))
            .gap(px(metrics.space()))
            .border(px(metrics.line()))
            .border_color(theme.color(Token::BorderTransparent))
            .bg(theme.color(Token::GhostBackground))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.ui_font_size()))
            .text_color(theme.color(text))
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
                        callback(!on, window, cx);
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
                        callback(!on, window, cx);
                    }
                    cx.stop_propagation();
                }
            });
        if !disabled {
            toggle = toggle
                .cursor_pointer()
                .hover(move |s| s.bg(theme.color(Token::GhostHover)))
                .active(move |s| s.bg(theme.color(Token::GhostActive)));
        }
        toggle
            .child(switch(
                on,
                disabled,
                &self.label,
                format!("{}-knob", self.id),
                style,
            ))
            .child(
                div()
                    .debug_selector({
                        let selector = format!("{}-label", self.id);
                        move || selector
                    })
                    .min_w_0()
                    .flex()
                    .overflow_hidden()
                    .child(crate::label_text::elided_text(
                        self.label,
                        style,
                        crate::label_text::LabelRole::Body,
                        text,
                    )),
            )
    }
}
