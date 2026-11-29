//! Exercise the observations shared with the native scene runner on the windowless platform.
mod simulation;

use crate::support::{AppHarness, ScratchApp, engine::copy_folder};
use gpui::TestAppContext;
use hbs_workspace::{NavTarget, Target};

fn boot(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness) {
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

#[gpui::test]
fn result_scene_selects_rails_evidence_among_three_saved_outcomes(cx: &mut TestAppContext) {
    let (scratch, mut app) = boot(cx, "uix-result-history");
    let root = scratch.project_path(".hbstudio/runs");
    let raw = [
        (
            "20260101T000000Z",
            "00000001",
            include_str!("../../../../fixtures/s9/measurements/rails.run.jsonl"),
        ),
        (
            "20260101T173100Z",
            "00000002",
            include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl"),
        ),
        (
            "20260102T160500Z",
            "00000003",
            hbs_runs::fixtures::FIRST_STOP_RECORD,
        ),
    ];
    for (utc, id, record) in raw {
        let (header, body) = record.split_once('\n').unwrap();
        let (old_start, old_id) = if id == "00000003" {
            ("20260101T000000Z", "00000001")
        } else {
            ("*", "*")
        };
        let header = header
            .replace(
                &format!(r#""started_utc":"{old_start}""#),
                &format!(r#""started_utc":"{utc}""#),
            )
            .replace(&format!(r#""run":"{old_id}""#), &format!(r#""run":"{id}""#));
        scratch.write(
            &root.join(format!("{utc}-{id}")).join("run.jsonl"),
            format!("{header}\n{body}").as_bytes(),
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
        let (frame, metrics) = app.read(|_, cx| {
            (
                view.read(cx).frame(),
                shell.read(cx).frame().metrics.unwrap(),
            )
        });
        let column = main.cx.debug_bounds("results-history-column").unwrap();
        assert_eq!(column.size.width, gpui::px(330.));
        let rows = &frame.history_rows;
        assert_eq!(rows.len(), 3);
        let source = lang.label("Simulation", "시뮬레이션");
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
                lang.label("stopped", "정지 완료"),
                "20260102T160500Z",
            ),
        ]) {
            let label = format!("{time} UTC · {source} · {dut}");
            assert_eq!(row.label.as_deref(), Some(label.as_str()));
            assert_eq!(row.detail.as_deref(), Some(chip));
            assert_eq!(row.selected, index == 0);
            assert!(app.read(|_, cx| view.read(cx).history_tooltip(index).unwrap().contains(utc)));
            let name_bounds = crate::lang::painted_at(&mut main, &label).unwrap();
            let chip_bounds = crate::lang::painted_at(&mut main, chip).unwrap();
            assert!(
                column.left() <= name_bounds.left() && name_bounds.right() <= chip_bounds.left()
            );
            assert!(chip_bounds.right() <= column.right());
            for (words, bounds, font_size) in [
                (label.as_str(), name_bounds, metrics.body_size()),
                (chip, chip_bounds, metrics.secondary_size()),
            ] {
                let measured = main.update(|w, _| {
                    let run = gpui::TextRun {
                        len: words.len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    };
                    w.text_system()
                        .shape_line(words.to_owned().into(), gpui::px(font_size), &[run], None)
                        .width
                });
                assert!(
                    bounds.size.width >= measured,
                    "{words:?} has {bounds:?}, needs {measured:?}"
                );
            }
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
