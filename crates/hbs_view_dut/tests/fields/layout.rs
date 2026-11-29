use super::*;

#[gpui::test]
fn dut_form_headers_and_commands_fit_in_both_languages(cx: &mut gpui::TestAppContext) {
    let id = hbs_workspace::fixtures::snapshot_lf("").id;
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| {
        hbs_workspace::Project::new(documents.clone(), hbs_workspace::ScanLimits::PRODUCT, cx)
    });
    let product = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/testkit/ui-dut-empty-pack-place");
    let registries = cx.new(|cx| {
        Registries::new(
            hbs_workspace::PackPlaceInputs::new(product.into()),
            project,
            documents.clone(),
            cx,
        )
    });
    let station = cx.new(|cx| Station::new(None, cx));
    let services = DutServices {
        documents,
        registries,
        station,
    };
    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
    let label_size = gpui::px(hbs_ui::metrics::UiMetrics::new(font, font).ui_font_size());
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let (_, w) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| {
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            DutView::new(services.clone(), id, appearance, 0, window, cx)
        });
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        let header = w
            .debug_bounds(lang.label("text:Profile fields", "text:프로필 항목"))
            .unwrap();
        for (selector, en, ko) in [
            ("dut-file-label", "Open file", "파일 열기"),
            ("dut-undo-label", "Undo", "되돌리기"),
            ("dut-redo-label", "Redo", "다시 하기"),
            ("dut-save-label", "Save", "저장"),
        ] {
            let text = lang.label(en, ko);
            let label = w.debug_bounds(selector).unwrap();
            let width = w.update(|w, _| {
                w.text_system()
                    .shape_line(
                        text.into(),
                        label_size,
                        &[gpui::TextRun {
                            len: text.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(
                label.size.width + gpui::px(1.) >= width && label.bottom() <= header.top(),
                "{text}"
            );
        }
    }
}
