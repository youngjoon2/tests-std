//! Property tests of the fold of record part B (proptest, `failure_persistence: None`).
//!
//! - A test whose body nests steps, calls and iterations at random, each with verdict lines,
//!   exchanges and weightless lines, folds by a flat model of rule 1 of 6.5 and rule 5 of 6.3:
//!   the verdict of a scope (and of the test) is the heaviest candidate of its whole subtree,
//!   the earliest line on equal weight, else its first not-evaluated candidate, else its first
//!   skipped one, else 판정 없음; `checks` counts the weighted lines of the body at any depth;
//!   a scope's lines are those whose innermost scope it is. The fold reaches the same answer
//!   by handing each scope's candidates to its parent when it is left.
//! - Any sequence of lines of part B (scopes of every kind at near and odd paths, leaves,
//!   stream lines, releases) folds without a panic, twice the same, and an error names the
//!   first problem from the start: every line before it folds.

use hbs_record::{
    ActionOutcome, Event, EventBody, Flow, FoldError, LineOutcome, LineResult, RECORD_VERSION,
    ResourceOp, ResourceOutcome, ScopeKind, ScopeResult, fold,
};
use hbs_schema::{ScopeSeg, SkipReason, Source, StepRef, Verdict};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

use super::{
    left, let_line, mark, met, opened, release, resource, skipped, stream, subscribe, watermarks,
};
use crate::support::record::{
    act, enter, every_verdict, header, header_version, judged, leave, test_step,
};

/// How a generated scope is left.
#[derive(Clone, Copy, Debug)]
enum Leaving {
    Flow(Flow),
    Skipped(SkipReason),
}

/// One line or scope of a generated body.
#[derive(Clone, Debug)]
enum Node {
    Judge(Verdict),
    Exchange(LineOutcome),
    /// A line without weight: a `let`, a met wait, a mark, a subscription, a stream line.
    Weightless(u8),
    Scope {
        kind: ScopeKind,
        nodes: Vec<Node>,
        leaving: Leaving,
    },
}

fn any_leaving() -> impl Strategy<Value = Leaving> {
    prop_oneof![
        6 => prop::sample::select(vec![
            Flow::RanToEnd,
            Flow::StoppedOnFail,
            Flow::StoppedOnError,
            Flow::StoppedOnWatch,
        ])
        .prop_map(Leaving::Flow),
        1 => Just(Leaving::Flow(Flow::PortLost)),
        1 => prop::sample::select(vec![SkipReason::NotApplicable, SkipReason::FeatureMissing])
            .prop_map(Leaving::Skipped),
    ]
}

fn any_line_node() -> impl Strategy<Value = Node> {
    prop_oneof![
        5 => prop::sample::select(every_verdict()).prop_map(Node::Judge),
        2 => prop::sample::select(vec![
            LineOutcome::Done,
            LineOutcome::Done,
            LineOutcome::Failed,
            LineOutcome::Unknown,
            LineOutcome::NotSent,
        ])
        .prop_map(Node::Exchange),
        1 => (0u8..5).prop_map(Node::Weightless),
    ]
}

fn any_body() -> impl Strategy<Value = Vec<Node>> {
    let node = any_line_node().prop_recursive(3, 40, 5, |inner| {
        prop_oneof![
            3 => any_line_node(),
            1 => (
                prop::sample::select(vec![ScopeKind::Step, ScopeKind::Call, ScopeKind::Iteration]),
                prop::collection::vec(inner, 0..5),
                any_leaving(),
            )
                .prop_map(|(kind, nodes, leaving)| Node::Scope {
                    kind,
                    nodes,
                    leaving,
                }),
        ]
    });
    prop::collection::vec(node, 0..8)
}

/// The verdict of a list of candidates in record order (the model of rule 5 of 6.3): the
/// heaviest weighted one (the first of equal weight), else the first not-evaluated one, else
/// the first skipped one, else 판정 없음.
fn model(candidates: &[Verdict]) -> Verdict {
    let heaviest = candidates.iter().filter_map(Verdict::weight).max();
    let first = |wanted: fn(&Verdict) -> bool| candidates.iter().copied().find(wanted);
    match heaviest {
        Some(weight) => first_of_weight(candidates, weight),
        None => first(|verdict| matches!(verdict, Verdict::NotEvaluated(_)))
            .or_else(|| first(|verdict| matches!(verdict, Verdict::Skipped(_))))
            .unwrap_or(Verdict::NoVerdict),
    }
}

fn first_of_weight(candidates: &[Verdict], weight: u8) -> Verdict {
    candidates
        .iter()
        .copied()
        .find(|verdict| verdict.weight() == Some(weight))
        .unwrap_or(Verdict::NoVerdict)
}

/// What the model says of a generated body: its candidates in record order, its scopes, its
/// own verdict lines, all its verdict lines, its checks.
#[derive(Default)]
struct Expected {
    candidates: Vec<Verdict>,
    scopes: Vec<ScopeResult>,
    own_lines: Vec<LineResult>,
    all_lines: Vec<LineResult>,
    checks: u32,
}

