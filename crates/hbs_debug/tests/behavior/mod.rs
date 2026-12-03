use std::sync::Arc;

use hbs_debug::*;
use hbs_plan::{PlanNode, PlanNodeKind, RunnablePlan};
use hbs_schema::{ClockName, ScopeSeg, Source, StepRef};

use crate::support::{plans, revision};

pub fn basis() -> Basis {
    Basis {
        documents: vec![(0, revision())],
    }
}

#[test]
fn observation_rows_unknown_paths_and_unselected_nodes_stay_unplaced() {
    let plan = hbs_plan::fixtures::runnable_suite();
    let PlanNodeKind::Invoke(action) = &plan.plan().tests()[0].body[1].kind else {
        panic!("hand action")
    };
    let mut refs = vec![action.windows[0].step.clone()];
    for entry in &action.windows[0].entries {
        match entry {
            hbs_plan::WindowEntry::Observer(observer) => refs.push(observer.step.clone()),
            hbs_plan::WindowEntry::Let(value) => refs.push(value.step.clone()),
            // ADR 0067: every line of an ordered expectation (the hand plan holds none).
            hbs_plan::WindowEntry::Ordered(ordered) => {
                refs.extend(ordered.lines.iter().map(|line| line.step.clone()));
            }
        }
    }
    let mut extra = step(&plan, 7, None);
    extra.path.push(ScopeSeg::Iter(1));
    refs.push(extra);
    let mut unknown = step(&plan, 7, None);
    unknown.line = 900;
    refs.push(unknown);
    let mut live = Live::start(
        Arc::new(plan.clone()),
        basis(),
        Source::Simulated,
        ClockName::Virtual,
    )
    .expect("hand plan");
    for at in refs {
        live.observe(LiveInput::State(StateReport {
            state: RunState::Running,
            token: None,
            at: Some(at.clone()),
        }));
        assert_eq!(live.position().location, Location::Unplaced(at));
    }
    let at = step(&plan, 17, None);
    let selected = plan.with_selected(vec![1]).expect("second test");
    let mut live = Live::start(
        Arc::new(selected),
        basis(),
        Source::Simulated,
        ClockName::Virtual,
    )
    .expect("hand plan");
    live.observe(LiveInput::State(StateReport {
        state: RunState::Running,
        token: None,
        at: Some(at.clone()),
    }));
    assert_eq!(live.position().location, Location::Unplaced(at));
}

pub fn node(nodes: &[PlanNode], line: u32) -> Option<&PlanNode> {
    for item in nodes {
        if item.step.line == line {
            return Some(item);
        }
        let children = match &item.kind {
            PlanNodeKind::Step(step) => &step.nodes,
            PlanNodeKind::Call(call) => &call.nodes,
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => nodes,
            _ => continue,
        };
        if let Some(found) = node(children, line) {
            return Some(found);
        }
    }
    None
}

pub fn step(plan: &RunnablePlan, line: u32, round: Option<u32>) -> StepRef {
    let found = plan
        .plan()
        .scopes()
        .iter()
        .find_map(|scope| node(&scope.setup, line).or_else(|| node(&scope.teardown, line)))
        .or_else(|| {
            plan.plan().tests().iter().find_map(|test| {
                node(&test.setup, line)
                    .or_else(|| node(&test.body, line))
                    .or_else(|| node(&test.teardown, line))
            })
        });
    let mut step = match found {
        Some(node) => node.step.clone(),
        None => panic!("hand fixture has no node on line {line}"),
    };
    if let Some(round) = round {
        step.path.insert(2, ScopeSeg::Iter(round));
    }
    step
}

pub fn replay(plan: &RunnablePlan) -> Replay {
    match Replay::start(Arc::new(plan.clone()), basis(), &[]) {
        Ok(replay) => replay,
        Err(error) => panic!("hand plan: {error:?}"),
    }
}

