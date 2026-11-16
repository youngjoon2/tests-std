#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use hbs_catalog::{Catalog, Evidence};
use hbs_debug::*;
use hbs_doc::{Column, Document, Edit, Editor, RowId};
use hbs_plan::{OrderScope, Outcome, Plan, Reason, SlotKey};

#[path = "../../hbs_plan/fixtures/plan.rs"]
mod plan_fixture;
#[path = "../fixtures/replay.rs"]
mod replay_fixture;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
const MATRIX: &str = concat!(
    "1,1,FakeAction,,100,fake first\n",
    "1,1,FakeAction,,300,fake second\n",
    "1,1,FakeExpect,,1000,fake expect\n",
    "1,2,FakeExpect,,0,fake expect only\n",
    "2,1,FakeAction,,0,fake next TC\n",
);

fn key(tc: u64, sequence: u64) -> SlotKey {
    SlotKey { tc, sequence }
}

fn editor(body: &str) -> Editor {
    Editor::new(Document::from_text(&format!("{HEADER}{body}")))
}

fn plan(editor: &Editor) -> Arc<Plan> {
    Arc::new(hbs_plan::calculate(
        editor.document(),
        Some(&replay_fixture::snapshot()),
    ))
}

fn session(editor: &Editor, breakpoints: &Breakpoints) -> Session {
    Session::start(plan(editor), editor.revision(), breakpoints).unwrap()
}

fn command(slot: SlotKey, row: RowId) -> Location {
    Location::Command { slot, row }
}

fn advance(session: &mut Session, operations: &[Operation]) {
    for operation in operations {
        assert!(session.availability(*operation).is_ok());
        assert!(matches!(
            session.execute(*operation).outcome,
            OperationOutcome::Moved { .. }
        ));
    }
}

#[test]
fn reusable_fake_fixture_has_handwritten_positions() {
    let fixture = replay_fixture::scenario();
    let mut session = Session::start(fixture.plan, fixture.revision, &fixture.breakpoints).unwrap();
    // interfaces 4.8 L119/L120/L124; document 03 section 6 L86.
    assert_eq!(session.mode(), Mode::PlanReplay);
    assert_eq!(session.progress_unit(), ProgressUnit::Command);
    assert_eq!(session.revision(), fixture.revision);
    assert_eq!(session.state(), SessionState::Paused);
    assert_eq!(
        session.position().location,
        Location::SlotBoundary(key(1, 1))
    );
    for (operation, expected) in fixture.steps {
        let result = session.execute(operation);
        assert_eq!(result.source, Source::Plan);
        assert_eq!(result.position.source, Source::Plan);
        assert_eq!(result.position.location, expected, "{operation:?}");
        assert!(matches!(result.outcome, OperationOutcome::Moved { .. }));
    }
}

#[test]
fn step_in_follows_numeric_slots_and_file_action_order_with_detached_rows() {
    let edit = Editor::new(Document::from_text(replay_fixture::DOCUMENT));
    let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
    let mut replay = session(&edit, &Breakpoints::default());
    // document 03 section 1 L8/L9; HC-040/041/149/153; T019 decisions 2/3.
    let expected = [
        Location::SlotBoundary(key(1, 1)),
        command(key(1, 1), ids[2]),
        command(key(1, 1), ids[4]),
        Location::SlotEnd(key(1, 1)),
        Location::SlotBoundary(key(1, 2)),
        command(key(1, 2), ids[1]),
        Location::SlotEnd(key(1, 2)),
        Location::SlotBoundary(key(1, 3)),
        Location::SlotEnd(key(1, 3)),
        Location::SlotBoundary(key(2, 1)),
        command(key(2, 1), ids[0]),
        Location::SlotEnd(key(2, 1)),
        Location::PlanEnd,
    ];
    assert_eq!(replay.position().location, expected[0]);
    for expected in expected.into_iter().skip(1) {
        assert_eq!(
            replay.execute(Operation::StepIn).position.location,
            expected
        );
    }
}

