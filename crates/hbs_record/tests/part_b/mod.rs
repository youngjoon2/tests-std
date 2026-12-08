//! The fold of record part B (`docs/interfaces/hbs_record.md` 6.5, closed by S2-N11): each line
//! form contract 29c adds folds by its rule, each rule 1 to 7 by table cases on small records
//! built by hand, the bound of the scope depth, the file scopes, the releases by the engine and
//! the exit code of runs with skipped tests. A line that has no place is `Misplaced` at its
//! number. Each test names the slip it catches. The properties are in [`properties`].

mod properties;

use hbs_record::fixtures::{events_peer_faults, result_peer_faults};
use hbs_record::{
    ActionOutcome, EndState, EndStateResult, Enter, Event, EventBody, ExitCode, FileResult, Flow,
    FoldError, IterInfo, Leave, LetEvent, LineOutcome, LineResult, LineThrough, MAX_SCOPE_DEPTH,
    MarkEvent, Mode, ReadCause, RefusalStage, Refused, ResourceEvent, ResourceOp, ResourceOutcome,
    RunResult, ScopeKind, ScopeResult, StreamEvent, StreamItemLine, StreamRef, SubscribeEvent,
    TestResult, UnknownUnit, VerdictNote, exit_code, fold,
};
use hbs_schema::fixtures::{decimal, digest, name, step};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, NotEvaluatedReason, Origin, ScopeSeg, SkipReason, Source,
    StepRef, TimeInterval, Value, Verdict,
};

use crate::support::record::{
    NOT_DONE, act, done, enter, file, in_body, in_setup, in_teardown, judged, leave, numbered,
    read, record, refusals, test_step, wait,
};

const NO_SAMPLE: Verdict = Verdict::Inconclusive(InconclusiveReason::NoSample);
const EDGE: Verdict = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
const WEAK: Verdict = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
const GAP: Verdict = Verdict::Inconclusive(InconclusiveReason::ObservationGap);
const EARLIER_FAILURE: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure);
const EARLIER_ERROR: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::EarlierError);
const NOT_APPLICABLE: Verdict = Verdict::Skipped(SkipReason::NotApplicable);
const FEATURE_MISSING: Verdict = Verdict::Skipped(SkipReason::FeatureMissing);

/// `parent`'s path followed by `segment`, at `line` of the same file.
fn below(parent: &StepRef, line: u32, segment: ScopeSeg) -> StepRef {
    let mut path = parent.path.clone();
    path.push(segment);
    StepRef {
        input: parent.input.clone(),
        line,
        path,
    }
}

/// A line of the scope opened at `scope`: its path, another line of the file.
fn line_in(scope: &StepRef, line: u32) -> StepRef {
    StepRef {
        line,
        ..scope.clone()
    }
}

fn file_root(
    step: StepRef,
    scope: ScopeKind,
    verdict: Verdict,
    lines: Vec<LineResult>,
) -> Option<Box<ScopeResult>> {
    Some(Box::new(ScopeResult {
        step,
        scope,
        title: None,
        iter: None,
        verdict,
        children: Vec::new(),
        lines,
    }))
}

/// The file of a group a call expands.
fn group_file() -> hbs_schema::Digest {
    digest('9')
}

/// A line of the group a call at `call` expands: the call's path, the group's file.
fn line_of_group(call: &StepRef, line: u32) -> StepRef {
    StepRef {
        input: group_file(),
        line,
        path: call.path.clone(),
    }
}

/// The step of the `step` line `k` of test 1 at `line`.
fn step_k(k: u32, line: u32) -> StepRef {
    below(&test_step(1), line, ScopeSeg::Step(k))
}

/// The `enter` of a scope of this kind at `at`, with the members that kind carries: a title
/// for a test, a step and a call, a round for an iteration.
fn opened(kind: ScopeKind, at: StepRef) -> EventBody {
    let round = match at.path.last() {
        Some(ScopeSeg::Iter(index)) => *index,
        _ => 1,
    };
    EventBody::Enter(Enter {
        title: match kind {
            ScopeKind::Test => Some("A test".to_owned()),
            ScopeKind::Step => Some(format!("Step at {}", at.line)),
            ScopeKind::Call => Some("acme.spin_up".to_owned()),
            _ => None,
        },
        iter: (kind == ScopeKind::Iteration).then(|| IterInfo {
            index: round,
            count: Some(3),
            vars: vec![(name("v"), Value::Int(i128::from(round)).into())],
        }),
        step: at,
        scope: kind,
        at: Nanos(0),
        clock: ClockName::Virtual,
    })
}

/// The `leave` of the scope of this kind at `at` with `flow` (and no reason).
fn left(kind: ScopeKind, at: StepRef, flow: Flow) -> EventBody {
    EventBody::Leave(Leave {
        step: at,
        scope: kind,
        flow,
        at: Nanos(0),
        clock: ClockName::Virtual,
        reason: None,
    })
}

/// The `leave` of the scope of this kind at `at`, skipped for `reason`.
fn skipped(kind: ScopeKind, at: StepRef, reason: SkipReason) -> EventBody {
    EventBody::Leave(Leave {
        step: at,
        scope: kind,
        flow: Flow::Skipped,
        at: Nanos(0),
        clock: ClockName::Virtual,
        reason: Some(reason),
    })
}

/// A step `k` of test 1 at `line` holding `lines`, left with `flow`.
fn step_holding(k: u32, line: u32, lines: Vec<EventBody>, flow: Flow) -> Vec<EventBody> {
    let at = step_k(k, line);
    let mut all = vec![opened(ScopeKind::Step, at.clone())];
    all.extend(lines);
    all.push(left(ScopeKind::Step, at, flow));
    all
}

/// A verdict line of `mode` at `step`, with the members part B adds to it.
fn judged_as(step: StepRef, mode: Mode, verdict: Verdict) -> EventBody {
    let EventBody::Verdict(mut line) = judged(step, verdict) else {
        panic!("judged() gives a verdict line");
    };
    line.mode = mode;
    line.hold = Some(200_000_000);
    line.through = Some(Nanos(1_000_000_000));
    line.notes = vec![VerdictNote::StimulusUnconfirmed];
    EventBody::Verdict(line)
}

/// The instant 5 ns, its early bound known.
fn instant() -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(5)),
        latest: Nanos(5),
    }
}

fn subscribe(outcome: LineOutcome) -> EventBody {
    EventBody::Subscribe(SubscribeEvent {
        stream: StreamRef(1),
        role: name("uart"),
        reading: name("line"),
        t: None,
        clock: None,
        outcome,
        detail: None,
    })
}

fn mark(step: StepRef, outcome: LineOutcome) -> EventBody {
    EventBody::Mark(MarkEvent {
        stream: StreamRef(1),
        step,
        mark_seq: (outcome == LineOutcome::Done).then_some(0),
        t: None,
        clock: None,
        outcome,
        detail: None,
    })
}

/// An `event` line with an understood item, a raw item and the watermark `through`.
fn stream(through: Option<LineThrough>) -> EventBody {
    EventBody::Stream(StreamEvent {
        unknown_fields: Vec::new(),

        stream: StreamRef(1),
        seq: 1,
        at: Nanos(5),
        clock: ClockName::Virtual,
        items: vec![
            StreamItemLine::Understood {
                t: instant(),
                clock: ClockName::Virtual,
                origin: Origin::CommandedUnconfirmed,
                data: vec![(name("text"), Value::Text("PANIC".to_owned()).into())],
            },
            StreamItemLine::Raw("42".to_owned()),
        ],
        through,
    })
}

/// Every form of the watermark of an `event` line: none, understood, not handed over.
fn watermarks() -> Vec<Option<LineThrough>> {
    vec![
        None,
        Some(LineThrough::Understood {
            ns: Nanos(5),
            clock: ClockName::Adapter,
        }),
        Some(LineThrough::Raw {
            ns: Nanos(5),
            clock: "monotonic".to_owned(),
        }),
    ]
}

