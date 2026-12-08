//! Property tests of `fold` (proptest, `failure_persistence: None`).
//!
//! - Any sequence of lines (guarantee 6 of the description document): the fold gives an
//!   answer without a panic, the same answer twice. A result holds only what the lines hold
//!   (guarantee 4); an error names the first problem from the start: every line before it
//!   folds.
//! - Records built to be well formed, with lines of every kind in the setup, the body and the
//!   teardown of each test: each test's verdict, checks, flags and lines follow section 6.3,
//!   and taking the teardown lines out changes nothing but `cleanup_failed`.
//! - The lines a lost port cut (FX-PORT, record version 3): `not_evaluated(port_lost)` stands
//!   after the fault `port_lost` of its test, outside the teardown, and nowhere else; after that
//!   fault a not-evaluated line of the setup fails no setup (the rule FX-ENG5's model found
//!   missing, `hbs_record.md` 「끝이 끊은 판정 줄과 뒤의 끝」).

use hbs_record::{
    ActionOutcome, EndState, EndStateResult, Event, EventBody, FaultKind, Flow, FoldError,
    LineOutcome, LineResult, RECORD_VERSION, RECORD_VERSIONS_READ, ReadCause, RefusalStage,
    Refused, RunResult, exit_code, fold,
};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{NotEvaluatedReason, ScopeSeg, Source, StepRef, Verdict};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

use crate::support::record::{
    act, confirm, end_state, enter, every_verdict, fault, header_of, header_version, in_body,
    in_setup, in_teardown, judged, leave, read, read_without_step, refusals, safe, test_step, wait,
};

const OUTCOMES: [LineOutcome; 6] = [
    LineOutcome::Done,
    LineOutcome::DeviceRejected,
    LineOutcome::AdapterRejected,
    LineOutcome::Failed,
    LineOutcome::Unknown,
    LineOutcome::NotSent,
];

const CAUSES: [ReadCause; 4] = [
    ReadCause::Line,
    ReadCause::Window,
    ReadCause::Precondition,
    ReadCause::SafeConfirm,
];

const FLOWS: [Flow; 4] = [
    Flow::RanToEnd,
    Flow::StoppedOnFail,
    Flow::StoppedOnError,
    Flow::PortLost,
];

const FAULTS: [FaultKind; 5] = [
    FaultKind::LaunchFailed,
    FaultKind::HandshakeFailed,
    FaultKind::OpenFailed,
    FaultKind::PortLost,
    FaultKind::SimNotExited,
];

const END_STATES: [EndState; 4] = [
    EndState::Confirmed,
    EndState::Commanded,
    EndState::Failed,
    EndState::Unknown,
];

fn any_outcome() -> impl Strategy<Value = LineOutcome> {
    prop::sample::select(OUTCOMES.to_vec())
}

fn any_action_outcome() -> impl Strategy<Value = ActionOutcome> {
    prop_oneof![
        4 => any_outcome().prop_map(ActionOutcome::Issued),
        1 => prop::sample::select(refusals()).prop_map(ActionOutcome::Refused),
    ]
}

fn any_verdict() -> impl Strategy<Value = Verdict> {
    prop::sample::select(every_verdict())
}

/// The verdict of a judging line a lost port cut (record version 3, FX-PORT).
const PORT_CUT: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::PortLost);

/// Any verdict, or now and then the one of a line a lost port cut.
fn any_line_verdict() -> impl Strategy<Value = Verdict> {
    prop_oneof![
        8 => any_verdict(),
        1 => Just(PORT_CUT),
    ]
}

fn any_flow() -> impl Strategy<Value = Flow> {
    prop::sample::select(FLOWS.to_vec())
}