#[test]
fn document_examples_keep_observations_and_wait_evidence_separate_from_steps() {
    for source in [plan_fixture::DOCUMENT, plan_fixture::CONTEXT_DOCUMENT] {
        let edit = Editor::new(Document::from_text(source));
        let input = Arc::new(hbs_plan::calculate(
            edit.document(),
            Some(&plan_fixture::snapshot()),
        ));
        let mut replay =
            Session::start(input.clone(), edit.revision(), &Breakpoints::default()).unwrap();
        let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
        // document 03 section 1 L19/L20 and document 02 section 3 L52-L54.
        let expected_commands = if source == plan_fixture::DOCUMENT {
            vec![ids[0], ids[1], ids[3], ids[4]]
        } else {
            vec![ids[0], ids[2]]
        };
        let observation = if source == plan_fixture::DOCUMENT {
            ids[2]
        } else {
            ids[1]
        };
        let mut actual = Vec::new();
        while replay.position().location != Location::PlanEnd {
            let position = replay.position();
            if let Some(slot) = position.slot {
                assert_eq!(position.order_basis, &input.order.basis);
                if slot.key == key(1, 1) {
                    // document 03 section 4 L55-L62: observations accompany every slot position.
                    assert_eq!(position.observations, &[observation]);
                }
            }
            if let Location::Command { row, .. } = position.location {
                actual.push(row);
                let planned_row = position.command.unwrap();
                assert!(
                    planned_row
                        .classification
                        .basis
                        .catalog_evidence
                        .iter()
                        .any(|evidence| { matches!(evidence, Evidence::Unverified(_)) })
                );
                if planned_row.direct_wait.is_some() {
                    // HC-153 must remain visible with the plan's Action order evidence.
                    assert!(
                        position
                            .slot
                            .unwrap()
                            .action_order
                            .basis
                            .assumptions
                            .contains(&"HC-153")
                    );
                }
            }
            advance(&mut replay, &[Operation::StepIn]);
        }
        assert_eq!(actual, expected_commands);
        assert_eq!(replay.plan(), input.as_ref());
    }
}

#[test]
fn every_position_kind_has_a_fixed_operation_matrix() {
    let edit = editor(MATRIX);
    let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
    let origins = [
        (vec![], Location::SlotBoundary(key(1, 1))),
        (vec![Operation::StepIn], command(key(1, 1), ids[0])),
        (
            vec![Operation::StepIn, Operation::StepOut],
            Location::SlotEnd(key(1, 1)),
        ),
        (vec![Operation::Continue], Location::PlanEnd),
    ];
    // ux 7 L202-L208 plus T019 decision 3 and documented SlotEnd policy.
    let destinations = [
        [
            Location::PlanEnd,
            Location::SlotBoundary(key(1, 2)),
            command(key(1, 1), ids[0]),
            Location::SlotBoundary(key(2, 1)),
        ],
        [
            Location::PlanEnd,
            command(key(1, 1), ids[1]),
            command(key(1, 1), ids[1]),
            Location::SlotEnd(key(1, 1)),
        ],
        [
            Location::PlanEnd,
            Location::SlotBoundary(key(1, 2)),
            Location::SlotBoundary(key(1, 2)),
            Location::SlotBoundary(key(1, 2)),
        ],
        [Location::PlanEnd; 4],
    ];
    for (origin_index, (prelude, origin)) in origins.iter().enumerate() {
        for (operation_index, operation) in Operation::ALL.into_iter().enumerate() {
            let breakpoints = Breakpoints::default();
            let mut replay = session(&edit, &breakpoints);
            advance(&mut replay, prelude);
            assert_eq!(replay.position().location, *origin);
            if operation == Operation::Pause {
                assert_eq!(
                    replay.availability(operation),
                    Err(Unavailable::NoPauseTarget)
                );
                let result = replay.execute(operation);
                assert_eq!(
                    result.outcome,
                    OperationOutcome::Unavailable(Unavailable::NoPauseTarget)
                );
                assert_eq!(result.position.location, *origin);
            } else if operation == Operation::Stop {
                assert_eq!(replay.availability(operation), Ok(()));
                assert_eq!(replay.execute(operation).outcome, OperationOutcome::Stopped);
                assert_eq!(replay.position().location, *origin);
                assert_eq!(replay.state(), SessionState::Stopped);
                assert_eq!(replay.breakpoint_resolutions().count(), 0);
            } else if origin_index == 3 {
                assert_eq!(replay.availability(operation), Err(Unavailable::PlanEnd));
                assert_eq!(
                    replay.execute(operation).outcome,
                    OperationOutcome::Unavailable(Unavailable::PlanEnd)
                );
                assert_eq!(replay.position().location, *origin);
            } else {
                assert_eq!(replay.availability(operation), Ok(()));
                assert_eq!(
                    replay.execute(operation).position.location,
                    destinations[origin_index][operation_index]
                );
            }
        }
    }
}

