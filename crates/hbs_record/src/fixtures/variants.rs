//! The typed form of `fixtures/s1/runs/variants.lines`: one record line for every line kind,
//! member and spelling that no scenario record holds, line for line.
//!
//! The lines are not one record: each stands alone. Their numbers are their places from 0, the
//! header first. Digests are visibly fake (one repeated hex digit); step references point at
//! no file.

use hbs_schema::fixtures::{digest, name, type_id, volts};
use hbs_schema::{
    ClockName, Digest, EffectClass, InconclusiveReason, Layer, Nanos, NotEvaluatedReason, Origin,
    Severity, SkipReason, Source, TimeInterval, Verdict,
};
use hbs_text::{ByteRange, Position};

use crate::fixtures::REFERENCE_RECORD;
use crate::fixtures::build::{
    Action, Judged, MASKED, Read, a, action, at_line, body, detail, end_state, instant, interval,
    numbered, read, safe, setup, span, v, value_at, verdict, wait, word,
};
use crate::{
    ActionOutcome, DutRef, EndState, Event, EventBody, FaultEvent, FaultKind, Header, InputKind,
    InputRef, LimitRefusal, LineOutcome, Mode, PreconditionCause, ReadCause, ReadValue,
    RefusalError, RefusalStage, Refused, RefusedDiagnostic, RoleRef, RunSelection, SafePlanEvent,
    SafePlanLine, Tool, UnboundNote,
};

/// The file every step reference of the variants cites.
fn file() -> Digest {
    digest('4')
}

fn header() -> EventBody {
    let masked = || MASKED.to_owned();
    EventBody::Header(Header {
        arming: None,
        bench: None,
        started_by: None,

        record: REFERENCE_RECORD,
        protocol: 1,
        tool: Tool {
            name: "hbs".to_owned(),
            version: masked(),
        },
        run: masked(),
        started_utc: masked(),
        target: Source::Simulated,
        clock: ClockName::Virtual,
        checked: vec!["test".to_owned(), "plan".to_owned(), "engine".to_owned()],
        dut: DutRef {
            name: name("board_b"),
            input: digest('1'),
        },
        // A profile without `sim`: "DUT 모델 없음".
        sim_model: None,
        registry: digest('2'),
        input_digest: digest('3'),
        inputs: vec![
            InputRef {
                kind: InputKind::Test,
                path: masked(),
                input: file(),
            },
            InputRef {
                kind: InputKind::Dut,
                path: masked(),
                input: digest('1'),
            },
            InputRef {
                kind: InputKind::Type,
                path: masked(),
                input: digest('5'),
            },
        ],
        path_kinds: Vec::new(),
        roles: vec![RoleRef {
            verification: Vec::new(),

            role: name("main"),
            type_id: type_id("supply", 1),
            source: Source::Simulated,
            driver: None,
        }],
        flags: Vec::new(),
        packs: Vec::new(),
        units: Vec::new(),
        selection: RunSelection::default(),
        images: Vec::new(),
        suite: None,
        secrets: None,
    })
}

fn diagnostic(
    line: usize,
    column: usize,
    range: (usize, usize),
    severity: Severity,
    layer: Layer,
    kind: &str,
) -> RefusedDiagnostic {
    RefusedDiagnostic {
        input: file(),
        position: Position { line, column },
        range: ByteRange {
            start: range.0,
            end: range.1,
        },
        severity,
        layer,
        kind: kind.to_owned(),
        exceeded: None,
        about: None,
    }
}

fn fault(kind: FaultKind, text: Option<(&str, Option<&str>)>) -> EventBody {
    EventBody::Fault(FaultEvent {
        kind,
        detail: text.and_then(|(kind, text)| detail(kind, text)),
        at: None,
        clock: None,
    })
}

fn safe_plan(
    revision: u64,
    plan: Vec<(&str, u64, u64)>,
    outcome: LineOutcome,
    kind: &str,
    text: Option<&str>,
) -> EventBody {
    EventBody::SafePlan(SafePlanEvent {
        role: name("main"),
        revision,
        plan: plan
            .into_iter()
            .map(|(channel, delay_ms, grace_ms)| SafePlanLine {
                channel: channel.to_owned(),
                target: name("off"),
                delay_ms,
                grace_ms,
                session_id: None,
            })
            .collect(),
        outcome,
        detail: detail(kind, text),
        nothing: None,
    })
}

