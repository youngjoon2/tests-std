//! Settings panel and status item, assembled from the shared UI kit.
//! No filesystem work, JSON parsing, or binding registration occurs in render.
mod panel;
mod presentation;
use gpui::{
    Context, ElementId, Entity, IntoElement, Render, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};
use hbs_project::settings::*;
use hbs_ui::{
    TruncatedLabel, UiAppearance,
    icons::Icon,
    metrics::FontSize,
    theme::{ThemeMode, Token},
};
pub use panel::{SettingsPanel, install_keymap};
use presentation::{Notice, Presentation};

/// Retain this connection even when the panel is hidden. The integration task
/// can create it before the panel. Model defaults are the explicit M4 exception.
pub struct SettingsAppearance {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
}
impl SettingsAppearance {
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&service, |this, _, cx| this.apply(cx)).detach();
        let this = Self {
            service,
            appearance,
        };
        this.apply(cx);
        this
    }
    fn apply(&self, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot();
        let mode = match snapshot.theme() {
            SettingsTheme::System => ThemeMode::System,
            SettingsTheme::Light => ThemeMode::Light,
            SettingsTheme::Dark => ThemeMode::Dark,
        };
        let ui = FontSize::new(snapshot.font(SettingKey::UiFont));
        let content = FontSize::new(snapshot.font(SettingKey::ContentFont));
        // Only validated model values reach here; a broken cross-package range
        // contract is a programming error, covered by the boundary test.
        let (Ok(ui), Ok(content)) = (ui, content) else {
            panic!("settings/font kit contract mismatch")
        };
        self.appearance.update(cx, |appearance, cx| {
            let current = appearance.snapshot();
            if appearance.mode() != mode {
                appearance.set_mode(mode, cx);
            }
            if current.metrics.ui_font() != ui || current.metrics.content_font() != content {
                appearance.set_fonts(ui, content, cx);
            }
        });
    }
}

pub struct SettingsStatus {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
    notice: Notice,
}
impl SettingsStatus {
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&service, |this, _, cx| {
            this.notice = Presentation::status(this.service.read(cx).snapshot());
            cx.notify();
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let notice = Presentation::status(service.read(cx).snapshot());
        Self {
            service,
            appearance,
            notice,
        }
    }
    pub fn text(&self) -> &str {
        &self.notice.text
    }
}
impl Render for SettingsStatus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.notice
            .render("settings-status", self.appearance.clone())
    }
}
