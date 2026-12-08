//! One builder per plain struct of this crate that a stage-2 contract widens (S2-C plan W-3).
//!
//! A builder takes the members of the stage-1 shape that are not optional, in the order the
//! struct declares them, and gives the value with every other member "nothing declared": an
//! optional member is `None`. A test that builds a value with its builder, and sets an
//! optional member with struct update syntax (`FaultEvent { detail, ..fault_event(..) }`), is
//! not touched when a later contract adds a member or makes one optional: that contract
//! changes the builder, and nowhere else. A builder checks nothing and computes nothing: a
//! value it gives may be a line no writer writes (a clock without a time, for example).
//!
//! Contract 29c (row d3) added members to these structs. Each builder gives them "nothing
//! declared" (an empty list, `None`, `false`), and a member 29c made optional (`Enter::title`,
//! `WaitEvent::late`) is still an argument that the builder wraps in `Some`.
//!
//! Contract 29c (S2-C3, unit 29c) added the header's selection and image hashes ("nothing
//! declared": an empty selection, no image) and made the values of a line
//! [`LineValue`](crate::LineValue)s and its limit entries
//! [`LineLimitNote`](crate::LineLimitNote)s. A builder still takes the `Value` or `LimitNote`
//! it took and gives the value a writer holds
//! ([`LineValue::Known`](crate::LineValue::Known)).

use hbs_schema::{
    ClockName, Digest, Layer, LimitNote, Name, Nanos, Origin, Severity, Source, StepRef,
    TimeInterval, TimeSpan, TypeId, Value, Verdict,
};
use hbs_text::{ByteRange, Position};

use crate::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, EndStateResult, Enter, Event,
    EventBody, FaultEvent, FaultKind, Flow, Header, InputKind, InputRef, Leave, LineOutcome,
    LineResult, Mode, ReadCause, ReadEvent, ReadValue, RefusalStage, Refused, RefusedDiagnostic,
    RoleRef, RunResult, RunSelection, SafeChannelLine, SafeEvent, SafePlanEvent, SafePlanLine,
    ScopeKind, TestResult, Tool, UnboundNote, VerdictEvent, WaitEvent,
};

/// A header without a simulation model.
#[expect(
    clippy::too_many_arguments,
    reason = "the builder takes every member a header of stage 1 must have, one argument each, so that a member added later is written here and not at every call"
)]
pub fn header(
    record: u32,
    protocol: u32,
    tool: Tool,
    run: String,
    started_utc: String,
    target: Source,
    clock: ClockName,
    checked: Vec<String>,
    dut: DutRef,
    registry: Digest,
    input_digest: Digest,
    inputs: Vec<InputRef>,
    roles: Vec<RoleRef>,
    flags: Vec<String>,
) -> Header {
    Header {
        arming: None,
        bench: None,
        started_by: None,

        record,
        protocol,
        tool,
        run,
        started_utc,
        target,
        clock,
        checked,
        dut,
        sim_model: None,
        registry,
        input_digest,
        inputs,
        path_kinds: Vec::new(),
        roles,
        flags,
        packs: Vec::new(),
        units: Vec::new(),
        selection: RunSelection::default(),
        images: Vec::new(),
        suite: None,
        secrets: None,
    }
}

/// The tool of a header.
pub fn tool(name: String, version: String) -> Tool {
    Tool { name, version }
}

/// The DUT profile of a header.
pub fn dut_ref(name: Name, input: Digest) -> DutRef {
    DutRef { name, input }
}

/// One input of a header.
pub fn input_ref(kind: InputKind, path: String, input: Digest) -> InputRef {
    InputRef { kind, path, input }
}

/// One role of a header, without a driver.
pub fn role_ref(role: Name, type_id: TypeId, source: Source) -> RoleRef {
    RoleRef {
        verification: Vec::new(),

        role,
        type_id,
        source,
        driver: None,
    }
}

/// A `refused` line.
pub fn refused(stage: RefusalStage, diagnostics: Vec<RefusedDiagnostic>) -> Refused {
    Refused {
        session: None,
        stage,
        diagnostics,
        preflight: Vec::new(),
    }
}

/// One refusing diagnostic that names no limit.
pub fn refused_diagnostic(
    input: Digest,
    position: Position,
    range: ByteRange,
    severity: Severity,
    layer: Layer,
    kind: String,
) -> RefusedDiagnostic {
    RefusedDiagnostic {
        input,
        position,
        range,
        severity,
        layer,
        kind,
        exceeded: None,
        about: None,
    }
}

/// A `fault` line without a detail and without a time.
pub fn fault_event(kind: FaultKind) -> FaultEvent {
    FaultEvent {
        kind,
        detail: None,
        at: None,
        clock: None,
    }
}

/// One line of a safe plan.
pub fn safe_plan_line(channel: String, target: Name, delay_ms: u64, grace_ms: u64) -> SafePlanLine {
    SafePlanLine {
        channel,
        target,
        delay_ms,
        grace_ms,
        session_id: None,
    }
}

/// A `safe_plan` line without a detail.
pub fn safe_plan_event(
    role: Name,
    revision: u64,
    plan: Vec<SafePlanLine>,
    outcome: LineOutcome,
) -> SafePlanEvent {
    SafePlanEvent {
        role,
        revision,
        plan,
        outcome,
        detail: None,
        nothing: None,
    }
}

