//! The host limits and the call deadline (OD-40, `hbs_cli.md` 5).

use std::time::Duration;

use hbs_cli::{CALL_DEADLINE_MS, HostLimits};

#[test]
fn the_product_constants_have_the_values_of_the_decision() {
    assert_eq!(CALL_DEADLINE_MS, 5000);
    assert_eq!(HostLimits::PRODUCT.sim_reply, Duration::from_secs(10));
    assert_eq!(HostLimits::PRODUCT.reap, Duration::from_secs(5));
}

#[test]
fn the_reply_limit_is_above_the_call_deadline() {
    // An adapter that honours the deadline of a call answers before the host gives up on it.
    assert!(HostLimits::PRODUCT.sim_reply > Duration::from_millis(CALL_DEADLINE_MS));
}