#[test]
fn the_million_cycle_fixture_stays_folded_when_stepping_and_leaving() {
    let plan = hbs_plan::fixtures::runnable_many_cycles();
    let mut replay = replay(&plan);
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 4, None))
    );
    for (line, round) in [(6, 1), (7, 1), (8, 1), (6, 2)] {
        assert_eq!(
            replay.execute(Operation::StepIn),
            ReplayOutcome::Moved { hit: vec![] }
        );
        assert_eq!(
            replay.position().location,
            Location::Before(step(&plan, line, Some(round)))
        );
    }
    let saved = replay.clone();
    assert_eq!(
        replay.execute(Operation::StepOut),
        ReplayOutcome::Moved { hit: vec![] }
    );
    assert_eq!(replay.position().location, Location::End);
    assert_eq!(
        saved.position().location,
        Location::Before(step(&plan, 6, Some(2)))
    );
}

pub fn reach(replay: &mut Replay, line: u32) {
    for _ in 0..100 {
        if matches!(replay.position().location, Location::Before(ref at) if at.line == line) {
            return;
        }
        assert!(matches!(
            replay.execute(Operation::StepIn),
            ReplayOutcome::Moved { .. }
        ));
    }
    panic!("did not reach fixture line {line}");
}

#[test]
fn every_replay_cell_moves_or_refuses_on_each_hand_plan() {
    for (name, plan) in plans() {
        let (line, scope, line_next, line_out, scope_over, scope_in, scope_out) = match name {
            "s1_boot" => (11, 10, 12, Some(14), (14, None), (11, None), None),
            "s3_cycle" => (18, 23, 19, None, (23, Some(2)), (24, Some(1)), None),
            "suite" => (7, 38, 8, Some(16), (41, None), (39, None), Some(11)),
            _ => panic!("fixture list changed"),
        };
        for &row in ReplayRow::ALL {
            for &operation in Operation::ALL {
                let mut replay = replay(&plan);
                reach(
                    &mut replay,
                    if row == ReplayRow::Scope { scope } else { line },
                );
                match row {
                    ReplayRow::End => {
                        replay.execute(Operation::Continue);
                    }
                    ReplayRow::Stale => {
                        replay.observe_basis(BasisChange::Input);
                    }
                    ReplayRow::Stopped => {
                        replay.execute(Operation::Stop);
                    }
                    _ => {}
                }
                assert_eq!(replay.row(), row, "{name}, {row:?}");
                let before = replay.position();
                let expected =
                    match (row, operation) {
                        (ReplayRow::Stopped, _) => Err(Unavailable::AlreadyEnded),
                        (ReplayRow::Stale, Operation::Stop) => Ok(None),
                        (ReplayRow::Stale, _) => Err(Unavailable::Stale),
                        (_, Operation::Pause) => Err(Unavailable::NothingRunning),
                        (_, Operation::Stop) => Ok(None),
                        (ReplayRow::End, _) => Err(Unavailable::PlanEnd),
                        (_, Operation::Continue) => Ok(Some(Location::End)),
                        (ReplayRow::Line, Operation::StepIn | Operation::StepOver) => {
                            Ok(Some(Location::Before(step(&plan, line_next, None))))
                        }
                        (ReplayRow::Line, Operation::StepOut) => {
                            Ok(Some(line_out.map_or(Location::End, |line| {
                                Location::Before(step(&plan, line, None))
                            })))
                        }
                        (ReplayRow::Scope, Operation::StepOver) => Ok(Some(Location::Before(
                            step(&plan, scope_over.0, scope_over.1),
                        ))),
                        (ReplayRow::Scope, Operation::StepIn) => {
                            Ok(Some(Location::Before(step(&plan, scope_in.0, scope_in.1))))
                        }
                        (ReplayRow::Scope, Operation::StepOut) => {
                            Ok(Some(scope_out.map_or(Location::End, |line| {
                                Location::Before(step(&plan, line, None))
                            })))
                        }
                    };
                assert_eq!(
                    replay.availability(operation),
                    expected.as_ref().map(|_| ()).map_err(|why| *why)
                );
                assert_eq!(replay.position(), before, "availability moved position");
                let outcome = replay.execute(operation);
                match expected {
                    Err(why) => {
                        assert_eq!(outcome, ReplayOutcome::Unavailable(why));
                        assert_eq!(replay.position(), before);
                    }
                    Ok(None) => {
                        assert_eq!(outcome, ReplayOutcome::Stopped);
                        assert_eq!(replay.row(), ReplayRow::Stopped);
                        assert_eq!(replay.position(), before);
                    }
                    Ok(Some(location)) => {
                        assert_eq!(outcome, ReplayOutcome::Moved { hit: vec![] });
                        assert_eq!(
                            replay.position().location,
                            location,
                            "{name}, {row:?}, {operation:?}"
                        );
                    }
                }
                assert_eq!(replay.position().source, PositionSource::PlanReplay);
                assert_eq!(replay.position().clock, PositionClock::Plan);
            }
        }
    }
}

