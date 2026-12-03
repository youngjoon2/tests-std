//! The real engine's lease in the windowless tests (package LOAD-3).
//!
//! A real `hbs.exe` that holds a run ends its control when no heartbeat came for 3 s of real time
//! (`hbs_cli.md` 22.5). The app's heartbeat is the station's foreground task, timed by the
//! foreground executor's timer of `HEARTBEAT_INTERVAL_MS`. Under gpui's test executor that
//! timer's clock moves only while the test thread parks (or by `advance_clock`), and the
//! background tasks run on that one thread too: while the test thread worked (drawing, the
//! engine's events, the background work they start) the clock stood still and no heartbeat
//! went, and under load the engine's lease ran out (`heartbeat_expired`).
//!
//! [`Lease`] times the same foreground heartbeat with real time
//! (`hbs_station::fixtures::time_heartbeat`): a thread of this module wakes the station's
//! heartbeat task each `HEARTBEAT_INTERVAL_MS` of real time, and the task sends the heartbeat
//! on the foreground as the product does. A foreground that does not run sends none, as in the
//! product. The real-time half second is the product's one bound (the engine's lease); no test
//! waits on it for an outcome.

use crate::support::AppHarness;
use gpui::Subscription;
use hbs_station::{HEARTBEAT_INTERVAL_MS, SessionState, StationEvent};
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex, PoisonError, mpsc},
    task::{Context, Poll, Waker},
    thread,
    time::{Duration, Instant},
};

const INTERVAL: Duration = Duration::from_millis(HEARTBEAT_INTERVAL_MS);

/// The pulse of the test clock ([`super::AppHarness::pulse`]): well inside gpui's 15 s park limit.
pub const PULSE: Duration = Duration::from_secs(1);

/// While it is held, every session of the harness's station that becomes `Ready` sends its
/// foreground heartbeat each [`INTERVAL`] of real time.
pub struct Lease {
    _ready: Subscription,
}

impl Lease {
    /// The lease of the sessions `h`'s station opens from now on. Take it before the first
    /// session starts: a session that already started keeps the executor's timer, and this
    /// panics (package LOAD-8).
    pub fn keep(h: &AppHarness) -> Lease {
        let station = h.read(|a, _| {
            a.models()
                .station()
                .unwrap_or_else(|| panic!("station model is absent"))
                .clone()
        });
        let session = h.cx.read(|cx| station.read(cx).snapshot().session.clone());
        assert!(
            matches!(
                session,
                SessionState::Idle | SessionState::Ended(_) | SessionState::ControlEnded(_)
            ),
            "the lease is taken after a session started: {session:?}"
        );
        let clock = RealTime::start();
        let ready = h.cx.update(|cx| {
            cx.subscribe(&station, move |station, event: &StationEvent, cx| {
                if let StationEvent::SessionReady { .. } = event {
                    let clock = clock.clone();
                    // A session no longer Ready by now has no heartbeat to time: nothing changes.
                    station.update(cx, |s, cx| {
                        hbs_station::fixtures::time_heartbeat(s, move || clock.after(INTERVAL), cx)
                    });
                }
            })
        });
        Lease { _ready: ready }
    }
}

/// Real-time dues for futures polled by gpui's test executor: one thread waits until the
/// earliest due and wakes its future. The thread ends when the last handle is dropped.
#[derive(Clone)]
struct RealTime {
    requests: mpsc::Sender<(Instant, Arc<Due>)>,
}

impl RealTime {
    fn start() -> RealTime {
        let (requests, received) = mpsc::channel();
        thread::Builder::new()
            .name("hbstudio-test-lease".into())
            .spawn(move || wake_when_due(&received))
            .unwrap_or_else(|error| panic!("starting the lease's clock thread: {error}"));
        RealTime { requests }
    }

    /// A future that is ready once `wait` of real time has passed from now.
    fn after(&self, wait: Duration) -> Tick {
        let due = Arc::new(Due::default());
        if self
            .requests
            .send((Instant::now() + wait, due.clone()))
            .is_err()
        {
            panic!("the lease's clock thread is gone");
        }
        Tick(due)
    }
}

/// The clock thread: waits for the earliest due or for a new one, and wakes each due that
/// passed. Ends when every [`RealTime`] is dropped.
fn wake_when_due(received: &mpsc::Receiver<(Instant, Arc<Due>)>) {
    let mut waiting: Vec<(Instant, Arc<Due>)> = Vec::new();
    loop {
        let now = Instant::now();
        waiting.retain(|(at, due)| {
            let passed = *at <= now;
            if passed {
                due.pass();
            }
            !passed
        });
        let next = match waiting.iter().map(|(at, _)| *at).min() {
            Some(at) => received.recv_timeout(at - now),
            None => received
                .recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
        };
        match next {
            Ok(request) => waiting.push(request),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[derive(Default)]
struct Due {
    state: Mutex<(bool, Option<Waker>)>,
}

impl Due {
    fn pass(&self) {
        let waker = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.0 = true;
            state.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// Ready once its due passed.
struct Tick(Arc<Due>);

impl Future for Tick {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.0.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.0 {
            Poll::Ready(())
        } else {
            state.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// The lease's clock wakes a future whose due passed and leaves one whose due has not: a due of
/// now is ready once the clock thread woke it, while a due an hour away stays pending. Catches a
/// clock that wakes every due at once, and one that never wakes a due that passed. The bound of
/// the wait is a failure bound only.
#[test]
fn the_lease_clock_wakes_a_passed_due_and_keeps_a_later_one() {
    struct Unpark(thread::Thread);
    impl std::task::Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let clock = RealTime::start();
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut later = clock.after(Duration::from_secs(3600));
    let mut now = clock.after(Duration::ZERO);
    let limit = Instant::now() + Duration::from_secs(60);
    while Pin::new(&mut now).poll(&mut context).is_pending() {
        assert!(Instant::now() < limit, "a due that passed was not woken");
        thread::park_timeout(limit.saturating_duration_since(Instant::now()));
    }
    assert!(Pin::new(&mut later).poll(&mut context).is_pending());
}
