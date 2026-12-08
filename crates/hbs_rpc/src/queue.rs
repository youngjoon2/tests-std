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

// ST-3, contract 20 (receive classes of a device connection). A Lossy message
// or a fault for a line that is not a protocol message is queued only while at
// least this many of the EVENT_CAPACITY slots are free; otherwise it is
// dropped and counted. Half the queue: a flood of lossy items alone (log
// notifications, malformed lines) never holds more than about half the slots,
// so the Normal events, whose overflow ends the connection, keep at least half
// the room they have on a contract-10 connection. A code constant, no setting.
const LOSSY_HEADROOM: usize = crate::EVENT_CAPACITY / 2;
// Contract 20: one reserved slot beyond EVENT_CAPACITY that only an Urgent
// message may take, so one urgent message still enters a full queue.
const URGENT_RESERVE: usize = 1;

/// How one event enters the receive queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intake {
    /// Contract-10 rule: refused when EVENT_CAPACITY items are queued.
    Normal,
    /// May also take the reserved slot beyond EVENT_CAPACITY.
    Urgent,
    /// A Lossy message: dropped and counted when the headroom is not free.
    LossyMessage,
    /// A fault for a line that is not a protocol message: as `LossyMessage`.
    LossyFault,
    /// Queued outside the slots while fewer than this many such messages are; else `Normal`.
    Budgeted(usize),
}

