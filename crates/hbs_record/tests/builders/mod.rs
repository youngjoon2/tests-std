//! The builders of `hbs_record::fixtures` (S2-C plan W-3): each gives the struct with its
//! arguments in their members and every optional member `None`. The expected values are
//! struct literals: a contract that adds a member, or makes one optional, changes it here and
//! in the builder.
//!
//! Arguments of one type have values that differ from each other, so a builder that puts an
//! argument into another member fails.

use hbs_record::fixtures::{
    action_event, dut_ref, end_state_event, end_state_result, enter, event, fault_event, header,
    input_ref, leave, line_result, read_event, read_value, refused, refused_diagnostic, role_ref,
    run_result, safe_channel_line, safe_event, safe_plan_event, safe_plan_line, test_result, tool,
    unbound_note, verdict_event, wait_event,
};
use hbs_record::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, EndStateResult, Enter, Event,
    EventBody, FaultEvent, FaultKind, Flow, Header, InputKind, InputRef, Leave, LineLimitNote,
    LineOutcome, LineResult, LineValue, Mode, ReadCause, ReadEvent, ReadValue, RefusalStage,
    Refused, RefusedDiagnostic, RoleRef, RunResult, RunSelection, SafeChannelLine, SafeEvent,
    SafePlanEvent, SafePlanLine, ScopeKind, TestResult, Tool, UnboundNote, VerdictEvent, WaitEvent,
};
use hbs_schema::fixtures::{digest, limit_note, name, step, type_id, volts};
use hbs_schema::{
    ClockName, Layer, Nanos, Origin, ScopeSeg, Severity, Source, StepRef, TimeInterval, TimeSpan,
    Value, Verdict,
};
use hbs_text::{ByteRange, Position};

fn at(line: u32) -> StepRef {
    step(&digest('a'), line, &[ScopeSeg::File, ScopeSeg::Test(1)])
}

fn span(start: u64, end: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(start),
        end: Nanos(end),
    }
}

#[test]
fn a_header_and_its_parts_hold_their_arguments_and_no_model_and_no_driver() {
    let the_tool = || tool("hbs".to_owned(), "0.1.0".to_owned());
    assert_eq!(
        the_tool(),
        Tool {
            name: "hbs".to_owned(),
            version: "0.1.0".to_owned(),
        }
    );
    let the_dut = || dut_ref(name("board_a"), digest('d'));
    assert_eq!(
        the_dut(),
        DutRef {
            name: name("board_a"),
            input: digest('d'),
        }
    );
    let test = || input_ref(InputKind::Test, "tests/pass.hbt".to_owned(), digest('e'));
    assert_eq!(
        test(),
        InputRef {
            kind: InputKind::Test,
            path: "tests/pass.hbt".to_owned(),
            input: digest('e'),
        }
    );
    let main = || role_ref(name("main"), type_id("supply", 1), Source::Bench);
    assert_eq!(
        main(),
        RoleRef {
            verification: Vec::new(),

            role: name("main"),
            type_id: type_id("supply", 1),
            source: Source::Bench,
            driver: None,
        }
    );
    let built = header(
        1,
        2,
        the_tool(),
        "run".to_owned(),
        "started".to_owned(),
        Source::Simulated,
        ClockName::Virtual,
        vec!["test".to_owned()],
        the_dut(),
        digest('b'),
        digest('c'),
        vec![test()],
        vec![main()],
        vec!["flag".to_owned()],
    );
    assert_eq!(
        built,
        Header {
            arming: None,
            bench: None,
            started_by: None,

            record: 1,
            protocol: 2,
            tool: the_tool(),
            run: "run".to_owned(),
            started_utc: "started".to_owned(),
            target: Source::Simulated,
            clock: ClockName::Virtual,
            checked: vec!["test".to_owned()],
            dut: the_dut(),
            sim_model: None,
            registry: digest('b'),
            input_digest: digest('c'),
            inputs: vec![test()],
            path_kinds: Vec::new(),
            roles: vec![main()],
            flags: vec!["flag".to_owned()],
            packs: Vec::new(),
            units: Vec::new(),
            selection: RunSelection::default(),
            images: Vec::new(),
            suite: None,
            secrets: None,
        }
    );
}

