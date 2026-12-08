//! Small helpers that the stage-2 reference records of contract 29 are written with
//! (`records_b.rs`, `results_b.rs`).
//!
//! As in `build.rs`, a helper puts given values into a line and decides nothing: every time,
//! value, origin, outcome and verdict is written where the record calls the helper. The
//! helpers fix only what every line of a simulated run has: the clock `virtual` beside every
//! time, an interval of one instant for every exchange (`hbs_wire.md` 6, rule 4), and the
//! members a line kind leaves empty unless it is given them.

use hbs_schema::fixtures::{decimal, name, step, type_name, unit};
use hbs_schema::{
    ClockName, Detail, Digest, Dimension, Name, Nanos, Origin, Quantity, ScopeSeg, SkipReason,
    StepRef, TimeInterval, TimeSpan, Unit, Value, Verdict,
};

use crate::{
    ActionEvent, ActionOutcome, EndState, EndStateEvent, Enter, EventBody, FaultEvent, FaultKind,
    Flow, IterInfo, Leave, LetEvent, LetSource, LineOutcome, LineResult, LineThrough, LineValue,
    MarkEvent, Mode, ReadCause, ReadEvent, ReadValue, ResourceEvent, ResourceOp, ResourceOutcome,
    SafeChannelLine, SafeEvent, SafeNothing, SafePlanEvent, SafePlanLine, ScopeKind, ScopeResult,
    StreamEvent, StreamItemLine, StreamRef, SubscribeEvent, TestResult, VerdictEvent, VerdictNote,
    WaitEvent,
};

/// One millisecond in ns.
pub(crate) const MS: u64 = 1_000_000;

/// The step of line `line` of the file with digest `input`.
pub(crate) fn st(input: &Digest, line: u32, path: &[ScopeSeg]) -> StepRef {
    step(input, line, path)
}

fn instant(at: u64) -> Option<TimeSpan> {
    Some(TimeSpan {
        start: Nanos(at),
        end: Nanos(at),
    })
}

fn virt() -> Option<ClockName> {
    Some(ClockName::Virtual)
}

fn named(entries: Vec<(&str, LineValue)>) -> Vec<(Name, LineValue)> {
    entries
        .into_iter()
        .map(|(key, value)| (name(key), value))
        .collect()
}

/// A detail of a line: its kind and, when the answer gave one, its text.
pub(crate) fn detail(kind: &str, text: Option<&str>) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    })
}

// ---------------------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------------------

/// A quantity in a unit of the product table: `q(25, 2, "A")` is `0.25 A`.
pub(crate) fn q(mantissa: i128, scale: u8, symbol: &str) -> LineValue {
    LineValue::Known(Value::Quantity(Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    }))
}

/// A speed in the unit `rpm` of the pack `demo` (dimension `demo.rotation`, factor 1), as
/// the header of the demo run declares it.
pub(crate) fn rpm(value: i128) -> LineValue {
    LineValue::Known(Value::Quantity(Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: Dimension::Pack(type_name("demo.rotation")),
            factor: decimal(1, 0),
        },
    }))
}

pub(crate) fn wd(word: &str) -> LineValue {
    LineValue::Known(Value::Word(name(word)))
}

pub(crate) fn tx(text: &str) -> LineValue {
    LineValue::Known(Value::Text(text.to_owned()))
}

pub(crate) fn int(value: i128) -> LineValue {
    LineValue::Known(Value::Int(value))
}

pub(crate) fn hex(bytes: &[u8]) -> LineValue {
    LineValue::Known(Value::Bytes(bytes.to_vec()))
}

pub(crate) fn adr(address: u64) -> LineValue {
    LineValue::Known(Value::Address(address))
}

pub(crate) fn yes(value: bool) -> LineValue {
    LineValue::Known(Value::Bool(value))
}

pub(crate) fn pth(path: &str) -> LineValue {
    LineValue::Known(Value::Path(path.to_owned()))
}

// ---------------------------------------------------------------------------------------
// Lines
// ---------------------------------------------------------------------------------------