/// A step: mostly one of the lines of tests 1 and 2 of the hand-built file, sometimes one
/// no test holds.
fn any_step() -> impl Strategy<Value = StepRef> {
    let odd = vec![
        step(&digest('8'), 11, &[ScopeSeg::File, ScopeSeg::Test(1)]),
        step(&digest('7'), 11, &[ScopeSeg::File]),
        step(&digest('7'), 11, &[]),
        step(
            &digest('7'),
            11,
            &[
                ScopeSeg::File,
                ScopeSeg::Test(1),
                ScopeSeg::Setup,
                ScopeSeg::Setup,
            ],
        ),
    ];
    prop_oneof![
        8 => (1u32..=2, 1u32..=9, 0usize..3).prop_map(|(k, offset, context)| match context {
            0 => in_setup(k, offset),
            1 => in_body(k, offset),
            _ => in_teardown(k, offset),
        }),
        2 => (1u32..=2).prop_map(test_step),
        1 => prop::sample::select(odd),
    ]
}

fn with_step(line: EventBody, at: StepRef) -> EventBody {
    match line {
        EventBody::Enter(mut enter) => {
            enter.step = at;
            EventBody::Enter(enter)
        }
        EventBody::Leave(mut leave) => {
            leave.step = at;
            EventBody::Leave(leave)
        }
        other => other,
    }
}

/// One line of any kind, with values that are mostly near a record and sometimes not.
fn any_line() -> impl Strategy<Value = EventBody> {
    prop_oneof![
        1 => (0u32..3, prop::bool::ANY).prop_map(|(record, bench)| {
            let source = if bench { Source::Bench } else { Source::Simulated };
            match header_of(source) {
                EventBody::Header(mut header) => {
                    header.record = record;
                    EventBody::Header(header)
                }
                other => other,
            }
        }),
        1 => Just(EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: Vec::new(),
        })),
        1 => prop::sample::select(FAULTS.to_vec()).prop_map(fault),
        3 => any_step().prop_map(|at| with_step(enter(1), at)),
        3 => (any_step(), any_flow()).prop_map(|(at, flow)| with_step(leave(1, flow), at)),
        4 => (any_step(), any_action_outcome()).prop_map(|(at, outcome)| act(at, outcome)),
        4 => (prop::option::weighted(0.9, any_step()), prop::sample::select(CAUSES.to_vec()), any_outcome())
            .prop_map(|(at, cause, outcome)| match at {
                Some(at) => read(at, cause, outcome),
                None => read_without_step(cause, outcome),
            }),
        2 => (any_step(), 0u64..10).prop_map(|(at, late)| wait(at, late)),
        5 => (any_step(), any_line_verdict()).prop_map(|(at, verdict)| judged(at, verdict)),
        1 => any_outcome().prop_map(safe),
        1 => prop::sample::select(END_STATES.to_vec()).prop_map(|state| end_state("1", state)),
        1 => Just(EventBody::Tail),
    ]
}

/// A sequence of lines: mostly a header first, numbers mostly those of the places, sources
/// mostly `simulated`.
fn any_events() -> impl Strategy<Value = Vec<Event>> {
    (
        prop::bool::weighted(0.9),
        prop::collection::vec(
            (
                any_line(),
                prop::option::weighted(0.05, 0u64..60),
                prop::bool::weighted(0.03),
            ),
            0..40,
        ),
    )
        .prop_map(|(headed, lines)| {
            let mut bodies: Vec<(EventBody, Option<u64>, bool)> = Vec::new();
            if headed {
                bodies.push((header_version(RECORD_VERSION), None, false));
            }
            bodies.extend(lines);
            bodies
                .into_iter()
                .zip(0u64..)
                .map(|((body, number, bench), place)| Event {
                    n: number.unwrap_or(place),
                    source: if bench {
                        Source::Bench
                    } else {
                        Source::Simulated
                    },
                    body,
                    redacted: None,
                })
                .collect()
        })
}

/// The place of the line an error names: the first place whose number is wrong for
/// `OutOfOrder`, the named number for the others.
fn error_place(events: &[Event], error: &FoldError) -> Option<usize> {
    match error {
        FoldError::NoHeader | FoldError::UnknownRecordVersion { .. } => None,
        FoldError::OutOfOrder { .. } => (0u64..)
            .zip(events)
            .position(|(place, event)| event.n != place),
        FoldError::AfterTail { n }
        | FoldError::MixedSource { n }
        | FoldError::Misplaced { n }
        | FoldError::TooDeep { n }
        | FoldError::TooManyLines { n, .. } => usize::try_from(*n).ok(),
    }
}

