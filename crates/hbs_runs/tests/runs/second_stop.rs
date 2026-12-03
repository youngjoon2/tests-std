//! The second Stop of a run (ux 7, design 7, `hbs_debug.md` 5.5, contract 36): of a debug run
//! (S7-STOP2) and of a run that is not a debug run (S7-STOP3).
//!
//! The first Stop goes through cleanup. Once the engine accepted it, a second Stop goes to the
//! engine once, which skips cleanup and goes to the safe sequence. While a Stop awaits its reply
//! nothing is sent, and after an accepted Stop no other debug operation is. A Stop the engine
//! answers with an error was not accepted. Each hand script (`second-stop.peer`,
//! `second-stop-run.peer`) holds every line the engine may receive; the masked journal must
//! equal its request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, Entity, TestAppContext};
use hbs_engine_client::{EngineControl, PeerInfo, launch};
use hbs_runs::debug::DebugCommand;
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const SCRIPT: &str = include_str!("second-stop.peer");
const RUN_SCRIPT: &str = include_str!("second-stop-run.peer");
const GENERATION: u64 = 1;

fn request(scratch: &Path) -> RunRequest {
    let digest = |fill: &str| {
        Digest::new(&format!("sha256:{}", fill.repeat(64)))
            .unwrap_or_else(|| panic!("invalid hand digest {fill}"))
    };
    let file = RunInputFile {
        path: scratch.join("test.hbt").into(),
        digest: digest("a"),
    };
    let profile = RunInputFile {
        path: scratch.join("example.dut.toml").into(),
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

fn token(run: &RunView) -> Option<u64> {
    run.debug.as_ref().map(|debug| debug.token)
}

/// The replay peer of `script` after its handshake, and a run model fed by its events.
struct Replay {
    executable: PathBuf,
    handle: Rc<RefCell<EngineControl>>,
    exit: hbs_engine_client::Reply<Option<i64>>,
    pump: gpui::Task<()>,
    service: Entity<Runs>,
    snapshots: futures::channel::mpsc::UnboundedReceiver<RunsEvent>,
}

async fn replay(cx: &mut TestAppContext, scratch: &Path, script: &str) -> Replay {
    let executable = support::replay(scratch, script);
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
    let snapshots = cx.events(&service);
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
    Replay {
        executable,
        handle,
        exit,
        pump,
        service,
        snapshots,
    }
}

impl Replay {
    /// Ends the session; the masked journal must equal the script's request lines.
    async fn close(self, script: &str) {
        let shutdown = self.handle.borrow_mut().shutdown();
        shutdown.await.unwrap_or_else(|error| panic!("{error:?}"));
        self.handle.borrow().close();
        self.pump.await;
        assert_eq!(
            self.exit.await.unwrap_or_else(|error| panic!("{error:?}")),
            Some(0)
        );
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&self.executable))
            .unwrap_or_else(|error| panic!("{error:?}"));
        let mut lines = journal.lines();
        assert_eq!(
            lines.next(),
            Some(format!("{}engine", hbs_testkit::peer::JOURNAL_ARG_PREFIX).as_str())
        );
        let sent = lines
            .map(|line| {
                hbs_wire::control::mask_transcript_line(line)
                    .unwrap_or_else(|error| panic!("{error:?}"))
            })
            .collect::<Vec<_>>();
        let expected = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>();
        assert_eq!(sent, expected);
    }
}

