//! The run panel's Stop on a run that is not a debug run (ux 7, design 7, contract 58; S7-STOP3)
//! and on a debug run, whose Stop is the debug strip's (contract 54's live table; S7-LANG3, S3-C
//! decisions 93.3).
//!
//! The first Stop goes through cleanup. While the run is `정지 요청됨` after it, Stop stays on and
//! pressing it sends the second stop, which skips cleanup and goes to the safe sequence. Once the
//! engine accepted that one, Stop is off with its reason, in both languages, and nothing more is
//! sent. The hand scripts `second-stop.peer` and `debug-second-stop.peer` hold every line the
//! engine may receive apart from the station's heartbeats. This crate has no transcript masking:
//! a journaled line is compared with its script line exactly, or by its method when the script
//! line masks a value with `*`.
use gpui::{AppContext, Entity, Modifiers, TestAppContext, VisualTestContext};
use hbs_runs::{
    AcceptedStops, EndCause, Phase, RunId, RunInputFile, RunRequest, RunScope, RunTarget, Runs,
};
use hbs_schema::Digest;
use hbs_station::{ControlMethod, EnginePlace, SessionEnd, SessionState, Station, StationEvent};
use hbs_testkit::{Limits, Role, supervise};
use hbs_ui::{UiAppearance, UiLanguage};
use hbs_view_run::{ActionState, RunPanel, RunPanelEvent, RunServices, create_run_panel};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const SCRIPT: &str = include_str!("second-stop.peer");
const DEBUG_SCRIPT: &str = include_str!("debug-second-stop.peer");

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

fn draw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.run_until_parked();
}

/// Waits until the current run satisfies `ready`. A notice on the panel before that (a refused
/// press, an engine error) fails the test.
async fn run_reaches(
    cx: &TestAppContext,
    panel: &Entity<RunPanel>,
    runs: &Entity<Runs>,
    what: &str,
    ready: impl Fn(&hbs_runs::RunView) -> bool,
) {
    let model = runs.clone();
    panel
        .condition::<RunPanelEvent>(cx, move |p, cx| {
            p.frame().message.is_some()
                || model
                    .read(cx)
                    .snapshot()
                    .current
                    .as_deref()
                    .is_some_and(&ready)
        })
        .await;
    assert_eq!(
        panel.read_with(cx, |p, _| p.frame().message),
        None,
        "notice before {what}"
    );
}

fn press_stop(v: &mut VisualTestContext) {
    let bounds = v
        .debug_bounds("run-stop-icon")
        .unwrap_or_else(|| panic!("rendered stop button"));
    v.simulate_click(bounds.center(), Modifiers::none());
}

fn stop_state(v: &mut VisualTestContext, panel: &Entity<RunPanel>) -> Option<ActionState> {
    v.update(|_, cx| panel.read(cx).frame().stop)
}

/// The control method a line names, found by the method's quoted spelling.
fn method(line: &str) -> &'static str {
    ControlMethod::ALL
        .into_iter()
        .map(|method| method.as_str())
        .find(|name| line.contains(&format!("\"{name}\"")))
        .unwrap_or_else(|| panic!("control line without a known method: {line}"))
}

/// How the session's ready event starts the run.
#[derive(Clone, Copy)]
enum Start {
    Run,
    Debug,
}

/// A run panel over a station whose engine is the replay peer of `script`, and the run the
/// session's ready event starts. The session's events reach the run model the way the assembly
/// forwards them.
struct Session {
    v: VisualTestContext,
    panel: Entity<RunPanel>,
    runs: Entity<Runs>,
    station: Entity<Station>,
    appearance: Entity<UiAppearance>,
    program: PathBuf,
    scratch: PathBuf,
    started: Rc<RefCell<Option<RunId>>>,
    _forwarding: gpui::Subscription,
}

