//! Contracts 20 and 29a on a launched connection: send lanes (the flow lane
//! too), receive classes, the deadline wait and bounded reaping, each against
//! a real peer process.
use super::*;
use futures::FutureExt;
use std::time::Duration;

/// A limit that passes in these tests: the result is held behind a barrier
/// that only opens after the limit, so the order is what is asserted.
const SHORT: Duration = Duration::from_millis(100);
/// A limit that does not pass: the result is already on its way.
const LONG: Duration = Duration::from_secs(60);

fn result(message: &Message) -> &str {
    message.field("result").unwrap().get()
}
fn method(message: &Message) -> &str {
    match &message.kind {
        MessageKind::Request { method, .. } | MessageKind::Notification { method } => method,
        MessageKind::Response { .. } => panic!("expected a request: {message:?}"),
    }
}

#[test]
fn an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood() {
    if supervised(
        "transport::device::an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood",
    ) {
        return;
    }
    test(async {
        let mut peer = Fixture::device("lanes", Termination::Cooperative).await;
        // From here the peer floods both output pipes (lossy log notifications,
        // lines that are not messages, stderr), and no event is consumed.
        peer.start.set();
        let mut normal = Vec::new();
        for _ in 0..peer::LANES_READ_BEFORE_HOLD {
            normal.push(peer.conn().request("normal", None).unwrap());
        }
        // Larger than the pipe holds: the writer stays inside this frame
        // while the peer holds after reading its first bytes.
        let large = raw(&format!("[\"{}\"]", "x".repeat(250 * 1024)));
        normal.push(peer.conn().request("normal", Some(&large)).unwrap());
        peer.ready.wait();
        // Sixteen more fill the send queue; with the one being written and
        // the fifteen read, 32 normal requests are pending.
        for _ in 0..EVENT_CAPACITY {
            normal.push(peer.conn().request("normal", None).unwrap());
        }
        assert_eq!(normal.len(), MAX_PENDING_REQUESTS);
        let refused = peer.conn().request("normal", None).err().unwrap();
        assert_eq!(refused.kind, ErrorKind::PendingLimit);
        let full = peer.conn().notify("normal", None).err().unwrap();
        assert_eq!(full.kind, ErrorKind::QueueFull);
        // The urgent lane has its own pending slot and send slot.
        let urgent = peer
            .conn()
            .request_in(Lane::Urgent, "urgent", None)
            .unwrap();
        assert_eq!(
            urgent.id,
            Id::String(format!("rpc:{}", MAX_PENDING_REQUESTS + 1))
        );
        let second = peer.conn().request_in(Lane::Urgent, "urgent", None);
        assert_eq!(second.err().unwrap().kind, ErrorKind::PendingLimit);
        peer.release.set();
        assert_eq!(result(&urgent.await.unwrap()), "\"urgent\"");
        for pending in &mut normal {
            assert!(pending.now_or_never().is_none());
        }
        peer.conn().close_stdin();
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
        // The urgent request is the frame after the one being written.
        let journal = peer.journal();
        assert_eq!(journal.len(), MAX_PENDING_REQUESTS + 1);
        for (index, message) in journal.iter().enumerate() {
            let expected = if index == peer::LANES_READ_BEFORE_HOLD + 1 {
                "urgent"
            } else {
                "normal"
            };
            assert_eq!(method(message), expected, "frame {index}");
        }
        for pending in normal {
            assert_eq!(
                pending.await.unwrap_err(),
                RequestError::NoResponse(EndReason::StdoutClosed)
            );
        }
        // Every flooded item was delivered or counted as dropped.
        let flood = std::fs::read_to_string(peer.cwd.join("flood.txt")).unwrap();
        let (items, bytes) = flood.split_once(' ').unwrap();
        let (items, bytes): (u64, u64) = (items.parse().unwrap(), bytes.parse().unwrap());
        let (mut logs, mut lines, mut stderr, mut lost) = (0, 0, 0, 0);
        let mut dropped = DropCount::default();
        let mut ended = false;
        while let Some(event) = peer.events.next().await {
            assert!(!ended, "event after Ended: {event:?}");
            match event {
                Event::Message(message) => {
                    assert_eq!(method(&message), "log");
                    logs += 1;
                }
                Event::Fault(error) => {
                    assert_eq!(error.kind, ErrorKind::InvalidJson);
                    assert_eq!(error.excerpt, b"not a protocol line");
                    lines += 1;
                }
                Event::Stderr(chunk) => stderr += chunk.len() as u64,
                Event::StderrDropped(loss) => lost += loss.bytes,
                Event::Dropped(count) => {
                    assert!(!count.overflowed);
                    dropped.messages += count.messages;
                    dropped.faults += count.faults;
                }
                Event::Ended(reason) => {
                    assert_eq!(reason, EndReason::StdoutClosed);
                    ended = true;
                }
            }
        }
        assert!(ended);
        assert!(dropped.messages > 0 && dropped.faults > 0, "{dropped:?}");
        assert_eq!(logs + dropped.messages, items);
        assert_eq!(lines + dropped.faults, items);
        let total = peer.conn().stderr_loss();
        assert!(!total.overflowed && lost <= total.bytes);
        assert_eq!(stderr + total.bytes, bytes);
        assert_eq!(peer.conn().dropped(), dropped);
    });
}

