//! Contract 53 hand values, independent of their hand byte files. No parsing or folding.

use hbs_catalog::fixtures::{digest_std_pack, digest_std_supply};
use hbs_schema::fixtures::{digest, name, step, type_id, type_name};
use hbs_schema::{ClockName, Detail, Digest, Nanos, ScopeSeg, Source, TimeSpan, Value};

use crate::{
    ArmEvent, ArmState, ArmingHeader, BenchHeader, Capability, CapabilityVerification,
    ConnectionAction, ConnectionEvent, ControlLoss, ControlLostEvent, DeviceIdentity, EndState,
    EndStateEvent, Event, EventBody, ExitCode, FaultEvent, FaultKind, Header, IdentityLabel,
    IdentityReport, JobCheck, JournalFailureEvent, LadderEvent, LadderStep, LineOutcome,
    LineThrough, LineValue, NodeErrorEvent, NodePhase, PackItem, PackRef, PauseAction, PauseEvent,
    RefusalStage, Refused, RunResult, SafeChannelLine, SafeEvent, StreamEvent, StreamRef,
    UnknownMember,
};

use super::{
    arming_checks, dut_ref, events_demo_fan_limit, events_limit_static, header, role_ref, tool,
};

pub const TEXT_VARIANTS_C: &str = include_str!("../../../../fixtures/s3/runs/variants.lines");
pub const TEXT_RUN_S3_LIMIT_STATIC: &str =
    include_str!("../../../../fixtures/s3/runs/s3_limit_static.run.jsonl");
pub const TEXT_RUN_S3_DEMO_FAN_LIMIT: &str =
    include_str!("../../../../fixtures/s3/runs/s3_demo_fan_limit.run.jsonl");

fn detail(kind: &str, text: Option<&str>) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    }
}

