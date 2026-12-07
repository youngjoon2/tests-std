//! Acceptance 2 (FX-BRK judgment 2): a breakpoint removed in the list while a debug run is paused
//! goes to the engine by the path F9 takes. Until the engine accepts the new set, the rows of
//! that file are `중단점 확인 대기` in the list, as in the gutter; then they are the run's again,
//! and the run no longer stops on the removed line.
//!
//! Two tests (FX-SIMMON, the fix of a test that leaned on time): the real engine runs the example
//! under the bounded supervisor, as `run::stage_five` does, for the run that no longer stops on
//! the removed line; the replay peer answers the new set only when the test has seen the list
//! awaiting it (`! event before`), so the wait before the answer and its end after it are
//! triggered by events and never by how fast an engine answers.
use super::*;
use hbs_runs::{DebugChanged, DebugState, Known, Phase, RunsEvent};
use hbs_station::{SessionEnd, SessionState, StationEvent};
use hbs_workspace::BreakpointTarget;
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};

const SCRIPT: &str = "import '../commands/power.hbt'\nuses supply main\nuses relay ign\n\ntest Group debug\n  call power_up psu=main sw=ign limit=2A\n  main.off\n  ign.open\n";

/// The events of an entity in order, awaited one at a time.
struct Events<E> {
    pending: Rc<RefCell<(VecDeque<E>, Option<Waker>)>>,
    _subscription: gpui::Subscription,
}
impl<E: Clone + 'static> Events<E> {
    fn watch<T: gpui::EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
        let pending = Rc::new(RefCell::new((VecDeque::new(), None::<Waker>)));
        let sink = pending.clone();
        let subscription = h.cx.update(|cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                let mut pending = sink.borrow_mut();
                pending.0.push_back(event.clone());
                if let Some(waker) = pending.1.take() {
                    waker.wake();
                }
            })
        });
        Self {
            pending,
            _subscription: subscription,
        }
    }
    async fn next(&self) -> E {
        poll_fn(|cx| {
            let mut pending = self.pending.borrow_mut();
            match pending.0.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    pending.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

/// The app over `inputs` as [`launch`] makes it, its real-time lease and the test clock's pulse
/// taken before any session (package LOAD-8, as `run::real::launch` since LOAD-3): the engine
/// holds the debug run on a lease of 3 s of real time, and the heartbeat goes each half second of
/// real time whenever the foreground runs, also while the test thread draws, presses keys and
/// lets the background work end. Before, the heartbeat went only when the test clock moved
/// (`advance_clock` after each event of the run, or a park): under load the work between two
/// events outlived the lease, the engine ended the run (`heartbeat_expired`) and the group
/// file's gutter showed the rows of no run (`Unavailable`).
fn launch_held(cx: &mut TestAppContext, scratch: &ScratchApp, inputs: AppInputs) -> AppHarness {
    let mut h = launch(cx, scratch, inputs);
    h.keep_lease();
    h.pulse();
    h
}

/// The next debug report in `state` after the token `after`. Fails on a stop at `never` (a
/// line of the group file) and on a run that ends.
async fn paused(events: &Events<RunsEvent>, state: DebugState, after: u64) -> Arc<DebugChanged> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = &s.current {
                    assert_ne!(run.phase, Phase::Ended, "ended early: {:?}", run.outcome);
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

/// The list row of power.hbt line 7: where it stands and its state's words.
fn group_row(rows: &[BreakpointListRow]) -> Option<(BreakpointTarget, Option<String>)> {
    rows.iter()
        .find(|r| r.place.as_ref() == "commands/power.hbt · 7줄")
        .map(|r| {
            (
                r.target.clone(),
                r.state.as_ref().map(|(t, _)| t.to_string()),
            )
        })
}

/// The real engine's half: the set without power.hbt line 8 reaches the run, which then stops on
/// line 7 and not on line 8; after the engine's answer the list and the gutter are the run's. The
/// row awaiting the answer is the peer test's below: with a real engine its answer can come
/// before the list made that row (the list makes its rows on the background executor, and a
/// newer change replaces the older work).
#[gpui::test]
async fn a_breakpoint_removed_in_the_list_is_gone_from_the_run(cx: &mut TestAppContext) {
    // Alone (package LOAD-8, as LOAD-3's four in `run::stage_five` and `fx_simmon`): the engine
    // holds the run on its real-time lease while the test works, and the heartbeat goes from this
    // test thread's foreground, which the other supervised cases of the test process can starve.
    if hbs_testkit::supervise_alone(
        "fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-brk-debug");
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'
",
    );
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch_held(cx, &scratch, inputs);
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h, &scratch);
    f9(&mut h, &scratch, GROUP, 7);
    f9(&mut h, &scratch, GROUP, 8);
    f9(&mut h, &scratch, hand::TEST_PATH, 6);
    let group = editor::open(&mut h, &scratch, GROUP, NavTarget::Start);
    assert_eq!(
        editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start),
        doc
    );
    editor::focus_view(&mut h, doc);
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    crate::run::choices::start_debug(&mut h, false);
    let at = paused(&run, DebugState::AtBreakpoint, 0).await;
    assert_eq!(at.step.as_ref().map(|s| s.line), Some(6));
    h.settle();
    h.main_window().draw();
    // The engine accepted the three: the list shows the run's answer.
    assert_eq!(
        places(&h),
        [
            "tests/boot.hbt · 6줄",
            "commands/power.hbt · 7줄",
            "commands/power.hbt · 8줄",
        ]
    );
    assert!(rows(&h).iter().all(|r| r.target == BreakpointTarget::Here));
    // `backspace` on power.hbt line 8 in the list.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    let documents = h.read(|a, _| a.models().documents().clone());
    let marks = Events::<hbs_workspace::LiveLineChanged>::watch(&mut h, &documents);
    editor::press(&mut h, "end");
    editor::press(&mut h, "backspace");
    loop {
        marks.next().await;
        if h.cx.read(|cx| {
            documents
                .read(cx)
                .live_breakpoints(group)
                .flatten()
                .is_some_and(|r| r.steps.iter().all(|s| s.line != 8))
        }) {
            break;
        }
    }
    h.settle();
    h.main_window().draw();
    // After the engine's answer, the run's answer again, the same in the gutter.
    assert_eq!(
        places(&h),
        ["tests/boot.hbt · 6줄", "commands/power.hbt · 7줄"]
    );
    assert_eq!(group_row(&rows(&h)), Some((BreakpointTarget::Here, None)));
    assert_eq!(
        gutter(&mut h, &scratch, GROUP, 6),
        Some(GutterMark::Breakpoint)
    );
    assert_eq!(gutter(&mut h, &scratch, GROUP, 7), None);
    // Replacing the set publishes the same paused position at a new token.
    let accepted = paused(&run, DebugState::AtBreakpoint, at.token).await;
    assert_eq!(accepted.step, at.step);
    // Continue: it stops on line 7 of the group file and not on its line 8.
    editor::press(&mut h, "f5");
    let inside = paused(&run, DebugState::AtBreakpoint, accepted.token).await;
    assert_eq!(inside.step.as_ref().map(|s| s.line), Some(7));
    editor::press(&mut h, "f5");
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let Some(current) = &s.current else { continue };
                if current.phase == Phase::Ended {
                    break;
                }
                if let Some(d) = &current.debug
                    && d.token > inside.token
                    && d.state == Known::Known(DebugState::AtBreakpoint)
                {
                    panic!("the run stopped on a removed breakpoint: {:?}", d.step);
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("continue failed: {detail:?}"),
            _ => {}
        }
    }
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let SessionState::Ended(end) = &s.session
        {
            assert!(matches!(end, SessionEnd::Exited { .. }), "{end:?}");
            break;
        }
    }
    h.settle();
    drop(h);
    scratch.finish();
}

