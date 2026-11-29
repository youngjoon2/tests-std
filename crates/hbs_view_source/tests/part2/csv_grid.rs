use super::*;

#[gpui::test]
fn csv_headers_fit_at_ui14_and_details_follow_the_painted_selection(cx: &mut gpui::TestAppContext) {
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let doc = hbs_workspace::fixtures::snapshot_lf(
            "test 1\n  step 1\n    wait 2 ms\n    wait 5 ms\n",
        );
        let (view, w) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            look.update(cx, |look, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                look.set_fonts(font, font, cx);
                look.set_language(lang, cx);
            });
            let docs = cx.new(Documents::new);
            TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
        });
        let csv = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=2,0,\n1,1,Wait,waitTime=5,0,\n";
        view.update(w, |v, cx| {
            v.show_grid(crate::csv_grid::Grid::converted(csv, &doc.text, lang), cx)
        });
        w.run_until_parked();
        w.update(|window, cx| window.draw(cx).clear(cx));
        let (frame, rows) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
        assert_eq!(rows.len(), 2);
        assert_eq!(frame.columns.len(), 7);
        for (title, column) in [
            "TC#",
            "Sequence",
            "Command",
            "Params",
            "WindowTime",
            "Description",
            ".hbt",
        ]
        .into_iter()
        .zip(frame.columns)
        {
            let width = w.update(|window, _| {
                window
                    .text_system()
                    .shape_line(
                        title.into(),
                        gpui::px(14.),
                        &[gpui::TextRun {
                            len: title.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(
                column.size.width >= width + gpui::px(7.),
                "{title}: {column:?}, {width:?}"
            );
        }
        w.simulate_click(frame.rows[1].1.center(), gpui::Modifiers::none());
        w.run_until_parked();
        w.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap().0.selected),
            Some(1)
        );
        assert!(w.debug_bounds("text:1,1,Wait,waitTime=5,0,").is_some());
        assert!(w.debug_bounds("text:    wait 5 ms").is_some());
        assert!(
            w.debug_bounds(lang.label("text:Details", "text:상세"))
                .is_some()
        );
    }
}
