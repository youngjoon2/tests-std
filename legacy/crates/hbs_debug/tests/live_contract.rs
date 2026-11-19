#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_debug::*;
use hbs_doc::{Document, Editor};
use std::sync::Arc;

#[path = "../fixtures/live.rs"]
mod fixture;
use fixture::{JOB, event, key, paused, plan, running};

fn session(snapshot: LiveSnapshot) -> Session<Live> {
    let mut session = Session::start_live(plan(), JOB.into(), &SlotBreakpoints::default()).unwrap();
    session.observe_snapshot(JOB, snapshot).unwrap();
    session
}

fn request(session: &mut Session<Live>, operation: Operation) -> ControlRequest {
    match session.execute(operation).outcome {
        OperationOutcome::Requested(request) => request,
        other => panic!("expected a request, got {other:?}"),
    }
}

fn accepted(session: &mut Session<Live>, request: &ControlRequest) {
    session
        .observe_control(
            JOB,
            request.id,
            ControlOutcome::Accepted {
                raw: "fake accepted".into(),
            },
        )
        .unwrap();
}

fn rejection(kind: RejectionKind) -> ControlOutcome {
    ControlOutcome::Rejected(ControlRejection {
        kind,
        code: "fake-code".into(),
        message: "fake message".into(),
        raw: "fake rejection original".into(),
    })
}

#[test]
fn entry_and_breakpoint_are_live_boundaries_with_exact_snapshot_evidence() {
    // P1 §2/§6, HC-234: next_slot, not command order, defines the paused boundary.
    let fixture = fixture::scenario();
    let mut live = Session::start_live(
        fixture.plan.clone(),
        JOB.into(),
        &fixture.initial_breakpoints,
    )
    .unwrap();
    assert_eq!(live.mode(), Mode::Live);
    assert_eq!(live.progress_unit(), ProgressUnit::SlotBoundary);
    assert_eq!(live.state(), SessionState::Unknown);
    assert_eq!(live.position().evidence, LiveEvidence::AwaitingSnapshot);
    assert_eq!(live.position().location, Location::LiveUnknown);
    assert_eq!(
        live.availability(Operation::Continue),
        Err(Unavailable::Live(LiveUnavailable::AwaitingSnapshot))
    );
    for (snapshot, expected) in [(fixture.entry, key(1, 1)), (fixture.breakpoint, key(1, 2))] {
        live.observe_snapshot(JOB, snapshot.clone()).unwrap();
        let position = live.position();
        assert_eq!(position.source, Source::Live);
        assert_eq!(position.job_id, JOB);
        assert_eq!(position.contract_notice, LIVE_CONTRACT_NOTICE);
        assert_eq!(position.location, Location::SlotBoundary(expected));
        assert_eq!(position.evidence, LiveEvidence::Snapshot(&snapshot));
        assert_eq!(live.state(), SessionState::Paused);
    }
    assert_eq!(live.plan(), fixture.plan.as_ref());
}

#[test]
fn unknown_and_oversized_slots_keep_original_tokens_without_nearest_slot_fallback() {
    // T088 decision 2/4; HC-234: integer tokens have no u64 ceiling.
    let large = Number::from_token("18446744073709551616").unwrap();
    for slot in [
        key(9, 9).into(),
        ObservedSlot {
            tc: large.clone(),
            sequence: Number::new(1),
        },
        ObservedSlot {
            tc: Number::new(1),
            sequence: large,
        },
    ] {
        let mut snapshot = paused(1, PauseReason::Entry, key(1, 1));
        snapshot.next_slot = Some(slot.clone());
        let mut live = session(snapshot.clone());
        assert_eq!(
            live.position().location,
            Location::SlotOutsidePlan {
                phase: LivePhase::Paused
            }
        );
        assert_eq!(live.position().evidence, LiveEvidence::Snapshot(&snapshot));
        live.observe_snapshot(JOB, running(1)).unwrap();
        let mut start = event(1, EventKind::SlotStarted, None);
        start.slot = Some(slot);
        live.observe_events(JOB, vec![start.clone()]).unwrap();
        assert_eq!(
            live.position().location,
            Location::SlotOutsidePlan {
                phase: LivePhase::Running
            }
        );
        assert!(
            matches!(live.position().evidence, LiveEvidence::SlotStarted { event, .. } if event == &start)
        );
    }
}

