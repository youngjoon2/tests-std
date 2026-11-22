//! Every contract-53 addition must be rejected explicitly until S3-N4w supplies its codec.

use hbs_record::*;
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Detail, Nanos, Source, StepRef, UnitTable};
use hbs_wire::{
    WireError,
    record::{decode_line, encode_line},
};

fn header() -> Header {
    match fixtures::events_pass().remove(0).body {
        EventBody::Header(header) => header,
        other => panic!("expected hand-built header, got {other:?}"),
    }
}

fn blocked(body: EventBody) {
    let event = Event {
        n: 1,
        source: Source::Simulated,
        body,
    };
    assert_eq!(
        encode_line(&event, &UnitTable::product()),
        Err(WireError::NotInThisStage)
    );
}

#[test]
fn every_new_record_kind_has_an_explicit_codec_boundary() {
    let at = Nanos(5);
    let clock = ClockName::Engine;
    let detail = Detail {
        kind: "write_failed".to_owned(),
        text: Some("denied".to_owned()),
    };
    for body in [
        EventBody::Arm(ArmEvent {
            state: ArmState::Armed,
            reason: None,
            at,
            clock,
        }),
        EventBody::Pause(PauseEvent {
            action: PauseAction::Paused,
            at,
            clock,
            until: Some(Nanos(15)),
        }),
        EventBody::Ladder(LadderEvent {
            connection: "c1".to_owned(),
            step: LadderStep::WaitT1,
            at,
            clock,
            deadline: Some(Nanos(15)),
            detail: None,
        }),
        EventBody::Connection(ConnectionEvent {
            connection: "c1".to_owned(),
            action: ConnectionAction::Lost,
            at,
            clock,
            detail: Some(detail.clone()),
        }),
        EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            at,
            clock,
        }),
        EventBody::JournalFailure(JournalFailureEvent {
            device: "d1".to_owned(),
            detail: detail.clone(),
            at,
            clock,
        }),
        EventBody::NodeError(NodeErrorEvent {
            step: StepRef {
                input: fixtures::run_input_digest_pass(),
                line: 2,
                path: Vec::new(),
            },
            phase: NodePhase::Wait,
            cause: detail,
            value: None,
        }),
    ] {
        blocked(body);
    }
    for line in [
        r#"{"k":"arm","n":1,"state":"armed","at":5,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"pause","n":1,"action":"paused","at":5,"until":15,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"ladder","n":1,"connection":"c1","step":"wait_t1","at":5,"deadline":15,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"connection","n":1,"connection":"c1","action":"lost","at":5,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"control_lost","n":1,"reason":"eof","at":5,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"journal_failure","n":1,"device":"d1","detail":{"kind":"write_failed","text":"denied"},"at":5,"clock":"engine","source":"simulated"}"#,
        r#"{"k":"node_error","n":1,"step":{"in":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","line":2,"path":[]},"phase":"wait","cause":{"kind":"unbound"},"source":"simulated"}"#,
    ] {
        assert_eq!(
            decode_line(line, &UnitTable::product()),
            Err(WireError::NotInThisStage),
            "{line}"
        );
    }
}