fn check_error(events: &[Event], error: &FoldError) -> Result<(), TestCaseError> {
    let header = match events.first().map(|event| &event.body) {
        Some(EventBody::Header(header)) => Some(header),
        _ => None,
    };
    match (error, header) {
        (FoldError::NoHeader, None) => return Ok(()),
        (FoldError::NoHeader, Some(_)) | (_, None) => {
            return Err(TestCaseError::fail(format!(
                "{error:?} for a first line {:?}",
                events.first()
            )));
        }
        (FoldError::UnknownRecordVersion { record }, Some(header)) => {
            prop_assert_eq!(*record, header.record);
            prop_assert!(!RECORD_VERSIONS_READ.contains(record));
            return Ok(());
        }
        (_, Some(header)) => prop_assert!(RECORD_VERSIONS_READ.contains(&header.record)),
    }
    let Some(place) = error_place(events, error) else {
        return Err(TestCaseError::fail(format!("{error:?} names no line")));
    };
    prop_assert!(place < events.len(), "{error:?}");
    let line = &events[place];
    let target = header.map(|header| header.target);
    match error {
        FoldError::OutOfOrder { n } => prop_assert_eq!(*n, line.n),
        FoldError::MixedSource { n } => {
            prop_assert_eq!(*n, line.n);
            prop_assert_ne!(Some(line.source), target);
        }
        FoldError::AfterTail { n } => {
            prop_assert_eq!(*n, line.n);
            prop_assert!(place > 0 && matches!(events[place - 1].body, EventBody::Tail));
        }
        FoldError::Misplaced { n } => prop_assert_eq!(*n, line.n),
        // Every line these properties make is of a stage-1 form with a path of stage-1
        // segments: it opens no scope inside a test, so it is never too deep.
        FoldError::TooDeep { .. } | FoldError::TooManyLines { .. } => {
            return Err(TestCaseError::fail(format!("{error:?} for a stage-1 line")));
        }
        FoldError::NoHeader | FoldError::UnknownRecordVersion { .. } => {}
    }
    // The first problem from the start: every line before it folds.
    if place > 0 {
        let before = fold(&events[..place]);
        prop_assert!(before.is_ok(), "{error:?}, but before it: {before:?}");
    }
    Ok(())
}

/// What a result holds is what its lines hold.
fn check_result(events: &[Event], result: &RunResult) -> Result<(), TestCaseError> {
    let bodies: Vec<&EventBody> = events.iter().map(|event| &event.body).collect();
    for (place, event) in (0u64..).zip(events) {
        prop_assert_eq!(event.n, place);
        prop_assert_eq!(event.source, result.source);
    }
    prop_assert_eq!(
        result.complete,
        matches!(bodies.last(), Some(EventBody::Tail))
    );
    let entered: Vec<_> = bodies
        .iter()
        .filter_map(|body| match body {
            EventBody::Enter(enter) => Some((enter.step.clone(), enter.title.clone())),
            _ => None,
        })
        .collect();
    let tests: Vec<_> = result
        .tests
        .iter()
        .map(|test| (test.step.clone(), Some(test.title.clone())))
        .collect();
    prop_assert_eq!(tests, entered);
    prop_assert_eq!(
        result.refused,
        bodies
            .iter()
            .any(|body| matches!(body, EventBody::Refused(_)))
    );
    let faults: Vec<FaultKind> = bodies
        .iter()
        .filter_map(|body| match body {
            EventBody::Fault(fault) => Some(fault.kind),
            _ => None,
        })
        .collect();
    prop_assert_eq!(&result.faults, &faults);
    let end_states: Vec<EndStateResult> = bodies
        .iter()
        .filter_map(|body| match body {
            EventBody::EndState(end) => Some(EndStateResult {
                role: end.role.clone(),
                channel: end.channel.clone(),
                state: end.state,
            }),
            _ => None,
        })
        .collect();
    prop_assert_eq!(&result.end_states, &end_states);
    let verdict_lines: Vec<LineResult> = bodies
        .iter()
        .filter_map(|body| match body {
            EventBody::Verdict(verdict) => Some(LineResult {
                evidence: evidence_of(verdict),
                notes: Vec::new(),
                blocked_by: None,
                step: verdict.step.clone(),
                verdict: verdict.verdict,
            }),
            _ => None,
        })
        .collect();
    let folded_lines: Vec<LineResult> = result
        .tests
        .iter()
        .flat_map(|test| test.lines.iter().cloned())
        .collect();
    prop_assert_eq!(folded_lines, verdict_lines);
    for test in &result.tests {
        prop_assert!(test.checks as usize <= test.lines.len());
    }
    prop_assert_eq!(
        exit_code(result) == hbs_record::ExitCode::Unconfirmed,
        !result.complete
            || (result.source == hbs_schema::Source::Bench || result.rehearsal)
                && end_states
                    .iter()
                    .any(|end| end.state != EndState::Confirmed)
    );
    Ok(())
}

