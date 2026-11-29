//! Read a supervised pipe without occupying GPUI's single test dispatcher. The
//! other end can require a queued model task to run before it writes its reply.
use std::{
    future::poll_fn,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{Arc, Mutex},
    task::{Poll, Waker},
    thread,
};

/// Transfers the reader to an OS thread for one complete reply, retaining its buffer
/// for the next read. Completion (including a worker panic) wakes the awaiting test.
pub async fn read<T: Send + 'static, R: Send + 'static>(
    reader: &mut Option<T>,
    read_line: impl FnOnce(&mut T) -> R + Send + 'static,
) -> R {
    let mut io = reader.take().expect("one read at a time");
    let signal = Arc::new(Mutex::new((None, None::<Waker>)));
    let done = signal.clone();
    thread::spawn(move || {
        let answer = catch_unwind(AssertUnwindSafe(|| read_line(&mut io)));
        let wake = {
            let mut state = done.lock().unwrap();
            state.0 = Some((io, answer));
            state.1.take()
        };
        if let Some(wake) = wake {
            wake.wake();
        }
    });
    let (io, answer) = poll_fn(|cx| {
        let mut state = signal.lock().unwrap();
        if let Some(result) = state.0.take() {
            Poll::Ready(result)
        } else {
            state.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    })
    .await;
    *reader = Some(io);
    answer.unwrap_or_else(|panic| resume_unwind(panic))
}

#[gpui::test]
async fn waiting_for_a_pipe_reply_leaves_the_test_dispatcher_free(cx: &mut gpui::TestAppContext) {
    cx.executor().allow_parking();
    let foreground = thread::current().id();
    let (send, receive) = std::sync::mpsc::channel();
    cx.foreground_executor()
        .spawn(async move {
            send.send("reply").unwrap();
        })
        .detach();
    let mut reader = Some(receive);
    let answer = read(&mut reader, move |input| {
        assert_ne!(thread::current().id(), foreground);
        input.recv().unwrap()
    })
    .await;
    assert_eq!(answer, "reply");
}
