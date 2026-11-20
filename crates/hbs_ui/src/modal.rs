//! A modal box with up to three answers, and the overlay layer that hosts it (contract 46;
//! S1-CG plan 3.4).
//!
//! The content is a checked value ([`ModalSpec`]), so the entity constructor cannot fail.
//! The host shows the box inside [`overlay_layer`], moves focus into it, and on
//! [`ModalChosen`] hides it and restores focus.
//!
//! Contract 46 skeleton: the values, the constructor, the accessors and the overlay layer
//! work; the drawing of the box answers with the stage stub of [`ModalError`] until package
//! S1-G1b fills it.
//
// The occluding layer uses the hit-test API of https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/elements/div.rs (Apache-2.0),
// as this kit's menu does. See ../NOTICE.md.

use crate::{UiAppearance, UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, MouseDownEvent, Pixels,
    Render, SharedString, Window, div, prelude::*, px,
};
use std::fmt;

/// The most answers a box offers.
pub const MODAL_CHOICES_MAX: usize = 3;

/// The content of a box, checked by [`ModalSpec::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalSpec {
    title: SharedString,
    message: SharedString,
    detail: Option<SharedString>,
    choices: Vec<SharedString>,
    initial: usize,
    cancel: usize,
}

impl ModalSpec {
    /// `initial` is the answer focused when the box is shown, `cancel` the one `escape`
    /// chooses. Checked in this order, the first fault refused: no answer; more than
    /// [`MODAL_CHOICES_MAX`] answers; a title, message, detail or answer that is empty or
    /// only white space; `initial` or `cancel` not an index of `choices`.
    pub fn new(
        title: SharedString,
        message: SharedString,
        detail: Option<SharedString>,
        choices: Vec<SharedString>,
        initial: usize,
        cancel: usize,
    ) -> Result<ModalSpec, ModalError> {
        if choices.is_empty() {
            return Err(ModalError::NoChoices);
        }
        if choices.len() > MODAL_CHOICES_MAX {
            return Err(ModalError::TooManyChoices);
        }
        let blank = |text: &SharedString| text.trim().is_empty();
        if blank(&title)
            || blank(&message)
            || detail.as_ref().is_some_and(blank)
            || choices.iter().any(blank)
        {
            return Err(ModalError::EmptyText);
        }
        if initial >= choices.len() || cancel >= choices.len() {
            return Err(ModalError::IndexOutOfRange);
        }
        Ok(ModalSpec {
            title,
            message,
            detail,
            choices,
            initial,
            cancel,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
    pub fn choices(&self) -> &[SharedString] {
        &self.choices
    }
    pub fn initial(&self) -> usize {
        self.initial
    }
    pub fn cancel(&self) -> usize {
        self.cancel
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalError {
    NoChoices,
    TooManyChoices,
    EmptyText,
    IndexOutOfRange,
    /// Contract 46 skeleton: the body comes with package S1-G1b.
    NotInThisStage,
}

impl fmt::Display for ModalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoChoices => f.write_str("답이 없습니다"),
            Self::TooManyChoices => write!(f, "답은 {MODAL_CHOICES_MAX}개까지입니다"),
            Self::EmptyText => f.write_str("제목, 글, 덧붙임, 답 가운데 빈 글이 있습니다"),
            Self::IndexOutOfRange => f.write_str("처음 포커스나 취소의 번호가 답의 밖에 있습니다"),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for ModalError {}

/// The answer chosen, an index of [`ModalSpec::choices`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalChosen {
    pub index: usize,
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModalFrame {
    pub bounds: Option<Bounds<Pixels>>,
    pub choices: Vec<Bounds<Pixels>>,
    pub focused: Option<usize>,
}

/// A box with a title, a message, an optional detail line and one to three answers.
pub struct Modal {
    spec: ModalSpec,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: ModalFrame,
}

impl EventEmitter<ModalChosen> for Modal {}

impl Focusable for Modal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Modal {
    /// An idle box for `spec`; nothing is chosen until the user answers.
    pub fn new(
        spec: ModalSpec,
        appearance: Entity<UiAppearance>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            spec,
            appearance,
            focus: cx.focus_handle(),
            frame: ModalFrame::default(),
        }
    }

    pub fn spec(&self) -> &ModalSpec {
        &self.spec
    }

    pub fn frame(&self) -> ModalFrame {
        self.frame.clone()
    }
}

impl Render for Modal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .track_focus(&self.focus)
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::TextMuted))
            .child(ModalError::NotInThisStage.to_string())
    }
}

/// The full-size layer a host puts over its content, as the last child of a `relative`
/// root. It takes every pointer event over the content beneath (occlusion), so a press
/// outside the box reaches nothing below. Every mouse press outside the box, of any button,
/// calls `on_outside_press` once (decision B4; gpui's `on_mouse_down_out`, as the kit menu
/// closes); the host decides what it means (the shell's palette closes, the unsaved-changes confirmation
/// does nothing). A press inside the box does not call it. It places `content` in a box at
/// the top centre: one `elevated_surface.background` box with a 1 DIP `border` line, 2 rem
/// below the top of the layer (ours). The layer is an ordinary child of the host, so the
/// host's key bindings stay reachable while focus is inside it (`ux.md` 2.2). The host
/// shows and hides the layer and restores focus.
pub fn overlay_layer(
    style: UiStyle,
    content: impl IntoElement,
    on_outside_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let metrics = style.metrics;
    let theme = style.theme;
    div()
        .id("overlay-layer")
        .debug_selector(|| "overlay-layer".into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(metrics.button_height()))
        .child(
            div()
                .debug_selector(|| "overlay-box".into())
                .max_w_full()
                .bg(theme.color(Token::ElevatedSurfaceBackground))
                .border(px(metrics.line()))
                .border_color(theme.color(Token::Border))
                .rounded(px(metrics.radius()))
                .on_mouse_down_out(on_outside_press)
                .child(content),
        )
}