/// Where a line of a generated test stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Context {
    Setup,
    Body,
    Teardown,
}

/// A line of the run that may stand inside a test.
#[derive(Clone, Debug)]
enum RunLine {
    Fault(FaultKind),
    Safe(LineOutcome),
    Confirm(LineOutcome),
    EndState(EndState),
}

/// One line of a generated test.
#[derive(Clone, Debug)]
enum Item {
    Act(Context, ActionOutcome),
    Read(Context, ReadCause, LineOutcome),
    Wait(Context),
    Judge(Context, Verdict),
    /// A judging line a lost port cut: `not_evaluated(port_lost)` (FX-PORT).
    Cut(Context),
    Run(RunLine),
}

impl Item {
    /// The fault `port_lost`: it cuts the test it stands in (record version 3).
    fn loses_the_port(&self) -> bool {
        matches!(self, Item::Run(RunLine::Fault(FaultKind::PortLost)))
    }
}

#[derive(Clone, Debug)]
struct Planned {
    items: Vec<Item>,
    /// `None`: the test is never left (only the last test can be).
    leave: Option<Flow>,
}

#[derive(Clone, Debug)]
struct PlannedRecord {
    tests: Vec<Planned>,
    tail: bool,
}

fn any_context() -> impl Strategy<Value = Context> {
    prop::sample::select(vec![Context::Setup, Context::Body, Context::Teardown])
}

fn any_item() -> impl Strategy<Value = Item> {
    let stepped_cause = prop::sample::select(vec![
        ReadCause::Line,
        ReadCause::Window,
        ReadCause::Precondition,
    ]);
    prop_oneof![
        4 => (any_context(), any_action_outcome()).prop_map(|(at, outcome)| Item::Act(at, outcome)),
        4 => (any_context(), stepped_cause, any_outcome())
            .prop_map(|(at, cause, outcome)| Item::Read(at, cause, outcome)),
        1 => any_context().prop_map(Item::Wait),
        6 => (any_context(), any_verdict()).prop_map(|(at, verdict)| Item::Judge(at, verdict)),
        2 => any_context().prop_map(Item::Cut),
        1 => Just(Item::Run(RunLine::Fault(FaultKind::PortLost))),
        1 => prop_oneof![
            prop::sample::select(FAULTS.to_vec()).prop_map(RunLine::Fault),
            any_outcome().prop_map(RunLine::Safe),
            any_outcome().prop_map(RunLine::Confirm),
            prop::sample::select(END_STATES.to_vec()).prop_map(RunLine::EndState),
        ]
        .prop_map(Item::Run),
    ]
}

