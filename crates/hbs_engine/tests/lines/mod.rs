//! Hand-written expectations: the plans of the process-free cases, built in the test from their
//! text with `hbs_plan::build` (description document, section 11), and builders of the record
//! lines the engine is expected to give. Nothing here is the code under test.

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_plan::{Plan, PlanInput, RunnablePlan};
use hbs_record::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody,
    FaultEvent, FaultKind, Flow, Header, Leave, LineOutcome, Mode, RECORD_VERSION, ReadCause,
    ReadEvent, ReadValue, RefusalError, RunResult, SafeChannelLine, SafeEvent, SafePlanEvent,
    SafePlanLine, ScopeKind, Tool, VerdictEvent, WaitEvent, fold,
};
use hbs_schema::fixtures::{amps, digest, name, volts};
use hbs_schema::{
    ClockName, Detail, Digest, LimitNote, Nanos, Origin, ScopeSeg, Source, StepRef, TimeInterval,
    TimeSpan, Value, Verdict,
};
use hbs_text::TextDocument;

/// The poll period of every reading of `supply@1`.
pub const P: u64 = 100_000_000;
pub const SECOND: u64 = 1_000_000_000;
pub const V: ClockName = ClockName::Virtual;

/// The digest the plans of the process-free cases name their file by: visibly not one of any
/// bytes.
pub fn file() -> Digest {
    digest('c')
}

/// The plan `build` gives for this text with these declarations.
pub fn plan_of(text: &str, registry: &Registry, dut: &DutProfile) -> Plan {
    let document = match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("the case text is not a document: {error:?}"),
    };
    let script = hbs_script::parse(&document);
    let file = file();
    hbs_plan::build(&PlanInput {
        document: &document,
        script: &script,
        file: &file,
        registry,
        dut,
    })
}

/// The runnable plan of this text. A case text the planner refuses stops the test.
pub fn runnable_of(text: &str, registry: &Registry, dut: &DutProfile) -> RunnablePlan {
    match plan_of(text, registry, dut).into_runnable() {
        Ok(plan) => plan,
        Err(plan) => panic!("the planner refuses the case: {:?}", plan.diagnostics()),
    }
}

/// Where a line of a case file stands: the test `k` and its section.
#[derive(Clone, Copy)]
pub enum In {
    Body(u32),
    Setup(u32),
    Teardown(u32),
}

/// The step of line `line` of the case file.
pub fn at(line: u32, place: In) -> StepRef {
    let path = match place {
        In::Body(k) => vec![ScopeSeg::File, ScopeSeg::Test(k)],
        In::Setup(k) => vec![ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Setup],
        In::Teardown(k) => vec![ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Teardown],
    };
    StepRef {
        input: file(),
        line,
        path,
    }
}

pub fn span(start: u64, end: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(start),
        end: Nanos(end),
    }
}

pub fn interval(earliest: u64, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(earliest)),
        latest: Nanos(latest),
    }
}

pub fn v(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(volts(mantissa, scale))
}

pub fn a(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(amps(mantissa, scale))
}

pub fn word(text: &str) -> Value {
    Value::Word(name(text))
}

pub fn detail(kind: &str, text: Option<&str>) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    })
}

pub fn safe_plan(role: &str, outcome: LineOutcome, detail: Option<Detail>) -> EventBody {
    EventBody::SafePlan(SafePlanEvent {
        role: name(role),
        revision: 1,
        plan: vec![SafePlanLine {
            channel: "1".to_owned(),
            target: name("off"),
            delay_ms: 0,
            grace_ms: 0,
        }],
        outcome,
        detail,
    })
}

pub fn enter(step: StepRef, title: &str, at: u64) -> EventBody {
    EventBody::Enter(Enter {
        step,
        scope: ScopeKind::Test,
        title: title.to_owned(),
        at: Nanos(at),
        clock: V,
    })
}

pub fn leave(step: StepRef, flow: Flow, at: u64) -> EventBody {
    EventBody::Leave(Leave {
        step,
        scope: ScopeKind::Test,
        flow,
        at: Nanos(at),
        clock: V,
    })
}

/// An action line of `main` that was sent at `t` and ended as `outcome`.
pub fn issued(
    step: StepRef,
    verb: &str,
    args: Vec<(&str, Value)>,
    t: Option<TimeSpan>,
    outcome: LineOutcome,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Action(ActionEvent {
        step,
        role: name("main"),
        verb: name(verb),
        args: args
            .into_iter()
            .map(|(arg, value)| (name(arg), value))
            .collect(),
        t,
        clock: t.map(|_| V),
        outcome: ActionOutcome::Issued(outcome),
        below_min: Vec::new(),
        detail,
    })
}

/// An action line of `main` that ended `done` at the point `at`.
pub fn done(step: StepRef, verb: &str, args: Vec<(&str, Value)>, at: u64) -> EventBody {
    issued(
        step,
        verb,
        args,
        Some(span(at, at)),
        LineOutcome::Done,
        None,
    )
}

