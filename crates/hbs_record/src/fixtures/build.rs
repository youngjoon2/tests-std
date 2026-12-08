//! Small helpers that the event fixtures are written with.
//!
//! A helper puts given values into a line; it decides nothing. Every time, value, origin,
//! outcome and verdict of a fixture is written where the fixture calls the helper. Numbering
//! is the one thing done here: [`numbered`] gives the lines their places from 0, as the writer
//! does.

use hbs_schema::fixtures::{amps, name, step, type_id, volts};
use hbs_schema::{
    ClockName, Detail, Digest, LimitNote, Nanos, Origin, ScopeSeg, Source, StepRef, TimeInterval,
    TimeSpan, Value, Verdict,
};

use crate::fixtures::REFERENCE_RECORD;
use crate::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody, Flow,
    Header, InputKind, InputRef, Leave, LineOutcome, Mode, ReadCause, ReadEvent, ReadValue,
    RoleRef, RunSelection, SafeChannelLine, SafeEvent, SafePlanEvent, SafePlanLine, ScopeKind,
    Tool, VerdictEvent, WaitEvent,
};

/// The poll period of every reading of `supply@1`: 100 ms.
pub(crate) const P: u64 = 100_000_000;

/// One second.
pub(crate) const SECOND: u64 = 1_000_000_000;

/// The text a reference record holds at a masked header place.
pub(crate) const MASKED: &str = "*";

/// The record of these lines: numbered from 0, every line stamped `simulated`.
pub(crate) fn numbered(bodies: Vec<EventBody>) -> Vec<Event> {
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

/// The path of a body line of test `test` (1-based).
pub(crate) fn body(test: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(test)]
}

/// The path of a line in the `setup` of test `test`.
pub(crate) fn setup(test: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(test), ScopeSeg::Setup]
}

/// The path of a line in the `teardown` of test `test`.
pub(crate) fn teardown(test: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(test), ScopeSeg::Teardown]
}

/// The step of line `line` of the file with digest `input`.
pub(crate) fn at_line(input: &Digest, line: u32, path: &[ScopeSeg]) -> StepRef {
    step(input, line, path)
}

pub(crate) fn word(text: &str) -> Value {
    Value::Word(name(text))
}

/// A voltage in `V`.
pub(crate) fn v(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(volts(mantissa, scale))
}

/// A current in `A`.
pub(crate) fn a(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(amps(mantissa, scale))
}

pub(crate) fn span(start: u64, end: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(start),
        end: Nanos(end),
    }
}

/// The interval of one instant: `[at, at]`.
pub(crate) fn instant(at: u64) -> TimeSpan {
    span(at, at)
}

/// An interval with both bounds known.
pub(crate) fn interval(earliest: u64, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(earliest)),
        latest: Nanos(latest),
    }
}

pub(crate) fn detail(kind: &str, text: Option<&str>) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    })
}

/// What a header holds that differs between records.
pub(crate) struct HeaderParts<'a> {
    pub(crate) dut_name: &'a str,
    pub(crate) dut: Digest,
    pub(crate) sim: Option<Digest>,
    pub(crate) registry: Digest,
    pub(crate) input_digest: Digest,
    pub(crate) tests: Vec<Digest>,
    pub(crate) types: Vec<Digest>,
    pub(crate) roles: &'a [&'a str],
}

/// The header of a simulated run, with `*` at the four masked places.
pub(crate) fn header(parts: HeaderParts<'_>) -> EventBody {
    let path = || MASKED.to_owned();
    let mut inputs: Vec<InputRef> = parts
        .tests
        .into_iter()
        .map(|input| InputRef {
            kind: InputKind::Test,
            path: path(),
            input,
        })
        .collect();
    inputs.push(InputRef {
        kind: InputKind::Dut,
        path: path(),
        input: parts.dut.clone(),
    });
    if let Some(sim) = &parts.sim {
        inputs.push(InputRef {
            kind: InputKind::Sim,
            path: path(),
            input: sim.clone(),
        });
    }
    inputs.extend(parts.types.into_iter().map(|input| InputRef {
        kind: InputKind::Type,
        path: path(),
        input,
    }));
    EventBody::Header(Header {
        arming: None,
        bench: None,
        started_by: None,

        record: REFERENCE_RECORD,
        protocol: 1,
        tool: Tool {
            name: "hbs".to_owned(),
            version: MASKED.to_owned(),
        },
        run: MASKED.to_owned(),
        started_utc: MASKED.to_owned(),
        target: Source::Simulated,
        clock: ClockName::Virtual,
        checked: vec!["test".to_owned(), "plan".to_owned(), "engine".to_owned()],
        dut: DutRef {
            name: name(parts.dut_name),
            input: parts.dut,
        },
        sim_model: parts.sim,
        registry: parts.registry,
        input_digest: parts.input_digest,
        inputs,
        path_kinds: Vec::new(),
        roles: parts
            .roles
            .iter()
            .map(|role| RoleRef {
                verification: Vec::new(),

                role: name(role),
                type_id: type_id("supply", 1),
                source: Source::Simulated,
                driver: None,
            })
            .collect(),
        flags: Vec::new(),
        packs: Vec::new(),
        units: Vec::new(),
        selection: RunSelection::default(),
        images: Vec::new(),
        suite: None,
        secrets: None,
    })
}