#[test]
fn new_header_members_cannot_be_ignored_or_written_as_old_headers() {
    let mut armed = header();
    armed.arming = Some(Box::new(ArmingHeader {
        rehearsal: true,
        permit: None,
        fingerprint: fixtures::run_input_digest_pass(),
        jobs: Vec::new(),
    }));
    blocked(EventBody::Header(armed));
    let mut bench = header();
    bench.bench = Some(Box::new(BenchHeader {
        devices: Vec::new(),
    }));
    blocked(EventBody::Header(bench));
    let mut verified = header();
    verified.roles[0].verification.push(CapabilityVerification {
        capability: Capability::Base,
        level: VerificationLevel::Declared,
    });
    blocked(EventBody::Header(verified));
    for flag in [RunFlag::Debug, RunFlag::ManualIntervention] {
        let mut flagged = header();
        flagged.flags.push(flag.as_str().to_owned());
        blocked(EventBody::Header(flagged));
    }
    let original = fixtures::TEXT_RUN_PASS.lines().next().unwrap();
    for member in [r#""arming":{}"#, r#""bench":{}"#] {
        let line = original.replacen('{', &format!("{{{member},"), 1);
        assert_eq!(
            decode_line(&line, &UnitTable::product()),
            Err(WireError::NotInThisStage)
        );
    }
    let line = original.replacen("\"roles\":[{", "\"roles\":[{\"verification\":[] ,", 1);
    assert_ne!(line, original);
    assert_eq!(
        decode_line(&line, &UnitTable::product()),
        Err(WireError::NotInThisStage)
    );
    for flag in ["debug", "manual_intervention"] {
        let line = original.replacen("\"flags\":[]", &format!("\"flags\":[\"{flag}\"]"), 1);
        assert_ne!(line, original);
        assert_eq!(
            decode_line(&line, &UnitTable::product()),
            Err(WireError::NotInThisStage)
        );
    }
}

#[test]
fn new_members_and_reason_spellings_have_no_silent_old_codec_path() {
    let reason = Detail {
        kind: "unsupported".to_owned(),
        text: None,
    };
    blocked(EventBody::Safe(SafeEvent {
        role: name("supply"),
        t: None,
        clock: None,
        outcome: LineOutcome::Done,
        channels: vec![SafeChannelLine {
            channel: "out".to_owned(),
            commanded: Some(false),
            reason: Some(reason.clone()),
        }],
        detail: None,
    }));
    blocked(EventBody::EndState(EndStateEvent {
        role: name("supply"),
        channel: "out".to_owned(),
        state: EndState::Unknown,
        reason: Some(reason),
    }));
    blocked(EventBody::Stream(StreamEvent {
        stream: StreamRef::parse("s1").unwrap(),
        seq: 1,
        at: Nanos(1),
        clock: ClockName::Engine,
        items: Vec::new(),
        through: None,
        unknown_fields: vec![UnknownMember {
            path: "extra".to_owned(),
            raw: "[1, 2]".to_owned(),
        }],
    }));
    blocked(EventBody::Refused(Refused {
        stage: RefusalStage::StaticCheck,
        diagnostics: Vec::new(),
        preflight: Vec::new(),
    }));
    blocked(EventBody::Fault(FaultEvent {
        kind: FaultKind::JournalWriteFailed,
        detail: None,
        at: None,
        clock: None,
    }));
    for kind in ["received_message_lost", "empty_subscription"] {
        blocked(EventBody::Fault(FaultEvent {
            kind: FaultKind::OpenFailed,
            detail: Some(Detail {
                kind: kind.to_owned(),
                text: None,
            }),
            at: None,
            clock: None,
        }));
    }
    for line in [
        r#"{"k":"safe","n":1,"role":"supply","outcome":"done","channels":[{"channel":"out","commanded":false,"reason":{"kind":"unsupported"}}],"source":"simulated"}"#,
        r#"{"k":"end_state","n":1,"role":"supply","channel":"out","state":"unknown","reason":{"kind":"unsupported"},"source":"simulated"}"#,
        r#"{"k":"event","n":1,"stream":"s1","seq":1,"at":1,"clock":"engine","items":[],"unknown_fields":[{"path":"extra","raw":"[1, 2]"}],"source":"simulated"}"#,
        r#"{"k":"refused","n":1,"stage":"static_check","diagnostics":[],"source":"simulated"}"#,
        r#"{"k":"fault","n":1,"kind":"journal_write_failed","source":"simulated"}"#,
        r#"{"k":"fault","n":1,"kind":"open_failed","detail":{"kind":"received_message_lost"},"source":"simulated"}"#,
        r#"{"k":"fault","n":1,"kind":"open_failed","detail":{"kind":"empty_subscription"},"source":"simulated"}"#,
    ] {
        assert_eq!(
            decode_line(line, &UnitTable::product()),
            Err(WireError::NotInThisStage),
            "{line}"
        );
    }
}
