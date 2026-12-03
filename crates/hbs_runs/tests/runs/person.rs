//! FX-ASK2 (ADR 0043), the run model's share: over the replay peer of the hand transcript
//! `fixtures/s9/operator/person.transcript`, a simulation run whose engine asks its person each
//! person line. The model holds the question while the engine asks it, sends the person's answer
//! for it alone, measures the engine's limit in real time on its clock (the test's hand clock)
//! and answers `timeout` at it and not before, and lets the question go when the engine says the
//! asking ended. The masked journal must equal the transcript's request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{PeerInfo, launch};
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("../../../../fixtures/s9/operator/person.transcript");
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

/// The first published run view that `ready` accepts. A control error fails the test.
async fn observed(
    snapshots: &mut futures::channel::mpsc::UnboundedReceiver<RunsEvent>,
    what: &str,
    ready: impl Fn(&RunView) -> bool,
) -> Arc<RunView> {
    loop {
        match snapshots
            .next()
            .await
            .unwrap_or_else(|| panic!("run events ended before {what}"))
        {
            RunsEvent::Changed(snapshot) => {
                if let Some(run) = snapshot.current.as_ref().filter(|run| ready(run)) {
                    return run.clone();
                }
            }
            RunsEvent::ControlError { detail, .. } => {
                panic!("control error before {what}: {detail:?}")
            }
            _ => {}
        }
    }
}

fn asked(run: &RunView, token: u64) -> bool {
    run.person.as_ref().is_some_and(|p| p.asked.token == token)
}

/// Acceptance 1, the model's share. The slips: a question dropped or shown after its asking
/// ended, an answer the line does not take sent (`확인` to an `ask`), an answer of another asking
/// sent, the limit measured on the virtual clock or not at all (no `timeout`, or one before the
/// limit), a second answer while one is on its way, a question left over the run's end.
#[gpui::test]
async fn the_model_answers_each_asking_and_times_out_at_the_limit(cx: &mut TestAppContext) {
    if supervise(
        "runs::person::the_model_answers_each_asking_and_times_out_at_the_limit",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-person");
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
    let mut snapshots = cx.events(&service);
    let receiving = service.clone();
    // The test's hand clock, which the pump moves once (below).
    let clock = cx
        .executor()
        .dispatcher()
        .as_test()
        .unwrap_or_else(|| panic!("not the test dispatcher"))
        .scheduler()
        .clock();
    let pump_clock = clock.clone();
    let pump = cx.spawn(move |mut app| async move {
        let mut jumped = false;
        while let Some(event) = events
            .next_event()
            .await
            .unwrap_or_else(|error| panic!("{error:?}"))
        {
            receiving
                .update(&mut app, |s, cx| s.receive(GENERATION, &event, cx))
                .unwrap_or_else(|error| panic!("{error:?}"));
            // Package LOAD-8: in the very turn the model takes the last asking, before any task
            // of the model ran, the clock moves to 1 ms before its limit. The model's limit runs
            // from the receipt, not from when its work first runs.
            let left = receiving.read_with(&app, |s, cx| {
                s.snapshot()
                    .current
                    .as_ref()
                    .and_then(|r| r.person.clone())
                    .filter(|p| p.asked.token == 4)
                    .and_then(|p| p.deadline)
                    .map(|deadline| {
                        deadline.saturating_duration_since(cx.background_executor().now())
                    })
            });
            if let Some(left) = left.filter(|_| !jumped) {
                jumped = true;
                assert_eq!(left, Duration::from_secs(60));
                pump_clock.advance(left - Duration::from_millis(1));
            }
        }
    });
    let id = service
        .update(cx, |s, cx| {
            s.start(
                support::session(GENERATION),
                handle.clone(),
                request(&scratch),
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    for (token, answer) in [
        (1, PersonReply::Yes),
        (2, PersonReply::Confirmed),
        (3, PersonReply::No),
    ] {
        let run = observed(&mut snapshots, "the asking", |run| asked(run, token)).await;
        let wait = run.person.clone().unwrap_or_else(|| panic!("no question"));
        assert_eq!(wait.answering, None);
        // The engine's limit is 60 s and virtual time stands: the whole of it is left.
        assert_eq!(
            wait.deadline.map(|deadline| deadline - wait.received),
            Some(Duration::from_secs(60))
        );
        let other = if answer == PersonReply::Confirmed {
            PersonReply::Yes
        } else {
            PersonReply::Confirmed
        };
        assert!(
            service
                .update(cx, |s, cx| s.answer_person(id, token, other, cx))
                .is_err(),
            "{other:?} answers a line of {:?}",
            wait.asked.line
        );
        assert!(
            service
                .update(cx, |s, cx| s.answer_person(id, token + 1, answer, cx))
                .is_err()
        );
        service
            .update(cx, |s, cx| s.answer_person(id, token, answer, cx))
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert!(
            service
                .update(cx, |s, cx| s.answer_person(id, token, answer, cx))
                .is_err(),
            "a second answer while the first is on its way"
        );
        observed(&mut snapshots, "the asking's end", |run| {
            run.person.is_none()
        })
        .await;
    }
    // The last asking is not answered: the model's clock (the test's hand clock) reaches the
    // limit, and only then the model answers `timeout`. The pump moved the clock to 1 ms before
    // the limit as the model took the asking; the model's work runs only now.
    let run = observed(&mut snapshots, "the last asking", |run| asked(run, 4)).await;
    let wait = run.person.clone().unwrap_or_else(|| panic!("no question"));
    let deadline = wait.deadline.unwrap_or_else(|| panic!("no deadline"));
    assert_eq!(deadline - wait.received, Duration::from_secs(60));
    cx.run_until_parked();
    assert_eq!(
        deadline.saturating_duration_since(cx.executor().now()),
        Duration::from_millis(1)
    );
    let before = service.read_with(cx, |s, _| s.snapshot());
    let still = before
        .current
        .as_ref()
        .and_then(|r| r.person.clone())
        .unwrap_or_else(|| panic!("the question went before its limit"));
    assert_eq!((still.asked.token, still.answering), (4, None));
    // The last millisecond, with no task run before it: at the limit the model answers
    // `timeout` (before LOAD-8 its limit ran a whole minute from the work's first run).
    clock.advance(Duration::from_millis(1));
    cx.run_until_parked();
    let at = service.read_with(cx, |s, _| s.snapshot());
    let answering = at
        .current
        .as_ref()
        .and_then(|r| r.person.as_ref())
        .map(|p| (p.asked.token, p.answering));
    assert!(
        answering.is_none() || answering == Some((4, Some(PersonReply::Timeout))),
        "no timeout at the limit: {answering:?}"
    );
    let ended = observed(&mut snapshots, "the end of the run", |run| {
        run.outcome.is_some()
    })
    .await;
    assert_eq!(ended.phase, Phase::Ended);
    assert_eq!(ended.person, None);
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