/// A `let` line at `step` whose value is a quantity this version cannot read.
fn let_line(step: StepRef) -> EventBody {
    EventBody::Let(LetEvent {
        step,
        name: name("idle"),
        source: hbs_record::LetSource::Reading {
            role: name("main"),
            reading: name("current"),
        },
        value: hbs_record::LineValue::UnknownUnit(UnknownUnit {
            value: decimal(1200, 0),
            symbol: "rpm".to_owned(),
        }),
        origin: Some(Origin::Measured),
        computed_from: None,
        evidence: Some(instant()),
        clock: Some(ClockName::Virtual),
    })
}

fn resource(
    step: Option<StepRef>,
    op: ResourceOp,
    outcome: ResourceOutcome,
    engine_release: bool,
) -> EventBody {
    EventBody::Resource(ResourceEvent {
        step,
        op,
        handle: name("trace"),
        reading: (op == ResourceOp::Start).then(|| (name("bus"), name("log"))),
        outcome,
        engine_release,
        path: (op == ResourceOp::Attach && outcome != ResourceOutcome::NotStarted)
            .then(|| "attachments/trace.jsonl".to_owned()),
        items: (op != ResourceOp::Start && outcome == ResourceOutcome::Done).then_some(6),
        detail: None,
        session: None,
    })
}

/// The action the engine issued at `step` to release a holding, ended with `outcome`.
fn release(step: StepRef, outcome: ActionOutcome) -> EventBody {
    let EventBody::Action(mut line) = act(step, outcome) else {
        panic!("act() gives an action line");
    };
    line.verb = name("off");
    line.engine_release = true;
    EventBody::Action(line)
}

/// A wait until that was met at `step`.
fn met(step: StepRef) -> EventBody {
    let EventBody::Wait(mut line) = wait(step, 0) else {
        panic!("wait() gives a wait line");
    };
    line.late = None;
    line.until_met = true;
    EventBody::Wait(line)
}

/// The fold of a whole record of these lines.
fn folded(lines: Vec<EventBody>) -> RunResult {
    let folded = fold(&record(lines));
    let Ok(result) = folded else {
        panic!("the record does not fold: {folded:?}");
    };
    result
}

/// Test 1 of a record with these lines between its `enter` and a `leave` with `ran_to_end`.
fn the_test(lines: Vec<EventBody>) -> TestResult {
    let mut all = vec![enter(1)];
    all.extend(lines);
    all.push(leave(1, Flow::RanToEnd));
    let mut result = folded(all);
    assert_eq!(result.tests.len(), 1, "one test");
    result.tests.remove(0)
}

/// The answer of the fold when `lines` stand between the header and the tail: `None` when the
/// record folds, the place of a misplaced line, or another error.
fn misplaced_at(lines: Vec<EventBody>) -> Option<u64> {
    match fold(&record(lines)) {
        Ok(_) => None,
        Err(FoldError::Misplaced { n }) => Some(n),
        Err(other) => panic!("not a placement error: {other:?}"),
    }
}

/// The exit code of a complete record of these tests with a confirmed end state.
fn exit_of(tests: Vec<TestResult>) -> ExitCode {
    exit_code(&RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete: true,
        refused: false,
        faults: Vec::new(),
        source: Source::Simulated,
        tests,
        end_states: vec![EndStateResult {
            role: name("main"),
            channel: "1".to_owned(),
            state: EndState::Confirmed,
        }],
        files: Vec::new(),
        cleanup_failures: Vec::new(),
        attachments: Vec::new(),
        stops: Vec::new(),
        not_run: Vec::new(),
        ends: Vec::new(),
        node_errors: Vec::new(),
        suite_setup_failed: false,
        suite_stop: None,
        suite_scope: None,
        session_ends: Vec::new(),
        session_warnings: Vec::new(),
        artifacts: Vec::new(),
        secrets: None,
    })
}

fn result_line(step: StepRef, verdict: Verdict) -> LineResult {
    LineResult {
        evidence: None,
        notes: Vec::new(),
        step,
        verdict,
        blocked_by: None,
    }
}

/// Rule 1: a step, a call and an iteration nest inside their test as scope results; each
/// takes the heaviest of its lines and children, the test the heaviest of its body at any
/// depth; `checks` counts the weighted lines of the body at any depth; the lines of a scope are
/// those whose innermost scope it is, the test's are all of them. The lines of a call are in
/// the group's file.
/// Catches: a flat fold that loses the nesting, a parent that does not take its child's
/// verdict, a line counted in an outer scope's lines, checks that skip nested lines, a call
/// whose group lines are refused for their file.
#[test]
fn scopes_nest_in_their_test_and_each_takes_its_heaviest_child() {
    let s1 = step_k(1, 12);
    let call = below(&s1, 14, ScopeSeg::Call(14));
    let round = below(&call, 3, ScopeSeg::Iter(1));
    let round_of = |line| StepRef {
        input: group_file(),
        ..line_in(&round, line)
    };
    let round_at = StepRef {
        input: group_file(),
        ..round.clone()
    };
    let lines = vec![
        opened(ScopeKind::Step, s1.clone()),
        judged(line_in(&s1, 13), Verdict::Pass),
        opened(ScopeKind::Call, call.clone()),
        done(line_of_group(&call, 2)),
        opened(ScopeKind::Iteration, round_at.clone()),
        judged(round_of(4), NO_SAMPLE),
        left(ScopeKind::Iteration, round_at.clone(), Flow::RanToEnd),
        judged(line_of_group(&call, 5), Verdict::Pass),
        left(ScopeKind::Call, call.clone(), Flow::RanToEnd),
        left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
        judged(in_body(1, 20), Verdict::Pass),
    ];
    let test = the_test(lines);
    let iteration = ScopeResult {
        step: round_at,
        scope: ScopeKind::Iteration,
        title: None,
        iter: Some(IterInfo {
            index: 1,
            count: Some(3),
            vars: vec![(name("v"), Value::Int(1).into())],
        }),
        verdict: NO_SAMPLE,
        children: Vec::new(),
        lines: vec![result_line(round_of(4), NO_SAMPLE)],
    };
    let called = ScopeResult {
        step: call.clone(),
        scope: ScopeKind::Call,
        title: Some("acme.spin_up".to_owned()),
        iter: None,
        verdict: NO_SAMPLE,
        children: vec![iteration],
        lines: vec![result_line(line_of_group(&call, 5), Verdict::Pass)],
    };
    let stepped = ScopeResult {
        step: s1.clone(),
        scope: ScopeKind::Step,
        title: Some("Step at 12".to_owned()),
        iter: None,
        verdict: NO_SAMPLE,
        children: vec![called],
        lines: vec![result_line(line_in(&s1, 13), Verdict::Pass)],
    };
    assert_eq!(test.scopes, vec![stepped]);
    assert_eq!(test.verdict, NO_SAMPLE);
    assert_eq!(test.checks, 4);
    assert_eq!(
        test.lines,
        vec![
            result_line(line_in(&s1, 13), Verdict::Pass),
            result_line(round_of(4), NO_SAMPLE),
            result_line(line_of_group(&call, 5), Verdict::Pass),
            result_line(in_body(1, 20), Verdict::Pass),
        ]
    );
    // Heavier lines at each depth decide: a failure deep down outweighs the pass above it,
    // and an error of an exchange of a scope outweighs both.
    for (deep, exchange, expected) in [
        (Verdict::Fail, LineOutcome::Done, Verdict::Fail),
        (Verdict::Pass, LineOutcome::Done, Verdict::Pass),
        (Verdict::Fail, LineOutcome::Failed, Verdict::Error),
        (Verdict::Aborted, LineOutcome::Failed, Verdict::Aborted),
    ] {
        let test = the_test(vec![
            opened(ScopeKind::Step, s1.clone()),
            judged(line_in(&s1, 13), Verdict::Pass),
            opened(ScopeKind::Call, call.clone()),
            read(line_of_group(&call, 2), ReadCause::Watch, exchange),
            judged(line_of_group(&call, 5), deep),
            left(ScopeKind::Call, call.clone(), Flow::RanToEnd),
            left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
        ]);
        assert_eq!(test.verdict, expected, "{deep:?} {exchange:?}");
        assert_eq!(test.scopes[0].verdict, expected, "{deep:?} {exchange:?}");
        assert_eq!(
            test.scopes[0].children[0].verdict, expected,
            "{deep:?} {exchange:?}"
        );
    }
}

