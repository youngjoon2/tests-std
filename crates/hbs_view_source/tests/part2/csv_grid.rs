use super::*;

fn show_grid(
    view: &mut TestFormatView,
    grid: crate::csv_grid::Grid,
    cx: &mut gpui::Context<TestFormatView>,
) {
    let width = grid.min_width_rem(
        view.appearance.read(cx).snapshot().metrics,
        cx.text_system().clone(),
    );
    view.show_grid(grid, width, cx);
}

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
            show_grid(
                v,
                crate::csv_grid::Grid::converted(csv, &doc.text, lang),
                cx,
            )
        });
        w.run_until_parked();
        w.update(|window, cx| window.draw(cx).clear(cx));
        let (frame, rows) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
        assert_eq!(rows.len(), 2);
        assert_eq!(frame.columns.len(), 8);
        for (title, column) in [
            "#",
            "TC#",
            "Sequence",
            "Command",
            "Params",
            "WindowTime (ms)",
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
        assert!(w.debug_bounds("text:wait 5 ms").is_some());
        assert!(
            w.debug_bounds(lang.label("text:CSV row 3", "text:CSV 3행"))
                .is_some()
        );
        assert!(
            w.debug_bounds(lang.label("text:Details", "text:상세"))
                .is_some()
        );
    }
}

#[gpui::test]
fn zoomed_params_keeps_the_longest_value_inside_its_code_cell(cx: &mut gpui::TestAppContext) {
    let doc = hbs_workspace::fixtures::snapshot_lf("test 1\n  step 1\n    wait 2 ms\n");
    let (view, w) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |look, cx| {
            look.set_fonts(
                hbs_ui::metrics::FontSize::new(18).unwrap(),
                hbs_ui::metrics::FontSize::new(19).unwrap(),
                cx,
            );
        });
        let docs = cx.new(Documents::new);
        TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
    });
    let params = "text=ecu_a;count=0;flag=false";
    let csv = format!("TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Send,{params},0,\n");
    w.simulate_resize(gpui::size(gpui::px(675.), gpui::px(420.)));
    w.run_until_parked();
    view.update(w, |v, cx| {
        show_grid(
            v,
            crate::csv_grid::Grid::converted(&csv, &doc.text, hbs_ui::UiLanguage::English),
            cx,
        )
    });
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    let cell = w.debug_bounds("csv-cell-0-4").unwrap();
    let required = w.update(|win, _| {
        win.text_system()
            .layout_line(
                params,
                gpui::px(19.),
                &[gpui::TextRun {
                    len: params.len(),
                    font: gpui::font(hbs_ui::metrics::CODE_FONT_FAMILY),
                    ..Default::default()
                }],
                None,
            )
            .width
    });
    assert!(
        cell.size.width >= required && cell.size.height >= gpui::px(19.),
        "{cell:?}, needs {required:?}"
    );
}

#[gpui::test]
fn refusal_activation_emits_the_original_line_for_keyboard_and_double_click(
    cx: &mut gpui::TestAppContext,
) {
    use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent};
    use hbs_workspace::scenario_file::{Reason, Refusal};
    let doc = hbs_workspace::fixtures::snapshot_lf("test 1\n");
    let (view, w) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        let docs = cx.new(Documents::new);
        TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
    });
    let target = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let copy = target.clone();
    let _sub = w.update(|_, cx| {
        cx.subscribe(&view, move |_, e: &TestFormatEvent, _| {
            let TestFormatEvent::GoToLine(line) = e;
            copy.borrow_mut().push(*line);
        })
    });
    let detail_selector = "text:the step title is not a decimal number above the one before (it is the Sequence column)";
    let long_detail = detail_selector.strip_prefix("text:").unwrap();
    let errors = [(3, "operator input"), (9, long_detail)].map(|(line, detail)| Refusal {
        line,
        original: "  ask ready".into(),
        reason: Reason::Structure,
        detail: detail.into(),
        translated: None,
    });
    w.simulate_resize(gpui::size(gpui::px(420.), gpui::px(720.)));
    w.run_until_parked();
    view.update(w, |v, cx| {
        show_grid(
            v,
            crate::csv_grid::Grid::refusals(&errors, hbs_ui::UiLanguage::English),
            cx,
        );
    });
    w.run_until_parked();
    w.update(|win, cx| win.draw(cx).clear(cx));
    let (frame, cells) = w.update(|window, cx| {
        assert_eq!(window.viewport_size().width, gpui::px(420.));
        view.read(cx).csv_frame(cx).unwrap()
    });
    assert_eq!(
        frame.rows.len(),
        2,
        "both fixture rows must be painted: {frame:?}"
    );
    let rows = frame.rows;
    assert_eq!(cells[1][3].as_ref(), "ask ready");
    w.simulate_click(rows[1].1.center(), Modifiers::none());
    w.run_until_parked();
    w.update(|win, cx| win.draw(cx).clear(cx));
    assert!(w.debug_bounds(detail_selector).is_some());
    assert!(w.debug_bounds("text:  ask ready").is_some());
    assert!(target.borrow().is_empty());
    w.simulate_keystrokes("enter");
    let position = rows[0].1.center();
    w.simulate_click(position, Modifiers::none());
    w.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    w.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    w.run_until_parked();
    assert_eq!(*target.borrow(), [9, 3]);
}

