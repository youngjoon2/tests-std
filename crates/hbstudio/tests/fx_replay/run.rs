//! Acceptance 3 (goal 3): a run started during a plan replay takes the debug keys and the
//! position. The real engine runs a debug run of the example under the bounded supervisor, as
//! `fx_brk::debug` does.
use super::*;
use hbs_runs::{DebugChanged, DebugState, Known, Phase, RunsEvent};
use hbs_station::{SessionEnd, SessionState, StationEvent};
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    sync::Arc,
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

/// The first debug report of the run at a breakpoint. Fails on a run that ends first.
async fn at_breakpoint(events: &Events<RunsEvent>) -> Arc<DebugChanged> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = &s.current {
                    assert_ne!(run.phase, Phase::Ended, "ended early: {:?}", run.outcome);
                    if let Some(d) = &run.debug
                        && d.state == Known::Known(DebugState::AtBreakpoint)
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

/// A debug run started while a plan replay stands at the call of line 6 ends the replay: the
/// panel has no replay, the source's strip and the step cards no `계획`, and the position the
/// panel and the gutter show is the run's (`실행 중 위치`, line 7 where the run halts). The debug
/// keys walk the run then: F5 continues it to its end. Catches a replay that outlives the start
/// of a run, its `계획` mark beside the run's position, and keys that still walk the replay.
#[gpui::test]
async fn a_run_started_during_a_replay_takes_the_position_and_the_keys(cx: &mut TestAppContext) {
    // Alone (package LOAD-8, as LOAD-3's four in `run::stage_five` and `fx_simmon`): the engine
    // holds the run on its real-time lease while the test works, and the heartbeat goes from this
    // test thread's foreground, which the other supervised cases of the test process can starve.
    if hbs_testkit::supervise_alone(
        "fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-replay-run");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch(cx, &scratch, inputs);
    // The real engine holds the debug run on a lease of 3 s of real time: the heartbeat goes each
    // half second of real time whenever the foreground runs, also while the test reads and draws
    // the halted run (package LOAD-8, as `run::real::launch` since LOAD-3). Before, it went only
    // when the test clock moved (`advance_clock` after each event of the run, or a park).
    h.keep_lease();
    h.pulse();
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h, &scratch);
    f9(&mut h, &scratch, hand::TEST_PATH, 7);
    editor::focus_view(&mut h, doc);
    press(&mut h, "f10");
    assert_eq!(place(&h), Some(("boot.hbt".into(), 6)));
    assert_eq!(source_mark(&h, doc), (Some(6), Some("계획 · 6줄".into())));
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    crate::run::choices::start_debug(&mut h, false);
    let at = at_breakpoint(&run).await;
    assert_eq!(at.step.as_ref().map(|s| s.line), Some(7));
    h.settle();
    // The replay ended when the run started; the position is the run's.
    assert_eq!(replay(&h), None);
    assert_eq!(source_mark(&h, doc), (None, None));
    let [steps, diagram] = derived_marks(&h, doc);
    assert_eq!((steps.0, diagram.0), (None, None));
    let panel = panel(&h);
    let position =
        h.cx.read(|cx| panel.read(cx).frame().debug.map(|d| d.position.to_string()));
    assert_eq!(position.as_deref(), Some("일시 정지 · 중단점 · 7줄"));
    let locations = h.cx.read(|cx| panel.read(cx).positions());
    assert!(
        locations
            .iter()
            .any(|row| row.contains("Group debug") && row.contains("boot.hbt")),
        "{locations:?}"
    );
    assert_eq!(marked_rows(&mut h, &scratch, hand::TEST_PATH), [6]);
    // The keys are the run's: F5 continues it, and it ends.
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "f5");
    loop {
        match run.next().await {
            RunsEvent::Changed(s) => {
                let Some(current) = &s.current else { continue };
                if current.phase == Phase::Ended {
                    break;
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
    assert_eq!(replay(&h), None);
    drop(h);
    scratch.finish();
}
