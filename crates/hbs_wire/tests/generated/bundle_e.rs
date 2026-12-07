//! Generated bodies of bundle E and of the bodies it widened, written and read back (AGENTS.md 12,
//! package P3-N3W): every new member present or not, beside the others. The same deterministic
//! generator, a fixed seed, nothing stored between runs.

use super::{CASES, CLOCKS, Gen, ORIGINS, distinct, round_trip};
use crate::support::json_string;
use hbs_catalog::session::SessionState;
use hbs_record::version7::SecretMarker;
use hbs_schema::{ClockName, Origin};
use hbs_wire::Known;
use hbs_wire::command::{CommandOutput, Finished, Invoke as Callback, Run};
use hbs_wire::device::{
    ArgValue, Invoke, Invoked, Outcome, SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafeReason,
    SafeReasonKind, ValueKind, ValueOut,
};
use hbs_wire::session::{
    ArgSlot, ArtifactReport, Basis, SESSION_ID_MAX, SafeSession, SessionEvent, SessionRead,
    SessionReply, SessionStart, SessionStop, SessionUpdate,
};

fn session_id(g: &mut Gen) -> String {
    match g.below(4) {
        0 => "r".repeat(SESSION_ID_MAX),
        1 => format!("r{}", g.u64()),
        _ => g.nonempty_text(),
    }
}

fn state(g: &mut Gen) -> Known<SessionState> {
    g.known(&SessionState::ALL, SessionState::parse)
}

fn outcome(g: &mut Gen) -> Known<Outcome> {
    let all = [Outcome::Done, Outcome::Rejected, Outcome::Failed];
    g.known(&all, Outcome::parse)
}

fn clock(g: &mut Gen) -> Known<ClockName> {
    g.known(&CLOCKS, ClockName::parse)
}

fn value_kind(g: &mut Gen) -> Known<ValueKind> {
    g.known(&ValueKind::ALL, ValueKind::parse)
}

fn slot(g: &mut Gen) -> ArgSlot {
    match g.below(4) {
        0 => ArgSlot::Marker(SecretMarker::Stored(g.name())),
        1 => ArgSlot::Marker(SecretMarker::Sensitive {
            role: g.name(),
            reading: g.name(),
        }),
        _ => ArgSlot::Value(ArgValue {
            value: json_string(&g.text()),
            unit: g.maybe(Gen::text),
            kind: g.maybe(value_kind),
        }),
    }
}

/// Up to `most` members of distinct names, each made by `make`.
fn named<T>(g: &mut Gen, most: usize, make: impl Fn(&mut Gen) -> T) -> Vec<(String, T)> {
    let names = distinct(g, most);
    names.into_iter().map(|name| (name, make(g))).collect()
}

fn value_out(g: &mut Gen) -> ValueOut {
    ValueOut {
        value: g.json(),
        unit: g.maybe(Gen::text),
        kind: g.maybe(value_kind),
        origin: g.known(&ORIGINS, Origin::parse),
        t: g.interval(),
        clock: clock(g),
    }
}

fn reports(g: &mut Gen) -> Option<Vec<ArtifactReport>> {
    g.maybe(|g| {
        named(g, 3, |g| {
            let digits = (0..64).map(|_| g.pick(&['0', '9', 'a', 'f'])).collect();
            (g.u64(), digits)
        })
        .into_iter()
        .map(|(name, (bytes, sha256))| ArtifactReport {
            name,
            bytes,
            sha256,
        })
        .collect()
    })
}

fn reason(g: &mut Gen) -> SafeReason {
    SafeReason {
        kind: g.known(&SafeReasonKind::ALL, SafeReasonKind::parse),
        detail: g.maybe(Gen::nonempty_text),
    }
}

/// Catches any member of any of these bodies that one direction of the codec leaves out, writes
/// in the place of another or changes, whatever stands beside it.
#[test]
fn every_generated_body_of_bundle_e_is_read_back_as_written() {
    let mut g = Gen(0xE);
    for _ in 0..CASES {
        round_trip(&SessionStart {
            device: g.text(),
            endpoint: g.text(),
            call: g.text(),
            session: g.text(),
            session_id: session_id(&mut g),
            channel: g.maybe(Gen::text),
            args: named(&mut g, 4, slot),
            deadline_ms: g.u64(),
            artifact_dir: g.maybe(Gen::text),
        });
        round_trip(&SessionUpdate {
            device: g.text(),
            call: g.text(),
            session_id: session_id(&mut g),
            args: named(&mut g, 4, slot),
            deadline_ms: g.u64(),
        });
        round_trip(&SessionRead {
            device: g.text(),
            call: g.text(),
            session_id: session_id(&mut g),
            deadline_ms: g.u64(),
        });
        round_trip(&SessionStop {
            device: g.text(),
            call: g.text(),
            session_id: session_id(&mut g),
            deadline_ms: g.u64(),
        });
        round_trip(&SessionReply {
            outcome: outcome(&mut g),
            state: state(&mut g),
            values: Some(named(&mut g, 3, value_out)).filter(|values| !values.is_empty()),
            artifacts: reports(&mut g),
        });
        round_trip(&SessionEvent {
            device: g.text(),
            session_id: session_id(&mut g),
            seq: g.u64().max(1),
            state: state(&mut g),
            t: g.interval(),
            clock: clock(&mut g),
            detail: g.maybe(Gen::text),
        });
        round_trip(&SafePlan {
            device: g.text(),
            revision: g.u64(),
            plan: g.list(4, |g| SafePlanEntry {
                endpoint: g.text(),
                channel: g.text(),
                target: g.text(),
                delay_ms: g.u64(),
                grace_ms: g.u64(),
                session_id: g.maybe(session_id),
            }),
        });
        round_trip(&SafeDone {
            channels: g.list(2, |g| SafeChannel {
                endpoint: g.text(),
                channel: g.text(),
                commanded: g.flag(),
                reason: g.maybe(reason),
            }),
            sessions: g.maybe(|g| {
                g.list(3, |g| SafeSession {
                    session_id: session_id(g),
                    commanded: g.flag(),
                    state: state(g),
                    reason: g.maybe(reason),
                })
            }),
        });
        round_trip(&Invoke {
            device: g.text(),
            endpoint: g.text(),
            call: g.text(),
            verb: g.text(),
            channel: g.maybe(Gen::text),
            args: named(&mut g, 4, slot),
            deadline_ms: g.u64(),
            artifact_dir: g.maybe(Gen::text),
        });
        round_trip(&Invoked {
            outcome: outcome(&mut g),
            values: named(&mut g, 3, value_out),
            basis: g.maybe(|g| Basis {
                samples: g.u64(),
                lost: g.u64(),
                from_ns: g.u64(),
                to_ns: g.u64(),
                clock: clock(g),
            }),
            artifacts: reports(&mut g),
        });
        round_trip(&Run {
            command: g.text(),
            args: named(&mut g, 4, slot),
            roles: named(&mut g, 3, Gen::text),
            deadline_ms: g.u64().max(1),
            artifact_dir: g.maybe(Gen::text),
        });
        round_trip(&Callback {
            parent: g.text(),
            role: g.text(),
            member: g.text(),
            args: named(&mut g, 4, slot),
        });
        let outcome = outcome(&mut g);
        let detail = g
            .maybe(Gen::text)
            .filter(|_| outcome != Known::Known(Outcome::Done));
        round_trip(&Finished {
            outcome,
            outputs: named(&mut g, 3, |g| CommandOutput::Observed(value_out(g))),
            detail,
            artifacts: reports(&mut g),
        });
    }
}