/// `main.on` at line 5 of test 1, refused by the guard.
fn refused_on(refusal: RefusalError) -> EventBody {
    action(Action {
        step: at_line(&file(), 5, &body(1)),
        role: "main",
        verb: "on",
        args: Vec::new(),
        t: None,
        outcome: ActionOutcome::Refused(refusal),
        below_min: Vec::new(),
        detail: None,
    })
}

fn precondition(cause: PreconditionCause) -> EventBody {
    refused_on(RefusalError::PreconditionUnverified {
        reading: name("setpoint"),
        cause,
    })
}

/// A read of `main.output` at line 7 of test 1 that did not end `done`.
fn read_output(
    cause: ReadCause,
    outcome: LineOutcome,
    kind: &str,
    text: Option<&str>,
) -> EventBody {
    read(Read {
        step: Some(at_line(&file(), 7, &body(1))),
        role: "main",
        reading: "output",
        cause,
        t: Some(instant(0)),
        outcome,
        values: Vec::new(),
        detail: detail(kind, text),
    })
}

/// A `done` read of `main.output` at line 7 of test 1 with one value.
fn read_output_done(value: ReadValue) -> EventBody {
    read(Read {
        step: Some(at_line(&file(), 7, &body(1))),
        role: "main",
        reading: "output",
        cause: ReadCause::Window,
        t: Some(instant(0)),
        outcome: LineOutcome::Done,
        values: vec![value],
        detail: None,
    })
}

/// A verdict line at line 8 of test 1.
fn judged(
    mode: Mode,
    window: Option<(u64, u64)>,
    evidence: Option<TimeInterval>,
    origin: Option<Origin>,
    samples: u32,
    gap: Option<u64>,
    verdict_word: Verdict,
) -> EventBody {
    verdict(Judged {
        step: at_line(&file(), 8, &body(1)),
        mode,
        window: window.map(|(start, end)| span(start, end)),
        evidence,
        value: None,
        origin,
        samples,
        gap,
        verdict: verdict_word,
    })
}

const P: u64 = 100_000_000;
const SECOND: u64 = 1_000_000_000;

