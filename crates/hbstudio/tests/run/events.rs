//! A windowless run is driven by model events from the actual child process. The supervisor
//! bounds the whole worker, including its descendants. It is never the mechanism for a
//! successful close or an assertion of process exit.
use crate::support::AppHarness;
use gpui::{Entity, EventEmitter, Subscription};
use hbs_runs::{Phase, RunView, RunsEvent};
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

pub(super) fn supervisor(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// A case whose verdict the real engine's 3 s lease decides (package LOAD-3): its worker runs
/// while no other supervised case of this test process runs (`hbs_testkit::supervise_alone`, as
/// for the product's deadlines in FU3-CONF, judgment J82). The heartbeat goes from the test
/// thread's foreground, which the load of the other cases can keep from running.
pub(super) fn supervisor_alone(name: &str) -> bool {
    hbs_testkit::supervise_alone(name, LIMITS) == hbs_testkit::Role::Supervisor
}

const LIMITS: hbs_testkit::Limits = hbs_testkit::Limits {
    case: Duration::from_secs(90),
    reap: Duration::from_secs(30),
};

#[derive(Default)]
struct Pending<E> {
    ready: VecDeque<E>,
    waker: Option<Waker>,
}
pub(super) struct Events<E> {
    pending: Rc<RefCell<Pending<E>>>,
    _subscription: Subscription,
}
impl<E: Clone + 'static> Events<E> {
    pub fn watch<T: EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
        Self::collect(h, |cx, push| {
            cx.subscribe(entity, move |_, event: &E, _| push(event.clone()))
        })
    }
    pub fn collect(
        h: &mut AppHarness,
        subscribe: impl FnOnce(&mut gpui::App, Box<dyn Fn(E)>) -> Subscription,
    ) -> Self {
        let pending = Rc::new(RefCell::new(Pending {
            ready: VecDeque::new(),
            waker: None,
        }));
        let sink = pending.clone();
        let subscription = h.cx.update(|cx| {
            subscribe(
                cx,
                Box::new(move |event| {
                    let mut pending = sink.borrow_mut();
                    pending.ready.push_back(event);
                    if let Some(waker) = pending.waker.take() {
                        waker.wake();
                    }
                }),
            )
        });
        Self {
            pending,
            _subscription: subscription,
        }
    }
    pub async fn next(&self) -> E {
        poll_fn(|cx| {
            let mut pending = self.pending.borrow_mut();
            if let Some(event) = pending.ready.pop_front() {
                Poll::Ready(event)
            } else {
                pending.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}
pub(super) async fn phase(events: &Events<RunsEvent>, phase: Phase) -> Arc<RunView> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = &s.current {
                    if run.phase == phase {
                        return run.clone();
                    }
                    assert_ne!(
                        run.phase,
                        Phase::Ended,
                        "run ended early: {:?}",
                        run.outcome
                    );
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("control during run: {detail:?}"),
            _ => {}
        }
    }
}
pub(super) async fn os_exit(events: &Events<StationEvent>) -> i64 {
    loop {
        if let StationEvent::Changed(s) = events.next().await
            && let SessionState::Ended(end) = &s.session
        {
            if let SessionEnd::Exited { code } = end {
                return *code;
            }
            panic!("expected the observed OS exit: {end:?}");
        }
    }
}
