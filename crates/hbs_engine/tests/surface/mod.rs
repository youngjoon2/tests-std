//! The small total functions of the boundary: the one place a target becomes a source and a
//! clock name, the text form of a call serial, the spellings of the unknown causes, and the plain
//! boundary types (their public fields and listed traits).

use hbs_engine::{
    CallCause, CallKind, CallParts, CallReply, CallSerial, ExchangeOutcome, Input, Observed,
    OpenedRole, Outstanding, RunConfig, RunEnd, RunTarget, SafeChannelResult, UnknownCause,
};
use hbs_record::fixtures::{
    events_fail_current, events_fail_teardown, events_foreign_setpoint, events_limit_static,
    events_no_verdict, events_nothing, events_pass, events_peer_faults, events_sim_lost,
    line_variants,
};
use hbs_record::{ActionOutcome, EventBody, LineOutcome};
use hbs_schema::fixtures::{digest, name, step, volts};
use hbs_schema::{
    ClockName, Detail, EffectClass, Nanos, Origin, ScopeSeg, Source, TimeInterval, TimeSpan, Value,
};

const UNKNOWN_CAUSES: [(UnknownCause, &str); 5] = [
    (UnknownCause::Deadline, "deadline"),
    (UnknownCause::ReplyLost, "reply_lost"),
    (UnknownCause::AdapterSaidUnknown, "outcome_unknown"),
    (UnknownCause::Io, "io"),
    (UnknownCause::NotUnderstood, "not_understood"),
];

#[test]
fn a_simulated_run_is_labelled_simulated_on_the_virtual_clock() {
    assert_eq!(RunTarget::Simulated.source(), Source::Simulated);
    assert_eq!(RunTarget::Simulated.clock(), ClockName::Virtual);
}

#[test]
fn a_call_serial_is_written_c_and_its_number() {
    assert_eq!(CallSerial(1).as_text(), "c1");
    assert_eq!(CallSerial(12).as_text(), "c12");
    assert_eq!(CallSerial(u64::MAX).as_text(), "c18446744073709551615");
    assert!(CallSerial(1) < CallSerial(2));
}

#[test]
fn every_unknown_cause_has_its_own_spelling() {
    for (cause, spelling) in UNKNOWN_CAUSES {
        assert_eq!(cause.as_str(), spelling, "{cause:?}");
    }
    for (index, (_, spelling)) in UNKNOWN_CAUSES.iter().enumerate() {
        let again = UNKNOWN_CAUSES[index + 1..]
            .iter()
            .any(|(_, other)| other == spelling);
        assert!(!again, "{spelling} twice");
    }
}

/// The detail of every `unknown` line of the hand-written records (contract 19) names its cause
/// with one of these spellings, and each spelling occurs. A spelling the engine writes for a lost
/// port and the record core read differently would fail here before the engine is written.
#[test]
fn the_record_fixtures_name_unknown_causes_with_these_spellings() {
    let records = [
        events_pass(),
        events_fail_current(),
        events_fail_teardown(),
        events_limit_static(),
        events_foreign_setpoint(),
        events_nothing(),
        events_no_verdict(),
        events_peer_faults(),
        events_sim_lost(),
        line_variants(),
    ];
    let mut seen = Vec::new();
    for event in records.iter().flatten() {
        let (outcome, detail) = match &event.body {
            EventBody::Action(action) => match &action.outcome {
                ActionOutcome::Issued(outcome) => (*outcome, &action.detail),
                _ => continue,
            },
            EventBody::Read(read) => match &read.outcome {
                ActionOutcome::Issued(outcome) => (*outcome, &read.detail),
                _ => continue,
            },
            EventBody::Safe(safe) => (safe.outcome, &safe.detail),
            EventBody::SafePlan(safe_plan) => (safe_plan.outcome, &safe_plan.detail),
            _ => continue,
        };
        if outcome != LineOutcome::Unknown {
            continue;
        }
        let Some(detail) = detail else {
            panic!("line {} is unknown without a detail", event.n);
        };
        let cause = UNKNOWN_CAUSES
            .iter()
            .find(|(_, spelling)| *spelling == detail.kind);
        let Some((cause, _)) = cause else {
            panic!("line {} names the cause {:?}", event.n, detail.kind);
        };
        if !seen.contains(cause) {
            seen.push(*cause);
        }
    }
    for (cause, _) in UNKNOWN_CAUSES {
        assert!(seen.contains(&cause), "no record line has {cause:?}");
    }
}

/// The boundary types are plain data with public fields: a host and a scripted port build and
/// compare them.
#[test]
fn the_boundary_types_are_plain_data() {
    let main = name("main");
    let config = RunConfig {
        target: RunTarget::Simulated,
        session: hbs_engine::SessionShape::SIMULATOR,
        call_deadline_ms: 5000,
    };
    assert_eq!(config, config.clone());
    let parts = CallParts {
        serial: CallSerial(1),
        role: main.clone(),
        member: name("set"),
        kind: CallKind::Verb,
        args: vec![(name("voltage"), Value::Quantity(volts(12, 0)))],
        effect: EffectClass::Setpoint,
        cause: CallCause::Line,
        step: Some(step(&digest('a'), 6, &[ScopeSeg::File, ScopeSeg::Test(1)])),
    };
    assert_eq!(parts, parts.clone());
    let detail = Detail {
        kind: "rejected".to_owned(),
        text: None,
    };
    let instant = TimeSpan {
        start: Nanos(0),
        end: Nanos(0),
    };
    let inputs = [
        Input::Started {
            now: Nanos(0),
            opened: vec![OpenedRole {
                endpoint: "twin".into(),
                role: main.clone(),
                channels: vec!["1".to_owned()],
                ratings: Vec::new(),
                groups: Vec::new(),
            }],
        },
        Input::Reply {
            serial: CallSerial(1),
            reply: CallReply::Done {
                values: vec![Observed {
                    name: name("voltage"),
                    value: Value::Quantity(volts(12, 0)),
                    origin: Origin::SetpointReadback,
                    t: TimeInterval {
                        earliest: None,
                        latest: Nanos(0),
                    },
                    clock: ClockName::Virtual,
                }],
            },
            at: instant,
        },
        Input::SafePlanResult {
            role: main.clone(),
            revision: 1,
            outcome: ExchangeOutcome::AdapterRejected {
                detail: detail.clone(),
            },
        },
        Input::SafeResult {
            sessions: Vec::new(),
            role: main.clone(),
            outcome: ExchangeOutcome::Done,
            channels: vec![SafeChannelResult {
                channel: "1".to_owned(),
                commanded: None,
            }],
            at: instant,
        },
        Input::TimeReached { now: Nanos(1) },
        Input::PortLost {
            detail,
            now: Nanos(2),
            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
        },
    ];
    for input in &inputs {
        assert_eq!(input, &input.clone());
    }
    assert_ne!(RunEnd::Completed, RunEnd::PortLost);
}