#[test]
fn last_command_and_last_slot_end_have_explicit_successors() {
    let edit = editor("1,1,FakeAction,,0,fake\n");
    for operation in [Operation::StepIn, Operation::StepOver] {
        let mut replay = session(&edit, &Breakpoints::default());
        advance(&mut replay, &[Operation::StepIn]);
        // T019 decision 3: after the last command is SlotEnd, not PlanEnd.
        assert_eq!(
            replay.execute(operation).position.location,
            Location::SlotEnd(key(1, 1))
        );
    }
    for operation in [
        Operation::StepIn,
        Operation::StepOver,
        Operation::StepOut,
        Operation::Continue,
    ] {
        let mut replay = session(&edit, &Breakpoints::default());
        advance(&mut replay, &[Operation::StepIn, Operation::StepOut]);
        assert_eq!(
            replay.execute(operation).position.location,
            Location::PlanEnd
        );
    }
}

#[test]
fn uncertain_slot_retains_every_row_and_refuses_to_enter() {
    let edit = editor(
        "1,1,FakeAction,,0,fake\n1,1,UnknownFake,,0,fake\n1,1,FakeExpect,,0,fake\n2,1,FakeAction,,0,fake\n",
    );
    let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
    let mut replay = session(&edit, &Breakpoints::new(ids.iter().copied()));
    // I4; hbs_plan section 4/5; T019 decision 4.
    let position = replay.position();
    assert_eq!(position.location, Location::SlotBoundary(key(1, 1)));
    assert_eq!(position.observations, &[ids[2]]);
    assert!(!position.order_incomplete);
    let issues = match &position.slot.unwrap().action_order.outcome {
        Outcome::Undetermined(issues) => issues,
        Outcome::Determined(_) => panic!("unknown classification must obstruct the whole slot"),
    };
    assert!(
        issues
            .iter()
            .any(|issue| issue.row == Some(ids[1]) && issue.reason == Reason::CommandMissing)
    );
    assert_eq!(
        replay.availability(Operation::StepIn),
        Err(Unavailable::SlotOrderUndetermined {
            slot: key(1, 1),
            issues
        })
    );
    assert!(matches!(
        replay.row(ids[0]).unwrap().disposition,
        RowDisposition::SlotOrderUndetermined { .. }
    ));
    assert!(matches!(
        replay.row(ids[1]).unwrap().disposition,
        RowDisposition::ClassificationUndetermined { .. }
    ));
    assert!(matches!(
        replay.row(ids[2]).unwrap().disposition,
        RowDisposition::Observation { .. }
    ));
    assert_eq!(replay.rows().count(), ids.len());
    for breakpoint in replay.breakpoint_resolutions().take(3) {
        // T019 r2 F3 / decision 5: Action, unknown and Expect rows share this reason.
        assert_eq!(
            breakpoint.resolution,
            Resolution::SlotBoundary {
                location: Location::SlotBoundary(key(1, 1)),
                reason: CoarseReason::SlotOrderUndetermined,
            }
        );
    }
    let result = replay.execute(Operation::StepIn);
    assert!(matches!(
        result.outcome,
        OperationOutcome::Unavailable(Unavailable::SlotOrderUndetermined { .. })
    ));
    assert_eq!(result.position.location, Location::SlotBoundary(key(1, 1)));
    let result = replay.execute(Operation::StepOver);
    assert_eq!(result.position.location, Location::SlotBoundary(key(2, 1)));
    // I4 / T019 decision 4: bypassed unknown interiors are explicitly reported.
    assert_eq!(result.skipped_slots.len(), 1);
    assert_eq!(result.skipped_slots[0].key, key(1, 1));
    assert!(matches!(&result.skipped_slots[0].action_order.outcome,
        Outcome::Undetermined(issues) if issues.iter().any(|issue|
            issue.row == Some(ids[1]) && issue.reason == Reason::CommandMissing)));
}

