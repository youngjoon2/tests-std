use super::*;
use hbs_workspace::scenario_file::{CsvRow, CsvTable};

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

/// A grid of hand rows of the converter's table: each row's six cells and its source lines,
/// its record the cells with commas (no cell here needs CSV quoting) and its line `index + 2`.
fn hand_grid(
    rows: &[([&str; 6], (usize, usize))],
    doc: &hbs_text::TextDocument,
    lang: hbs_ui::UiLanguage,
) -> crate::csv_grid::Grid {
    let table = CsvTable {
        rows: rows
            .iter()
            .enumerate()
            .map(|(i, (cells, source))| CsvRow {
                line: i + 2,
                record: cells.join(","),
                cells: cells.map(String::from),
                source: *source,
            })
            .collect(),
    };
    crate::csv_grid::Grid::converted(&table, doc, lang)
}

// `fixtures/s7/csv/action-event.hbt` under the slot rules (ADR 0067): the `.hbt` the converter
// makes of `action-event.csv` now, restated in `fixtures/s13/slot/csv/restated/` and given by
// the fixture's constant (package SLOT-G).
use hbs_plan::fixtures::TEXT_CSV_ACTION_EVENT_HBT as ACTION_EVENT_HBT;

/// The converter's rows of [`ACTION_EVENT_HBT`], by hand (`action-event.csv`): each row's six
/// cells and its slot's and its own HBT line (TS-5: not the converter's output).
const ACTION_EVENT_ROWS: [([&str; 6], (usize, usize)); 4] = [
    (["1", "1", "Send", "", "0", ""], (5, 5)),
    (["1", "2", "Wait", "waitTime=3", "0", ""], (7, 7)),
    (
        ["1", "3", "Send", "text=;count=0;flag=false", "0", ""],
        (9, 9),
    ),
    (["1", "4", "Receive", "text=pulse", "7", ""], (11, 12)),
];

/// Package FU3-PLAN (P2): the grid is the converter's rows. Its cells are the converter's
/// cells, its `#` the row's line in the CSV text, its `.hbt` and Details the converter's source
/// lines, and a slot's rows share a band. Catches a view that pairs a row with a source line by
/// its own walk of the source, and a cell or a number that is not the converter's. The rows are
/// hand values (C-F24 of the independent review of FU3: before, the converter made them).
#[test]
fn the_grid_draws_the_converter_s_rows_and_their_source_lines() {
    let doc = hbs_text::TextDocument::parse(ACTION_EVENT_HBT.as_bytes()).unwrap();
    let grid = hand_grid(&ACTION_EVENT_ROWS, &doc, hbs_ui::UiLanguage::English);
    assert_eq!(
        grid.rows
            .iter()
            .map(|row| (
                row.cells.iter().map(|c| c.as_str()).collect::<Vec<_>>(),
                row.raw.as_str(),
                row.line
            ))
            .collect::<Vec<_>>(),
        [
            (
                vec!["2", "1", "1", "Send", "", "0", "", "line 5"],
                "1,1,Send,,0,",
                Some(5)
            ),
            (
                vec!["3", "1", "2", "Wait", "waitTime=3", "0", "", "line 7"],
                "1,2,Wait,waitTime=3,0,",
                Some(7)
            ),
            (
                vec![
                    "4",
                    "1",
                    "3",
                    "Send",
                    "text=;count=0;flag=false",
                    "0",
                    "",
                    "line 9"
                ],
                "1,3,Send,text=;count=0;flag=false,0,",
                Some(9)
            ),
            (
                vec![
                    "5",
                    "1",
                    "4",
                    "Receive",
                    "text=pulse",
                    "7",
                    "",
                    "lines 11–12"
                ],
                "1,4,Receive,text=pulse,7,",
                Some(12)
            ),
        ]
    );
    assert_eq!(
        grid.rows
            .iter()
            .map(|r| (r.cells[7].as_str(), r.alternate))
            .collect::<Vec<_>>(),
        [
            ("line 5", false),
            ("line 7", true),
            ("line 9", false),
            ("lines 11–12", true)
        ]
    );
    assert_eq!(
        grid.rows[3].source.as_str(),
        "slot 7 ms\n  expect input.edge == \"pulse\""
    );
    assert_eq!(grid.rows[3].mapping.as_str(), "TC 1 · Sequence 4");
    assert_eq!(grid.count, 4);
    assert_eq!(
        grid.columns(hbs_ui::UiLanguage::English)
            .unwrap()
            .as_slice()
            .iter()
            .map(|c| c.title.as_str())
            .collect::<Vec<_>>(),
        [
            "#",
            "TC#",
            "Sequence",
            "Command",
            "Params",
            "WindowTime (ms)",
            "Description",
            ".hbt"
        ]
    );
}

