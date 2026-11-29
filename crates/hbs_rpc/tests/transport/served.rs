//! Contracts 20 and 29a on the served side: the peer process serves its own
//! stdio with `serve_stdio`, answers and notifies, and this test is its parent.
use super::*;
use futures::FutureExt;

#[test]
fn the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers() {
    if supervised(
        "transport::served::the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers",
    ) {
        return;
    }
    test(async {
        let mut peer = Fixture::start("serve_eof", Termination::Cooperative).await;
        let work = peer.conn().request("work", None).unwrap();
        peer.conn().notify("note", None).unwrap().await.unwrap();
        peer.conn().close_stdin();
        // The peer's reader thread saw the end of its input and woke its
        // termination signal, while the peer's own thread is still blocked
        // on the release barrier and has consumed no event.
        peer.eof.wait();
        assert!(alive(&peer.processes[0]));
        assert!(peer.conn().end_reason().is_none());
        peer.release.set();
        // The request read before the end is answered after it. Without an
        // answer the peer failed: its exit shows its stderr.
        let Ok(reply) = work.await else {
            peer.start.set();
            peer.exited_cleanly().await;
            panic!("the peer exited cleanly without answering");
        };
        assert_eq!(
            reply.field("result").unwrap().get(),
            "\"after the input ended\""
        );
        // `close_output` closed the peer's stdout while the peer still runs.
        assert_eq!(peer.conn().termination().await, EndReason::StdoutClosed);
        assert!(alive(&peer.processes[0]));
        peer.start.set();
        peer.exited_cleanly().await;
    });
}

#[test]
fn the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one() {
    if supervised(
        "transport::served::the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one",
    ) {
        return;
    }
    test(async {
        // The peer consumes nothing until its input ended; its assertions
        // check the order of its events and the drop counts.
        let mut peer = Fixture::start("serve_intake", Termination::Cooperative).await;
        for index in 0..EVENT_CAPACITY {
            let params = raw(&format!("[{index}]"));
            peer.conn()
                .notify("n", Some(&params))
                .unwrap()
                .await
                .unwrap();
        }
        for _ in 0..peer::INTAKE_LOGS_BEFORE {
            peer.conn().notify("log", None).unwrap().await.unwrap();
        }
        let urgent = peer
            .conn()
            .request_in(Lane::Urgent, "urgent", None)
            .unwrap();
        for _ in 0..peer::INTAKE_LOGS_AFTER {
            peer.conn().notify("log", None).unwrap().await.unwrap();
        }
        peer.conn().close_stdin();
        // The exit first: when the peer's assertions failed, its stderr shows why.
        let reply = urgent.await;
        peer.exited_cleanly().await;
        assert_eq!(reply.unwrap().field("result").unwrap().get(), "\"urgent\"");
    });
}

fn result(message: &Message) -> &str {
    message.field("result").unwrap().get()
}

/// The events already in the queue, without waiting for more.
fn queued(events: &mut Events) -> Vec<Event> {
    std::iter::from_fn(|| events.next().now_or_never().flatten()).collect()
}

/// The indexes of `note` notifications; any other event fails the test.
fn notes(events: &[Event]) -> Vec<usize> {
    events
        .iter()
        .map(|event| match event {
            Event::Message(message)
                if matches!(&message.kind, MessageKind::Notification { method } if method == "note") =>
            {
                let params = message.field("params").unwrap().get();
                params[1..params.len() - 1].parse().unwrap()
            }
            event => panic!("expected a note: {event:?}"),
        })
        .collect()
}