fn flood_lossy(_: &Message) -> Intake {
    Intake::Lossy
}
fn flood_normal(_: &Message) -> Intake {
    Intake::Normal
}
fn flood_urgent(_: &Message) -> Intake {
    Intake::Urgent
}

#[test]
fn each_receive_class_meets_its_own_limit_in_an_unread_queue() {
    if supervised("transport::device::each_receive_class_meets_its_own_limit_in_an_unread_queue") {
        return;
    }
    test(async {
        // The peer writes 24 notifications and exits only when released. No
        // event is consumed until it exited, so the queue alone decides.
        // Lossy items enter while half the queue is free: 9 of an empty 16.
        // Normal ones keep the contract-10 limit, urgent ones one slot more.
        let flood = EVENT_CAPACITY + 8;
        for (classify, kept, lossy) in [
            (
                flood_lossy as fn(&Message) -> Intake,
                EVENT_CAPACITY / 2 + 1,
                true,
            ),
            (flood_normal, EVENT_CAPACITY, false),
            (flood_urgent, EVENT_CAPACITY + 1, false),
        ] {
            // This peer mode floods only after the start event.
            let mut launch = spec("termination_flood", Termination::Cooperative);
            let (start, written, release) = (Signal::new(), Signal::new(), Signal::new());
            env(&mut launch, "RPC_FIXTURE_START", &start.name);
            env(&mut launch, "RPC_FIXTURE_EOF", &written.name);
            env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
            let (connection, mut events) = connect_device(
                launch,
                DevicePolicy {
                    classify,
                    reserve: 0,
                },
            )
            .await
            .unwrap();
            let process = handle(connection.pid());
            // The libtest prelude and the ready message, consumed before the
            // flood starts, so the flood meets an empty queue.
            for _ in 0..3 {
                assert!(matches!(
                    events.next().await,
                    Some(Event::Fault(_) | Event::Message(_))
                ));
            }
            start.set();
            written.wait();
            release.set();
            assert_eq!(connection.wait().await.unwrap().code, Some(0));
            ended(&process);
            let mut rest = Vec::new();
            while let Some(event) = events.next().await {
                rest.push(event);
            }
            let delivered = rest
                .iter()
                .take_while(|event| matches!(event, Event::Message(m) if method(m) == "flood"))
                .count();
            assert_eq!(delivered, kept);
            if lossy {
                // Lossy: the rest was dropped and counted, reported before
                // the end, and the connection went on to the peer's last line.
                let lost = DropCount {
                    messages: (flood - kept) as u64,
                    faults: 0,
                    overflowed: false,
                };
                assert!(
                    matches!(
                        &rest[kept..],
                        [Event::Dropped(count), Event::Ended(EndReason::StdoutClosed)]
                            if *count == lost
                    ),
                    "{:?}",
                    &rest[kept..]
                );
                assert_eq!(connection.end_reason(), Some(EndReason::StdoutClosed));
                assert_eq!(connection.dropped(), lost);
            } else {
                // Normal and urgent: overflow ends the connection with the
                // final fault (contract 10), the urgent class one slot later.
                assert!(
                    matches!(
                        &rest[kept..],
                        [Event::Fault(error)] if error.kind == ErrorKind::QueueFull
                    ),
                    "{:?}",
                    &rest[kept..]
                );
                assert_eq!(connection.dropped(), DropCount::default());
            }
        }
    });
}

#[test]
fn an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply() {
    if supervised(
        "transport::device::an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply",
    ) {
        return;
    }
    test(async {
        // A connection made with `connect` has the urgent lane too.
        let mut peer = Fixture::start("held_reply", Termination::Cooperative).await;
        let mut pending = peer.conn().request_in(Lane::Urgent, "held", None).unwrap();
        // The peer has the request and holds its reply behind the barrier.
        peer.eof.wait();
        assert!(matches!(wait_until(&mut pending, SHORT), Err(Elapsed)));
        // Nothing was cancelled or sent: the request is pending and keeps
        // the urgent slot, and the peer received it once.
        assert!((&mut pending).now_or_never().is_none());
        let second = peer.conn().request_in(Lane::Urgent, "second", None);
        assert_eq!(second.err().unwrap().kind, ErrorKind::PendingLimit);
        assert!(peer.conn().end_reason().is_none());
        peer.release.set();
        let reply = wait_until(&mut pending, LONG).unwrap().unwrap();
        assert!(result(&reply).contains("184467440737095516160"));
        // With the reply consumed, the urgent slot is free again.
        drop(pending);
        peer.conn()
            .request_in(Lane::Urgent, "after", None)
            .unwrap()
            .await
            .unwrap();
        peer.conn().close_stdin();
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
        let methods: Vec<_> = peer
            .journal()
            .iter()
            .map(|m| method(m).to_owned())
            .collect();
        assert_eq!(methods, ["held", "after"]);
    });
}

