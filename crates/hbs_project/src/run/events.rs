//! Executor-neutral event consumption, independent of requests and UI updates.

use super::changes::{RunChanges, Signal};
use futures::{Future, Stream, future::poll_fn};
use hbs_rpc::{EndReason, Error, Event, mcp::McpEvent};
use std::{
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard},
    task::{Context, Poll, Waker},
};

/// Studio history limit, not the transport's receive queue capacity.
pub const EVENT_HISTORY_LIMIT: usize = 16;
const EVENTS_PER_POLL: usize = 64;

pub(super) type EventStream = Pin<Box<dyn Stream<Item = McpEvent> + Send>>;
pub(super) type EndMonitor = Arc<dyn Fn() -> Option<EndReason> + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisconnectReason {
    Transport(EndReason),
    /// A stream can finish after Fault without an Ended event (including
    /// QueueFull). Keep that fault instead of inventing a job outcome.
    StreamEnded {
        last_fault: Option<Error>,
    },
    DriverDropped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Dormant,
    Connected,
    Disconnected(DisconnectReason),
}

#[derive(Clone, Debug)]
pub struct ConnectionSnapshot {
    pub state: ConnectionState,
    /// The newest events in receive order. No UI callback runs on this path.
    pub events: Vec<Arc<McpEvent>>,
    /// Saturating count of earlier events removed from this model's history.
    /// Transport loss reports remain distinct McpEvent values.
    pub discarded_events: u64,
}