/// Rule 1, on equal weight: the line that came first in the record stays, at whatever depth
/// it stood. Here a line of a step comes before a line of the test that stands while the step
/// is still open (a `watch` of the test), and the step is left after both.
/// Catches: a fold that weighs a child scope at its `leave` instead of at its line.
#[test]
fn on_equal_weight_the_earlier_line_stays_across_scopes() {
    let s1 = step_k(1, 12);
    for (first, second) in [(EDGE, WEAK), (WEAK, EDGE)] {
        let test = the_test(vec![
            opened(ScopeKind::Step, s1.clone()),
            judged(line_in(&s1, 13), first),
            judged_as(in_body(1, 2), Mode::WatchNever, second),
            left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
        ]);
        assert_eq!(test.verdict, first, "{first:?} then {second:?}");
        assert_eq!(test.scopes[0].verdict, first);
        // The watch's line is the test's: the step holds its own line only.
        assert_eq!(test.scopes[0].lines.len(), 1);
        assert_eq!(test.lines.len(), 2);
        let test = the_test(vec![
            judged_as(in_body(1, 2), Mode::WatchNever, first),
            opened(ScopeKind::Step, s1.clone()),
            judged(line_in(&s1, 13), second),
            left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
        ]);
        assert_eq!(test.verdict, first, "{first:?} then {second:?}");
        assert_eq!(test.scopes[0].verdict, second);
    }
}

/// Rule 1 with 6.3 rule 5 and S2-C decisions 39 item 7 and 40 item 5: a scope with no
/// weighted candidate takes its first not-evaluated line, then its first skipped line, then
/// 판정 없음, at every level (in a step, and in the test that holds the step or the lines).
/// Catches: 판정 없음 for a scope whose lines were not evaluated, a skipped line taken before
/// a later not-evaluated one, the last instead of the first, 판정 없음 counted as a candidate.
#[test]
fn a_scope_without_a_weighted_line_takes_its_first_not_evaluated_then_its_first_skipped_one() {
    let cases: Vec<(Vec<Verdict>, Verdict)> = vec![
        (Vec::new(), Verdict::NoVerdict),
        (vec![Verdict::NoVerdict], Verdict::NoVerdict),
        (vec![EARLIER_FAILURE], EARLIER_FAILURE),
        (vec![NOT_APPLICABLE, EARLIER_ERROR], EARLIER_ERROR),
        (vec![EARLIER_ERROR, EARLIER_FAILURE], EARLIER_ERROR),
        (
            vec![FEATURE_MISSING, NOT_APPLICABLE, Verdict::NoVerdict],
            FEATURE_MISSING,
        ),
        (vec![Verdict::NoVerdict, NOT_APPLICABLE], NOT_APPLICABLE),
        (
            vec![EARLIER_FAILURE, NOT_APPLICABLE, Verdict::Pass],
            Verdict::Pass,
        ),
    ];
    let s1 = step_k(1, 12);
    for (verdicts, expected) in cases {
        let in_step: Vec<EventBody> = (13u32..)
            .zip(&verdicts)
            .map(|(line, verdict)| judged(line_in(&s1, line), *verdict))
            .collect();
        let test = the_test(step_holding(1, 12, in_step, Flow::RanToEnd));
        assert_eq!(test.scopes[0].verdict, expected, "step: {verdicts:?}");
        assert_eq!(test.verdict, expected, "test of the step: {verdicts:?}");
        let in_test: Vec<EventBody> = (1u32..)
            .zip(&verdicts)
            .map(|(offset, verdict)| judged(in_body(1, offset), *verdict))
            .collect();
        assert_eq!(the_test(in_test).verdict, expected, "test: {verdicts:?}");
    }
    // A not-evaluated line of the body comes before a skipped step.
    let test = the_test(
        [
            vec![judged(in_body(1, 2), EARLIER_ERROR)],
            step_holding(
                1,
                12,
                vec![judged(line_in(&s1, 13), NOT_APPLICABLE)],
                Flow::RanToEnd,
            ),
        ]
        .concat(),
    );
    assert_eq!(test.verdict, EARLIER_ERROR);
    // A not-evaluated line of the setup or the teardown is the setup's failure or the
    // cleanup's, never the test's not-evaluated verdict.
    let test = the_test(vec![judged(in_teardown(1, 5), EARLIER_FAILURE)]);
    assert_eq!(test.verdict, Verdict::NoVerdict);
    assert!(test.cleanup_failed);
}

/// Rule 2: a `let` line, a met `wait until`, passive resource lines, the `event` lines
/// (with every form of their watermark) and a subscription carry no weight. A body
/// resource start that failed carries an exchange error (decision 72). Successful reads
/// give nothing. The values of these lines are not read (a value of a unit
/// this version cannot read changes nothing).
/// Catches: a fold that counts one of these as a check or a pass, that refuses a watermark it
/// does not understand, or that reads a value.
#[test]
fn let_lines_met_waits_resources_and_stream_lines_carry_no_weight() {
    let mut lines = vec![
        subscribe(LineOutcome::Done),
        read(in_body(1, 2), ReadCause::Let, LineOutcome::Done),
        let_line(in_body(1, 2)),
        read(in_body(1, 3), ReadCause::WaitUntil, LineOutcome::Done),
        met(in_body(1, 3)),
        mark(in_body(1, 4), LineOutcome::Done),
    ];
    for through in watermarks() {
        lines.push(stream(through));
    }
    for op in [ResourceOp::Start, ResourceOp::Stop, ResourceOp::Attach] {
        for outcome in [
            ResourceOutcome::Done,
            ResourceOutcome::NotStarted,
            ResourceOutcome::Failed,
        ] {
            let line = resource(Some(in_body(1, 5)), op, outcome, false);
            if op == ResourceOp::Start && outcome == ResourceOutcome::Failed {
                let failed_start = the_test(vec![line]);
                assert_eq!(failed_start.verdict, Verdict::Error);
                assert_eq!(failed_start.checks, 0);
            } else {
                lines.push(line);
            }
        }
    }
    let test = the_test(lines);
    assert_eq!(test.verdict, Verdict::NoVerdict);
    assert_eq!(test.checks, 0);
    assert!(test.lines.is_empty());
    assert!(!test.setup_failed && !test.cleanup_failed && !test.engine_released);
}

/// Rule 2: a verdict line of every mode part B adds, with its hold, watermark and note,
/// carries the weight of its verdict and is a check; a weightless one is none.
/// Catches: a fold that reads `let` or `wait_until` lines as weightless, that counts a watch
/// as no check (rule 1: "watch의 판정도 센다"), or that reads the new members.
#[test]
fn a_verdict_line_of_every_mode_of_part_b_carries_the_weight_of_its_verdict() {
    for mode in [
        Mode::Never,
        Mode::WatchAlways,
        Mode::WatchNever,
        Mode::Let,
        Mode::WaitUntil,
    ] {
        for verdict in [Verdict::Pass, Verdict::Fail, GAP, Verdict::Error] {
            let test = the_test(vec![
                judged(in_body(1, 1), Verdict::Pass),
                judged_as(in_body(1, 2), mode, verdict),
            ]);
            assert_eq!(test.verdict, verdict, "{mode:?} {verdict:?}");
            assert_eq!(test.checks, 2, "{mode:?} {verdict:?}");
        }
        let test = the_test(vec![judged_as(in_body(1, 2), mode, EARLIER_FAILURE)]);
        assert_eq!(test.checks, 0, "{mode:?}");
    }
}