/// The engine of [`a_breakpoint_removed_in_the_list_awaits_the_engines_answer`]: the replay peer
/// pauses the run on the test file's line 6 and answers the replaced set only on the test's
/// signal (`! event before`).
const REPLACE_PEER: &str = include_str!("../fx_simmon/brk-replace.peer");

/// The wait before the engine's answer and its end after it, each triggered by an event: the
/// engine (the replay peer) answers the set without power.hbt line 8 only when the test, having
/// let every task of the app run, has seen the list's row of line 7 `중단점 확인 대기`, as the
/// gutter's mark; after the answer they are the run's again. The slips: a list that shows the
/// row as the run's before the engine answered (or never shows the wait), a wait that outlives
/// the answer.
#[gpui::test]
async fn a_breakpoint_removed_in_the_list_awaits_the_engines_answer(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-brk-awaits");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    std::fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let answer = hbs_testkit::TestSignal::new().unwrap();
    let folder = scratch
        .root()
        .join("records")
        .join("20260101T000000Z-00000001");
    let script = REPLACE_PEER
        .replace("@FOLDER@", &folder.to_str().unwrap().replace('\\', "/"))
        .replace("@SIGNAL@", answer.name());
    std::fs::write(hbs_testkit::peer::script_path(&program), script).unwrap();
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch_held(cx, &scratch, inputs);
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h, &scratch);
    f9(&mut h, &scratch, GROUP, 7);
    f9(&mut h, &scratch, GROUP, 8);
    f9(&mut h, &scratch, hand::TEST_PATH, 6);
    let group = editor::open(&mut h, &scratch, GROUP, NavTarget::Start);
    assert_eq!(
        editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start),
        doc
    );
    editor::focus_view(&mut h, doc);
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    crate::run::choices::start_debug(&mut h, false);
    let at = paused(&run, DebugState::AtBreakpoint, 0).await;
    assert_eq!(at.step.as_ref().map(|s| s.line), Some(6));
    h.settle();
    h.main_window().draw();
    assert_eq!(group_row(&rows(&h)), Some((BreakpointTarget::Here, None)));
    // `backspace` on power.hbt line 8 in the list. The engine holds its answer: every task of
    // the app runs to its end and the list is what it shows before the answer.
    let documents = h.read(|a, _| a.models().documents().clone());
    let marks = Events::<hbs_workspace::LiveLineChanged>::watch(&mut h, &documents);
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "backspace");
    h.settle();
    h.main_window().draw();
    assert!(h.cx.read(|cx| matches!(documents.read(cx).live_breakpoints(group), Some(None))));
    assert_eq!(
        group_row(&rows(&h)),
        Some((BreakpointTarget::Pending, Some("중단점 확인 대기".into())))
    );
    assert_eq!(
        places(&h),
        ["tests/boot.hbt · 6줄", "commands/power.hbt · 7줄"]
    );
    assert_eq!(
        gutter(&mut h, &scratch, GROUP, 6),
        Some(GutterMark::Pending)
    );
    // The engine answers: the same paused position at a new token, and the row is the run's
    // again, in the list and the gutter.
    answer.set().unwrap();
    let accepted = paused(&run, DebugState::AtBreakpoint, at.token).await;
    assert_eq!(accepted.step, at.step);
    loop {
        if h.cx.read(|cx| {
            documents
                .read(cx)
                .live_breakpoints(group)
                .flatten()
                .is_some_and(|r| r.steps.iter().all(|s| s.line != 8))
        }) {
            break;
        }
        marks.next().await;
    }
    h.settle();
    h.main_window().draw();
    assert_eq!(group_row(&rows(&h)), Some((BreakpointTarget::Here, None)));
    assert_eq!(
        gutter(&mut h, &scratch, GROUP, 6),
        Some(GutterMark::Breakpoint)
    );
    // Continue: the peer ends the run, and the session ends.
    assert_eq!(
        editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start),
        doc
    );
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "f5");
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                if s.current.as_ref().is_some_and(|r| r.phase == Phase::Ended) {
                    break;
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("continue failed: {detail:?}"),
            _ => {}
        }
    }
    h.settle();
    drop(h);
    scratch.finish();
}

