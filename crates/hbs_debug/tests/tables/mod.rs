//! The data of the two tables (`hbs_debug.md` 5.4, 5.5 and 7): every row times every operation
//! exactly once, in the order the lookup reads, and the rules of ux 7.1 and of appendix 3's
//! S3-N7 draft 2 hold in them.

use hbs_debug::{
    Arrival, LIVE_TABLE, LiveCell, LiveState, Operation, REPLAY_TABLE, ReplayCell, ReplayRow,
    Request, Unavailable, live_cell, replay_cell,
};

/// The replay table holds every row times every operation once, row by row in the order of
/// `ReplayRow::ALL` and within a row in the order of `Operation::ALL`, and `replay_cell` reads
/// that cell. Two swapped entries, a row written twice or a lookup that reads another place
/// fails here.
#[test]
fn the_replay_table_covers_every_cell_once_in_order() {
    assert_eq!(
        REPLAY_TABLE.len(),
        ReplayRow::ALL.len() * Operation::ALL.len()
    );
    for (r, row) in ReplayRow::ALL.iter().enumerate() {
        for (o, operation) in Operation::ALL.iter().enumerate() {
            let entry = REPLAY_TABLE[r * Operation::ALL.len() + o];
            assert_eq!((entry.row, entry.operation), (*row, *operation));
            let found = REPLAY_TABLE
                .iter()
                .filter(|entry| entry.row == *row && entry.operation == *operation)
                .count();
            assert_eq!(found, 1, "{row:?} {operation:?}");
            assert_eq!(
                replay_cell(*row, *operation),
                entry.cell,
                "{row:?} {operation:?}"
            );
        }
    }
}

/// The live table holds every state times every operation once, in the order of
/// `LiveState::ALL` then `Operation::ALL`, and `live_cell` reads that cell.
#[test]
fn the_live_table_covers_every_cell_once_in_order() {
    assert_eq!(
        LIVE_TABLE.len(),
        LiveState::ALL.len() * Operation::ALL.len()
    );
    for (s, state) in LiveState::ALL.iter().enumerate() {
        for (o, operation) in Operation::ALL.iter().enumerate() {
            let entry = LIVE_TABLE[s * Operation::ALL.len() + o];
            assert_eq!((entry.state, entry.operation), (*state, *operation));
            let found = LIVE_TABLE
                .iter()
                .filter(|entry| entry.state == *state && entry.operation == *operation)
                .count();
            assert_eq!(found, 1, "{state:?} {operation:?}");
            assert_eq!(
                live_cell(*state, *operation),
                entry.cell,
                "{state:?} {operation:?}"
            );
        }
    }
}

const STEPS: [Operation; 3] = [Operation::StepOver, Operation::StepIn, Operation::StepOut];
const HALTS: [LiveState; 3] = [
    LiveState::AtBreakpoint,
    LiveState::Paused,
    LiveState::AtFailure,
];

/// The request of a manipulation that is not a stop is the request of that manipulation.
fn request_of(operation: Operation) -> Request {
    match operation {
        Operation::Continue => Request::Continue,
        Operation::StepOver => Request::StepOver,
        Operation::StepIn => Request::StepIn,
        Operation::StepOut => Request::StepOut,
        Operation::Pause => Request::Pause,
        Operation::Stop => Request::Stop,
    }
}

/// A step is sent only from a halt, and never while running (ux 7.1: "step 키는 정지 중에만
/// 동작한다. 진행 중에는 step을 보내지 않는다"). A step request in `running` fails here.
#[test]
fn steps_are_sent_only_from_a_halt() {
    for state in LiveState::ALL {
        for operation in STEPS {
            let cell = live_cell(*state, operation);
            if HALTS.contains(state) {
                assert_eq!(
                    cell,
                    LiveCell::Send(request_of(operation)),
                    "{state:?} {operation:?}"
                );
            } else {
                assert!(
                    matches!(cell, LiveCell::Unavailable(_)),
                    "{state:?} {operation:?}: {cell:?}"
                );
            }
        }
    }
    for operation in STEPS {
        assert_eq!(
            live_cell(LiveState::Running, operation),
            LiveCell::Unavailable(Unavailable::NotHalted)
        );
    }
}