#[gpui::test]
async fn second_stop_reaches_the_engine_once_after_the_first_was_accepted(cx: &mut TestAppContext) {
    if supervise(
        "runs::second_stop::second_stop_reaches_the_engine_once_after_the_first_was_accepted",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-second-stop");
    let mut peer = replay(cx, &scratch, SCRIPT).await;
    let (service, handle) = (peer.service.clone(), peer.handle.clone());
    let snapshots = &mut peer.snapshots;
    let id = service
        .update(cx, |s, cx| {
            s.start_debug(
                support::session(GENERATION),
                handle.clone(),
                request(&scratch),
                Vec::new(),
                false,
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    let running = observed(snapshots, "the running observation", |run| {
        token(run) == Some(1)
    })
    .await;
    assert_eq!(running.phase, Phase::Running);

    // The first Stop. Until its reply is applied neither the same Stop nor another operation
    // is sent: both calls stand in the same update as the Stop, before any reply can arrive.
    let first = service.update(cx, |s, cx| {
        let first = s
            .request_debug_control(id, 1, DebugOperation::Stop, None, cx)
            .unwrap_or_else(|error| panic!("first stop: {error:?}"));
        for operation in [DebugOperation::Stop, DebugOperation::Continue] {
            assert_eq!(
                s.request_debug_control(id, 1, operation, None, cx).err(),
                Some(RunError::StopAlreadyRequested),
                "{operation:?} while the first stop awaits its reply"
            );
        }
        // The waiting is published: the screen shows Stop off while it lasts (FR-ALL-23).
        assert!(
            s.snapshot()
                .current
                .as_ref()
                .is_some_and(|run| run.stop_pending),
            "a sent debug stop awaiting its reply"
        );
        first
    });
    first
        .await
        .unwrap_or_else(|error| panic!("first stop reply: {error:?}"));
    let requested = observed(snapshots, "the accepted stop", |run| token(run) == Some(2)).await;
    assert_eq!(requested.phase, Phase::StopRequested);
    assert_eq!(requested.stops, AcceptedStops::Cleanup);
    assert!(!requested.stop_pending, "the accepted stop no longer waits");
    assert_eq!(
        requested.debug.as_ref().map(|debug| &debug.state),
        Some(&Known::Known(DebugState::StopRequested))
    );
    assert_eq!(
        requested.debug_action(DebugCommand::Stop),
        Ok(DebugOperation::Stop),
        "the table offers the second stop in stop-requested"
    );

    // After the accepted Stop no other operation takes it back, with the current token too.
    for (operation, breakpoints) in [
        (DebugOperation::Continue, None),
        (DebugOperation::StepOver, None),
        (DebugOperation::StepIn, None),
        (DebugOperation::StepOut, None),
        (DebugOperation::Pause, None),
        (DebugOperation::KeepPaused, None),
        (DebugOperation::ReplaceBreakpoints, Some(Vec::new())),
    ] {
        assert_eq!(
            service
                .update(cx, |s, cx| s.request_debug_control(
                    id,
                    2,
                    operation,
                    breakpoints,
                    cx
                ))
                .err(),
            Some(RunError::StopAlreadyRequested),
            "{operation:?} after the accepted stop"
        );
    }

    // A second Stop the engine answers with an error was not accepted: other operations stay
    // refused and the next Stop goes again.
    let refused = service
        .update(cx, |s, cx| {
            s.request_debug_control(id, 2, DebugOperation::Stop, None, cx)
        })
        .unwrap_or_else(|error| panic!("second stop after the accepted first: {error:?}"));
    assert!(
        matches!(refused.await, Err(RunError::InvalidInput(_))),
        "the engine's busy answer reaches the caller"
    );
    assert_eq!(
        service
            .update(cx, |s, cx| s.request_debug_control(
                id,
                2,
                DebugOperation::Continue,
                None,
                cx
            ))
            .err(),
        Some(RunError::StopAlreadyRequested),
        "continue after the refused second stop"
    );

    // The second Stop goes to the engine, once.
    let second = service.update(cx, |s, cx| {
        let second = s
            .request_debug_control(id, 2, DebugOperation::Stop, None, cx)
            .unwrap_or_else(|error| panic!("second stop after the refused one: {error:?}"));
        assert_eq!(
            s.request_debug_control(id, 2, DebugOperation::Stop, None, cx)
                .err(),
            Some(RunError::StopAlreadyRequested),
            "stop while the second stop awaits its reply"
        );
        second
    });
    second
        .await
        .unwrap_or_else(|error| panic!("second stop reply: {error:?}"));
    let skipping = observed(snapshots, "the accepted second stop", |run| {
        token(run) == Some(3)
    })
    .await;
    assert_eq!(skipping.phase, Phase::StopRequested);
    assert_eq!(skipping.stops, AcceptedStops::SkippingCleanup);
    assert_eq!(
        skipping.debug_action(DebugCommand::Stop),
        Err(debug::DebugUnavailable::StopAlreadyRequested),
        "the table offers no stop after the accepted second stop (S3-C decisions 93.3)"
    );
    for operation in [DebugOperation::Stop, DebugOperation::Continue] {
        assert_eq!(
            service
                .update(cx, |s, cx| s
                    .request_debug_control(id, 3, operation, None, cx))
                .err(),
            Some(RunError::StopAlreadyRequested),
            "{operation:?} after the second stop was accepted"
        );
    }
    assert_eq!(
        service.update(cx, |s, cx| s.stop(id, cx)),
        Err(RunError::StopAlreadyRequested)
    );

    // The script ends the run on the next line the engine receives.
    let beat = handle.borrow().heartbeat();
    beat.await.unwrap_or_else(|error| panic!("{error:?}"));
    let ended = observed(snapshots, "the end of the run", |run| run.outcome.is_some()).await;
    let outcome = ended
        .outcome
        .as_ref()
        .unwrap_or_else(|| panic!("ended run without outcome"));
    assert_eq!(ended.phase, Phase::Ended);
    assert_eq!(outcome.cause, EndCause::Stopped);
    assert_eq!(outcome.exit, Some(hbs_record::ExitCode::Errored));

    peer.close(SCRIPT).await;
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

/// A run that is not a debug run follows the same rule through `stop` (run.stop): the second
/// stop after the accepted first goes to the engine once (S3-C decisions 93.2).
#[gpui::test]
async fn second_stop_of_a_run_that_is_not_a_debug_run_reaches_the_engine_once(
    cx: &mut TestAppContext,
) {
    if supervise(
        "runs::second_stop::second_stop_of_a_run_that_is_not_a_debug_run_reaches_the_engine_once",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("runs-second-stop-run");
    let mut peer = replay(cx, &scratch, RUN_SCRIPT).await;
    let (service, handle) = (peer.service.clone(), peer.handle.clone());
    let snapshots = &mut peer.snapshots;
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
    let running = observed(snapshots, "the running run", |run| {
        run.phase == Phase::Running
    })
    .await;
    assert_eq!(running.stops, AcceptedStops::None);
    assert!(running.debug.is_none());

    // The first stop. Until its reply is applied no stop is sent: the second call stands in
    // the same update as the first, before any reply can arrive.
    service.update(cx, |s, cx| {
        s.stop(id, cx)
            .unwrap_or_else(|error| panic!("first stop: {error:?}"));
        assert_eq!(
            s.stop(id, cx),
            Err(RunError::StopAlreadyRequested),
            "stop while the first stop awaits its reply"
        );
        assert!(
            s.snapshot()
                .current
                .as_ref()
                .is_some_and(|run| run.stop_pending),
            "a sent stop awaiting its reply (FR-ALL-23)"
        );
    });
    let requested = observed(snapshots, "the accepted stop", |run| {
        run.phase == Phase::StopRequested
    })
    .await;
    assert_eq!(requested.stops, AcceptedStops::Cleanup);
    assert!(!requested.stop_pending, "the accepted stop no longer waits");

    // A second stop the engine answers with an error was not accepted: the next one goes again.
    service
        .update(cx, |s, cx| s.stop(id, cx))
        .unwrap_or_else(|error| panic!("second stop after the accepted first: {error:?}"));
    loop {
        match snapshots
            .next()
            .await
            .unwrap_or_else(|| panic!("run events ended before the refused second stop"))
        {
            RunsEvent::ControlError { id: refused, .. } => {
                assert_eq!(refused, id);
                break;
            }
            RunsEvent::Changed(snapshot) => assert_eq!(
                snapshot.current.as_ref().map(|run| run.stops),
                Some(AcceptedStops::Cleanup),
                "stops published while the refused second stop was answered"
            ),
            _ => {}
        }
    }
    assert_eq!(
        service
            .read_with(cx, |s, _| s.snapshot())
            .current
            .as_ref()
            .map(|run| (run.phase, run.stops, run.stop_pending)),
        Some((Phase::StopRequested, AcceptedStops::Cleanup, false)),
        "stops after the refused second stop: it no longer waits"
    );

    // The second stop goes to the engine, once.
    service.update(cx, |s, cx| {
        s.stop(id, cx)
            .unwrap_or_else(|error| panic!("second stop after the refused one: {error:?}"));
        assert_eq!(
            s.stop(id, cx),
            Err(RunError::StopAlreadyRequested),
            "stop while the second stop awaits its reply"
        );
    });
    let skipping = observed(snapshots, "the accepted second stop", |run| {
        run.stops == AcceptedStops::SkippingCleanup
    })
    .await;
    assert_eq!(skipping.phase, Phase::StopRequested);
    assert_eq!(
        service.update(cx, |s, cx| s.stop(id, cx)),
        Err(RunError::StopAlreadyRequested),
        "stop after the second stop was accepted"
    );

    // The script ends the run on the next line the engine receives.
    let beat = handle.borrow().heartbeat();
    beat.await.unwrap_or_else(|error| panic!("{error:?}"));
    let ended = observed(snapshots, "the end of the run", |run| run.outcome.is_some()).await;
    let outcome = ended
        .outcome
        .as_ref()
        .unwrap_or_else(|| panic!("ended run without outcome"));
    assert_eq!(ended.phase, Phase::Ended);
    assert_eq!(outcome.cause, EndCause::Stopped);
    assert_eq!(outcome.exit, Some(hbs_record::ExitCode::Errored));

    peer.close(RUN_SCRIPT).await;
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}
