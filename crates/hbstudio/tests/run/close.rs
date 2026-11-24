//! Window close uses the production engine and a fault simulator holding one call.
//! The stop replay waits for the actual control request before acknowledging and finishing.
use super::{
    events::{Events, os_exit, supervisor},
    real::{choose_dut, confirm_file, events, launch},
};
use crate::{
    start,
    support::{AppHarness, ScratchApp},
};
use gpui::TestAppContext;
use hbs_runs::{EntryState, HistoryState, Phase, RunsEvent};
use hbs_view_run::ConfirmState;
use hbstudio::fixtures::part4 as hand;
use std::{cell::RefCell, fs, path::Path, rc::Rc};

const TEST: &str = "uses supply main\n\ntest Close during output\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n";
const FAULTS: &str = "schema = 1\n\n[[fault]]\nrole = \"main\"\nmember = \"set\"\noccurrence = 1\nkind = \"no_reply\"\n";

fn held_install(scratch: &ScratchApp) -> hbstudio::AppInputs {
    let inputs = crate::support::engine::install(scratch);
    let simulator = inputs
        .engine()
        .unwrap()
        .path()
        .with_file_name("hbs-sim.exe");
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-sim-faults.exe"),
        &simulator,
    )
    .unwrap();
    scratch.write(
        &simulator.with_file_name("hbs-sim.exe.faults"),
        FAULTS.as_bytes(),
    );
    scratch.write(&scratch.project_path(hand::TEST_PATH), TEST.as_bytes());
    inputs
}

#[gpui::test]
async fn closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app(
    first: &mut TestAppContext,
    next: &mut TestAppContext,
) {
    if supervisor(
        "run::close::closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app",
    ) {
        return;
    }
    let scratch = ScratchApp::new("joined-eof-history");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = held_install(&scratch);
    let (mut h, _) = launch(first, &scratch, inputs.clone());
    choose_dut(&mut h, &scratch);
    let (runs, station) = events(&mut h);
    confirm_file(&mut h, ConfirmState::Run);
    let folder = loop {
        if let RunsEvent::Changed(s) = runs.next().await
            && let Some(run) = &s.current
        {
            assert_ne!(
                run.phase,
                Phase::Ended,
                "ended before the test frame was observed: {:?}",
                run.outcome
            );
            if run.phase == Phase::Running
                && run.frames.iter().any(|f| f.title == "Close during output")
            {
                break run.folder.clone().unwrap();
            }
        }
    };
    // NoReply keeps this run from passing whether the first call precedes or follows the frame.
    // The subscribed model observes the OS exit even after the close action removed the
    // window. The close itself never waits for the child or kills it.
    start::request_close(&mut h);
    h.settle();
    assert!(h.read(|app, _| app.main_window()).is_none());
    let _observed_code = os_exit(&station).await;
    let text = fs::read_to_string(folder.join("run.jsonl")).unwrap();
    let lines: Vec<_> = text.lines().collect();
    // Record keys and their hand expectations belong to the data file shared by these assertions.
    let mut expectations = include_str!("close-record.cases").lines();
    assert_eq!(expectations.next(), Some("hbs-cases 1 app-close"));
    let positions: Vec<_> = expectations
        .map(|expectation| {
            let (label, fragments) = expectation.split_once('\t').unwrap();
            lines
                .iter()
                .position(|line| {
                    fragments
                        .split('\t')
                        .all(|fragment| line.contains(fragment))
                })
                .unwrap_or_else(|| panic!("missing {label} in the recorded close"))
        })
        .collect();
    let [lost, safe, end, tail] = positions.as_slice() else {
        panic!("four hand expectations required");
    };
    assert!(lost < safe && safe < end && end < tail);
    assert_eq!(*tail, lines.len() - 1);
    drop(h);
    next.executor().allow_parking();
    let mut restarted = AppHarness::start(next, inputs).unwrap();
    restarted.settle();
    let service = restarted.read(|a, _| a.models().runs().unwrap().clone());
    let history = restarted
        .cx
        .read(|cx| service.read(cx).snapshot().history.clone());
    let HistoryState::Ready(rows) = history else {
        panic!("restored project history: {history:?}");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].folder, folder);
    assert!(matches!(
        &rows[0].state,
        EntryState::Recorded { complete: true, .. }
    ));
    let events = Events::watch(&mut restarted, &service);
    service
        .update(&mut restarted.cx, |runs, cx| runs.open_record(&folder, cx))
        .unwrap();
    loop {
        if let RunsEvent::Opened {
            folder: opened,
            results,
        } = events.next().await
        {
            assert_eq!(opened, folder);
            let result = results.unwrap();
            assert_eq!(result.result().tests.len(), 1);
            assert_eq!(result.result().tests[0].verdict.kind().as_str(), "aborted");
            assert!(
                result
                    .end_states()
                    .iter()
                    .any(|s| s.channel.role.as_str() == "main"
                        && s.channel.state.as_str() == "confirmed")
            );
            break;
        }
    }
    restarted.settle();
    let shown = restarted.read(|a, cx| a.results_view().unwrap().read(cx).frame().shown.unwrap());
    assert!(
        shown
            .rows
            .iter()
            .any(|r| r.title.as_ref() == "Close during output" && r.word.as_ref() == "중단")
    );
    scratch.finish();
}