/// The reads of part B (`watch`, `let`, `wait until`, the guard's identity read), with or
/// without reading arguments, are exchanges of their line: one that ended `done` gives
/// nothing, one that did not is an error of the body, a failed setup or a failed cleanup.
/// Catches: a fold that ignores a failed sample of a watch or a failed `let` read (design 6.6
/// "읽지 못하면 오류"), or that refuses a read with arguments.
#[test]
fn a_read_of_every_cause_of_part_b_is_an_exchange_of_its_line() {
    for cause in [
        ReadCause::Watch,
        ReadCause::Let,
        ReadCause::WaitUntil,
        ReadCause::Identity,
    ] {
        let with_args = |step, outcome| {
            let EventBody::Read(mut line) = read(step, cause, outcome) else {
                panic!("read() gives a read line");
            };
            line.args = vec![(name("mask"), Value::Int(255).into())];
            EventBody::Read(line)
        };
        let test = the_test(vec![
            with_args(in_body(1, 2), LineOutcome::Done),
            judged(in_body(1, 3), Verdict::Pass),
        ]);
        assert_eq!(test.verdict, Verdict::Pass, "{cause:?}");
        for outcome in NOT_DONE {
            let body = the_test(vec![
                with_args(in_body(1, 2), outcome),
                judged(in_body(1, 3), Verdict::Pass),
            ]);
            assert_eq!(body.verdict, Verdict::Error, "{cause:?} {outcome:?}");
            let setup = the_test(vec![with_args(in_setup(1, 1), outcome)]);
            assert!(setup.setup_failed, "{cause:?} {outcome:?}");
            assert_eq!(setup.verdict, Verdict::Error, "{cause:?} {outcome:?}");
            let teardown = the_test(vec![with_args(in_teardown(1, 5), outcome)]);
            assert!(teardown.cleanup_failed, "{cause:?} {outcome:?}");
            assert_eq!(
                teardown.verdict,
                Verdict::NoVerdict,
                "{cause:?} {outcome:?}"
            );
        }
    }
}

/// Rule 3: a `leave` with flow `skipped` gives the scope `Skipped` with its reason, one with
/// `file_setup_failed` gives `Error` and sets the test's `file_setup_failed`, and
/// `stopped_on_watch` decides nothing by itself (the watch's verdict line does). A step left
/// because the port was lost is an error, and so is its test.
/// Catches: a skipped test folded to 판정 없음, a reason dropped or swapped, a test of a failed
/// file setup that is no error, a watch flow that fails the test without its line.
#[test]
fn the_flows_of_part_b_give_the_verdicts_of_rule_3() {
    for reason in [SkipReason::NotApplicable, SkipReason::FeatureMissing] {
        let result = folded(vec![
            enter(1),
            skipped(ScopeKind::Test, test_step(1), reason),
        ]);
        assert_eq!(result.tests[0].verdict, Verdict::Skipped(reason));
        assert_eq!(result.tests[0].checks, 0);
        assert!(!result.tests[0].file_setup_failed);
        let s1 = step_k(1, 12);
        let test = the_test(vec![
            opened(ScopeKind::Step, s1.clone()),
            skipped(ScopeKind::Step, s1, reason),
        ]);
        assert_eq!(test.scopes[0].verdict, Verdict::Skipped(reason));
        assert_eq!(test.verdict, Verdict::Skipped(reason));
    }
    let result = folded(vec![enter(1), leave(1, Flow::FileSetupFailed)]);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
    assert!(result.tests[0].file_setup_failed);
    assert_eq!(exit_code(&result), ExitCode::Errored);
    for (lines, expected) in [
        (Vec::new(), Verdict::NoVerdict),
        (vec![judged(in_body(1, 1), Verdict::Pass)], Verdict::Pass),
        (
            vec![
                judged(in_body(1, 1), Verdict::Pass),
                judged_as(in_body(1, 2), Mode::WatchNever, Verdict::Fail),
                judged(in_body(1, 3), EARLIER_FAILURE),
            ],
            Verdict::Fail,
        ),
    ] {
        let mut all = vec![enter(1)];
        all.extend(lines);
        all.push(leave(1, Flow::StoppedOnWatch));
        let result = folded(all);
        assert_eq!(result.tests[0].verdict, expected);
        assert!(!result.tests[0].file_setup_failed);
    }
    let s1 = step_k(1, 12);
    let mut lines = vec![enter(1)];
    lines.extend(step_holding(
        1,
        12,
        vec![judged(line_in(&s1, 13), Verdict::Pass)],
        Flow::PortLost,
    ));
    lines.push(leave(1, Flow::PortLost));
    let result = folded(lines);
    assert_eq!(result.tests[0].scopes[0].verdict, Verdict::Error);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
}

/// Rule 4: a subscription or a mark that did not end `done` gives no verdict of its own: the
/// observer it failed carries its own (판정 불가 in the record).
/// Catches: a fold that makes the test an error for a refused subscription or mark.
#[test]
fn a_subscription_or_a_mark_that_did_not_end_done_gives_no_verdict_of_its_own() {
    for outcome in NOT_DONE {
        let test = the_test(vec![
            subscribe(outcome),
            mark(in_body(1, 2), outcome),
            judged(in_body(1, 2), GAP),
        ]);
        assert_eq!(test.verdict, GAP, "{outcome:?}");
        let test = the_test(vec![subscribe(outcome), mark(in_body(1, 2), outcome)]);
        assert_eq!(test.verdict, Verdict::NoVerdict, "{outcome:?}");
    }
}

/// Rule 5: a release by the engine (an action or a `resource` line, with the test's step or,
/// for a handle, without a step) sets `engine_released` of its test; it changes neither the
/// verdict nor the exit code, and one that did not end `done` is a failed cleanup and no
/// error.
/// Catches: a release taken as an action of the body (a failed one would make the test an
/// error), a release that is not shown, a failed one that is not a failed cleanup.
#[test]
fn a_release_by_the_engine_marks_its_test_and_changes_no_verdict() {
    let mut releases: Vec<(EventBody, bool)> = vec![(
        release(test_step(1), ActionOutcome::Issued(LineOutcome::Done)),
        true,
    )];
    for outcome in NOT_DONE {
        releases.push((release(test_step(1), ActionOutcome::Issued(outcome)), false));
    }
    for refusal in refusals() {
        releases.push((
            release(test_step(1), ActionOutcome::Refused(refusal)),
            false,
        ));
    }
    for (outcome, ended) in [
        (ResourceOutcome::Done, true),
        (ResourceOutcome::Failed, false),
        (ResourceOutcome::NotStarted, false),
    ] {
        releases.push((
            resource(Some(test_step(1)), ResourceOp::Stop, outcome, true),
            ended,
        ));
        releases.push((resource(None, ResourceOp::Stop, outcome, true), ended));
    }
    for body in [Verdict::Pass, Verdict::Fail, Verdict::NoVerdict] {
        let without = the_test(vec![judged(in_body(1, 1), body)]);
        assert!(!without.engine_released);
        for (line, ended) in &releases {
            let test = the_test(vec![
                judged(in_body(1, 1), body),
                act(in_teardown(1, 5), ActionOutcome::Issued(LineOutcome::Done)),
                line.clone(),
            ]);
            assert!(test.engine_released, "{line:?}");
            assert_eq!(test.cleanup_failed, !ended, "{line:?}");
            assert_eq!(test.verdict, without.verdict, "{line:?}");
            assert_eq!(test.checks, without.checks, "{line:?}");
            assert_eq!(
                exit_of(vec![test]),
                exit_of(vec![without.clone()]),
                "{line:?}"
            );
        }
    }
}

