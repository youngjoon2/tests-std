//! The typed form of the reference records of the seven simulator scenarios and the two
//! replay-peer scenarios (plan 1.3), line for line.
//!
//! Lines are the 1-based physical lines of the scenario test files. Times are virtual ns from
//! 0; `P` is the poll period of 100 ms. The members of each line follow the description
//! document (`docs/interfaces/hbs_record.md`).

use hbs_bench::fixtures::{
    digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a, digest_sim_board_a_foreign,
};
use hbs_catalog::fixtures::digest_supply_v1;
use hbs_schema::fixtures::{limit_note, volts};
use hbs_schema::{Digest, Origin, Verdict};
use hbs_schema::{Layer, NotEvaluatedReason, Severity};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_nothing, digest_pass, digest_peer_faults,
};
use hbs_text::{ByteRange, Position};

use crate::fixtures::build::{
    Action, HeaderParts, Judged, P, Read, SECOND, a, action, at_line, body, checked, detail, done,
    end_state, enter, header, instant, interval, leave, not_evaluated, numbered, read, read_one,
    safe, safe_plan, safed, set_12_2, setpoint, setup, span, teardown, v, value_at, verdict, wait,
    word,
};
use crate::fixtures::files::{
    TEXT_RAW_RESULTS, registry_digest, run_input_digest_fail_current,
    run_input_digest_fail_teardown, run_input_digest_foreign_setpoint,
    run_input_digest_limit_static, run_input_digest_no_verdict, run_input_digest_nothing,
    run_input_digest_pass, run_input_digest_peer_faults, run_input_digest_sim_lost,
};
use crate::{
    ActionOutcome, EndState, Event, EventBody, FaultEvent, FaultKind, Flow, LimitRefusal,
    LineOutcome, Mode, ReadCause, RefusalError, RefusalStage, Refused, RefusedDiagnostic,
};

/// The header of a scenario run with `board_a`.
fn header_board_a(test: Digest, input_digest: Digest) -> EventBody {
    header(HeaderParts {
        dut_name: "board_a",
        dut: digest_dut_board_a(),
        sim: Some(digest_sim_board_a()),
        registry: registry_digest(),
        input_digest,
        tests: vec![test],
        types: vec![digest_supply_v1()],
        roles: &["main"],
    })
}

/// The read of one window sample at the instant `at`: a single-valued reading of `main`,
/// `measured`.
fn sample(
    test: &Digest,
    line: u32,
    test_number: u32,
    reading: &str,
    at: u64,
    value: hbs_schema::Value,
) -> EventBody {
    read_one(
        Some(at_line(test, line, &body(test_number))),
        "main",
        reading,
        ReadCause::Window,
        at,
        value,
        Origin::Measured,
    )
}