#[gpui::test]
async fn both_stop_commands_send_one_request_and_show_acknowledgement_then_completion(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion",
    ) {
        return;
    }
    let scratch = ScratchApp::new("joined-stop");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let (mut h, _) = launch(cx, &scratch, inputs);
    choose_dut(&mut h, &scratch);
    for (button, run_id) in [(false, "00000001"), (true, "00000002")] {
        let folder = scratch
            .root()
            .join("stop-records")
            .join(format!("20260101T000000Z-{run_id}"));
        let path = folder.to_str().unwrap().replace('\\', "/");
        let script = include_str!("stop.script")
            .replace("@FOLDER@", &path)
            .replace("@RUN@", run_id);
        fs::write(hbs_testkit::peer::script_path(&program), &script).unwrap();
        scratch.write(
            &folder.join("run.jsonl"),
            include_str!("stop.run.jsonl")
                .replace("@RUN@", run_id)
                .as_bytes(),
        );
        let states = Rc::new(RefCell::new(Vec::new()));
        let observed = states.clone();
        let panel = h.read(|a, _| a.run_panel().unwrap());
        let service = h.read(|a, _| a.models().runs().unwrap().clone());
        let _panel_events = h.cx.update(|cx| {
            cx.subscribe(&service, move |_, event: &RunsEvent, cx| {
                if let RunsEvent::Changed(snapshot) = event
                    && let Some(run) = &snapshot.current
                    && matches!(run.phase, Phase::StopRequested | Phase::Ended)
                {
                    observed
                        .borrow_mut()
                        .push((run.id, run.phase, panel.read(cx).frame().status));
                }
            })
        });
        let (runs, station) = events(&mut h);
        confirm_file(&mut h, ConfirmState::Run);
        let active = loop {
            let run = super::events::phase(&runs, Phase::Running).await;
            if run
                .frames
                .iter()
                .any(|frame| frame.title == "Power-on boot check")
            {
                break run;
            }
        };
        h.settle();
        h.main_window().draw();
        let shell = crate::scenario::shell(&h);
        let refused = h.main_window().update(|w, cx| {
            shell.update(cx, |s, cx| s.run_command(hbstudio::COMMAND_PICK_DUT, w, cx))
        });
        assert!(
            matches!(refused, Err(hbs_shell::ShellError::Unavailable {reason, ..}) if reason.as_str() == "실행 중")
        );
        if button {
            let mut main = h.main_window();
            let bounds = main
                .cx
                .debug_bounds("run-stop-label")
                .expect("rendered stop button");
            main.cx
                .simulate_click(bounds.center(), gpui::Modifiers::none());
        } else {
            crate::scenario::press(&mut h, "shift-f5");
        }
        let acknowledged = super::events::phase(&runs, Phase::StopRequested).await;
        assert_eq!(acknowledged.id, active.id);
        let ended = super::events::phase(&runs, Phase::Ended).await;
        assert_eq!(ended.id, active.id);
        let outcome = ended.outcome.as_ref().unwrap();
        assert_eq!(outcome.cause, hbs_runs::EndCause::Stopped);
        assert_eq!(ended.folder.as_deref(), Some(folder.as_path()));
        let result = outcome.results.as_ref().unwrap();
        assert!(result.result().complete);
        assert_eq!(result.result().tests.len(), 1);
        assert_eq!(result.result().tests[0].verdict.kind().as_str(), "aborted");
        assert_eq!(os_exit(&station).await, 0);
        h.settle();
        let panel = h.read(|a, cx| a.run_panel().unwrap().read(cx).frame());
        assert_eq!(panel.status.as_deref(), Some("정지 완료"));
        let words = states.borrow();
        let requested = words
            .iter()
            .position(|(id, phase, word)| {
                *id == active.id
                    && *phase == Phase::StopRequested
                    && word.as_deref() == Some("정지 요청됨")
            })
            .expect("panel observed the stop acknowledgement");
        let finished = words
            .iter()
            .position(|(id, phase, word)| {
                *id == active.id && *phase == Phase::Ended && word.as_deref() == Some("정지 완료")
            })
            .expect("panel observed completion");
        assert!(requested < finished);
        let journal = hbs_testkit::peer::journal_path(&program);
        let requests = fs::read_to_string(&journal).unwrap();
        let stop = hbs_station::ControlMethod::Stop.as_str();
        let expected = script
            .lines()
            .filter_map(|l| l.strip_prefix("> "))
            .find(|l| l.contains(stop))
            .unwrap();
        assert_eq!(
            requests
                .lines()
                .filter(|line| line.contains(stop))
                .collect::<Vec<_>>(),
            [expected]
        );
        fs::rename(&journal, folder.join("received.journal")).unwrap();
    }
    scratch.finish();
}