struct Shared {
    snapshot: ConnectionSnapshot,
    pending: Option<EventStream>,
    attached: bool,
    alive: bool,
    hubs: usize,
    driver_waker: Option<Waker>,
    detached_waker: Option<Waker>,
    monitor: Option<EndMonitor>,
    changes: Signal,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    match shared.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub(super) struct EventHub {
    shared: Arc<Mutex<Shared>>,
}

/// Keep this future running on the caller's background executor for the entire
/// model lifetime, including prepare, idle, requests, and close. It creates no
/// executor, thread, timer, or process and never waits for a UI consumer.
pub struct EventDriver {
    shared: Arc<Mutex<Shared>>,
    stream: Option<EventStream>,
    last_fault: Option<Error>,
    saw_end: bool,
}

pub(super) fn channel() -> (EventHub, EventDriver) {
    let shared = Arc::new(Mutex::new(Shared {
        snapshot: ConnectionSnapshot {
            state: ConnectionState::Dormant,
            events: Vec::new(),
            discarded_events: 0,
        },
        pending: None,
        attached: false,
        alive: true,
        hubs: 1,
        driver_waker: None,
        detached_waker: None,
        monitor: None,
        changes: Signal::default(),
    }));
    (
        EventHub {
            shared: Arc::clone(&shared),
        },
        EventDriver {
            shared,
            stream: None,
            last_fault: None,
            saw_end: false,
        },
    )
}

impl Clone for EventHub {
    fn clone(&self) -> Self {
        lock(&self.shared).hubs += 1;
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl Drop for EventHub {
    fn drop(&mut self) {
        let waker = {
            let mut shared = lock(&self.shared);
            shared.hubs -= 1;
            shared.driver_waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl EventHub {
    /// Attach only after the previous session's stream was fully drained. A
    /// rejected attachment does not replace or abandon the previous stream.
    pub(super) fn attach(&self, stream: EventStream) -> Result<(), ()> {
        let waker = {
            let mut shared = lock(&self.shared);
            if !shared.alive || shared.attached {
                return Err(());
            }
            shared.pending = Some(stream);
            shared.attached = true;
            shared.snapshot = ConnectionSnapshot {
                state: ConnectionState::Connected,
                events: Vec::new(),
                discarded_events: 0,
            };
            shared.driver_waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        self.notify();
        Ok(())
    }

    pub(super) fn snapshot(&self) -> ConnectionSnapshot {
        let (mut snapshot, monitor, alive) = {
            let shared = lock(&self.shared);
            (
                shared.snapshot.clone(),
                shared.monitor.clone(),
                shared.alive,
            )
        };
        if alive && let Some(reason) = monitor.and_then(|monitor| monitor()) {
            snapshot.state = ConnectionState::Disconnected(DisconnectReason::Transport(reason));
        }
        snapshot
    }

    pub(super) fn set_monitor(&self, monitor: Option<EndMonitor>) {
        lock(&self.shared).monitor = monitor;
    }

    pub(super) fn is_alive(&self) -> bool {
        lock(&self.shared).alive
    }

    pub(super) fn changes(&self) -> RunChanges {
        lock(&self.shared).changes.subscribe()
    }

    pub(super) fn notify(&self) {
        let changes = lock(&self.shared).changes.clone();
        changes.notify();
    }

    /// A close response and event-stream completion can become ready in either
    /// order. Await this before reconnecting; it is event-driven, not polling.
    pub(super) async fn wait_detached(&self) -> Result<(), ()> {
        poll_fn(|cx| {
            let mut shared = lock(&self.shared);
            if !shared.alive {
                Poll::Ready(Err(()))
            } else if !shared.attached {
                Poll::Ready(Ok(()))
            } else {
                shared.detached_waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}

impl EventDriver {
    fn record(&mut self, event: McpEvent) {
        let mut shared = lock(&self.shared);
        match &event {
            McpEvent::Transport(Event::Ended(reason)) => {
                shared.snapshot.state =
                    ConnectionState::Disconnected(DisconnectReason::Transport(reason.clone()));
                self.saw_end = true;
            }
            McpEvent::Transport(Event::Fault(error)) => {
                // Faults may be nonterminal. Only Ended/stream completion (or
                // the session's own end_reason) establishes disconnection.
                self.last_fault = Some(error.clone());
            }
            _ => {}
        }
        if shared.snapshot.events.len() == EVENT_HISTORY_LIMIT {
            shared.snapshot.events.remove(0);
            shared.snapshot.discarded_events = shared.snapshot.discarded_events.saturating_add(1);
        }
        shared.snapshot.events.push(Arc::new(event));
        let changes = shared.changes.clone();
        drop(shared);
        changes.notify();
    }

    fn finish_stream(&mut self) {
        self.stream = None;
        let waker = {
            let mut shared = lock(&self.shared);
            shared.attached = false;
            if !self.saw_end {
                shared.snapshot.state =
                    ConnectionState::Disconnected(DisconnectReason::StreamEnded {
                        last_fault: self.last_fault.take(),
                    });
            }
            shared.detached_waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        let changes = lock(&self.shared).changes.clone();
        changes.notify();
    }
}

impl Future for EventDriver {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        for _ in 0..EVENTS_PER_POLL {
            if self.stream.is_none() {
                let pending = {
                    let mut shared = lock(&self.shared);
                    shared.driver_waker = Some(cx.waker().clone());
                    if shared.pending.is_none() && shared.hubs == 0 {
                        shared.alive = false;
                        return Poll::Ready(());
                    }
                    shared.pending.take()
                };
                match pending {
                    Some(stream) => {
                        self.stream = Some(stream);
                        self.last_fault = None;
                        self.saw_end = false;
                    }
                    None => return Poll::Pending,
                }
            }
            let next = match self.stream.as_mut() {
                Some(stream) => stream.as_mut().poll_next(cx),
                None => return Poll::Pending,
            };
            match next {
                Poll::Ready(Some(event)) => self.record(event),
                Poll::Ready(None) => self.finish_stream(),
                Poll::Pending => return Poll::Pending,
            }
        }
        // Bound executor occupancy under a continuously ready stream. The
        // driver reschedules itself without waiting for a UI request or tick.
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

impl Drop for EventDriver {
    fn drop(&mut self) {
        let waker = {
            let mut shared = lock(&self.shared);
            shared.alive = false;
            shared.attached = false;
            shared.pending = None;
            shared.snapshot.state = ConnectionState::Disconnected(DisconnectReason::DriverDropped);
            shared.detached_waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        let changes = lock(&self.shared).changes.clone();
        changes.notify();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use futures::{channel::mpsc, executor::block_on, stream, task::noop_waker};
    use hbs_rpc::{ErrorKind, Message};

    fn poll(driver: &mut EventDriver) -> Poll<()> {
        let waker = noop_waker();
        Pin::new(driver).poll(&mut Context::from_waker(&waker))
    }

    fn fault(kind: ErrorKind) -> Error {
        Error {
            kind,
            operation: "fake event receiver".into(),
            detail: "fake event failure".into(),
            path: None,
            excerpt: b"fake original bytes".to_vec(),
        }
    }

    #[test]
    fn idle_driver_drains_without_response_or_ui_consumer_and_bounds_history() {
        // T053 decision 7 / acceptance 13: no response future, sleep, process,
        // real time, or UI read is involved in consuming the queued events.
        let (hub, mut driver) = channel();
        let (sender, receiver) = mpsc::unbounded();
        hub.attach(Box::pin(receiver)).unwrap();
        for index in 0..20 {
            let raw = format!(
                "{{\"jsonrpc\":\"2.0\",\"method\":\"fake.notice\",\"params\":{{\"index\":{index}}}}}"
            );
            sender
                .unbounded_send(McpEvent::Transport(Event::Message(
                    Message::parse(raw.as_bytes()).unwrap(),
                )))
                .unwrap();
        }
        assert!(poll(&mut driver).is_pending());
        let snapshot = hub.snapshot();
        assert_eq!(snapshot.state, ConnectionState::Connected);
        assert_eq!(snapshot.events.len(), EVENT_HISTORY_LIMIT);
        assert_eq!(snapshot.discarded_events, 4);
        let McpEvent::Transport(Event::Message(first)) = snapshot.events[0].as_ref() else {
            panic!("expected original notification");
        };
        assert!(first.raw().contains("\"index\":4"));
        let McpEvent::Transport(Event::Message(last)) = snapshot.events[15].as_ref() else {
            panic!("expected newest notification");
        };
        assert!(last.raw().contains("\"index\":19"));
        drop(sender);
        assert!(poll(&mut driver).is_pending());
        assert!(matches!(
            hub.snapshot().state,
            ConnectionState::Disconnected(DisconnectReason::StreamEnded { last_fault: None })
        ));
        assert_eq!(block_on(hub.wait_detached()), Ok(()));
        drop(hub);
        assert!(poll(&mut driver).is_ready());
    }

    #[test]
    fn queue_full_fault_and_bare_stream_end_keep_original_reason() {
        // T053 decision 7 / HC-108: QueueFull need not emit Ended, and neither
        // kind of connection termination is evidence of job cancellation.
        let error = fault(ErrorKind::QueueFull);
        let (hub, mut driver) = channel();
        hub.attach(Box::pin(stream::iter([McpEvent::Transport(Event::Fault(
            error.clone(),
        ))])))
        .unwrap();
        assert!(poll(&mut driver).is_pending());
        assert_eq!(
            hub.snapshot().state,
            ConnectionState::Disconnected(DisconnectReason::StreamEnded {
                last_fault: Some(error),
            })
        );
        hub.attach(Box::pin(stream::empty())).unwrap();
        assert!(poll(&mut driver).is_pending());
        assert_eq!(
            hub.snapshot().state,
            ConnectionState::Disconnected(DisconnectReason::StreamEnded { last_fault: None })
        );
    }

    #[test]
    fn nonterminal_fault_is_not_disconnection_and_ended_survives_history_eviction() {
        // Nonterminal InvalidJson faults are visible without manufacturing a
        // connection end. HC-108 / T053 acceptance 12 retains every real end.
        let (hub, mut driver) = channel();
        let (sender, receiver) = mpsc::unbounded();
        hub.attach(Box::pin(receiver)).unwrap();
        sender
            .unbounded_send(McpEvent::Transport(Event::Fault(fault(
                ErrorKind::InvalidJson,
            ))))
            .unwrap();
        assert!(poll(&mut driver).is_pending());
        assert_eq!(hub.snapshot().state, ConnectionState::Connected);
        let reason = EndReason::Fault(fault(ErrorKind::Read));
        sender
            .unbounded_send(McpEvent::Transport(Event::Ended(reason.clone())))
            .unwrap();
        for _ in 0..EVENT_HISTORY_LIMIT {
            sender
                .unbounded_send(McpEvent::Transport(Event::Stderr(b"fake stderr".to_vec())))
                .unwrap();
        }
        drop(sender);
        assert!(poll(&mut driver).is_pending());
        assert_eq!(
            hub.snapshot().state,
            ConnectionState::Disconnected(DisconnectReason::Transport(reason))
        );
        assert_eq!(hub.snapshot().discarded_events, 2);
    }

    #[test]
    fn single_attachment_driver_drop_and_sender_lifetime_are_explicit() {
        // T053 decision 5: a new connection must not replace a live stream.
        let (hub, mut driver) = channel();
        let clone = hub.clone();
        hub.attach(Box::pin(stream::pending())).unwrap();
        assert!(hub.attach(Box::pin(stream::empty())).is_err());
        assert!(poll(&mut driver).is_pending());
        drop(hub);
        assert!(clone.is_alive());
        drop(driver);
        assert!(!clone.is_alive());
        assert_eq!(
            clone.snapshot().state,
            ConnectionState::Disconnected(DisconnectReason::DriverDropped)
        );
        assert_eq!(block_on(clone.wait_detached()), Err(()));
        assert!(clone.attach(Box::pin(stream::empty())).is_err());
    }

    #[test]
    fn idle_end_is_visible_before_event_stream_or_process_finishes() {
        // AC 12 / HC-108: stdout EOF or IO failure can end requests while an
        // uncooperative child keeps its stderr and event stream open.
        for reason in [
            EndReason::StdoutClosed,
            EndReason::OwnerDropped,
            EndReason::Fault(fault(ErrorKind::Read)),
            EndReason::Fault(fault(ErrorKind::Write)),
            EndReason::Fault(fault(ErrorKind::QueueFull)),
        ] {
            let (hub, mut driver) = channel();
            let end = Arc::new(Mutex::new(None));
            let observed = Arc::clone(&end);
            hub.set_monitor(Some(Arc::new(move || observed.lock().unwrap().clone())));
            hub.attach(Box::pin(stream::pending())).unwrap();
            assert!(poll(&mut driver).is_pending());
            assert_eq!(hub.snapshot().state, ConnectionState::Connected);
            *end.lock().unwrap() = Some(reason.clone());
            assert_eq!(
                hub.snapshot().state,
                ConnectionState::Disconnected(DisconnectReason::Transport(reason))
            );
            assert!(hub.snapshot().events.is_empty());
        }
    }
}