/// The test of `pass.hbt` as it runs on the twin: twelve lines from the `test` line at
/// `first`, test number `k`. Body lines from `first + 4`. Ends with the `leave` at 1.1 s.
fn power_on_passes(test: &Digest, first: u32, k: u32, title: &str) -> Vec<EventBody> {
    let on = first + 4;
    let expect_line = first + 6;
    let always_line = first + 7;
    let mut lines = vec![
        enter(at_line(test, first, &body(k)), title, 0),
        set_12_2(at_line(test, first + 3, &setup(k)), 0),
        setpoint(at_line(test, on, &body(k)), "main", 0, v(12, 0), a(2, 0)),
        done(at_line(test, on, &body(k)), "main", "on", Vec::new(), 0),
    ];
    // Samples at 0, P, 2P: no current yet; the rule draws from 300 ms.
    for at in [0, P, 2 * P] {
        lines.push(sample(test, expect_line, k, "current", at, a(0, 0)));
        lines.push(sample(test, always_line, k, "voltage", at, v(12, 0)));
    }
    lines.push(sample(test, expect_line, k, "current", 3 * P, a(25, 2)));
    lines.push(verdict(Judged {
        step: at_line(test, expect_line, &body(k)),
        mode: Mode::Expect,
        window: Some(span(0, SECOND)),
        evidence: Some(interval(3 * P, 3 * P)),
        value: Some(a(25, 2)),
        origin: Some(Origin::Measured),
        samples: 4,
        gap: Some(P),
        verdict: Verdict::Pass,
    }));
    for at in [3 * P, 4 * P, 5 * P, 6 * P, 7 * P, 8 * P, 9 * P, 10 * P] {
        lines.push(sample(test, always_line, k, "voltage", at, v(12, 0)));
    }
    lines.push(always_holds(test, always_line, k));
    lines.extend([
        wait(at_line(test, first + 8, &body(k)), SECOND, SECOND + P, 0),
        read_one(
            Some(at_line(test, first + 9, &body(k))),
            "main",
            "output",
            ReadCause::Line,
            SECOND + P,
            word("on"),
            Origin::SetpointReadback,
        ),
        checked(
            at_line(test, first + 9, &body(k)),
            SECOND + P,
            word("on"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        done(
            at_line(test, first + 11, &teardown(k)),
            "main",
            "off",
            Vec::new(),
            SECOND + P,
        ),
        leave(at_line(test, first, &body(k)), Flow::RanToEnd, SECOND + P),
    ]);
    lines
}

/// `always main.voltage in 11 V .. 13 V` over the window `[0, 1 s]`: eleven samples of 12 V,
/// passed at the window end.
fn always_holds(test: &Digest, line: u32, k: u32) -> EventBody {
    verdict(Judged {
        step: at_line(test, line, &body(k)),
        mode: Mode::Always,
        window: Some(span(0, SECOND)),
        evidence: Some(interval(0, SECOND)),
        value: Some(v(12, 0)),
        origin: Some(Origin::Measured),
        samples: 11,
        gap: Some(P),
        verdict: Verdict::Pass,
    })
}

/// `pass` (exit 0): the test passes; the end state is confirmed.
pub fn events_pass() -> Vec<Event> {
    let test = digest_pass();
    let mut lines = vec![
        header_board_a(test.clone(), run_input_digest_pass()),
        safe_plan("main"),
    ];
    lines.extend(power_on_passes(
        &test,
        3,
        1,
        "Power on draws nominal current",
    ));
    lines.extend(safed("main", SECOND + P));
    lines.push(EventBody::Tail);
    numbered(lines)
}

/// `fail_current` (exit 1): the `expect` never holds; the body stops after the window; the
/// last `expect` is not evaluated; teardown runs.
pub fn events_fail_current() -> Vec<Event> {
    let test = digest_fail_current();
    let mut lines = vec![
        header_board_a(test.clone(), run_input_digest_fail_current()),
        safe_plan("main"),
        enter(
            at_line(&test, 3, &body(1)),
            "Power on draws high current",
            0,
        ),
        set_12_2(at_line(&test, 6, &setup(1)), 0),
        setpoint(at_line(&test, 7, &body(1)), "main", 0, v(12, 0), a(2, 0)),
        done(at_line(&test, 7, &body(1)), "main", "on", Vec::new(), 0),
    ];
    for at in [0, P, 2 * P] {
        lines.push(sample(&test, 9, 1, "current", at, a(0, 0)));
        lines.push(sample(&test, 10, 1, "voltage", at, v(12, 0)));
    }
    for at in [3 * P, 4 * P, 5 * P, 6 * P, 7 * P, 8 * P, 9 * P] {
        lines.push(sample(&test, 9, 1, "current", at, a(25, 2)));
        lines.push(sample(&test, 10, 1, "voltage", at, v(12, 0)));
    }
    lines.extend([
        sample(&test, 9, 1, "current", 10 * P, a(25, 2)),
        verdict(Judged {
            step: at_line(&test, 9, &body(1)),
            mode: Mode::Expect,
            window: Some(span(0, SECOND)),
            evidence: Some(interval(0, SECOND)),
            value: Some(a(25, 2)),
            origin: Some(Origin::Measured),
            samples: 11,
            gap: Some(P),
            verdict: Verdict::Fail,
        }),
        sample(&test, 10, 1, "voltage", 10 * P, v(12, 0)),
        always_holds(&test, 10, 1),
        not_evaluated(
            at_line(&test, 12, &body(1)),
            Mode::Expect,
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
        ),
        done(
            at_line(&test, 14, &teardown(1)),
            "main",
            "off",
            Vec::new(),
            SECOND,
        ),
        leave(at_line(&test, 3, &body(1)), Flow::StoppedOnFail, SECOND),
    ]);
    lines.extend(safed("main", SECOND));
    lines.push(EventBody::Tail);
    numbered(lines)
}

/// `fail_teardown` (exit 1): test 1 fails at its first sample and runs its teardown; test 2
/// is the test of `pass` and passes, its times continuing from 0.
pub fn events_fail_teardown() -> Vec<Event> {
    let test = digest_fail_teardown();
    let mut lines = vec![
        header_board_a(test.clone(), run_input_digest_fail_teardown()),
        safe_plan("main"),
        enter(
            at_line(&test, 3, &body(1)),
            "Current is in range from the first sample",
            0,
        ),
        set_12_2(at_line(&test, 5, &setup(1)), 0),
        setpoint(at_line(&test, 6, &body(1)), "main", 0, v(12, 0), a(2, 0)),
        done(at_line(&test, 6, &body(1)), "main", "on", Vec::new(), 0),
        sample(&test, 8, 1, "current", 0, a(0, 0)),
        verdict(Judged {
            step: at_line(&test, 8, &body(1)),
            mode: Mode::Always,
            window: Some(span(0, SECOND)),
            evidence: Some(interval(0, 0)),
            value: Some(a(0, 0)),
            origin: Some(Origin::Measured),
            samples: 1,
            gap: Some(0),
            verdict: Verdict::Fail,
        }),
        done(
            at_line(&test, 10, &teardown(1)),
            "main",
            "off",
            Vec::new(),
            0,
        ),
        leave(at_line(&test, 3, &body(1)), Flow::StoppedOnFail, 0),
    ];
    lines.extend(power_on_passes(
        &test,
        12,
        2,
        "Power on draws nominal current after a failed test",
    ));
    lines.extend(safed("main", SECOND + P));
    lines.push(EventBody::Tail);
    numbered(lines)
}

/// `limit_static` (exit 2): preflight refuses the plan; no test is entered.
pub fn events_limit_static() -> Vec<Event> {
    let test = digest_limit_static();
    numbered(vec![
        header_board_a(test.clone(), run_input_digest_limit_static()),
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: vec![RefusedDiagnostic {
                input: test,
                position: Position {
                    line: 5,
                    column: 22,
                },
                range: ByteRange { start: 95, end: 98 },
                severity: Severity::Error,
                layer: Layer::Binding,
                kind: "limit-exceeded".to_owned(),
                exceeded: Some(
                    limit_note(
                        "rail.vbat.max",
                        "voltage",
                        volts(16, 0),
                        volts(20, 0),
                        "arg:voltage",
                    )
                    .into(),
                ),
                about: None,
            }],
            preflight: Vec::new(),
        }),
        EventBody::Tail,
    ])
}

