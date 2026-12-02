use super::support::{SCRIPTS, replay, supervised};
use futures::StreamExt;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{
    ClientEvent, HEARTBEAT_INTERVAL_MS, InputFile, Known, Selection, StartOutcome, StartRequest,
    Target,
};
use hbs_station::{
    EnginePlace, EngineUnavailable, SessionEnd, SessionState, Station, StationEvent,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

// Keep the authoritative handshake exchanges and use the N-owned prefix for independent
// notifications: gpui's parking executor can also pass a heartbeat deadline during OS waits.
fn heartbeat_aside() -> (&'static str, &'static str) {
    SCRIPTS[7]
        .1
        .lines()
        .find_map(|line| {
            let prefix = line
                .strip_prefix(hbs_testkit::peer::DIRECTIVE_ASIDE)?
                .strip_prefix(' ')?;
            Some((line, prefix))
        })
        .unwrap_or_else(|| panic!("N heartbeat transcript lacks its aside directive"))
}
fn handshake_replay(dir: &Path) -> PathBuf {
    let (header, body) = SCRIPTS[0]
        .1
        .split_once('\n')
        .unwrap_or_else(|| panic!("N handshake transcript lacks a body"));
    let (aside, _) = heartbeat_aside();
    replay(dir, &format!("{header}\n{aside}\n{body}"))
}

fn station(path: PathBuf, cx: &mut TestAppContext) -> gpui::Entity<Station> {
    let place = EnginePlace::new(Arc::<Path>::from(path))
        .unwrap_or_else(|| panic!("scratch executable requires an absolute path"));
    cx.new(|cx| Station::new(Some(place), cx))
}

#[gpui::test]
async fn absent_engine_is_reported_with_the_configured_path(cx: &mut TestAppContext) {
    let scratch = hbs_testkit::scratch_dir("station-missing");
    let path = scratch.join("absent.exe");
    let service = station(path.clone(), cx);
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.start_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let StationEvent::Changed(state) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && let SessionState::Ended(SessionEnd::Unavailable(EngineUnavailable::Missing {
                path: observed,
            })) = &state.session
        {
            assert_eq!(&**observed, path);
            break;
        }
    }
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

/// Catches an engine start failure whose detail does not follow the screen's language
/// (S7-LANG4, ACC-7.5): a file that is there and is no program does not start; the session
/// ends with the client's error, worded in the language the screen passes, and a cause the
/// client words itself (not the system's text of a launch) is in that language too.
#[gpui::test]
async fn a_failed_engine_start_is_worded_in_the_language_asked_for(cx: &mut TestAppContext) {
    use hbs_engine_client::ClientError;
    use hbs_schema::language::Language::{English, Korean};
    let scratch = hbs_testkit::scratch_dir("station-spawn-failed");
    let path = scratch.join("not-a-program.exe");
    fs::write(&path, b"EXAMPLE: these bytes are no program.")
        .unwrap_or_else(|error| panic!("{error:?}"));
    let service = station(path.clone(), cx);
    cx.executor().allow_parking();
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.start_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let reason = loop {
        if let StationEvent::Changed(state) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && let SessionState::Ended(SessionEnd::Unavailable(reason)) = &state.session
        {
            break reason.clone();
        }
    };
    let EngineUnavailable::SpawnFailed {
        path: observed,
        error,
    } = &reason
    else {
        panic!("{reason:?}")
    };
    assert_eq!(&**observed, path);
    assert!(matches!(**error, ClientError::Launch(_)), "{error:?}");
    for (lang, head) in [
        (English, "Could not start engine: "),
        (Korean, "엔진을 띄울 수 없음: "),
    ] {
        assert_eq!(
            SessionEnd::Unavailable(reason.clone()).message_in(lang),
            format!("{head}{}: {}", path.display(), error.detail_in(lang))
        );
    }
    let worded = EngineUnavailable::SpawnFailed {
        path: observed.clone(),
        error: Arc::new(ClientError::NotReady),
    };
    assert_eq!(
        worded.message_in(English),
        format!(
            "Could not start engine: {}: Control channel not ready",
            path.display()
        )
    );
    assert_eq!(
        worded.message_in(Korean),
        format!(
            "엔진을 띄울 수 없음: {}: 제어 통로가 준비되지 않음",
            path.display()
        )
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn shutdown_crosses_ready_and_ending_before_observed_exit(cx: &mut TestAppContext) {
    if supervised("session::shutdown_crosses_ready_and_ending_before_observed_exit") {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("station-shutdown");
    let executable = handshake_replay(&scratch);
    let service = station(executable, cx);
    cx.executor().allow_parking();
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.start_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(service.update(cx, |s, cx| s.start_session(cx)).is_err());
    let mut states = Vec::new();
    loop {
        match events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            StationEvent::Changed(snapshot) => {
                assert_eq!(snapshot.generation, 1);
                states.push(snapshot.session.clone());
                if matches!(snapshot.session, SessionState::Ended(_)) {
                    break;
                }
            }
            StationEvent::SessionReady { .. } => service
                .update(cx, |s, cx| s.end_session(cx))
                .unwrap_or_else(|error| panic!("{error:?}")),
            _ => {}
        }
    }
    assert_eq!(
        &states[..3],
        &[
            SessionState::Starting,
            SessionState::Ready,
            SessionState::Ending
        ]
    );
    assert_eq!(
        states.last(),
        Some(&SessionState::Ended(SessionEnd::Exited { code: 0 }))
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn only_a_ready_foreground_advances_the_replay_heartbeat(cx: &mut TestAppContext) {
    if supervised("session::only_a_ready_foreground_advances_the_replay_heartbeat") {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("station-heartbeat");
    let executable = replay(&scratch, SCRIPTS[7].1);
    let journal = hbs_testkit::peer::journal_path(&executable);
    let service = station(executable, cx);
    let mut events = cx.events(&service);
    let executor = cx.executor();
    executor.allow_parking();
    executor.advance_clock(Duration::from_millis(HEARTBEAT_INTERVAL_MS));
    assert!(!journal.exists());
    service
        .update(cx, |s, cx| s.start_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let control = loop {
        if let StationEvent::SessionReady { control, .. } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            break control;
        }
    };
    cx.run_until_parked();
    executor.advance_clock(Duration::from_millis(HEARTBEAT_INTERVAL_MS));
    cx.run_until_parked();
    let start = control.borrow_mut().start(StartRequest {
        bench_session: None,
        tests: vec![InputFile {
            path: scratch.join("test.hbt").display().to_string(),
            sha256: "5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc".into(),
        }],
        profile_chain: vec![InputFile {
            path: scratch.join("dut.toml").display().to_string(),
            sha256: "6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7".into(),
        }],
        input_sha256: Some(
            "1bfc09da25479a04bdbdb88da72502417e5bca36bdcf94a59e5f64a983005e6d".into(),
        ),
        test_inputs: vec![],
        target: Known::Known(Target::Simulated),
        selection: Selection {
            tests: vec![],
            tags: vec![],
        },
        output_parent: scratch.display().to_string(),
        monitor: None,
        images: vec![],
        real_time: None,
        requested_by: None,
        suite: None,
    });
    let StartOutcome::Started(started) = start.await.unwrap_or_else(|error| panic!("{error:?}"))
    else {
        panic!("not started")
    };
    loop {
        if let StationEvent::Control { event, .. } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && matches!(event.as_ref(), ClientEvent::Progress(_))
        {
            break;
        }
    }
    let stop = control.borrow_mut().stop(&started.run);
    stop.await.unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let StationEvent::Control { event, .. } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && matches!(event.as_ref(), ClientEvent::Finished(_))
        {
            break;
        }
    }
    service
        .update(cx, |s, cx| s.end_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let StationEvent::Changed(s) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && matches!(
                s.session,
                SessionState::Ended(SessionEnd::Exited { code: 0 })
            )
        {
            break;
        }
    }
    let exchanges = fs::read_to_string(journal).unwrap_or_else(|error| panic!("{error:?}"));
    let (_, prefix) = heartbeat_aside();
    assert!(
        exchanges
            .lines()
            .skip(1)
            .any(|line| line.starts_with(prefix))
    );
    let expected_requests = SCRIPTS[7]
        .1
        .lines()
        .filter(|line| line.starts_with("> "))
        .count();
    assert_eq!(
        exchanges
            .lines()
            .skip(1)
            .filter(|line| !line.starts_with(prefix))
            .count(),
        expected_requests
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn departure_closes_even_a_late_open_and_never_sends_shutdown(cx: &mut TestAppContext) {
    if supervised("session::departure_closes_even_a_late_open_and_never_sends_shutdown") {
        return;
    }
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir("station-abandon");
    for early in [true, false] {
        let executable = handshake_replay(&scratch.join(if early { "opening" } else { "ready" }));
        let journal = hbs_testkit::peer::journal_path(&executable);
        let service = station(executable, cx);
        let mut events = cx.events(&service);
        service.update(cx, |s, cx| {
            s.start_session(cx)
                .unwrap_or_else(|error| panic!("{error:?}"));
            if early {
                // No foreground return from the external launch can interleave these calls.
                s.abandon_session(cx)
                    .unwrap_or_else(|error| panic!("{error:?}"));
                s.abandon_session(cx)
                    .unwrap_or_else(|error| panic!("{error:?}"));
            }
        });
        let mut saw_ready = false;
        loop {
            match events
                .next()
                .await
                .unwrap_or_else(|| panic!("model event stream closed"))
            {
                StationEvent::SessionReady { .. } => {
                    assert!(!early);
                    saw_ready = true;
                    service
                        .update(cx, |s, cx| s.abandon_session(cx))
                        .unwrap_or_else(|error| panic!("{error:?}"));
                }
                StationEvent::Changed(snapshot)
                    if matches!(snapshot.session, SessionState::Ended(_)) =>
                {
                    assert_eq!(
                        snapshot.session,
                        SessionState::Ended(SessionEnd::Exited { code: 0 })
                    );
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(saw_ready, !early);
        let journal = fs::read_to_string(journal).unwrap_or_else(|error| panic!("{error:?}"));
        let writes = journal.lines().skip(1).collect::<Vec<_>>();
        if early {
            assert!(writes.is_empty());
        } else {
            let Some((first, rest)) = writes.split_first() else {
                panic!("no handshake")
            };
            assert!(first.contains(hbs_engine_client::ControlMethod::Initialize.as_str()));
            let (_, prefix) = heartbeat_aside();
            assert!(rest.iter().all(|line| line.starts_with(prefix)));
        }
    }
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

/// Package LOAD-3: `fixtures::time_heartbeat` times the `Ready` session's one heartbeat task with
/// the interval it is given, on the product's send path. Here the interval is the test's own: a
/// tick the test fires. Each tick sends exactly one heartbeat (the task arms its next interval
/// only after the send was written), the executor's clock no longer sends any, and before a
/// session is `Ready` the fixture changes nothing. Catches a fixture that leaves the executor's
/// timer in charge (no interval armed, or heartbeats beside the ticks), a tick that sends
/// nothing or twice, and one that starts a heartbeat outside a `Ready` session.
#[cfg(feature = "fixtures")]
#[gpui::test]
async fn a_given_interval_times_the_ready_sessions_heartbeat(cx: &mut TestAppContext) {
    use futures::channel::{mpsc, oneshot};
    if supervised("session::a_given_interval_times_the_ready_sessions_heartbeat") {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("station-timed-heartbeat");
    let executable = handshake_replay(&scratch);
    let journal = hbs_testkit::peer::journal_path(&executable);
    let service = station(executable, cx);
    let executor = cx.executor();
    executor.allow_parking();
    // Each interval the task arms is a tick the test fires; the armed ticks come in order.
    let (arm, mut armed) = mpsc::unbounded::<oneshot::Sender<()>>();
    let interval = move || {
        let (fire, fired) = oneshot::channel::<()>();
        arm.unbounded_send(fire)
            .unwrap_or_else(|error| panic!("the test's ticks are gone: {error}"));
        async move {
            let _ = fired.await;
        }
    };
    let before = service.update(cx, |s, cx| {
        hbs_station::fixtures::time_heartbeat(s, interval.clone(), cx)
    });
    assert!(
        !before,
        "a session that is not Ready has no heartbeat to time"
    );
    // The fixture replaces the product's task in the same flush as `SessionReady`, before the
    // executor's clock can move.
    let _timed = cx.update(|cx| {
        cx.subscribe(&service, move |service, event: &StationEvent, cx| {
            if let StationEvent::SessionReady { .. } = event {
                let interval = interval.clone();
                let timed = service.update(cx, |s, cx| {
                    hbs_station::fixtures::time_heartbeat(s, interval, cx)
                });
                assert!(timed, "the Ready session's heartbeat was not timed");
            }
        })
    });
    let mut events = cx.events(&service);
    service
        .update(cx, |s, cx| s.start_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let mut tick = armed
        .next()
        .await
        .unwrap_or_else(|| panic!("no interval was armed"));
    for _ in 0..3 {
        assert!(tick.send(()).is_ok(), "the heartbeat task is gone");
        // The next interval is armed only after this tick's heartbeat was written.
        tick = armed
            .next()
            .await
            .unwrap_or_else(|| panic!("no interval was armed after a tick"));
    }
    // The executor's clock sends nothing now.
    executor.advance_clock(Duration::from_millis(4 * HEARTBEAT_INTERVAL_MS));
    cx.run_until_parked();
    assert!(
        armed.try_recv().is_err(),
        "an interval was armed without a tick"
    );
    service
        .update(cx, |s, cx| s.end_session(cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let StationEvent::Changed(s) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
            && let SessionState::Ended(end) = &s.session
        {
            assert_eq!(end, &SessionEnd::Exited { code: 0 });
            break;
        }
    }
    drop(tick);
    let (_, prefix) = heartbeat_aside();
    let exchanges = fs::read_to_string(journal).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        exchanges
            .lines()
            .skip(1)
            .filter(|line| line.starts_with(prefix))
            .count(),
        3,
        "{exchanges}"
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}