/// The stored safe plan of a role: one entry on `channel` to `target`, stored (`done`).
pub(crate) fn safe_plan(role: &str, channel: &str, target: &str) -> EventBody {
    EventBody::SafePlan(SafePlanEvent {
        role: name(role),
        revision: 1,
        plan: vec![SafePlanLine {
            channel: channel.to_owned(),
            target: name(target),
            delay_ms: 0,
            grace_ms: 0,
            session_id: None,
        }],
        outcome: LineOutcome::Done,
        detail: None,
        nothing: None,
    })
}

/// The stored safe plan of a role whose safe position sends nothing: no entry, stored, and
/// the position as the reason (OD-64 (a), `hbs_record.md` 18.1).
pub(crate) fn safe_plan_nothing(role: &str, position: &str) -> EventBody {
    EventBody::SafePlan(SafePlanEvent {
        role: name(role),
        revision: 1,
        plan: Vec::new(),
        outcome: LineOutcome::Done,
        detail: None,
        nothing: Some(SafeNothing::Position(name(position))),
    })
}

pub(crate) fn enter(
    step: StepRef,
    scope: ScopeKind,
    title: Option<&str>,
    at: u64,
    iter: Option<IterInfo>,
) -> EventBody {
    EventBody::Enter(Enter {
        step,
        scope,
        title: title.map(str::to_owned),
        at: Nanos(at),
        clock: ClockName::Virtual,
        iter,
    })
}

/// The round `index` of `count` with its loop variables.
pub(crate) fn round(index: u32, count: u32, vars: Vec<(&str, LineValue)>) -> Option<IterInfo> {
    Some(IterInfo {
        index,
        count: Some(count),
        vars: named(vars),
    })
}

pub(crate) fn leave(
    step: StepRef,
    scope: ScopeKind,
    flow: Flow,
    at: u64,
    reason: Option<SkipReason>,
) -> EventBody {
    EventBody::Leave(Leave {
        step,
        scope,
        flow,
        at: Nanos(at),
        clock: ClockName::Virtual,
        reason,
    })
}

/// An action of `role.verb` that the twin answered `done` at the instant `at`.
pub(crate) fn act(
    step: StepRef,
    role: &str,
    verb: &str,
    args: Vec<(&str, LineValue)>,
    at: u64,
) -> EventBody {
    EventBody::Action(ActionEvent {
        step,
        role: name(role),
        verb: name(verb),
        args: named(args),
        t: instant(at),
        clock: virt(),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        below_min: Vec::new(),
        detail: None,
        engine_release: false,
    })
}

/// The safe verb of `role` that the engine sent at the end of a scope to release a holding
/// the scope still held (H2): answered `done` at `at`, the step of the scope.
pub(crate) fn release(step: StepRef, role: &str, verb: &str, at: u64) -> EventBody {
    EventBody::Action(ActionEvent {
        step,
        role: name(role),
        verb: name(verb),
        args: Vec::new(),
        t: instant(at),
        clock: virt(),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        below_min: Vec::new(),
        detail: None,
        engine_release: true,
    })
}

/// A read of `role.reading` answered `done` at the instant `at`; each value is a field with
/// its value and origin, stamped `[at, at]` on the virtual clock.
pub(crate) fn read(
    step: Option<StepRef>,
    role: &str,
    reading: &str,
    cause: ReadCause,
    args: Vec<(&str, LineValue)>,
    at: u64,
    values: Vec<(&str, LineValue, Origin)>,
) -> EventBody {
    EventBody::Read(ReadEvent {
        step,
        role: name(role),
        reading: name(reading),
        cause,
        t: instant(at),
        clock: virt(),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        values: values
            .into_iter()
            .map(|(field, value, origin)| ReadValue {
                field: name(field),
                value,
                origin,
                t: TimeInterval {
                    earliest: Some(Nanos(at)),
                    latest: Nanos(at),
                },
                clock: ClockName::Virtual,
            })
            .collect(),
        detail: None,
        args: named(args),
        handle: None,
        basis: None,
    })
}

/// `wait D` from `from` to `to`, `late` ns after its end.
pub(crate) fn wait_for(step: StepRef, from: u64, to: u64, late: u64) -> EventBody {
    EventBody::Wait(WaitEvent {
        step,
        t: TimeSpan {
            start: Nanos(from),
            end: Nanos(to),
        },
        clock: ClockName::Virtual,
        late: Some(late),
        until_met: false,
    })
}

