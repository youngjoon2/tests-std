use super::{
    events::{Events, os_exit, phase, supervisor},
    real::{choose_dut, events, launch},
};
use crate::{scenario as editor, support::ScratchApp};
use gpui::TestAppContext;
use hbs_runs::{
    DebugChanged, DebugState, EndCause, FrameKind, Known, Phase, RunsEvent, debug::RecordedPlace,
};
use hbstudio::fixtures::part4;
use std::sync::Arc;
async fn paused(events: &Events<RunsEvent>, state: DebugState, after: u64) -> Arc<DebugChanged> {
    paused_on(events, state, after, || {}).await
}
async fn paused_on(
    events: &Events<RunsEvent>,
    state: DebugState,
    after: u64,
    mut pulse: impl FnMut(),
) -> Arc<DebugChanged> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                pulse();
                if let Some(run) = &s.current {
                    assert_ne!(
                        run.phase,
                        Phase::Ended,
                        "debug run ended early: {:?}",
                        run.outcome
                    );
                    if let Some(d) = &run.debug
                        && d.state == Known::Known(state)
                        && d.token > after
                    {
                        return d.clone();
                    }
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    }
}
// GPUI advances virtual timers while parked. Run updates also drive the
// real child's heartbeat before the test performs further foreground work.
fn heartbeat(h: &mut crate::support::AppHarness) {
    h.cx.executor()
        .advance_clock(std::time::Duration::from_millis(
            hbs_station::HEARTBEAT_INTERVAL_MS,
        ));
    h.settle();
}
async fn paused_real(
    h: &mut crate::support::AppHarness,
    events: &Events<RunsEvent>,
    state: DebugState,
    after: u64,
) -> Arc<DebugChanged> {
    paused_on(events, state, after, || heartbeat(h)).await
}
fn start_debug(h: &mut crate::support::AppHarness) {
    let (dialog, list) = super::choices::open(h);
    let choices = h.cx.read(|cx| dialog.read(cx).frame().choices.unwrap());
    let file = choices
        .iter()
        .find(|choice| choice.scope == Some(hbs_runs::RunScope::File))
        .expect("file scope");
    super::choices::enter(h, &list, &file.title);
    let label = h.read(|a, cx| {
        a.models()
            .settings()
            .read(cx)
            .snapshot()
            .language()
            .labels()
    });
    let debug = label("Debug run", "디버그 실행");
    super::choices::enter(h, &list, debug);
    assert!(h.read(|a, cx| a.run_settings().unwrap().read(cx).frame().debug));
    editor::press(h, "tab");
    editor::press(h, "enter");
}
#[gpui::test]
async fn breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::stage_five::breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame",
    ) {
        return;
    }
    let scratch = ScratchApp::new("group-debug-session");
    let inputs = crate::support::engine::install(&scratch);
    const SCRIPT: &str = "import '../commands/power.hbt'\nuses supply main\nuses relay ign\n\ntest Group debug\n  call power_up psu=main sw=ign limit=2A\n  main.off\n  ign.open\n";
    scratch.write(&scratch.project_path(part4::TEST_PATH), SCRIPT.as_bytes());
    let (mut h, doc) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let group_doc = editor::open(
        &mut h,
        &scratch,
        "commands/power.hbt",
        hbs_workspace::NavTarget::Start,
    );
    let group_text = editor::text(&h, group_doc);
    let marker = group_text.as_str().find("psu.on").unwrap();
    editor::focus_view(&mut h, group_doc);
    editor::caret_at(&mut h, group_doc, marker);
    editor::press(&mut h, "f9");
    h.settle();
    assert_eq!(
        editor::open(
            &mut h,
            &scratch,
            part4::TEST_PATH,
            hbs_workspace::NavTarget::Start
        ),
        doc
    );
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, SCRIPT.find("call power_up").unwrap());
    editor::press(&mut h, "f9");
    h.settle();
    assert_eq!(
        h.read(|a, cx| a
            .models()
            .documents()
            .read(cx)
            .breakpoints(doc)
            .unwrap()
            .entries()
            .len()),
        1
    );
    let (run, session) = events(&mut h);
    start_debug(&mut h);
    let at = paused_real(&mut h, &run, DebugState::AtBreakpoint, 0).await;
    let runs_model = h.read(|a, _| a.models().runs().unwrap().clone());
    let refused = h.cx.update(|cx| {
        runs_model.update(cx, |runs, cx| {
            let folder = runs
                .snapshot()
                .current
                .as_ref()
                .unwrap()
                .folder
                .clone()
                .unwrap();
            runs.select_removal(&folder, cx).err().unwrap()
        })
    });
    assert!(
        refused
            .message_in(hbs_schema::language::Language::Korean)
            .contains("진행 중인 실행 기록")
    );
    assert!(at.step.is_some());
    assert!(
        at.frames
            .iter()
            .any(|f| f.kind == Known::Known(FrameKind::Test) && f.title == "Group debug")
    );
    let Some((Known::Known(clock), time)) = &at.at else {
        panic!("debug timestamp missing")
    };
    assert_eq!(clock.as_str(), "virtual");
    assert_eq!(time.0, 0);
    assert!(at.until.is_none());
    h.settle();
    h.main_window().draw();
    assert_eq!(
        editor::frame(&h, doc)
            .editor()
            .rows
            .iter()
            .find(|r| r.row + 1 == at.step.as_ref().unwrap().line as usize)
            .unwrap()
            .debug_marks,
        [
            Some(hbs_ui::debug_display::GutterMark::Breakpoint),
            Some(hbs_ui::debug_display::GutterMark::Position)
        ]
    );
    editor::press(&mut h, "f11");
    let inside = paused_real(&mut h, &run, DebugState::Paused, at.token).await;
    assert_ne!(inside.step, at.step);
    assert!(
        inside
            .frames
            .iter()
            .any(|f| f.kind == Known::Known(FrameKind::Group) && f.title == "power_up")
    );
    assert_eq!(inside.at, at.at);
    h.settle();
    let shell = editor::shell(&h);
    let active = h.cx.read(|cx| shell.read(cx).active_tab()).unwrap();
    let group = h
        .read(|a, cx| {
            a.models()
                .documents()
                .read(cx)
                .ids()
                .into_iter()
                .find(|id| a.tab_of(*id).as_ref() == Some(&active))
        })
        .unwrap();
    let path = editor::snapshot(&h, group).path.clone();
    assert_eq!(
        path.canonicalize().unwrap(),
        scratch
            .project_path("commands/power.hbt")
            .canonicalize()
            .unwrap(),
        "the halted frame must reveal its imported source: {:?}",
        h.read(|a, _| a
            .notices()
            .notices()
            .map(|(n, _)| n.text.clone())
            .collect::<Vec<_>>())
    );
    let actual = editor::frame(&h, group).selection().head;
    let source = editor::text(&h, group);
    let row = &source.lines()[inside.step.as_ref().unwrap().line as usize - 1];
    assert!((row.content.start..=row.content.end).contains(&actual));
    h.main_window().draw();
    assert_eq!(group, group_doc);
    assert_eq!(
        editor::frame(&h, group)
            .editor()
            .rows
            .iter()
            .find(|r| r.row == inside.step.as_ref().unwrap().line as usize - 1)
            .unwrap()
            .debug_marks[1],
        Some(hbs_ui::debug_display::GutterMark::Position)
    );
    editor::press(&mut h, "f5");
    let imported = paused_real(&mut h, &run, DebugState::AtBreakpoint, inside.token).await;
    assert_eq!(imported.step.as_ref().unwrap().line, 7);
    assert_eq!(
        imported.step.as_ref().unwrap().input,
        inside.step.as_ref().unwrap().input
    );
    h.settle();
    let documents = h.read(|a, _| a.models().documents().clone());
    let marks = Events::<hbs_workspace::LiveLineChanged>::watch(&mut h, &documents);
    editor::focus_view(&mut h, group);
    editor::caret_at(&mut h, group, group_text.as_str().find("sw.close").unwrap());
    editor::press(&mut h, "f9");
    assert!(h.cx.read(|cx| matches!(documents.read(cx).live_breakpoints(group), Some(None))));
    loop {
        marks.next().await;
        if h.cx.read(|cx| {
            documents
                .read(cx)
                .live_breakpoints(group)
                .flatten()
                .is_some_and(|r| r.steps.iter().any(|s| s.line == 8))
        }) {
            break;
        }
    }
    h.settle();
    // Replacing the set publishes the same paused position at a new token.
    let accepted = paused_real(&mut h, &run, DebugState::AtBreakpoint, imported.token).await;
    assert_eq!(accepted.step, imported.step);
    editor::press(&mut h, "f5");
    let changed = paused_real(&mut h, &run, DebugState::AtBreakpoint, accepted.token).await;
    assert_eq!(changed.step.as_ref().unwrap().line, 8);
    assert_eq!(
        changed.step.as_ref().unwrap().input,
        imported.step.as_ref().unwrap().input
    );
    editor::press(&mut h, "shift-f11");
    let outside = paused_real(&mut h, &run, DebugState::Paused, changed.token).await;
    assert_eq!(outside.step.as_ref().unwrap().line, 7);
    assert_eq!(
        outside.step.as_ref().unwrap().input,
        at.step.as_ref().unwrap().input
    );
    assert!(
        outside
            .frames
            .iter()
            .all(|f| f.kind != Known::Known(FrameKind::Group))
    );
    h.settle();
    editor::press(&mut h, "f10");
    let over = paused_real(&mut h, &run, DebugState::Paused, outside.token).await;
    assert_eq!(over.step.as_ref().unwrap().line, 8);
    assert_eq!(
        over.step.as_ref().unwrap().input,
        at.step.as_ref().unwrap().input
    );
    h.settle();
    editor::press(&mut h, "shift-f5");
    let end = loop {
        match run.next().await {
            RunsEvent::Changed(snapshot) => {
                if let Some(current) = &snapshot.current
                    && current.phase == Phase::Ended
                {
                    break current.clone();
                }
                heartbeat(&mut h);
            }
            RunsEvent::ControlError { detail, .. } => panic!("stop failed: {detail:?}"),
            _ => {}
        }
    };
    let exit = os_exit(&session).await;
    h.settle();
    let outcome = end.outcome.as_ref().unwrap();
    assert_eq!(outcome.cause, EndCause::Stopped);
    assert!(outcome.exit.is_some());
    assert!(exit >= 0);
    let record = outcome.results.as_ref().unwrap();
    let walk = record.recorded_walk().unwrap();
    assert_eq!(walk.source.as_str(), "simulated");
    assert_eq!(walk.clock.as_str(), "virtual");
    let tail = walk.points().last().unwrap();
    assert_eq!(tail.place, RecordedPlace::End);
    assert!(!record.end_states().is_empty());
    assert!(
        record
            .end_states()
            .iter()
            .all(|e| e.number < tail.number && e.source.as_str() == "simulated")
    );
    assert!(walk.points().iter().any(|p|matches!(&p.position,hbs_runs::debug::RecordedPosition::Frames(stack) if stack.iter().any(|f|f.kind==Known::Known(FrameKind::Group)))));
    let results = h.read(|a, _| a.results_view().unwrap());
    let number =
        h.cx.read(|cx| results.read(cx).frame().position.unwrap().number);
    let station_generation =
        h.read(|a, cx| a.models().station().unwrap().read(cx).snapshot().generation);
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, true, w, cx)
        })
    })
    .unwrap();
    main.draw();
    h.settle();
    editor::press(&mut h, "f11");
    h.settle();
    let next = h.cx.read(|cx| results.read(cx).frame().position.unwrap());
    assert!(next.number > number);
    assert_eq!(
        h.read(|a, cx| a.models().station().unwrap().read(cx).snapshot().generation),
        station_generation
    );
    assert_eq!(
        h.read(|a, cx| a
            .models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .unwrap()
            .phase),
        Phase::Ended
    );
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::stage_five::deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes",
    ) {
        return;
    }
    use std::fs;
    let scratch = ScratchApp::new("selected-history");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let (mut h, doc) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let (runs, station) = events(&mut h);
    editor::focus_view(&mut h, doc);
    super::real::confirm_file(&mut h, hbs_view_run::ConfirmState::Run);
    let first = phase(&runs, Phase::Ended).await;
    assert_eq!(os_exit(&station).await, 0);
    h.settle();
    let neighbor = first.folder.as_ref().unwrap().join("run.jsonl");
    let keep = fs::read(&neighbor).unwrap();
    let shared = first.request.out.join("inputs");
    let inputs = fs::read_dir(&shared)
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            let bytes = fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect::<Vec<_>>();
    assert!(!inputs.is_empty());
    let (runs, station) = events(&mut h);
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "ctrl-shift-f5");
    let second = phase(&runs, Phase::Ended).await;
    assert_eq!(os_exit(&station).await, 0);
    h.settle();
    let selected = second.folder.as_ref().unwrap();
    assert_ne!(Some(selected), first.folder.as_ref());
    let record = selected.join("run.jsonl");
    let original = fs::read(&record).unwrap();
    let panel = h.read(|a, _| a.results_view().unwrap());
    let shell = editor::shell(&h);
    for approve in [false, true] {
        h.cx.update(|cx| panel.update(cx, |p, cx| p.ask_removal(cx)))
            .unwrap();
        h.settle();
        h.main_window().draw();
        let spec = h.cx.read(|cx| {
            shell
                .read(cx)
                .confirmation()
                .unwrap()
                .read(cx)
                .spec()
                .clone()
        });
        assert_eq!((spec.initial(), spec.cancel()), (0, 0));
        assert!(spec.detail().unwrap().contains(selected.to_str().unwrap()));
        assert!(spec.detail().unwrap().contains(" B · "));
        if approve {
            editor::press(&mut h, "right");
        }
        editor::press(&mut h, "enter");
        h.settle();
        if !approve {
            assert_eq!(fs::read(&record).unwrap(), original);
        }
    }
    loop {
        if let RunsEvent::RemovalFinished { folder, result } = runs.next().await {
            assert_eq!(&folder, selected);
            result.unwrap();
            break;
        }
    }
    assert!(!selected.exists());
    assert_eq!(fs::read(neighbor).unwrap(), keep);
    for (path, bytes) in inputs {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn focused_live_keys_send_the_declared_operation_and_observation_token(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::stage_five::focused_live_keys_send_the_declared_operation_and_observation_token",
    ) {
        return;
    }
    use std::{fs, path::Path};
    let scratch = ScratchApp::new("debug-key-routing");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let (mut h, doc) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    let folder = scratch.root().join("records/20260101T000000Z-00000001");
    scratch.write(
        &folder.join("run.jsonl"),
        include_str!("stop.run.jsonl")
            .replace("@RUN@", "00000001")
            .as_bytes(),
    );
    let script = include_str!("../../../../fixtures/s5/control/focused-debug-keys.peer")
        .replace("@FOLDER@", &folder.to_str().unwrap().replace('\\', "/"));
    fs::write(hbs_testkit::peer::script_path(&program), &script).unwrap();
    let (run, session) = events(&mut h);
    editor::focus_view(&mut h, doc);
    start_debug(&mut h);
    let shell = editor::shell(&h);
    let mut token = 0;
    for (state, key) in [
        (DebugState::Running, "f6"),
        (DebugState::Paused, "f10"),
        (DebugState::Paused, "f11"),
        (DebugState::Paused, "shift-f11"),
        (DebugState::Paused, "f5"),
    ] {
        let at = paused(&run, state, token).await;
        token = at.token;
        h.settle();
        let mut main = h.main_window();
        main.update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_RUN, true, w, cx)
            })
        })
        .unwrap();
        main.draw();
        editor::press(&mut h, key);
    }
    phase(&run, Phase::Ended).await;
    assert_eq!(os_exit(&session).await, 0);
    let log = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    let method = hbs_station::ControlMethod::DebugControl.as_str();
    let actual = log
        .lines()
        .filter(|l| l.contains(method))
        .collect::<Vec<_>>();
    let expected = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .filter(|l| l.contains(method))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn pack_modal_cancel_escape_and_stale_approval_send_only_the_current_confirmed_grant(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::stage_five::pack_modal_cancel_escape_and_stale_approval_send_only_the_current_confirmed_grant",
    ) {
        return;
    }
    use hbs_station::PackOperation;
    use hbs_view_packs::fixtures as form;
    use std::{fs, path::Path};
    let scratch = ScratchApp::new("pack-confirmation");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let project = scratch.project_root();
    let script = include_str!("../../../../fixtures/s5/control/pack-modal.peer").replace(
        "@PROJECT@",
        &project.to_str().unwrap().replace('\\', "\\\\"),
    );
    fs::write(hbs_testkit::peer::script_path(&program), &script).unwrap();
    let (mut h, _) = launch(cx, &scratch, inputs);
    let shell = editor::shell(&h);
    let panel = h.read(|a, _| a.packs_panel().unwrap());
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let (_, states) = events(&mut h);
    let inspected = Events::collect(&mut h, |cx, ready| {
        cx.observe(&panel, move |panel, cx| {
            if let Some(report) = form::report(panel.read(cx)) {
                ready(report);
            }
        })
    });
    let mut main = h.main_window();
    main.update(|w, cx| {
        panel.update(cx, |p, cx| {
            form::choose(
                p,
                "C:/example/packs/example",
                "C:/example/runtime.exe",
                w,
                cx,
            )
        })
    });
    h.settle();
    h.cx.update(|cx| panel.update(cx, |p, cx| form::activate(p, PackOperation::Inspect, cx)));
    let review = inspected.next().await;
    assert_eq!(review.pin.id, "example");
    for choice in ["default", "escape", "stale", "approve"] {
        main.update(|w, cx| panel.update(cx, |p, cx| form::identity(p, "example", w, cx)));
        h.settle();
        h.cx.update(|cx| panel.update(cx, |p, cx| form::activate(p, PackOperation::Enable, cx)));
        h.settle();
        main.draw();
        let spec = h.cx.read(|cx| {
            shell
                .read(cx)
                .confirmation()
                .unwrap()
                .read(cx)
                .spec()
                .clone()
        });
        assert_eq!((spec.initial(), spec.cancel()), (0, 0));
        assert!(spec.detail().unwrap().contains(&review.pin.digest));
        if choice == "stale" {
            main.update(|w, cx| panel.update(cx, |p, cx| form::identity(p, "changed", w, cx)));
            h.settle();
        }
        if matches!(choice, "stale" | "approve") {
            editor::press(&mut h, "right");
        }
        editor::press(
            &mut h,
            if choice == "escape" {
                "escape"
            } else {
                "enter"
            },
        );
        h.settle();
        if choice != "approve" {
            let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
            assert_eq!(
                journal
                    .lines()
                    .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
                    .count(),
                1
            );
        }
    }
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(os_exit(&states).await, 0);
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    let sent = journal
        .lines()
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[1],
        script
            .lines()
            .find_map(|l| l
                .strip_prefix("> ")
                .filter(|r| r.contains(hbs_station::ControlMethod::ManagePack.as_str())))
            .unwrap()
    );
    drop(h);
    scratch.finish();
}