fn session(cx: &mut TestAppContext, name: &str, script: &str, start: Start) -> Session {
    let scratch = hbs_testkit::scratch_dir(name);
    let program = scratch.join("hbs.exe");
    let test = std::env::current_exe().unwrap_or_else(|e| panic!("test executable: {e}"));
    let peer = test
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("build directory"))
        .join("hbs-peer.exe");
    fs::copy(peer, &program).unwrap_or_else(|e| panic!("built replay peer: {e}"));
    fs::write(hbs_testkit::peer::script_path(&program), script)
        .unwrap_or_else(|e| panic!("scratch replay script: {e}"));
    let place = EnginePlace::new(Arc::<Path>::from(program.as_path()))
        .unwrap_or_else(|| panic!("expected absolute test engine path"));
    let station = cx.new(|cx| Station::new(Some(place), cx));
    let appearance = Rc::new(RefCell::new(None::<Entity<UiAppearance>>));
    let keep = appearance.clone();
    let (mut v, panel, services) = crate::support::open(cx, |_, s, a, w, c| {
        keep.replace(Some(a.clone()));
        let s = RunServices::new(
            station.clone(),
            s.runs(),
            s.documents(),
            s.analysis(),
            s.navigator(),
            s.context(),
            s.project(),
        );
        create_run_panel(s, a, 0, w, c)
    });
    let appearance = appearance
        .borrow()
        .clone()
        .unwrap_or_else(|| panic!("panel appearance"));
    let runs = services.runs();
    let started = Rc::new(RefCell::new(None::<RunId>));
    let slot = started.clone();
    let forward = runs.clone();
    let run_request = request(&scratch);
    let forwarding = v.update(|_, cx| {
        cx.subscribe(&station, move |_, event: &StationEvent, cx| match event {
            StationEvent::SessionReady {
                generation,
                control,
            } => {
                let id = forward
                    .update(cx, |r, cx| match start {
                        Start::Run => r.start(
                            super::session(*generation),
                            control.clone(),
                            run_request.clone(),
                            cx,
                        ),
                        Start::Debug => r.start_debug(
                            super::session(*generation),
                            control.clone(),
                            run_request.clone(),
                            Vec::new(),
                            false,
                            cx,
                        ),
                    })
                    .unwrap_or_else(|e| panic!("start: {e:?}"));
                slot.replace(Some(id));
            }
            StationEvent::Control { generation, event } => forward
                .update(cx, |r, cx| r.receive(*generation, event, cx))
                .unwrap_or_else(|e| panic!("receive: {e:?}")),
            _ => {}
        })
    });
    v.executor().allow_parking();
    v.update(|_, cx| station.update(cx, |s, cx| s.start_session(cx)))
        .unwrap_or_else(|e| panic!("session: {e:?}"));
    Session {
        v,
        panel,
        runs,
        station,
        appearance,
        program,
        scratch,
        started,
        _forwarding: forwarding,
    }
}