#[test]
fn every_live_cell_uses_the_observed_state_and_token_only() {
    for (_, plan) in plans() {
        for &state in LiveState::ALL {
            for &operation in Operation::ALL {
                let mut live = Live::start(
                    Arc::new(plan.clone()),
                    basis(),
                    Source::Bench,
                    ClockName::Engine,
                )
                .expect("hand plan");
                let reported = match state {
                    LiveState::Running => Some(RunState::Running),
                    LiveState::AtBreakpoint => Some(RunState::AtBreakpoint),
                    LiveState::Paused => Some(RunState::Paused),
                    LiveState::AtFailure => Some(RunState::AtFailure),
                    LiveState::StopRequested | LiveState::SkippingCleanup => {
                        Some(RunState::StopRequested)
                    }
                    LiveState::Ended => Some(RunState::Ended),
                    LiveState::Unknown => None,
                };
                let token = reported.map(|_| GuardToken::new(19));
                if let Some(state) = reported {
                    live.observe(LiveInput::State(StateReport {
                        state,
                        token,
                        at: None,
                    }));
                }
                if state == LiveState::SkippingCleanup {
                    live.observe(LiveInput::SecondStopAccepted);
                }
                let request = match operation {
                    Operation::Continue => Request::Continue,
                    Operation::StepOver => Request::StepOver,
                    Operation::StepIn => Request::StepIn,
                    Operation::StepOut => Request::StepOut,
                    Operation::Pause => Request::Pause,
                    Operation::Stop => Request::Stop,
                };
                let expected = match state {
                    LiveState::Running
                        if !matches!(operation, Operation::Pause | Operation::Stop) =>
                    {
                        Err(Unavailable::NotHalted)
                    }
                    LiveState::AtBreakpoint | LiveState::Paused | LiveState::AtFailure
                        if operation == Operation::Pause =>
                    {
                        Err(Unavailable::AlreadyHalted)
                    }
                    LiveState::StopRequested if operation == Operation::Stop => {
                        Ok(Request::StopSkippingCleanup)
                    }
                    LiveState::StopRequested => Err(Unavailable::StopRequested),
                    LiveState::SkippingCleanup if operation == Operation::Stop => {
                        Err(Unavailable::StopAlreadyRequested)
                    }
                    LiveState::SkippingCleanup => Err(Unavailable::StopRequested),
                    LiveState::Ended => Err(Unavailable::AlreadyEnded),
                    LiveState::Unknown if operation != Operation::Stop => {
                        Err(Unavailable::StateUnknown)
                    }
                    _ => Ok(request),
                }
                .map(|request| ControlRequest { request, token });
                let before = live.position();
                assert_eq!(
                    live.request(operation),
                    expected,
                    "{state:?}, {operation:?}"
                );
                assert_eq!(live.request(operation), expected, "request changed state");
                assert_eq!(live.state(), state);
                assert_eq!(live.position(), before);
                live.observe_basis(BasisChange::Input);
                assert_eq!(
                    live.request(operation),
                    expected,
                    "freshness changed live table"
                );
            }
        }
    }
}

