//! Fonts embedded in the studio and the native component gallery.
use gpui::App;
use std::borrow::Cow;

pub fn install_fonts(cx: &App) -> gpui::Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSansKR-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSansKR-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/D2Coding.ttf")),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Empty, TestAppContext, TextRun, VisualTestContext, font, px};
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
