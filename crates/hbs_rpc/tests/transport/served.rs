//! Contract 20 on the served side: the peer process serves its own stdio
//! with `serve_stdio`, and this test is its parent.
use super::*;

#[test]
fn the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers() {
    if supervised(
        "served::the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers",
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
    if supervised("served::the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one")
    {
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
