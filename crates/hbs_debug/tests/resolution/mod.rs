use std::sync::Arc;

use hbs_debug::*;
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{runnable_s1_boot, runnable_s3_cycle, runnable_suite};
use hbs_schema::StepRef;
use hbs_text::{LineId, fixtures::document_lf};
use proptest::prelude::*;

use crate::behavior::{basis, reach, step};
use crate::support::line_ids;

fn suite_ids() -> Vec<LineId> {
    document_lf(include_str!(
        "../../../../fixtures/s2/example/tests/suite.hbt"
    ))
    .lines()
    .iter()
    .map(|line| line.id)
    .collect()
}

#[test]
fn resolution_moves_windows_and_block_heads_and_preserves_reasons() {
    let plan = runnable_suite();
    let ids = suite_ids();
    let heads = [
        BlockHead {
            line: ids[5],
            of: HeadOf::FileSetup,
        },
        BlockHead {
            line: ids[9],
            of: HeadOf::FileTeardown,
        },
        BlockHead {
            line: ids[45],
            of: HeadOf::TestTeardown { test: 2 },
        },
        BlockHead {
            line: ids[50],
            of: HeadOf::TestSetup { test: 99 },
        },
        BlockHead {
            line: ids[14],
            of: HeadOf::TestSetup { test: 1 },
        },
    ];
    let cases = [
        (7, Some((7, false)), None),
        (16, Some((16, false)), None),
        (17, Some((17, false)), None),
        (18, Some((17, true)), None),
        (19, Some((17, true)), None),
        (20, Some((17, true)), None),
        (21, Some((17, true)), None),
        (22, Some((17, true)), None),
        (23, Some((17, true)), None),
        (24, Some((24, false)), None),
        (25, Some((25, false)), None),
        (26, Some((25, true)), None),
        (27, Some((27, false)), None),
        (28, Some((29, true)), None),
        (38, Some((39, true)), None),
        (13, Some((16, true)), None),
        (6, Some((7, true)), None),
        (10, Some((11, true)), None),
        (46, Some((47, true)), None),
        (36, None, Some(NotSettable::Watch)),
        (49, None, Some(NotSettable::EmptyBlock)),
        (15, None, Some(NotSettable::EmptyBlock)),
        (51, None, Some(NotSettable::NotInPlan)),
        (1, None, Some(NotSettable::NotInPlan)),
        (2, None, Some(NotSettable::NotInPlan)),
        (5, None, Some(NotSettable::NotInPlan)),
        (14, None, Some(NotSettable::NotInPlan)),
    ];
    let mut set = Breakpoints::new();
    for &(line, _, _) in &cases {
        set.set(ids[line - 1]);
    }
    let resolved = resolve_breakpoints(
        &plan,
        &DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &heads,
        },
    )
    .expect("known plan");
    assert_eq!(resolved.len(), cases.len());
    for ((breakpoint, actual), &(line, target, reason)) in resolved.into_iter().zip(&cases) {
        assert_eq!(breakpoint, Breakpoint::Set(ids[line - 1]));
        let expected = match target {
            Some((to, moved)) => {
                let nodes = vec![step(&plan, to, None)];
                if moved {
                    Resolution::Moved {
                        to: ids[to as usize - 1],
                        nodes,
                    }
                } else {
                    Resolution::At { nodes }
                }
            }
            None => Resolution::NotSettable(reason.expect("reason for no target")),
        };
        assert_eq!(actual, expected, "line {line}");
    }
    let selected = plan.with_selected(vec![1]).expect("second test");
    let resolved = resolve_breakpoints(
        &selected,
        &DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &heads,
        },
    )
    .expect("known plan");
    assert_eq!(
        resolved[1].1,
        Resolution::NotSettable(NotSettable::NotSelected)
    );
    assert_eq!(
        resolved[0].1,
        Resolution::At {
            nodes: vec![step(&selected, 7, None)]
        },
        "file setup still selected"
    );
    let none = selected.with_selected(vec![]).expect("empty");
    assert_eq!(
        resolve_breakpoints(
            &none,
            &DebugDocument {
                file: 0,
                breakpoints: &set,
                heads: &heads
            }
        )
        .expect("known plan")[0]
            .1,
        Resolution::NotSettable(NotSettable::NotSelected)
    );
}