#[test]
fn reap_within_reports_a_held_child_as_running_and_then_its_exit() {
    if supervised(
        "transport::device::reap_within_reports_a_held_child_as_running_and_then_its_exit",
    ) {
        return;
    }
    test(async {
        let mut peer = Fixture::device("hold", Termination::Cooperative).await;
        // The peer reads its stdin until EOF and then holds for the release.
        assert_eq!(peer.conn().reap_within(SHORT), Reaped::StillRunning);
        // Nothing was changed: the child runs and its stdin is still open.
        assert!(alive(&peer.processes[0]));
        assert!(!peer.eof.is_set());
        assert!(peer.conn().end_reason().is_none());
        peer.conn().close_stdin();
        peer.eof.wait();
        peer.release.set();
        assert_eq!(
            peer.conn().reap_within(LONG),
            Reaped::Exited(Exit { code: Some(0) })
        );
        assert!(!alive(&peer.processes[0]));
    });
}

#[test]
fn a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones() {
    if supervised(
        "transport::device::a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones",
    ) {
        return;
    }
    test(async {
        // The peer reads one request and exits without an answer.
        let mut peer = Fixture::device("lost", Termination::Cooperative).await;
        let urgent = peer
            .conn()
            .request_in(Lane::Urgent, "single", None)
            .unwrap();
        assert_eq!(
            urgent.await.unwrap_err(),
            RequestError::NoResponse(EndReason::StdoutClosed)
        );
        assert_eq!(
            peer.conn().reap_within(LONG),
            Reaped::Exited(Exit { code: Some(0) })
        );
        for lane in [Lane::Urgent, Lane::Normal] {
            let refused = peer.conn().request_in(lane, "late", None).err().unwrap();
            assert_eq!(refused.kind, ErrorKind::Closed);
        }
        let methods: Vec<_> = peer
            .journal()
            .iter()
            .map(|m| method(m).to_owned())
            .collect();
        assert_eq!(methods, ["single"]);
    });
}

fn params(message: &Message) -> Option<&str> {
    message.field("params").map(|params| params.get())
}

