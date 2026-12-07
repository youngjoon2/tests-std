//! The traits the contract lists for each type, the signatures of the calls, and the fields of
//! the values (`hbs_debug.md` 2). This module fails to compile when a trait is taken away, a
//! signature changes or a field is renamed or retyped.

use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

use hbs_debug::{
    Arrival, Basis, BasisChange, BlockHead, Breakpoint, Breakpoints, ControlRequest, DebugDocument,
    DebugError, Freshness, GuardToken, HeadOf, LIVE_TABLE, LineMapping, Live, LiveCell, LiveEntry,
    LiveInput, LiveState, Location, NotSettable, Operation, Position, PositionClock,
    PositionSource, REPLAY_TABLE, Replay, ReplayCell, ReplayEntry, ReplayOutcome, ReplayRow,
    Request, Resolution, RunState, StateReport, Unavailable, live_cell, reattach, replay_cell,
    resolve_breakpoints,
};
use hbs_plan::RunnablePlan;
use hbs_schema::{ClockName, Source, StepRef};
use hbs_text::LineId;

use crate::support::{line_ids, plans, revision};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn cloned<T: Clone + Debug>() {}

#[test]
fn every_value_type_is_a_comparable_value() {
    value::<Breakpoint>();
    value::<Breakpoints>();
    value::<HeadOf>();
    value::<BlockHead>();
    value::<Resolution>();
    value::<NotSettable>();
    value::<LineMapping>();
    value::<PositionSource>();
    value::<PositionClock>();
    value::<Location>();
    value::<Freshness>();
    value::<Position>();
    value::<Basis>();
    value::<BasisChange>();
    value::<Operation>();
    value::<Unavailable>();
    value::<ReplayRow>();
    value::<Arrival>();
    value::<ReplayCell>();
    value::<ReplayEntry>();
    value::<LiveState>();
    value::<Request>();
    value::<LiveCell>();
    value::<LiveEntry>();
    value::<ReplayOutcome>();
    value::<GuardToken>();
    value::<RunState>();
    value::<StateReport>();
    value::<LiveInput>();
    value::<ControlRequest>();
    value::<DebugError>();
}

#[test]
fn the_small_values_are_copied_and_the_labels_hashed() {
    copied::<Breakpoint>();
    copied::<HeadOf>();
    copied::<BlockHead>();
    copied::<NotSettable>();
    copied::<PositionSource>();
    copied::<PositionClock>();
    copied::<Freshness>();
    copied::<BasisChange>();
    copied::<Operation>();
    copied::<Unavailable>();
    copied::<ReplayRow>();
    copied::<Arrival>();
    copied::<ReplayCell>();
    copied::<ReplayEntry>();
    copied::<LiveState>();
    copied::<Request>();
    copied::<LiveCell>();
    copied::<LiveEntry>();
    copied::<GuardToken>();
    copied::<RunState>();
    copied::<ControlRequest>();
    copied::<DebugDocument<'static>>();
    hashed::<Breakpoint>();
    hashed::<HeadOf>();
    hashed::<BlockHead>();
    hashed::<NotSettable>();
    hashed::<PositionSource>();
    hashed::<PositionClock>();
    hashed::<Freshness>();
    hashed::<Operation>();
    hashed::<Unavailable>();
    hashed::<ReplayRow>();
    hashed::<Arrival>();
    hashed::<LiveState>();
    hashed::<Request>();
    hashed::<GuardToken>();
    hashed::<RunState>();
}

#[test]
fn the_sessions_and_the_document_view_are_cloned_and_shown() {
    cloned::<Replay>();
    cloned::<Live>();
    cloned::<DebugDocument<'static>>();
}

/// The answer of `resolve_breakpoints`.
type Resolved = Result<Vec<(Breakpoint, Resolution)>, DebugError>;
/// The answer of `Replay::start`.
type Opened = Result<Replay, DebugError>;