#[test]
fn unplaced_rows_and_plan_supplied_impact_are_exposed() {
    for gap in [
        "1,x,FakeAction,,0,fake gap\n",
        "x,x,FakeAction,,0,fake gap\n",
    ] {
        let edit = editor(&format!(
            "1,1,FakeAction,,0,fake\n2,1,FakeAction,,0,fake\n{gap}"
        ));
        let input = plan(&edit);
        let gap_id = edit.document().rows()[2].id;
        let mut replay =
            Session::start(input.clone(), edit.revision(), &Breakpoints::new([gap_id])).unwrap();
        // hbs_plan section 4; T019 decision 4: gaps never become invented command positions.
        assert_eq!(replay.gaps(), input.order.gaps);
        assert_eq!(replay.gaps()[0].row, gap_id);
        assert!(!replay.gaps()[0].issues.is_empty());
        assert!(matches!(
            replay.row(gap_id).unwrap().disposition,
            RowDisposition::Unplaced { .. }
        ));
        assert!(matches!(
            replay.breakpoint_resolutions().next().unwrap().resolution,
            Resolution::Unresolved(UnresolvedBreakpoint::Unplaced { .. })
        ));
        assert!(replay.position().order_incomplete);
        assert!(matches!(
            replay.availability(Operation::StepIn),
            Err(Unavailable::SlotOrderUndetermined { .. })
        ));
        advance(&mut replay, &[Operation::StepOver]);
        assert_eq!(
            replay.position().location,
            Location::SlotBoundary(key(2, 1))
        );
        assert_eq!(replay.position().order_incomplete, gap.starts_with('x'));
        let result = replay.execute(Operation::Continue);
        assert_eq!(result.position.location, Location::PlanEnd);
        assert!(result.position.order_incomplete);
        assert_eq!(replay.plan(), input.as_ref());
    }
}

#[test]
fn global_order_gap_marks_every_position_even_with_determined_action_orders() {
    // T019 r2 F1 / decision 1; hbs_plan section 4: unknown TC, known Sequence.
    // Sequence 5 cannot join either known slot, but its execution-order scope is global.
    for tc in ["bad", ""] {
        let edit = editor(&format!(
            "1,1,FakeAction,,0,a\n2,1,FakeAction,,0,b\n{tc},5,FakeAction,,0,c\n"
        ));
        let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
        let mut replay = session(&edit, &Breakpoints::default());
        assert_eq!(replay.gaps().len(), 1);
        assert_eq!(replay.gaps()[0].scope, OrderScope::AllTestCases);
        assert!(
            replay
                .plan()
                .slots
                .iter()
                .all(|slot| { matches!(slot.action_order.outcome, Outcome::Determined(_)) })
        );
        assert_gap_trace(
            &mut replay,
            &[
                (Location::SlotBoundary(key(1, 1)), true),
                (command(key(1, 1), ids[0]), true),
                (Location::SlotEnd(key(1, 1)), true),
                (Location::SlotBoundary(key(2, 1)), true),
                (command(key(2, 1), ids[1]), true),
                (Location::SlotEnd(key(2, 1)), true),
                (Location::PlanEnd, true),
            ],
        );
    }
}

// The expected traces below are written from T019 r2 decisions 1/2, not inferred
// from the implementation's indices, Action-order issues or gap-to-position mapping.
fn assert_gap_trace(replay: &mut Session, expected: &[(Location, bool)]) {
    assert_eq!(
        (
            replay.position().location,
            replay.position().order_incomplete
        ),
        expected[0]
    );
    for &(location, incomplete) in &expected[1..] {
        let result = replay.execute(Operation::StepIn);
        assert_eq!(result.position.location, location);
        assert_eq!(result.position.order_incomplete, incomplete, "{location:?}");
        assert!(matches!(result.outcome, OperationOutcome::Moved { .. }));
        assert!(result.skipped_slots.is_empty());
        assert_eq!(replay.position().order_incomplete, incomplete);
    }
    assert_eq!(replay.position().location, Location::PlanEnd);
}