#[test]
fn running_positions_follow_slot_events_and_never_command_or_pause_events() {
    // P1 §2/§7 and HC-235: command events are observations, not stop positions.
    let mut live = session(running(0));
    assert_eq!(live.position().location, Location::LiveUnknown);
    let start = event(1, EventKind::SlotStarted, Some(key(1, 1)));
    live.observe_events(JOB, vec![start.clone()]).unwrap();
    assert_eq!(live.position().location, Location::RunningSlot(key(1, 1)));
    live.observe_events(
        JOB,
        vec![
            event(2, EventKind::CommandStarted, Some(key(1, 2))),
            event(3, EventKind::Paused, Some(key(2, 1))),
        ],
    )
    .unwrap();
    assert_eq!(live.position().location, Location::RunningSlot(key(1, 1)));
    assert_eq!(live.state(), SessionState::Running);
    let finish = event(4, EventKind::SlotFinished, Some(key(1, 1)));
    live.observe_events(JOB, vec![finish.clone()]).unwrap();
    assert_eq!(live.position().location, Location::BetweenSlots);
    assert_eq!(
        live.position().evidence,
        LiveEvidence::SlotFinished {
            snapshot: live.snapshot().unwrap(),
            started: &start,
            finished: &finish,
        }
    );
    live.observe_events(
        JOB,
        vec![
            event(5, EventKind::SlotStarted, Some(key(1, 2))),
            event(6, EventKind::SlotFinished, Some(key(1, 1))),
        ],
    )
    .unwrap();
    assert_eq!(live.position().location, Location::RunningSlot(key(1, 2)));
}

#[test]
fn missing_slot_fields_and_unknown_state_are_not_fabricated_positions() {
    // HC-234/235 optional fields, FB-1/2/5.
    let mut live = session(running(0));
    live.observe_events(
        JOB,
        vec![event(1, EventKind::SlotFinished, Some(key(1, 1)))],
    )
    .unwrap();
    assert_eq!(live.position().location, Location::LiveUnknown);
    live.observe_events(JOB, vec![event(2, EventKind::SlotStarted, None)])
        .unwrap();
    assert_eq!(live.position().location, Location::LiveUnknown);
    let mut snapshot = paused(1, PauseReason::Other("future reason".into()), key(1, 1));
    snapshot.next_slot = None;
    snapshot.pending_stop = Some(PendingStop::Other("future stop".into()));
    live.observe_snapshot(JOB, snapshot.clone()).unwrap();
    assert_eq!(live.position().location, Location::LiveUnknown);
    assert_eq!(live.snapshot(), Some(&snapshot));
    snapshot.state = Some(LiveState::Other("future state".into()));
    live.observe_snapshot(JOB, snapshot.clone()).unwrap();
    assert_eq!(live.state(), SessionState::Unknown);
    assert_eq!(
        live.availability(Operation::Continue),
        Err(Unavailable::Live(LiveUnavailable::UnknownState(
            "future state"
        )))
    );
    assert_eq!(
        live.breakpoint_availability(),
        live.availability(Operation::Continue)
    );
    snapshot.state = None;
    live.observe_snapshot(JOB, snapshot).unwrap();
    assert_eq!(
        live.availability(Operation::Continue),
        Err(Unavailable::Live(LiveUnavailable::StateAbsent))
    );
}

#[test]
fn terminal_is_sticky_and_preserves_unclassified_status_and_raw_data() {
    // P1 §13 question 5, HC-234: no invented timeout terminal kind.
    let mut live = session(paused(1, PauseReason::Entry, key(1, 1)));
    let terminal = TerminalObservation {
        status: "future-terminal".into(),
        raw: "fake terminal original".into(),
    };
    live.observe_terminal(JOB, terminal.clone()).unwrap();
    assert_eq!(live.position().source, Source::Live);
    assert_eq!(live.position().location, Location::JobEnd);
    assert_eq!(live.position().evidence, LiveEvidence::Terminal(&terminal));
    assert_eq!(live.state(), SessionState::Stopped);
    assert_eq!(
        live.availability(Operation::Continue),
        Err(Unavailable::Live(LiveUnavailable::Terminal))
    );
    assert_eq!(
        live.observe_snapshot(JOB, running(2)),
        Err(LiveError::AlreadyTerminal)
    );
    assert_eq!(
        live.observe_terminal(JOB, terminal.clone()),
        Err(LiveError::AlreadyTerminal)
    );
    // P1 §7: terminal jobs' event records can still be drained.
    live.observe_events(JOB, vec![event(1, EventKind::SlotStarted, Some(key(1, 1)))])
        .unwrap();
    assert_eq!(live.position().evidence, LiveEvidence::Terminal(&terminal));
}