#[test]
fn for_each_and_call_windows_resolve_without_iteration_positions() {
    let plan = runnable_s3_cycle();
    let ids: Vec<_> = document_lf(include_str!(
        "../../../../fixtures/s2/example/tests/s3_cycle.hbt"
    ))
    .lines()
    .iter()
    .map(|line| line.id)
    .collect();
    let mut set = Breakpoints::new();
    for line in [22, 23, 24, 25, 26, 29, 30] {
        set.set(ids[line - 1]);
    }
    let actual = resolve_breakpoints(
        &plan,
        &DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &[],
        },
    )
    .expect("known plan");
    for ((_, actual), (line, moved)) in actual.into_iter().zip([
        (23, true),
        (24, true),
        (24, false),
        (24, true),
        (24, true),
        (29, false),
        (30, false),
    ]) {
        let nodes = vec![step(&plan, line, None)];
        assert_eq!(
            actual,
            if moved {
                Resolution::Moved {
                    to: ids[line as usize - 1],
                    nodes,
                }
            } else {
                Resolution::At { nodes }
            }
        );
    }
}

#[test]
fn steps_stop_at_first_crossed_breakpoint_and_report_all_aliases_in_set_order() {
    let plan = runnable_suite();
    let ids = suite_ids();
    let mut set = Breakpoints::new();
    for line in [23, 17, 19, 29] {
        set.set(ids[line - 1]);
    }
    let mut replay = Replay::start(
        Arc::new(plan.clone()),
        basis(),
        &[DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &[],
        }],
    )
    .expect("known plan");
    assert_eq!(
        replay.execute(Operation::Continue),
        ReplayOutcome::Moved {
            hit: vec![(0, ids[22]), (0, ids[16]), (0, ids[18])]
        }
    );
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 17, None))
    );
    assert_eq!(
        replay.execute(Operation::StepOver),
        ReplayOutcome::Moved { hit: vec![] }
    );
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 24, None)),
        "windows have no separate place"
    );
    for round in 1..=3 {
        assert_eq!(
            replay.execute(Operation::StepOut),
            ReplayOutcome::Moved {
                hit: vec![(0, ids[28])]
            }
        );
        assert_eq!(
            replay.position().location,
            Location::Before(step(&plan, 29, Some(round)))
        );
    }
    replay.execute(Operation::StepOut);
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 38, None))
    );

    let plan = runnable_s1_boot();
    let test = &plan.plan().tests()[0];
    let hbs_plan::PlanNodeKind::Step(first) = &test.body[0].kind else {
        panic!("hand step")
    };
    let mut set = Breakpoints::new();
    set.set(first.nodes[1].source.line);
    for operation in [Operation::StepOver, Operation::StepOut, Operation::Continue] {
        let mut replay = Replay::start(
            Arc::new(plan.clone()),
            basis(),
            &[DebugDocument {
                file: 0,
                breakpoints: &set,
                heads: &[],
            }],
        )
        .expect("known plan");
        assert_eq!(
            replay.execute(operation),
            ReplayOutcome::Moved {
                hit: vec![(0, first.nodes[1].source.line)]
            }
        );
        assert_eq!(
            replay.position().location,
            Location::Before(step(&plan, 12, None))
        );
    }
}

/// The plan-form nodes `set` resolves to in the first file of `plan` (section 3.2): what a
/// caller that resolved its documents itself gives `Replay::start_at_nodes`.
fn resolved_nodes(plan: &RunnablePlan, set: &Breakpoints) -> Vec<StepRef> {
    let document = DebugDocument {
        file: 0,
        breakpoints: set,
        heads: &[],
    };
    let resolved = match resolve_breakpoints(plan, &document) {
        Ok(resolved) => resolved,
        Err(error) => panic!("hand plan: {error:?}"),
    };
    resolved
        .into_iter()
        .flat_map(|(_, resolution)| match resolution {
            Resolution::At { nodes } | Resolution::Moved { nodes, .. } => nodes,
            Resolution::NotSettable(_) | Resolution::Lost | Resolution::Off => Vec::new(),
        })
        .collect()
}