/// Writes the lines of `nodes` at `at` into `lines` and gives what the model expects of them.
fn write(
    nodes: &[Node],
    at: &StepRef,
    next_line: &mut u32,
    lines: &mut Vec<EventBody>,
) -> Expected {
    let mut expected = Expected::default();
    let line_of = |next: &mut u32| {
        *next += 1;
        StepRef {
            line: *next,
            ..at.clone()
        }
    };
    for (index, node) in (1u32..).zip(nodes) {
        match node {
            Node::Judge(verdict) => {
                let step = line_of(next_line);
                lines.push(judged(step.clone(), *verdict));
                let line = LineResult {
                    evidence: None,
                    notes: Vec::new(),
                    blocked_by: None,
                    step,
                    verdict: *verdict,
                };
                expected.own_lines.push(line.clone());
                expected.all_lines.push(line);
                expected.candidates.push(*verdict);
                if verdict.weight().is_some() {
                    expected.checks += 1;
                }
            }
            Node::Exchange(outcome) => {
                lines.push(act(line_of(next_line), ActionOutcome::Issued(*outcome)));
                if *outcome != LineOutcome::Done {
                    expected.candidates.push(Verdict::Error);
                }
            }
            Node::Weightless(which) => lines.push(match which {
                0 => let_line(line_of(next_line)),
                1 => met(line_of(next_line)),
                2 => mark(line_of(next_line), LineOutcome::Unknown),
                3 => subscribe(LineOutcome::NotSent),
                _ => stream(None),
            }),
            Node::Scope {
                kind,
                nodes,
                leaving,
            } => {
                *next_line += 1;
                let segment = match kind {
                    ScopeKind::Step => ScopeSeg::Step(index),
                    ScopeKind::Call => ScopeSeg::Call(*next_line),
                    _ => ScopeSeg::Iter(index),
                };
                let mut path = at.path.clone();
                path.push(segment);
                let scope_at = StepRef {
                    input: at.input.clone(),
                    line: *next_line,
                    path,
                };
                let entered = opened(*kind, scope_at.clone());
                let EventBody::Enter(enter_line) = &entered else {
                    panic!("opened() gives an enter line");
                };
                let (title, iter) = (enter_line.title.clone(), enter_line.iter.clone());
                lines.push(entered);
                let mut inner = write(nodes, &scope_at, next_line, lines);
                match leaving {
                    Leaving::Flow(flow) => {
                        lines.push(left(*kind, scope_at.clone(), *flow));
                        if *flow == Flow::PortLost {
                            inner.candidates.push(Verdict::Error);
                        }
                    }
                    Leaving::Skipped(reason) => {
                        lines.push(skipped(*kind, scope_at.clone(), *reason));
                        inner.candidates.push(Verdict::Skipped(*reason));
                    }
                }
                expected.scopes.push(ScopeResult {
                    step: scope_at,
                    scope: *kind,
                    title,
                    iter,
                    verdict: model(&inner.candidates),
                    children: inner.scopes,
                    lines: inner.own_lines,
                });
                expected.candidates.extend(inner.candidates);
                expected.all_lines.extend(inner.all_lines);
                expected.checks += inner.checks;
            }
        }
    }
    expected
}

/// A step path for a generated line: mostly one of the paths a record of test 1 holds, some
/// that no open scope holds.
fn any_path() -> impl Strategy<Value = Vec<ScopeSeg>> {
    let segment = prop::sample::select(vec![
        ScopeSeg::Step(1),
        ScopeSeg::Step(2),
        ScopeSeg::Call(14),
        ScopeSeg::Iter(1),
        ScopeSeg::Setup,
        ScopeSeg::Teardown,
    ]);
    prop::collection::vec(segment, 0..4).prop_map(|tail| {
        let mut path = vec![ScopeSeg::File, ScopeSeg::Test(1)];
        path.extend(tail);
        path
    })
}

fn any_step() -> impl Strategy<Value = StepRef> {
    prop_oneof![
        8 => (any_path(), 10u32..13).prop_map(|(path, line)| StepRef {
            line,
            path,
            ..test_step(1)
        }),
        1 => Just(hbs_schema::fixtures::step(
            &hbs_schema::fixtures::digest('8'),
            12,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
        )),
        1 => (0u32..2).prop_map(|which| {
            let part = if which == 0 { ScopeSeg::Setup } else { ScopeSeg::Teardown };
            StepRef {
                line: 2,
                path: vec![ScopeSeg::File, part],
                ..test_step(1)
            }
        }),
    ]
}

fn any_kind() -> impl Strategy<Value = ScopeKind> {
    prop::sample::select(vec![
        ScopeKind::Test,
        ScopeKind::FileSetup,
        ScopeKind::FileTeardown,
        ScopeKind::Step,
        ScopeKind::Call,
        ScopeKind::Iteration,
    ])
}

