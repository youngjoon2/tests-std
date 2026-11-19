//! Coalesced change signals. They carry no snapshots and never wait for a UI reader.

use futures::future::poll_fn;
use std::{
    sync::{Arc, Mutex, MutexGuard, Weak},
    task::{Poll, Waker},
};

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    match value.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

#[derive(Default)]
struct Listener {
    pending: bool,
    waker: Option<Waker>,
}

type WeakListener = Weak<Mutex<Listener>>;

#[derive(Clone, Default)]
pub(super) struct Signal(Arc<Mutex<Vec<WeakListener>>>);

/// One coalescing subscriber. A wake means that the caller should read both
/// observer snapshots again, not that exactly one intermediate state occurred.
pub struct RunChanges(Arc<Mutex<Listener>>);

impl Signal {
    pub(super) fn subscribe(&self) -> RunChanges {
        let listener = Arc::new(Mutex::new(Listener {
            pending: true,
            waker: None,
        }));
        let mut listeners = lock(&self.0);
        listeners.retain(|listener| listener.strong_count() != 0);
        listeners.push(Arc::downgrade(&listener));
        RunChanges(listener)
    }

    pub(super) fn notify(&self) {
        let mut wakes = Vec::new();
        lock(&self.0).retain(|listener| {
            let Some(listener) = listener.upgrade() else {
                return false;
            };
            let mut listener = lock(&listener);
            listener.pending = true;
            if let Some(waker) = listener.waker.take() {
                wakes.push(waker);
            }
            true
        });
        for wake in wakes {
            wake.wake();
        }
    }
}

impl RunChanges {
    pub async fn changed(&mut self) {
        poll_fn(|cx| {
            let mut listener = lock(&self.0);
            if listener.pending {
                listener.pending = false;
                Poll::Ready(())
            } else {
                listener.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}
