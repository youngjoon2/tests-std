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
    let errors = [3, 9].map(|line| Refusal {
        line,
        original: "  ask ready".into(),
        reason: Reason::Structure,
        detail: "operator input".into(),
        translated: None,
    });
    view.update(w, |v, cx| {
        v.show_grid(
            crate::csv_grid::Grid::refusals(&errors, hbs_ui::UiLanguage::English),
            cx,
        )
    });
    w.run_until_parked();
    w.update(|win, cx| win.draw(cx).clear(cx));
    let rows = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap().0.rows);
    w.simulate_click(rows[1].1.center(), Modifiers::none());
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