/// A `wait until` from the line at `from` to the holding sample at `to`.
pub(crate) fn wait_met(step: StepRef, from: u64, to: u64) -> EventBody {
    EventBody::Wait(WaitEvent {
        step,
        t: TimeSpan {
            start: Nanos(from),
            end: Nanos(to),
        },
        clock: ClockName::Virtual,
        late: None,
        until_met: true,
    })
}

/// What a verdict line records besides its step, mode and verdict (`hbs_record.md` 5.2,
/// `hbs_engine.md` 16.13). The line has a clock when it has a window or an evidence.
pub(crate) struct Judge {
    pub(crate) window: Option<(u64, u64)>,
    pub(crate) hold: Option<u64>,
    pub(crate) evidence: Option<(Option<u64>, u64)>,
    pub(crate) value: Option<LineValue>,
    pub(crate) origin: Option<Origin>,
    pub(crate) samples: u32,
    pub(crate) gap: Option<u64>,
    pub(crate) through: Option<u64>,
    pub(crate) notes: Vec<VerdictNote>,
}

impl Judge {
    /// Nothing recorded: no window, no evidence, no value, no sample.
    pub(crate) fn none() -> Judge {
        Judge {
            window: None,
            hold: None,
            evidence: None,
            value: None,
            origin: None,
            samples: 0,
            gap: None,
            through: None,
            notes: Vec::new(),
        }
    }
}

pub(crate) fn verdict(step: StepRef, mode: Mode, verdict: Verdict, judge: Judge) -> EventBody {
    let timed = judge.window.is_some() || judge.evidence.is_some();
    EventBody::Verdict(VerdictEvent {
        unrun: None,
        step,
        mode,
        ordinal: None,
        window: judge.window.map(|(start, end)| TimeSpan {
            start: Nanos(start),
            end: Nanos(end),
        }),
        evidence: judge.evidence.map(|(earliest, latest)| TimeInterval {
            earliest: earliest.map(Nanos),
            latest: Nanos(latest),
        }),
        clock: if timed { virt() } else { None },
        value: judge.value,
        origin: judge.origin,
        computed_from: None,
        samples: judge.samples,
        gap: judge.gap,
        read_late: None,
        verdict,
        hold: judge.hold,
        through: judge.through.map(Nanos),
        notes: judge.notes,
        basis: None,
    })
}

/// A subscription of `role.reading` as the stream `s<stream>`, answered at `at`.
pub(crate) fn subscribe(
    stream: u32,
    role: &str,
    reading: &str,
    at: u64,
    outcome: LineOutcome,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Subscribe(SubscribeEvent {
        stream: StreamRef(stream),
        role: name(role),
        reading: name(reading),
        t: instant(at),
        clock: virt(),
        outcome,
        detail,
    })
}

/// A barrier on the stream `s<stream>` for the judging line `step`, answered at `at`.
pub(crate) fn mark(
    stream: u32,
    step: StepRef,
    mark_seq: Option<u64>,
    at: u64,
    outcome: LineOutcome,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Mark(MarkEvent {
        stream: StreamRef(stream),
        step,
        mark_seq,
        t: instant(at),
        clock: virt(),
        outcome,
        detail,
    })
}

/// One `device.event` of the stream `s<stream>` handed to the engine at `at`, with the
/// watermark the host understood, if the message carried one.
pub(crate) fn event(
    stream: u32,
    seq: u64,
    at: u64,
    items: Vec<StreamItemLine>,
    through: Option<(u64, ClockName)>,
) -> EventBody {
    EventBody::Stream(StreamEvent {
        unknown_fields: Vec::new(),

        stream: StreamRef(stream),
        seq,
        at: Nanos(at),
        clock: ClockName::Virtual,
        items,
        through: through.map(|(at, clock)| LineThrough::Understood {
            ns: Nanos(at),
            clock,
        }),
    })
}