/// Package FU3-PLAN (P1, P2): the refusal table's reason is the converter's word in the
/// window's language and its detail the converter's detail in that language; a line the packs
/// map to no CSV form says `대응 없음` with its role and member, not `풀리지 않음`. Catches a table
/// of reason words of the view's own and a detail in the other language. The refusals are hand
/// values and the words written out (C-F24 of the independent review of FU3: before, the
/// converter made the refusals and the expected words came from the functions the view calls).
#[test]
fn a_refusal_row_shows_the_converter_s_reason_and_detail() {
    use hbs_workspace::scenario_file::{Reason, Refusal};
    let errors = [Refusal {
        line: 5,
        original: "      expect input.edge > 3".into(),
        reason: Reason::Timing,
        detail: "input.edge".into(),
        translated: None,
    }];
    for (lang, reason) in [
        (
            hbs_ui::UiLanguage::English,
            "Different observation interval",
        ),
        (hbs_ui::UiLanguage::Korean, "관측 시각 불일치"),
    ] {
        let grid = crate::csv_grid::Grid::refusals(&errors, lang);
        assert!(grid.refused);
        assert_eq!(
            grid.rows[0]
                .cells
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>(),
            ["5", reason, "input.edge", "expect input.edge > 3"]
        );
        assert_eq!(grid.rows[0].line, Some(5));
    }
    let error = Refusal {
        line: 7,
        original: "  input.reset".into(),
        reason: Reason::Unmapped,
        detail: "input.reset".into(),
        translated: Some((hbs_schema::language::Language::Korean, "입력".into())),
    };
    let grid =
        crate::csv_grid::Grid::refusals(std::slice::from_ref(&error), hbs_ui::UiLanguage::Korean);
    assert_eq!(
        grid.rows[0]
            .cells
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>(),
        ["7", "대응 없음", "입력", "input.reset"]
    );
    let grid = crate::csv_grid::Grid::refusals(&[error], hbs_ui::UiLanguage::English);
    assert_eq!(grid.rows[0].cells[1].as_str(), "No mapping");
    assert_eq!(grid.rows[0].cells[2].as_str(), "input.reset");
    assert_eq!(grid.rows[0].source.as_str(), "  input.reset");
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
        let rows = [
            (["1", "1", "Wait", "waitTime=2", "0", ""], (3, 3)),
            (["1", "1", "Wait", "waitTime=5", "0", ""], (4, 4)),
        ];
        view.update(w, |v, cx| {
            show_grid(v, hand_grid(&rows, &doc.text, lang), cx)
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

/// BB3-UI F1 (`ux.md` 4, J57): the chosen row's details, at most 35 % of the view, scroll with
/// the kit's vertical bar over them when they are taller; a view that holds them and a view
/// without a chosen row show none. Catches the details that scrolled without a bar before.
#[gpui::test]
fn csv_details_taller_than_their_place_show_the_kit_bar(cx: &mut gpui::TestAppContext) {
    let lang = hbs_ui::UiLanguage::English;
    let doc =
        hbs_workspace::fixtures::snapshot_lf("test 1\n  step 1\n    wait 2 ms\n    wait 5 ms\n");
    let (view, w) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |look, cx| look.set_language(lang, cx));
        let docs = cx.new(Documents::new);
        TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
    });
    let rows = [
        (["1", "1", "Wait", "waitTime=2", "0", ""], (3, 3)),
        (["1", "1", "Wait", "waitTime=5", "0", ""], (4, 4)),
    ];
    view.update(w, |v, cx| {
        show_grid(v, hand_grid(&rows, &doc.text, lang), cx)
    });
    w.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(700.)));
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        w.update(|_, cx| view.read(cx).details_scrollbar())
            .is_none(),
        "no row chosen"
    );
    let (frame, _) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
    w.simulate_click(frame.rows[1].1.center(), gpui::Modifiers::none());
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    assert!(w.debug_bounds("csv-details").is_some());
    assert!(
        w.update(|_, cx| view.read(cx).details_scrollbar())
            .is_none(),
        "the details fit"
    );
    w.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(240.)));
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    let bar = w
        .update(|_, cx| view.read(cx).details_scrollbar())
        .expect("low details scroll with a bar");
    let details = w.debug_bounds("csv-details").unwrap();
    assert!(bar.content > bar.viewport, "{bar:?}");
    assert!(
        bar.track.top() >= details.top() && bar.track.bottom() <= details.bottom(),
        "{bar:?} outside {details:?}"
    );
}

