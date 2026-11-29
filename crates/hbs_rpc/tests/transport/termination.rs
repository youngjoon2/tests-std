use super::*;
use futures::FutureExt;

#[test]
fn idle_stdout_termination_is_independent_of_events_and_reaping_for_both_policies() {
    if supervised(
        "transport::termination::idle_stdout_termination_is_independent_of_events_and_reaping_for_both_policies",
    ) {
        return;
    }
    test(async {
        for policy in [Termination::Cooperative, Termination::OwnedTree] {
            for drop_events in [false, true] {
                let mut peer = StderrPeer::start("idle_stdout_close", policy).await;
                let notice = peer.connection.termination();
                let retained = notice.clone();
                assert!(notice.clone().now_or_never().is_none());
                if drop_events {
                    drop(peer.events.take());
                }
                // T063 decisions 1-3: no requests or event consumption after
                // setup. Only stdout closes; the peer holds stderr and its
                // process open until our separate release event.
                peer.start.set();
                let reason = notice.await;
                assert_eq!(reason, EndReason::StdoutClosed);
                assert_eq!(peer.connection.end_reason(), Some(reason.clone()));
                peer.written.wait();
                assert!(alive(&peer.process));
                assert!(peer.connection.wait().now_or_never().is_none());
                if let Some(events) = &mut peer.events {
                    assert!(
                        events.next().now_or_never().is_none(),
                        "Ended before release"
                    );
                }
                // T063 decisions 4-5: late observation is ready, and retaining
                // another signal cannot delay wait, IO reaping, or final Ended.
                assert_eq!(
                    peer.connection.termination().now_or_never(),
                    Some(reason.clone())
                );
                peer.release.set();
                assert_eq!(peer.connection.wait().await.unwrap().code, Some(0));
                assert!(!alive(&peer.process));
                if let Some(events) = &mut peer.events {
                    assert!(matches!(
                        events.next().await,
                        Some(Event::Ended(EndReason::StdoutClosed))
                    ));
                    assert!(events.next().await.is_none());
                }
                assert_eq!(retained.await, reason);
            }
        }
    });
}

#[test]
fn queue_full_notifies_without_consuming_events_and_preserves_the_terminal_fault() {
    if supervised(
        "transport::termination::queue_full_notifies_without_consuming_events_and_preserves_the_terminal_fault",
    ) {
        return;
    }
    test(async {
        let mut peer = StderrPeer::start("termination_flood", Termination::Cooperative).await;
        let notice = peer.connection.termination();
        peer.start.set();
        let reason = notice.await;
        // T063 decisions 1-3: the exact first reason is independent of Events;
        // QueueFull still finishes that stream with Fault, never Ended.
        assert!(matches!(&reason, EndReason::Fault(error) if error.kind == ErrorKind::QueueFull));
        assert_eq!(peer.connection.end_reason(), Some(reason.clone()));
        assert!(alive(&peer.process));
        let mut last = None;
        while let Some(event) = peer.events().next().await {
            assert!(!matches!(event, Event::Ended(_)));
            last = Some(event);
        }
        let Some(Event::Fault(error)) = last else {
            panic!("missing terminal QueueFull fault")
        };
        assert_eq!(reason, EndReason::Fault(error));
        peer.release.set();
        assert_eq!(peer.connection.wait().await.unwrap().code, Some(0));
        assert!(peer.events().next().await.is_none());
    });
}

#[test]
fn retained_signal_does_not_retain_owned_tree_or_cooperative_stdin() {
    if supervised(
        "transport::termination::retained_signal_does_not_retain_owned_tree_or_cooperative_stdin",
    ) {
        return;
    }
    test(async {
        for policy in [Termination::Cooperative, Termination::OwnedTree] {
            let mut peer = Fixture::start(
                if policy == Termination::OwnedTree {
                    "tree"
                } else {
                    "hold"
                },
                policy,
            )
            .await;
            if policy == Termination::OwnedTree {
                let message = peer.message().await;
                let params: serde_json::Value =
                    serde_json::from_str(message.field("params").unwrap().get()).unwrap();
                peer.track(params["pid"].as_u64().unwrap() as u32);
            }
            let signal = peer.conn().termination();
            drop(peer.connection.take());
            assert_eq!(signal.clone().await, EndReason::OwnerDropped);
            // T063 decision 5 and HB-1: holding the observer retains neither
            // owned Job nor cooperative stdin; cooperative peers still choose
            // when to exit and are never forced by this notification.
            if policy == Termination::Cooperative {
                peer.eof.wait();
                assert!(alive(&peer.processes[0]));
                peer.release.set();
            }
            for process in &peer.processes {
                ended(process);
                assert!(!alive(process));
            }
            let mut final_seen = false;
            while let Some(event) = peer.events.next().await {
                assert!(!final_seen, "event after Ended");
                if let Event::Ended(reason) = event {
                    assert_eq!(reason, EndReason::OwnerDropped);
                    final_seen = true;
                }
            }
            assert!(final_seen, "IO workers did not publish final Ended");
            assert_eq!(signal.await, EndReason::OwnerDropped);
        }
    });
}
