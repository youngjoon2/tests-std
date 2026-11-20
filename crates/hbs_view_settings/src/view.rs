//! The settings view entity (S2-CG plan 7.3; `hbs_view_settings.md`).
//!
//! Contract 49 row c1 delivers the surface: the services, the events, a constructor that
//! builds an idle view, `frame` and `Focusable`. The view itself (the window's content, its
//! subscriptions, its keys, its frame record) is package S2-G6's; until then `render` draws
//! the stage stub (plan G-1).

use std::fmt;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Window, div,
    prelude::*,
};
use hbs_ui::UiAppearance;
use hbs_ui::theme::Token;
use hbs_workspace::Settings;

use crate::frame::SettingsFrame;

/// The model entities the view reads and asks.
#[derive(Clone)]
pub struct SettingsServices {
    pub settings: Entity<Settings>,
}

/// What the view asks of the assembly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsViewEvent {
    /// `escape` or `ctrl-w` in the settings window: close the window.
    CloseRequested,
    /// The button `설정 파일 열기`: open the settings file as a document in the main window.
    OpenFileRequested,
}

/// The stage stub of the skeleton (plan G-1). Package S2-G6 removes it with the stub render.
#[derive(Clone, Copy, Debug)]
enum SettingsViewError {
    NotInThisStage,
}

impl fmt::Display for SettingsViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

/// The content of the settings window: the categories on the left, the items of the chosen
/// category (or of the search) on the right, banners on top. A gpui entity that emits
/// [`SettingsViewEvent`].
pub struct SettingsView {
    /// Package S2-G6 subscribes to the settings and calls `reload`, `set` and `reset`.
    _services: SettingsServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    /// The record of the last render; empty until a render records it.
    frame: SettingsFrame,
}

impl EventEmitter<SettingsViewEvent> for SettingsView {}

impl Focusable for SettingsView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl SettingsView {
    /// A view over `services`, drawn with `appearance` (the settings window's own). It does
    /// not fail (plan G-7). The assembly builds it when it opens the settings window.
    pub fn new(
        services: SettingsServices,
        appearance: Entity<UiAppearance>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        SettingsView {
            _services: services,
            appearance,
            focus: cx.focus_handle(),
            frame: SettingsFrame::default(),
        }
    }

    /// The record of the last render: empty (no categories) until a render records it.
    pub fn frame(&self, _cx: &App) -> SettingsFrame {
        self.frame.clone()
    }
}

impl Render for SettingsView {
    /// Skeleton: the stage stub's text (plan G-1). Package S2-G6 draws the view.
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .track_focus(&self.focus)
            .size_full()
            .bg(style.theme.color(Token::Background))
            .text_color(style.theme.color(Token::Text))
            .child(SettingsViewError::NotInThisStage.to_string())
    }
}