#[gpui::test]
fn csv_slot_bands_hover_and_selection_fill_the_entire_row(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, VisualTestContext, point, px, solid_background};
    use hbs_ui::theme::{Theme, ThemeMode, Token};

    let doc = hbs_workspace::fixtures::snapshot_lf(
        "test 1\n  step 1\n    wait 1 ms\n  step 2\n    wait 2 ms\n    wait 3 ms\n  step 3\n    wait 4 ms\n",
    );
    let csv = concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "1,1,Wait,waitTime=1,0,\n1,2,Wait,waitTime=2,0,\n",
        "1,2,Wait,waitTime=3,0,\n1,3,Wait,waitTime=4,0,\n"
    );
    for (mode, theme) in [
        (ThemeMode::Dark, Theme::Dark),
        (ThemeMode::Light, Theme::Light),
    ] {
        let (view, w) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            look.update(cx, |look, cx| look.set_mode(mode, cx));
            let docs = cx.new(Documents::new);
            TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
        });
        view.update(w, |v, cx| {
            show_grid(
                v,
                crate::csv_grid::Grid::converted(csv, &doc.text, hbs_ui::UiLanguage::English),
                cx,
            )
        });
        let paint = |w: &mut VisualTestContext, colors: [gpui::Hsla; 4]| {
            w.run_until_parked();
            w.update(|window, cx| {
                window.draw(cx).clear(cx);
                let (frame, _) = view.read(cx).csv_frame(cx).unwrap();
                assert_eq!(frame.rows.len(), colors.len());
                let scale = window.scale_factor();
                let rendered = window.painted_quads();
                for ((i, rect), fill) in frame.rows.iter().zip(colors) {
                    let color = solid_background(fill);
                    assert!(
                        rendered
                            .iter()
                            .any(|q| q.bounds == rect.scale(scale) && q.background == color),
                        "{mode:?} row {i} lacks its full-width {fill:?} background"
                    );
                    // Check the topmost fill, including both padding and text areas.
                    // An opaque cell div can hide the full-width row fill underneath.
                    for column in &frame.columns {
                        for x in [
                            column.left() + px(1.),
                            column.center().x,
                            column.right() - px(1.),
                        ] {
                            let sample = point(x, rect.center().y).scale(scale);
                            let fill = rendered
                                .iter()
                                .filter(|q| {
                                    q.bounds.contains(&sample)
                                        && q.content_mask.bounds.contains(&sample)
                                        && q.background.as_solid().is_none_or(|c| c.a > 0.)
                                })
                                .max_by_key(|q| q.order)
                                .unwrap();
                            assert_eq!(fill.background, color, "{mode:?} row {i} at {x:?}");
                        }
                    }
                }
                frame.rows
            })
        };
        use Token::{EditorBackground as Plain, GhostHover as Hover, PanelBackground as Band};
        let selected = theme.selected_row_color();
        let [band, plain, hover] = [Band, Plain, Hover].map(|token| theme.color(token));
        let rows = paint(w, [selected, band, band, plain]);
        let point = rows[1].1.center();
        w.simulate_mouse_move(point, None, Modifiers::none());
        paint(w, [selected, hover, band, plain]);
        w.simulate_click(point, Modifiers::none());
        paint(w, [plain, selected, band, plain]);
        w.simulate_mouse_move(rows[3].1.center(), None, Modifiers::none());
        paint(w, [plain, selected, band, hover]);
    }
}