/// The free functions and the two tables have their listed signatures and types.
#[test]
fn the_functions_and_tables_have_their_listed_signatures() {
    let _: fn(&RunnablePlan, &DebugDocument<'_>) -> Resolved = resolve_breakpoints;
    let _: fn(&Breakpoints, &LineMapping) -> Result<Breakpoints, DebugError> = reattach;
    let _: fn(ReplayRow, Operation) -> ReplayCell = replay_cell;
    let _: fn(LiveState, Operation) -> LiveCell = live_cell;
    let _: &[ReplayEntry; 30] = &REPLAY_TABLE;
    let _: &[LiveEntry; 48] = &LIVE_TABLE;
    let _: &[Operation] = Operation::ALL;
    let _: fn(Operation) -> &'static str = Operation::as_str;
    let _: fn(&Breakpoints) -> &[Breakpoint] = Breakpoints::entries;
    let _: fn(&Breakpoints, LineId) -> bool = Breakpoints::contains;
    let _: fn(&mut Breakpoints, LineId) -> bool = Breakpoints::set;
    let _: fn(&mut Breakpoints, LineId) -> bool = Breakpoints::clear;
    let _: fn(&mut Breakpoints, usize) -> Option<Breakpoint> = Breakpoints::remove;
    let _: fn(&Breakpoints, LineId) -> bool = Breakpoints::is_on;
    let _: fn(&mut Breakpoints, LineId, bool) -> bool = Breakpoints::set_enabled;
}

/// The replay and the mirror have their listed signatures.
#[test]
fn the_sessions_have_their_listed_signatures() {
    let _: fn(Arc<RunnablePlan>, Basis, &[DebugDocument<'_>]) -> Opened = Replay::start;
    let _: fn(Arc<RunnablePlan>, Basis, &[StepRef]) -> Opened = Replay::start_at_nodes;
    let _: fn(&Replay) -> Position = Replay::position;
    let _: fn(&Replay) -> ReplayRow = Replay::row;
    let _: fn(&Replay, Operation) -> Result<(), Unavailable> = Replay::availability;
    let _: fn(&mut Replay, Operation) -> ReplayOutcome = Replay::execute;
    let _: fn(&mut Replay, BasisChange) -> Freshness = Replay::observe_basis;
    let _: fn(Arc<RunnablePlan>, Basis, Source, ClockName) -> Result<Live, DebugError> =
        Live::start;
    let _: fn(&mut Live, LiveInput) = Live::observe;
    let _: fn(&Live) -> LiveState = Live::state;
    let _: fn(&Live) -> Option<GuardToken> = Live::token;
    let _: fn(&Live) -> Option<&str> = Live::unread;
    let _: fn(&Live) -> Position = Live::position;
    let _: fn(&Live, Operation) -> Result<ControlRequest, Unavailable> = Live::request;
    let _: fn(&mut Live, BasisChange) -> Freshness = Live::observe_basis;
}

/// A guard token gives back the raw value it was made with, also at compile time. A token that
/// loses or changes its value fails here.
#[test]
fn a_guard_token_keeps_its_raw_value() {
    const MADE: GuardToken = GuardToken::new(7);
    const RAW: u64 = MADE.raw();
    assert_eq!(RAW, 7);
    for raw in [0, 1, u64::MAX] {
        assert_eq!(GuardToken::new(raw).raw(), raw);
    }
    assert_ne!(GuardToken::new(1), GuardToken::new(2));
}

/// The values carry their listed fields, with their listed types.
#[test]
fn the_values_carry_their_listed_fields() {
    let ids = line_ids(2);
    let step: StepRef = match plans().first() {
        Some((_, plan)) => match plan.plan().tests().first() {
            Some(test) => test.step.clone(),
            None => panic!("the first stage-2 plan has a test"),
        },
        None => panic!("there are stage-2 plans"),
    };
    let head = BlockHead {
        line: ids[0],
        of: HeadOf::TestSetup { test: 1_u32 },
    };
    let set = Breakpoints::new();
    let heads = [head];
    let document = DebugDocument {
        file: 0_u32,
        breakpoints: &set,
        heads: &heads,
    };
    assert_eq!((document.file, document.heads.len()), (0, 1));
    let position = Position {
        source: PositionSource::PlanReplay,
        location: Location::Before(step.clone()),
        clock: PositionClock::Plan,
        freshness: Freshness::Current,
    };
    let run = Position {
        source: PositionSource::Simulated,
        location: Location::Unplaced(step.clone()),
        clock: PositionClock::Run(ClockName::Virtual),
        freshness: Freshness::Stale,
    };
    assert_ne!(position, run);
    for location in [Location::End, Location::NotKnown] {
        assert_ne!(location, Location::Before(step.clone()));
    }
    let resolutions = [
        Resolution::At {
            nodes: vec![step.clone()],
        },
        Resolution::Moved {
            to: ids[1],
            nodes: vec![step.clone()],
        },
        Resolution::NotSettable(NotSettable::NotInPlan),
        Resolution::Lost,
        Resolution::Off,
    ];
    assert_eq!(resolutions.len(), 5);
    let mapping = LineMapping {
        links: vec![(ids[0], Some(ids[1])), (ids[1], None)],
    };
    assert_eq!(mapping.links.len(), 2);
    let basis = Basis {
        documents: vec![(0_u32, revision())],
    };
    let change = BasisChange::Document {
        file: 0_u32,
        revision: basis.documents[0].1,
    };
    assert_ne!(change, BasisChange::Input);
    let report = StateReport {
        state: RunState::AtBreakpoint,
        token: Some(GuardToken::new(3)),
        at: Some(step.clone()),
    };
    let inputs = [
        LiveInput::State(report),
        LiveInput::NotUnderstood {
            raw: "state=?".to_owned(),
        },
        LiveInput::SecondStopAccepted,
    ];
    assert_ne!(inputs[0], inputs[1]);
    assert_ne!(inputs[1], inputs[2]);
    let request = ControlRequest {
        request: Request::StopSkippingCleanup,
        token: None,
    };
    assert_eq!(request.token, None);
    let outcomes = [
        ReplayOutcome::Moved {
            hit: vec![(0_u32, ids[0])],
        },
        ReplayOutcome::Stopped,
        ReplayOutcome::Unavailable(Unavailable::RoundsUnknown),
    ];
    assert_eq!(outcomes.len(), 3);
    let errors = [
        DebugError::NoSuchFile { file: 9_u32 },
        DebugError::FileTwice { file: 0_u32 },
        DebugError::LineTwice { line: ids[0] },
        DebugError::UnknownNode { node: step },
    ];
    assert_eq!(errors.len(), 4);
}