fn example_header(target: Source, clock: ClockName) -> Header {
    header(
        1,
        1,
        tool("hbs".to_owned(), "*".to_owned()),
        "*".to_owned(),
        "*".to_owned(),
        target,
        clock,
        vec!["test".to_owned(), "plan".to_owned(), "engine".to_owned()],
        dut_ref(name("example"), digest('b')),
        digest('c'),
        digest('d'),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
}

fn identity(
    device: &str,
    state: IdentityLabel,
    expected: bool,
    reported: IdentityReport,
) -> DeviceIdentity {
    DeviceIdentity {
        device: device.to_owned(),
        state,
        expected: if expected {
            vec![(name("serial"), "EXAMPLE0001".to_owned())]
        } else {
            Vec::new()
        },
        reported,
        layer: None,
    }
}

fn fields(items: &[(&str, &str)]) -> IdentityReport {
    IdentityReport::Fields(
        items
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    )
}

fn bench_header() -> Header {
    let mut value = example_header(Source::Bench, ClockName::Engine);
    let mut role = role_ref(name("main"), type_id("supply", 1), Source::Bench);
    role.driver = Some("example.supply".to_owned());
    role.verification = vec![
        CapabilityVerification {
            capability: Capability::Base,
            level: crate::VerificationLevel::Declared,
        },
        CapabilityVerification {
            capability: Capability::Group(name("protection")),
            level: crate::VerificationLevel::SelfSimulated,
        },
        CapabilityVerification {
            capability: Capability::SafetyEof,
            level: crate::VerificationLevel::Declared,
        },
    ];
    value.roles = vec![role];
    value.flags = vec![
        "debug".to_owned(),
        "manual_intervention".to_owned(),
        "example_flag".to_owned(),
    ];
    value.arming = Some(Box::new(ArmingHeader {
        rehearsal: false,
        permit: Some("EXAMPLE0001".to_owned()),
        fingerprint: digest('a'),
        jobs: vec![
            JobCheck {
                connection: "example_ok".to_owned(),
                in_job: Ok(true),
                kill_on_close: Ok(true),
                breakaway: Ok(false),
            },
            JobCheck {
                connection: "example_false".to_owned(),
                in_job: Ok(false),
                kill_on_close: Ok(false),
                breakaway: Ok(true),
            },
            JobCheck {
                connection: "example_error".to_owned(),
                in_job: Err("example membership failure".to_owned()),
                kill_on_close: Err("example policy failure".to_owned()),
                breakaway: Err("example permission failure".to_owned()),
            },
        ],
    }));
    value.bench = Some(Box::new(BenchHeader {
        devices: vec![
            identity(
                "example_matched",
                IdentityLabel::Matched,
                true,
                fields(&[("serial", "EXAMPLE0001")]),
            ),
            identity(
                "example_undeclared",
                IdentityLabel::NotDeclared,
                false,
                IdentityReport::NoQuery,
            ),
            identity(
                "example_absent",
                IdentityLabel::Mismatched,
                true,
                IdentityReport::Absent,
            ),
            identity(
                "example_unreadable",
                IdentityLabel::Mismatched,
                true,
                IdentityReport::Unreadable {
                    raw: "{\"serial\":7}".to_owned(),
                },
            ),
            identity(
                "example_mismatch",
                IdentityLabel::Mismatched,
                true,
                fields(&[("serial", "EXAMPLE0002")]),
            ),
            identity(
                "example_missing",
                IdentityLabel::Mismatched,
                true,
                fields(&[("model", "EXAMPLE")]),
            ),
            identity(
                "example_duplicate",
                IdentityLabel::Mismatched,
                true,
                fields(&[("serial", "EXAMPLE0001"), ("serial", "")]),
            ),
            identity(
                "example_no_query",
                IdentityLabel::Unverifiable,
                true,
                IdentityReport::NoQuery,
            ),
        ],
    }));
    value
}

fn rehearsal_header() -> Header {
    let mut value = example_header(Source::Simulated, ClockName::Engine);
    value.arming = Some(Box::new(ArmingHeader {
        rehearsal: true,
        permit: None,
        fingerprint: digest('a'),
        jobs: Vec::new(),
    }));
    value
}

fn arm(state: ArmState, reason: Option<Detail>, at: u64) -> EventBody {
    EventBody::Arm(ArmEvent {
        state,
        reason,
        at: Nanos(at),
        clock: ClockName::Engine,
    })
}

fn pause(action: PauseAction, at: u64, until: Option<u64>) -> EventBody {
    EventBody::Pause(PauseEvent {
        action,
        at: Nanos(at),
        clock: ClockName::Engine,
        until: until.map(Nanos),
    })
}

fn ladder(step: LadderStep, at: u64, deadline: Option<u64>, detail: Option<Detail>) -> EventBody {
    EventBody::Ladder(LadderEvent {
        connection: "example_connection".to_owned(),
        step,
        at: Nanos(at),
        clock: ClockName::Engine,
        deadline: deadline.map(Nanos),
        detail,
    })
}

fn connection(action: ConnectionAction, at: u64, detail: Option<Detail>) -> EventBody {
    EventBody::Connection(ConnectionEvent {
        connection: "example_connection".to_owned(),
        action,
        at: Nanos(at),
        clock: ClockName::Engine,
        detail,
    })
}

fn control(reason: ControlLoss, at: u64) -> EventBody {
    EventBody::ControlLost(ControlLostEvent {
        engine_release: None,
        reason,
        step: None,
        at: Nanos(at),
        clock: ClockName::Engine,
    })
}

fn unrun(line: u32, path: &[ScopeSeg], input: char) -> EventBody {
    EventBody::Verdict(crate::VerdictEvent {
        unrun: Some(crate::UnrunPlan {
            planned_step: step(&digest(input), line, path),
            blocked_by: step(
                &digest('a'),
                5,
                &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup],
            ),
        }),
        ..super::verdict_event(
            step(&digest('a'), 3, &[ScopeSeg::File, ScopeSeg::Test(1)]),
            crate::Mode::Expect,
            0,
            hbs_schema::Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::EarlierError),
        )
    })
}

fn node(phase: NodePhase, cause: Detail, value: Option<Value>) -> EventBody {
    EventBody::NodeError(NodeErrorEvent {
        step: step(&digest('a'), 7, &[ScopeSeg::File, ScopeSeg::Test(1)]),
        phase,
        cause,
        value: value.map(LineValue::Known),
    })
}

fn fault(kind: FaultKind, reason: Detail, at: u64) -> EventBody {
    EventBody::Fault(FaultEvent {
        kind,
        detail: Some(reason),
        at: Some(Nanos(at)),
        clock: Some(ClockName::Engine),
    })
}

fn static_limit_refusal() -> Refused {
    for event in events_limit_static() {
        if let EventBody::Refused(mut value) = event.body {
            value.stage = RefusalStage::StaticCheck;
            return value;
        }
    }
    panic!("hand limit fixture has no refusal")
}