#[test]
fn paused_operations_emit_exact_tokens_without_changing_observed_position() {
    // P1 §5; HC-233: accepted requests are not completed slots.
    let huge = Number::from_token("99999999999999999999999999999999999999").unwrap();
    for (operation, unit) in [
        (Operation::Continue, None),
        (Operation::StepOver, Some(StepUnit::Slot)),
        (Operation::StepOut, Some(StepUnit::Tc)),
    ] {
        let mut snapshot = paused(1, PauseReason::Breakpoint, key(1, 2));
        snapshot.pause_seq = huge.clone();
        let mut live = session(snapshot.clone());
        let sent = request(&mut live, operation);
        assert_eq!(sent.job_id, JOB);
        assert_eq!(
            sent.control,
            match unit {
                None => Control::Continue {
                    pause_seq: huge.clone()
                },
                Some(unit) => Control::Step {
                    pause_seq: huge.clone(),
                    unit
                },
            }
        );
        assert_eq!(live.snapshot(), Some(&snapshot));
        assert_eq!(live.position().location, Location::SlotBoundary(key(1, 2)));
        accepted(&mut live, &sent);
        assert_eq!(live.state(), SessionState::Paused);
        assert_eq!(
            live.availability(operation),
            Err(Unavailable::Live(LiveUnavailable::PauseAlreadyUsed(&huge)))
        );
        live.observe_snapshot(JOB, snapshot).unwrap();
        assert!(live.availability(Operation::Continue).is_err());
    }
}

#[test]
fn step_in_and_stop_are_always_unavailable_with_specific_reasons() {
    // P1 §2 boundary-only stops and §5 existing model cancellation.
    let mut live = Session::start_live(plan(), JOB.into(), &SlotBreakpoints::default()).unwrap();
    for snapshot in [
        None,
        Some(running(0)),
        Some(paused(1, PauseReason::Entry, key(1, 1))),
    ] {
        if let Some(snapshot) = snapshot {
            live.observe_snapshot(JOB, snapshot).unwrap();
        }
        for (operation, reason) in [
            (Operation::StepIn, LiveUnavailable::SlotBoundaryOnly),
            (Operation::Stop, LiveUnavailable::CancelThroughModel),
        ] {
            let before = live.position();
            assert_eq!(live.availability(operation), Err(Unavailable::Live(reason)));
            assert_eq!(live.position(), before);
            assert_eq!(
                live.execute(operation).outcome,
                OperationOutcome::Unavailable(Unavailable::Live(reason))
            );
            assert!(live.last_control().is_none());
        }
    }
}

#[test]
fn unknown_result_and_stale_pause_require_observation_not_retransmission() {
    // P1 §10 / HC-233: lost responses recover through state, not a second request.
    for outcome in [
        ControlOutcome::Unknown {
            raw: "fake lost response".into(),
        },
        rejection(RejectionKind::StalePause),
    ] {
        let mut live = session(paused(3, PauseReason::Breakpoint, key(1, 2)));
        let sent = request(&mut live, Operation::Continue);
        assert!(matches!(
            live.availability(Operation::StepOut),
            Err(Unavailable::Live(LiveUnavailable::ControlPending(_)))
        ));
        live.observe_control(JOB, sent.id, outcome.clone()).unwrap();
        assert_eq!(live.last_control().unwrap().outcome, Some(outcome));
        assert!(matches!(
            live.availability(Operation::StepOver),
            Err(Unavailable::Live(
                LiveUnavailable::OutcomeUnknown(_) | LiveUnavailable::StalePause(_)
            ))
        ));
        // Events are not the state lookup that resolves an uncertain request.
        live.observe_events(JOB, vec![event(1, EventKind::Resumed, None)])
            .unwrap();
        assert!(live.availability(Operation::Continue).is_err());
        live.observe_snapshot(JOB, paused(3, PauseReason::Breakpoint, key(1, 2)))
            .unwrap();
        assert!(live.availability(Operation::Continue).is_err());
        live.observe_snapshot(JOB, paused(4, PauseReason::Step, key(2, 1)))
            .unwrap();
        assert!(live.availability(Operation::StepOver).is_ok());
        assert_eq!(
            request(&mut live, Operation::StepOver).control,
            Control::Step {
                pause_seq: Number::new(4),
                unit: StepUnit::Slot
            }
        );
    }
}