struct Item {
    // Fixed-size metadata, not another queued event or retained payload.
    before: StderrLoss,
    dropped: DropCount,
    event: Event,
    // Outside the slots the rules below count.
    budgeted: bool,
}
struct State {
    reserve: usize,
    items: VecDeque<Item>,
    // How many of `items` are budgeted.
    budgeted: usize,
    pending_loss: StderrLoss,
    total_loss: StderrLoss,
    // Contract 20 intake: items a device connection dropped since the last
    // reported `Dropped`, and in total. Nothing is dropped on a contract-10
    // connection, so there both stay zero.
    pending_dropped: DropCount,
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
    fn drop_item(&mut self, fault: bool) {
        self.total_dropped.count(fault);
        if self.receiver && !self.terminal_delivered {
            self.pending_dropped.count(fault);
        }
    }
    fn push(&mut self, event: Event) {
        self.push_as(event, false);
    }
    fn push_as(&mut self, event: Event, budgeted: bool) {
        self.budgeted += usize::from(budgeted);
        self.items.push_back(Item {
            before: std::mem::take(&mut self.pending_loss),
            dropped: std::mem::take(&mut self.pending_dropped),
            event,
            budgeted,
        });
    }
    /// The slots taken.
    fn queued(&self) -> usize {
        self.items.len().saturating_sub(self.budgeted)
    }
}
pub(crate) struct Sender(Arc<Mutex<State>>);
pub(crate) struct Receiver(Arc<Mutex<State>>);
impl Clone for Sender {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub(crate) fn channel(reserve: usize) -> (Sender, Receiver) {
    let state = Arc::new(Mutex::new(State {
        reserve,
        items: VecDeque::new(),
        budgeted: 0,
        pending_loss: StderrLoss::default(),
        total_loss: StderrLoss::default(),
        pending_dropped: DropCount::default(),
        total_dropped: DropCount::default(),
        terminal: None,
        closed: false,
        terminal_delivered: false,
        receiver: true,
        waker: None,
    }));
    (Sender(state.clone()), Receiver(state))
}
/// Wake the receiver after the state lock is released.
fn wake(mut state: MutexGuard<'_, State>) {
    let waker = state.waker.take();
    drop(state);
    if let Some(waker) = waker {
        waker.wake();
    }
}
impl Sender {
    /// Queue `value` by the rule of `intake`. A Normal or an Urgent event
    /// without a slot or a receiver comes back: the caller then ends the
    /// connection. A lossy item without headroom is dropped and counted, and
    /// that is not a failure.
    pub(crate) fn send(&self, value: Event, intake: Intake) -> Result<(), Event> {
        let mut state = lock(&self.0);
        let open = !state.closed && state.receiver;
        let queued = state.queued();
        match intake {
            Intake::Budgeted(places) if open && state.budgeted < places => {
                state.push_as(value, true);
            }
            Intake::Normal | Intake::Urgent | Intake::Budgeted(_) => {
                let room = match intake {
                    Intake::Urgent => crate::EVENT_CAPACITY + URGENT_RESERVE,
                    _ => crate::EVENT_CAPACITY,
                };
                if !open || queued >= room {
                    return Err(value);
                }
                state.push(value);
            }
            Intake::LossyMessage | Intake::LossyFault => {
                let free = crate::EVENT_CAPACITY.saturating_sub(queued);
                if open && free >= LOSSY_HEADROOM && free > state.reserve {
                    state.push(value);
                } else {
                    state.drop_item(intake == Intake::LossyFault);
                }
            }
        }
        wake(state);
        Ok(())
    }
    pub(crate) fn stderr(&self, bytes: &[u8]) {
        let mut state = lock(&self.0);
        // Leave one slot for a following Message/Fault even when stderr is
        // unread. Strict events still have the original EVENT_CAPACITY limit.
        if state.closed
            || !state.receiver
            || state.queued() >= crate::EVENT_CAPACITY - state.reserve.max(1)
        {
            state.discard(bytes.len());
        } else {
            state.push(Event::Stderr(bytes.to_vec()));
        }
        wake(state);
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
        wake(state);
    }
}
impl Stream for Receiver {
    type Item = Event;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Event>> {
        let mut state = lock(&self.0);
        // Each drop report precedes the event it was frozen ahead of and uses
        // no queue slot. The order of the two kinds of report is not contracted.
        if let Some(front) = state.items.front_mut() {
            if front.before.bytes != 0 {
                return Poll::Ready(Some(Event::StderrDropped(std::mem::take(
                    &mut front.before,
                ))));
            }
            if !front.dropped.is_empty() {
                return Poll::Ready(Some(Event::Dropped(std::mem::take(&mut front.dropped))));
            }
        }
        if let Some(value) = state.items.pop_front() {
            state.budgeted -= usize::from(value.budgeted);
            return Poll::Ready(Some(value.event));
        }
        if state.pending_loss.bytes != 0 {
            return Poll::Ready(Some(Event::StderrDropped(std::mem::take(
                &mut state.pending_loss,
            ))));
        }
        if !state.pending_dropped.is_empty() {
            return Poll::Ready(Some(Event::Dropped(std::mem::take(
                &mut state.pending_dropped,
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
        state.budgeted = 0;
        while let Some(item) = state.items.pop_front() {
            if let Event::Stderr(bytes) = item.event {
                state.discard(bytes.len());
            }
        }
        state.pending_loss = StderrLoss::default();
        // Items still queued here are discarded with the stream by the caller,
        // not dropped by the intake, so they are not counted. Later drops are
        // counted in the total only.
        state.pending_dropped = DropCount::default();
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
    fn assert_pending(receiver: &mut Receiver) {
        let waker = noop_waker();
        assert!(
            Pin::new(receiver)
                .poll_next(&mut Context::from_waker(&waker))
                .is_pending()
        );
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
    /// Whether the queue took the event (or dropped a lossy one) or refused it.
    fn put(send: &Sender, event: Event, intake: Intake) -> bool {
        send.send(event, intake).is_ok()
    }
    /// An event that says which item it is, so the delivery order is checked.
    fn tagged(tag: usize) -> Event {
        Event::Stderr(tag.to_le_bytes().to_vec())
    }
    fn tag(receiver: &mut Receiver) -> usize {
        match next(receiver) {
            Event::Stderr(bytes) => usize::from_le_bytes(bytes.try_into().unwrap()),
            event => panic!("expected a tagged item: {event:?}"),
        }
    }
    fn dropped(receiver: &mut Receiver, messages: u64, faults: u64) {
        let Event::Dropped(actual) = next(receiver) else {
            panic!("expected Dropped before the following event")
        };
        assert_eq!(
            actual,
            DropCount {
                messages,
                faults,
                overflowed: false
            }
        );
    }

    #[test]
    fn loss_precedes_later_stderr_without_using_strict_event_slots() {
        let (send, mut receive) = channel(0);
        for i in 0..EVENT_CAPACITY - 1 {
            send.stderr(&[i as u8]);
        }
        send.stderr(b"lost");
        // A diagnostic burst cannot consume the last strict-event slot.
        assert!(put(&send, fault(), Intake::Normal));
        assert!(!put(&send, fault(), Intake::Normal));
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
            let (send, mut receive) = channel(0);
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
        let (send, receive) = channel(0);
        for _ in 0..EVENT_CAPACITY - 1 {
            send.stderr(b"kept");
        }
        send.stderr(b"lost");
        assert!(put(&send, fault(), Intake::Normal)); // Moves the loss into item metadata.
        drop(receive);
        send.stderr(b"late");
        assert_eq!(send.stderr_loss().bytes, (4 * (EVENT_CAPACITY + 1)) as u64);
        let state = lock(&send.0);
        assert!(state.items.is_empty());
        assert_eq!(state.pending_loss, StderrLoss::default());
    }

    #[test]
    fn dropped_payload_storage_is_constant_for_a_sustained_burst() {
        let (send, mut receive) = channel(0);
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
        let (send, mut receive) = channel(0);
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

    #[test]
    fn every_reserve_preserves_normal_slots_under_all_lossy_kinds_and_stderr() {
        for reserve in 0..crate::EVENT_CAPACITY {
            let (send, mut receive) = channel(reserve);
            // Stderr fills exactly the permitted nonreserved slots first.
            for _ in 0..32 {
                send.stderr(b"x");
            }
            for _ in 0..32 {
                assert!(put(&send, fault(), Intake::LossyMessage));
                assert!(put(&send, fault(), Intake::LossyFault));
            }
            let normal = reserve.max(1);
            for i in 0..normal {
                assert!(put(&send, tagged(i), Intake::Normal));
            }
            assert!(!put(&send, tagged(99), Intake::Normal));
            assert!(put(&send, tagged(100), Intake::Urgent));
            assert!(!put(&send, tagged(101), Intake::Urgent));
            let stderr = crate::EVENT_CAPACITY - normal;
            for _ in 0..stderr {
                assert!(matches!(next(&mut receive), Event::Stderr(bytes) if bytes == b"x"));
            }
            loss(&mut receive, (32 - stderr) as u64, false);
            dropped(&mut receive, 32, 32);
            for i in 0..normal {
                assert_eq!(tag(&mut receive), i);
            }
            assert_eq!(tag(&mut receive), 100);
            assert_pending(&mut receive);
        }
    }

    #[test]
    fn one_urgent_event_takes_the_reserved_slot_of_a_full_queue_in_arrival_order() {
        // Contract 20: Normal keeps the contract-10 limit; Urgent may use one
        // more slot; with that slot taken too, Urgent overflows like Normal.
        let (send, mut receive) = channel(0);
        for i in 0..EVENT_CAPACITY {
            assert!(put(&send, tagged(i), Intake::Normal));
        }
        assert!(!put(&send, tagged(99), Intake::Normal));
        assert!(put(&send, tagged(EVENT_CAPACITY), Intake::Urgent));
        assert!(!put(&send, tagged(99), Intake::Urgent));
        assert!(!put(&send, tagged(99), Intake::Normal));
        // Arrival order is kept: the urgent event is not moved ahead.
        for i in 0..=EVENT_CAPACITY {
            assert_eq!(tag(&mut receive), i);
        }
        assert_pending(&mut receive);
        // The reserve is beyond the capacity, not a slot kept free inside it:
        // below capacity an urgent event takes an ordinary slot.
        for i in 0..EVENT_CAPACITY - 1 {
            assert!(put(&send, tagged(i), Intake::Normal));
        }
        assert!(put(&send, tagged(15), Intake::Urgent));
        assert!(put(&send, tagged(16), Intake::Urgent));
        assert!(!put(&send, tagged(99), Intake::Urgent));
        assert_eq!(send.dropped(), DropCount::default());
    }

    #[test]
    fn lossy_items_need_the_headroom_and_drops_are_reported_before_the_next_event() {
        let (send, mut receive) = channel(0);
        // An empty queue takes lossy items while LOSSY_HEADROOM slots are free.
        let accepted = EVENT_CAPACITY - LOSSY_HEADROOM + 1;
        for i in 0..accepted {
            assert!(put(&send, tagged(i), Intake::LossyMessage));
        }
        // Without the headroom they are dropped and counted, never refused:
        // the connection does not end.
        assert!(put(&send, tagged(99), Intake::LossyMessage));
        assert!(put(&send, tagged(99), Intake::LossyFault));
        assert!(put(&send, tagged(99), Intake::LossyFault));
        // Normal and Urgent events still find their slots.
        assert!(put(&send, tagged(100), Intake::Normal));
        assert!(put(&send, tagged(101), Intake::LossyMessage));
        assert!(put(&send, tagged(102), Intake::Urgent));
        assert_eq!(
            send.dropped(),
            DropCount {
                messages: 2,
                faults: 2,
                overflowed: false
            }
        );
        for i in 0..accepted {
            assert_eq!(tag(&mut receive), i);
        }
        // Each count is the delta since the previous Dropped, ahead of the
        // next delivered event, and takes no slot.
        dropped(&mut receive, 1, 2);
        assert_eq!(tag(&mut receive), 100);
        dropped(&mut receive, 1, 0);
        assert_eq!(tag(&mut receive), 102);
        assert_pending(&mut receive);
        // With the queue drained, lossy items are accepted again.
        assert!(put(&send, tagged(103), Intake::LossyFault));
        assert_eq!(tag(&mut receive), 103);
        // Drops left at the end are reported before the terminal event.
        for i in 0..EVENT_CAPACITY {
            assert!(put(&send, tagged(i), Intake::Normal));
        }
        assert!(put(&send, tagged(99), Intake::LossyFault));
        send.finish(Event::Ended(EndReason::StdoutClosed));
        for i in 0..EVENT_CAPACITY {
            assert_eq!(tag(&mut receive), i);
        }
        dropped(&mut receive, 0, 1);
        assert!(matches!(
            next(&mut receive),
            Event::Ended(EndReason::StdoutClosed)
        ));
        assert_done(&mut receive);
        assert_eq!(
            send.dropped(),
            DropCount {
                messages: 2,
                faults: 3,
                overflowed: false
            }
        );
    }

    #[test]
    fn drops_after_the_stream_ends_are_counted_in_the_total_only() {
        let (send, receive) = channel(0);
        assert!(put(&send, tagged(1), Intake::LossyMessage));
        drop(receive);
        // No receiver: lossy items are dropped and counted, strict ones
        // refused (the caller ends the connection, as on contract 10).
        assert!(put(&send, tagged(2), Intake::LossyMessage));
        assert!(put(&send, tagged(3), Intake::LossyFault));
        assert!(!put(&send, tagged(4), Intake::Normal));
        assert!(!put(&send, tagged(5), Intake::Urgent));
        assert_eq!(
            send.dropped(),
            DropCount {
                messages: 1,
                faults: 1,
                overflowed: false
            }
        );
        let state = lock(&send.0);
        assert!(state.items.is_empty());
        assert_eq!(state.pending_dropped, DropCount::default());
    }

    #[test]
    fn drop_counts_saturate_at_the_maximum_and_overflow_stays_set() {
        let (send, mut receive) = channel(0);
        for i in 0..EVENT_CAPACITY {
            assert!(put(&send, tagged(i), Intake::Normal));
        }
        {
            let mut state = lock(&send.0);
            state.total_dropped.messages = u64::MAX - 1;
            state.pending_dropped.messages = u64::MAX - 1;
        }
        assert!(put(&send, tagged(99), Intake::LossyMessage));
        assert_eq!(
            send.dropped(),
            DropCount {
                messages: u64::MAX,
                faults: 0,
                overflowed: false
            }
        );
        assert!(put(&send, tagged(99), Intake::LossyMessage));
        assert!(put(&send, tagged(99), Intake::LossyFault));
        let expected = DropCount {
            messages: u64::MAX,
            faults: 1,
            overflowed: true,
        };
        assert_eq!(send.dropped(), expected);
        for i in 0..EVENT_CAPACITY {
            assert_eq!(tag(&mut receive), i);
        }
        let Event::Dropped(delta) = next(&mut receive) else {
            panic!("expected the saturated delta")
        };
        assert_eq!(delta, expected);
        // A later delta is exact again; the total keeps its overflow mark.
        for i in 0..EVENT_CAPACITY {
            assert!(put(&send, tagged(i), Intake::Normal));
        }
        assert!(put(&send, tagged(99), Intake::LossyMessage));
        for i in 0..EVENT_CAPACITY {
            assert_eq!(tag(&mut receive), i);
        }
        send.finish(Event::Ended(EndReason::StdoutClosed));
        dropped(&mut receive, 1, 0);
        assert!(send.dropped().overflowed);
    }
}