#[gpui::test]
async fn losing_control_at_a_breakpoint_preserves_the_recorded_cause(cx: &mut TestAppContext) {
    if supervisor("run::stage_five::losing_control_at_a_breakpoint_preserves_the_recorded_cause") {
        return;
    }
    let scratch = ScratchApp::new("debug-control-loss");
    let inputs = crate::support::engine::install(&scratch);
    let script = "uses supply main\ntest Loss\n  main.off\n";
    scratch.write(&scratch.project_path(part4::TEST_PATH), script.as_bytes());
    let (mut h, doc) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, script.find("main.off").unwrap());
    editor::press(&mut h, "f9");
    h.settle();
    let (run, session) = events(&mut h);
    start_debug(&mut h);
    // FX-START: the foreground's heartbeats are pulsed on every run update until the
    // breakpoint (as `paused_real` does for the other real-engine debug runs here), so the
    // engine's own heartbeat limit cannot run out before the test withholds them, however busy
    // the PC is; only the withholding below ends the control.
    let first = paused_real(&mut h, &run, DebugState::AtBreakpoint, 0).await;
    assert_eq!(first.step.as_ref().unwrap().line, 3);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, _| {
        hbs_station::fixtures::withhold_foreground_heartbeat(s)
    });
    // With foreground heartbeats withheld, the real engine must report its own loss,
    // without issuing any stop or debugger command in this test.
    let end = phase(&run, Phase::Ended).await;
    let outcome = end.outcome.as_ref().unwrap();
    // What the test holds is the engine's own report: one `control_lost` line with
    // `heartbeat_expired` in the run's record, the run read back as control lost, and the
    // model's end cause `ControlLost(heartbeat_expired)` from them. The engine writes its last
    // batches unconfirmed, its `run.finished` and ends; a credit the client then cannot write
    // no longer ends the session before `run.finished` reaches the model (FX-CREDIT), so the
    // cause is the engine's however busy the PC is. Every failure message names the cause the
    // model received.
    let received = &outcome.cause;
    let folder = end
        .folder
        .as_ref()
        .unwrap_or_else(|| panic!("no run folder; the model received {received:?}"));
    let record = std::fs::read_to_string(folder.join("run.jsonl"))
        .unwrap_or_else(|error| panic!("{error}; the model received {received:?}"));
    // `heartbeat_expired` is a spelling of a control loss's reason only (`hbs_wire.md` 26).
    let expired: Vec<&str> = record
        .lines()
        .filter(|line| line.contains("\"heartbeat_expired\""))
        .collect();
    assert!(
        matches!(expired.as_slice(), [line] if line.contains("\"control_lost\"")),
        "the record's heartbeat losses {expired:?}; the model received {received:?}"
    );
    let results = outcome
        .results
        .as_ref()
        .unwrap_or_else(|error| panic!("{error:?}; the model received {received:?}"));
    assert!(
        results.result().control_lost,
        "the record read back without its loss; the model received {received:?}"
    );
    assert!(
        results.result().stops.is_empty(),
        "a stop in the record; the model received {received:?}"
    );
    assert!(
        matches!(received, EndCause::ControlLost(reason) if reason.as_str() == "heartbeat_expired"),
        "the model received {received:?}"
    );
    os_exit(&session).await;
    drop(h);
    scratch.finish();
}
