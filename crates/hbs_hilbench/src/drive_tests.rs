//! Deterministic delivery schedules for the test driver, never product hooks.
use super::*;
use std::cell::Cell;

// Used by both real-peer regressions. Keep the actual write outcome and raw
// request, but deliver that event only after the actual response, across one
// Pending/wakeup boundary. No delay, scheduler luck, synthetic success or sleep.
pub(crate) async fn response_before_ping<T>(
    events: &mut McpEvents,
    future: impl Future<Output = T>,
) -> (T, Vec<McpEvent>) {
    let response_ready = Cell::new(false);
    let delivered = Cell::new(false);
    let mut held = None;
    let mut release_scheduled = false;
    let mut delayed = futures::stream::poll_fn(|cx| {
        if response_ready.get() && !release_scheduled {
            release_scheduled = true;
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        if held.is_some() {
            if response_ready.get() {
                delivered.set(true);
                return Poll::Ready(held.take());
            }
            return Poll::Pending;
        }
        match events.poll_next_unpin(cx) {
            Poll::Ready(Some(event)) if is_ping_reply(&event) => {
                if response_ready.get() {
                    delivered.set(true);
                    Poll::Ready(Some(event))
                } else {
                    held = Some(event);
                    Poll::Pending
                }
            }
            other => other,
        }
    });
    let observed = async {
        let value = future.await;
        assert!(!delivered.get(), "ping event delivered before response");
        response_ready.set(true);
        value
    };
    let result = drive_until(
        &mut delayed,
        observed,
        Some("server-ping reply write completion"),
    )
    .await;
    assert!(response_ready.get());
    // The callers' original ServerRequest assertions detect a dropped event.
    result
}

fn ping_event(id: &str) -> McpEvent {
    McpEvent::ServerRequest {
        request: test_rpc::Message::parse(
            format!(r#"{{"jsonrpc":"2.0","id":"{id}","method":"ping"}}"#).as_bytes(),
        )
        .unwrap(),
        reply: Ok(()),
    }
}

#[test]
fn earlier_ping_is_retained_until_response_ready() {
    // In-memory schedules use explicit polls: they cannot wait indefinitely.
    let (send, receive) = futures::channel::oneshot::channel();
    let mut send = Some(send);
    let mut events = futures::stream::poll_fn(|_| {
        if let Some(send) = send.take() {
            send.send(17).unwrap();
            Poll::Ready(Some(ping_event("server-ping")))
        } else {
            Poll::Pending
        }
    });
    let mut task = Box::pin(drive_until(
        &mut events,
        async { receive.await.unwrap() },
        Some("server-ping reply write completion"),
    ));
    let Poll::Ready((value, seen)) = task
        .as_mut()
        .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
    else {
        panic!("response and earlier ping event must complete in this poll")
    };
    assert_eq!(value, 17);
    assert_eq!(seen.len(), 1);
    assert!(is_ping_reply(&seen[0]));
}

#[test]
fn ready_response_waits_for_matching_ping_across_pending() {
    let (mut send, mut events) = futures::channel::mpsc::unbounded();
    let mut task = Box::pin(drive_until(
        &mut events,
        async { 23 },
        Some("server-ping reply write completion"),
    ));
    let mut cx = Context::from_waker(futures::task::noop_waker_ref());
    assert!(task.as_mut().poll(&mut cx).is_pending());
    send.start_send(ping_event("unrelated-ping")).unwrap();
    assert!(task.as_mut().poll(&mut cx).is_pending());
    send.start_send(ping_event("server-ping")).unwrap();
    let Poll::Ready((value, seen)) = task.as_mut().poll(&mut cx) else {
        panic!("response and matching ping event must complete")
    };
    assert_eq!(value, 23);
    assert_eq!(seen.len(), 2);
    assert!(!is_ping_reply(&seen[0]));
    assert!(is_ping_reply(&seen[1]));
}

#[test]
#[should_panic(expected = "event stream ended before Some(\"server-ping reply write completion\")")]
fn closed_stream_names_the_missing_ping_event() {
    let mut events = futures::stream::empty();
    let mut task = Box::pin(drive_until(
        &mut events,
        async { 31 },
        Some("server-ping reply write completion"),
    ));
    let _ = task
        .as_mut()
        .poll(&mut Context::from_waker(futures::task::noop_waker_ref()));
}
