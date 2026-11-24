//! The second Stop of a debug run (ux 7, `hbs_debug.md` 5.5, contract 36; S7-STOP2).
//!
//! The first Stop goes through cleanup. Once the engine accepted it and reports
//! `stop-requested`, a second Stop goes to the engine once, which skips cleanup and goes to the
//! safe sequence. While a Stop awaits its reply nothing is sent, and after an accepted Stop no
//! other operation is. A Stop the engine answers with an error was not accepted. The hand script
//! `second-stop.peer` holds every line the engine may receive; the masked journal must equal its
//! request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{PeerInfo, launch};
use hbs_runs::debug::DebugCommand;
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("second-stop.peer");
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
    let id = service
        .update(cx, |s, cx| {
            s.start_debug(
                GENERATION,
                handle.clone(),
                request(&scratch),
                Vec::new(),
                false,
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    let running = observed(&mut snapshots, "the running observation", |run| {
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
        first
    });
    first
        .await
        .unwrap_or_else(|error| panic!("first stop reply: {error:?}"));
    let requested = observed(&mut snapshots, "the accepted stop", |run| {
        token(run) == Some(2)
    })
    .await;
    assert_eq!(requested.phase, Phase::StopRequested);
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
    let skipping = observed(&mut snapshots, "the accepted second stop", |run| {
        token(run) == Some(3)
    })
    .await;
    assert_eq!(skipping.phase, Phase::StopRequested);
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
    let ended = observed(&mut snapshots, "the end of the run", |run| {
        run.outcome.is_some()
    })
    .await;
    let outcome = ended
        .outcome
        .as_ref()
        .unwrap_or_else(|| panic!("ended run without outcome"));
    assert_eq!(ended.phase, Phase::Ended);
    assert_eq!(outcome.cause, EndCause::Stopped);
    assert_eq!(outcome.exit, Some(hbs_record::ExitCode::Errored));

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
    let expected = SCRIPT
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>();
    assert_eq!(sent, expected);
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}
