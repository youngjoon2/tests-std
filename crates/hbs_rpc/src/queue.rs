use crate::{DropCount, Event, StderrLoss};
use futures::Stream;
use std::{
    collections::VecDeque,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard},
    task::{Context, Poll, Waker},
};

// Poison means an internal panic, not malformed external data. Preserve the
// state so cleanup still wakes pending consumers during unwinding.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(state) => state,
        Err(poison) => poison.into_inner(),
    }
}
struct Item {
    // Fixed-size metadata, not another queued event or retained payload.
    before: StderrLoss,
    event: Event,
}
struct State {
    items: VecDeque<Item>,
    pending_loss: StderrLoss,
    total_loss: StderrLoss,
    // Contract 20 intake: items a device connection dropped. Nothing drops on
    // a contract-10 connection, so there it stays zero.
    total_dropped: DropCount,
    terminal: Option<Event>,
    closed: bool,
    terminal_delivered: bool,
    receiver: bool,
    waker: Option<Waker>,
}
impl State {
    fn discard(&mut self, bytes: usize) {
        self.total_loss.add(bytes as u64);
        if self.receiver && !self.terminal_delivered {
            self.pending_loss.add(bytes as u64);
        }
    }
    fn push(&mut self, event: Event) {
        self.items.push_back(Item {
            before: std::mem::take(&mut self.pending_loss),
            event,
        });
    }
}
pub(crate) struct Sender(Arc<Mutex<State>>);
pub(crate) struct Receiver(Arc<Mutex<State>>);
impl Clone for Sender {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub(crate) fn channel() -> (Sender, Receiver) {
    let state = Arc::new(Mutex::new(State {
        items: VecDeque::new(),
        pending_loss: StderrLoss::default(),
        total_loss: StderrLoss::default(),
        total_dropped: DropCount::default(),
        terminal: None,
        closed: false,
        terminal_delivered: false,
        receiver: true,
        waker: None,
    }));
    (Sender(state.clone()), Receiver(state))
}
impl Sender {
    pub(crate) fn send(&self, value: Event) -> bool {
        let mut state = lock(&self.0);
        if state.closed || !state.receiver || state.items.len() >= crate::EVENT_CAPACITY {
            return false;
        }
        state.push(value);
        let wake = state.waker.take();
        drop(state);
        if let Some(wake) = wake {
            wake.wake();
        }
        true
    }
    pub(crate) fn stderr(&self, bytes: &[u8]) {
        let mut state = lock(&self.0);
        // Leave one slot for a following Message/Fault even when stderr is
        // unread. Strict events still have the original EVENT_CAPACITY limit.
        if state.closed || !state.receiver || state.items.len() >= crate::EVENT_CAPACITY - 1 {
            state.discard(bytes.len());
        } else {
            state.push(Event::Stderr(bytes.to_vec()));
        }
        let wake = state.waker.take();
        drop(state);
        if let Some(wake) = wake {
            wake.wake();
        }
    }
    pub(crate) fn stderr_loss(&self) -> StderrLoss {
        lock(&self.0).total_loss
    }
    pub(crate) fn dropped(&self) -> DropCount {
        lock(&self.0).total_dropped
    }
    pub(crate) fn finish(&self, terminal: Event) {
        let mut state = lock(&self.0);
        if state.closed {
            return;
        }
        state.closed = true;
        state.terminal = Some(terminal);
        let wake = state.waker.take();
        drop(state);
        if let Some(wake) = wake {
            wake.wake();
        }
    }
}
impl Stream for Receiver {
    type Item = Event;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Event>> {
        let mut state = lock(&self.0);
        if let Some(front) = state.items.front_mut()
            && front.before.bytes != 0
        {
            return Poll::Ready(Some(Event::StderrDropped(std::mem::take(
                &mut front.before,
            ))));
        }
        if let Some(value) = state.items.pop_front() {
            return Poll::Ready(Some(value.event));
        }
        if state.pending_loss.bytes != 0 {
            return Poll::Ready(Some(Event::StderrDropped(std::mem::take(
                &mut state.pending_loss,
            ))));
        }
        if let Some(value) = state.terminal.take() {
            // This lock is the reporting boundary: later drain losses remain
            // in the cumulative snapshot, but cannot reopen the stream.
            state.terminal_delivered = true;
            return Poll::Ready(Some(value));
        }
        if state.closed {
            return Poll::Ready(None);
        }
        state.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}
impl Drop for Receiver {
    fn drop(&mut self) {
        let mut state = lock(&self.0);
        state.receiver = false;
        while let Some(item) = state.items.pop_front() {
            if let Event::Stderr(bytes) = item.event {
                state.discard(bytes.len());
            }
        }
        state.pending_loss = StderrLoss::default();
        state.terminal = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EVENT_CAPACITY, EndReason, Error, ErrorKind};
    use futures::task::noop_waker;

    fn next(receiver: &mut Receiver) -> Event {
        let waker = noop_waker();
        match Pin::new(receiver).poll_next(&mut Context::from_waker(&waker)) {
            Poll::Ready(Some(event)) => event,
            other => panic!("expected a ready event: {other:?}"),
        }
    }
    fn assert_done(receiver: &mut Receiver) {
        let waker = noop_waker();
        assert!(matches!(
            Pin::new(receiver).poll_next(&mut Context::from_waker(&waker)),
            Poll::Ready(None)
        ));
    }
    fn fault() -> Event {
        Event::Fault(Error::new(ErrorKind::InvalidJson, "test", "fixture"))
    }
    fn loss(receiver: &mut Receiver, bytes: u64, overflowed: bool) {
        let Event::StderrDropped(actual) = next(receiver) else {
            panic!("expected loss before the following payload/terminal")
        };
        assert_eq!(actual, StderrLoss { bytes, overflowed });
    }