/// FX-REPLAY (section 4.4). A replay opened at the nodes its documents' breakpoints resolve to
/// stops where the replay opened with those documents stops, Continue after Continue to the
/// end, with every test chosen and with the first test only; each stop's `hit` names the line of
/// the node it stops at. Catches a replay that ignores the nodes it was given, one that stops
/// at a node of a test the run does not choose, and a `hit` that names another line.
#[test]
fn a_replay_opened_at_resolved_nodes_stops_where_the_documents_replay_stops() {
    let ids = suite_ids();
    let mut set = Breakpoints::new();
    for line in [23, 17, 19, 29, 38] {
        set.set(ids[line - 1]);
    }
    let all = runnable_suite();
    assert!(all.plan().tests().len() > 1, "the hand plan has two tests");
    // The nodes of every test, given to a replay that chooses the first test only too.
    let nodes = resolved_nodes(&all, &set);
    let first = all.clone().with_selected(vec![0]).expect("in plan order");
    let mut stops = Vec::new();
    for plan in [all, first] {
        let document = DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &[],
        };
        let mut by_documents =
            Replay::start(Arc::new(plan.clone()), basis(), &[document]).expect("known plan");
        let mut by_nodes =
            Replay::start_at_nodes(Arc::new(plan.clone()), basis(), &nodes).expect("known plan");
        let mut lines = Vec::new();
        loop {
            let expected = by_documents.execute(Operation::Continue);
            let actual = by_nodes.execute(Operation::Continue);
            assert_eq!(by_nodes.position(), by_documents.position());
            match (expected, actual) {
                (ReplayOutcome::Moved { hit: expected }, ReplayOutcome::Moved { hit: actual }) => {
                    assert_eq!(expected.is_empty(), actual.is_empty());
                    let Location::Before(at) = by_nodes.position().location else {
                        assert!(actual.is_empty(), "the end has no node");
                        continue;
                    };
                    lines.push(at.line);
                    let named: Vec<_> = actual
                        .iter()
                        .map(|(file, line)| (*file, ids.iter().position(|id| id == line)))
                        .collect();
                    assert_eq!(named, [(0, Some(at.line as usize - 1))]);
                }
                (ReplayOutcome::Unavailable(expected), ReplayOutcome::Unavailable(actual)) => {
                    assert_eq!(actual, expected);
                    break;
                }
                other => panic!("the two replays answered apart: {other:?}"),
            }
        }
        stops.push(lines);
    }
    assert!(stops[0].len() > stops[1].len(), "{stops:?}");
}

#[test]
fn leaving_a_group_uses_its_frame_and_does_not_skip_the_next_iteration() {
    let plan = runnable_s3_cycle();
    let mut replay = crate::behavior::replay(&plan);
    reach(&mut replay, 8);
    replay.execute(Operation::StepOut);
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 23, Some(2)))
    );
    replay.execute(Operation::StepIn);
    replay.execute(Operation::StepOut);
    assert_eq!(
        replay.position().location,
        Location::Before(step(&plan, 23, Some(3))),
        "call head belongs to enclosing step"
    );
}

#[test]
fn reattachment_keeps_lost_lineage_and_deduplicates_new_sets_stably() {
    let ids = line_ids(5);
    let mut set = Breakpoints::new();
    for at in [2, 0, 1, 3] {
        set.set(ids[at]);
    }
    let mapping = LineMapping {
        links: vec![
            (ids[2], Some(ids[4])),
            (ids[0], None),
            (ids[1], Some(ids[4])),
        ],
    };
    let mut next = reattach(&set, &mapping).expect("unique old lines");
    assert_eq!(
        next.entries(),
        [
            Breakpoint::Set(ids[4]),
            Breakpoint::Lost(ids[0]),
            Breakpoint::Lost(ids[3])
        ]
    );
    next.set(ids[0]);
    assert!(next.clear(ids[0]));
    let mapped = reattach(
        &next,
        &LineMapping {
            links: vec![
                (ids[0], Some(ids[1])),
                (ids[3], Some(ids[2])),
                (ids[4], Some(ids[2])),
            ],
        },
    )
    .expect("unique old lines");
    assert_eq!(
        mapped.entries(),
        [
            Breakpoint::Set(ids[2]),
            Breakpoint::Lost(ids[0]),
            Breakpoint::Lost(ids[3])
        ]
    );
    assert_eq!(
        reattach(
            &Breakpoints::new(),
            &LineMapping {
                links: vec![(ids[1], None), (ids[1], Some(ids[2]))]
            }
        ),
        Err(DebugError::LineTwice { line: ids[1] })
    );
    let plan = runnable_suite();
    let lost = reattach(&set, &LineMapping { links: vec![] }).expect("empty mapping");
    assert!(
        resolve_breakpoints(
            &plan,
            &DebugDocument {
                file: 0,
                breakpoints: &lost,
                heads: &[]
            }
        )
        .expect("known file")
        .iter()
        .all(|(_, resolution)| *resolution == Resolution::Lost)
    );
}