/// Package FU3-PLAN (P1, P2): what the CSV view paints is the converter's table and its
/// refusals: the painted cells of each row are the row's line, its six cells and the converter's
/// source lines; a refusal row is the converter's reason word and detail in the window's
/// language, and a line the packs map to no CSV form is `No mapping` / `대응 없음` with its role
/// and member. Catches a painted value the view made itself from the CSV text or the source. The
/// table and the refusal are hand values (C-F24 of the independent review of FU3).
#[gpui::test]
fn the_painted_csv_view_is_the_converter_s_table_and_refusals(cx: &mut gpui::TestAppContext) {
    use hbs_workspace::scenario_file::{Reason, Refusal};
    let doc = hbs_workspace::fixtures::snapshot_lf(ACTION_EVENT_HBT);
    let (view, w) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        let docs = cx.new(Documents::new);
        TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
    });
    w.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(600.)));
    let grid = hand_grid(&ACTION_EVENT_ROWS, &doc.text, hbs_ui::UiLanguage::English);
    view.update(w, |v, cx| show_grid(v, grid, cx));
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    let (_, painted) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
    let painted: Vec<Vec<String>> = painted
        .iter()
        .map(|cells| cells.iter().map(|c| c.to_string()).collect())
        .collect();
    assert_eq!(
        painted,
        [
            ["2", "1", "1", "Send", "", "0", "", "line 5"],
            ["3", "1", "2", "Wait", "waitTime=3", "0", "", "line 7"],
            [
                "4",
                "1",
                "3",
                "Send",
                "text=;count=0;flag=false",
                "0",
                "",
                "line 9"
            ],
            [
                "5",
                "1",
                "4",
                "Receive",
                "text=pulse",
                "7",
                "",
                "lines 11–12"
            ],
        ]
        .map(|row| row.map(String::from).to_vec())
    );
    let errors = [Refusal {
        line: 5,
        original: "      expect uart.line contains \"READY\"".into(),
        reason: Reason::Unmapped,
        detail: "uart.line".into(),
        translated: None,
    }];
    for (lang, reason) in [
        (hbs_ui::UiLanguage::English, "No mapping"),
        (hbs_ui::UiLanguage::Korean, "대응 없음"),
    ] {
        view.update(w, |v, cx| {
            show_grid(v, crate::csv_grid::Grid::refusals(&errors, lang), cx)
        });
        w.run_until_parked();
        w.update(|window, cx| window.draw(cx).clear(cx));
        let (_, painted) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
        assert_eq!(
            painted[0].iter().map(|c| c.as_str()).collect::<Vec<_>>(),
            [
                "5",
                reason,
                "uart.line",
                "expect uart.line contains \"READY\""
            ]
        );
    }
}

/// P5 of package FU3-PLAN (UIX owner check 3, 견본 6판 `csvRefusals`): the note of a refused
/// conversion stands at the right end of the strip, apart from its title; the conversion's
/// counts follow its title. Catches the note glued to the end of the title.
#[gpui::test]
fn the_refusal_note_stands_at_the_right_end_of_the_strip(cx: &mut gpui::TestAppContext) {
    use hbs_workspace::scenario_file::{Reason, Refusal};
    let doc = hbs_workspace::fixtures::snapshot_lf("test 1\n");
    let (view, w) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |look, cx| {
            look.set_language(hbs_ui::UiLanguage::English, cx)
        });
        let docs = cx.new(Documents::new);
        TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
    });
    w.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(400.)));
    let errors = [Refusal {
        line: 1,
        original: "test 1".into(),
        reason: Reason::Structure,
        detail: "a test without steps has no CSV row".into(),
        translated: None,
    }];
    view.update(w, |v, cx| {
        show_grid(
            v,
            crate::csv_grid::Grid::refusals(&errors, hbs_ui::UiLanguage::English),
            cx,
        )
    });
    w.run_until_parked();
    w.update(|window, cx| window.draw(cx).clear(cx));
    let note = w
        .debug_bounds("text:A CSV file is made only when every line converts")
        .expect("the note");
    let title = w
        .debug_bounds("text:1 lines of Unknown file have no CSV form")
        .expect("the title");
    let strip = w.debug_bounds("format-note").expect("the note's place");
    assert!(
        (strip.right() - note.right()).abs() < gpui::px(1.),
        "{note:?} does not end at {strip:?}"
    );
    assert!(
        note.left() > title.right() + gpui::px(40.),
        "{note:?} {title:?}"
    );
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
    let rows = [(["1", "1", "Send", params, "0", ""], (3, 3))];
    w.simulate_resize(gpui::size(gpui::px(675.), gpui::px(420.)));
    w.run_until_parked();
    view.update(w, |v, cx| {
        show_grid(
            v,
            hand_grid(&rows, &doc.text, hbs_ui::UiLanguage::English),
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
                // The body size of UI 18: the CSV table's code is chrome text (review L1).
                gpui::px(18. * 0.875),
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
        cell.size.width >= required && cell.size.height + gpui::px(0.5) >= gpui::px(18. * 0.875),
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
    let rows = [
        (["1", "1", "Wait", "waitTime=1", "0", ""], (3, 3)),
        (["1", "2", "Wait", "waitTime=2", "0", ""], (5, 5)),
        (["1", "2", "Wait", "waitTime=3", "0", ""], (6, 6)),
        (["1", "3", "Wait", "waitTime=4", "0", ""], (8, 8)),
    ];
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
                hand_grid(&rows, &doc.text, hbs_ui::UiLanguage::English),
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