/// `main.set voltage=12V limit=2A`, done at `at`.
pub fn set_12_2(step: StepRef, at: u64) -> EventBody {
    done(
        step,
        "set",
        vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        at,
    )
}

/// An action line of `main` the guard refused.
pub fn refused(
    step: StepRef,
    verb: &str,
    args: Vec<(&str, Value)>,
    error: RefusalError,
) -> EventBody {
    EventBody::Action(ActionEvent {
        step,
        role: name("main"),
        verb: name(verb),
        args: args
            .into_iter()
            .map(|(arg, value)| (name(arg), value))
            .collect(),
        t: None,
        clock: None,
        outcome: ActionOutcome::Refused(error),
        below_min: Vec::new(),
        detail: None,
    })
}

pub fn value(field: &str, value: Value, origin: Origin, at: u64) -> ReadValue {
    ReadValue {
        field: name(field),
        value,
        origin,
        t: TimeInterval {
            earliest: Some(Nanos(at)),
            latest: Nanos(at),
        },
        clock: V,
    }
}

/// A read line of `main` that was sent at `t` and ended as `outcome`.
pub fn read(
    step: Option<StepRef>,
    reading: &str,
    cause: ReadCause,
    t: Option<TimeSpan>,
    outcome: LineOutcome,
    values: Vec<ReadValue>,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Read(ReadEvent {
        step,
        role: name("main"),
        reading: name(reading),
        cause,
        t,
        clock: t.map(|_| V),
        outcome,
        values,
        detail,
    })
}

/// A `done` read of one field of `main` at the point `at`.
pub fn read_one(
    step: Option<StepRef>,
    reading: &str,
    cause: ReadCause,
    at: u64,
    got: Value,
    origin: Origin,
) -> EventBody {
    let values = vec![value(reading, got, origin, at)];
    read(
        step,
        reading,
        cause,
        Some(span(at, at)),
        LineOutcome::Done,
        values,
        None,
    )
}

/// The precondition read of `main.setpoint` at the point `at`.
pub fn setpoint(step: StepRef, at: u64, voltage: Value, limit: Value) -> EventBody {
    let values = vec![
        value("voltage", voltage, Origin::SetpointReadback, at),
        value("limit", limit, Origin::SetpointReadback, at),
    ];
    read(
        Some(step),
        "setpoint",
        ReadCause::Precondition,
        Some(span(at, at)),
        LineOutcome::Done,
        values,
        None,
    )
}

/// What a verdict line holds besides its step and mode.
pub struct Judged {
    pub window: Option<TimeSpan>,
    pub evidence: Option<TimeInterval>,
    pub value: Option<Value>,
    pub origin: Option<Origin>,
    pub samples: u32,
    pub gap: Option<u64>,
    pub verdict: Verdict,
}

pub fn verdict(step: StepRef, mode: Mode, judged: Judged) -> EventBody {
    let timed = judged.window.is_some() || judged.evidence.is_some();
    EventBody::Verdict(VerdictEvent {
        step,
        mode,
        window: judged.window,
        evidence: judged.evidence,
        clock: timed.then_some(V),
        value: judged.value,
        origin: judged.origin,
        samples: judged.samples,
        gap: judged.gap,
        verdict: judged.verdict,
    })
}

/// The verdict of an `expect` outside a window that read `got` at the point `at`.
pub fn checked(
    step: StepRef,
    at: u64,
    got: Value,
    origin: Origin,
    verdict_word: Verdict,
) -> EventBody {
    verdict(
        step,
        Mode::Expect,
        Judged {
            window: None,
            evidence: Some(interval(at, at)),
            value: Some(got),
            origin: Some(origin),
            samples: 1,
            gap: None,
            verdict: verdict_word,
        },
    )
}

/// The line of a judging line that did not run.
pub fn not_evaluated(step: StepRef, mode: Mode, verdict_word: Verdict) -> EventBody {
    verdict(
        step,
        mode,
        Judged {
            window: None,
            evidence: None,
            value: None,
            origin: None,
            samples: 0,
            gap: None,
            verdict: verdict_word,
        },
    )
}

pub fn wait(step: StepRef, from: u64, to: u64, late: u64) -> EventBody {
    EventBody::Wait(WaitEvent {
        step,
        t: span(from, to),
        clock: V,
        late,
    })
}

pub fn safe(
    role: &str,
    t: Option<TimeSpan>,
    outcome: LineOutcome,
    channels: Vec<(&str, Option<bool>)>,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Safe(SafeEvent {
        role: name(role),
        t,
        clock: t.map(|_| V),
        outcome,
        channels: channels
            .into_iter()
            .map(|(channel, commanded)| SafeChannelLine {
                channel: channel.to_owned(),
                commanded,
            })
            .collect(),
        detail,
    })
}

