//! Small records built by hand for the fold's rules. One test file (digest `7`); test `k`
//! stands at line `10 * k` and its lines below it. The lines are numbered from 0 and stamped
//! with the header's target, as the writer does. Each helper puts the given values into one
//! line; the fold rules are not applied here.

use hbs_record::fixtures::events_pass;
use hbs_record::{
    ActionEvent, ActionOutcome, EndState, EndStateEvent, Enter, Event, EventBody, FaultEvent,
    FaultKind, Flow, Leave, LimitRefusal, LineOutcome, Mode, PreconditionCause, ReadCause,
    ReadEvent, RefusalError, SafeChannelLine, SafeEvent, ScopeKind, TestResult, UnboundNote,
    VerdictEvent, WaitEvent, fold,
};
use hbs_schema::fixtures::{digest, name, step, volts};
use hbs_schema::{
    ClockName, Detail, Digest, EffectClass, InconclusiveReason, Nanos, NotEvaluatedReason,
    ScopeSeg, SkipReason, Source, StepRef, TimeSpan, Verdict,
};

/// The test file of the hand-built records.
pub fn file() -> Digest {
    digest('7')
}

/// The step of the `test` line of test `k` (1-based) of [`file`].
pub fn test_step(k: u32) -> StepRef {
    step(&file(), 10 * k, &[ScopeSeg::File, ScopeSeg::Test(k)])
}

/// The step of line `offset` below the `test` line of test `k`, in its body.
pub fn in_body(k: u32, offset: u32) -> StepRef {
    step(
        &file(),
        10 * k + offset,
        &[ScopeSeg::File, ScopeSeg::Test(k)],
    )
}

/// The step of line `offset` below the `test` line of test `k`, in its `setup`.
pub fn in_setup(k: u32, offset: u32) -> StepRef {
    step(
        &file(),
        10 * k + offset,
        &[ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Setup],
    )
}

/// The step of line `offset` below the `test` line of test `k`, in its `teardown`.
pub fn in_teardown(k: u32, offset: u32) -> StepRef {
    step(
        &file(),
        10 * k + offset,
        &[ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Teardown],
    )
}

/// The header of the hand-made `pass` record (target `simulated`).
pub fn header() -> EventBody {
    match events_pass().into_iter().next() {
        Some(event) => event.body,
        None => panic!("events_pass() has no header"),
    }
}

/// The header of `pass` with another target (its roles driven by that source too).
pub fn header_of(target: Source) -> EventBody {
    let EventBody::Header(mut header) = header() else {
        panic!("line 0 of events_pass() is not a header");
    };
    header.target = target;
    for role in &mut header.roles {
        role.source = target;
    }
    EventBody::Header(header)
}

/// The header of `pass` with this record version.
pub fn header_version(record: u32) -> EventBody {
    let EventBody::Header(mut header) = header() else {
        panic!("line 0 of events_pass() is not a header");
    };
    header.record = record;
    EventBody::Header(header)
}

/// Numbers the lines from 0 and stamps each with `source`.
pub fn numbered_as(source: Source, bodies: Vec<EventBody>) -> Vec<Event> {
    bodies
        .into_iter()
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source,
            body,
            redacted: None,
        })
        .collect()
}

/// Numbers the lines from 0 and stamps each `simulated`.
pub fn numbered(bodies: Vec<EventBody>) -> Vec<Event> {
    numbered_as(Source::Simulated, bodies)
}