/// The file scopes: a file's setup and teardown give one result per test file, in record
/// order, with the flags their lines set by rule 3 of 6.3 (an exchange that did not end
/// `done` or a verdict line that is not `pass`); a release by the engine in the file's
/// teardown sets the file's `engine_released`, and the file's `cleanup_failed` when it did not
/// end `done`. The lines of a file scope are no test's.
/// Catches: a file scope that is lost, given twice or out of order, a flag set on the wrong
/// file or on a test, a flag of a later scope of the file that does not join the file's
/// result, a verdict line of a file scope counted in a test.
#[test]
fn a_file_scope_folds_to_one_result_per_test_file() {
    let a = file();
    let b = digest('6');
    let file_part =
        |input: &hbs_schema::Digest, line, part| step(input, line, &[ScopeSeg::File, part]);
    let setup_a = file_part(&a, 2, ScopeSeg::Setup);
    let teardown_a = file_part(&a, 6, ScopeSeg::Teardown);
    let setup_b = file_part(&b, 2, ScopeSeg::Setup);
    let teardown_b = file_part(&b, 6, ScopeSeg::Teardown);
    let result = folded(vec![
        opened(ScopeKind::FileSetup, setup_a.clone()),
        done(line_in(&setup_a, 2)),
        judged(line_in(&setup_a, 3), Verdict::Pass),
        left(ScopeKind::FileSetup, setup_a.clone(), Flow::RanToEnd),
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        leave(1, Flow::RanToEnd),
        opened(ScopeKind::FileTeardown, teardown_a.clone()),
        judged(line_in(&teardown_a, 7), Verdict::Fail),
        release(teardown_a.clone(), ActionOutcome::Issued(LineOutcome::Done)),
        left(ScopeKind::FileTeardown, teardown_a.clone(), Flow::RanToEnd),
        opened(ScopeKind::FileSetup, setup_b.clone()),
        act(
            line_in(&setup_b, 3),
            ActionOutcome::Issued(LineOutcome::Failed),
        ),
        left(ScopeKind::FileSetup, setup_b.clone(), Flow::StoppedOnError),
        opened(ScopeKind::FileTeardown, teardown_b.clone()),
        resource(None, ResourceOp::Stop, ResourceOutcome::Failed, true),
        left(ScopeKind::FileTeardown, teardown_b.clone(), Flow::RanToEnd),
    ]);
    assert_eq!(
        result.files,
        vec![
            FileResult {
                setup: file_root(
                    setup_a.clone(),
                    ScopeKind::FileSetup,
                    Verdict::Pass,
                    vec![LineResult {
                        evidence: None,
                        notes: Vec::new(),
                        blocked_by: None,
                        step: line_in(&setup_a, 3),
                        verdict: Verdict::Pass
                    }]
                ),
                teardown: file_root(
                    teardown_a.clone(),
                    ScopeKind::FileTeardown,
                    Verdict::Fail,
                    vec![LineResult {
                        evidence: None,
                        notes: Vec::new(),
                        blocked_by: None,
                        step: line_in(&teardown_a, 7),
                        verdict: Verdict::Fail
                    }]
                ),

                input: a.clone(),
                setup_failed: false,
                cleanup_failed: true,
                engine_released: true,
                slot_overruns: Vec::new(),
                session_ends: Vec::new(),
                artifacts: Vec::new(),
            },
            FileResult {
                setup: file_root(
                    setup_b.clone(),
                    ScopeKind::FileSetup,
                    Verdict::Error,
                    Vec::new()
                ),
                teardown: file_root(
                    teardown_b.clone(),
                    ScopeKind::FileTeardown,
                    Verdict::NoVerdict,
                    Vec::new()
                ),

                input: b.clone(),
                setup_failed: true,
                cleanup_failed: true,
                engine_released: true,
                slot_overruns: Vec::new(),
                session_ends: Vec::new(),
                artifacts: Vec::new(),
            },
        ]
    );
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.tests[0].verdict, Verdict::Pass);
    assert_eq!(result.tests[0].lines.len(), 1);
    assert!(!result.tests[0].engine_released && !result.tests[0].cleanup_failed);
    // The flags of every scope of one file join, whatever their order.
    let c = digest('5');
    let result = folded(vec![
        opened(
            ScopeKind::FileTeardown,
            file_part(&c, 6, ScopeSeg::Teardown),
        ),
        left(
            ScopeKind::FileTeardown,
            file_part(&c, 6, ScopeSeg::Teardown),
            Flow::RanToEnd,
        ),
        opened(ScopeKind::FileSetup, file_part(&c, 2, ScopeSeg::Setup)),
        judged(file_part(&c, 2, ScopeSeg::Setup), Verdict::Fail),
        left(
            ScopeKind::FileSetup,
            file_part(&c, 2, ScopeSeg::Setup),
            Flow::StoppedOnFail,
        ),
    ]);
    assert_eq!(
        result.files,
        vec![FileResult {
            setup: file_root(
                file_part(&c, 2, ScopeSeg::Setup),
                ScopeKind::FileSetup,
                Verdict::Fail,
                vec![LineResult {
                    evidence: None,
                    notes: Vec::new(),
                    blocked_by: None,
                    step: file_part(&c, 2, ScopeSeg::Setup),
                    verdict: Verdict::Fail
                }]
            ),
            teardown: file_root(
                file_part(&c, 6, ScopeSeg::Teardown),
                ScopeKind::FileTeardown,
                Verdict::NoVerdict,
                Vec::new()
            ),

            input: c,
            setup_failed: true,
            cleanup_failed: false,
            engine_released: false,
            slot_overruns: Vec::new(),
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        }]
    );
    // A file scope never left is still the file's result.
    let open = fold(&numbered(vec![
        crate::support::record::header(),
        opened(ScopeKind::FileSetup, file_part(&b, 2, ScopeSeg::Setup)),
    ]));
    assert_eq!(open.map(|result| result.files.len()), Ok(1));
}