/// An understood item stamped `[at, at]` on the virtual clock.
pub(crate) fn item(at: u64, origin: Origin, data: Vec<(&str, LineValue)>) -> StreamItemLine {
    StreamItemLine::Understood {
        t: TimeInterval {
            earliest: Some(Nanos(at)),
            latest: Nanos(at),
        },
        clock: ClockName::Virtual,
        origin,
        data: named(data),
    }
}

/// A `let` line with its evidence interval on the virtual clock.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per member of the let line; a struct would only rename them"
)]
pub(crate) fn let_line(
    step: StepRef,
    slot: &str,
    role: &str,
    reading: &str,
    value: LineValue,
    origin: Origin,
    earliest: u64,
    latest: u64,
) -> EventBody {
    EventBody::Let(LetEvent {
        step,
        name: name(slot),
        source: LetSource::Reading {
            role: name(role),
            reading: name(reading),
        },
        value,
        origin: Some(origin),
        computed_from: None,
        evidence: Some(TimeInterval {
            earliest: Some(Nanos(earliest)),
            latest: Nanos(latest),
        }),
        clock: virt(),
    })
}

/// A `resource` line of the handle `handle` that ended `done`.
pub(crate) fn resource(
    step: StepRef,
    op: ResourceOp,
    handle: &str,
    reading: Option<(&str, &str)>,
    path: Option<&str>,
    items: Option<u64>,
) -> EventBody {
    EventBody::Resource(ResourceEvent {
        step: Some(step),
        op,
        handle: name(handle),
        reading: reading.map(|(role, stream)| (name(role), name(stream))),
        outcome: ResourceOutcome::Done,
        engine_release: false,
        path: path.map(str::to_owned),
        items,
        detail: None,
        session: None,
    })
}

/// `device.safe` of a role, answered `done` at `at` with the one channel commanded.
pub(crate) fn safe(role: &str, channel: &str, at: u64) -> EventBody {
    EventBody::Safe(SafeEvent {
        role: name(role),
        t: instant(at),
        clock: virt(),
        outcome: LineOutcome::Done,
        channels: vec![SafeChannelLine {
            reason: None,

            channel: channel.to_owned(),
            commanded: Some(true),
        }],
        detail: None,
        sessions: Vec::new(),
    })
}

pub(crate) fn end_state(role: &str, channel: &str, state: EndState) -> EventBody {
    EventBody::EndState(EndStateEvent {
        reason: None,

        role: name(role),
        channel: channel.to_owned(),
        state,
    })
}

/// The run stopped using its port at `at`, for the reason `detail`.
pub(crate) fn port_lost(detail: Option<Detail>, at: u64) -> EventBody {
    EventBody::Fault(FaultEvent {
        kind: FaultKind::PortLost,
        detail,
        at: Some(Nanos(at)),
        clock: Some(ClockName::Virtual),
    })
}

// ---------------------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------------------

pub(crate) fn line_result(step: StepRef, verdict: Verdict) -> LineResult {
    LineResult {
        evidence: None,
        notes: Vec::new(),
        step,
        verdict,
        blocked_by: None,
    }
}

/// The fold of a step, call or iteration scope.
pub(crate) fn scope_result(
    step: StepRef,
    scope: ScopeKind,
    title: Option<&str>,
    iter: Option<IterInfo>,
    verdict: Verdict,
    children: Vec<ScopeResult>,
    lines: Vec<LineResult>,
) -> ScopeResult {
    ScopeResult {
        step,
        scope,
        title: title.map(str::to_owned),
        iter,
        verdict,
        children,
        lines,
    }
}

/// The fold of a test that had no setup or cleanup failure and was not stopped by its file.
pub(crate) fn test_result(
    step: StepRef,
    title: &str,
    verdict: Verdict,
    checks: u32,
    lines: Vec<LineResult>,
    scopes: Vec<ScopeResult>,
    engine_released: bool,
) -> TestResult {
    TestResult {
        step,
        title: title.to_owned(),
        verdict,
        checks,
        setup_failed: false,
        cleanup_failed: false,
        lines,
        scopes,
        engine_released,
        file_setup_failed: false,
        stopped: None,
        cut_by: None,
        operator_cut: None,
        slot_overruns: Vec::new(),
        suite_setup_failed: false,
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    }
}