    #[test]
    fn loss_precedes_later_stderr_without_using_strict_event_slots() {
        let (send, mut receive) = channel();
        for i in 0..EVENT_CAPACITY - 1 {
            send.stderr(&[i as u8]);
        }
        send.stderr(b"lost");
        // A diagnostic burst cannot consume the last strict-event slot.
        assert!(send.send(fault()));
        assert!(!send.send(fault()));
        send.stderr(b"also lost");
        for i in 0..EVENT_CAPACITY - 1 {
            assert!(matches!(next(&mut receive), Event::Stderr(bytes) if bytes == [i as u8]));
        }
        // Freeze the second gap ahead of a new raw chunk. The first gap must
        // remain ahead of the earlier strict event, never be merged across it.
        send.stderr(b"later\x00\xff");
        loss(&mut receive, 4, false);
        assert!(matches!(next(&mut receive), Event::Fault(_)));
        loss(&mut receive, 9, false);
        assert!(matches!(next(&mut receive), Event::Stderr(bytes) if bytes == b"later\x00\xff"));
        assert_eq!(send.stderr_loss().bytes, 13);
    }

    #[test]
    fn all_loss_precedes_each_terminal_and_late_drain_never_reopens_stream() {
        for terminal in [
            Event::Ended(EndReason::StdoutClosed),
            Event::Fault(Error::new(ErrorKind::QueueFull, "test", "full")),
        ] {
            let (send, mut receive) = channel();
            for _ in 0..EVENT_CAPACITY - 1 {
                send.stderr(b"kept");
            }
            send.stderr(b"lost");
            send.finish(terminal.clone());
            send.stderr(b"before terminal");
            for _ in 0..EVENT_CAPACITY - 1 {
                assert!(matches!(next(&mut receive), Event::Stderr(bytes) if bytes == b"kept"));
            }
            loss(&mut receive, 19, false);
            assert!(matches!(
                next(&mut receive),
                Event::Ended(_) | Event::Fault(_)
            ));
            assert_done(&mut receive);
            send.stderr(b"after terminal");
            send.finish(Event::Ended(EndReason::OwnerDropped));
            assert_done(&mut receive);
            assert_eq!(send.stderr_loss().bytes, 33);
        }
    }

    #[test]
    fn receiver_drop_counts_unconsumed_payload_once_and_keeps_no_data() {
        let (send, receive) = channel();
        for _ in 0..EVENT_CAPACITY - 1 {
            send.stderr(b"kept");
        }
        send.stderr(b"lost");
        assert!(send.send(fault())); // Moves the loss into item metadata.
        drop(receive);
        send.stderr(b"late");
        assert_eq!(send.stderr_loss().bytes, (4 * (EVENT_CAPACITY + 1)) as u64);
        let state = lock(&send.0);
        assert!(state.items.is_empty());
        assert_eq!(state.pending_loss, StderrLoss::default());
    }

    #[test]
    fn dropped_payload_storage_is_constant_for_a_sustained_burst() {
        let (send, mut receive) = channel();
        let chunk = [0xff; 4096];
        for _ in 0..EVENT_CAPACITY - 1 {
            send.stderr(&chunk);
        }
        for _ in 0..10_000 {
            send.stderr(&chunk);
        }
        {
            let state = lock(&send.0);
            assert_eq!(state.items.len(), EVENT_CAPACITY - 1);
            assert_eq!(state.pending_loss.bytes, 10_000 * 4096);
            assert!(state.items.iter().all(|item| matches!(
                &item.event, Event::Stderr(bytes) if bytes.as_slice() == chunk
            )));
        }
        for _ in 0..EVENT_CAPACITY - 1 {
            assert!(matches!(next(&mut receive), Event::Stderr(_)));
        }
        loss(&mut receive, 10_000 * 4096, false);
    }

    #[test]
    fn counter_overflow_is_explicit_and_delta_can_be_exact_again() {
        let (send, mut receive) = channel();
        for _ in 0..EVENT_CAPACITY - 1 {
            send.stderr(b"x");
        }
        // Exercise the integer boundary without allocating/writing exabytes.
        {
            let mut state = lock(&send.0);
            state.total_loss.add(u64::MAX - 2);
            state.pending_loss.add(u64::MAX - 2);
        }
        send.stderr(b"xx");
        assert_eq!(
            send.stderr_loss(),
            StderrLoss {
                bytes: u64::MAX,
                overflowed: false
            }
        );
        send.stderr(b"x");
        for _ in 0..EVENT_CAPACITY - 1 {
            assert!(matches!(next(&mut receive), Event::Stderr(_)));
        }
        loss(&mut receive, u64::MAX, true);
        send.finish(Event::Ended(EndReason::StdoutClosed));
        send.stderr(b"xx");
        loss(&mut receive, 2, false);
        assert_eq!(
            send.stderr_loss(),
            StderrLoss {
                bytes: u64::MAX,
                overflowed: true
            }
        );
        assert!(matches!(next(&mut receive), Event::Ended(_)));
    }
}
