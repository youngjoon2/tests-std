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
    use crate::{UiStyle, theme::Theme};
    use gpui::{
        Context, FocusHandle, Render, RenderGlyphParams, StyledText, TestAppContext, TextLayout,
        VisualTestContext, Window, div, prelude::*, px,
    };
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

    const WORDS: &str = "한글Abc_gj";
    const TWO_LINES: &str = "한글Abc_gj\n한글Abc_gj";

    struct FontSamples {
        focus: FocusHandle,
        style: UiStyle,
        layouts: std::rc::Rc<std::cell::RefCell<Option<(TextLayout, TextLayout)>>>,
    }

    impl Render for FontSamples {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let ui = StyledText::new(WORDS);
            let code = StyledText::new(TWO_LINES);
            *self.layouts.borrow_mut() = Some((ui.layout().clone(), code.layout().clone()));
            div()
                .size_full()
                .child(crate::focus_scope("ui-font", &self.focus, self.style).child(ui))
                .child(
                    div()
                        .relative()
                        .debug_selector(|| "command-viewport".into())
                        .w(px(200.))
                        .h(px(42.))
                        .overflow_hidden()
                        .child(
                            // The extra absolute text shares the real code box's typography and
                            // obtains the ShapedRuns used to paint a frame with gpui's test API.
                            self.style
                                .code_box(TWO_LINES)
                                .relative()
                                .p_0()
                                .h_full()
                                .child(div().absolute().top_0().left_0().child(code)),
                        ),
                )
        }
    }

    #[gpui::test]
    fn studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders(
        cx: &mut TestAppContext,
    ) {
        // Only the in-memory window's text system uses DirectWrite.
        let native = gpui_platform::current_platform(false).text_system();
        let mut app =
            TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, native.clone());
        let layouts = std::rc::Rc::new(std::cell::RefCell::new(None));
        let observed = layouts.clone();
        let handle = app.add_window(move |_, cx| {
            install_fonts(cx).unwrap();
            FontSamples {
                layouts: observed,
                focus: cx.focus_handle(),
                style: UiStyle {
                    theme: Theme::Dark,
                    depth: crate::ButtonDepth::SoftShadow,
                    language: crate::UiLanguage::English,
                    metrics: crate::metrics::UiMetrics::default(),
                },
            }
        });
        let mut cx = VisualTestContext::from_window(handle.into(), &app);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let viewport = cx.debug_bounds("command-viewport").unwrap();
        let words = cx.debug_bounds("text:한글Abc_gj\n한글Abc_gj").unwrap();
        assert!(words.top() >= viewport.top() && words.bottom() <= viewport.bottom());
        cx.update(|window, cx| {
            let layouts = layouts.borrow();
            let (ui, code) = layouts.as_ref().unwrap();
            assert_eq!(code.line_layouts().len(), 2);
            for (layout, expected) in [(ui, "IBM Plex Sans KR"), (code, "D2Coding")] {
                for line in layout.line_layouts() {
                    let line = &line.unwrapped_layout;
                    assert_eq!(
                        line.font_size,
                        px(if expected == "D2Coding" { 15. } else { 12.25 })
                    );
                    assert!(!line.runs.is_empty());
                    for run in &line.runs {
                        assert_eq!(
                            cx.text_system()
                                .get_font_for_id(run.font_id)
                                .unwrap()
                                .family
                                .as_ref(),
                            expected
                        );
                    }
                }
            }
            let last_origin = code.position_for_index(WORDS.len() + 1).unwrap();
            let line = code.line_layouts().last().unwrap().unwrapped_layout.clone();
            let scale = window.scale_factor();
            let baseline = last_origin.y
                + (code.line_height() - line.ascent - line.descent) / 2.
                + line.ascent;
            for ch in ['_', 'g', 'j'] {
                let (run, glyph) = line
                    .runs
                    .iter()
                    .find_map(|run| {
                        run.glyphs
                            .iter()
                            .find(|glyph| WORDS[glyph.index..].starts_with(ch))
                            .map(|glyph| (run, glyph))
                    })
                    .unwrap();
                let ink = native
                    .glyph_raster_bounds(&RenderGlyphParams {
                        font_id: run.font_id,
                        glyph_id: glyph.id,
                        font_size: line.font_size,
                        subpixel_variant: Default::default(),
                        scale_factor: scale,
                        is_emoji: false,
                        subpixel_rendering: false,
                        dilation: 0,
                    })
                    .unwrap();
                assert!(ink.size.height.0 > 0, "{ch}");
                let ink_bottom = (f32::from(baseline + glyph.position.y) * scale).round()
                    + ink.bottom().0 as f32;
                assert!(
                    ink_bottom <= (f32::from(viewport.bottom()) * scale).ceil(),
                    "{ch}: {ink_bottom}, {viewport:?}"
                );
            }
        });
    }
}