/// Once the engine accepted the second stop the mirror offers no stop and no other operation
/// until the run ends, whatever else is reported (S3-C decisions 93.3); before that the second
/// stop is offered once the mirror saw `stop-requested`. A mirror that forgets the acceptance on
/// the next report, offers the second stop again, or wakes an ended run, fails here.
#[test]
fn after_the_accepted_second_stop_no_stop_is_offered_until_the_run_ends() {
    let plan = hbs_plan::fixtures::runnable_suite();
    let start = || {
        Live::start(
            Arc::new(plan.clone()),
            basis(),
            Source::Simulated,
            ClockName::Virtual,
        )
        .expect("hand plan")
    };
    let report = |state, token: u64| {
        LiveInput::State(StateReport {
            state,
            token: Some(GuardToken::new(token)),
            at: None,
        })
    };
    let mut live = start();
    live.observe(report(RunState::StopRequested, 2));
    assert_eq!(
        live.request(Operation::Stop),
        Ok(ControlRequest {
            request: Request::StopSkippingCleanup,
            token: Some(GuardToken::new(2))
        })
    );
    live.observe(LiveInput::SecondStopAccepted);
    assert_eq!(live.state(), LiveState::SkippingCleanup);
    assert_eq!(live.token(), Some(GuardToken::new(2)));
    for (input, token) in [
        (report(RunState::StopRequested, 3), Some(3)),
        (report(RunState::Running, 4), Some(4)),
        (
            LiveInput::NotUnderstood {
                raw: "state:future(raw)".into(),
            },
            Some(4),
        ),
    ] {
        live.observe(input);
        assert_eq!(live.state(), LiveState::SkippingCleanup);
        assert_eq!(live.token(), token.map(GuardToken::new));
        assert_eq!(
            live.request(Operation::Stop),
            Err(Unavailable::StopAlreadyRequested)
        );
        assert_eq!(
            live.request(Operation::Continue),
            Err(Unavailable::StopRequested)
        );
    }
    assert_eq!(live.unread(), Some("state:future(raw)"));
    live.observe(report(RunState::Ended, 5));
    assert_eq!(live.state(), LiveState::Ended);
    assert_eq!(
        live.request(Operation::Stop),
        Err(Unavailable::AlreadyEnded)
    );
    live.observe(LiveInput::SecondStopAccepted);
    assert_eq!(live.state(), LiveState::Ended);

    // A mirror that never saw the acceptance keeps offering the second stop.
    let mut live = start();
    live.observe(report(RunState::StopRequested, 2));
    live.observe(report(RunState::StopRequested, 3));
    assert_eq!(
        live.request(Operation::Stop).map(|r| r.request),
        Ok(Request::StopSkippingCleanup)
    );
}

#[test]
fn mirrors_keep_unknown_reports_and_replace_tokens_without_inventing_positions() {
    let plan = hbs_plan::fixtures::runnable_suite();
    for (source, clock, expected) in [
        (
            Source::Simulated,
            ClockName::Virtual,
            PositionSource::Simulated,
        ),
        (
            Source::Simulated,
            ClockName::Engine,
            PositionSource::Simulated,
        ),
        (Source::Bench, ClockName::Engine, PositionSource::Bench),
    ] {
        let mut live =
            Live::start(Arc::new(plan.clone()), basis(), source, clock).expect("hand plan");
        assert_eq!(live.position().location, Location::NotKnown);
        assert_eq!(live.token(), None);
        for (at, placed) in [
            (step(&plan, 29, Some(2)), true),
            (step(&plan, 29, None), false),
            (step(&plan, 29, Some(0)), false),
            (step(&plan, 29, Some(4)), false),
            (step(&plan, 28, None), false),
        ] {
            live.observe(LiveInput::State(StateReport {
                state: RunState::Paused,
                token: Some(GuardToken::new(8)),
                at: Some(at.clone()),
            }));
            assert_eq!(
                live.position().location,
                if placed {
                    Location::Before(at)
                } else {
                    Location::Unplaced(at)
                }
            );
        }
        live.observe(LiveInput::NotUnderstood {
            raw: "state:future(raw)".into(),
        });
        assert_eq!(live.unread(), Some("state:future(raw)"));
        assert_eq!(live.position().location, Location::NotKnown);
        assert_eq!(
            live.request(Operation::Stop),
            Ok(ControlRequest {
                request: Request::Stop,
                token: Some(GuardToken::new(8))
            })
        );
        for token in [Some(GuardToken::new(2)), None] {
            live.observe(LiveInput::State(StateReport {
                state: RunState::AtBreakpoint,
                token,
                at: None,
            }));
            assert_eq!(live.unread(), None);
            assert_eq!(
                live.request(Operation::Continue),
                Ok(ControlRequest {
                    request: Request::Continue,
                    token
                })
            );
        }
        live.observe(LiveInput::State(StateReport {
            state: RunState::Ended,
            token: None,
            at: Some(step(&plan, 29, None)),
        }));
        assert_eq!(
            live.position(),
            Position {
                source: expected,
                clock: PositionClock::Run(clock),
                location: Location::End,
                freshness: Freshness::Current
            }
        );
    }
}

