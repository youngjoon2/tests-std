//! ENG-LATE (fix round 1, F2 and F3): the bench observation of the ladder's late results.

use super::*;
use hbs_record::{ConnectionAction, ConnectionEvent};
use hbs_schema::{ClockName, Detail, Nanos};

fn report() -> c::BenchObservation {
    c::BenchObservation {
        session: 1,
        revision: None,
        idle_time: None,
        closed: false,
        state: Known::Known(c::BenchPhase::MakingSafe),
        fingerprint: None,
        devices: vec![c::BenchDevice {
            device: "fan".into(),
            connection: "c1".into(),
            state: Known::Known(c::DevicePhase::Connected),
            identity: Known::Known(c::DeviceIdentity::Matched),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: Vec::new(),
        }],
        channels: Vec::new(),
        permit: None,
        evidence: Vec::new(),
        detail: None,
    }
}

fn line(action: ConnectionAction, detail: Option<Detail>) -> ConnectionEvent {
    ConnectionEvent {
        connection: "c1".to_owned(),
        action,
        at: Nanos(7),
        clock: ClockName::Engine,
        detail,
    }
}

fn cause(kind: &str) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: Some("EXAMPLE cause".to_owned()),
    })
}

fn connection_fact(report: &c::BenchObservation) -> &c::BenchEvidence {
    report.devices[0]
        .evidence
        .iter()
        .find(|e| e.kind == Known::Known(K::ConnectionFact))
        .unwrap_or_else(|| panic!("no connection fact: {report:?}"))
}

fn history(report: &c::BenchObservation) -> Option<Vec<String>> {
    match &connection_fact(report).observed {
        Some(V::List(actions)) => Some(actions.clone()),
        None => None,
        other => panic!("not a list of late results: {other:?}"),
    }
}

/// Each late result leaves the device `상태 알 수 없음` with the record as the source of its
/// connection fact, the connection's late results so far on that fact with this line's cause, and
/// the bench reason the late results joined by `+`. A late close after a late restart keeps the
/// restart (`restarted_late+ended_late`); an on-time line after them clears the history. The
/// slips: a late line mapped to another device state (the late restart to `identity_unverifiable`
/// as the on-time one), a late close that hides the late restart, a cause dropped, a history
/// that outlives an on-time line.
#[test]
fn each_late_result_keeps_the_device_unknown_and_the_connections_late_history() {
    for (action, given) in [
        (ConnectionAction::RestartedLate, None),
        (ConnectionAction::RestartFailedLate, cause("restart_failed")),
        (ConnectionAction::EndedLate, None),
        (ConnectionAction::EndFailedLate, cause("transport")),
    ] {
        let mut report = report();
        apply_connection(&mut report, &line(action, given.clone()));
        assert_eq!(
            report.devices[0].state,
            Known::Known(c::DevicePhase::Unknown),
            "{action:?}"
        );
        assert_eq!(
            report.devices[0].identity,
            Known::Known(c::DeviceIdentity::Matched)
        );
        let fact = connection_fact(&report);
        assert_eq!(fact.source, Known::Known(S::HostRecord));
        assert_eq!(
            fact.detail,
            given.map(|d| format!("{}: EXAMPLE cause", d.kind))
        );
        assert_eq!(history(&report), Some(vec![action.as_str().to_owned()]));
        assert_eq!(report.detail.as_deref(), Some(action.as_str()));
    }
    let mut report = report();
    apply_connection(&mut report, &line(ConnectionAction::RestartedLate, None));
    apply_connection(&mut report, &line(ConnectionAction::EndedLate, None));
    assert_eq!(
        history(&report),
        Some(vec!["restarted_late".to_owned(), "ended_late".to_owned()])
    );
    assert_eq!(report.detail.as_deref(), Some("restarted_late+ended_late"));
    assert_eq!(
        report.devices[0].state,
        Known::Known(c::DevicePhase::Unknown)
    );
    apply_connection(&mut report, &line(ConnectionAction::Lost, cause("eof")));
    assert_eq!(history(&report), None);
    assert_eq!(report.detail.as_deref(), Some("eof"));
}