#[test]
fn unplaced_tc_without_slots_marks_the_initial_boundary_only() {
    // T019 r2 decision 2's exact example: TC 1 has no positions; TC 2 stays enterable.
    let edit = editor("2,1,FakeAction,,0,b\n1,bad,FakeAction,,0,c\n");
    let row = edit.document().rows()[0].id;
    let mut replay = session(&edit, &Breakpoints::default());
    assert_eq!(replay.gaps()[0].scope, OrderScope::TestCase(1));
    assert_gap_trace(
        &mut replay,
        &[
            (Location::SlotBoundary(key(2, 1)), true),
            (command(key(2, 1), row), false),
            (Location::SlotEnd(key(2, 1)), false),
            (Location::PlanEnd, true),
        ],
    );
}

#[test]
fn empty_tc_scopes_mark_only_the_next_first_position_or_plan_end() {
    // T019 r2 decision 2; document 03 section 1 L8 / HC-040: numeric TC order.
    // Cover before, between (two scopes with one successor), after, and no gaps.
    // TC 6 has two slots: an earlier missing TC must not mark its second boundary.
    let cases = [
        (
            "1,bad,FakeAction,,0,gap before\n",
            [
                true, false, false, false, false, false, false, false, false, true,
            ],
        ),
        (
            "3,bad,FakeAction,,0,gap between\n5,bad,FakeAction,,0,another gap\n",
            [
                false, false, false, true, false, false, false, false, false, true,
            ],
        ),
        (
            "7,bad,FakeAction,,0,gap after\n",
            [
                false, false, false, false, false, false, false, false, false, true,
            ],
        ),
        ("", [false; 10]),
    ];
    for (gaps, incomplete) in cases {
        let edit = editor(&format!(
            "6,2,FakeAction,,0,c\n2,1,FakeAction,,0,a\n6,1,FakeAction,,0,b\n{gaps}"
        ));
        let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
        let mut replay = session(&edit, &Breakpoints::default());
        let locations = [
            Location::SlotBoundary(key(2, 1)),
            command(key(2, 1), ids[1]),
            Location::SlotEnd(key(2, 1)),
            Location::SlotBoundary(key(6, 1)),
            command(key(6, 1), ids[2]),
            Location::SlotEnd(key(6, 1)),
            Location::SlotBoundary(key(6, 2)),
            command(key(6, 2), ids[0]),
            Location::SlotEnd(key(6, 2)),
            Location::PlanEnd,
        ];
        let expected: Vec<_> = locations.into_iter().zip(incomplete).collect();
        assert_gap_trace(&mut replay, &expected);
    }
}

#[test]
fn unknown_boundary_is_reported_as_skipped_only_when_its_interior_is_bypassed() {
    let edit = editor("1,1,FakeAction,,0,fake\n1,2,UnknownFake,,0,fake\n1,3,FakeAction,,0,fake\n");
    let unknown = edit.document().rows()[1].id;
    let mut replay = session(&edit, &Breakpoints::new([unknown]));
    // T019 decisions 4/5/7: arriving at the coarse breakpoint has not bypassed it.
    let arrived = replay.execute(Operation::Continue);
    assert_eq!(arrived.position.location, Location::SlotBoundary(key(1, 2)));
    assert!(arrived.skipped_slots.is_empty());
    let leaving = replay.execute(Operation::Continue);
    assert_eq!(leaving.position.location, Location::PlanEnd);
    assert_eq!(leaving.skipped_slots.len(), 1);
    assert_eq!(leaving.skipped_slots[0].key, key(1, 2));
    assert!(matches!(&leaving.skipped_slots[0].action_order.outcome,
        Outcome::Undetermined(issues) if issues.iter().any(|issue| issue.row == Some(unknown))));
}