#[test]
fn late_control_results_cannot_reblock_newer_observations_or_overwrite_newer_requests() {
    // T088 decision 5 / HC-233: running or a larger pause sequence opens the next action.
    let mut live = session(paused(1, PauseReason::Entry, key(1, 1)));
    let first = request(&mut live, Operation::Continue);
    live.observe_snapshot(JOB, running(1)).unwrap();
    live.observe_control(
        JOB,
        first.id,
        ControlOutcome::Unknown {
            raw: "fake late loss".into(),
        },
    )
    .unwrap();
    assert!(live.availability(Operation::Pause).is_ok());
    let second = request(&mut live, Operation::Pause);
    assert_ne!(first.id, second.id);
    assert_eq!(
        live.observe_control(
            JOB,
            first.id,
            rejection(RejectionKind::Other("future rejection".into()))
        ),
        Err(LiveError::UnmatchedControlResult(first.id))
    );
    accepted(&mut live, &second);
    assert_eq!(
        live.observe_control(
            JOB,
            second.id,
            ControlOutcome::Unknown {
                raw: "fake duplicate".into()
            }
        ),
        Err(LiveError::DuplicateControlResult(second.id))
    );
}

#[test]
fn all_rejections_keep_raw_details_and_never_reuse_the_same_pause() {
    // HC-233 known and unknown errors stay distinguishable.
    for kind in [
        RejectionKind::NotPaused,
        RejectionKind::NotEnabled,
        RejectionKind::UnsupportedMode,
        RejectionKind::Other("new rejection kind".into()),
    ] {
        let mut live = session(paused(1, PauseReason::Entry, key(1, 1)));
        let sent = request(&mut live, Operation::Continue);
        let outcome = rejection(kind);
        live.observe_control(JOB, sent.id, outcome.clone()).unwrap();
        assert_eq!(live.last_control().unwrap().outcome, Some(outcome));
        assert!(matches!(
            live.availability(Operation::Continue),
            Err(Unavailable::Live(LiveUnavailable::PauseAlreadyUsed(_)))
        ));
        live.observe_snapshot(JOB, paused(2, PauseReason::Step, key(1, 2)))
            .unwrap();
        assert!(live.availability(Operation::Continue).is_ok());
    }
}

#[test]
fn pause_is_a_request_and_pending_unknown_or_missing_stop_is_visible() {
    // P1 §5/§6/§10: next boundary request, no speculative paused state.
    let mut live = session(running(0));
    assert_eq!(
        live.availability(Operation::Continue),
        Err(Unavailable::Live(LiveUnavailable::NotPaused))
    );
    let pause = request(&mut live, Operation::Pause);
    assert_eq!(pause.control, Control::Pause);
    assert_eq!(live.state(), SessionState::Running);
    accepted(&mut live, &pause);
    assert!(matches!(
        live.availability(Operation::Pause),
        Err(Unavailable::Live(LiveUnavailable::PauseRequested(_)))
    ));
    // An unrelated accepted breakpoint request must not erase the local pause reservation.
    let changed = live
        .replace_breakpoints(&SlotBreakpoints::new([key(1, 2)]))
        .unwrap();
    accepted(&mut live, &changed);
    assert!(matches!(
        live.availability(Operation::Pause),
        Err(Unavailable::Live(LiveUnavailable::PauseRequested(_)))
    ));
    for pending in [
        Some(PendingStop::Slot),
        Some(PendingStop::Tc),
        Some(PendingStop::Other("future".into())),
        None,
    ] {
        let mut snapshot = running(0);
        snapshot.pending_stop = pending.clone();
        live.observe_snapshot(JOB, snapshot).unwrap();
        assert_eq!(
            live.availability(Operation::Pause),
            Err(Unavailable::Live(match &pending {
                Some(pending) => LiveUnavailable::PendingStop(pending),
                None => LiveUnavailable::PendingStopAbsent,
            }))
        );
    }
    live.observe_snapshot(JOB, paused(1, PauseReason::PauseRequest, key(1, 2)))
        .unwrap();
    assert_eq!(
        live.availability(Operation::Pause),
        Err(Unavailable::Live(LiveUnavailable::NotRunning))
    );
    assert!(live.availability(Operation::Continue).is_ok());
}

