//! Contract 59, 8 (ADR 0045; package AIC-R), the run model's share: over the replay peer of the
//! hand transcript `fixtures/s10/control/agent-start.transcript`, a simulation run an AI operation
//! starts. The start carries who started it as its last member (`requested_by`) and the run view
//! says so; "마지막 실행 다시" does not take it over. The masked journal must equal the
//! transcript's request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{PeerInfo, launch};
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy};
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("../../../../fixtures/s10/control/agent-start.transcript");
const GENERATION: u64 = 1;

/// The transcript's simulated run: its test file, profile and run digest by hand.
fn request(scratch: &Path) -> RunRequest {
    let digest = |fill: &str| {
        Digest::new(&format!("sha256:{}", fill.repeat(64)))
            .unwrap_or_else(|| panic!("invalid hand digest {fill}"))
    };
    let file = RunInputFile {
        path: scratch.join("answered.hbt").into(),
        digest: digest("a"),
    };
    let profile = RunInputFile {
        path: scratch.join("board_a.dut.toml").into(),
        digest: digest("c"),
    };
    RunRequest {
        target: RunTarget::Simulated,
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest("b"),
        out: scratch.into(),
    }
}

/// Acceptance 3 (package AIC-R), the start of an AI operation: with `RunChoices::started_by` the
/// start line is the transcript's, its last member who started the run; the run view says who
/// started it from the start's answer to its end; the last choices keep the files, images and
/// speed and leave who started it out. The slips: the member dropped or written before another,
/// another agent or approval sent, the run view without it, a rerun that takes it over; the run view
/// without the station's run monitor number of its start (MON-FIX2).
#[gpui::test]
async fn the_start_of_an_ai_operation_is_the_hand_transcripts_and_says_who_started_it(
    cx: &mut TestAppContext,
) {
    if supervise(
        "runs::started_by::the_start_of_an_ai_operation_is_the_hand_transcripts_and_says_who_started_it",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-started-by");
    let executable = support::replay(&scratch, SCRIPT);
    let (mut control, mut events) = launch(&executable)
        .await
        .unwrap_or_else(|error| panic!("{error:?}"));
    control
        .handshake(PeerInfo {
            name: "hbstudio".into(),
            version: "test".into(),
        })
        .await
        .unwrap_or_else(|error| panic!("{error:?}"));
    let exit = control.process_exit();
    let handle = Rc::new(RefCell::new(control));
    let service = cx.new(Runs::new);
    service.update(cx, |s, _| s.subscribe_run_monitors());
    let mut snapshots = cx.events(&service);
    let receiving = service.clone();
    let pump = cx.spawn(move |mut app| async move {
        while let Some(event) = events
            .next_event()
            .await
            .unwrap_or_else(|error| panic!("{error:?}"))
        {
            receiving
                .update(&mut app, |s, cx| s.receive(GENERATION, &event, cx))
                .unwrap_or_else(|error| panic!("{error:?}"));
        }
    });
    let by = StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    };
    let choices = RunChoices {
        started_by: Some(by),
        ..RunChoices::default()
    };
    service
        .update(cx, |s, cx| {
            s.start_with(
                StartSession {
                    generation: GENERATION,
                    monitor_from: 3,
                },
                handle.clone(),
                request(&scratch),
                choices,
                None,
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    let snapshot = service.read_with(cx, |s, _| s.snapshot());
    let current = snapshot.current.clone().unwrap_or_else(|| panic!("no run"));
    assert_eq!(current.started_by(), Some(by));
    assert_eq!(current.choices.started_by, Some(by));
    // MON-FIX2: the run keeps the station's engine session and next run monitor number of its
    // start, by which a view finds its own monitor.
    assert_eq!((current.generation, current.monitor_from), (GENERATION, 3));
    // The person's "마지막 실행 다시" runs the same file again as a person's start.
    assert_eq!(*snapshot.last_choices, RunChoices::default());
    let ended = loop {
        match snapshots
            .next()
            .await
            .unwrap_or_else(|| panic!("run events ended before the run's end"))
        {
            RunsEvent::Changed(snapshot) => {
                if let Some(run) = snapshot.current.as_ref() {
                    assert_eq!(run.started_by(), Some(by), "{:?}", run.phase);
                    if run.outcome.is_some() {
                        break run.clone();
                    }
                }
            }
            RunsEvent::ControlError { detail, .. } => {
                panic!("control error before the run's end: {detail:?}")
            }
            _ => {}
        }
    };
    assert_eq!(ended.phase, Phase::Ended);
    let shutdown = handle.borrow_mut().shutdown();
    shutdown.await.unwrap_or_else(|error| panic!("{error:?}"));
    handle.borrow().close();
    pump.await;
    assert_eq!(
        exit.await.unwrap_or_else(|error| panic!("{error:?}")),
        Some(0)
    );
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&executable))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let sent = journal
        .lines()
        .skip(1)
        .map(|line| {
            hbs_wire::control::mask_transcript_line(line)
                .unwrap_or_else(|error| panic!("{error:?}"))
        })
        .collect::<Vec<_>>();
    let expected = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>();
    assert_eq!(sent, expected);
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}