#[test]
fn empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps() {
    for (source, incomplete) in [
        ("", false),
        (HEADER, false),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description\nx,x,FakeAction,,0,fake\n",
            true,
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,x,FakeAction,,0,fake\n",
            true,
        ),
    ] {
        let edit = Editor::new(Document::from_text(source));
        let input = plan(&edit);
        for operation in Operation::ALL {
            let mut replay =
                Session::start(input.clone(), edit.revision(), &Breakpoints::default()).unwrap();
            // T019 AC10/13; I4: no row count or gap may turn into a default slot.
            assert_eq!(replay.position().location, Location::PlanEnd);
            // T019 r2 F2 / decision 2: even a gap with no reachable slot remains visible.
            assert_eq!(replay.position().order_incomplete, incomplete);
            assert_eq!(replay.gaps(), input.order.gaps);
            if operation == Operation::Stop {
                assert_eq!(replay.execute(operation).outcome, OperationOutcome::Stopped);
            } else if operation == Operation::Pause {
                assert_eq!(
                    replay.execute(operation).outcome,
                    OperationOutcome::Unavailable(Unavailable::NoPauseTarget)
                );
            } else {
                assert_eq!(
                    replay.availability(operation),
                    Err(Unavailable::NothingToWalk {
                        gaps: &input.order.gaps
                    })
                );
                assert_eq!(
                    replay.execute(operation).outcome,
                    OperationOutcome::Unavailable(Unavailable::NothingToWalk {
                        gaps: &input.order.gaps
                    })
                );
            }
            assert_eq!(replay.position().location, Location::PlanEnd);
            assert_eq!(replay.position().order_incomplete, incomplete);
        }
    }
}

#[test]
fn skipping_operations_stop_at_intermediate_breakpoints_and_can_leave_the_hit() {
    let edit = editor(MATRIX);
    let id = edit.document().rows()[1].id;
    // T019 decision 7: skipped commands remain breakpoint targets.
    for operation in [Operation::Continue, Operation::StepOver, Operation::StepOut] {
        let mut replay = session(&edit, &Breakpoints::new([id]));
        let result = replay.execute(operation);
        assert_eq!(result.position.location, command(key(1, 1), id));
        assert_eq!(
            result.outcome,
            OperationOutcome::Moved {
                hit_breakpoints: &[id]
            }
        );
        assert_eq!(
            replay.execute(Operation::Continue).position.location,
            Location::PlanEnd
        );
    }
    let mut replay = session(&edit, &Breakpoints::new([id]));
    advance(&mut replay, &[Operation::StepIn]);
    assert_eq!(
        replay.execute(Operation::StepOut).position.location,
        command(key(1, 1), id)
    );
}

#[test]
fn breakpoints_resolve_immediately_and_shared_boundary_members_remain_independent() {
    let edit = editor(
        "1,1,FakeAction,,0,fake\n1,2,FakeExpect,,0,fake\n1,2,FakeExpect,,0,fake\n1,3,Wait,waitTime=1,0,fake\n",
    );
    let ids: Vec<_> = edit.document().rows().iter().map(|row| row.id).collect();
    let mut breakpoints = Breakpoints::new([ids[1], ids[2], ids[1]]);
    let mut replay = session(&edit, &breakpoints);
    // T019 decisions 5/6; interfaces 4.8 L123: Expect is coarser than its row.
    assert_eq!(breakpoints.rows(), &[ids[1], ids[2]]);
    for resolved in replay.breakpoint_resolutions() {
        assert_eq!(resolved.source, Source::Plan);
        assert_eq!(
            resolved.resolution,
            Resolution::SlotBoundary {
                location: Location::SlotBoundary(key(1, 2)),
                reason: CoarseReason::Observation
            }
        );
    }
    let disabled = replay.set_breakpoint(&mut breakpoints, ids[1], false);
    assert!(matches!(
        disabled.resolution,
        Resolution::SlotBoundary { .. }
    ));
    assert_eq!(breakpoints.rows(), &[ids[2]]);
    let result = replay.execute(Operation::Continue);
    assert_eq!(result.position.location, Location::SlotBoundary(key(1, 2)));
    assert_eq!(
        result.outcome,
        OperationOutcome::Moved {
            hit_breakpoints: &[ids[2]]
        }
    );
    let added = replay.set_breakpoint(&mut breakpoints, ids[3], true);
    assert_eq!(
        added.resolution,
        Resolution::Command(command(key(1, 3), ids[3]))
    );
    assert_eq!(
        replay.execute(Operation::Continue).position.location,
        command(key(1, 3), ids[3])
    );
    breakpoints.set(ids[3], false);
    replay.replace_breakpoints(&breakpoints);
    assert_eq!(
        replay.execute(Operation::Continue).position.location,
        Location::PlanEnd
    );
    let before = breakpoints.clone();
    replay.execute(Operation::Stop);
    assert_eq!(breakpoints, before);
    assert_eq!(replay.breakpoint_resolutions().count(), before.rows().len());
}