/// The engine received the request lines of `script`, apart from the station's heartbeats.
fn assert_sent(program: &Path, script: &str) {
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(program))
        .unwrap_or_else(|e| panic!("journal: {e}"));
    let aside = script
        .lines()
        .find_map(|line| line.strip_prefix("! aside "))
        .unwrap_or_else(|| panic!("the script sets the heartbeat aside"));
    let sent = journal
        .lines()
        .filter(|line| !line.starts_with(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
        .filter(|line| !line.starts_with(aside))
        .collect::<Vec<_>>();
    let expected = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>();
    assert_eq!(
        sent.iter().map(|line| method(line)).collect::<Vec<_>>(),
        expected.iter().map(|line| method(line)).collect::<Vec<_>>()
    );
    for (sent, expected) in sent.iter().zip(&expected) {
        if !expected.contains('*') {
            assert_eq!(sent, expected);
        }
    }
}

#[gpui::test]
async fn stop_in_stop_requested_sends_the_second_stop_once_and_then_turns_off_with_its_reason(
    cx: &mut TestAppContext,
) {
    if supervise(
        "run::second_stop::stop_in_stop_requested_sends_the_second_stop_once_and_then_turns_off_with_its_reason",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    let Session {
        mut v,
        panel,
        runs,
        station,
        appearance,
        program,
        scratch,
        started,
        _forwarding,
    } = session(cx, "run-panel-second-stop", SCRIPT, Start::Run);
    run_reaches(&v, &panel, &runs, "the running run", |run| {
        run.phase == Phase::Running
    })
    .await;
    draw(&mut v);
    assert_eq!(stop_state(&mut v, &panel), Some(ActionState::Enabled));

    // The first Stop: the engine accepts it and the run goes through cleanup.
    press_stop(&mut v);
    run_reaches(&v, &panel, &runs, "the accepted stop", |run| {
        run.phase == Phase::StopRequested
    })
    .await;
    draw(&mut v);
    let first = v.update(|_, cx| runs.read(cx).snapshot().current.clone());
    assert_eq!(
        first.as_ref().map(|run| run.stops),
        Some(AcceptedStops::Cleanup)
    );
    for (lang, status, _stop) in [
        (UiLanguage::Korean, "정지 요청됨", "정지"),
        (UiLanguage::English, "Stop requested", "Stop"),
    ] {
        v.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(lang, cx)));
        draw(&mut v);
        assert_eq!(
            stop_state(&mut v, &panel),
            Some(ActionState::Enabled),
            "{lang:?} Stop after the accepted first stop"
        );
        let label = format!("status:triangle-alert.svg:{status}");
        assert!(v.debug_bounds(Box::leak(label.into_boxed_str())).is_some());
        assert!(
            v.debug_bounds("run-stop-icon").is_some(),
            "{lang:?} enabled Stop label"
        );
    }

    // Stop again: the second stop goes to the engine.
    press_stop(&mut v);
    run_reaches(&v, &panel, &runs, "the accepted second stop", |run| {
        run.stops == AcceptedStops::SkippingCleanup
    })
    .await;
    draw(&mut v);
    let second = v.update(|_, cx| runs.read(cx).snapshot().current.clone());
    assert_eq!(
        second.as_ref().map(|run| (run.phase, run.id)),
        Some((
            Phase::StopRequested,
            started
                .borrow()
                .unwrap_or_else(|| panic!("the run started"))
        ))
    );

    // Once that one was accepted, Stop is off with its reason; pressing it sends nothing.
    for (lang, reason, label, refusal) in [
        (
            UiLanguage::English,
            "stop already requested",
            "Stop · Unavailable (stop already requested)",
            "Unavailable (stop already requested)",
        ),
        (
            UiLanguage::Korean,
            "정지가 이미 요청됨",
            "정지 · 쓸 수 없음(정지가 이미 요청됨)",
            "쓸 수 없음(정지가 이미 요청됨)",
        ),
    ] {
        v.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(lang, cx)));
        draw(&mut v);
        assert_eq!(
            stop_state(&mut v, &panel),
            Some(ActionState::Unavailable(reason.into())),
            "{lang:?} Stop after the accepted second stop"
        );
        assert!(
            v.debug_bounds(Box::leak(
                format!(
                    "run-stop-unavailable:{}",
                    label.split_once(" · ").unwrap().1
                )
                .into_boxed_str()
            ))
            .is_some(),
            "{lang:?} {label}"
        );
        press_stop(&mut v);
        draw(&mut v);
        let refused = v
            .update(|w, cx| panel.update(cx, |p, cx| p.stop(w, cx)))
            .err()
            .unwrap_or_else(|| panic!("{lang:?} Stop after the accepted second stop was sent"));
        assert_eq!(refused.text(lang), refusal);
    }

    // The engine ends the run; the session's shutdown is the next line it receives, after any
    // stop the panel might still have sent.
    v.update(|_, cx| station.update(cx, |s, cx| s.end_session(cx)))
        .unwrap_or_else(|e| panic!("end session: {e:?}"));
    run_reaches(&v, &panel, &runs, "the end of the run", |run| {
        run.outcome.is_some()
    })
    .await;
    station
        .condition::<StationEvent>(&v, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    draw(&mut v);
    let ended = v.update(|_, cx| runs.read(cx).snapshot().current.clone());
    assert_eq!(
        ended
            .as_ref()
            .and_then(|run| run.outcome.as_ref())
            .map(|outcome| &outcome.cause),
        Some(&EndCause::Stopped)
    );
    assert_eq!(
        v.update(|_, cx| panel.read(cx).frame().status).as_deref(),
        Some("정지 완료")
    );
    assert_eq!(
        v.update(|_, cx| station.read(cx).snapshot().session.clone()),
        SessionState::Ended(SessionEnd::Exited { code: 0 })
    );

    assert_sent(&program, SCRIPT);
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// The debug strip's Stop (contract 54's live table, S3-C decisions 93.3): on after the accepted
/// first stop, it sends the second stop once; once the engine accepted that one it is off with
/// the reason `정지가 이미 요청됨` / `stop already requested`, drawn in both languages, and a press
/// sends nothing. A table or a run view that keeps it on after the second stop fails here.
#[gpui::test]
async fn the_debug_strip_stop_is_off_with_its_reason_once_the_second_stop_was_accepted(
    cx: &mut TestAppContext,
) {
    if supervise(
        "run::second_stop::the_debug_strip_stop_is_off_with_its_reason_once_the_second_stop_was_accepted",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    let Session {
        mut v,
        panel,
        runs,
        station,
        appearance,
        program,
        scratch,
        started: _,
        _forwarding,
    } = session(
        cx,
        "run-panel-debug-second-stop",
        DEBUG_SCRIPT,
        Start::Debug,
    );
    let token = |run: &hbs_runs::RunView| run.debug.as_ref().map(|debug| debug.token);
    run_reaches(&v, &panel, &runs, "the running observation", |run| {
        token(run) == Some(1)
    })
    .await;
    draw(&mut v);
    assert!(
        v.update(|_, cx| panel.read(cx).frame().debug.is_some()),
        "the debug strip is drawn"
    );
    assert_eq!(stop_state(&mut v, &panel), Some(ActionState::Enabled));

    // The first Stop, then the engine's stop-requested observation.
    press_stop(&mut v);
    run_reaches(&v, &panel, &runs, "the accepted stop", |run| {
        run.stops == AcceptedStops::Cleanup && token(run) == Some(2)
    })
    .await;
    draw(&mut v);
    for (lang, _stop) in [(UiLanguage::Korean, "정지"), (UiLanguage::English, "Stop")] {
        v.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(lang, cx)));
        draw(&mut v);
        assert_eq!(
            stop_state(&mut v, &panel),
            Some(ActionState::Enabled),
            "{lang:?} Stop after the accepted first stop"
        );
        assert!(
            v.debug_bounds("run-stop-icon").is_some(),
            "{lang:?} enabled Stop label"
        );
    }

    // The second Stop goes to the engine, which accepts it and still reports stop-requested.
    press_stop(&mut v);
    run_reaches(&v, &panel, &runs, "the accepted second stop", |run| {
        run.stops == AcceptedStops::SkippingCleanup && token(run) == Some(3)
    })
    .await;
    draw(&mut v);
    for (lang, reason, label, state) in [
        (
            UiLanguage::English,
            "stop already requested",
            "Stop · Unavailable (stop already requested)",
            "Stop requested",
        ),
        (
            UiLanguage::Korean,
            "정지가 이미 요청됨",
            "정지 · 쓸 수 없음(정지가 이미 요청됨)",
            "정지 요청됨",
        ),
    ] {
        v.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(lang, cx)));
        draw(&mut v);
        assert_eq!(
            stop_state(&mut v, &panel),
            Some(ActionState::Unavailable(reason.into())),
            "{lang:?} Stop after the accepted second stop"
        );
        let debug = v.update(|_, cx| panel.read(cx).frame().debug);
        assert_eq!(
            debug.as_ref().map(|d| d.stop.clone()),
            Some(ActionState::Unavailable(reason.into())),
            "{lang:?} the debug strip's Stop"
        );
        assert!(
            v.debug_bounds(Box::leak(
                format!(
                    "run-stop-unavailable:{}",
                    label.split_once(" · ").unwrap().1
                )
                .into_boxed_str()
            ))
            .is_some(),
            "{lang:?} {label}"
        );
        assert!(
            debug.is_some_and(|d| d.position.starts_with(state)),
            "{lang:?} the strip still shows the engine's state"
        );
        // The button is off: a press reaches nothing.
        press_stop(&mut v);
        draw(&mut v);
        assert_eq!(
            v.update(|_, cx| panel.read(cx).frame().message),
            None,
            "{lang:?} a press of the off Stop"
        );
    }

    // The engine ends the run on the session's shutdown, the next line it receives.
    v.update(|_, cx| station.update(cx, |s, cx| s.end_session(cx)))
        .unwrap_or_else(|e| panic!("end session: {e:?}"));
    run_reaches(&v, &panel, &runs, "the end of the run", |run| {
        run.outcome.is_some()
    })
    .await;
    station
        .condition::<StationEvent>(&v, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    let ended = v.update(|_, cx| runs.read(cx).snapshot().current.clone());
    assert_eq!(
        ended
            .as_ref()
            .and_then(|run| run.outcome.as_ref())
            .map(|outcome| &outcome.cause),
        Some(&EndCause::Stopped)
    );
    assert_sent(&program, DEBUG_SCRIPT);
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
