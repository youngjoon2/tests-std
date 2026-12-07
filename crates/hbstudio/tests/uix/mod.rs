//! Exercise the observations shared with the native scene runner on the windowless platform.
pub(crate) mod simulation;

use crate::support::{AppHarness, ScratchApp, engine::copy_folder};
use gpui::TestAppContext;
use hbs_workspace::{NavTarget, Target};

pub(crate) fn boot(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness) {
    let scratch = ScratchApp::new(name);
    copy_folder(
        &hbs_workspace::fixtures::example_project(),
        scratch.project_root(),
    )
    .unwrap();
    copy_folder(
        &hbs_workspace::fixtures::product_place(),
        scratch.product_place(),
    )
    .unwrap();
    cx.executor().allow_parking();
    let mut app = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    app.settle();
    app.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    app.settle();
    app.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(scratch.project_path("duts/ecu_a.dut.toml").into()),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
        a.open_document(
            &scratch.project_path("tests/boot.hbt"),
            NavTarget::Start,
            cx,
        );
    });
    app.settle();
    (scratch, app)
}

#[gpui::test]
fn halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion(
    cx: &mut TestAppContext,
) {
    use hbs_runs::{DebugState, Known};
    use hbs_schema::{ClockName, Source};
    use hbs_station::monitor::ShownMonitor;
    let (scratch, mut app) = boot(cx, "uix-monitor");
    app.cx
        .update(|cx| simulation::halt(&app.assembly, scratch.project_root(), cx))
        .unwrap();
    app.settle();
    app.read(|a, cx| {
        let state = a.models().station().unwrap().read(cx).snapshot();
        let ShownMonitor::Run(monitor) = state.monitor() else {
            panic!("expected the simulated run monitor")
        };
        let runs = a.models().runs().unwrap().read(cx).snapshot();
        let run = runs.current.as_ref().unwrap();
        assert_eq!(run.generation, monitor.generation);
        assert_eq!(run.engine_run.as_deref(), Some(monitor.run.as_ref()));
        let halt = run.debug.as_ref().unwrap();
        assert_eq!(halt.state, Known::Known(DebugState::AtBreakpoint));
        let step = halt.step.as_ref().unwrap();
        assert_eq!(step.line, 25);
        let docs = a.models().documents().read(cx);
        let saved = docs.snapshot(docs.ids()[0]).unwrap();
        let stops = docs.breakpoints(saved.id).unwrap();
        assert_eq!(stops.entries().len(), 2);
        assert!(stops.contains(saved.text.lines()[22].id));
        assert!(stops.contains(saved.text.lines()[24].id));
        assert_eq!(step.input, run.request.file.digest);
        assert_eq!(
            run.request.file.path.as_ref(),
            scratch.project_path("tests/boot.hbt")
        );
        let values = monitor.monitor.last_readings();
        assert_eq!(values.len(), 4);
        assert!(
            values
                .iter()
                .all(|v| v.source == Known::Known(Source::Simulated)
                    && v.clock == Known::Known(ClockName::Virtual))
        );
        assert_eq!(
            values
                .iter()
                .map(|r| (r.role.as_str(), r.reading.as_str()))
                .collect::<Vec<_>>(),
            [
                ("ign", "state"),
                ("main", "current"),
                ("main", "voltage"),
                ("uart", "line")
            ]
        );
    });
    let shell = app.read(|a, _| a.shell().unwrap());
    let mut main = app.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel("hbstudio.panel.monitor", false, w, cx)
        })
    })
    .unwrap();
    main.draw();
    app.settle();
    app.read(|a, cx| {
        let rows = a.monitor_panel().unwrap().read(cx).rows();
        let current = rows
            .iter()
            .find(|r| {
                r.cells
                    .as_ref()
                    .is_some_and(|c| c[0].as_ref() == "main.current.value")
            })
            .unwrap();
        let uart = rows
            .iter()
            .find(|r| {
                r.cells
                    .as_ref()
                    .is_some_and(|c| c[0].as_ref() == "uart.line.text")
            })
            .unwrap();
        use hbs_ui::debug_display::StripSample::Level;
        assert_eq!(
            current.strip.as_ref().unwrap().samples(),
            &[Level(0.18), Level(0.20), Level(0.21)]
        );
        let voltage = rows
            .iter()
            .find(|r| {
                r.cells
                    .as_ref()
                    .is_some_and(|c| c[0].as_ref() == "main.voltage.value")
            })
            .unwrap();
        let relay = rows
            .iter()
            .find(|r| {
                r.cells
                    .as_ref()
                    .is_some_and(|c| c[0].as_ref() == "ign.state.value")
            })
            .unwrap();
        assert_eq!(
            voltage.strip.as_ref().unwrap().samples(),
            &[Level(12.), Level(12.), Level(12.)]
        );
        assert!(relay.strip.is_none());
        assert!(uart.strip.is_none());
    });
    drop(app);
    scratch.finish();
}