#[test]
fn breakpoint_at_initial_boundary_does_not_prevent_leaving() {
    let edit = editor("1,1,FakeExpect,,0,fake\n2,1,FakeAction,,0,fake\n");
    let id = edit.document().rows()[0].id;
    let mut replay = session(&edit, &Breakpoints::new([id]));
    // T019 decisions 7/9: current-position hits are excluded when advancing.
    assert_eq!(
        replay.position().location,
        Location::SlotBoundary(key(1, 1))
    );
    assert_eq!(
        replay.execute(Operation::Continue).position.location,
        Location::PlanEnd
    );
}

#[test]
fn deleted_or_commented_rows_stay_unresolved_and_undo_restores_the_breakpoint() {
    for replace_with_comment in [false, true] {
        let mut edit = editor("1,1,FakeAction,,0,fake\n2,1,FakeAction,,0,fake\n");
        let row = edit.document().rows()[0].id;
        let breakpoints = Breakpoints::new([row]);
        let original = session(&edit, &breakpoints);
        assert!(matches!(
            original.breakpoint_resolutions().next().unwrap().resolution,
            Resolution::Command(_)
        ));
        let change = if replace_with_comment {
            Edit::Replace {
                span: edit.document().rows()[0].span,
                text: "# fake comment".into(),
            }
        } else {
            Edit::DeleteRow { row }
        };
        edit.apply(&[change]).unwrap();
        let after = session(&edit, &breakpoints);
        // hbs_doc 6.4 items 4/5; T019 AC17: retain the requested missing row ID.
        assert_eq!(
            after.breakpoint_resolutions().next().unwrap().resolution,
            Resolution::Unresolved(UnresolvedBreakpoint::RowAbsent)
        );
        assert_eq!(breakpoints.rows(), &[row]);
        edit.undo().unwrap();
        let restored = session(&edit, &breakpoints);
        assert!(matches!(
            restored.breakpoint_resolutions().next().unwrap().resolution,
            Resolution::Command(_)
        ));
        assert_ne!(restored.revision(), original.revision());
    }
}

#[test]
fn absent_foreign_row_id_is_reported_and_preserved() {
    let edit = editor("1,1,FakeAction,,0,fake\n");
    let other = editor(MATRIX);
    let absent = other.document().rows()[4].id;
    let breakpoints = Breakpoints::new([absent]);
    let replay = session(&edit, &breakpoints);
    // IDs are document-local; this ID is absent, not an identity comparison across documents.
    assert_eq!(
        replay.breakpoint_resolutions().next().unwrap().resolution,
        Resolution::Unresolved(UnresolvedBreakpoint::RowAbsent)
    );
    assert_eq!(breakpoints.rows(), &[absent]);
    assert!(replay.row(absent).is_none());
}