pub fn end_state(role: &str, state: EndState) -> EventBody {
    EventBody::EndState(EndStateEvent {
        role: name(role),
        channel: "1".to_owned(),
        state,
    })
}

/// The end safing of `main` on the twin at the point `at`: the safe request done with channel
/// `1` commanded, the confirm read `output == off`, the end state confirmed.
pub fn safed(at: u64) -> Vec<EventBody> {
    vec![
        safe(
            "main",
            Some(span(at, at)),
            LineOutcome::Done,
            vec![("1", Some(true))],
            None,
        ),
        read_one(
            None,
            "output",
            ReadCause::SafeConfirm,
            at,
            word("off"),
            Origin::SetpointReadback,
        ),
        end_state("main", EndState::Confirmed),
    ]
}

pub fn fault(detail_kind: &str, at: u64) -> EventBody {
    EventBody::Fault(FaultEvent {
        kind: FaultKind::PortLost,
        detail: detail(detail_kind, None),
        at: Some(Nanos(at)),
        clock: Some(V),
    })
}

/// A limit note.
pub fn note(limit: &str, limit_kind: &str, bound: Value, got: Value, from: &str) -> LimitNote {
    let (Value::Quantity(bound), Value::Quantity(got)) = (bound, got) else {
        panic!("a limit note holds quantities");
    };
    LimitNote {
        limit: limit.to_owned(),
        limit_kind: name(limit_kind),
        bound,
        got,
        from: from.to_owned(),
    }
}

/// The kind of each line, for the shape of a record.
pub fn kinds(lines: &[EventBody]) -> Vec<&'static str> {
    lines
        .iter()
        .map(|line| match line {
            EventBody::Header(_) => "header",
            EventBody::Refused(_) => "refused",
            EventBody::Fault(_) => "fault",
            EventBody::SafePlan(_) => "safe_plan",
            EventBody::Enter(_) => "enter",
            EventBody::Leave(_) => "leave",
            EventBody::Action(_) => "action",
            EventBody::Read(_) => "read",
            EventBody::Wait(_) => "wait",
            EventBody::Verdict(_) => "verdict",
            EventBody::Safe(_) => "safe",
            EventBody::EndState(_) => "end_state",
            EventBody::Tail => "tail",
            _ => "other",
        })
        .collect()
}

/// The verdict lines, in order.
pub fn verdicts(lines: &[EventBody]) -> Vec<&VerdictEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

/// The leave lines' flows, in order.
pub fn flows(lines: &[EventBody]) -> Vec<Flow> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Leave(leave) => Some(leave.flow),
            _ => None,
        })
        .collect()
}

/// The action lines, in order.
pub fn actions(lines: &[EventBody]) -> Vec<&ActionEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Action(action) => Some(action),
            _ => None,
        })
        .collect()
}

/// The run's lines folded as a record: a header of fake digests before them, the tail after
/// them (`hbs_record::fold`). The tests read the verdicts of the tests from it.
pub fn folded(lines: &[EventBody]) -> RunResult {
    let header = Header {
        record: RECORD_VERSION,
        protocol: 1,
        tool: Tool {
            name: "hbs".to_owned(),
            version: "*".to_owned(),
        },
        run: "*".to_owned(),
        started_utc: "*".to_owned(),
        target: Source::Simulated,
        clock: V,
        checked: Vec::new(),
        dut: DutRef {
            name: name("board"),
            input: digest('d'),
        },
        sim_model: None,
        registry: digest('e'),
        input_digest: digest('f'),
        inputs: Vec::new(),
        roles: Vec::new(),
        flags: Vec::new(),
    };
    let bodies = std::iter::once(EventBody::Header(header))
        .chain(lines.iter().cloned())
        .chain(std::iter::once(EventBody::Tail));
    let events: Vec<Event> = bodies
        .zip(0..)
        .map(|(body, n)| Event {
            n,
            source: Source::Simulated,
            body,
        })
        .collect();
    match fold(&events) {
        Ok(result) => result,
        Err(error) => panic!("the lines do not fold as a record: {error:?}"),
    }
}

/// The verdict of each test of the folded lines, with its setup and cleanup failures.
pub fn tests_of(lines: &[EventBody]) -> Vec<(Verdict, bool, bool)> {
    folded(lines)
        .tests
        .iter()
        .map(|test| (test.verdict, test.setup_failed, test.cleanup_failed))
        .collect()
}

/// The lines are the expected ones: the first line that differs is named by its record number
/// (the header is line 0).
pub fn assert_lines(actual: &[EventBody], expected: &[EventBody], what: &str) {
    for (index, (got, want)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(got, want, "{what}: line {}", index + 1);
    }
    assert_eq!(
        actual.len(),
        expected.len(),
        "{what}: the number of lines; the kinds were {:?}",
        kinds(actual)
    );
}