#[test]
fn repeats_and_for_each_keep_node_identity_and_insert_exact_rounds() {
    for (plan, lines) in [
        (hbs_plan::fixtures::runnable_suite(), vec![29, 30]),
        (
            hbs_plan::fixtures::runnable_s3_cycle(),
            vec![23, 24, 8, 9, 10],
        ),
    ] {
        let mut replay = replay(&plan);
        reach(&mut replay, lines[0]);
        for round in 1..=3 {
            for &line in &lines {
                assert_eq!(
                    replay.position().location,
                    Location::Before(step(&plan, line, Some(round)))
                );
                assert!(matches!(
                    replay.execute(Operation::StepIn),
                    ReplayOutcome::Moved { .. }
                ));
            }
        }
        assert!(
            matches!(replay.position().location, Location::Before(ref step) if !step.path.iter().any(|part| matches!(part, ScopeSeg::Iter(_))))
        );
    }
}

#[test]
fn freshness_is_sticky_and_empty_selection_has_no_file_scope_positions() {
    let plan = hbs_plan::fixtures::runnable_suite();
    let mut buffer = hbs_text::TextBuffer::new(hbs_text::fixtures::document_lf("before\n"));
    buffer
        .apply(&[hbs_text::Patch {
            range: hbs_text::ByteRange { start: 0, end: 6 },
            text: "after".into(),
        }])
        .expect("edit changes revision");
    let changed = buffer.revision();
    buffer.undo().expect("undo restores original text");
    let undone = buffer.revision();
    for change in [
        BasisChange::Input,
        BasisChange::Document {
            file: 0,
            revision: changed,
        },
        BasisChange::Document {
            file: 0,
            revision: undone,
        },
        BasisChange::Document {
            file: 1,
            revision: revision(),
        },
    ] {
        let mut replay = replay(&plan);
        assert_eq!(
            replay.observe_basis(BasisChange::Document {
                file: 0,
                revision: revision()
            }),
            Freshness::Current
        );
        let before = replay.position().location;
        assert_eq!(replay.observe_basis(change), Freshness::Stale);
        assert_eq!(
            replay.observe_basis(BasisChange::Document {
                file: 0,
                revision: revision()
            }),
            Freshness::Stale
        );
        assert_eq!(replay.position().location, before);
        replay.execute(Operation::Stop);
        assert_eq!(replay.row(), ReplayRow::Stopped);
    }
    let empty = plan.with_selected(vec![]).expect("empty selection");
    assert_eq!(replay(&empty).position().location, Location::End);
}

#[test]
fn invalid_file_numbers_and_duplicate_documents_are_rejected() {
    let plan = Arc::new(hbs_plan::fixtures::runnable_suite());
    for (basis, expected) in [
        (
            Basis {
                documents: vec![(9, revision())],
            },
            DebugError::NoSuchFile { file: 9 },
        ),
        (
            Basis {
                documents: vec![(0, revision()), (0, revision())],
            },
            DebugError::FileTwice { file: 0 },
        ),
    ] {
        assert!(
            matches!(Replay::start(plan.clone(), basis.clone(), &[]), Err(error) if error == expected)
        );
        assert!(
            matches!(Live::start(plan.clone(), basis, Source::Simulated, ClockName::Virtual), Err(error) if error == expected)
        );
    }
    let set = Breakpoints::new();
    let document = DebugDocument {
        file: 0,
        breakpoints: &set,
        heads: &[],
    };
    assert!(matches!(
        Replay::start(plan.clone(), basis(), &[document, document]),
        Err(DebugError::FileTwice { file: 0 })
    ));
    let invalid = DebugDocument {
        file: 9,
        ..document
    };
    assert_eq!(
        resolve_breakpoints(&plan, &invalid),
        Err(DebugError::NoSuchFile { file: 9 })
    );
    assert!(matches!(
        Replay::start(plan, basis(), &[invalid]),
        Err(DebugError::NoSuchFile { file: 9 })
    ));
}
