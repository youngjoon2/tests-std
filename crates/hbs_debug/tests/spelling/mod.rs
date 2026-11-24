//! The code spellings of section 5: each enum's `ALL` holds every value once in declaration
//! order with the listed spelling, no two spellings of an enum are the same, the operations do
//! not share a spelling with a reason, and every spelling has the one shape.

use std::collections::HashSet;

use hbs_debug::{Arrival, LiveState, NotSettable, Operation, ReplayRow, Request, Unavailable};

/// The spellings of `all`, in its order.
fn spellings<T: Copy>(all: &[T], as_str: fn(T) -> &'static str) -> Vec<&'static str> {
    all.iter().copied().map(as_str).collect()
}

/// The six operations have the spellings of 5.1, in this order, and `ALL` is in the order of the
/// discriminants. A changed spelling, a reordered `ALL` or a variant left out fails here; the
/// `match` fails to compile when a variant is added.
#[test]
fn operations_have_their_spellings_in_order() {
    let place = |operation: Operation| match operation {
        Operation::Continue => 0,
        Operation::StepOver => 1,
        Operation::StepIn => 2,
        Operation::StepOut => 3,
        Operation::Pause => 4,
        Operation::Stop => 5,
    };
    assert_eq!(
        spellings(Operation::ALL, Operation::as_str),
        [
            "continue",
            "step-over",
            "step-in",
            "step-out",
            "pause",
            "stop"
        ]
    );
    for (at, operation) in Operation::ALL.iter().enumerate() {
        assert_eq!(
            (place(*operation), *operation as usize),
            (at, at),
            "{operation:?}"
        );
    }
}

/// The reasons have the spellings of 5.2, in this order.
#[test]
fn reasons_have_their_spellings_in_order() {
    let place = |why: Unavailable| match why {
        Unavailable::NothingRunning => 0,
        Unavailable::PlanEnd => 1,
        Unavailable::Stale => 2,
        Unavailable::RoundsUnknown => 3,
        Unavailable::AlreadyEnded => 4,
        Unavailable::NotHalted => 5,
        Unavailable::AlreadyHalted => 6,
        Unavailable::StopRequested => 7,
        Unavailable::StateUnknown => 8,
        Unavailable::StopAlreadyRequested => 9,
    };
    assert_eq!(
        spellings(Unavailable::ALL, Unavailable::as_str),
        [
            "nothing-running",
            "plan-end",
            "stale",
            "rounds-unknown",
            "already-ended",
            "not-halted",
            "already-halted",
            "stop-requested",
            "state-unknown",
            "stop-already-requested",
        ]
    );
    for (at, why) in Unavailable::ALL.iter().enumerate() {
        assert_eq!((place(*why), *why as usize), (at, at), "{why:?}");
    }
}

/// The rows of the replay table, the arrivals, the rows of the live table, the requests and the
/// reasons a breakpoint cannot be set have the spellings of 5.3 and 5.6, in this order.
#[test]
fn rows_arrivals_states_requests_and_breakpoint_reasons_have_their_spellings_in_order() {
    let row = |row: ReplayRow| match row {
        ReplayRow::Line => 0,
        ReplayRow::Scope => 1,
        ReplayRow::End => 2,
        ReplayRow::Stale => 3,
        ReplayRow::Stopped => 4,
    };
    let arrival = |arrival: Arrival| match arrival {
        Arrival::NextBreakpoint => 0,
        Arrival::PastLine => 1,
        Arrival::Inside => 2,
        Arrival::PastFrame => 3,
        Arrival::EndReplay => 4,
    };
    let state = |state: LiveState| match state {
        LiveState::Running => 0,
        LiveState::AtBreakpoint => 1,
        LiveState::Paused => 2,
        LiveState::AtFailure => 3,
        LiveState::StopRequested => 4,
        LiveState::Ended => 5,
        LiveState::Unknown => 6,
        LiveState::SkippingCleanup => 7,
    };
    let request = |request: Request| match request {
        Request::Continue => 0,
        Request::StepOver => 1,
        Request::StepIn => 2,
        Request::StepOut => 3,
        Request::Pause => 4,
        Request::Stop => 5,
        Request::StopSkippingCleanup => 6,
    };
    let unsettable = |why: NotSettable| match why {
        NotSettable::NotInPlan => 0,
        NotSettable::NotSelected => 1,
        NotSettable::Watch => 2,
        NotSettable::EmptyBlock => 3,
    };
    assert_eq!(
        spellings(ReplayRow::ALL, ReplayRow::as_str),
        ["line", "scope", "end", "stale", "stopped"]
    );
    assert_eq!(
        spellings(Arrival::ALL, Arrival::as_str),
        [
            "next-breakpoint",
            "past-line",
            "inside",
            "past-frame",
            "end-replay"
        ]
    );
    assert_eq!(
        spellings(LiveState::ALL, LiveState::as_str),
        [
            "running",
            "at-breakpoint",
            "paused",
            "at-failure",
            "stop-requested",
            "ended",
            "unknown",
            "skipping-cleanup",
        ]
    );
    assert_eq!(
        spellings(Request::ALL, Request::as_str),
        [
            "continue",
            "step-over",
            "step-in",
            "step-out",
            "pause",
            "stop",
            "stop-skipping-cleanup",
        ]
    );
    assert_eq!(
        spellings(NotSettable::ALL, NotSettable::as_str),
        ["not-in-plan", "not-selected", "watch", "empty-block"]
    );
    for (at, value) in ReplayRow::ALL.iter().enumerate() {
        assert_eq!((row(*value), *value as usize), (at, at), "{value:?}");
    }
    for (at, value) in Arrival::ALL.iter().enumerate() {
        assert_eq!((arrival(*value), *value as usize), (at, at), "{value:?}");
    }
    for (at, value) in LiveState::ALL.iter().enumerate() {
        assert_eq!((state(*value), *value as usize), (at, at), "{value:?}");
    }
    for (at, value) in Request::ALL.iter().enumerate() {
        assert_eq!((request(*value), *value as usize), (at, at), "{value:?}");
    }
    for (at, value) in NotSettable::ALL.iter().enumerate() {
        assert_eq!((unsettable(*value), *value as usize), (at, at), "{value:?}");
    }
}

/// No two values of one enum share a spelling, and the operations share none with the reasons
/// (`hbs_debug.md` 7, guarantee 1). A reason respelled as `stop`, or two reasons spelled alike,
/// fails here.
#[test]
fn spellings_do_not_overlap() {
    let lists: [(&str, Vec<&str>); 7] = [
        ("Operation", spellings(Operation::ALL, Operation::as_str)),
        (
            "Unavailable",
            spellings(Unavailable::ALL, Unavailable::as_str),
        ),
        (
            "NotSettable",
            spellings(NotSettable::ALL, NotSettable::as_str),
        ),
        ("ReplayRow", spellings(ReplayRow::ALL, ReplayRow::as_str)),
        ("Arrival", spellings(Arrival::ALL, Arrival::as_str)),
        ("LiveState", spellings(LiveState::ALL, LiveState::as_str)),
        ("Request", spellings(Request::ALL, Request::as_str)),
    ];
    for (name, list) in &lists {
        let unique: HashSet<&str> = list.iter().copied().collect();
        assert_eq!(unique.len(), list.len(), "{name}: {list:?}");
    }
    let operations: HashSet<&str> = lists[0].1.iter().copied().collect();
    let reasons: HashSet<&str> = lists[1].1.iter().chain(&lists[2].1).copied().collect();
    assert_eq!(
        reasons.len(),
        lists[1].1.len() + lists[2].1.len(),
        "a reason of a manipulation and a reason of a breakpoint share a spelling"
    );
    let shared: Vec<&&str> = operations.intersection(&reasons).collect();
    assert!(shared.is_empty(), "operations and reasons share {shared:?}");
}

/// Every spelling is lowercase ASCII words joined by single hyphens (`hbs_debug.md` 5.6).
#[test]
fn every_spelling_is_lowercase_words_joined_by_hyphens() {
    let all: Vec<&str> = [
        spellings(Operation::ALL, Operation::as_str),
        spellings(Unavailable::ALL, Unavailable::as_str),
        spellings(NotSettable::ALL, NotSettable::as_str),
        spellings(ReplayRow::ALL, ReplayRow::as_str),
        spellings(Arrival::ALL, Arrival::as_str),
        spellings(LiveState::ALL, LiveState::as_str),
        spellings(Request::ALL, Request::as_str),
    ]
    .concat();
    for spelling in all {
        let words_ok = spelling
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
        assert!(words_ok, "{spelling:?}");
    }
}