/// MON-FIX2 (J166) through the assembly: in one engine session the next run has the ended run's
/// id. The halted run of the scene ends; the station's monitor of it is its first and finished,
/// and its plan (the open document's) gives the supply's current a strip. The next run, of the
/// same engine session and id, answered its start and sent nothing yet; it was asked to start when
/// the station's next run monitor number was 2, and its test file's bytes are not the open
/// document's (no plan of its own: no strip). The monitor's head keeps the ended run's end word
/// and strip over its values; the next run's first batch (number 2) heads the next run's values
/// with its state and without the ended run's plan. The slips: the next run's state put over the
/// ended run's values (facts found by engine session and id alone), the ended run's plan found
/// again for the next run (roles found once per engine session and id).
#[gpui::test]
fn the_next_run_of_an_id_in_one_engine_session_gets_its_own_head_and_plan(cx: &mut TestAppContext) {
    use hbs_runs::{Phase, RunView};
    use hbs_station::monitor::{MonitorSnapshot, RunMonitor};
    use std::sync::Arc;
    let (scratch, mut app) = boot(cx, "uix-mon-fix2");
    app.cx
        .update(|cx| simulation::halt(&app.assembly, scratch.project_root(), cx))
        .unwrap();
    app.settle();
    let shell = app.read(|a, _| a.shell().unwrap());
    // A run's start brings the run panel forward in the dock: the monitor is shown again before
    // each look, as a person does.
    let show = |app: &mut AppHarness| {
        let mut main = app.main_window();
        main.update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel("hbstudio.panel.monitor", false, w, cx)
            })
        })
        .unwrap();
        main.draw();
        app.settle();
    };
    show(&mut app);
    let (runs, station, panel) = app.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
            a.monitor_panel().unwrap(),
        )
    });
    // The head's words and whether the supply's current has a strip.
    let look = |app: &AppHarness| {
        app.read(|_, cx| {
            let p = panel.read(cx);
            let strip = p
                .rows()
                .iter()
                .find(|r| {
                    r.cells
                        .as_ref()
                        .is_some_and(|c| c[0].as_ref() == "main.current.value")
                })
                .map(|r| r.strip.is_some());
            (p.head().map(|h| h.text.to_string()), strip)
        })
    };
    let words = |run: &RunView| {
        [
            hbs_schema::language::Language::English,
            hbs_schema::language::Language::Korean,
        ]
        .map(|lang| run.state_words(lang))
    };
    let current = |snapshot: &hbs_runs::RunsSnapshot| -> RunView {
        (**snapshot.current.as_ref().unwrap()).clone()
    };
    // The halted run ends; the station's monitor of it is its first run monitor, finished.
    let mut ended = (*app.read(|_, cx| runs.read(cx).snapshot())).clone();
    let mut view = current(&ended);
    view.phase = Phase::Ended;
    view.debug = None;
    // The hand end of a run that finished clean.
    view.outcome = hbs_runs::fixtures::ended().current.unwrap().outcome.clone();
    ended.current = Some(Arc::new(view.clone()));
    let first = app.read(|_, cx| {
        let mut state = (*station.read(cx).snapshot()).clone();
        let held = Arc::make_mut(state.run_monitor.as_mut().unwrap());
        let monitor = Arc::make_mut(&mut held.monitor);
        monitor.opened = 1;
        monitor.finished = true;
        state
    });
    let held = first.run_monitor.clone().unwrap();
    app.cx.update(|cx| {
        station.update(cx, |s, cx| {
            hbs_station::fixtures::publish(s, first.clone(), cx)
        });
        runs.update(cx, |r, cx| {
            hbs_runs::fixtures::publish(r, ended.clone(), cx)
        });
    });
    app.settle();
    show(&mut app);
    let (ended_head, strip) = look(&app);
    let ended_head = ended_head.unwrap();
    assert!(
        words(&view)
            .iter()
            .any(|w| ended_head.ends_with(w.as_str())),
        "{ended_head}"
    );
    assert_eq!(
        strip,
        Some(true),
        "the ended run's plan gives the current a strip"
    );
    // The next run of the same engine session and id: started, running, nothing sent.
    let mut next = ended.clone();
    let mut run = current(&next);
    run.id = hbs_runs::fixtures::run_of_no_series().id;
    run.phase = Phase::Running;
    run.outcome = None;
    run.monitor_from = 2;
    Arc::make_mut(&mut run.request).file.digest =
        hbs_schema::Digest::new(&format!("sha256:{}", "f".repeat(64))).unwrap();
    next.current = Some(Arc::new(run.clone()));
    app.cx
        .update(|cx| runs.update(cx, |r, cx| hbs_runs::fixtures::publish(r, next, cx)));
    app.settle();
    show(&mut app);
    assert_eq!(look(&app), (Some(ended_head.clone()), Some(true)));
    // Its first batch: the station's run monitor number 2 of the same engine session and id.
    let mut opened = first;
    opened.run_monitor = Some(Arc::new(RunMonitor {
        generation: held.generation,
        run: held.run.clone(),
        monitor: Arc::new(MonitorSnapshot {
            session: held.monitor.session.clone(),
            batches: held.monitor.batches.iter().take(1).cloned().collect(),
            opened: 2,
            ..Default::default()
        }),
    }));
    app.cx
        .update(|cx| station.update(cx, |s, cx| hbs_station::fixtures::publish(s, opened, cx)));
    app.settle();
    show(&mut app);
    let (head, strip) = look(&app);
    let head = head.unwrap();
    assert_ne!(head, ended_head);
    assert!(
        words(&run).iter().any(|w| head.ends_with(w.as_str())) && head.contains(&*held.run),
        "{head}"
    );
    assert_eq!(
        strip,
        Some(false),
        "the next run has no plan of its own bytes"
    );
    drop(app);
    scratch.finish();
}
#[gpui::test]
fn dragging_the_zoomed_monitor_bar_reveals_the_ages_and_simulation_strips(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, TextRun, font, point, px, size};
    use hbs_ui::debug_display::StripSample::Level;

    let native = gpui_platform::current_platform(false).text_system();
    let mut fonts = TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, native);
    let (scratch, mut app) = boot(&mut fonts, "uix-zoom-monitor-scroll");
    crate::lang::set_language(&mut app, hbs_workspace::Language::English);
    app.cx
        .update(|cx| simulation::halt(&app.assembly, scratch.project_root(), cx))
        .unwrap();
    app.settle();
    let shell = app.read(|a, _| a.shell().unwrap());
    let mut main = app.main_window();
    main.cx.simulate_resize(size(px(1400.), px(860.)));
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            // The Studio layout with its right region open, as before the first screen closed
            // it (review L12): the bottom dock then clips the zoomed trend.
            s.set_open(hbs_shell::Region::Right, true, w, cx);
            s.activate_panel("hbstudio.panel.monitor", false, w, cx)
        })
    })
    .unwrap();
    for _ in 0..4 {
        main.key("ctrl-=");
        app.settle();
    }
    main.draw();
    let metrics = app.read(|_, cx| shell.read(cx).frame().metrics.unwrap());
    assert_eq!(metrics.rem_pixels(1.), 18.);
    let viewport = main.cx.debug_bounds("monitor-viewport").unwrap();
    let clock = "text:Clock · Interval";
    let interval = "text:Virtual · 20 ms..20 ms";
    let before_header = main.cx.debug_bounds(clock).unwrap();
    let before_cell = main.cx.debug_bounds(interval).unwrap();
    assert!(
        main.cx
            .debug_bounds("monitor-strip-1")
            .is_none_or(|r| r.right() > viewport.right()),
        "the assembled dock should initially clip the trend at UI 18: {viewport:?}"
    );

    // Grab the left end of the thumb and drag to the track's opposite end.
    // Both coordinates belong to the monitor's viewport in the assembled shell.
    let start = point(viewport.left() + px(4.), viewport.bottom() - px(2.));
    let end = point(viewport.right() - px(2.), start.y);
    main.cx
        .simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    main.draw();
    main.cx
        .simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    main.draw();
    main.cx
        .simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    main.draw();
    assert_eq!(main.cx.debug_bounds("monitor-viewport"), Some(viewport));
    let header_shift = before_header.left() - main.cx.debug_bounds(clock).unwrap().left();
    let cell_shift = before_cell.left() - main.cx.debug_bounds(interval).unwrap().left();
    assert!(
        header_shift > px(1.) && (header_shift - cell_shift).abs() <= px(1.),
        "header moved {header_shift:?}, body moved {cell_shift:?}"
    );

    let age = main.cx.debug_bounds("text:Age").unwrap();
    let age_value = main.cx.debug_bounds("text:820 ms").unwrap();
    let strip = main.cx.debug_bounds("text:Strip").unwrap();
    let rows = app.read(|a, cx| a.monitor_panel().unwrap().read(cx).rows());
    assert_eq!(
        rows[1].cells.as_ref().unwrap()[0].as_ref(),
        "main.current.value"
    );
    assert_eq!(
        rows[1].strip.as_ref().unwrap().samples(),
        &[Level(0.18), Level(0.20), Level(0.21)]
    );
    assert_eq!(
        rows[2].cells.as_ref().unwrap()[0].as_ref(),
        "main.voltage.value"
    );
    assert_eq!(
        rows[2].strip.as_ref().unwrap().samples(),
        &[Level(12.), Level(12.), Level(12.)]
    );
    let current = main.cx.debug_bounds("monitor-strip-1").unwrap();
    let voltage = main.cx.debug_bounds("monitor-strip-2").unwrap();
    for (name, bounds) in [
        ("Age", age),
        ("820 ms", age_value),
        ("Strip", strip),
        ("current trend", current),
        ("voltage trend", voltage),
    ] {
        assert!(
            bounds.size.width > px(0.)
                && bounds.size.height > px(0.)
                && viewport.intersect(&bounds) == bounds,
            "{name}: {bounds:?}, monitor viewport: {viewport:?}"
        );
    }
    let needed = main.update(|w, _| {
        let text = "820 ms";
        let run = TextRun {
            len: text.len(),
            font: font(hbs_ui::metrics::FONT_FAMILY),
            ..Default::default()
        };
        w.text_system()
            .shape_line(text.into(), px(metrics.ui_font_size()), &[run], None)
            .width()
    });
    assert!(
        age_value.size.width >= needed,
        "820 ms needs {needed:?}, got {age_value:?}"
    );
    assert!((age.left() - age_value.left()).abs() <= px(2.));
    assert!(age_value.right() <= current.left() && current.top() >= age_value.bottom());
    for chart in [current, voltage] {
        assert!(
            (strip.left() - chart.left()).abs() <= px(2.) && chart.size.width >= strip.size.width
        );
    }
    drop(app);
    scratch.finish();
}