/// Where a line a lost port cut has its place: after the fault `port_lost` of its test, outside
/// the teardown (a port lost in a cleanup cuts no line of it).
fn cut_in_place(items: &[Item], index: usize) -> bool {
    match items.get(index) {
        Some(Item::Cut(context)) => {
            *context != Context::Teardown && items[..index].iter().any(Item::loses_the_port)
        }
        _ => true,
    }
}

/// A well-formed record: [`any_planned_record_with_cuts_anywhere`] without the cut lines that
/// have no place.
fn any_planned_record() -> impl Strategy<Value = PlannedRecord> {
    any_planned_record_with_cuts_anywhere().prop_map(|planned| PlannedRecord {
        tests: planned
            .tests
            .into_iter()
            .map(|test| Planned {
                items: (0..test.items.len())
                    .filter(|index| cut_in_place(&test.items, *index))
                    .map(|index| test.items[index].clone())
                    .collect(),
                leave: test.leave,
            })
            .collect(),
        tail: planned.tail,
    })
}

/// A record whose lines are well formed but the lines a lost port cut, which stand anywhere.
fn any_planned_record_with_cuts_anywhere() -> impl Strategy<Value = PlannedRecord> {
    (
        prop::collection::vec(
            (
                prop::collection::vec(any_item(), 0..9),
                prop::option::weighted(0.9, any_flow()),
            ),
            0..4,
        ),
        prop::bool::weighted(0.8),
    )
        .prop_map(|(tests, tail)| {
            let count = tests.len();
            PlannedRecord {
                tests: tests
                    .into_iter()
                    .enumerate()
                    .map(|(index, (items, leave))| Planned {
                        items,
                        // A test that is not the last is left: otherwise the next `enter` has
                        // no place.
                        leave: if index + 1 < count {
                            Some(leave.unwrap_or(Flow::RanToEnd))
                        } else {
                            leave
                        },
                    })
                    .collect(),
                tail,
            }
        })
}

fn at(context: Context, k: u32, offset: u32) -> StepRef {
    match context {
        Context::Setup => in_setup(k, offset),
        Context::Body => in_body(k, offset),
        Context::Teardown => in_teardown(k, offset),
    }
}

fn run_line(line: &RunLine) -> EventBody {
    match line {
        RunLine::Fault(kind) => fault(*kind),
        RunLine::Safe(outcome) => safe(*outcome),
        RunLine::Confirm(outcome) => confirm(*outcome),
        RunLine::EndState(state) => end_state("1", *state),
    }
}

fn events_of(planned: &PlannedRecord) -> Vec<Event> {
    let mut bodies = vec![header_version(RECORD_VERSION)];
    for (k, test) in (1u32..).zip(&planned.tests) {
        bodies.push(enter(k));
        for (offset, item) in (1u32..).zip(&test.items) {
            bodies.push(match item {
                Item::Act(context, outcome) => act(at(*context, k, offset), outcome.clone()),
                Item::Read(context, cause, outcome) => {
                    read(at(*context, k, offset), *cause, *outcome)
                }
                Item::Wait(context) => wait(at(*context, k, offset), 0),
                Item::Judge(context, verdict) => judged(at(*context, k, offset), *verdict),
                Item::Cut(context) => judged(at(*context, k, offset), PORT_CUT),
                Item::Run(line) => run_line(line),
            });
        }
        if let Some(flow) = test.leave {
            bodies.push(leave(k, flow));
        }
    }
    if planned.tail {
        bodies.push(EventBody::Tail);
    }
    bodies
        .into_iter()
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source: Source::Simulated,
            body,
            redacted: None,
        })
        .collect()
}

