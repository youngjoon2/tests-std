//! Package P3-SES: the sessions of a simulated run on an injected clock (`hbs_engine.md`, "P3-C2"):
//! `bus.burst` of the hand type `rig.bus@1`, answered by the test.

use hbs_engine::{
    CallKind, CallReply, ExchangeOutcome, Input, Outstanding, RunEnd, SafetyInput, SessionControl,
    SessionOutcome,
};
use hbs_record::version7::{SafeSessionLine, SessionWord};
use hbs_record::{EventBody, ResourceOp, ResourceOutcome};
use hbs_schema::Nanos;
use hbs_schema::fixtures::{name, type_name};

use crate::harness::{Hooked, Ran, Twin, detail, drive, engine, point};
use crate::stage_two::{runnable, started_for};

const TWO: &str = "  start bus.burst id=1 period=5ms length=1s as first\n  \
                   start bus.burst id=2 period=5ms length=1s as second\n  wait 10 ms\n";

/// The run of a test whose body is `body`, every session's call answered `done`; `with` sets the
/// other answers.
fn ran(body: &str, with: impl FnOnce(Twin) -> Twin) -> Ran {
    let registry = hbs_catalog::fixtures::registry_rig_bus();
    let dut = hbs_bench::fixtures::dut_profile(
        name("rig"),
        Vec::new(),
        vec![hbs_bench::fixtures::role(
            name("bus"),
            type_name("rig.bus"),
            vec![name("cyclic")],
        )],
    );
    let text = format!("uses rig.bus bus\n\ntest T\n{body}");
    let plan = runnable(&[&text], &registry, &dut);
    let mut engine = engine(plan.clone(), &registry, &dut);
    let port = Twin::new(&registry, &dut, None);
    let started = started_for(&port, &plan, &registry, &dut, &mut |_| {});
    let port = port.on_call(|call, now| {
        let state = match call.kind {
            CallKind::SessionStart(_) => SessionWord::Running,
            CallKind::SessionStop(_) => SessionWord::Stopped,
            _ => return Hooked::Twin,
        };
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply: CallReply::Session {
                outcome: SessionOutcome::Done { values: Vec::new() },
                state,
            },
            at: point(now),
        })
    });
    drive(&mut engine, started, &mut with(port))
}

/// The session lines: what was done, to which session, how it ended, the state after it and the
/// cause.
fn lines(ran: &Ran) -> Vec<(ResourceOp, &str, ResourceOutcome, Option<SessionWord>, &str)> {
    ran.lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Resource(line) => {
                let part = line.session.as_ref()?;
                let cause = line.detail.as_ref().map_or("", |why| why.kind.as_str());
                let id = part.session_id.as_deref()?;
                Some((line.op, id, line.outcome, part.state, cause))
            }
            _ => None,
        })
        .collect()
}

fn sent(ran: &Ran) -> Vec<CallKind> {
    let calls = ran.calls.iter().map(|call| call.kind);
    calls.filter(|kind| kind.session().is_some()).collect()
}

const RUNNING: Option<SessionWord> = Some(SessionWord::Running);
const STARTS: [(ResourceOp, &str, ResourceOutcome, Option<SessionWord>, &str); 2] = [
    (ResourceOp::Start, "r1", ResourceOutcome::Done, RUNNING, ""),
    (ResourceOp::Start, "r2", ResourceOutcome::Done, RUNNING, ""),
];

/// The plan that stops the session is not stored: the start is not sent, its line says so, and the
/// run ends in its safety sequence. Catches a start sent whatever the store answered.
#[test]
fn a_start_whose_plan_is_not_stored_is_not_sent() {
    let mut stores = 0;
    let ran = ran(TWO, |port| {
        port.on_store(move |role, _| {
            stores += 1;
            (stores == 2).then(|| Input::SafePlanResult {
                role: role.clone(),
                revision: 2,
                outcome: ExchangeOutcome::AdapterRejected {
                    detail: detail("rejected", None),
                },
            })
        })
    });
    assert_eq!(sent(&ran), []);
    let not_sent = (
        ResourceOp::Start,
        "r1",
        ResourceOutcome::NotSent,
        None,
        "rejected",
    );
    assert_eq!(lines(&ran), [not_sent]);
    assert_eq!(ran.end, RunEnd::Interrupted);
}

/// What the test left running the engine stops, the newest first. Catches a session left running
/// and the oldest stopped first.
#[test]
fn the_engine_stops_what_a_test_leaves_newest_first() {
    let ran = ran(TWO, |port| port);
    let stopped = Some(SessionWord::Stopped);
    let stop = |id| (ResourceOp::Stop, id, ResourceOutcome::Done, stopped, "");
    let expected = [STARTS.as_slice(), &[stop("r2"), stop("r1")]].concat();
    assert_eq!(lines(&ran), expected);
    assert_eq!(ran.end, RunEnd::Completed);
}

/// A lost connection leaves every session unknown, said so and not stopped; "to a safe state" runs
/// the stored plan, and its answer says how the sessions ended, one it does not name being unknown.
/// Catches a session that vanishes from the record and one filled in as stopped.
#[test]
fn a_session_the_run_lost_is_unknown_and_a_safed_one_is_as_the_answer_says() {
    let lost = ran(TWO, |port| {
        port.on_wait(|_, now| {
            Some(Input::PortLost {
                detail: detail("exited", None),
                now,
                outstanding: Outstanding::None,
            })
        })
    });
    let unknown = Some(SessionWord::Unknown);
    let ended = |id| {
        let unseen = ResourceOutcome::Unknown;
        (ResourceOp::Ended, id, unseen, unknown, "port_lost")
    };
    let expected = [STARTS.as_slice(), &[ended("r1"), ended("r2")]].concat();
    assert_eq!(lines(&lost), expected);

    let safed = ran(TWO, |port| {
        port.on_wait(|_, now: Nanos| {
            let control = SessionControl::Safety;
            let input = SafetyInput::Control { now, control };
            Some(Input::Safety(Box::new(input)))
        })
        .on_safe(|role, now| {
            Some(Input::SafeResult {
                role: role.clone(),
                outcome: ExchangeOutcome::Done,
                channels: Vec::new(),
                sessions: vec![said("r2", Some(true), SessionWord::Stopped)],
                at: point(now),
            })
        })
    });
    assert_eq!(lines(&safed), STARTS);
    let sessions = safed.lines.iter().find_map(|line| match line {
        EventBody::Safe(safe) => Some(safe.sessions.clone()),
        _ => None,
    });
    let expected = [
        said("r2", Some(true), SessionWord::Stopped),
        said("r1", None, SessionWord::Unknown),
    ];
    assert_eq!(sessions.as_deref(), Some(expected.as_slice()));
}

fn said(id: &str, commanded: Option<bool>, state: SessionWord) -> SafeSessionLine {
    SafeSessionLine {
        session_id: id.to_owned(),
        commanded,
        state,
        reason: None,
    }
}
