//! Acceptance 2 (FX-BRK judgment 2): a breakpoint removed in the list while a debug run is paused
//! goes to the engine by the path F9 takes. Until the engine accepts the new set, the rows of
//! that file are `중단점 확인 대기` in the list, as in the gutter; then they are the run's again,
//! and the run no longer stops on the removed line. The real engine runs the example under the
//! bounded supervisor, as `run::stage_five` does.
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

// gpui advances virtual timers while parked; the real child's heartbeat needs them.
fn heartbeat(h: &mut AppHarness) {
    h.cx.executor()
        .advance_clock(Duration::from_millis(hbs_station::HEARTBEAT_INTERVAL_MS));
    h.settle();
}

/// The next debug report in `state` after the token `after`. Fails on a stop at `never` (a
/// line of the group file) and on a run that ends.
async fn paused(
    h: &mut AppHarness,
    events: &Events<RunsEvent>,
    state: DebugState,
    after: u64,
) -> Arc<DebugChanged> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                heartbeat(h);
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

fn start_debug(h: &mut AppHarness) {
    editor::press(h, "f4");
    h.main_window().draw();
    h.settle();
    editor::press(h, "home");
    editor::press(h, "enter");
    editor::press(h, "end");
    editor::press(h, "up");
    editor::press(h, "enter");
    assert!(h.read(|a, cx| a.run_settings().unwrap().read(cx).frame().debug));
    editor::press(h, "tab");
    editor::press(h, "enter");
}

#[gpui::test]
async fn a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run",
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
    let mut h = launch(cx, &scratch, inputs);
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
    start_debug(&mut h);
    let at = paused(&mut h, &run, DebugState::AtBreakpoint, 0).await;
    assert_eq!(at.step.as_ref().map(|s| s.line), Some(6));
    h.settle();
    h.main_window().draw();
    // The engine accepted the three: the list shows the run's answer.
    assert_eq!(
        places(&h),
        [
            "tests/boot.hbt · 줄 6",
            "commands/power.hbt · 줄 7",
            "commands/power.hbt · 줄 8",
        ]
    );
    assert!(rows(&h).iter().all(|r| r.target == BreakpointTarget::Here));
    // Every list the panel makes from now on, in order.
    let list = list(&h);
    let made = Rc::new(RefCell::new(Vec::<Arc<[BreakpointListRow]>>::new()));
    let sink = made.clone();
    let _made = h.cx.update(|cx| {
        cx.observe(&list, move |list, cx| {
            sink.borrow_mut().push(list.read(cx).rows())
        })
    });
    // `backspace` on power.hbt line 8 in the list.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "backspace");
    let documents = h.read(|a, _| a.models().documents().clone());
    assert!(h.cx.read(|cx| matches!(documents.read(cx).live_breakpoints(group), Some(None))));
    let marks = Events::<hbs_workspace::LiveLineChanged>::watch(&mut h, &documents);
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
    // Before the engine's answer the group file's row awaited it; the test file's did not
    // change. After it, the run's answer again, the same in the gutter.
    let group_row = |rows: &[BreakpointListRow]| {
        rows.iter()
            .find(|r| r.place.as_ref() == "commands/power.hbt · 줄 7")
            .map(|r| {
                (
                    r.target.clone(),
                    r.state.as_ref().map(|(t, _)| t.to_string()),
                )
            })
    };
    assert!(
        made.borrow().iter().any(|rows| group_row(rows)
            == Some((BreakpointTarget::Pending, Some("중단점 확인 대기".into())))),
        "the list never showed the group file's breakpoint awaiting the engine: {:?}",
        made.borrow()
    );
    assert_eq!(
        places(&h),
        ["tests/boot.hbt · 줄 6", "commands/power.hbt · 줄 7"]
    );
    assert_eq!(group_row(&rows(&h)), Some((BreakpointTarget::Here, None)));
    assert_eq!(
        gutter(&mut h, &scratch, GROUP, 6),
        Some(GutterMark::Breakpoint)
    );
    assert_eq!(gutter(&mut h, &scratch, GROUP, 7), None);
    // Replacing the set publishes the same paused position at a new token.
    let accepted = paused(&mut h, &run, DebugState::AtBreakpoint, at.token).await;
    assert_eq!(accepted.step, at.step);
    // Continue: it stops on line 7 of the group file and not on its line 8.
    editor::press(&mut h, "f5");
    let inside = paused(&mut h, &run, DebugState::AtBreakpoint, accepted.token).await;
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
                heartbeat(&mut h);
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