/// One line of part B or of stage 1, at a near or an odd place.
fn any_part_b_line() -> impl Strategy<Value = EventBody> {
    prop_oneof![
        4 => (any_kind(), any_step()).prop_map(|(kind, at)| opened(kind, at)),
        4 => (any_kind(), any_step(), prop::sample::select(vec![
            Flow::RanToEnd,
            Flow::PortLost,
            Flow::StoppedOnWatch,
            Flow::FileSetupFailed,
        ]))
            .prop_map(|(kind, at, flow)| left(kind, at, flow)),
        1 => (any_kind(), any_step()).prop_map(|(kind, at)| skipped(kind, at, SkipReason::NotApplicable)),
        1 => Just(enter(1)),
        1 => Just(leave(1, Flow::RanToEnd)),
        3 => (any_step(), prop::sample::select(every_verdict())).prop_map(|(at, verdict)| judged(at, verdict)),
        2 => (any_step(), prop::bool::ANY).prop_map(|(at, ok)| {
            act(at, ActionOutcome::Issued(if ok { LineOutcome::Done } else { LineOutcome::Failed }))
        }),
        1 => any_step().prop_map(|at| release(at, ActionOutcome::Issued(LineOutcome::Done))),
        1 => any_step().prop_map(let_line),
        1 => any_step().prop_map(met),
        1 => any_step().prop_map(|at| mark(at, LineOutcome::Done)),
        1 => Just(subscribe(LineOutcome::Done)),
        1 => prop::sample::select(watermarks()).prop_map(stream),
        1 => (prop::option::of(any_step()), prop::bool::ANY).prop_map(|(at, engine)| {
            resource(at, ResourceOp::Attach, ResourceOutcome::Done, engine)
        }),
        1 => Just(EventBody::Tail),
    ]
}

/// The place of the line an error names.
fn named(error: &FoldError) -> Option<usize> {
    match error {
        FoldError::OutOfOrder { n }
        | FoldError::AfterTail { n }
        | FoldError::MixedSource { n }
        | FoldError::Misplaced { n }
        | FoldError::TooDeep { n }
        | FoldError::TooManyLines { n, .. } => usize::try_from(*n).ok(),
        FoldError::NoHeader | FoldError::UnknownRecordVersion { .. } => None,
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn a_nested_body_folds_by_the_flat_model_of_its_scopes(
        body in any_body(),
        port_lost in prop::bool::weighted(0.1),
    ) {
        let at = test_step(1);
        let mut next_line = at.line;
        let mut lines = vec![header(), enter(1)];
        let mut expected = write(&body, &at, &mut next_line, &mut lines);
        lines.push(leave(1, if port_lost { Flow::PortLost } else { Flow::RanToEnd }));
        if port_lost {
            expected.candidates.push(Verdict::Error);
        }
        lines.push(EventBody::Tail);
        let events: Vec<Event> = (0u64..)
            .zip(lines)
            .map(|(n, body)| Event { n, source: Source::Simulated, body, redacted: None })
            .collect();
        let folded = fold(&events);
        let Ok(result) = folded else {
            return Err(TestCaseError::fail(format!("{folded:?}")));
        };
        prop_assert_eq!(result.tests.len(), 1);
        let test = &result.tests[0];
        prop_assert_eq!(test.verdict, model(&expected.candidates), "{:?}", body);
        prop_assert_eq!(test.checks, expected.checks, "{:?}", body);
        prop_assert_eq!(&test.lines, &expected.all_lines, "{:?}", body);
        prop_assert_eq!(&test.scopes, &expected.scopes, "{:?}", body);
    }

    #[test]
    fn any_lines_of_part_b_fold_without_a_panic_and_name_the_first_problem(
        lines in prop::collection::vec(any_part_b_line(), 0..30),
    ) {
        let mut bodies = vec![header_version(RECORD_VERSION)];
        bodies.extend(lines);
        let events: Vec<Event> = (0u64..)
            .zip(bodies)
            .map(|(n, body)| Event { n, source: Source::Simulated, body, redacted: None })
            .collect();
        let folded = fold(&events);
        prop_assert_eq!(&folded, &fold(&events));
        match &folded {
            Ok(result) => {
                prop_assert_eq!(
                    result.complete,
                    matches!(events.last().map(|event| &event.body), Some(EventBody::Tail))
                );
                let tests = events
                    .iter()
                    .filter(|event| matches!(&event.body, EventBody::Enter(enter) if enter.scope == ScopeKind::Test))
                    .count();
                prop_assert_eq!(result.tests.len(), tests);
                for test in &result.tests {
                    prop_assert!(test.checks as usize <= test.lines.len());
                }
            }
            Err(error) => {
                let Some(place) = named(error) else {
                    return Err(TestCaseError::fail(format!("{error:?} for a record with a header")));
                };
                prop_assert!(place > 0 && place < events.len(), "{:?}", error);
                let before = fold(&events[..place]);
                prop_assert!(before.is_ok(), "{:?}, but before it: {:?}", error, before);
            }
        }
    }
}