/// The lines a replay of `plan` with `set` as the breakpoints of its first file stops at,
/// Continue after Continue to the end.
fn replay_stops(plan: &RunnablePlan, set: &Breakpoints) -> Vec<u32> {
    let document = DebugDocument {
        file: 0,
        breakpoints: set,
        heads: &[],
    };
    let mut replay = match Replay::start(Arc::new(plan.clone()), basis(), &[document]) {
        Ok(replay) => replay,
        Err(error) => panic!("hand plan: {error:?}"),
    };
    let mut lines = Vec::new();
    while let ReplayOutcome::Moved { hit } = replay.execute(Operation::Continue) {
        if let Location::Before(at) = replay.position().location
            && !hit.is_empty()
        {
            lines.push(at.line);
        }
    }
    lines
}

/// UXR-C4 (ACC-7.47, `hbs_debug.md` 「시험」). An `Off` breakpoint resolves to `Off` with no
/// nodes, and a replay with it stops where a replay without it stops; turned on, it resolves as
/// a fresh `Set` on that line does and the replay stops there again. A resolution that resolves
/// an `Off` line, or a replay that stops at it, fails here.
#[test]
fn an_off_breakpoint_resolves_to_off_and_a_replay_does_not_stop_there() {
    let plan = runnable_suite();
    let ids = suite_ids();
    let mut with_off = Breakpoints::new();
    with_off.set(ids[16]);
    with_off.set(ids[23]);
    with_off.set_enabled(ids[16], false);
    let mut without = Breakpoints::new();
    without.set(ids[23]);
    let resolved = resolve_breakpoints(
        &plan,
        &DebugDocument {
            file: 0,
            breakpoints: &with_off,
            heads: &[],
        },
    )
    .expect("known file");
    assert_eq!(resolved[0], (Breakpoint::Off(ids[16]), Resolution::Off));
    assert!(matches!(resolved[1].1, Resolution::At { .. }));
    let stops_off = replay_stops(&plan, &with_off);
    assert_eq!(stops_off, replay_stops(&plan, &without));
    assert!(!stops_off.contains(&17), "{stops_off:?}");
    let mut turned_on = with_off.clone();
    assert!(turned_on.set_enabled(ids[16], true));
    let mut fresh = Breakpoints::new();
    fresh.set(ids[16]);
    let document = |set| DebugDocument {
        file: 0,
        breakpoints: set,
        heads: &[],
    };
    let on = resolve_breakpoints(&plan, &document(&turned_on)).expect("known file");
    let alone = resolve_breakpoints(&plan, &document(&fresh)).expect("known file");
    assert_eq!(on[0], alone[0]);
    assert!(replay_stops(&plan, &turned_on).contains(&17));
}

/// UXR-C4. Reattaching keeps an `Off` breakpoint off on its new line, makes one with no new line
/// `Lost`, and keeps the first entry when an `Off` and a `Set` go to one new line. A reattach that
/// turns `Off` into `Set`, or drops it, fails here.
#[test]
fn reattaching_keeps_an_off_breakpoint_off() {
    let ids = line_ids(6);
    let mut set = Breakpoints::new();
    for at in [0, 1, 2, 3] {
        set.set(ids[at]);
    }
    set.set_enabled(ids[0], false);
    set.set_enabled(ids[2], false);
    let mapping = LineMapping {
        links: vec![
            (ids[0], Some(ids[4])),
            (ids[1], None),
            (ids[2], Some(ids[5])),
            (ids[3], Some(ids[5])),
        ],
    };
    let next = reattach(&set, &mapping).expect("unique old lines");
    assert_eq!(
        next.entries(),
        [
            Breakpoint::Off(ids[4]),
            Breakpoint::Lost(ids[1]),
            Breakpoint::Off(ids[5]),
        ]
    );
}
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn reattachment_preserves_first_insertion_under_many_to_one_maps(order in proptest::collection::vec(0usize..12, 0..50), destinations in proptest::collection::vec(proptest::option::of(0usize..5), 12)) {
        let ids = line_ids(20);
        let mut set = Breakpoints::new();
        let mut ordered = Vec::new();
        for at in order { set.set(ids[at]); if !ordered.contains(&at) { ordered.push(at); } }
        let mapping = LineMapping { links: destinations.iter().enumerate().map(|(at, target)| (ids[at], target.map(|target| ids[12 + target]))).collect() };
        let actual = reattach(&set, &mapping).expect("each old line once");
        let mut expected = Vec::new();
        let mut retained = Vec::new();
        for at in ordered {
            match destinations[at] {
                Some(target) if !retained.contains(&target) => { retained.push(target); expected.push(Breakpoint::Set(ids[12 + target])); }
                Some(_) => {}
                None => expected.push(Breakpoint::Lost(ids[at])),
            }
        }
        prop_assert_eq!(actual.entries(), expected.as_slice());
    }
}
