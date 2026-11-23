//! The close case alone uses the fault simulator of contract 44. The process that receives
//! control EOF, safes, writes the record and exits is the installed production engine.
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
use std::{fs, path::Path};

const TEST: &str = "uses supply main\n\ntest Close during output\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n";
const FAULTS: &str = "schema = 1\n\n[[fault]]\nrole = \"main\"\nmember = \"set\"\noccurrence = 1\nkind = \"no_reply\"\n";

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
    let inputs = crate::support::engine::install(&scratch);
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