#[test]
fn breakpoint_resolution_and_verification_are_separate_and_unresolved_keys_are_sent() {
    // P1 §4/§5; HC-232/234; T088 decision 6. Unknown command order is immaterial.
    for snapshot in [running(0), paused(1, PauseReason::Entry, key(1, 1))] {
        let mut live = session(snapshot.clone());
        let keys = SlotBreakpoints::new([key(9, 9), key(1, 2), key(1, 2)]);
        assert!(live.breakpoint_availability().is_ok());
        let sent = live.replace_breakpoints(&keys).unwrap();
        assert_eq!(sent.control, Control::SetBreakpoints(keys.clone()));
        assert_eq!(
            live.breakpoints().keys().collect::<Vec<_>>(),
            vec![key(1, 2), key(9, 9)]
        );
        let resolved: Vec<_> = live.breakpoint_resolutions().collect();
        assert_eq!(
            resolved,
            vec![
                LiveBreakpointResolution {
                    source: Source::Live,
                    slot: key(1, 2),
                    target: LiveBreakpointTarget::SlotBoundary(key(1, 2)),
                    reason: LiveBreakpointReason::SlotBoundaryOnly
                },
                LiveBreakpointResolution {
                    source: Source::Live,
                    slot: key(9, 9),
                    target: LiveBreakpointTarget::AbsentFromExecutionCopy,
                    reason: LiveBreakpointReason::SlotBoundaryOnly
                },
            ]
        );
        accepted(&mut live, &sent);
        let mut received = snapshot;
        received.breakpoints = Some(vec![
            VerifiedBreakpoint {
                slot: key(1, 2).into(),
                verified: false,
            },
            VerifiedBreakpoint {
                slot: key(2, 1).into(),
                verified: true,
            },
            VerifiedBreakpoint {
                slot: key(2, 1).into(),
                verified: true,
            },
        ]);
        live.observe_snapshot(JOB, received).unwrap();
        assert!(!live.received_breakpoints().unwrap()[0].verified);
        // Server false does not erase the independent plan resolution.
        assert_eq!(live.breakpoint_resolutions().collect::<Vec<_>>(), resolved);
        assert_eq!(
            live.breakpoint_difference(),
            Some(BreakpointDifference {
                missing: vec![key(9, 9)],
                unexpected: vec![key(2, 1).into()],
                duplicates: vec![key(2, 1).into()],
            })
        );
        assert!(!live.breakpoint_difference().unwrap().matches());
    }
}

#[test]
fn missing_breakpoints_are_not_an_empty_list_and_order_does_not_create_a_difference() {
    // HC-234 optional list; T088 decision 6: explicit ordering/deduplication policy.
    let keys = SlotBreakpoints::new([key(1, 1), key(1, 2)]);
    let mut live = Session::start_live(plan(), JOB.into(), &keys).unwrap();
    live.observe_snapshot(JOB, running(0)).unwrap();
    assert_eq!(live.received_breakpoints(), None);
    assert_eq!(live.breakpoint_difference(), None);
    let mut snapshot = running(0);
    snapshot.breakpoints = Some(vec![
        VerifiedBreakpoint {
            slot: key(1, 2).into(),
            verified: true,
        },
        VerifiedBreakpoint {
            slot: key(1, 1).into(),
            verified: false,
        },
    ]);
    live.observe_snapshot(JOB, snapshot.clone()).unwrap();
    assert!(live.breakpoint_difference().unwrap().matches());
    snapshot.breakpoints = Some(Vec::new());
    live.observe_snapshot(JOB, snapshot).unwrap();
    assert_eq!(
        live.breakpoint_difference().unwrap().missing,
        vec![key(1, 1), key(1, 2)]
    );
}