/// A whole simulated record: the header, these lines, the tail.
pub fn record(lines: Vec<EventBody>) -> Vec<Event> {
    let mut bodies = vec![header()];
    bodies.extend(lines);
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

/// The fold of a whole record of one test (test 1) with these lines between its `enter` and
/// a `leave` with `flow`.
pub fn one_test_left(lines: Vec<EventBody>, flow: Flow) -> TestResult {
    let mut all = vec![enter(1)];
    all.extend(lines);
    all.push(leave(1, flow));
    let folded = fold(&record(all));
    let Ok(mut result) = folded else {
        panic!("the record of one test does not fold: {folded:?}");
    };
    assert_eq!(result.tests.len(), 1, "one `enter`, one test");
    result.tests.remove(0)
}

/// [`one_test_left`] with the flow `ran_to_end`.
pub fn one_test(lines: Vec<EventBody>) -> TestResult {
    one_test_left(lines, Flow::RanToEnd)
}

pub fn enter(k: u32) -> EventBody {
    EventBody::Enter(Enter {
        step: test_step(k),
        scope: ScopeKind::Test,
        title: Some(format!("Test {k}")),
        at: Nanos(0),
        clock: ClockName::Virtual,
        iter: None,
    })
}

pub fn leave(k: u32, flow: Flow) -> EventBody {
    EventBody::Leave(Leave {
        step: test_step(k),
        scope: ScopeKind::Test,
        flow,
        at: Nanos(0),
        clock: ClockName::Virtual,
        reason: None,
    })
}

/// `[0, 0]`.
fn instant() -> TimeSpan {
    TimeSpan {
        start: Nanos(0),
        end: Nanos(0),
    }
}

/// The detail kind of an exchange that ended this way (section 5.4 of the description
/// document), `None` for `done`.
fn detail_of(outcome: LineOutcome) -> Option<Detail> {
    let kind = match outcome {
        LineOutcome::Done => return None,
        LineOutcome::DeviceRejected | LineOutcome::AdapterRejected => "rejected",
        LineOutcome::Failed => "failed",
        LineOutcome::Unknown => "reply_lost",
        LineOutcome::NotSent => "stdout_closed",
    };
    Some(Detail {
        kind: kind.to_owned(),
        text: None,
    })
}

/// Every way an exchange can end other than `done`.
pub const NOT_DONE: [LineOutcome; 5] = [
    LineOutcome::DeviceRejected,
    LineOutcome::AdapterRejected,
    LineOutcome::Failed,
    LineOutcome::Unknown,
    LineOutcome::NotSent,
];

/// One refusal of each kind.
pub fn refusals() -> Vec<RefusalError> {
    vec![
        RefusalError::LimitRefused(vec![LimitRefusal::Negative {
            limit_kind: name("voltage"),
            got: volts(-5, 0).into(),
            from: "arg:voltage".to_owned(),
        }]),
        RefusalError::LimitUnbound(vec![UnboundNote {
            limit_kind: name("voltage"),
            from: "arg:voltage".to_owned(),
        }]),
        RefusalError::PreconditionUnverified {
            reading: name("setpoint"),
            cause: PreconditionCause::ReadUnknown,
        },
        RefusalError::EffectRefused {
            effect: EffectClass::Destructive,
        },
    ]
}

/// An action line `main.on` at `step` that ended with `outcome`.
pub fn act(step: StepRef, outcome: ActionOutcome) -> EventBody {
    let (t, detail) = match &outcome {
        ActionOutcome::Issued(LineOutcome::NotSent) => (None, detail_of(LineOutcome::NotSent)),
        ActionOutcome::Issued(issued) => (Some(instant()), detail_of(*issued)),
        ActionOutcome::Refused(_) => (None, None),
    };
    EventBody::Action(ActionEvent {
        step,
        role: name("main"),
        verb: name("on"),
        args: Vec::new(),
        clock: t.map(|_| ClockName::Virtual),
        t,
        outcome,
        below_min: Vec::new(),
        detail,
        engine_release: false,
    })
}

/// An action line at `step` that ended `done`.
pub fn done(step: StepRef) -> EventBody {
    act(step, ActionOutcome::Issued(LineOutcome::Done))
}

/// A read of `main.output` for the line at `step` that ended with `outcome`. A `done` read
/// carries no value here: the fold reads only the outcome.
pub fn read(step: StepRef, cause: ReadCause, outcome: LineOutcome) -> EventBody {
    let t = (outcome != LineOutcome::NotSent).then(instant);
    EventBody::Read(ReadEvent {
        step: Some(step),
        role: name("main"),
        reading: name("output"),
        cause,
        clock: t.map(|_| ClockName::Virtual),
        t,
        outcome: ActionOutcome::Issued(outcome),
        values: Vec::new(),
        detail: detail_of(outcome),
        args: Vec::new(),
        handle: None,
        basis: None,
    })
}

/// A read line without a step.
pub fn read_without_step(cause: ReadCause, outcome: LineOutcome) -> EventBody {
    let EventBody::Read(mut line) = read(test_step(1), cause, outcome) else {
        panic!("read() gives a read line");
    };
    line.step = None;
    EventBody::Read(line)
}

/// The confirm read of the safing, without a step.
pub fn confirm(outcome: LineOutcome) -> EventBody {
    read_without_step(ReadCause::SafeConfirm, outcome)
}

/// A verdict line of an `expect` at `step` without a window.
pub fn judged(step: StepRef, verdict: Verdict) -> EventBody {
    EventBody::Verdict(VerdictEvent {
        unrun: None,
        step,
        mode: Mode::Expect,
        ordinal: None,
        window: None,
        evidence: None,
        clock: None,
        value: None,
        origin: None,
        computed_from: None,
        samples: 0,
        gap: None,
        read_late: None,
        verdict,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    })
}

/// A `wait` line at `step` that came back `late` ns past its lower bound.
pub fn wait(step: StepRef, late: u64) -> EventBody {
    EventBody::Wait(WaitEvent {
        step,
        t: instant(),
        clock: ClockName::Virtual,
        late: Some(late),
        until_met: false,
    })
}

/// The `device.safe` line of `main`, ended with `outcome`.
pub fn safe(outcome: LineOutcome) -> EventBody {
    EventBody::Safe(SafeEvent {
        role: name("main"),
        t: Some(instant()),
        clock: Some(ClockName::Virtual),
        outcome,
        channels: vec![SafeChannelLine {
            reason: None,

            channel: "1".to_owned(),
            commanded: Some(true),
        }],
        detail: detail_of(outcome),
        sessions: Vec::new(),
    })
}

pub fn end_state(channel: &str, state: EndState) -> EventBody {
    EventBody::EndState(EndStateEvent {
        reason: None,

        role: name("main"),
        channel: channel.to_owned(),
        state,
    })
}

/// A fault line without a time.
pub fn fault(kind: FaultKind) -> EventBody {
    EventBody::Fault(FaultEvent {
        kind,
        detail: None,
        at: None,
        clock: None,
    })
}

/// Every verdict, each reason once.
pub fn every_verdict() -> Vec<Verdict> {
    vec![
        Verdict::Pass,
        Verdict::Fail,
        Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
        Verdict::Inconclusive(InconclusiveReason::NoSample),
        Verdict::Inconclusive(InconclusiveReason::EdgeStraddle),
        Verdict::Inconclusive(InconclusiveReason::ObservationGap),
        Verdict::Inconclusive(InconclusiveReason::TooFewSamples),
        Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
        Verdict::Error,
        Verdict::Skipped(SkipReason::NotApplicable),
        Verdict::Skipped(SkipReason::FeatureMissing),
        Verdict::Aborted,
        Verdict::NoVerdict,
    ]
}
