use super::*;

#[gpui::test]
fn dut_form_headers_and_commands_fit_in_both_languages(cx: &mut gpui::TestAppContext) {
    let id = hbs_workspace::fixtures::snapshot_lf("").id;
    let services = services(cx);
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
        let origin = w
            .debug_bounds(lang.label("section-hint-Current profile", "section-hint-현재 프로필"))
            .expect("the field header identifies the default source");
        assert!(origin.left() >= header.right() && origin.top() < header.bottom());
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

fn services(cx: &mut gpui::TestAppContext) -> DutServices {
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
    DutServices {
        documents,
        registries,
        station,
    }
}

#[gpui::test]
fn long_profile_fields_show_their_own_vertical_scrollbar(cx: &mut gpui::TestAppContext) {
    let document = hbs_workspace::fixtures::snapshot_lf("");
    let services = services(cx);
    let (panel, view) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        DutView::new(services, document.id, look, 0, window, cx)
    });
    view.simulate_resize(gpui::size(gpui::px(650.), gpui::px(370.)));
    view.run_until_parked();
    for count in [1, 64, 1] {
        let fields = ProfileFields {
            document: document.id,
            revision: document.revision,
            rows: (0..count)
                .map(|i| ProfileField {
                    path: format!("var.example_{i}").into(),
                    value: "value".into(),
                    inherited_from: None,
                    local_value: None,
                    kind: FieldKind::Display,
                })
                .collect(),
        };
        view.update(|_, cx| {
            panel.update(cx, |panel, cx| {
                panel.replace_rows(
                    Comparison::new(hbs_ui::UiLanguage::English, &fields, None),
                    gpui::px(0.),
                    cx,
                );
            })
        });
        view.run_until_parked();
        let frame = view.update(|window, cx| {
            window.draw(cx).clear(cx);
            panel.read(cx).list.read(cx).scrollbar_frame()
        });
        assert_eq!(
            frame.is_some_and(|f| f.content > f.viewport),
            count > 1,
            "count {count}"
        );
    }
}

/// Package FU3-UI (owner check 3, B4 N3 of UIX: the mock's 130 DIP key column cut
/// `role.probe.flash_region…` while the value column stayed empty): the key column is as wide
/// as the widest key, measured with the rows, so a long key is drawn whole; a short one keeps
/// the mock's 130 DIP. At UI 14 and, after a change of the window's size, at 18. Catches the
/// fixed 130 DIP column of before. The rows come the product's way (C-F2 of the independent
/// review of FU3): a DUT profile document read by the view, measured with its rows on the
/// background executor, and measured again when the size changes. Catches a view that does not
/// measure the keys it reads, or does not measure them again for a new size.
#[gpui::test]
fn a_long_profile_key_is_drawn_whole_and_short_keys_keep_the_mocks_column(
    cx: &mut gpui::TestAppContext,
) {
    let services = services(cx);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/testkit/ui-dut-key-column");
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}"));
    let long = "limit.flash_region_start_address.max";
    for (file, text, wide) in [
        (
            "long.dut.toml",
            "schema = 1\nname = \"long\"\n\n[limit.flash_region_start_address]\nmax = \"5 V\"\n",
            true,
        ),
        (
            "short.dut.toml",
            "schema = 1\nname = \"short\"\n\n[limit.a]\nmax = \"5 V\"\n",
            false,
        ),
    ] {
        let path = folder.join(file);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        let documents = services.documents.clone();
        let before = cx.read(|cx| documents.read(cx).ids());
        cx.update(|cx| documents.update(cx, |d, cx| d.open(&path, cx)))
            .unwrap_or_else(|e| panic!("{path:?}: {e:?}"));
        cx.run_until_parked();
        let id = cx
            .read(|cx| documents.read(cx).ids())
            .into_iter()
            .find(|id| !before.contains(id))
            .unwrap_or_else(|| panic!("{path:?} is open"));
        let (panel, view) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            look.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx);
            });
            DutView::new(services.clone(), id, look, 0, window, cx)
        });
        view.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(400.)));
        let look = view.update(|_, cx| panel.read(cx).look.clone());
        for base in [14, 18] {
            // At 18 the window's size changes: the view measures its keys again.
            view.update(|_, cx| {
                look.update(cx, |a, cx| {
                    let font = hbs_ui::metrics::FontSize::new(base).unwrap();
                    a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx)
                })
            });
            view.run_until_parked();
            view.update(|window, cx| window.draw(cx).clear(cx));
            let cell = view
                .debug_bounds("profile-key-0")
                .unwrap_or_else(|| panic!("{file}: the first row at UI {base}"));
            let width = view.update(|w, _| {
                w.text_system()
                    .shape_line(
                        long.into(),
                        gpui::px(base as f32 * 0.875),
                        &[gpui::TextRun {
                            len: long.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            // The wide key column (package UXR-VIS): 128 DIP at UI 14.
            let mock = gpui::px((128. * base as f32 / 14.).round());
            if wide {
                assert!(
                    cell.size.width >= width,
                    "{cell:?} for {width:?} at UI {base}"
                );
            } else {
                assert!(
                    (cell.size.width - mock).abs() <= gpui::px(0.5),
                    "{cell:?} at UI {base}"
                );
            }
        }
    }
}
