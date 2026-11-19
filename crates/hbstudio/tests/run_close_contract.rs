//! T122 close contract: no new remote query after the document close decision.
//! Only the public model and memory peer are used; no window or process is opened.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../../hbs_project/fixtures/run_control.rs"]
mod fixture;

use hbs_project::{
    run::Feature,
    run_control::{Action, ActionPhase, ConfirmedInputs},
};

#[test]
fn close_during_start_must_stop_observation_before_the_first_query() {
    let h = fixture::Harness::default();
    h.ready();
    let start = h.peer.hold(Feature::Start, Some(fixture::START));
    let query = h.peer.hold(Feature::Get, Some(fixture::RUNNING));
    h.start(ConfirmedInputs::default()).unwrap();
    h.cx.run_until_parked();
    assert!(h.snapshot().operations.iter().any(|operation| {
        operation.action == Action::Start && operation.phase == ActionPhase::Waiting
    }));

    // The document decision has allowed closing. Try the designated public
    // method now, then on every publication as a close guard could do. This
    // deliberately gives assembly the earliest available public notification.
    let stop_result = h.stop();
    let watch = h.cx.update(|cx| {
        cx.observe(&h.control, |control, cx| {
            let _ = control.update(cx, |control, cx| control.stop_observing(cx));
        })
    });
    assert_eq!(h.remote_counts(), [1, 1, 0, 0, 0]);

    start.send(()).unwrap();
    h.cx.run_until_parked();
    let requests_after_start_reply = h.remote_counts();

    // Release the test-owned gate and lease even if the acceptance assertion
    // below fails. A new query must never be necessary to finish closing.
    let _ = query.send(());
    h.cx.run_until_parked();
    drop(watch);
    drop(h);
    assert_eq!(
        requests_after_start_reply,
        [1, 1, 0, 0, 0],
        "closing must retain the start reply without submitting a new query; initial stop: {stop_result:?}"
    );
}
