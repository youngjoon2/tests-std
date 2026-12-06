// Window appearance observation uses the public GPUI API from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/app/context.rs (Apache-2.0). See ../NOTICE.md.
use crate::{
    metrics::{FontSize, UiMetrics},
    theme::{Theme, ThemeMode},
};
use gpui::{Context, Window, WindowAppearance};

/// Display language of this window. Presentation strings are selected before user data
/// is interpolated, so a file name or a device response can never match a label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiLanguage {
    #[default]
    English,
    Korean,
}

impl UiLanguage {
    pub const fn labels(self) -> fn(&'static str, &'static str) -> &'static str {
        match self {
            Self::English => |en, _| en,
            Self::Korean => |_, ko| ko,
        }
    }
    pub fn select<T>(self, english: T, korean: T) -> T {
        match self {
            Self::English => english,
            Self::Korean => korean,
        }
    }
    pub const fn label(self, english: &'static str, korean: &'static str) -> &'static str {
        assert!(!english.is_empty() && !korean.is_empty());
        match self {
            Self::English => english,
            Self::Korean => korean,
        }
    }
}

/// A fixed text of the kit in both screen languages (ADR 0037 A). The widget chooses the half
/// of the window's language when it draws, so an open widget follows a change of language.
/// User and pack values are interpolated after the choice and are never translated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiPhrase {
    pub english: &'static str,
    pub korean: &'static str,
}

impl UiPhrase {
    pub const fn new(english: &'static str, korean: &'static str) -> Self {
        assert!(!english.is_empty() && !korean.is_empty());
        Self { english, korean }
    }

    pub const fn text(self, language: UiLanguage) -> &'static str {
        match language {
            UiLanguage::English => self.english,
            UiLanguage::Korean => self.korean,
        }
    }
}

/// One immutable set of colors and dimensions for a render pass.
#[derive(Clone, Copy, Debug)]
pub struct UiStyle {
    pub depth: crate::ButtonDepth,
    pub language: UiLanguage,
    pub theme: Theme,
    pub metrics: UiMetrics,
}

impl UiStyle {
    /// The focus line around a selected row. Only the list, tree or table that holds the focus
    /// draws it (review L14): `focused` is that owner's answer. The selected background stays
    /// in every owner.
    pub(crate) fn paint_selected_row_outline(
        self,
        bounds: gpui::Bounds<gpui::Pixels>,
        focused: bool,
        window: &mut gpui::Window,
    ) {
        if !focused {
            return;
        }
        window.paint_quad(gpui::outline(
            bounds,
            self.theme.color(crate::theme::Token::BorderFocused),
            gpui::BorderStyle::Solid,
        ));
    }

    pub fn selected_row_color(self) -> gpui::Hsla {
        self.theme.selected_row_color()
    }
}

/// One per window. Widgets observe this entity, including already-open tooltips.
pub struct UiAppearance {
    depth: crate::ButtonDepth,
    language: UiLanguage,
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
            depth: crate::ButtonDepth::default(),
            language: UiLanguage::default(),
            mode,
            metrics: UiMetrics::new(ui, content),
            appearance: window.appearance(),
        }
    }

    pub fn defaults(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(
            ThemeMode::default(),
            FontSize::UI_DEFAULT,
            FontSize::CONTENT_DEFAULT,
            window,
            cx,
        )
    }

    pub fn snapshot(&self) -> UiStyle {
        UiStyle {
            depth: self.depth,
            language: self.language,
            theme: Theme::resolve(self.mode, self.appearance),
            metrics: self.metrics,
        }
    }

    pub fn set_depth(&mut self, depth: crate::ButtonDepth, cx: &mut Context<Self>) {
        if self.depth != depth {
            self.depth = depth;
            cx.notify();
            cx.refresh_windows();
        }
    }

    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    pub fn set_language(&mut self, language: UiLanguage, cx: &mut Context<Self>) {
        if self.language != language {
            self.language = language;
            cx.notify();
            cx.refresh_windows();
        }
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

/// Select a compile-time checked format string. Dynamic arguments retain their original bytes.
#[macro_export]
macro_rules! ui_format {
    ($language:expr, $en:literal, $ko:literal $(, $arg:expr)* $(,)?) => {
        match $language {
            $crate::UiLanguage::English => format!($en $(, $arg)*),
            $crate::UiLanguage::Korean => format!($ko $(, $arg)*),
        }
    };
}