/// Continue is sent from a halt only and Pause while running only; a halt answers
/// `already-halted` to Pause.
#[test]
fn continue_is_sent_from_a_halt_and_pause_while_running() {
    for state in LiveState::ALL {
        let resumes = live_cell(*state, Operation::Continue);
        let halts = live_cell(*state, Operation::Pause);
        assert_eq!(
            resumes == LiveCell::Send(Request::Continue),
            HALTS.contains(state),
            "{state:?} continue: {resumes:?}"
        );
        assert_eq!(
            halts == LiveCell::Send(Request::Pause),
            *state == LiveState::Running,
            "{state:?} pause: {halts:?}"
        );
        if HALTS.contains(state) {
            assert_eq!(halts, LiveCell::Unavailable(Unavailable::AlreadyHalted));
        }
    }
}

/// Stop can always be done but in an ended run, where it answers `already-ended` and is not
/// dropped (S3-C decisions 8.6), and once the engine accepted the second stop, where it answers
/// `stop-already-requested` (decisions 93.3). The second stop, a stop while a stop is requested,
/// skips cleanup (ux 7). A table that refuses Stop in `unknown`, answers nothing in `ended`, or
/// offers a stop in `skipping-cleanup`, fails.
#[test]
fn stop_is_sent_in_every_state_but_an_ended_run_and_after_the_second_stop() {
    for state in LiveState::ALL {
        let cell = live_cell(*state, Operation::Stop);
        let expected = match state {
            LiveState::Ended => LiveCell::Unavailable(Unavailable::AlreadyEnded),
            LiveState::SkippingCleanup => LiveCell::Unavailable(Unavailable::StopAlreadyRequested),
            LiveState::StopRequested => LiveCell::Send(Request::StopSkippingCleanup),
            _ => LiveCell::Send(Request::Stop),
        };
        assert_eq!(cell, expected, "{state:?}");
    }
}

/// When the state is not known, nothing but Stop is done (appendix 3, S3-N7 draft 2).
#[test]
fn an_unknown_state_allows_only_stop() {
    for operation in Operation::ALL {
        let cell = live_cell(LiveState::Unknown, *operation);
        if *operation == Operation::Stop {
            assert_eq!(cell, LiveCell::Send(Request::Stop));
        } else {
            assert_eq!(
                cell,
                LiveCell::Unavailable(Unavailable::StateUnknown),
                "{operation:?}"
            );
        }
    }
}

/// While a stop is requested, nothing but the second stop is done, and after the second stop
/// nothing is; an ended run does nothing.
#[test]
fn a_requested_stop_and_an_ended_run_refuse_the_rest() {
    for operation in Operation::ALL {
        if *operation != Operation::Stop {
            for state in [LiveState::StopRequested, LiveState::SkippingCleanup] {
                assert_eq!(
                    live_cell(state, *operation),
                    LiveCell::Unavailable(Unavailable::StopRequested),
                    "{state:?} {operation:?}"
                );
            }
        }
        assert_eq!(
            live_cell(LiveState::Ended, *operation),
            LiveCell::Unavailable(Unavailable::AlreadyEnded),
            "{operation:?}"
        );
    }
}

/// Every request of the live table is the request of its own manipulation, but the second stop.
/// A table that sends `step-in` for Step Over fails here.
#[test]
fn a_request_is_the_one_of_its_manipulation() {
    for entry in LIVE_TABLE {
        if let LiveCell::Send(request) = entry.cell {
            if request != Request::StopSkippingCleanup {
                assert_eq!(request, request_of(entry.operation), "{entry:?}");
            } else {
                assert_eq!(
                    (entry.state, entry.operation),
                    (LiveState::StopRequested, Operation::Stop)
                );
            }
        }
    }
}

/// In a stale replay only Stop is done (S3-N7 draft 4); a stopped replay does nothing; at the
/// end of the plan the moves answer `plan-end` and Stop ends the replay (S3-N7 draft 1).
#[test]
fn a_stale_a_stopped_and_an_ended_replay_answer_by_the_rules() {
    for operation in Operation::ALL {
        let stale = replay_cell(ReplayRow::Stale, *operation);
        let stopped = replay_cell(ReplayRow::Stopped, *operation);
        let end = replay_cell(ReplayRow::End, *operation);
        assert_eq!(
            stopped,
            ReplayCell::Unavailable(Unavailable::AlreadyEnded),
            "{operation:?}"
        );
        match operation {
            Operation::Stop => {
                assert_eq!(stale, ReplayCell::Arrive(Arrival::EndReplay));
                assert_eq!(end, ReplayCell::Arrive(Arrival::EndReplay));
            }
            Operation::Pause => {
                assert_eq!(stale, ReplayCell::Unavailable(Unavailable::Stale));
                assert_eq!(end, ReplayCell::Unavailable(Unavailable::NothingRunning));
            }
            _ => {
                assert_eq!(
                    stale,
                    ReplayCell::Unavailable(Unavailable::Stale),
                    "{operation:?}"
                );
                assert_eq!(
                    end,
                    ReplayCell::Unavailable(Unavailable::PlanEnd),
                    "{operation:?}"
                );
            }
        }
    }
}

