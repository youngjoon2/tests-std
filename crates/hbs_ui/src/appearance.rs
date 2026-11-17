// Window appearance observation uses the public GPUI API from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/app/context.rs (Apache-2.0). See ../NOTICE.md.
use crate::{
    metrics::{FontSize, UiMetrics},
    theme::{Theme, ThemeMode},
};
use gpui::{Context, Window, WindowAppearance};

/// One immutable set of colors and dimensions for a render pass.
#[derive(Clone, Copy, Debug)]
pub struct UiStyle {
    pub theme: Theme,
    pub metrics: UiMetrics,
}

/// One per window. Widgets observe this entity, including already-open tooltips.
pub struct UiAppearance {
    mode: ThemeMode,
    metrics: UiMetrics,
    appearance: WindowAppearance,
}

impl UiAppearance {
    pub fn new(
        mode: ThemeMode,
        ui: FontSize,
        content: FontSize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_window_appearance(window, |this, window, cx| {
            this.appearance = window.appearance();
            cx.notify();
            cx.refresh_windows();
        })
        .detach();
        Self {
            mode,
            metrics: UiMetrics::new(ui, content),
            appearance: window.appearance(),
        }
    }

    pub fn defaults(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(
            ThemeMode::System,
            FontSize::UI_DEFAULT,
            FontSize::CONTENT_DEFAULT,
            window,
            cx,
        )
    }

    pub fn snapshot(&self) -> UiStyle {
        UiStyle {
            theme: Theme::resolve(self.mode, self.appearance),
            metrics: self.metrics,
        }
    }

    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.mode = mode;
        cx.notify();
        cx.refresh_windows();
    }

    pub fn set_fonts(&mut self, ui: FontSize, content: FontSize, cx: &mut Context<Self>) {
        self.metrics = UiMetrics::new(ui, content);
        cx.notify();
        cx.refresh_windows();
    }
}