#[test]
fn kick_and_flow_have_independent_slots_and_urgent_overtakes_both() {
    if supervised(
        "transport::device::kick_and_flow_have_independent_slots_and_urgent_overtakes_both",
    ) {
        return;
    }
    test(async {
        let mut peer = Fixture::device("flow_lanes", Termination::Cooperative).await;
        // Larger than the pipe holds: the writer stays inside this frame
        // while the peer holds after its first bytes arrived.
        let large = raw(&format!("[\"{}\"]", "x".repeat(250 * 1024)));
        let mut pending = vec![peer.conn().request("large", Some(&large)).unwrap()];
        peer.ready.wait();
        // Sixteen normal requests fill the send queue; `notify_in` on the
        // normal lane is `notify` and meets the same full queue.
        for index in 0..EVENT_CAPACITY {
            let params = raw(&format!("[{index}]"));
            pending.push(peer.conn().request("normal", Some(&params)).unwrap());
        }
        for refused in [
            peer.conn().notify("normal", None),
            peer.conn().notify_in(Lane::Normal, "normal", None),
        ] {
            assert_eq!(refused.err().unwrap().kind, ErrorKind::QueueFull);
        }
        // The flow lane has its own slots behind no queued normal frame.
        let mut flow = Vec::new();
        for index in 0..FLOW_SEND_SLOTS {
            let params = raw(&format!("[{index}]"));
            flow.push(
                peer.conn()
                    .notify_in(Lane::Flow, "flow", Some(&params))
                    .unwrap(),
            );
        }
        // A full flow lane refuses before sending: a notification and a
        // request, which takes no id.
        let refused = raw("[\"refused\"]");
        let full = peer.conn().notify_in(Lane::Flow, "flow", Some(&refused));
        assert_eq!(full.err().unwrap().kind, ErrorKind::QueueFull);
        let mut kicks = Vec::new();
        for index in 0..KICK_SEND_SLOTS {
            let params = raw(&format!("[{index}]"));
            kicks.push(
                peer.conn()
                    .notify_in(Lane::Kick, "kick", Some(&params))
                    .unwrap(),
            );
        }
        for full in [
            peer.conn()
                .notify_in(Lane::Kick, "kick", Some(&refused))
                .err(),
            peer.conn()
                .request_in(Lane::Kick, "kick", Some(&refused))
                .err(),
        ] {
            assert_eq!(full.unwrap().kind, ErrorKind::QueueFull);
        }
        let full = peer.conn().request_in(Lane::Flow, "flow", Some(&refused));
        assert_eq!(full.err().unwrap().kind, ErrorKind::QueueFull);
        // Queued last, the urgent request is written first.
        let urgent = peer
            .conn()
            .request_in(Lane::Urgent, "urgent", None)
            .unwrap();
        assert_eq!(urgent.id, Id::String(format!("rpc:{}", EVENT_CAPACITY + 2)));
        peer.release.set();
        for receipt in kicks.into_iter().chain(flow) {
            receipt.await.unwrap();
        }
        peer.conn().close_stdin();
        assert_eq!(peer.conn().wait().await.unwrap().code, Some(0));
        // The peer's journal: the frame that was being written, the urgent
        // frame, the flow frames, then the normal ones, each lane in push
        // order. No refused frame was written.
        let journal = peer.journal();
        let (head, rest) = journal.split_at(1);
        assert_eq!(method(&head[0]), "large");
        assert_eq!(params(&head[0]), Some(large.get()));
        let rest: Vec<(&str, Option<&str>)> = rest
            .iter()
            .map(|message| (method(message), params(message)))
            .collect();
        let numbered: Vec<String> = (0..EVENT_CAPACITY)
            .map(|index| format!("[{index}]"))
            .collect();
        let mut expected = vec![("urgent", None)];
        expected.extend(
            numbered[..KICK_SEND_SLOTS]
                .iter()
                .map(|params| ("kick", Some(params.as_str()))),
        );
        expected.extend(
            numbered[..FLOW_SEND_SLOTS]
                .iter()
                .map(|params| ("flow", Some(params.as_str()))),
        );
        expected.extend(
            numbered
                .iter()
                .map(|params| ("normal", Some(params.as_str()))),
        );
        assert_eq!(rest, expected);
        assert_eq!(
            peer.conn()
                .notify_in(Lane::Kick, "late", None)
                .err()
                .unwrap()
                .kind,
            ErrorKind::Closed
        );
        assert_eq!(
            peer.conn()
                .request_in(Lane::Kick, "late", None)
                .err()
                .unwrap()
                .kind,
            ErrorKind::Closed
        );
        for pending in pending.into_iter().chain([urgent]) {
            assert_eq!(
                pending.await.unwrap_err(),
                RequestError::NoResponse(EndReason::StdoutClosed)
            );
        }
    });
}

#[test]
fn a_process_stamp_names_the_same_child_and_rejects_a_different_creation_time() {
    if supervised(
        "transport::device::a_process_stamp_names_the_same_child_and_rejects_a_different_creation_time",
    ) {
        return;
    }
    test(async {
        let contained = containment();
        assert_eq!(contained.in_job, Ok(true));
        assert_eq!(contained.kill_on_close, Ok(true));
        assert_eq!(contained.breakaway, Ok(false));
        let mut peer = Fixture::device("identity", Termination::SafeOnEof).await;
        let stamp = peer.conn().stamp().unwrap();
        let message = peer.message().await;
        let reported: serde_json::Value =
            serde_json::from_str(message.field("params").unwrap().get()).unwrap();
        assert_eq!(reported["pid"], stamp.pid);
        assert_eq!(reported["created"], stamp.created);
        assert_eq!(reported["in_job"], true);
        assert_eq!(reported["kill_on_close"], false);
        assert_eq!(reported["breakaway_ok"], false);
        assert_eq!(
            end_recorded(ProcessStamp {
                created: stamp.created ^ 1,
                ..stamp
            })
            .await
            .unwrap(),
            Recorded::NotThatProcess
        );
        assert!(alive(&peer.processes[0]));
        peer.conn()
            .request_in(Lane::Kick, "kick", None)
            .unwrap()
            .await
            .unwrap();
        assert_eq!(end_recorded(stamp).await.unwrap(), Recorded::Ended);
        assert!(!alive(&peer.processes[0]));
        peer.conn().wait().await.unwrap();
        assert_eq!(peer.conn().stamp().unwrap(), stamp);
        assert_eq!(end_recorded(stamp).await.unwrap(), Recorded::Gone);
        assert_eq!(
            end_recorded(ProcessStamp {
                pid: u32::MAX,
                created: 1
            })
            .await
            .unwrap(),
            Recorded::Gone
        );
    });
}