#[gpui::test]
fn result_scene_selects_rails_evidence_among_three_saved_outcomes(cx: &mut TestAppContext) {
    let (scratch, mut app) = boot(cx, "uix-result-history");
    let root = scratch.project_path(".hbstudio/runs");
    let records = [
        (
            "20260101T000000Z-00000001",
            include_str!("../../examples/uix/record-headers/rails.jsonl"),
            hbs_runs::fixtures::RAILS_RECORD,
        ),
        (
            "20260101T173100Z-00000002",
            include_str!("../../examples/uix/record-headers/fan.jsonl"),
            include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl"),
        ),
        (
            "20260102T160500Z-00000003",
            include_str!("../../examples/uix/record-headers/stop.jsonl"),
            hbs_runs::fixtures::FIRST_STOP_RECORD,
        ),
    ];
    for (folder, header, original) in records {
        let (_, events) = original.split_once('\n').unwrap();
        scratch.write(
            &root.join(folder).join("run.jsonl"),
            format!("{header}{events}").as_bytes(),
        );
    }
    let rails = include_bytes!("../../../../fixtures/s9/measurements/rails.hbt");
    scratch.write(
        &root.join("inputs/e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26"),
        rails,
    );
    let selected = root.join("20260101T000000Z-00000001");
    let (shell, runs) = app.read(|a, _| (a.shell().unwrap(), a.models().runs().cloned().unwrap()));
    let mut main = app.main_window();
    main.cx
        .simulate_resize(gpui::size(gpui::px(1400.), gpui::px(860.)));
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, false, w, cx)
        })
    })
    .unwrap();
    main.update(|_, cx| runs.update(cx, |runs, cx| runs.read_history(&root, cx)))
        .unwrap();
    main.draw();
    let view = app.read(|a, _| a.results_view().unwrap());
    for (setting, lang) in crate::lang::LANGUAGES {
        crate::lang::set_language(&mut app, setting);
        main.draw();
        main.update(|_, cx| view.update(cx, |v, cx| v.select_history_record(&selected, cx)))
            .unwrap();
        main.draw();
        let frame = app.read(|_, cx| view.read(cx).frame());
        let column = main.cx.debug_bounds("results-history-column").unwrap();
        assert_eq!(column.size.width, gpui::px(330.));
        let rows = &frame.history_rows;
        assert_eq!(rows.len(), 3);
        let source = lang.label("Simulation", "시뮬레이션");
        // Package UXR-RUN (contract change UXR-C2, `ux.md` 7): the date and the test file of
        // each record's header (`examples/uix/record-headers`) are in the row.
        let files = ["rails.hbt", "*", "two.hbt"];
        let dates = ["2026-01-01", "2026-01-01", "2026-01-02"];
        for ((index, row), (time, dut, chip, utc)) in rows.iter().enumerate().zip([
            (
                "00:00",
                "board_a",
                lang.label("1 failed", "실패 1"),
                "20260101T000000Z",
            ),
            (
                "17:31",
                "rig_a",
                lang.label("2 passed", "통과 2"),
                "20260101T173100Z",
            ),
            (
                "16:05",
                "board_a",
                lang.label("Stopped", "정지 완료"),
                "20260102T160500Z",
            ),
        ]) {
            let label = format!(
                "{} {time} UTC · {} · {source} · {dut}",
                dates[index], files[index]
            );
            assert_eq!(row.label.as_deref(), Some(label.as_str()));
            assert_eq!(row.detail.as_deref(), Some(chip));
            assert_eq!(row.selected, index == 0);
            let tooltip = app.read(|_, cx| view.read(cx).history_tooltip(index).unwrap());
            let folder = root.join(format!("{utc}-{:08}", index + 1));
            for part in [
                format!("{} · {utc} UTC", lang.label("Record", "기록")),
                folder.display().to_string(),
                lang.label("Exit code", "종료 코드").to_owned(),
                format!("DUT {dut}"),
            ] {
                assert!(tooltip.contains(&part), "missing {part:?} in {tooltip:?}");
            }
            // The row's label is drawn in pieces whose names give their room first (package
            // UXR-RUN2): the date and time stand whole in the column before the chip, and the
            // file name starts before it. (At this column width the fixed words leave the names
            // their least width, and the row's place clips the DUT's name: the whole row is the
            // tooltip.)
            let mut piece = |selector: String| -> gpui::Bounds<gpui::Pixels> {
                let selector: &'static str = Box::leak(selector.into_boxed_str());
                main.cx
                    .debug_bounds(selector)
                    .unwrap_or_else(|| panic!("no {selector}"))
            };
            let first = piece(format!("tree-label-fixed-{index}-0"));
            let file_name = piece(format!("tree-label-name-{index}-0"));
            let chip_bounds = crate::lang::painted_at(&mut main, chip).unwrap();
            assert!(
                column.left() <= first.left()
                    && first.right() <= chip_bounds.left()
                    && file_name.left() < chip_bounds.left(),
                "{index}: column {column:?}, first {first:?}, file {file_name:?}, chip {chip_bounds:?}"
            );
            assert!(chip_bounds.right() <= column.right());
        }
    }
    app.read(|_, cx| {
        let record = view.read(cx).frame().shown.expect("selected rails result");
        assert_eq!(record.folder.as_ref(), selected);
        assert!(record.rows.iter().any(|row| row.title.as_ref()
            == "expect main.current in 1 A .. 2 A"
            && row.verdict == hbs_schema::Verdict::Fail
            && row.evidence.iter().any(|event| event.number == 22
                && event.judgement.origin == Some(hbs_schema::Origin::Measured))));
    });
    drop(app);
    scratch.finish();
}

