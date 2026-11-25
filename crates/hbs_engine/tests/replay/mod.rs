//! The engine's side of the two replay-peer scenarios (description document, section 13):
//! `peer_faults` and `sim_lost` run on a scripted port that gives the answers of their
//! transcripts, as the host has mapped them (an answer the host did not understand comes as
//! `Unknown(NotUnderstood)` with the raw text). The lines are the reference records without the
//! header and the tail: `peer_faults` of record version 1, `sim_lost` of version 3 with the lines
//! the lost port cut (FX-PORT, `fixtures/s7/ports/sim_lost`).

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{
    CallReply, ExchangeOutcome, Observed, Outstanding, RunEnd, SafeChannelResult, UnknownCause,
};
use hbs_plan::fixtures::{runnable_peer_faults, runnable_sim_lost};
use hbs_record::fixtures::{TEXT_RAW_RESULTS, events_peer_faults, events_sim_lost_cut};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval};

use crate::harness::{Scripted, Step, detail, drive, engine, observed, started};
use crate::lines::{a, assert_lines, v, word};
use crate::scenarios::engine_lines;

fn reply(member: &'static str, reply: CallReply) -> Step {
    Step::Reply {
        member,
        reply,
        end: None,
    }
}

fn done(member: &'static str, values: Vec<Observed>) -> Step {
    reply(member, CallReply::Done { values })
}

/// The answers to the setpoint read of a 12 V / 2 A twin at 0.
fn setpoint_12_2() -> Vec<Observed> {
    vec![
        observed("voltage", v(12, 0), Origin::SetpointReadback, Nanos(0)),
        observed("limit", a(2, 0), Origin::SetpointReadback, Nanos(0)),
    ]
}

/// The raw `result` members of the replies the host did not understand (tests 8 and 9).
fn raw_results() -> Vec<&'static str> {
    TEXT_RAW_RESULTS.lines().skip(1).collect()
}

#[test]
fn peer_faults_gives_the_reference_lines() {
    let raw = raw_results();
    assert_eq!(raw.len(), 2);
    let unknown = |cause, kind, text: &str| CallReply::Unknown {
        cause,
        detail: detail(kind, Some(text)),
    };
    let steps = vec![
        Step::Store(ExchangeOutcome::Done),
        done("set", Vec::new()),
        done("setpoint", setpoint_12_2()),
        done("on", Vec::new()),
        reply(
            "set",
            CallReply::DeviceRejected {
                detail: detail("rejected", None),
            },
        ),
        reply(
            "set",
            CallReply::Failed {
                detail: detail("failed", None),
            },
        ),
        reply(
            "set",
            CallReply::NotSent {
                detail: detail("not_sent", Some("port closed")),
            },
        ),
        reply(
            "set",
            CallReply::AdapterRejected {
                detail: detail("rejected", Some("channel 1 is locked")),
            },
        ),
        reply(
            "off",
            unknown(
                UnknownCause::AdapterSaidUnknown,
                "outcome_unknown",
                "no answer from the device",
            ),
        ),
        reply("off", unknown(UnknownCause::Io, "io", "read failed")),
        reply(
            "output",
            unknown(UnknownCause::NotUnderstood, "not_understood", raw[0]),
        ),
        reply(
            "output",
            unknown(UnknownCause::NotUnderstood, "not_understood", raw[1]),
        ),
        // The value has no earlier bound; the check judges on the engine's interval.
        done(
            "output",
            vec![Observed {
                name: name("output"),
                value: word("on"),
                origin: Origin::SetpointReadback,
                t: TimeInterval {
                    earliest: None,
                    latest: Nanos(0),
                },
                clock: ClockName::Virtual,
            }],
        ),
        Step::Safe {
            outcome: ExchangeOutcome::Done,
            channels: vec![SafeChannelResult {
                channel: "1".to_owned(),
                commanded: Some(false),
            }],
        },
        done(
            "output",
            vec![observed(
                "output",
                word("on"),
                Origin::SetpointReadback,
                Nanos(0),
            )],
        ),
    ];
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_peer_faults(), &registry, &dut);
    let mut port = Scripted::new(steps);
    let ran = drive(&mut engine, started(&["main"]), &mut port);
    assert!(port.used_up());
    assert_lines(
        &ran.lines,
        &engine_lines(events_peer_faults()),
        "peer_faults",
    );
    assert_eq!(ran.end, RunEnd::Completed);
}

#[test]
fn sim_lost_gives_the_reference_lines() {
    let steps = vec![
        Step::Store(ExchangeOutcome::Done),
        done("set", Vec::new()),
        done("setpoint", setpoint_12_2()),
        done("on", Vec::new()),
        // The first window sample was written; then the peer ended.
        Step::Lost {
            detail: detail("stdout_closed", None),
            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
        },
    ];
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_sim_lost(), &registry, &dut);
    let mut port = Scripted::new(steps);
    let ran = drive(&mut engine, started(&["main"]), &mut port);
    assert!(port.used_up());
    assert_lines(&ran.lines, &engine_lines(events_sim_lost_cut()), "sim_lost");
    assert_eq!(ran.end, RunEnd::PortLost);
    assert_eq!(ran.members(), ["set", "setpoint", "on", "current"]);
}
