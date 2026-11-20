// Small, process-free public contract examples for downstream callers.
// LN-3: test assertions may panic.
#![allow(clippy::unwrap_used)]
use futures::channel::oneshot;
use hbs_rpc::*;
use std::{
    future::Future,
    pin::Pin,
    sync::mpsc,
    task::{Context, Poll},
    time::Duration,
};

#[test]
fn termination_signal_is_an_independent_cloneable_send_future() {
    fn signal<T: Clone + Send + 'static + std::future::Future<Output = EndReason>>() {}
    signal::<TerminationSignal>();
}

#[test]
fn device_surface_keeps_the_contract_signatures_and_send_order() {
    // Contracts 20 and 29a: a signature change is a contract change, so it
    // fails to compile here. Lane's variant order is the send order (Urgent,
    // then Flow, then Normal).
    fn launches<F: Future<Output = Result<(Connection, Events), Error>>>(
        _: impl FnOnce(LaunchSpec, DevicePolicy) -> F,
    ) {
    }
    launches(connect_device);
    let _: fn(&mut Connection, Lane, &str, Option<&RawValue>) -> Result<PendingResponse, Error> =
        Connection::request_in;
    let _: fn(&Connection, Lane, &str, Option<&RawValue>) -> Result<Receipt, Error> =
        Connection::notify_in;
    let _: fn(&Connection, Duration) -> Reaped = Connection::reap_within;
    let _: fn(&Connection) -> DropCount = Connection::dropped;
    let _: fn(DevicePolicy) -> Result<(Server, Events), Error> = serve_stdio;
    let _: fn(&Server, &Id, Outcome<'_>) -> Result<Receipt, Error> = Server::respond;
    let _: fn(&Server, &str, Option<&RawValue>) -> Result<Receipt, Error> = Server::notify;
    let _: fn(&Server) = Server::close_output;
    let _: fn(&Server) -> Option<EndReason> = Server::end_reason;
    let _: fn(&Server) -> TerminationSignal = Server::termination;
    // The caller's table: this crate knows no method name.
    fn classify(message: &Message) -> Intake {
        match &message.kind {
            MessageKind::Notification { .. } => Intake::Lossy,
            _ => Intake::Normal,
        }
    }
    let policy = DevicePolicy { classify };
    let note = Message::parse(br#"{"jsonrpc":"2.0","method":"note"}"#).unwrap();
    assert_eq!((policy.classify)(&note), Intake::Lossy);
    assert!(Lane::Urgent < Lane::Flow && Lane::Flow < Lane::Normal);
    // Contract 29a: the flow lane's send slots are a public code constant;
    // a host checks its stream budget against it at compile time.
    assert_eq!(FLOW_SEND_SLOTS, 8);
    assert_eq!(
        DropCount::default(),
        DropCount {
            messages: 0,
            faults: 0,
            overflowed: false
        }
    );
}

#[test]
fn wait_until_returns_a_ready_result_even_with_a_zero_limit() {
    // The future is polled before the limit is looked at.
    assert_eq!(
        wait_until(&mut futures::future::ready(7), Duration::ZERO),
        Ok(7)
    );
}

#[test]
fn elapsed_wait_keeps_the_future_and_a_late_result_reaches_it() {
    // OD-38 / I7: Elapsed borrows, never cancels; the same future gets the
    // late result. The never-ready waits end by the limit, not by a result.
    let (send, mut receive) = oneshot::channel::<u32>();
    assert_eq!(wait_until(&mut receive, Duration::ZERO), Err(Elapsed));
    assert_eq!(
        wait_until(&mut receive, Duration::from_millis(1)),
        Err(Elapsed)
    );
    assert!(!send.is_canceled());
    send.send(5).unwrap();
    assert_eq!(wait_until(&mut receive, Duration::ZERO), Ok(Ok(5)));
}

/// Reports its first pending poll, so the other thread completes the inner
/// future only after `wait_until` registered its waker and is about to park.
struct FirstPoll {
    inner: oneshot::Receiver<u32>,
    polled: Option<mpsc::Sender<()>>,
}
impl Future for FirstPoll {
    type Output = Result<u32, oneshot::Canceled>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let result = Pin::new(&mut self.inner).poll(cx);
        if result.is_pending()
            && let Some(polled) = self.polled.take()
        {
            polled.send(()).unwrap();
        }
        result
    }
}

#[test]
fn a_wake_from_another_thread_ends_the_wait_before_the_limit() {
    // The waker wait_until gives the future must unpark the waiting thread.
    // A waker that does not would still return the value, but only after
    // sleeping out the whole limit (the poll after the park finds it), so
    // the limit is generous and the check is only that it did not pass.
    let limit = Duration::from_secs(60);
    let (send, inner) = oneshot::channel::<u32>();
    let (polled, first_poll) = mpsc::channel();
    let helper = std::thread::spawn(move || {
        first_poll.recv().unwrap();
        send.send(9).unwrap();
    });
    let mut future = FirstPoll {
        inner,
        polled: Some(polled),
    };
    let started = std::time::Instant::now();
    assert_eq!(wait_until(&mut future, limit), Ok(Ok(9)));
    assert!(started.elapsed() < limit);
    helper.join().unwrap();
}

#[test]
fn raw_message_is_the_lossless_extension_surface() {
    // AC10 / FB-2: preserve unknown fields, errors and exact JSON numbers.
    let text = r#"{ "jsonrpc": "2.0", "id": "fixture", "error": {"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}, "future-field": [null,true] }"#;
    let message = Message::parse(text.as_bytes()).unwrap();
    assert_eq!(message.raw(), text);
    assert_eq!(message.field("future-field").unwrap().get(), "[null,true]");
    assert_eq!(
        message.field("error").unwrap().get(),
        r#"{"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}"#
    );
    assert_eq!(
        message.kind,
        MessageKind::Response {
            id: Id::String("fixture".into()),
            is_error: true
        }
    );
}