#[test]
fn event_batches_join_exactly_and_reject_gaps_duplicates_and_bad_tails_atomically() {
    // P1 §7; HC-235: event 1 follows cursor 0; after_seq is last CONSUMED sequence.
    let mut live = session(running(0));
    assert_eq!(live.after_seq(), &Number::new(0));
    live.observe_events(JOB, fixture::scenario().events)
        .unwrap();
    assert_eq!(live.after_seq(), &Number::new(2));
    for events in [
        vec![event(2, EventKind::SlotStarted, None)],
        vec![event(4, EventKind::SlotStarted, None)],
        vec![
            event(3, EventKind::SlotStarted, None),
            event(5, EventKind::SlotStarted, None),
        ],
    ] {
        let before: Vec<_> = live.events().cloned().collect();
        assert!(matches!(
            live.observe_events(JOB, events),
            Err(LiveError::EventSequence { .. })
        ));
        assert_eq!(live.events().cloned().collect::<Vec<_>>(), before);
        assert_eq!(live.after_seq(), &Number::new(2));
        assert_eq!(live.position().location, Location::BetweenSlots);
        assert_eq!(live.dropped_events(), 0);
    }
    live.observe_events(JOB, Vec::new()).unwrap();
    assert_eq!(live.after_seq(), &Number::new(2));
    live.observe_events(JOB, vec![event(3, EventKind::CommandStarted, None)])
        .unwrap();
    assert_eq!(live.after_seq(), &Number::new(3));
}

#[test]
fn retention_is_bounded_counts_evictions_and_keeps_position_evidence() {
    // T088 decision 7 / ST-3: only recent N events, but evidence must survive eviction.
    let mut live = session(running(0));
    let start = event(1, EventKind::SlotStarted, Some(key(1, 1)));
    live.observe_events(JOB, vec![start.clone()]).unwrap();
    for seq in 2..=(LIVE_EVENT_LIMIT as u64 + 3) {
        live.observe_events(JOB, vec![event(seq, EventKind::CommandFinished, None)])
            .unwrap();
        assert!(live.events().len() <= LIVE_EVENT_LIMIT);
    }
    assert_eq!(live.events().len(), LIVE_EVENT_LIMIT);
    assert_eq!(live.dropped_events(), 3);
    assert_eq!(live.events().next().unwrap().seq, Number::new(4));
    assert_eq!(live.after_seq(), &Number::new(LIVE_EVENT_LIMIT as u64 + 3));
    assert!(
        matches!(live.position().evidence, LiveEvidence::SlotStarted { event, .. } if event == &start)
    );
    let finish = event(
        LIVE_EVENT_LIMIT as u64 + 4,
        EventKind::SlotFinished,
        Some(key(1, 1)),
    );
    live.observe_events(JOB, vec![finish.clone()]).unwrap();
    assert_eq!(live.dropped_events(), 4);
    assert!(
        matches!(live.position().evidence, LiveEvidence::SlotFinished { started, finished, .. } if started == &start && finished == &finish)
    );
}

#[test]
fn raw_unknown_event_fields_source_line_and_received_times_are_unchanged() {
    // HC-181/234/235, P1 §13 question 7: no row mapping or TIMING clock conversion.
    let huge = Number::from_token("184467440737095516160000").unwrap();
    let mut snapshot = paused(3, PauseReason::Breakpoint, key(1, 2));
    snapshot.paused_ms = Some(huge.clone());
    snapshot.max_pause_ms = Some(Number::new(7));
    let mut live = session(snapshot.clone());
    let mut unknown = event(1, EventKind::Other("future kind".into()), None);
    unknown.t_ms = huge;
    unknown.fields = vec![EventField {
        name: "future field".into(),
        raw: "[null, 9, \"opaque\"]".into(),
    }];
    unknown.source_line = Some("{\"future\":true,\"line\":999}".into());
    unknown.raw = "original unknown event bytes\n  preserved".into();
    live.observe_events(JOB, vec![unknown.clone()]).unwrap();
    assert_eq!(live.events().next(), Some(&unknown));
    assert_eq!(live.snapshot(), Some(&snapshot));
    assert_eq!(live.position().location, Location::SlotBoundary(key(1, 2)));
    assert_eq!(live.after_seq(), &Number::new(1)); // snapshot last_event_seq=57 is not consumption.
}

