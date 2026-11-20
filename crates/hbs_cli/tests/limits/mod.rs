//! The host limits and the call deadline (OD-40, `hbs_cli.md` 5).

use std::time::Duration;

use hbs_cli::{
    CALL_DEADLINE_MS, HostLimits, LOG_LINES_MAX, STREAM_BUDGET, STREAM_CREDIT, TYPE_INPUTS_MAX,
};

#[test]
fn the_product_constants_have_the_values_of_the_decision() {
    assert_eq!(CALL_DEADLINE_MS, 5000);
    assert_eq!(HostLimits::PRODUCT.sim_reply, Duration::from_secs(10));
    assert_eq!(HostLimits::PRODUCT.reap, Duration::from_secs(5));
}

/// The values of `hbs_cli.md` 20.10, 21.4 and 21.5, written again by hand. The slip they
/// catch: a value changed without the document. That the stream budget fits the `Flow` lane
/// and the receive queue of `hbs_rpc` (rule B8) is asserted at compile time in `limits.rs`.
#[test]
fn the_bounds_of_contract_50_have_the_values_of_the_document() {
    assert_eq!(STREAM_CREDIT, 1);
    assert_eq!(STREAM_BUDGET, 8);
    assert_eq!(LOG_LINES_MAX, 100);
    assert_eq!(TYPE_INPUTS_MAX, 32);
}

#[test]
fn the_reply_limit_is_above_the_call_deadline() {
    // An adapter that honours the deadline of a call answers before the host gives up on it.
    assert!(HostLimits::PRODUCT.sim_reply > Duration::from_millis(CALL_DEADLINE_MS));
}