/// The safe plan of a `supply@1` role: revision 1, channel `1`, target `off`, no delay, no
/// grace, stored.
pub(crate) fn safe_plan(role: &str) -> EventBody {
    EventBody::SafePlan(SafePlanEvent {
        role: name(role),
        revision: 1,
        plan: vec![SafePlanLine {
            channel: "1".to_owned(),
            target: name("off"),
            delay_ms: 0,
            grace_ms: 0,
            session_id: None,
        }],
        outcome: LineOutcome::Done,
        detail: None,
        nothing: None,
    })
}

pub(crate) fn enter(step: StepRef, title: &str, at: u64) -> EventBody {
    EventBody::Enter(Enter {
        step,
        scope: ScopeKind::Test,
        title: Some(title.to_owned()),
        at: Nanos(at),
        clock: ClockName::Virtual,
        iter: None,
    })
}

pub(crate) fn leave(step: StepRef, flow: Flow, at: u64) -> EventBody {
    EventBody::Leave(Leave {
        step,
        scope: ScopeKind::Test,
        flow,
        at: Nanos(at),
        clock: ClockName::Virtual,
        reason: None,
    })
}

/// An action line. `t` is the send-to-reply interval when a request was written.
pub(crate) struct Action<'a> {
    pub(crate) step: StepRef,
    pub(crate) role: &'a str,
    pub(crate) verb: &'a str,
    pub(crate) args: Vec<(&'a str, Value)>,
    pub(crate) t: Option<TimeSpan>,
    pub(crate) outcome: ActionOutcome,
    pub(crate) below_min: Vec<LimitNote>,
    pub(crate) detail: Option<Detail>,
}

pub(crate) fn action(action: Action<'_>) -> EventBody {
    EventBody::Action(ActionEvent {
        step: action.step,
        role: name(action.role),
        verb: name(action.verb),
        args: action
            .args
            .into_iter()
            .map(|(arg, value)| (name(arg), value.into()))
            .collect(),
        clock: action.t.map(|_| ClockName::Virtual),
        t: action.t,
        outcome: action.outcome,
        below_min: action.below_min.into_iter().map(Into::into).collect(),
        detail: action.detail,
        engine_release: false,
    })
}

/// An action that was sent at `at` and answered `done` at the same instant.
pub(crate) fn done(
    step: StepRef,
    role: &str,
    verb: &str,
    args: Vec<(&str, Value)>,
    at: u64,
) -> EventBody {
    action(Action {
        step,
        role,
        verb,
        args,
        t: Some(instant(at)),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        below_min: Vec::new(),
        detail: None,
    })
}

/// `main.set voltage=12V limit=2A`, done at `at`.
pub(crate) fn set_12_2(step: StepRef, at: u64) -> EventBody {
    done(
        step,
        "main",
        "set",
        vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        at,
    )
}

/// A read line.
pub(crate) struct Read<'a> {
    pub(crate) step: Option<StepRef>,
    pub(crate) role: &'a str,
    pub(crate) reading: &'a str,
    pub(crate) cause: ReadCause,
    pub(crate) t: Option<TimeSpan>,
    pub(crate) outcome: LineOutcome,
    pub(crate) values: Vec<ReadValue>,
    pub(crate) detail: Option<Detail>,
}

pub(crate) fn read(read: Read<'_>) -> EventBody {
    EventBody::Read(ReadEvent {
        step: read.step,
        role: name(read.role),
        reading: name(read.reading),
        cause: read.cause,
        clock: read.t.map(|_| ClockName::Virtual),
        t: read.t,
        outcome: ActionOutcome::Issued(read.outcome),
        values: read.values,
        detail: read.detail,
        args: Vec::new(),
        handle: None,
        basis: None,
    })
}

/// One value as the adapter reported it, stamped `[at, at]` on the virtual clock.
pub(crate) fn value_at(field: &str, value: Value, origin: Origin, at: u64) -> ReadValue {
    ReadValue {
        field: name(field),
        value: value.into(),
        origin,
        t: interval(at, at),
        clock: ClockName::Virtual,
    }
}