/// Forty-two independent variants; the bench header is a shape, never an executed run.
pub fn line_variants_c() -> Vec<Event> {
    let bodies = vec![
        EventBody::Header(bench_header()),
        EventBody::Header(rehearsal_header()),
        EventBody::Header(example_header(Source::Simulated, ClockName::Virtual)),
        arm(ArmState::Armed, None, 1),
        arming_checks().body,
        arm(
            ArmState::Refused,
            Some(detail("arm_authority_missing", None)),
            2,
        ),
        arm(
            ArmState::Disarmed,
            Some(detail("fingerprint_changed", None)),
            3,
        ),
        arm(
            ArmState::Disarmed,
            Some(detail("safety_requested", None)),
            4,
        ),
        arm(ArmState::Disarmed, Some(detail("connection_lost", None)), 5),
        arm(
            ArmState::Disarmed,
            Some(detail("adapter_restarted", None)),
            6,
        ),
        arm(ArmState::Disarmed, Some(detail("idle_expired", None)), 7),
        arm(ArmState::Disarmed, Some(detail("pause_expired", None)), 8),
        arm(ArmState::Disarmed, Some(detail("suspended", None)), 9),
        arm(ArmState::Kept, None, 10),
        pause(PauseAction::Paused, 10, Some(100)),
        pause(PauseAction::Resumed, 11, None),
        pause(PauseAction::Kept, 12, Some(200)),
        ladder(LadderStep::Cancel, 100, None, None),
        ladder(LadderStep::WaitT1, 100, Some(1100), None),
        ladder(LadderStep::EndAdapter, 1100, None, None),
        ladder(LadderStep::RestartSafeOnly, 1200, None, None),
        ladder(LadderStep::Safe, 1300, None, None),
        ladder(LadderStep::WaitT2, 1300, Some(6300), None),
        ladder(
            LadderStep::Unknown,
            6300,
            None,
            Some(detail(
                "example_unconfirmed",
                Some("example safety response missing"),
            )),
        ),
        connection(ConnectionAction::Unresponsive, 1, None),
        connection(
            ConnectionAction::Lost,
            2,
            Some(detail("io", Some("example pipe closed"))),
        ),
        connection(ConnectionAction::Restarted, 3, None),
        connection(
            ConnectionAction::RestartFailed,
            4,
            Some(detail("io", Some("example launch refused"))),
        ),
        control(ControlLoss::Eof, 1),
        control(ControlLoss::HeartbeatExpired, 2),
        control(ControlLoss::OutputFailed, 3),
        EventBody::JournalFailure(JournalFailureEvent {
            device: "example_device".to_owned(),
            detail: detail("io", Some("example journal write refused")),
            at: Nanos(1),
            clock: ClockName::Engine,
        }),
        node(
            NodePhase::Wait,
            detail("value_unavailable", Some("example unresolved expression")),
            None,
        ),
        node(
            NodePhase::Repeat,
            detail("invalid_count", None),
            Some(Value::Int(-1)),
        ),
        node(
            NodePhase::ForEach,
            detail("not_a_list", None),
            Some(Value::Text("EXAMPLE".to_owned())),
        ),
        EventBody::Safe(SafeEvent {
            role: name("main"),
            t: Some(TimeSpan {
                start: Nanos(0),
                end: Nanos(1),
            }),
            clock: Some(ClockName::Engine),
            outcome: LineOutcome::Done,
            channels: [
                ("1", "unsupported", None),
                ("2", "rejected", Some("example rejected argument")),
                ("3", "device_rejected", Some("example device refusal")),
                ("4", "io", Some("example transfer failure")),
                ("5", "world_error", Some("example world failure")),
            ]
            .into_iter()
            .map(|(channel, kind, text)| SafeChannelLine {
                channel: channel.to_owned(),
                commanded: Some(false),
                reason: Some(detail(kind, text)),
            })
            .collect(),
            detail: None,
            sessions: Vec::new(),
        }),
        EventBody::EndState(EndStateEvent {
            role: name("main"),
            channel: "1".to_owned(),
            state: EndState::Unknown,
            reason: Some(detail(
                "unsupported",
                Some("example unavailable state read"),
            )),
        }),
        EventBody::Stream(StreamEvent {
            stream: StreamRef(1),
            seq: 1,
            at: Nanos(10),
            clock: ClockName::Engine,
            items: Vec::new(),
            through: Some(LineThrough::Raw {
                ns: Nanos(9),
                clock: "adapter".to_owned(),
            }),
            unknown_fields: vec![
                UnknownMember {
                    path: "example_future".to_owned(),
                    raw: "{\"z\": 1, \"a\":2}".to_owned(),
                },
                UnknownMember {
                    path: "example_future".to_owned(),
                    raw: "[ 3, 4 ]".to_owned(),
                },
            ],
        }),
        EventBody::Refused(static_limit_refusal()),
        fault(
            FaultKind::JournalWriteFailed,
            detail("io", Some("example journal write refused")),
            1,
        ),
        fault(
            FaultKind::PortLost,
            detail("received_message_lost", Some("example invalid reply")),
            2,
        ),
        fault(FaultKind::PortLost, detail("empty_subscription", None), 3),
        EventBody::NodeError(NodeErrorEvent {
            step: step(
                &digest('a'),
                9,
                &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown],
            ),
            phase: NodePhase::Teardown,
            cause: detail("teardown_expired", None),
            value: None,
        }),
        EventBody::ControlLost(ControlLostEvent {
            engine_release: None,
            reason: ControlLoss::Eof,
            step: Some(step(&digest('a'), 7, &[ScopeSeg::File, ScopeSeg::Test(1)])),
            at: Nanos(4),
            clock: ClockName::Engine,
        }),
        EventBody::ControlLost(ControlLostEvent {
            engine_release: None,
            reason: ControlLoss::HeartbeatExpired,
            step: Some(step(
                &digest('a'),
                4,
                &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup],
            )),
            at: Nanos(5),
            clock: ClockName::Engine,
        }),
        EventBody::ControlLost(ControlLostEvent {
            engine_release: None,
            reason: ControlLoss::OutputFailed,
            step: Some(step(
                &digest('a'),
                9,
                &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown],
            )),
            at: Nanos(6),
            clock: ClockName::Engine,
        }),
        EventBody::ControlLost(ControlLostEvent {
            engine_release: None,
            reason: ControlLoss::Eof,
            step: Some(step(&digest('a'), 2, &[ScopeSeg::File, ScopeSeg::Setup])),
            at: Nanos(7),
            clock: ClockName::Engine,
        }),
        unrun(
            22,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
            'a',
        ),
        unrun(
            8,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(15)],
            'b',
        ),
        unrun(
            8,
            &[
                ScopeSeg::File,
                ScopeSeg::Test(1),
                ScopeSeg::Step(1),
                ScopeSeg::Call(15),
            ],
            'b',
        ),
        EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            step: Some(step(&digest('a'), 3, &[ScopeSeg::File, ScopeSeg::Test(1)])),
            engine_release: Some(crate::ReleaseScope::Test),
            at: Nanos(8),
            clock: ClockName::Engine,
        }),
        EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            step: Some(step(&digest('a'), 2, &[ScopeSeg::File, ScopeSeg::Setup])),
            engine_release: Some(crate::ReleaseScope::File),
            at: Nanos(9),
            clock: ClockName::Engine,
        }),
    ];
    bodies
        .into_iter()
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source: if n == 0 {
                Source::Bench
            } else {
                Source::Simulated
            },
            body,
            redacted: None,
        })
        .collect()
}