/// What section 6.3 says a generated test folds to: its verdict, checks, setup and cleanup
/// flags and the verdicts of its lines. After the fault `port_lost` of the test (record version
/// 3, FX-PORT) a not-evaluated line of the setup is what the loss left unrun: it fails no setup,
/// as after any other end that cut the setup. A line the loss cut is a not-evaluated line of no
/// weight.
fn expected(test: &Planned) -> (Verdict, u32, bool, bool, Vec<Verdict>) {
    let went_wrong = |index: usize, context: Context| match &test.items[index] {
        Item::Act(at, outcome) => {
            *at == context && *outcome != ActionOutcome::Issued(LineOutcome::Done)
        }
        Item::Read(at, _, outcome) => *at == context && *outcome != LineOutcome::Done,
        Item::Judge(Context::Setup, Verdict::NotEvaluated(_))
            if context == Context::Setup
                && test.items[..index].iter().any(Item::loses_the_port) =>
        {
            false
        }
        Item::Judge(at, verdict) => {
            context != Context::Body && *at == context && *verdict != Verdict::Pass
        }
        Item::Cut(_) | Item::Wait(_) | Item::Run(_) => false,
    };
    // Every verdict a line gives the test, in record order.
    let mut given = Vec::new();
    for (index, item) in test.items.iter().enumerate() {
        match item {
            Item::Judge(Context::Body, verdict) if verdict.weight().is_some() => {
                given.push(*verdict);
            }
            _ if went_wrong(index, Context::Body) || went_wrong(index, Context::Setup) => {
                given.push(Verdict::Error);
            }
            _ => {}
        }
    }
    if test.leave.is_none() || test.leave == Some(Flow::PortLost) {
        given.push(Verdict::Error);
    }
    // Without a weighted candidate: the first not-evaluated line of the body, then the first
    // skipped one, then 판정 없음 (section 6.3 rule 5; S2-C decisions 39 item 7 and 40 item 5,
    // the handover of S2-N11).
    let first_body_line = |wanted: fn(&Verdict) -> bool| {
        test.items.iter().find_map(|item| match item {
            Item::Judge(Context::Body, verdict) if wanted(verdict) => Some(*verdict),
            Item::Cut(Context::Body) if wanted(&PORT_CUT) => Some(PORT_CUT),
            _ => None,
        })
    };
    let heaviest = given.iter().filter_map(Verdict::weight).max();
    let verdict = match heaviest {
        None => first_body_line(|verdict| matches!(verdict, Verdict::NotEvaluated(_)))
            .or_else(|| first_body_line(|verdict| matches!(verdict, Verdict::Skipped(_))))
            .unwrap_or(Verdict::NoVerdict),
        Some(weight) => given
            .iter()
            .copied()
            .find(|verdict| verdict.weight() == Some(weight))
            .unwrap_or(Verdict::NoVerdict),
    };
    let checks = test
        .items
        .iter()
        .filter(|item| matches!(item, Item::Judge(Context::Body, verdict) if verdict.weight().is_some()))
        .count();
    let lines = test
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Judge(_, verdict) => Some(*verdict),
            Item::Cut(_) => Some(PORT_CUT),
            _ => None,
        })
        .collect();
    (
        verdict,
        checks as u32,
        (0..test.items.len()).any(|index| went_wrong(index, Context::Setup)),
        (0..test.items.len()).any(|index| went_wrong(index, Context::Teardown)),
        lines,
    )
}