/// An `enter` line with a title and without a round.
pub fn enter(step: StepRef, scope: ScopeKind, title: String, at: Nanos, clock: ClockName) -> Enter {
    Enter {
        step,
        scope,
        title: Some(title),
        at,
        clock,
        iter: None,
    }
}

/// A `leave` line without a skip reason.
pub fn leave(step: StepRef, scope: ScopeKind, flow: Flow, at: Nanos, clock: ClockName) -> Leave {
    Leave {
        step,
        scope,
        flow,
        at,
        clock,
        reason: None,
    }
}

/// A limit kind a role has no binding for.
pub fn unbound_note(limit_kind: Name, from: String) -> UnboundNote {
    UnboundNote { limit_kind, from }
}

/// An `action` line without a time and without a detail, not a release by the engine.
pub fn action_event(
    step: StepRef,
    role: Name,
    verb: Name,
    args: Vec<(Name, Value)>,
    outcome: ActionOutcome,
    below_min: Vec<LimitNote>,
) -> ActionEvent {
    ActionEvent {
        step,
        role,
        verb,
        args: args
            .into_iter()
            .map(|(name, value)| (name, value.into()))
            .collect(),
        t: None,
        clock: None,
        outcome,
        below_min: below_min.into_iter().map(Into::into).collect(),
        detail: None,
        engine_release: false,
    }
}

/// One value of a `read` line.
pub fn read_value(
    field: Name,
    value: Value,
    origin: Origin,
    t: TimeInterval,
    clock: ClockName,
) -> ReadValue {
    ReadValue {
        field,
        value: value.into(),
        origin,
        t,
        clock,
    }
}

/// A `read` line without a step, a time, a detail and reading arguments.
pub fn read_event(
    role: Name,
    reading: Name,
    cause: ReadCause,
    outcome: LineOutcome,
    values: Vec<ReadValue>,
) -> ReadEvent {
    ReadEvent {
        step: None,
        role,
        reading,
        cause,
        t: None,
        clock: None,
        outcome: ActionOutcome::Issued(outcome),
        values,
        detail: None,
        args: Vec::new(),
        handle: None,
        basis: None,
    }
}

/// A `wait` line of a `wait D`: with its lateness, not a met `wait until`.
pub fn wait_event(step: StepRef, t: TimeSpan, clock: ClockName, late: u64) -> WaitEvent {
    WaitEvent {
        step,
        t,
        clock,
        late: Some(late),
        until_met: false,
    }
}

/// A `verdict` line without a window, an evidence, a clock, a value, an origin, a gap, a hold,
/// a watermark and notes.
pub fn verdict_event(step: StepRef, mode: Mode, samples: u32, verdict: Verdict) -> VerdictEvent {
    VerdictEvent {
        unrun: None,
        step,
        mode,
        ordinal: None,
        window: None,
        evidence: None,
        clock: None,
        value: None,
        origin: None,
        computed_from: None,
        samples,
        gap: None,
        read_late: None,
        verdict,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    }
}

/// One channel of a `safe` line, without what the adapter reported.
pub fn safe_channel_line(channel: String) -> SafeChannelLine {
    SafeChannelLine {
        reason: None,

        channel,
        commanded: None,
    }
}

/// A `safe` line without a time and without a detail.
pub fn safe_event(role: Name, outcome: LineOutcome, channels: Vec<SafeChannelLine>) -> SafeEvent {
    SafeEvent {
        role,
        t: None,
        clock: None,
        outcome,
        channels,
        detail: None,
        sessions: Vec::new(),
    }
}

/// An `end_state` line.
pub fn end_state_event(role: Name, channel: String, state: EndState) -> EndStateEvent {
    EndStateEvent {
        reason: None,

        role,
        channel,
        state,
    }
}

/// One record line.
pub fn event(n: u64, source: Source, body: EventBody) -> Event {
    Event {
        n,
        source,
        body,
        redacted: None,
    }
}

/// The verdict of one judging line.
pub fn line_result(step: StepRef, verdict: Verdict) -> LineResult {
    LineResult {
        evidence: None,
        notes: Vec::new(),
        step,
        verdict,
        blocked_by: None,
    }
}

/// The fold of one test without scopes, not released by the engine, not stopped by its file's
/// setup.
pub fn test_result(
    step: StepRef,
    title: String,
    verdict: Verdict,
    checks: u32,
    setup_failed: bool,
    cleanup_failed: bool,
    lines: Vec<LineResult>,
) -> TestResult {
    TestResult {
        step,
        title,
        verdict,
        checks,
        setup_failed,
        cleanup_failed,
        lines,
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
}

/// The end state of one channel.
pub fn end_state_result(role: Name, channel: String, state: EndState) -> EndStateResult {
    EndStateResult {
        role,
        channel,
        state,
    }
}

/// The fold of one record without file scopes and without attachments.
pub fn run_result(
    complete: bool,
    refused: bool,
    faults: Vec<FaultKind>,
    source: Source,
    tests: Vec<TestResult>,
    end_states: Vec<EndStateResult>,
) -> RunResult {
    RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete,
        refused,
        faults,
        source,
        tests,
        end_states,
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
}