#[test]
fn wrong_job_and_regressing_snapshots_do_not_mutate_the_session() {
    // T088 decision 3, P1 §2.3: state and requests belong to one job.
    let snapshot = paused(10, PauseReason::Entry, key(1, 1));
    let mut live = session(snapshot.clone());
    assert!(matches!(
        live.observe_snapshot("different-fake-job", running(11)),
        Err(LiveError::WrongJob { .. })
    ));
    assert!(matches!(
        live.observe_events(
            "different-fake-job",
            vec![event(1, EventKind::SlotStarted, None)]
        ),
        Err(LiveError::WrongJob { .. })
    ));
    assert!(matches!(
        live.observe_terminal(
            "different-fake-job",
            TerminalObservation {
                status: "fake".into(),
                raw: "fake".into()
            }
        ),
        Err(LiveError::WrongJob { .. })
    ));
    assert_eq!(
        live.observe_snapshot(JOB, paused(9, PauseReason::Entry, key(1, 2))),
        Err(LiveError::PauseSequenceRegressed {
            previous: Number::new(10),
            received: Number::new(9)
        })
    );
    assert_eq!(live.snapshot(), Some(&snapshot));
    assert_eq!(live.after_seq(), &Number::new(0));
    let sent = request(&mut live, Operation::Continue);
    assert!(matches!(
        live.observe_control(
            "different-fake-job",
            sent.id,
            rejection(RejectionKind::StalePause)
        ),
        Err(LiveError::WrongJob { .. })
    ));
    assert!(live.last_control().unwrap().outcome.is_none());
}

#[test]
fn execution_copy_is_owned_independently_of_current_editor_and_gaps_stay_visible() {
    // T088 decision 3/6; hbs_doc §6.4: no comparison of row IDs from separate parses.
    let copy = Arc::new(hbs_plan::calculate(
        &Document::from_text(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,0,fake\n?,2,Fake,,0,fake unplaced\n",
        ),
        None,
    ));
    let mut live =
        Session::start_live(copy.clone(), JOB.into(), &SlotBreakpoints::new([key(1, 1)])).unwrap();
    let _different_editor = Editor::new(Document::from_text("# fake changed editor\n"));
    live.observe_snapshot(JOB, paused(1, PauseReason::Entry, key(1, 1)))
        .unwrap();
    assert_eq!(
        live.plan().inputs.document_source,
        copy.inputs.document_source
    );
    assert_eq!(live.gaps(), copy.order.gaps);
    assert_eq!(live.gaps().len(), 1);
    assert_eq!(live.position().location, Location::SlotBoundary(key(1, 1)));
    assert!(live.availability(Operation::Continue).is_ok());
    assert_eq!(
        live.breakpoint_resolutions().next().unwrap().target,
        LiveBreakpointTarget::SlotBoundary(key(1, 1))
    );
}

#[test]
fn constructors_reject_missing_job_or_inconsistent_plan_and_accept_empty_copy() {
    assert!(matches!(
        Session::start_live(plan(), String::new(), &SlotBreakpoints::default()),
        Err(LiveError::EmptyJobId)
    ));
    let mut bad = (*plan()).clone();
    bad.order.known_slots.clear();
    assert!(matches!(
        Session::start_live(Arc::new(bad), JOB.into(), &SlotBreakpoints::default()),
        Err(LiveError::InvalidPlan(InvalidPlan::SlotOrderMismatch))
    ));
    let empty = Arc::new(hbs_plan::calculate(&Document::from_text(""), None));
    let mut live = Session::start_live(empty, JOB.into(), &SlotBreakpoints::default()).unwrap();
    live.observe_snapshot(JOB, paused(1, PauseReason::Entry, key(1, 1)))
        .unwrap();
    assert_eq!(
        live.position().location,
        Location::SlotOutsidePlan {
            phase: LivePhase::Paused
        }
    );
}

#[test]
fn decimal_tokens_are_exact_and_comparison_is_numeric_without_machine_range_limit() {
    for token in ["", "01", "+1", "-1", "1.0", "1e3", " 1", "1\n", "１２"] {
        assert!(Number::from_token(token).is_err(), "{token:?}");
    }
    for token in ["0", "9", "10", "18446744073709551616"] {
        assert_eq!(Number::from_token(token).unwrap().as_str(), token);
    }
    assert!(Number::new(9) < Number::new(10));
    assert!(Number::new(u64::MAX) < Number::from_token("18446744073709551616").unwrap());
}