/// Runs the debug run of the test file `doc` to its end with F5 from where it is, and answers
/// the lines of `GROUP` it stops at on the way (by the step's input file).
async fn stops_to_the_end(
    h: &mut AppHarness,
    run: &Events<RunsEvent>,
    group: &hbs_schema::Digest,
    mut after: u64,
) -> Vec<u32> {
    let mut stops = Vec::new();
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let Some(current) = &s.current else { continue };
                if current.phase == Phase::Ended {
                    return stops;
                }
                if let Some(d) = &current.debug
                    && d.token > after
                    && d.state == Known::Known(DebugState::AtBreakpoint)
                {
                    after = d.token;
                    let step = d
                        .step
                        .clone()
                        .unwrap_or_else(|| panic!("a stop has a step"));
                    assert_eq!(
                        &step.input, group,
                        "stopped outside the group file: {step:?}"
                    );
                    stops.push(step.line);
                    h.settle();
                    editor::press(h, "f5");
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    }
}

/// Package UXR-W3M (ACC-7.47, `ux.md` 7.2 「닫힌 파일의 중단점」 and 「켜고 끄기」): the group
/// file's breakpoints are set with F9, line 8 turned off from the list, and its tab closed. A
/// debug run of the test stops on the group file's line 7 (the closed file's kept breakpoint
/// that is on) and not on its line 8 (off); turned on again in the list, a second run stops on
/// both. The real engine runs the example. Catches a run that uses the open documents' breakpoints
/// only (no stop at all), one that sends a breakpoint turned off (a stop on line 8 in the first
/// run), and a turned-on one that stays off.
#[gpui::test]
async fn a_closed_group_files_breakpoint_stops_and_one_turned_off_does_not(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise_alone(
        "fx_brk::debug::a_closed_group_files_breakpoint_stops_and_one_turned_off_does_not",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-w3m-closed");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch_held(cx, &scratch, inputs);
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h, &scratch);
    f9(&mut h, &scratch, GROUP, 7);
    f9(&mut h, &scratch, GROUP, 8);
    let group = editor::open(&mut h, &scratch, GROUP, NavTarget::Start);
    // Line 8 off with `space` in the list, then the group file's tab closes.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "space");
    h.settle();
    editor::focus_view(&mut h, group);
    editor::press(&mut h, "ctrl-w");
    h.settle();
    assert_eq!(
        crate::start::document_at(&h, &scratch.project_path(GROUP)),
        None
    );
    h.main_window().draw();
    h.settle();
    assert_eq!(
        rows(&h)
            .iter()
            .map(|r| (
                r.place.to_string(),
                r.state.as_ref().map(|(t, _)| t.to_string())
            ))
            .collect::<Vec<_>>(),
        [
            ("commands/power.hbt · 7줄".to_owned(), None),
            (
                "commands/power.hbt · 8줄".to_owned(),
                Some("중단점 꺼 둠".to_owned())
            ),
        ]
    );
    let digest = editor::analysis(&h, doc)
        .and_then(|analysis| analysis.plan.as_ref().map(|plan| plan.files()[1].clone()))
        .unwrap_or_else(|| panic!("no plan of the test with its group file"));
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    editor::focus_view(&mut h, doc);
    crate::run::choices::start_debug(&mut h, false);
    assert_eq!(stops_to_the_end(&mut h, &run, &digest, 0).await, [7]);
    // The session ends before the next start.
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let SessionState::Ended(end) = &s.session
        {
            assert!(matches!(end, SessionEnd::Exited { .. }), "{end:?}");
            break;
        }
    }
    h.settle();
    // Line 8 on again in the list: the next run stops on both.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "space");
    h.settle();
    h.main_window().draw();
    let off = rows(&h)
        .iter()
        .filter(|r| r.target == BreakpointTarget::Off)
        .count();
    assert_eq!(off, 0, "{:?}", places(&h));
    // The first run showed its stop in the group file: the test file's tab comes forward.
    assert_eq!(
        editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start),
        doc
    );
    editor::focus_view(&mut h, doc);
    // A watcher of its own: the first run's last events are not the second's.
    drop(run);
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    crate::run::choices::start_debug(&mut h, false);
    assert_eq!(stops_to_the_end(&mut h, &run, &digest, 0).await, [7, 8]);
    h.settle();
    drop(h);
    scratch.finish();
}