/// The number of the first line a lost port cut that has no place ([`cut_in_place`]), in the
/// record [`events_of`] writes: the header is line 0, then each test's `enter`, its items and
/// its `leave`.
fn first_misplaced_cut(planned: &PlannedRecord) -> Option<u64> {
    let mut n = 0u64;
    for test in &planned.tests {
        n += 1;
        for index in 0..test.items.len() {
            n += 1;
            if !cut_in_place(&test.items, index) {
                return Some(n);
            }
        }
        if test.leave.is_some() {
            n += 1;
        }
    }
    None
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 1024, ..ProptestConfig::default() })]

    #[test]
    fn any_lines_fold_without_a_panic_to_what_they_hold(events in any_events()) {
        let folded = fold(&events);
        prop_assert_eq!(&folded, &fold(&events));
        match &folded {
            Ok(result) => check_result(&events, result)?,
            Err(error) => check_error(&events, error)?,
        }
    }

    #[test]
    fn a_well_formed_record_folds_by_the_rules_of_its_lines(planned in any_planned_record()) {
        let events = events_of(&planned);
        let folded = fold(&events);
        let Ok(result) = folded else {
            return Err(TestCaseError::fail(format!("{folded:?}")));
        };
        check_result(&events, &result)?;
        prop_assert_eq!(result.complete, planned.tail);
        prop_assert_eq!(result.tests.len(), planned.tests.len());
        for (test, plan) in result.tests.iter().zip(&planned.tests) {
            let (verdict, checks, setup_failed, cleanup_failed, lines) = expected(plan);
            prop_assert_eq!(test.verdict, verdict, "{:?}", plan);
            prop_assert_eq!(test.checks, checks, "{:?}", plan);
            prop_assert_eq!(test.setup_failed, setup_failed, "{:?}", plan);
            prop_assert_eq!(test.cleanup_failed, cleanup_failed, "{:?}", plan);
            let folded_lines: Vec<Verdict> = test.lines.iter().map(|line| line.verdict).collect();
            prop_assert_eq!(folded_lines, lines, "{:?}", plan);
        }
    }

    #[test]
    fn the_teardown_lines_change_nothing_but_the_cleanup(planned in any_planned_record()) {
        let without = PlannedRecord {
            tests: planned
                .tests
                .iter()
                .map(|test| Planned {
                    items: test
                        .items
                        .iter()
                        .filter(|item| !matches!(
                            item,
                            Item::Act(Context::Teardown, _)
                                | Item::Read(Context::Teardown, _, _)
                                | Item::Wait(Context::Teardown)
                                | Item::Judge(Context::Teardown, _)
                                | Item::Cut(Context::Teardown)
                        ))
                        .cloned()
                        .collect(),
                    leave: test.leave,
                })
                .collect(),
            tail: planned.tail,
        };
        let with = fold(&events_of(&planned));
        let bare = fold(&events_of(&without));
        let (Ok(with), Ok(bare)) = (with, bare) else {
            return Err(TestCaseError::fail("a well-formed record does not fold"));
        };
        prop_assert_eq!(exit_code(&with), exit_code(&bare));
        for (test, kept) in with.tests.iter().zip(&bare.tests) {
            prop_assert_eq!(test.verdict, kept.verdict);
            prop_assert_eq!(test.checks, kept.checks);
            prop_assert_eq!(test.setup_failed, kept.setup_failed);
            prop_assert!(!kept.cleanup_failed);
        }
    }

    /// FX-PORT: a line a lost port cut stands only after the fault `port_lost` of its test and
    /// outside the teardown; the first that does not is the fold's `Misplaced`, and a record
    /// whose cut lines all have their place folds.
    #[test]
    fn a_line_a_lost_port_cut_stands_after_its_fault_outside_the_teardown(
        planned in any_planned_record_with_cuts_anywhere()
    ) {
        let folded = fold(&events_of(&planned));
        match first_misplaced_cut(&planned) {
            Some(n) => prop_assert_eq!(folded, Err(FoldError::Misplaced { n }), "{:?}", planned),
            None => prop_assert!(folded.is_ok(), "{:?}: {:?}", planned, folded),
        }
    }
}

/// The evidence a failed, inconclusive or erring verdict line keeps in its result (export
/// version 2): its value and origin as written, when it has either. Written here from the
/// contract's sentence, not with the fold's own function.
fn evidence_of(verdict: &hbs_record::VerdictEvent) -> Option<Box<hbs_record::LineEvidence>> {
    let failing = matches!(
        verdict.verdict,
        hbs_schema::Verdict::Fail
            | hbs_schema::Verdict::Inconclusive(_)
            | hbs_schema::Verdict::Error
    );
    (failing && (verdict.value.is_some() || verdict.origin.is_some())).then(|| {
        Box::new(hbs_record::LineEvidence {
            value: verdict.value.clone(),
            origin: verdict.origin,
            answer: None,
        })
    })
}