/// `foreign_setpoint` (exit 2): the read-back setting is outside both limits, so `on` is
/// refused and never sent; the teardown proves the output stayed off.
pub fn events_foreign_setpoint() -> Vec<Event> {
    let test = digest_foreign_setpoint();
    let mut lines = vec![
        header(HeaderParts {
            dut_name: "board_a_foreign",
            dut: digest_dut_board_a_foreign(),
            sim: Some(digest_sim_board_a_foreign()),
            registry: registry_digest(),
            input_digest: run_input_digest_foreign_setpoint(),
            tests: vec![test.clone()],
            types: vec![digest_supply_v1()],
            roles: &["main"],
        }),
        safe_plan("main"),
        enter(
            at_line(&test, 3, &body(1)),
            "Output stays off when the setpoint is foreign",
            0,
        ),
        setpoint(at_line(&test, 4, &body(1)), "main", 0, v(30, 0), a(5, 0)),
        action(Action {
            step: at_line(&test, 4, &body(1)),
            role: "main",
            verb: "on",
            args: Vec::new(),
            t: None,
            outcome: ActionOutcome::Refused(RefusalError::LimitRefused(vec![
                LimitRefusal::AboveMax(
                    limit_note(
                        "rail.vbat.max",
                        "voltage",
                        volts(16, 0),
                        volts(30, 0),
                        "main.setpoint.voltage",
                    )
                    .into(),
                ),
                LimitRefusal::AboveMax(
                    limit_note(
                        "rail.vbat.max_current",
                        "current",
                        hbs_schema::fixtures::amps(3, 0),
                        hbs_schema::fixtures::amps(5, 0),
                        "main.setpoint.limit",
                    )
                    .into(),
                ),
            ])),
            below_min: Vec::new(),
            detail: None,
        }),
        read_one(
            Some(at_line(&test, 6, &teardown(1))),
            "main",
            "output",
            ReadCause::Line,
            0,
            word("off"),
            Origin::SetpointReadback,
        ),
        checked(
            at_line(&test, 6, &teardown(1)),
            0,
            word("off"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        done(
            at_line(&test, 7, &teardown(1)),
            "main",
            "off",
            Vec::new(),
            0,
        ),
        leave(at_line(&test, 3, &body(1)), Flow::StoppedOnError, 0),
    ];
    lines.extend(safed("main", 0));
    lines.push(EventBody::Tail);
    numbered(lines)
}

/// `nothing` (exit 3): the file holds no test; nothing is launched.
pub fn events_nothing() -> Vec<Event> {
    numbered(vec![
        header_board_a(digest_nothing(), run_input_digest_nothing()),
        EventBody::Tail,
    ])
}

/// `no_verdict` (exit 0, 판정 없음): the test runs to its end without a judging line. 5 V is
/// below the rail minimum on the argument and on the read-back.
pub fn events_no_verdict() -> Vec<Event> {
    let test = digest_no_verdict();
    let below = |from: &str| limit_note("rail.vbat.min", "voltage", volts(6, 0), volts(5, 0), from);
    let mut lines = vec![
        header_board_a(test.clone(), run_input_digest_no_verdict()),
        safe_plan("main"),
        enter(
            at_line(&test, 3, &body(1)),
            "Output switches without a check",
            0,
        ),
        action(Action {
            step: at_line(&test, 5, &setup(1)),
            role: "main",
            verb: "set",
            args: vec![("voltage", v(5, 0)), ("limit", a(2, 0))],
            t: Some(instant(0)),
            outcome: ActionOutcome::Issued(LineOutcome::Done),
            below_min: vec![below("arg:voltage")],
            detail: None,
        }),
        setpoint(at_line(&test, 6, &body(1)), "main", 0, v(5, 0), a(2, 0)),
        action(Action {
            step: at_line(&test, 6, &body(1)),
            role: "main",
            verb: "on",
            args: Vec::new(),
            t: Some(instant(0)),
            outcome: ActionOutcome::Issued(LineOutcome::Done),
            below_min: vec![below("main.setpoint.voltage")],
            detail: None,
        }),
        wait(at_line(&test, 7, &body(1)), 0, P, 0),
        done(
            at_line(&test, 9, &teardown(1)),
            "main",
            "off",
            Vec::new(),
            P,
        ),
        leave(at_line(&test, 3, &body(1)), Flow::RanToEnd, P),
    ];
    lines.extend(safed("main", P));
    lines.push(EventBody::Tail);
    numbered(lines)
}

/// Line `line` (from 1, after the version line) of `peer_faults_results.lines`: the JSON text
/// of the `result` member of a reply that was not understood, as received. The text is data,
/// not a Rust literal: field names live in `hbs_wire` only (design 11, rule 5).
fn raw_result(line: usize) -> &'static str {
    match TEXT_RAW_RESULTS.lines().nth(line) {
        Some(text) => text,
        None => panic!("hbs_record::fixtures: peer_faults_results.lines has no line {line}"),
    }
}

/// One `main.set voltage=12V limit=2A` in the body of test `k` at line `line`, answered at 0
/// with `outcome` and `detail`.
fn set_answered(
    test: &Digest,
    line: u32,
    k: u32,
    outcome: LineOutcome,
    answer: Option<hbs_schema::Detail>,
) -> EventBody {
    action(Action {
        step: at_line(test, line, &body(k)),
        role: "main",
        verb: "set",
        args: vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        t: Some(instant(0)),
        outcome: ActionOutcome::Issued(outcome),
        below_min: Vec::new(),
        detail: answer,
    })
}

/// One `main.off` in the body of test `k`, answered at 0 with `unknown` and `detail`.
fn off_unknown(test: &Digest, line: u32, k: u32, answer: Option<hbs_schema::Detail>) -> EventBody {
    action(Action {
        step: at_line(test, line, &body(k)),
        role: "main",
        verb: "off",
        args: Vec::new(),
        t: Some(instant(0)),
        outcome: ActionOutcome::Issued(LineOutcome::Unknown),
        below_min: Vec::new(),
        detail: answer,
    })
}

/// The `expect main.output == on` of test `k` whose reply was not understood: the read is
/// `unknown` with the raw `result` text, and the line's verdict is `error`.
fn output_not_understood(test: &Digest, line: u32, k: u32, raw: &str) -> [EventBody; 2] {
    [
        read(Read {
            step: Some(at_line(test, line, &body(k))),
            role: "main",
            reading: "output",
            cause: ReadCause::Line,
            t: Some(instant(0)),
            outcome: LineOutcome::Unknown,
            values: Vec::new(),
            detail: detail("not_understood", Some(raw)),
        }),
        not_evaluated(at_line(test, line, &body(k)), Mode::Expect, Verdict::Error),
    ]
}

/// `peer_faults` (exit 2, replay peer): ten short tests, one fault of bundle A each, and the
/// end state `failed` (the adapter does not command the safe state; the confirm read still
/// shows `on`). Virtual time never moves.
pub fn events_peer_faults() -> Vec<Event> {
    let test = digest_peer_faults();
    let title = |line: u32, k: u32, text: &str| enter(at_line(&test, line, &body(k)), text, 0);
    let left = |line: u32, k: u32, flow: Flow| leave(at_line(&test, line, &body(k)), flow, 0);
    let mut lines = vec![
        header_board_a(test.clone(), run_input_digest_peer_faults()),
        safe_plan("main"),
        // Test 1: on, and left on.
        title(3, 1, "Output is switched on and left on"),
        set_12_2(at_line(&test, 5, &setup(1)), 0),
        setpoint(at_line(&test, 6, &body(1)), "main", 0, v(12, 0), a(2, 0)),
        done(at_line(&test, 6, &body(1)), "main", "on", Vec::new(), 0),
        left(3, 1, Flow::RanToEnd),
        // Test 2: the device answers with a refusal.
        title(8, 2, "Device rejects a setting"),
        set_answered(
            &test,
            9,
            2,
            LineOutcome::DeviceRejected,
            detail("rejected", None),
        ),
        left(8, 2, Flow::StoppedOnError),
        // Test 3: the device answers that it failed.
        title(11, 3, "Device fails a setting"),
        set_answered(&test, 12, 3, LineOutcome::Failed, detail("failed", None)),
        left(11, 3, Flow::StoppedOnError),
        // Test 4: error `not_sent`.
        title(14, 4, "Request is not sent"),
        set_answered(
            &test,
            15,
            4,
            LineOutcome::NotSent,
            detail("not_sent", Some("port closed")),
        ),
        left(14, 4, Flow::StoppedOnError),
        // Test 5: error `rejected` (the adapter refused before the device was touched).
        title(17, 5, "Adapter rejects a request"),
        set_answered(
            &test,
            18,
            5,
            LineOutcome::AdapterRejected,
            detail("rejected", Some("channel 1 is locked")),
        ),
        left(17, 5, Flow::StoppedOnError),
        // Test 6: error `outcome_unknown`.
        title(20, 6, "Outcome of switching off is not known"),
        off_unknown(
            &test,
            21,
            6,
            detail("outcome_unknown", Some("no answer from the device")),
        ),
        left(20, 6, Flow::StoppedOnError),
        // Test 7: error `io`.
        title(23, 7, "Connection fails while switching off"),
        off_unknown(&test, 24, 7, detail("io", Some("read failed"))),
        left(23, 7, Flow::StoppedOnError),
        // Test 8: an origin spelling this version does not know.
        title(26, 8, "Reading has an origin this version does not know"),
    ];
    lines.extend(output_not_understood(&test, 27, 8, raw_result(1)));
    lines.extend([
        left(26, 8, Flow::StoppedOnError),
        // Test 9: a value outside the reading's type.
        title(29, 9, "Reading has a value outside its type"),
    ]);
    lines.extend(output_not_understood(&test, 30, 9, raw_result(2)));
    lines.extend([
        left(29, 9, Flow::StoppedOnError),
        // Test 10: the value's earlier time bound is not known; the check passes.
        title(32, 10, "Reading has no earlier time bound"),
        read(Read {
            step: Some(at_line(&test, 33, &body(10))),
            role: "main",
            reading: "output",
            cause: ReadCause::Line,
            t: Some(instant(0)),
            outcome: LineOutcome::Done,
            values: vec![crate::ReadValue {
                t: hbs_schema::TimeInterval {
                    earliest: None,
                    latest: hbs_schema::Nanos(0),
                },
                ..value_at("output", word("on"), Origin::SetpointReadback, 0)
            }],
            detail: None,
        }),
        checked(
            at_line(&test, 33, &body(10)),
            0,
            word("on"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        left(32, 10, Flow::RanToEnd),
        // End of the run: the adapter does not command the safe state, and the output is
        // still on.
        safe(
            "main",
            Some(instant(0)),
            LineOutcome::Done,
            Some(Some(false)),
            None,
        ),
        read_one(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            0,
            word("on"),
            Origin::SetpointReadback,
        ),
        end_state("main", EndState::Failed),
        EventBody::Tail,
    ]);
    numbered(lines)
}

/// `sim_lost` (exit 2, replay peer): `pass.hbt`; the peer reads the request of the first
/// window sample and ends instead of answering.
pub fn events_sim_lost() -> Vec<Event> {
    let test = digest_pass();
    numbered(vec![
        header_board_a(test.clone(), run_input_digest_sim_lost()),
        safe_plan("main"),
        enter(
            at_line(&test, 3, &body(1)),
            "Power on draws nominal current",
            0,
        ),
        set_12_2(at_line(&test, 6, &setup(1)), 0),
        setpoint(at_line(&test, 7, &body(1)), "main", 0, v(12, 0), a(2, 0)),
        done(at_line(&test, 7, &body(1)), "main", "on", Vec::new(), 0),
        read(Read {
            step: Some(at_line(&test, 9, &body(1))),
            role: "main",
            reading: "current",
            cause: ReadCause::Window,
            t: Some(instant(0)),
            outcome: LineOutcome::Unknown,
            values: Vec::new(),
            detail: detail("reply_lost", None),
        }),
        EventBody::Fault(FaultEvent {
            kind: FaultKind::PortLost,
            detail: detail("stdout_closed", None),
            at: Some(hbs_schema::Nanos(0)),
            clock: Some(hbs_schema::ClockName::Virtual),
        }),
        leave(at_line(&test, 3, &body(1)), Flow::PortLost, 0),
        end_state("main", EndState::Unknown),
        EventBody::Tail,
    ])
}

/// The record of `pass` cut before its tail: the host stopped writing after the last end
/// state. It folds to an incomplete result (exit 4).
pub fn events_truncated() -> Vec<Event> {
    let mut events = events_pass();
    events.pop();
    events
}