/// Pause is never done in a replay, and Stop ends every replay that has not ended.
#[test]
fn a_replay_never_pauses_and_stop_ends_it() {
    for row in ReplayRow::ALL {
        let pause = replay_cell(*row, Operation::Pause);
        assert!(
            matches!(pause, ReplayCell::Unavailable(_)),
            "{row:?}: {pause:?}"
        );
        let stop = replay_cell(*row, Operation::Stop);
        if *row != ReplayRow::Stopped {
            assert_eq!(stop, ReplayCell::Arrive(Arrival::EndReplay), "{row:?}");
        }
    }
}

/// At a place the moves arrive by design 8: Continue at the next breakpoint, Step Over past the
/// line, Step Out past the frame, and Step In inside a `step` or `call` but past a plain line.
/// A table where Step In enters a plain line, or Step Over enters a scope, fails here.
#[test]
fn the_moves_at_a_place_arrive_by_design_8() {
    for row in [ReplayRow::Line, ReplayRow::Scope] {
        assert_eq!(
            replay_cell(row, Operation::Continue),
            ReplayCell::Arrive(Arrival::NextBreakpoint)
        );
        assert_eq!(
            replay_cell(row, Operation::StepOver),
            ReplayCell::Arrive(Arrival::PastLine)
        );
        assert_eq!(
            replay_cell(row, Operation::StepOut),
            ReplayCell::Arrive(Arrival::PastFrame)
        );
    }
    assert_eq!(
        replay_cell(ReplayRow::Line, Operation::StepIn),
        ReplayCell::Arrive(Arrival::PastLine)
    );
    assert_eq!(
        replay_cell(ReplayRow::Scope, Operation::StepIn),
        ReplayCell::Arrive(Arrival::Inside)
    );
}

/// The reasons of the replay table are those of a replay and the reasons of the live table those
/// of a run; `rounds-unknown` is in no cell (it is an answer of an arrival rule, 5.3), and every
/// other reason and every arrival is in some cell, so that no spelling is left unused.
#[test]
fn every_reason_and_arrival_has_its_table() {
    let replay_only = [
        Unavailable::NothingRunning,
        Unavailable::PlanEnd,
        Unavailable::Stale,
    ];
    let live_only = [
        Unavailable::NotHalted,
        Unavailable::AlreadyHalted,
        Unavailable::StopRequested,
        Unavailable::StateUnknown,
        Unavailable::StopAlreadyRequested,
    ];
    let in_replay = |why: Unavailable| {
        REPLAY_TABLE
            .iter()
            .any(|entry| entry.cell == ReplayCell::Unavailable(why))
    };
    let in_live = |why: Unavailable| {
        LIVE_TABLE
            .iter()
            .any(|entry| entry.cell == LiveCell::Unavailable(why))
    };
    for why in Unavailable::ALL {
        let expected = match why {
            Unavailable::RoundsUnknown => (false, false),
            Unavailable::AlreadyEnded => (true, true),
            _ if replay_only.contains(why) => (true, false),
            _ if live_only.contains(why) => (false, true),
            _ => panic!("{why:?} has no table in this test"),
        };
        assert_eq!((in_replay(*why), in_live(*why)), expected, "{why:?}");
    }
    for arrival in Arrival::ALL {
        assert!(
            REPLAY_TABLE
                .iter()
                .any(|entry| entry.cell == ReplayCell::Arrive(*arrival)),
            "{arrival:?}"
        );
    }
    for request in Request::ALL {
        assert!(
            LIVE_TABLE
                .iter()
                .any(|entry| entry.cell == LiveCell::Send(*request)),
            "{request:?}"
        );
    }
}
