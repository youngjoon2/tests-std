//! Fonts embedded in the studio and the native component gallery.
use gpui::App;
use std::borrow::Cow;

/// The native text system's diagnostic for the bundled faces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontInstallError {
    native: String,
}

impl FontInstallError {
    fn from_native(report: impl std::fmt::Display) -> Self {
        Self {
            native: format!("{report:#}"),
        }
    }

    pub fn message_in(&self, language: crate::UiLanguage) -> String {
        crate::ui_format!(
            language,
            "Could not load studio fonts. Text system reported: {}",
            "스튜디오 글꼴을 불러오지 못함. 글꼴 시스템의 응답: {}",
            self.native
        )
    }
}

pub fn install_fonts(cx: &App) -> Result<(), FontInstallError> {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSansKR-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSansKR-SemiBold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/D2Coding.ttf")),
        ])
        .map_err(FontInstallError::from_native)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Empty, TestAppContext, TextRun, VisualTestContext, font, px};
    #[test]
    fn font_failure_keeps_the_native_diagnostic_in_both_languages() {
        let fault = FontInstallError::from_native("EXAMPLE font data");
        assert_eq!(
            fault.message_in(crate::UiLanguage::English),
            "Could not load studio fonts. Text system reported: EXAMPLE font data"
        );
        assert_eq!(
            fault.message_in(crate::UiLanguage::Korean),
            "스튜디오 글꼴을 불러오지 못함. 글꼴 시스템의 응답: EXAMPLE font data"
        );
    }

    #[gpui::test]
    fn ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family(cx: &mut TestAppContext) {
        // Windows supplies a no-op shaper on its headless platform. Use DirectWrite
        // for text only; the window below belongs to the in-memory test platform.
        let platform = gpui_platform::current_platform(false);
        let mut app = TestAppContext::build_with_text_system(
            cx.dispatcher.clone(),
            None,
            platform.text_system(),
        );
        let cx = &mut app;
        let handle = cx.add_window(|_, _| Empty);
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        cx.update(|window, cx| {
            install_fonts(cx).unwrap();
            let system = cx.text_system();
            for family in [
                crate::metrics::FONT_FAMILY,
                crate::metrics::CODE_FONT_FAMILY,
            ] {
                let text = "한글Abc";
                let face = font(family);
                let line = window.text_system().shape_line(
                    text.into(),
                    px(14.),
                    &[TextRun {
                        len: text.len(),
                        font: face.clone(),
                        ..Default::default()
                    }],
                    None,
                );
                assert!(!line.runs.is_empty());
                for run in &line.runs {
                    assert_eq!(
                        system.get_font_for_id(run.font_id).map(|f| f.family),
                        Some(face.family.clone())
                    );
                }
            }
        });
    }
}