#[test]
fn a_refusal_and_a_fault_hold_no_limit_no_detail_and_no_time() {
    let diagnostic = || {
        refused_diagnostic(
            digest('e'),
            Position { line: 2, column: 3 },
            ByteRange { start: 4, end: 5 },
            Severity::Unresolved,
            Layer::Binding,
            "unresolved".to_owned(),
        )
    };
    assert_eq!(
        diagnostic(),
        RefusedDiagnostic {
            input: digest('e'),
            position: Position { line: 2, column: 3 },
            range: ByteRange { start: 4, end: 5 },
            severity: Severity::Unresolved,
            layer: Layer::Binding,
            kind: "unresolved".to_owned(),
            exceeded: None,
            about: None,
        }
    );
    assert_eq!(
        refused(RefusalStage::Preflight, vec![diagnostic()]),
        Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: vec![diagnostic()],
            preflight: Vec::new(),
        }
    );
    assert_eq!(
        fault_event(FaultKind::PortLost),
        FaultEvent {
            kind: FaultKind::PortLost,
            detail: None,
            at: None,
            clock: None,
        }
    );
}

#[test]
fn the_lines_of_a_test_hold_their_arguments_and_nothing_optional() {
    let line = || safe_plan_line("1".to_owned(), name("off"), 2, 3);
    assert_eq!(
        line(),
        SafePlanLine {
            channel: "1".to_owned(),
            target: name("off"),
            delay_ms: 2,
            grace_ms: 3,
            session_id: None,
        }
    );
    assert_eq!(
        safe_plan_event(name("main"), 4, vec![line()], LineOutcome::Done),
        SafePlanEvent {
            role: name("main"),
            revision: 4,
            plan: vec![line()],
            outcome: LineOutcome::Done,
            detail: None,
            nothing: None,
        }
    );
    assert_eq!(
        enter(
            at(2),
            ScopeKind::Test,
            "Power".to_owned(),
            Nanos(5),
            ClockName::Virtual
        ),
        Enter {
            step: at(2),
            scope: ScopeKind::Test,
            title: Some("Power".to_owned()),
            at: Nanos(5),
            clock: ClockName::Virtual,
            iter: None,
        }
    );
    assert_eq!(
        leave(
            at(2),
            ScopeKind::Test,
            Flow::StoppedOnFail,
            Nanos(6),
            ClockName::Virtual
        ),
        Leave {
            step: at(2),
            scope: ScopeKind::Test,
            flow: Flow::StoppedOnFail,
            at: Nanos(6),
            clock: ClockName::Virtual,
            reason: None,
        }
    );
    assert_eq!(
        unbound_note(name("current"), "arg:limit".to_owned()),
        UnboundNote {
            limit_kind: name("current"),
            from: "arg:limit".to_owned(),
        }
    );
    let args = || vec![(name("voltage"), Value::Quantity(volts(12, 0)))];
    let below = || {
        vec![limit_note(
            "rail.vbat.min",
            "voltage",
            volts(6, 0),
            volts(5, 0),
            "arg:voltage",
        )]
    };
    assert_eq!(
        action_event(
            at(3),
            name("main"),
            name("set"),
            args(),
            ActionOutcome::Issued(LineOutcome::Done),
            below(),
        ),
        ActionEvent {
            step: at(3),
            role: name("main"),
            verb: name("set"),
            args: args()
                .into_iter()
                .map(|(name, value)| (name, LineValue::Known(value)))
                .collect(),
            t: None,
            clock: None,
            outcome: ActionOutcome::Issued(LineOutcome::Done),
            below_min: below().into_iter().map(LineLimitNote::from).collect(),
            detail: None,
            engine_release: false,
        }
    );
    let interval = || TimeInterval {
        earliest: Some(Nanos(7)),
        latest: Nanos(8),
    };
    let value = || {
        read_value(
            name("voltage"),
            Value::Quantity(volts(12, 0)),
            Origin::Measured,
            interval(),
            ClockName::Virtual,
        )
    };
    assert_eq!(
        value(),
        ReadValue {
            field: name("voltage"),
            value: LineValue::Known(Value::Quantity(volts(12, 0))),
            origin: Origin::Measured,
            t: interval(),
            clock: ClockName::Virtual,
        }
    );
    assert_eq!(
        read_event(
            name("main"),
            name("voltage"),
            ReadCause::Window,
            LineOutcome::Done,
            vec![value()],
        ),
        ReadEvent {
            step: None,
            role: name("main"),
            reading: name("voltage"),
            cause: ReadCause::Window,
            t: None,
            clock: None,
            outcome: ActionOutcome::Issued(LineOutcome::Done),
            values: vec![value()],
            detail: None,
            args: Vec::new(),
            handle: None,
            basis: None,
        }
    );
    assert_eq!(
        wait_event(at(4), span(9, 10), ClockName::Virtual, 11),
        WaitEvent {
            step: at(4),
            t: span(9, 10),
            clock: ClockName::Virtual,
            late: Some(11),
            until_met: false,
        }
    );
    assert_eq!(
        verdict_event(at(5), Mode::Always, 12, Verdict::Fail),
        VerdictEvent {
            unrun: None,
            step: at(5),
            mode: Mode::Always,
            ordinal: None,
            window: None,
            evidence: None,
            clock: None,
            value: None,
            origin: None,
            computed_from: None,
            samples: 12,
            gap: None,
            read_late: None,
            verdict: Verdict::Fail,
            hold: None,
            through: None,
            notes: Vec::new(),
            basis: None,
        }
    );
}

