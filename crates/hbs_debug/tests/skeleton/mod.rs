//! The stage-3 skeleton of the bodies (`hbs_debug.md` 9). The contract row (package S3-C4,
//! row d) adds `resolve_breakpoints`, `reattach`, `Replay::start` and `Live::start` without a
//! body: every call answers `DebugError::NotInThisStage`. The implementation package S3-N7
//! removes this module together with the stubs and tests sections 3 to 6 in its place.

use std::sync::Arc;

use hbs_debug::{
    Basis, BlockHead, Breakpoints, DebugDocument, DebugError, HeadOf, LineMapping, Live, Replay,
    reattach, resolve_breakpoints,
};
use hbs_plan::RunnablePlan;
use hbs_schema::{ClockName, Source};

use crate::support::{line_ids, plans, revision};

/// A breakpoint on the line of every test of the plan and of every node of their bodies.
fn on_every_test_and_body_line(plan: &RunnablePlan) -> Breakpoints {
    let mut set = Breakpoints::new();
    for test in plan.plan().tests() {
        set.set(test.source.line);
        for node in &test.body {
            set.set(node.source.line);
        }
    }
    set
}

/// The documents a call gets: the first plan file with breakpoints on its lines and a block
/// head, and the same file with nothing.
fn documents(set: &Breakpoints, heads: &[BlockHead]) -> Vec<(Breakpoints, Vec<BlockHead>)> {
    vec![
        (set.clone(), heads.to_vec()),
        (Breakpoints::new(), Vec::new()),
    ]
}

/// Resolution answers the stage error for the three stage-2 plans, with and without
/// breakpoints. A stub that answers resolutions (or any other error) for one of them fails.
#[test]
fn resolving_breakpoints_answers_the_stage_error() {
    let heads = [BlockHead {
        line: line_ids(1)[0],
        of: HeadOf::TestTeardown { test: 1 },
    }];
    for (name, plan) in plans() {
        let set = on_every_test_and_body_line(&plan);
        assert!(
            !set.entries().is_empty(),
            "{name}: the plan has lines to set"
        );
        for (breakpoints, heads) in documents(&set, &heads) {
            let document = DebugDocument {
                file: 0,
                breakpoints: &breakpoints,
                heads: &heads,
            };
            assert_eq!(
                resolve_breakpoints(&plan, &document),
                Err(DebugError::NotInThisStage),
                "{name}: {} breakpoints",
                breakpoints.entries().len()
            );
        }
    }
}

/// Reattaching answers the stage error for an empty set, a set with a mapping to new lines and
/// to none, and a mapping that names an old line twice (the body's `LineTwice`). A stub that
/// gives a set back for one of them fails.
#[test]
fn reattaching_answers_the_stage_error() {
    let ids = line_ids(4);
    let mut set = Breakpoints::new();
    set.set(ids[0]);
    set.set(ids[1]);
    let mappings = [
        LineMapping { links: Vec::new() },
        LineMapping {
            links: vec![(ids[0], Some(ids[2])), (ids[1], None)],
        },
        LineMapping {
            links: vec![(ids[0], Some(ids[2])), (ids[0], Some(ids[3]))],
        },
    ];
    for breakpoints in [Breakpoints::new(), set] {
        for mapping in &mappings {
            assert_eq!(
                reattach(&breakpoints, mapping),
                Err(DebugError::NotInThisStage),
                "{} breakpoints, {} links",
                breakpoints.entries().len(),
                mapping.links.len()
            );
        }
    }
}

/// A replay does not open in this stage: no `Replay` value exists in the skeleton. A stub that
/// opens one, or answers another error, fails.
#[test]
fn a_replay_answers_the_stage_error() {
    for (name, plan) in plans() {
        let set = on_every_test_and_body_line(&plan);
        let document = DebugDocument {
            file: 0,
            breakpoints: &set,
            heads: &[],
        };
        let plan = Arc::new(plan);
        for basis in [
            Basis {
                documents: Vec::new(),
            },
            Basis {
                documents: vec![(0, revision())],
            },
        ] {
            let opened = Replay::start(Arc::clone(&plan), basis, &[document]);
            assert!(
                matches!(opened, Err(DebugError::NotInThisStage)),
                "{name}: {opened:?}"
            );
        }
        let opened = Replay::start(
            Arc::clone(&plan),
            Basis {
                documents: Vec::new(),
            },
            &[],
        );
        assert!(
            matches!(opened, Err(DebugError::NotInThisStage)),
            "{name} without documents: {opened:?}"
        );
    }
}

/// A mirror does not open in this stage, for either source and any clock. A stub that opens
/// one, or answers another error, fails.
#[test]
fn a_mirror_answers_the_stage_error() {
    for (name, plan) in plans() {
        let plan = Arc::new(plan);
        for (source, clock) in [
            (Source::Simulated, ClockName::Virtual),
            (Source::Simulated, ClockName::Engine),
            (Source::Bench, ClockName::Engine),
        ] {
            let opened = Live::start(
                Arc::clone(&plan),
                Basis {
                    documents: vec![(0, revision())],
                },
                source,
                clock,
            );
            assert!(
                matches!(opened, Err(DebugError::NotInThisStage)),
                "{name}, {source:?}, {clock:?}: {opened:?}"
            );
        }
    }
}