/// The typed form of `variants.lines`, line for line.
pub fn line_variants() -> Vec<Event> {
    let inconclusive = Verdict::Inconclusive;
    let mut lines = vec![
        // 0: a header without a simulation model.
        header(),
        // 1: a refusal without a limit note, in each severity and layer the scenarios lack.
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: vec![
                diagnostic(
                    1,
                    6,
                    (5, 11),
                    Severity::Unresolved,
                    Layer::Binding,
                    "unresolved",
                ),
                diagnostic(
                    4,
                    3,
                    (40, 47),
                    Severity::Error,
                    Layer::Syntax,
                    "unknown-keyword",
                ),
                diagnostic(
                    6,
                    3,
                    (60, 65),
                    Severity::Error,
                    Layer::Structure,
                    "section-order",
                ),
            ],
            preflight: Vec::new(),
        }),
        // 2 to 5: the fault kinds the scenarios lack.
        fault(
            FaultKind::LaunchFailed,
            Some(("io", Some("file not found"))),
        ),
        fault(FaultKind::HandshakeFailed, None),
        fault(
            FaultKind::OpenFailed,
            Some(("rejected", Some("no such device"))),
        ),
        fault(FaultKind::SimNotExited, None),
        // 6 to 8: safe plans that were not stored.
        safe_plan(
            1,
            vec![("1", 0, 0)],
            LineOutcome::AdapterRejected,
            "out_of_range",
            Some("revision 1 is not above 1"),
        ),
        safe_plan(
            2,
            vec![("1", 50, 200)],
            LineOutcome::NotSent,
            "not_sent",
            None,
        ),
        safe_plan(
            3,
            vec![("1", 0, 0), ("2", 0, 0)],
            LineOutcome::Unknown,
            "deadline",
            None,
        ),
        // 9: a limit kind without a binding.
        refused_on(RefusalError::LimitUnbound(vec![UnboundNote {
            limit_kind: name("current"),
            from: "main.setpoint.limit".to_owned(),
        }])),
        // 10 to 16: every cause of an unverified precondition.
        precondition(PreconditionCause::ReadFailed),
        precondition(PreconditionCause::ReadRejected),
        precondition(PreconditionCause::ReadNotSent),
        precondition(PreconditionCause::ReadUnknown),
        precondition(PreconditionCause::FieldMissing),
        precondition(PreconditionCause::ValueUnreadable),
        precondition(PreconditionCause::OriginLowered),
        // 17: an effect class the target does not allow; the class is the detail's kind.
        action(Action {
            step: at_line(&file(), 9, &body(2)),
            role: "main",
            verb: "erase",
            args: Vec::new(),
            t: None,
            outcome: ActionOutcome::Refused(RefusalError::EffectRefused {
                effect: EffectClass::Destructive,
            }),
            below_min: Vec::new(),
            detail: None,
        }),
        // 18: a call whose deadline passed, with a fraction and another unit.
        action(Action {
            step: at_line(&file(), 6, &setup(1)),
            role: "main",
            verb: "set",
            args: vec![("voltage", v(125, 1)), ("limit", milliamps(250))],
            t: Some(span(100, 200)),
            outcome: ActionOutcome::Issued(LineOutcome::Unknown),
            below_min: Vec::new(),
            detail: detail("deadline", None),
        }),
        // 19: a call that was never written.
        action(Action {
            step: at_line(&file(), 10, &body(2)),
            role: "main",
            verb: "off",
            args: Vec::new(),
            t: None,
            outcome: ActionOutcome::Issued(LineOutcome::NotSent),
            below_min: Vec::new(),
            detail: detail("stdout_closed", None),
        }),
        // 20 to 22: reads that did not end `done`.
        read_output(
            ReadCause::Line,
            LineOutcome::DeviceRejected,
            "rejected",
            None,
        ),
        read_output(
            ReadCause::Window,
            LineOutcome::AdapterRejected,
            "unsupported",
            Some("no such member"),
        ),
        read_output(ReadCause::Precondition, LineOutcome::Failed, "failed", None),
        // 23: a confirm read that was never written.
        read(Read {
            step: None,
            role: "main",
            reading: "output",
            cause: ReadCause::SafeConfirm,
            t: None,
            outcome: LineOutcome::NotSent,
            values: Vec::new(),
            detail: detail("stdout_closed", None),
        }),
        // 24: values with the origins and clocks the scenarios lack, one with an unknown
        // earlier bound.
        read(Read {
            step: Some(at_line(&file(), 5, &body(1))),
            role: "main",
            reading: "setpoint",
            cause: ReadCause::Precondition,
            t: Some(span(0, 10)),
            outcome: LineOutcome::Done,
            values: vec![
                ReadValue {
                    field: name("voltage"),
                    value: millivolts(12000).into(),
                    origin: Origin::Commanded,
                    t: TimeInterval {
                        earliest: None,
                        latest: Nanos(5),
                    },
                    clock: ClockName::Adapter,
                },
                ReadValue {
                    field: name("limit"),
                    value: a(20, 1).into(),
                    origin: Origin::Acknowledged,
                    t: interval(3, 4),
                    clock: ClockName::Device,
                },
            ],
            detail: None,
        }),
        read_output_done(ReadValue {
            clock: ClockName::Engine,
            ..value_at("output", word("on"), Origin::CommandedUnconfirmed, 0)
        }),
        read_output_done(value_at("output", word("tripped"), Origin::Unknown, 0)),
        // 27: a wait that ended late.
        wait(at_line(&file(), 11, &body(1)), 0, P + 5_000_000, 5_000_000),
        // 28 to 33: every reason of an inconclusive line.
        judged(
            Mode::Expect,
            Some((0, SECOND)),
            Some(interval(0, 5 * P)),
            None,
            6,
            Some(P),
            inconclusive(InconclusiveReason::PausedInWindow),
        ),
        judged(
            Mode::Always,
            Some((0, SECOND)),
            None,
            None,
            0,
            None,
            inconclusive(InconclusiveReason::NoSample),
        ),
        judged(
            Mode::Expect,
            Some((0, SECOND)),
            Some(interval(0, SECOND + 250_000)),
            None,
            11,
            Some(P),
            inconclusive(InconclusiveReason::EdgeStraddle),
        ),
        judged(
            Mode::Always,
            Some((0, SECOND + 250_000_000)),
            Some(interval(250_000_000, SECOND + 250_000_000)),
            None,
            11,
            Some(250_000_000),
            inconclusive(InconclusiveReason::ObservationGap),
        ),
        judged(
            Mode::Always,
            Some((0, 0)),
            Some(interval(0, 0)),
            None,
            1,
            Some(0),
            inconclusive(InconclusiveReason::TooFewSamples),
        ),
        judged(
            Mode::Expect,
            Some((0, SECOND)),
            Some(interval(0, 0)),
            Some(Origin::CommandedUnconfirmed),
            1,
            Some(0),
            inconclusive(InconclusiveReason::WeakOrigin),
        ),
        // 34 to 38: the verdict words without weight or with the heaviest weight.
        judged(
            Mode::Always,
            None,
            None,
            None,
            0,
            None,
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
        ),
        judged(
            Mode::Expect,
            None,
            None,
            None,
            0,
            None,
            Verdict::Skipped(SkipReason::NotApplicable),
        ),
        judged(
            Mode::Expect,
            None,
            None,
            None,
            0,
            None,
            Verdict::Skipped(SkipReason::FeatureMissing),
        ),
        judged(Mode::Expect, None, None, None, 0, None, Verdict::Aborted),
        judged(Mode::Expect, None, None, None, 0, None, Verdict::NoVerdict),
    ];
    lines.extend([
        // 39: evidence with an unknown earlier bound, outside a window.
        verdict(Judged {
            step: at_line(&file(), 12, &body(1)),
            mode: Mode::Expect,
            window: None,
            evidence: Some(TimeInterval {
                earliest: None,
                latest: Nanos(2000),
            }),
            value: Some(word("on")),
            origin: Some(Origin::Measured),
            samples: 1,
            gap: None,
            verdict: Verdict::Pass,
        }),
        // 40 to 43: safe exchanges other than a plain `done`.
        safe(
            "main",
            Some(instant(0)),
            LineOutcome::AdapterRejected,
            None,
            detail("rejected", Some("busy")),
        ),
        safe(
            "main",
            None,
            LineOutcome::NotSent,
            None,
            detail("stdout_closed", None),
        ),
        safe(
            "main",
            Some(span(0, 5 * SECOND)),
            LineOutcome::Unknown,
            None,
            detail("deadline", None),
        ),
        safe_two_channels(),
        // 44: the end state the scenarios lack.
        end_state("main", EndState::Commanded),
        // 45: limit-bound values refused by the rules other than the maximum: below zero, and
        // not comparable with the binding (a voltage for the current limit). Neither names a
        // limit or a bound: no bound of the role was broken.
        action(Action {
            step: at_line(&file(), 13, &body(1)),
            role: "main",
            verb: "set",
            args: vec![("voltage", v(-5, 0)), ("limit", v(2, 0))],
            t: None,
            outcome: ActionOutcome::Refused(RefusalError::LimitRefused(vec![
                LimitRefusal::Negative {
                    limit_kind: name("voltage"),
                    got: volts(-5, 0).into(),
                    from: "arg:voltage".to_owned(),
                },
                LimitRefusal::Incomparable {
                    limit_kind: name("current"),
                    got: v(2, 0).into(),
                    from: "arg:limit".to_owned(),
                },
            ])),
            below_min: Vec::new(),
            detail: None,
        }),
    ]);
    numbered(lines)
}

/// A `done` safe exchange whose reply did not say for channel `1` and said commanded for `2`.
fn safe_two_channels() -> EventBody {
    EventBody::Safe(crate::SafeEvent {
        role: name("main"),
        t: Some(instant(0)),
        clock: Some(ClockName::Virtual),
        outcome: LineOutcome::Done,
        channels: vec![
            crate::SafeChannelLine {
                reason: None,

                channel: "1".to_owned(),
                commanded: None,
            },
            crate::SafeChannelLine {
                reason: None,

                channel: "2".to_owned(),
                commanded: Some(true),
            },
        ],
        detail: None,
        sessions: Vec::new(),
    })
}

fn millivolts(mantissa: i128) -> hbs_schema::Value {
    hbs_schema::Value::Quantity(hbs_schema::Quantity {
        value: hbs_schema::fixtures::decimal(mantissa, 0),
        unit: hbs_schema::fixtures::unit("mV"),
    })
}

fn milliamps(mantissa: i128) -> hbs_schema::Value {
    hbs_schema::Value::Quantity(hbs_schema::Quantity {
        value: hbs_schema::fixtures::decimal(mantissa, 0),
        unit: hbs_schema::fixtures::unit("mA"),
    })
}