#[test]
fn revision_and_exact_catalog_changes_make_staleness_sticky_and_stop_still_works() {
    let mut edit = editor(MATRIX);
    let input = plan(&edit);
    let revision = edit.revision();
    let mut replay = Session::start(input.clone(), revision, &Breakpoints::default()).unwrap();
    advance(&mut replay, &[Operation::StepIn]);
    let location = replay.position().location;
    assert_eq!(
        replay.observe_inputs(revision, input.inputs.catalog.as_ref()),
        Freshness::Current
    );
    edit.apply(&[Edit::SetCell {
        row: edit.document().rows()[0].id,
        column: Column::Description,
        value: "fake changed".into(),
    }])
    .unwrap();
    edit.undo().unwrap();
    // interfaces 4.8 L122 and hbs_doc 6.3: equal content after undo is a new revision.
    assert_eq!(edit.document().source(), input.inputs.document_source);
    assert_eq!(
        replay.observe_inputs(edit.revision(), input.inputs.catalog.as_ref()),
        Freshness::Stale
    );
    assert_eq!(
        replay.observe_inputs(revision, input.inputs.catalog.as_ref()),
        Freshness::Stale
    );
    assert_eq!(replay.freshness(), Freshness::Stale);
    assert_eq!(replay.position().freshness, Freshness::Stale);
    for operation in [
        Operation::Continue,
        Operation::StepIn,
        Operation::StepOver,
        Operation::StepOut,
    ] {
        assert_eq!(replay.availability(operation), Err(Unavailable::Stale));
        let result = replay.execute(operation);
        assert_eq!(
            result.outcome,
            OperationOutcome::Unavailable(Unavailable::Stale)
        );
        assert_eq!(result.position.location, location);
    }
    assert_eq!(
        replay.execute(Operation::Pause).outcome,
        OperationOutcome::Unavailable(Unavailable::NoPauseTarget)
    );
    assert_eq!(
        replay.execute(Operation::Stop).outcome,
        OperationOutcome::Stopped
    );
    assert_eq!(replay.position().location, location);
    for operation in Operation::ALL {
        let expected = if operation == Operation::Pause {
            Unavailable::NoPauseTarget
        } else {
            Unavailable::Stopped
        };
        assert_eq!(replay.availability(operation), Err(expected));
        assert_eq!(
            replay.execute(operation).outcome,
            OperationOutcome::Unavailable(expected)
        );
    }

    // hbs_plan section 2: unchanged version strings cannot identify changed command records.
    let mut changed = input.inputs.catalog.clone().unwrap();
    changed.commands[0].name = "FakeChangedSameVersions".into();
    assert_eq!(
        changed.versions,
        input.inputs.catalog.as_ref().unwrap().versions
    );
    let mut by_catalog = Session::start(input.clone(), revision, &Breakpoints::default()).unwrap();
    assert_eq!(
        by_catalog.observe_inputs(revision, Some(&changed)),
        Freshness::Stale
    );
    let mut by_absence = Session::start(input, revision, &Breakpoints::default()).unwrap();
    assert_eq!(by_absence.observe_inputs(revision, None), Freshness::Stale);
}

#[test]
fn absent_catalog_and_available_empty_catalog_remain_distinct_inputs() {
    let edit = editor(MATRIX);
    let no_catalog = Arc::new(hbs_plan::calculate(edit.document(), None));
    let fake = replay_fixture::snapshot();
    let empty = Catalog::new(fake.versions().clone(), Vec::new());
    let empty_input = hbs_plan::calculate(edit.document(), Some(&empty));
    let mut replay = Session::start(no_catalog, edit.revision(), &Breakpoints::default()).unwrap();
    // hbs_plan section 2: None means no snapshot; Some(empty) is a supplied snapshot.
    assert_eq!(
        replay.observe_inputs(edit.revision(), None),
        Freshness::Current
    );
    assert_eq!(
        replay.observe_inputs(edit.revision(), empty_input.inputs.catalog.as_ref()),
        Freshness::Stale
    );
}

#[test]
fn malformed_public_plans_are_rejected_without_repair() {
    let edit = editor(MATRIX);
    let input = plan(&edit);
    let row = input.rows[0].id;
    let revision = edit.revision();
    let reject = |candidate: Plan, expected: InvalidPlan| {
        assert_eq!(
            Session::start(Arc::new(candidate), revision, &Breakpoints::default()).err(),
            Some(expected)
        );
    };
    // ER-5 and T019 AC14: malformed external DTOs must not panic or invent repairs.
    let mut candidate = input.as_ref().clone();
    candidate.rows.push(candidate.rows[0].clone());
    reject(candidate, InvalidPlan::DuplicateRow(row));
    let mut candidate = input.as_ref().clone();
    candidate.slots.push(candidate.slots[0].clone());
    reject(candidate, InvalidPlan::DuplicateSlot(key(1, 1)));
    let mut candidate = input.as_ref().clone();
    candidate.order.known_slots.clear();
    reject(candidate, InvalidPlan::SlotOrderMismatch);
    let mut candidate = input.as_ref().clone();
    candidate.slots[0].action_order.outcome = Outcome::Determined(vec![input.rows[2].id]);
    reject(candidate, InvalidPlan::InvalidActionOrder(key(1, 1)));
    let mut candidate = input.as_ref().clone();
    candidate.slots[0].action_order.outcome = Outcome::Undetermined(Vec::new());
    reject(candidate, InvalidPlan::EmptyUncertainty);
}