/// A file without a `teardown` releases what its scope still holds after its last test, where
/// its teardown would stand, outside every open scope (S2-C decisions 41 item 3 (a); the engine
/// writes the holding's release with the file setup's step and a handle's without a step): the
/// release belongs to the file scope its step names, or to the last file scope left. A release
/// that did not end `done` is the file's cleanup failure. Catches: such a release taken as
/// `Misplaced`, put on the test before it, or on another file.
#[test]
fn a_release_after_the_last_test_of_a_file_without_teardown_is_the_files() {
    let a = file();
    let b = digest('6');
    let setup = |input: &hbs_schema::Digest| step(input, 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    let result = folded(vec![
        opened(ScopeKind::FileSetup, setup(&a)),
        done(line_in(&setup(&a), 3)),
        left(ScopeKind::FileSetup, setup(&a), Flow::RanToEnd),
        opened(ScopeKind::FileSetup, setup(&b)),
        left(ScopeKind::FileSetup, setup(&b), Flow::RanToEnd),
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        leave(1, Flow::RanToEnd),
        release(setup(&a), ActionOutcome::Issued(LineOutcome::Failed)),
        resource(None, ResourceOp::Stop, ResourceOutcome::Done, true),
    ]);
    assert_eq!(
        result.files,
        vec![
            FileResult {
                setup: file_root(
                    setup(&a),
                    ScopeKind::FileSetup,
                    Verdict::NoVerdict,
                    Vec::new()
                ),
                teardown: None,

                input: a.clone(),
                setup_failed: false,
                cleanup_failed: true,
                engine_released: true,
                slot_overruns: Vec::new(),
                session_ends: Vec::new(),
                artifacts: Vec::new(),
            },
            FileResult {
                setup: file_root(
                    setup(&b),
                    ScopeKind::FileSetup,
                    Verdict::NoVerdict,
                    Vec::new()
                ),
                teardown: None,

                input: b.clone(),
                setup_failed: false,
                cleanup_failed: false,
                engine_released: true,
                slot_overruns: Vec::new(),
                session_ends: Vec::new(),
                artifacts: Vec::new(),
            },
        ]
    );
    assert!(!result.tests[0].engine_released && !result.tests[0].cleanup_failed);
}

/// A step, call or iteration of a test's setup or teardown is a scope of the test with its own
/// verdict; its lines are the setup's or the teardown's: they fail the setup (an error) or the
/// cleanup and are no checks, and a scope's pass does not make the test pass (OD-35).
/// Catches: a scope of the setup whose pass passes the test, a failure in it that is no
/// failed setup, a check counted in the setup.
#[test]
fn a_scope_of_a_setup_or_a_teardown_is_of_that_part() {
    let in_part = |part: ScopeSeg| below(&below(&test_step(1), 1, part), 14, ScopeSeg::Call(14));
    let setup_call = in_part(ScopeSeg::Setup);
    let teardown_call = in_part(ScopeSeg::Teardown);
    let test = the_test(vec![
        opened(ScopeKind::Call, setup_call.clone()),
        judged(line_of_group(&setup_call, 4), Verdict::Pass),
        left(ScopeKind::Call, setup_call.clone(), Flow::RanToEnd),
    ]);
    assert_eq!(test.verdict, Verdict::NoVerdict);
    assert_eq!(test.checks, 0);
    assert_eq!(test.scopes[0].verdict, Verdict::Pass);
    assert!(!test.setup_failed);
    let test = the_test(vec![
        opened(ScopeKind::Call, setup_call.clone()),
        judged(line_of_group(&setup_call, 4), Verdict::Fail),
        left(ScopeKind::Call, setup_call.clone(), Flow::RanToEnd),
        judged(in_body(1, 5), Verdict::Pass),
    ]);
    assert_eq!(test.verdict, Verdict::Error);
    assert!(test.setup_failed);
    assert_eq!(test.checks, 1);
    assert_eq!(test.scopes[0].verdict, Verdict::Fail);
    let test = the_test(vec![
        judged(in_body(1, 5), Verdict::Pass),
        opened(ScopeKind::Call, teardown_call.clone()),
        act(
            line_of_group(&teardown_call, 4),
            ActionOutcome::Issued(LineOutcome::Unknown),
        ),
        left(ScopeKind::Call, teardown_call.clone(), Flow::StoppedOnError),
    ]);
    assert_eq!(test.verdict, Verdict::Pass);
    assert!(test.cleanup_failed && !test.setup_failed);
    assert_eq!(test.scopes[0].verdict, Verdict::Error);
}

/// An `attach` that ended `done` makes its file part of the result, in record order; one that
/// failed or whose handle never started does not.
/// Catches: a lost attachment, one listed that the run never attached.
#[test]
fn an_attach_that_ended_done_makes_its_file_part_of_the_result() {
    let result = folded(vec![
        enter(1),
        resource(
            Some(in_teardown(1, 6)),
            ResourceOp::Attach,
            ResourceOutcome::Failed,
            false,
        ),
        resource(
            Some(in_teardown(1, 7)),
            ResourceOp::Attach,
            ResourceOutcome::NotStarted,
            false,
        ),
        resource(
            Some(in_teardown(1, 8)),
            ResourceOp::Attach,
            ResourceOutcome::Done,
            false,
        ),
        leave(1, Flow::RanToEnd),
    ]);
    assert_eq!(
        result.attachments,
        vec!["attachments/trace.jsonl".to_owned()]
    );
}

/// A step, call or iteration never left (the record ends inside it) is an error, and so is
/// its test, as a test never left is (6.3 rule 4).
/// Catches: a cut record whose open scope folds to the verdict of its lines so far.
#[test]
fn a_scope_never_left_is_an_error() {
    let s1 = step_k(1, 12);
    let lines = vec![
        crate::support::record::header(),
        enter(1),
        opened(ScopeKind::Step, s1.clone()),
        judged(line_in(&s1, 13), Verdict::Pass),
    ];
    let folded = fold(&numbered(lines));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert!(!result.complete);
    assert_eq!(result.tests[0].scopes[0].verdict, Verdict::Error);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
    assert_eq!(result.tests[0].scopes[0].lines.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Unconfirmed);
}

/// Rule 6: a skipped test did not run; a run whose tests were all skipped (or none was
/// entered) is 3, before 0 and after 1, 2 and 4.
/// Catches: a run of skipped tests that exits 0 (a run that tested nothing reported clean),
/// a skipped test that hides a failure, an error or an incomplete record.
#[test]
fn a_run_whose_tests_were_all_skipped_ran_nothing() {
    let test = |verdict| TestResult {
        verdict,
        ..the_test(Vec::new())
    };
    for (verdicts, code) in [
        (vec![NOT_APPLICABLE], ExitCode::NothingRan),
        (vec![NOT_APPLICABLE, FEATURE_MISSING], ExitCode::NothingRan),
        (vec![NOT_APPLICABLE, Verdict::Pass], ExitCode::Clean),
        (vec![Verdict::NoVerdict, FEATURE_MISSING], ExitCode::Clean),
        (vec![EARLIER_ERROR, NOT_APPLICABLE], ExitCode::Clean),
        (vec![NOT_APPLICABLE, Verdict::Fail], ExitCode::Failed),
        (vec![GAP, NOT_APPLICABLE], ExitCode::Failed),
        (vec![NOT_APPLICABLE, Verdict::Error], ExitCode::Errored),
    ] {
        let tests: Vec<TestResult> = verdicts.iter().map(|verdict| test(*verdict)).collect();
        assert_eq!(exit_of(tests), code, "{verdicts:?}");
    }
    // Every test skipped in a record: 3, unless the record says more.
    let skipping = || {
        vec![
            enter(1),
            skipped(ScopeKind::Test, test_step(1), SkipReason::NotApplicable),
            enter(2),
            skipped(ScopeKind::Test, test_step(2), SkipReason::FeatureMissing),
        ]
    };
    assert_eq!(exit_code(&folded(skipping())), ExitCode::NothingRan);
    let mut refused = skipping();
    refused.push(EventBody::Refused(Refused {
        session: None,
        stage: RefusalStage::Preflight,
        diagnostics: Vec::new(),
        preflight: Vec::new(),
    }));
    assert_eq!(exit_code(&folded(refused)), ExitCode::Errored);
    let mut cut = vec![crate::support::record::header()];
    cut.extend(skipping());
    let folded = fold(&numbered(cut)).map(|result| exit_code(&result));
    assert_eq!(folded, Ok(ExitCode::Unconfirmed));
}

/// Rule 7: a line belongs to the innermost open scope whose path is a prefix of its path, and
/// lines without a step (subscriptions, stream lines, a release of a handle) stand anywhere
/// after the header; every other line has no place and is `Misplaced` at its number.
/// Catches: a fold that takes a line of a scope that is not open, a scope opened beside an
/// open one or two levels down, a scope of another kind than its segment, a scope or a line
/// in another file, a leave of another scope than the innermost, a leave whose reason does not
/// fit its flow, a test or a file scope inside another, a test without its title, a member a
/// result cannot hold, and a release that belongs to nothing.
#[test]
fn a_line_without_a_place_is_misplaced() {
    let s1 = step_k(1, 12);
    let s2 = step_k(2, 16);
    let call = below(&s1, 14, ScopeSeg::Call(14));
    let in_other_file = |at: &StepRef| StepRef {
        input: digest('8'),
        ..at.clone()
    };
    let file_setup = step(&file(), 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    let mut entered_twice = opened(ScopeKind::Test, test_step(1));
    if let EventBody::Enter(line) = &mut entered_twice {
        line.iter = Some(IterInfo {
            index: 1,
            count: None,
            vars: Vec::new(),
        });
    }
    let untitled = EventBody::Enter(Enter {
        title: None,
        ..match enter(1) {
            EventBody::Enter(line) => line,
            other => panic!("enter() gives an enter line: {other:?}"),
        }
    });
    let titled_file = EventBody::Enter(Enter {
        title: Some("Setup".to_owned()),
        ..match opened(ScopeKind::FileSetup, file_setup.clone()) {
            EventBody::Enter(line) => line,
            other => panic!("opened() gives an enter line: {other:?}"),
        }
    });
    let reasonless = EventBody::Leave(Leave {
        reason: None,
        ..match skipped(ScopeKind::Test, test_step(1), SkipReason::NotApplicable) {
            EventBody::Leave(line) => line,
            other => panic!("skipped() gives a leave line: {other:?}"),
        }
    });
    let reasoned = EventBody::Leave(Leave {
        reason: Some(SkipReason::NotApplicable),
        ..match leave(1, Flow::RanToEnd) {
            EventBody::Leave(line) => line,
            other => panic!("leave() gives a leave line: {other:?}"),
        }
    });
    // Each case: the lines, and the place of the misplaced one.
    let cases: Vec<(&str, Vec<EventBody>, u64)> = vec![
        (
            "a line of a step that is not open",
            vec![enter(1), judged(line_in(&s1, 13), Verdict::Pass)],
            2,
        ),
        (
            "a step outside a test",
            vec![opened(ScopeKind::Step, s1.clone())],
            1,
        ),
        (
            "a step two levels below its test",
            vec![
                enter(1),
                opened(ScopeKind::Step, below(&s1, 13, ScopeSeg::Step(1))),
            ],
            2,
        ),
        (
            "a step whose segment is a call's",
            vec![
                enter(1),
                opened(
                    ScopeKind::Step,
                    below(&test_step(1), 14, ScopeSeg::Call(14)),
                ),
            ],
            2,
        ),
        (
            "an iteration whose segment is a step's",
            vec![enter(1), opened(ScopeKind::Iteration, s1.clone())],
            2,
        ),
        (
            "a step in another file",
            vec![enter(1), opened(ScopeKind::Step, in_other_file(&s1))],
            2,
        ),
        (
            "a step beside an open step",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                opened(ScopeKind::Step, s2.clone()),
            ],
            3,
        ),
        (
            "a line of a step in another file",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                judged(in_other_file(&line_in(&s1, 13)), Verdict::Pass),
            ],
            3,
        ),
        (
            "a line one level below an open step",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                judged(below(&s1, 13, ScopeSeg::Setup), Verdict::Pass),
            ],
            3,
        ),
        (
            "the test left while its step is open",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                leave(1, Flow::RanToEnd),
            ],
            3,
        ),
        (
            "a step left while its call is open",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                opened(ScopeKind::Call, call.clone()),
                left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
            ],
            4,
        ),
        (
            "a step left as a call",
            vec![
                enter(1),
                opened(ScopeKind::Step, s1.clone()),
                left(ScopeKind::Call, s1.clone(), Flow::RanToEnd),
            ],
            3,
        ),
        ("a skip without its reason", vec![enter(1), reasonless], 2),
        ("a reason without a skip", vec![enter(1), reasoned], 2),
        ("a test without a title", vec![untitled], 1),
        ("a test with a round", vec![entered_twice], 1),
        ("a file scope with a title", vec![titled_file], 1),
        (
            "a test inside a file scope",
            vec![opened(ScopeKind::FileSetup, file_setup.clone()), enter(1)],
            2,
        ),
        (
            "a file scope inside a test",
            vec![enter(1), opened(ScopeKind::FileSetup, file_setup.clone())],
            2,
        ),
        (
            "a line of the file's teardown in its setup",
            vec![
                opened(ScopeKind::FileSetup, file_setup.clone()),
                done(step(&file(), 6, &[ScopeSeg::File, ScopeSeg::Teardown])),
            ],
            2,
        ),
        (
            "a mark outside any scope",
            vec![mark(in_body(1, 2), LineOutcome::Done)],
            1,
        ),
        (
            "a `let` outside any scope",
            vec![let_line(in_body(1, 2))],
            1,
        ),
        ("a met wait outside any scope", vec![met(in_body(1, 2))], 1),
        (
            "a resource line with a step outside any scope",
            vec![resource(
                Some(in_body(1, 2)),
                ResourceOp::Start,
                ResourceOutcome::Done,
                false,
            )],
            1,
        ),
        (
            "a release of a handle while nothing is open",
            vec![resource(
                None,
                ResourceOp::Stop,
                ResourceOutcome::Done,
                true,
            )],
            1,
        ),
        (
            "a release of a holding while nothing is open",
            vec![release(
                test_step(1),
                ActionOutcome::Issued(LineOutcome::Done),
            )],
            1,
        ),
    ];
    for (case, lines, place) in cases {
        assert_eq!(misplaced_at(lines), Some(place), "{case}");
    }
    // Lines without a step stand anywhere: before a test, inside a scope, between tests.
    let anywhere = || {
        let mut lines = vec![subscribe(LineOutcome::Done), stream(None)];
        lines.push(resource(
            None,
            ResourceOp::Attach,
            ResourceOutcome::Done,
            false,
        ));
        lines
    };
    let mut lines = anywhere();
    lines.push(enter(1));
    lines.extend(anywhere());
    lines.push(opened(ScopeKind::Step, s1.clone()));
    lines.extend(anywhere());
    lines.push(left(ScopeKind::Step, s1.clone(), Flow::RanToEnd));
    lines.push(leave(1, Flow::RanToEnd));
    lines.extend(anywhere());
    assert_eq!(misplaced_at(lines), None);
    // In a call the lines are in the group's file; the call's own line and the windows under
    // it are in the caller's.
    assert_eq!(
        misplaced_at(vec![
            enter(1),
            opened(ScopeKind::Step, s1.clone()),
            opened(ScopeKind::Call, call.clone()),
            done(line_of_group(&call, 3)),
            done(line_in(&call, 3)),
            left(ScopeKind::Call, call.clone(), Flow::RanToEnd),
            judged(line_in(&s1, 14), Verdict::Pass),
            left(ScopeKind::Step, s1.clone(), Flow::RanToEnd),
            leave(1, Flow::RanToEnd),
        ]),
        None
    );
}