#[gpui::test]
fn review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged(
    cx: &mut TestAppContext,
) {
    let (scratch, mut app) = boot(cx, "uix-review");
    let path = scratch.project_path("tests/boot.hbt");
    let before = std::fs::read(&path).unwrap();
    app.cx
        .update(|cx| simulation::conversation(&app.assembly, scratch.project_root(), cx))
        .unwrap();
    app.settle();
    app.read(|a, cx| {
        let model = a.models().assist().read(cx);
        let conversation = model.conversation();
        assert_eq!(conversation.permissions.len(), 1);
        assert!(conversation.rows.iter().any(|row| {
            row.body
                .contains("I proposed changing within 3 s to within 5 s")
        }));
        assert!(
            conversation
                .rows
                .iter()
                .any(|row| row.body.contains("Edit tests/boot.hbt"))
        );
        assert_eq!(model.review().rows.len(), 1);
        let changes = model.review().changes(0).unwrap();
        assert!(
            changes
                .lines
                .iter()
                .any(|line| line.text.contains("within 3 s"))
        );
        assert!(
            changes
                .lines
                .iter()
                .any(|line| line.text.contains("within 5 s"))
        );
        let docs = a.models().documents().read(cx);
        assert!(!docs.snapshot(docs.ids()[0]).unwrap().dirty);
    });
    assert_eq!(std::fs::read(path).unwrap(), before);
    drop(app);
    scratch.finish();
}