/// The stderr bytes among `events`, as text.
fn stderr(events: &[Event]) -> String {
    let bytes: Vec<u8> = events
        .iter()
        .filter_map(|event| match event {
            Event::Stderr(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The answer of `pending`; when the peer ended without it, the peer's exit
/// and stderr fail the test.
async fn answer(peer: &mut Fixture, pending: PendingResponse, what: &str) -> Message {
    match pending.await {
        Ok(reply) => reply,
        Err(error) => {
            peer.release.set();
            peer.exited_cleanly().await;
            panic!("the peer exited cleanly without {what}: {error}");
        }
    }
}

#[test]
fn a_served_child_s_notifications_between_its_answers_arrive_in_write_order() {
    if supervised(
        "transport::served::a_served_child_s_notifications_between_its_answers_arrive_in_write_order",
    ) {
        return;
    }
    test(async {
        let mut peer = Fixture::device("serve_notes", Termination::Cooperative).await;
        let first = peer.conn().request("first", None).unwrap();
        let second = peer.conn().request("second", None).unwrap();
        // The peer writes notes 0 to 4 and the first answer, then holds. No
        // event is consumed while the answer is awaited. Once it is ready,
        // every note written before it is in Events (the receive order of
        // contract 29a), and nothing else is, since the peer holds.
        let reply = answer(&mut peer, first, "the first answer").await;
        assert_eq!(result(&reply), "\"first\"");
        let before: Vec<usize> = (0..peer::NOTES_BEFORE_FIRST).collect();
        assert_eq!(notes(&queued(&mut peer.events)), before);
        // Then note 5, the second answer and note 6. The note written
        // between the answers is in Events once the second answer is ready.
        // Note 6 is written without a hold, so it may be in Events by then
        // as well: this test takes one event here and does not tell whether
        // note 6 overtook the second answer. The write order of answers and
        // notifications is the unit test's in `src/server.rs`
        // (`notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`;
        // S2-N2 review F1).
        peer.release.set();
        let reply = answer(&mut peer, second, "the second answer").await;
        assert_eq!(result(&reply), "\"second\"");
        let between: Vec<Event> = peer
            .events
            .next()
            .now_or_never()
            .flatten()
            .into_iter()
            .collect();
        assert_eq!(notes(&between), [peer::NOTES_BEFORE_FIRST]);
        // The peer closed its output after note 6 while it still runs; its
        // notification after `close_output` was refused and never written.
        assert_eq!(peer.conn().termination().await, EndReason::StdoutClosed);
        assert!(alive(&peer.processes[0]));
        peer.conn().close_stdin();
        let exit = peer.conn().wait().await;
        let rest: Vec<Event> = peer.events.by_ref().collect().await;
        assert!(
            matches!(exit, Ok(Exit { code: Some(0) })),
            "peer exit {exit:?}; its stderr:\n{}",
            stderr(&rest)
        );
        let Some((Event::Ended(EndReason::StdoutClosed), rest)) = rest.split_last() else {
            panic!("expected the end last: {rest:?}")
        };
        assert_eq!(notes(rest), [peer::NOTES_BEFORE_FIRST + 1]);
    });
}

#[test]
fn callback_ids_match_their_own_direction_on_reverse_order_replies_and_eof() {
    if supervised(
        "transport::served::callback_ids_match_their_own_direction_on_reverse_order_replies_and_eof",
    ) {
        return;
    }
    test(async {
        for (mode, close) in [("serve_callback", false), ("serve_callback_eof", true)] {
            let mut peer = Fixture::start(mode, Termination::Cooperative).await;
            let outer = peer.conn().request("outer", None).unwrap();
            let mut ids = Vec::new();
            for expected in ["first", "second"] {
                let msg = peer.message().await;
                let MessageKind::Request { id, method } = msg.kind else {
                    panic!("callback required")
                };
                assert_eq!(method, expected);
                ids.push(id);
            }
            assert_eq!(ids[0], outer.id);
            if close {
                peer.conn().close_stdin();
            } else {
                for (id, value) in [(&ids[1], "22"), (&ids[0], "11")] {
                    peer.conn()
                        .respond(id, Outcome::Result(&raw(value)))
                        .unwrap()
                        .await
                        .unwrap();
                }
            }
            assert_eq!(outer.await.unwrap().field("result").unwrap().get(), "33");
            if !close {
                peer.conn().close_stdin();
            }
            peer.exited_cleanly().await;
        }
    });
}