/// A `done` read of a single-valued reading at the instant `at`: the field has the reading's
/// name.
pub(crate) fn read_one(
    step: Option<StepRef>,
    role: &str,
    reading: &str,
    cause: ReadCause,
    at: u64,
    value: Value,
    origin: Origin,
) -> EventBody {
    read(Read {
        step,
        role,
        reading,
        cause,
        t: Some(instant(at)),
        outcome: LineOutcome::Done,
        values: vec![value_at(reading, value, origin, at)],
        detail: None,
    })
}

/// The precondition read of `<role>.setpoint` at `at`, done, with these two fields as
/// `setpoint_readback`.
pub(crate) fn setpoint(
    step: StepRef,
    role: &str,
    at: u64,
    voltage: Value,
    limit: Value,
) -> EventBody {
    read(Read {
        step: Some(step),
        role,
        reading: "setpoint",
        cause: ReadCause::Precondition,
        t: Some(instant(at)),
        outcome: LineOutcome::Done,
        values: vec![
            value_at("voltage", voltage, Origin::SetpointReadback, at),
            value_at("limit", limit, Origin::SetpointReadback, at),
        ],
        detail: None,
    })
}

/// A verdict line, member by member.
pub(crate) struct Judged {
    pub(crate) step: StepRef,
    pub(crate) mode: Mode,
    pub(crate) window: Option<TimeSpan>,
    pub(crate) evidence: Option<TimeInterval>,
    pub(crate) value: Option<Value>,
    pub(crate) origin: Option<Origin>,
    pub(crate) samples: u32,
    pub(crate) gap: Option<u64>,
    pub(crate) verdict: Verdict,
}

pub(crate) fn verdict(judged: Judged) -> EventBody {
    let timed = judged.window.is_some() || judged.evidence.is_some();
    EventBody::Verdict(VerdictEvent {
        unrun: None,
        step: judged.step,
        mode: judged.mode,
        ordinal: None,
        window: judged.window,
        evidence: judged.evidence,
        clock: timed.then_some(ClockName::Virtual),
        value: judged.value.map(Into::into),
        origin: judged.origin,
        computed_from: None,
        samples: judged.samples,
        gap: judged.gap,
        read_late: None,
        verdict: judged.verdict,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    })
}

/// The verdict of an `expect` outside a window that read once at `at`: evidence `[at, at]`,
/// the read's value and origin, one sample, no gap.
pub(crate) fn checked(
    step: StepRef,
    at: u64,
    value: Value,
    origin: Origin,
    verdict_word: Verdict,
) -> EventBody {
    verdict(Judged {
        step,
        mode: Mode::Expect,
        window: None,
        evidence: Some(interval(at, at)),
        value: Some(value),
        origin: Some(origin),
        samples: 1,
        gap: None,
        verdict: verdict_word,
    })
}

/// The verdict of a judging line that was not evaluated: no time, no value, no sample.
pub(crate) fn not_evaluated(step: StepRef, mode: Mode, verdict_word: Verdict) -> EventBody {
    verdict(Judged {
        step,
        mode,
        window: None,
        evidence: None,
        value: None,
        origin: None,
        samples: 0,
        gap: None,
        verdict: verdict_word,
    })
}

pub(crate) fn wait(step: StepRef, from: u64, to: u64, late: u64) -> EventBody {
    EventBody::Wait(WaitEvent {
        step,
        t: span(from, to),
        clock: ClockName::Virtual,
        late: Some(late),
        until_met: false,
    })
}

/// A safe line of channel `1`.
pub(crate) fn safe(
    role: &str,
    t: Option<TimeSpan>,
    outcome: LineOutcome,
    commanded: Option<Option<bool>>,
    detail: Option<Detail>,
) -> EventBody {
    EventBody::Safe(SafeEvent {
        role: name(role),
        clock: t.map(|_| ClockName::Virtual),
        t,
        outcome,
        channels: commanded
            .map(|commanded| SafeChannelLine {
                reason: None,

                channel: "1".to_owned(),
                commanded,
            })
            .into_iter()
            .collect(),
        detail,
        sessions: Vec::new(),
    })
}

pub(crate) fn end_state(role: &str, state: EndState) -> EventBody {
    EventBody::EndState(EndStateEvent {
        reason: None,

        role: name(role),
        channel: "1".to_owned(),
        state,
    })
}

/// The safing of one role at `at` that the adapter reports as commanded and that the confirm
/// read finds in the safe state: `safe`, the confirm read of `output` (`off`), and the end
/// state `confirmed`.
pub(crate) fn safed(role: &str, at: u64) -> Vec<EventBody> {
    vec![
        safe(
            role,
            Some(instant(at)),
            LineOutcome::Done,
            Some(Some(true)),
            None,
        ),
        read_one(
            None,
            role,
            "output",
            ReadCause::SafeConfirm,
            at,
            word("off"),
            Origin::SetpointReadback,
        ),
        end_state(role, EndState::Confirmed),
    ]
}