#[test]
fn the_lines_of_the_end_hold_their_arguments_and_nothing_optional() {
    let channel = || safe_channel_line("2".to_owned());
    assert_eq!(
        channel(),
        SafeChannelLine {
            reason: None,

            channel: "2".to_owned(),
            commanded: None,
        }
    );
    assert_eq!(
        safe_event(name("main"), LineOutcome::Failed, vec![channel()]),
        SafeEvent {
            role: name("main"),
            t: None,
            clock: None,
            outcome: LineOutcome::Failed,
            channels: vec![channel()],
            detail: None,
            sessions: Vec::new(),
        }
    );
    assert_eq!(
        end_state_event(name("main"), "2".to_owned(), EndState::Commanded),
        EndStateEvent {
            reason: None,

            role: name("main"),
            channel: "2".to_owned(),
            state: EndState::Commanded,
        }
    );
    assert_eq!(
        event(13, Source::Bench, EventBody::Tail),
        Event {
            n: 13,
            source: Source::Bench,
            body: EventBody::Tail,
            redacted: None,
        }
    );
}

#[test]
fn the_results_of_a_fold_hold_their_arguments() {
    let line = || line_result(at(6), Verdict::Pass);
    assert_eq!(
        line(),
        LineResult {
            evidence: None,
            notes: Vec::new(),
            blocked_by: None,
            step: at(6),
            verdict: Verdict::Pass,
        }
    );
    let test = || {
        test_result(
            at(2),
            "Power".to_owned(),
            Verdict::Fail,
            14,
            true,
            false,
            vec![line()],
        )
    };
    assert_eq!(
        test(),
        TestResult {
            step: at(2),
            title: "Power".to_owned(),
            verdict: Verdict::Fail,
            checks: 14,
            setup_failed: true,
            cleanup_failed: false,
            lines: vec![line()],
            scopes: Vec::new(),
            engine_released: false,
            file_setup_failed: false,
            stopped: None,
            cut_by: None,
            operator_cut: None,
            slot_overruns: Vec::new(),
            suite_setup_failed: false,
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        }
    );
    let end = || end_state_result(name("main"), "1".to_owned(), EndState::Confirmed);
    assert_eq!(
        end(),
        EndStateResult {
            role: name("main"),
            channel: "1".to_owned(),
            state: EndState::Confirmed,
        }
    );
    assert_eq!(
        run_result(
            false,
            true,
            vec![FaultKind::PortLost],
            Source::Simulated,
            vec![test()],
            vec![end()],
        ),
        RunResult {
            rehearsal: false,
            control_lost: false,
            arm_refusal: None,
            complete: false,
            refused: true,
            faults: vec![FaultKind::PortLost],
            source: Source::Simulated,
            tests: vec![test()],
            end_states: vec![end()],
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
        }
    );
}
