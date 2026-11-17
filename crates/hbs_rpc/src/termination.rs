use crate::{EndReason, queue::lock};
use futures::{Future, task::AtomicWaker};
use std::{
    pin::Pin,
    sync::{Arc, Mutex, Weak},
    task::{Context, Poll},
};

#[derive(Default)]
struct State {
    reason: Option<EndReason>,
    waiters: Vec<Weak<AtomicWaker>>,
}

/// The first transport end reason, independent of events and process reaping.
/// Each clone can await the same reason. Holding this future does not retain
/// the connection, its IO workers, or its process owner.
pub struct TerminationSignal {
    state: Arc<Mutex<State>>,
    waiter: Option<Arc<AtomicWaker>>,
}

impl Clone for TerminationSignal {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            waiter: None,
        }
    }
}

impl Future for TerminationSignal {
    type Output = EndReason;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let mut state = lock(&this.state);
        if let Some(reason) = &state.reason {
            return Poll::Ready(reason.clone());
        }
        let waiter = this.waiter.get_or_insert_with(|| {
            let waiter = Arc::new(AtomicWaker::new());
            state.waiters.push(Arc::downgrade(&waiter));
            waiter
        });
        // Registration and the reason check share the publication lock. The
        // publisher wakes outside it, so synchronous/reentrant wake is safe.
        waiter.register(cx.waker());
        Poll::Pending
    }
}

impl Drop for TerminationSignal {
    fn drop(&mut self) {
        if let Some(waiter) = &self.waiter {
            lock(&self.state)
                .waiters
                .retain(|entry| !entry.ptr_eq(&Arc::downgrade(waiter)));
        }
    }
}

pub(crate) struct TerminationNotice(Arc<Mutex<State>>);

impl TerminationNotice {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Mutex::new(State::default())))
    }

    pub(crate) fn signal(&self) -> TerminationSignal {
        TerminationSignal {
            state: self.0.clone(),
            waiter: None,
        }
    }

    pub(crate) fn publish(&self, reason: EndReason) {
        let mut state = lock(&self.0);
        if state.reason.is_some() {
            return;
        }
        state.reason = Some(reason);
        let waiters = std::mem::take(&mut state.waiters);
        drop(state);
        for waiter in waiters {
            if let Some(waiter) = waiter.upgrade() {
                waiter.wake();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::{FutureExt, task::ArcWake};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct WakeCount(AtomicUsize);

    impl ArcWake for WakeCount {
        fn wake_by_ref(arc_self: &Arc<Self>) {
            arc_self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn register(signal: &mut TerminationSignal, count: &Arc<WakeCount>) {
        let waker = futures::task::waker_ref(count);
        assert!(
            Pin::new(signal)
                .poll(&mut Context::from_waker(&waker))
                .is_pending()
        );
    }

    #[test]
    fn independent_waiters_late_waiters_and_dropped_waiters_keep_the_first_reason() {
        let notice = TerminationNotice::new();
        let mut first = notice.signal();
        let mut second = first.clone();
        let mut discarded = first.clone();
        let first_wakes = Arc::new(WakeCount::default());
        let second_wakes = Arc::new(WakeCount::default());
        let discarded_wakes = Arc::new(WakeCount::default());
        register(&mut first, &first_wakes);
        register(&mut second, &second_wakes);
        register(&mut discarded, &discarded_wakes);
        // T063 decision 4: dropping one observer cannot cancel another, and
        // does not retain its waker until termination.
        drop(discarded);
        assert_eq!(lock(&notice.0).waiters.len(), 2);
        assert_eq!(Arc::strong_count(&discarded_wakes), 1);
        notice.publish(EndReason::StdoutClosed);
        notice.publish(EndReason::OwnerDropped);
        assert_eq!(first_wakes.0.load(Ordering::SeqCst), 1);
        assert_eq!(second_wakes.0.load(Ordering::SeqCst), 1);
        assert_eq!(discarded_wakes.0.load(Ordering::SeqCst), 0);
        for signal in [first, second, notice.signal()] {
            assert_eq!(signal.now_or_never(), Some(EndReason::StdoutClosed));
        }
    }

    #[test]
    fn repoll_replaces_the_observers_waker_without_adding_registrations() {
        let notice = TerminationNotice::new();
        let mut signal = notice.signal();
        let old = Arc::new(WakeCount::default());
        let current = Arc::new(WakeCount::default());
        register(&mut signal, &old);
        register(&mut signal, &current);
        assert_eq!(lock(&notice.0).waiters.len(), 1);
        notice.publish(EndReason::OwnerDropped);
        assert_eq!(old.0.load(Ordering::SeqCst), 0);
        assert_eq!(current.0.load(Ordering::SeqCst), 1);
        assert_eq!(signal.now_or_never(), Some(EndReason::OwnerDropped));
    }
}
