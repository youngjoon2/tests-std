#![allow(clippy::unwrap_used, clippy::expect_used)]
// The shared fixture also exports a context document used by other suites.
#[allow(dead_code)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_doc::{Document, Uncertainty};
use hbs_plan::{Outcome, Reason, ResourceState, calculate_relations};

#[test]
fn registered_key_assumptions_survive_decoded_quoted_values() {
    // HC-194/195 (T015 r2 manager decision), HC-150: compare the decoded value,
    // and expose the registered assumptions rather than task-local candidate IDs.
    let source = format!(
        "{}1,1,FakeBegin,\"token=\"\"FAKE-X\"\"\",0,start\n2,1,FakeEnd,token=FAKE-X,0,stop\n",
        fixture::HEADER
    );
    let result = calculate_relations(&Document::from_text(&source), Some(&fixture::snapshot()));
    let link = &result.resources[0];
    assert_eq!(link.key.value().map(String::as_str), Some("FAKE-X"));
    assert_eq!(link.state.value(), Some(&ResourceState::ClosedCandidate));
    for fact in [&link.key.basis, &link.state.basis] {
        assert!(fact.assumptions.contains(&"HC-194"));
        assert!(fact.assumptions.contains(&"HC-195"));
        assert!(fact.assumptions.iter().all(|id| !id.starts_with("T015-")));
    }
}

#[test]
fn resource_keys_do_not_normalize_unicode_or_accept_surrounding_notation_space() {
    // HC-195: composed/decomposed strings stay distinct; HC-150's unresolved
    // surrounding notation space is not trimmed into a comparable key.
    let source = format!(
        "{}1,1,FakeBegin,token=FAKE-é,0,start\n2,1,FakeEnd,token=FAKE-e\u{301},0,stop\n3,1,FakeEnd,token= FAKE-é,0,unknown\n",
        fixture::HEADER
    );
    let result = calculate_relations(&Document::from_text(&source), Some(&fixture::snapshot()));
    assert_eq!(
        result.events[0].key.value().map(String::as_str),
        Some("FAKE-é")
    );
    assert_eq!(
        result.events[1].key.value().map(String::as_str),
        Some("FAKE-e\u{301}")
    );
    assert!(result.resources[0].stop.is_none());
    assert!(result.resources[1].start.is_none());
    assert!(matches!(
        &result.events[2].key.outcome,
        Outcome::Undetermined(issues)
            if issues.iter().any(|issue| issue.reason == Reason::DocumentInput(Uncertainty::SurroundingWhitespace))
    ));
}
