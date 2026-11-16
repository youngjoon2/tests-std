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
struct State<T> {
    items: VecDeque<T>,
    terminal: Option<T>,
    closed: bool,
    receiver: bool,
    waker: Option<Waker>,
}
pub(crate) struct Sender<T>(Arc<Mutex<State<T>>>);
pub(crate) struct Receiver<T>(Arc<Mutex<State<T>>>);
impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
pub(crate) fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let state = Arc::new(Mutex::new(State {
        items: VecDeque::new(),
        terminal: None,
        closed: false,
        receiver: true,
        waker: None,
    }));
    (Sender(state.clone()), Receiver(state))
}
impl<T> Sender<T> {
    pub(crate) fn send(&self, value: T) -> bool {
        let mut state = lock(&self.0);
        if state.closed || !state.receiver || state.items.len() >= crate::EVENT_CAPACITY {
            return false;
        }
        state.items.push_back(value);
        let wake = state.waker.take();
        drop(state);
        if let Some(wake) = wake {
            wake.wake();
        }
        true
    }
    pub(crate) fn finish(&self, terminal: T) {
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
impl<T> Stream for Receiver<T> {
    type Item = T;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut state = lock(&self.0);
        if let Some(value) = state.items.pop_front() {
            return Poll::Ready(Some(value));
        }
        if let Some(value) = state.terminal.take() {
            return Poll::Ready(Some(value));
        }
        if state.closed {
            return Poll::Ready(None);
        }
        state.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}
impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut state = lock(&self.0);
        state.receiver = false;
        state.items.clear();
        state.terminal = None;
    }
}