fn exact_digest(text: &str) -> Digest {
    match Digest::new(text) {
        Some(value) => value,
        None => panic!("bad hand digest: {text}"),
    }
}

/// The same hand refusal as stage 2, now explicitly labelled as a static check.
pub fn events_s3_limit_static() -> Vec<Event> {
    let mut events = events_limit_static();
    for event in &mut events {
        match &mut event.body {
            EventBody::Header(value) => {
                value.registry = exact_digest(
                    "sha256:3ae433b51efabb30cb6c602f2eeead83ba81ba83721e5ab1fba316b59e0d5779",
                );
                value.input_digest = exact_digest(
                    "sha256:93320466931d9b0a960d7a463670d19a9ed5478a2feda7c5605cae777cc4fcca",
                );
                for input in &mut value.inputs {
                    if input.kind == crate::InputKind::Type {
                        input.input = digest_std_supply();
                    }
                }
                value.packs = vec![PackItem::Pack(PackRef {
                    id: type_name("std"),
                    version: "0.3.0".to_owned(),
                    digest: digest_std_pack(),
                    state: "product".to_owned(),
                })];
            }
            EventBody::Refused(value) => value.stage = RefusalStage::StaticCheck,
            _ => {}
        }
    }
    events
}

pub fn events_s3_demo_fan_limit() -> Vec<Event> {
    let mut events = events_demo_fan_limit();
    for event in &mut events {
        if let EventBody::Refused(value) = &mut event.body {
            value.stage = RefusalStage::StaticCheck;
        }
    }
    events
}

pub fn result_s3_limit_static() -> RunResult {
    super::result_limit_static()
}
pub fn result_s3_demo_fan_limit() -> RunResult {
    super::result_demo_fan_limit()
}
pub fn exit_s3_limit_static() -> ExitCode {
    ExitCode::Errored
}
pub fn exit_s3_demo_fan_limit() -> ExitCode {
    ExitCode::Errored
}