/// The scope depth (6.1, `MAX_SCOPE_DEPTH`): a test and steps nested in it up to the bound
/// fold; one `enter` past it is `TooDeep` at its number. A file scope counts one level as a
/// test does. A misplaced `enter` at the bound is `Misplaced`: the place is looked at first.
/// Catches: an off-by-one bound, a bound not checked, a depth counted without the test.
#[test]
fn the_scope_depth_bound_is_taken_and_one_past_it_is_too_deep() {
    let nested = |outer: EventBody, top: StepRef, depth: usize| {
        let mut lines = vec![outer];
        let mut at = top;
        // The outer scope is one level; each step one more.
        for level in 1..depth {
            at = below(
                &at,
                100 + u32::try_from(level).unwrap_or(u32::MAX),
                ScopeSeg::Step(1),
            );
            lines.push(opened(ScopeKind::Step, at.clone()));
        }
        (lines, at)
    };
    let file_setup = step(&file(), 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    for (outer, top) in [
        (enter(1), test_step(1)),
        (opened(ScopeKind::FileSetup, file_setup.clone()), file_setup),
    ] {
        let (lines, deepest) = nested(outer.clone(), top.clone(), MAX_SCOPE_DEPTH);
        let folded = fold(&record(lines.clone()));
        let Ok(result) = folded else {
            panic!("{MAX_SCOPE_DEPTH} levels: {folded:?}");
        };
        assert!(result.complete);
        let mut too_deep = lines.clone();
        too_deep.push(opened(
            ScopeKind::Step,
            below(&deepest, 999, ScopeSeg::Step(1)),
        ));
        let n = too_deep.len() as u64;
        assert_eq!(fold(&record(too_deep)), Err(FoldError::TooDeep { n }));
        let mut misplaced = lines;
        misplaced.push(opened(
            ScopeKind::Step,
            below(&deepest, 999, ScopeSeg::Call(9)),
        ));
        let n = misplaced.len() as u64;
        assert_eq!(fold(&record(misplaced)), Err(FoldError::Misplaced { n }));
    }
    // At the bound, a test's nesting folds into scopes as deep as the record.
    let (mut lines, mut at) = nested(enter(1), test_step(1), MAX_SCOPE_DEPTH);
    lines.push(judged(line_in(&at, 999), Verdict::Fail));
    while at.path.len() > test_step(1).path.len() {
        lines.push(left(ScopeKind::Step, at.clone(), Flow::StoppedOnFail));
        at.path.pop();
        // The step at level L (the test is level 0) stands at line 100 + L.
        at.line = 100 + u32::try_from(at.path.len().saturating_sub(2)).unwrap_or(u32::MAX);
    }
    lines.push(leave(1, Flow::StoppedOnFail));
    let folded = fold(&record(lines));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    let mut depth = 1;
    let mut scopes = &result.tests[0].scopes;
    while let Some(scope) = scopes.first() {
        assert_eq!(scope.verdict, Verdict::Fail);
        depth += 1;
        scopes = &scope.children;
    }
    assert_eq!(depth, MAX_SCOPE_DEPTH);
    assert_eq!(result.tests[0].verdict, Verdict::Fail);
}

/// `a_peer_faults` (`hbs_record.md` 16.6): the stage-1 record of `peer_faults` with the
/// release the engine issues at the end of its first test, before that test's `leave`. It
/// folds to the stage-1 result with that test `engine_released` and nothing else changed.
/// Catches: a release that changes a verdict or the exit code, one that is not shown on its
/// test.
#[test]
fn the_reissued_peer_faults_record_shows_the_release_of_its_first_test() {
    let stage_one = events_peer_faults();
    let mut bodies: Vec<EventBody> = stage_one.into_iter().map(|event| event.body).collect();
    let first_test = match &bodies[2] {
        EventBody::Enter(line) => line.step.clone(),
        other => panic!("line 2 of peer_faults is not the first test's enter: {other:?}"),
    };
    assert!(matches!(bodies[6], EventBody::Leave(_)));
    bodies.insert(
        6,
        release(first_test, ActionOutcome::Issued(LineOutcome::Done)),
    );
    let events: Vec<Event> = numbered(bodies);
    let mut expected = result_peer_faults();
    expected.tests[0].engine_released = true;
    let folded = fold(&events);
    assert_eq!(folded, Ok(expected.clone()));
    assert_eq!(
        folded.map(|result| exit_code(&result)),
        Ok(exit_code(&result_peer_faults()))
    );
}

/// The header's members of contract 29c (packs, units, later inputs) change no result: the
/// fold reads of the header only the record version and the target.
/// Catches: a fold that reads the pack list or the unit declarations.
#[test]
fn a_header_with_packs_units_and_later_inputs_folds_as_before() {
    let EventBody::Header(mut header) = crate::support::record::header() else {
        panic!("header() gives a header");
    };
    header.packs = vec![
        hbs_record::PackItem::Pack(hbs_record::PackRef {
            id: hbs_schema::fixtures::type_name("std"),
            version: "1.0.0".to_owned(),
            digest: digest('d'),
            state: "not_verified".to_owned(),
        }),
        hbs_record::PackItem::NotRead {
            place: hbs_record::PackPlace::User,
        },
    ];
    header.units = vec![hbs_record::PackUnit {
        pack: hbs_schema::fixtures::type_name("demo"),
        unit: hbs_schema::UnitDecl {
            symbol: "rpm".to_owned(),
            dimension: "demo.rotation".to_owned(),
            factor: decimal(1, 0),
        },
    }];
    header.inputs.push(hbs_record::InputRef {
        kind: hbs_record::InputKind::Import,
        path: "*".to_owned(),
        input: digest('e'),
    });
    let lines = vec![
        enter(1),
        done(in_body(1, 2)),
        leave(1, Flow::RanToEnd),
        EventBody::Tail,
    ];
    let mut with = vec![EventBody::Header(header)];
    with.extend(lines.clone());
    let mut without = vec![crate::support::record::header()];
    without.extend(lines);
    let folded = fold(&numbered(with));
    assert!(folded.is_ok(), "{folded:?}");
    assert_eq!(folded, fold(&numbered(without)));
}

#[test]
fn unentered_body_checks_keep_the_frozen_path_only_after_failure_and_without_observations() {
    let parent = below(&test_step(1), 3, ScopeSeg::Step(1));
    let planned = below(&parent, 8, ScopeSeg::Call(7));
    let enter_body = vec![
        enter(1),
        opened(ScopeKind::Step, parent.clone()),
        judged(line_in(&parent, 5), Verdict::Fail),
    ];
    let EventBody::Verdict(line) = judged(planned.clone(), EARLIER_FAILURE) else {
        unreachable!()
    };
    let mut good = enter_body.clone();
    good.extend([
        EventBody::Verdict(line.clone()),
        left(ScopeKind::Step, parent.clone(), Flow::StoppedOnFail),
        leave(1, Flow::StoppedOnFail),
    ]);
    let result = folded(good);
    assert_eq!(result.tests[0].checks, 1);
    assert_eq!(result.tests[0].scopes[0].lines[1].step, planned);
    for fault in 0..7 {
        let mut invalid = line.clone();
        match fault {
            0 => invalid.verdict = Verdict::Pass,
            1 => {
                invalid.evidence = Some(TimeInterval {
                    earliest: None,
                    latest: Nanos(7),
                })
            }
            2 => invalid.samples = 1,
            3 => invalid.value = Some(Value::Bool(false).into()),
            4 => invalid.step.path = vec![ScopeSeg::File, ScopeSeg::Test(2), ScopeSeg::Call(7)],
            5 => invalid.step.path.push(ScopeSeg::Setup),
            _ => {
                invalid.step = test_step(1);
                invalid.verdict = EARLIER_ERROR;
                invalid.unrun = Some(hbs_record::UnrunPlan {
                    planned_step: planned.clone(),
                    blocked_by: in_setup(1, 4),
                });
            }
        }
        let mut bad = enter_body.clone();
        bad.push(EventBody::Verdict(invalid));
        assert!(
            matches!(fold(&record(bad)), Err(FoldError::Misplaced { n: 4 })),
            "fault {fault}"
        );
    }
}

/// The input list contains two occurrences of the same bytes, each with its own file roots.
#[test]
fn repeated_input_digests_keep_distinct_setup_and_teardown_results() {
    let mut bodies = Vec::new();
    for passed in [true, false] {
        for (kind, segment) in [
            (ScopeKind::FileSetup, ScopeSeg::Setup),
            (ScopeKind::FileTeardown, ScopeSeg::Teardown),
        ] {
            let root = step(&file(), 2, &[ScopeSeg::File, segment]);
            bodies.push(opened(kind, root.clone()));
            if kind == ScopeKind::FileTeardown && !passed {
                bodies.push(act(
                    line_in(&root, 3),
                    ActionOutcome::Issued(LineOutcome::DeviceRejected),
                ));
            }
            bodies.push(left(kind, root, Flow::RanToEnd));
        }
    }
    let result = fold(&record(bodies)).unwrap();
    assert_eq!(result.files.len(), 2);
    for file in &result.files {
        assert!(file.setup.is_some() && file.teardown.is_some());
    }
    assert!(!result.files[0].cleanup_failed && result.files[1].cleanup_failed);
}
