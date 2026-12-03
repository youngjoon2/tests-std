//! The shipped packs at startup: each initializes with its exact digest and refuses a wrong one,
//! one supervised case per pack (package LOAD-9, judgment J191). The five packs ran one after
//! another in one case before; under the load of other builds and tests the sum of the five
//! passed the case limit (30 s) although one run took 3.6 s on a quiet PC. A case now bounds
//! the copy and the two driver runs of one pack.
use super::*;

/// One pack copied beside a copy of the driver: the run with the pack's own digest answers with
/// the adapter and that digest and shuts down cleanly; the run with a wrong digest answers with
/// an error and no adapter, and an open after it is refused because initialize must be first.
fn initializes_with_its_digest_and_refuses_a_wrong_one(test: &str, family: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let layout = Layout::new(family);
    let mut process = layout.start();
    let answer = initialize(&mut process, &layout.hash);
    assert!(answer.contains(data("adapter_name")), "{family}: {answer}");
    assert!(answer.contains(&layout.hash));
    send(&mut process, 2, "shutdown", "{}");
    assert!(reply(&mut process, 2).contains(data("empty_result")));
    assert_eq!(process.finish().exit_code, Some(0));
    let mut process = layout.start();
    let answer = initialize(&mut process, &"a".repeat(64));
    assert!(answer.contains(data("has_error")), "{answer}");
    assert!(!answer.contains(data("has_adapter")));
    open(&mut process, &layout, "tunnel:EXAMPLE0001", "");
    assert!(reply(&mut process, 2).contains("initialize must be first"));
    assert_eq!(process.finish().exit_code, Some(0));
    layout.remove();
}

#[test]
fn ascii_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest() {
    initializes_with_its_digest_and_refuses_a_wrong_one(
        "runtime::shipped::ascii_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest",
        "ascii_relay",
    );
}

#[test]
fn hex_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest() {
    initializes_with_its_digest_and_refuses_a_wrong_one(
        "runtime::shipped::hex_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest",
        "hex_relay",
    );
}

#[test]
fn modbus_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest() {
    initializes_with_its_digest_and_refuses_a_wrong_one(
        "runtime::shipped::modbus_relay_initializes_with_exact_bytes_and_rejects_a_wrong_digest",
        "modbus_relay",
    );
}

#[test]
fn scpi_supply_initializes_with_exact_bytes_and_rejects_a_wrong_digest() {
    initializes_with_its_digest_and_refuses_a_wrong_one(
        "runtime::shipped::scpi_supply_initializes_with_exact_bytes_and_rejects_a_wrong_digest",
        "scpi_supply",
    );
}

#[test]
fn demo_initializes_with_exact_bytes_and_rejects_a_wrong_digest() {
    initializes_with_its_digest_and_refuses_a_wrong_one(
        "runtime::shipped::demo_initializes_with_exact_bytes_and_rejects_a_wrong_digest",
        "demo",
    );
}
