use super::support::*;
use futures::{FutureExt, executor::block_on};
use hbs_engine_client::*;
use hbs_rpc::{Id, Message, MessageKind};
use hbs_wire::{control as c, device::Body};
use std::{path::Path, time::Duration};

const SCRIPT: &str = include_str!("../../../../fixtures/s4/control/client-bench.peer");

fn bench(control: &mut EngineControl) {
    let hello = block_on(control.handshake_bench(peer_info())).unwrap();
    assert_eq!(
        hello.targets,
        [Known::Known(Target::Simulated), Known::Known(Target::Bench)]
    );
}

#[test]
fn bench_updates_allow_revision_gaps_and_preserve_remote_refusal_and_lost_close() {
    if supervised(
        "bench::bench_updates_allow_revision_gaps_and_preserve_remote_refusal_and_lost_close",
    ) {
        return;
    }
    let exe = install("notices", SCRIPT);
    let (mut control, mut events) = launched(&exe);
    bench(&mut control);
    let id = c::BenchConnection { session: 17 };
    let Err(ClientError::Remote(refusal)) = block_on(control.keep(&id)) else {
        panic!("missing remote refusal")
    };
    assert_eq!(refusal.message, "busy");
    assert_eq!(refusal.code, 107);
    assert_eq!(refusal.data.detail.as_deref(), Some("EXAMPLE_REFUSAL"));
    assert_eq!(refusal.data.kind, Known::Known(c::ErrorKind::Busy));
    for (revision, state) in [(2, c::BenchPhase::Armed), (7, c::BenchPhase::Disarmed)] {
        let ClientEvent::Bench(value) = event(&mut events) else {
            panic!("missing bench observation")
        };
        assert_eq!(
            (value.session, value.revision, value.state.clone()),
            (17, Some(revision), Known::Known(state))
        );
    }
    let safe = block_on(control.make_safe(&id)).unwrap();
    assert_eq!(safe.revision, Some(9));
    assert_eq!(safe.state, Known::Known(c::BenchPhase::SafeUnconfirmed));
    assert!(!safe.closed);
    let Err(ClientError::Ended(reason)) = block_on(control.close_bench(&id)) else {
        panic!("EOF supplied a close result")
    };
    assert!(matches!(reason, EngineEnd::Transport(_)));
    assert_eq!(ended(&mut events), reason);
    check_journal(&exe, SCRIPT);
}

#[test]
fn unnegotiated_bench_calls_never_reach_the_peer_and_notices_require_a_revision() {
    if supervised(
        "bench::unnegotiated_bench_calls_never_reach_the_peer_and_notices_require_a_revision",
    ) {
        return;
    }
    let id = c::BenchConnection { session: 17 };
    let exe = install("simulation", HANDSHAKE);
    let (mut control, _events) = launched(&exe);
    handshake(&mut control);
    assert_eq!(block_on(control.make_safe(&id)), Err(ClientError::NotReady));
    let mut start: c::Start = request(BOOT, c::Method::Start);
    start.target = Known::Known(Target::Bench);
    start.bench_session = Some(17);
    assert!(matches!(
        block_on(control.start(start)),
        Err(ClientError::Protocol(ProtocolFault::Body { .. }))
    ));
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, HANDSHAKE);

    let mut sample = include_str!("../../../../fixtures/s4/control/invalid-change.line").lines();
    assert_eq!(sample.next(), Some("hbs-lines 1 control"));
    let raw = sample.next().unwrap().to_owned();
    let script = head(SCRIPT, 4) + "< " + &raw + "\n! hold\n";
    let exe = install("no-revision", script);
    let (mut control, mut notices) = launched(&exe);
    bench(&mut control);
    let pending = control.keep(&id);
    let end = ended(&mut notices);
    assert_eq!(end, EngineEnd::Protocol(ProtocolFault::Unexpected { raw }));
    assert_eq!(block_on(pending), Err(ClientError::Ended(end)));
}

fn await_request(exe: &Path, index: usize, method: c::Method, id: &c::BenchConnection) {
    let wanted = Id::String(format!("rpc:{index}"));
    hbs_testkit::wait_for_journal_line(
        &hbs_testkit::peer::journal_path(exe),
        Duration::from_secs(5),
        |line| {
            let Ok(message) = Message::parse(line.as_bytes()) else {
                return false;
            };
            let MessageKind::Request {
                id: got,
                method: name,
            } = &message.kind
            else {
                return false;
            };
            *got == wanted
                && c::Method::parse(name) == Some(method)
                && message
                    .field("params")
                    .is_some_and(|p| c::BenchConnection::decode(p).is_ok_and(|b| b.value == *id))
        },
    )
    .unwrap();
}

#[test]
fn safe_and_close_have_an_independent_slot_when_every_normal_reply_is_outstanding() {
    if supervised(
        "bench::safe_and_close_have_an_independent_slot_when_every_normal_reply_is_outstanding",
    ) {
        return;
    }
    for method in [c::Method::MakeSafe, c::Method::CloseBench] {
        let script = head(SCRIPT, 3) + "! hold\n";
        let exe = install(&format!("urgent-{method:?}"), script);
        let (mut control, _events) = launched(&exe);
        bench(&mut control);
        let id = c::BenchConnection { session: 17 };
        let mut normal = Vec::new();
        for n in 0..hbs_rpc::MAX_PENDING_REQUESTS {
            normal.push(control.keep(&id));
            await_request(&exe, n + 2, c::Method::Keep, &id);
        }
        assert!(matches!(
            block_on(control.keep(&id)),
            Err(ClientError::Transport(hbs_rpc::Error {
                kind: hbs_rpc::ErrorKind::PendingLimit,
                ..
            }))
        ));
        let mut urgent = if method == c::Method::MakeSafe {
            control.make_safe(&id)
        } else {
            control.close_bench(&id)
        };
        assert!(urgent.as_mut().now_or_never().is_none());
        await_request(&exe, 2 + hbs_rpc::MAX_PENDING_REQUESTS, method, &id);
        control.close();
        assert!(matches!(
            block_on(urgent),
            Err(ClientError::Ended(EngineEnd::Transport(_)))
        ));
        assert_eq!(block_on(control.process_exit()).unwrap(), Some(0));
    }
}

#[test]
fn reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close() {
    if supervised(
        "bench::reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close",
    ) {
        return;
    }
    const TRANSCRIPT: &str = include_str!("../../../../fixtures/s4/control/bench.transcript");
    let exe = install("reference", TRANSCRIPT);
    let (mut control, mut events) = launched(&exe);
    bench(&mut control);
    let inspection = block_on(control.preflight(&request(TRANSCRIPT, c::Method::Inspect))).unwrap();
    assert_eq!(inspection.session, 0);
    let candidates = block_on(control.discover(&request(TRANSCRIPT, c::Method::Discover))).unwrap();
    assert_eq!(
        candidates.candidates[0].hint.serial.as_deref(),
        Some("EXAMPLE0001")
    );
    let r = block_on(control.connect(&request(TRANSCRIPT, c::Method::Connect))).unwrap();
    let id = c::BenchConnection { session: r.session };
    assert_eq!(id.session, 1);
    let r = block_on(control.arm(&request(TRANSCRIPT, c::Method::Arm))).unwrap();
    assert_eq!(r.state, Known::Known(c::BenchPhase::Disarmed));
    assert_eq!(r.detail.as_deref(), Some("device_approval_missing"));
    let safe = block_on(control.make_safe(&id)).unwrap();
    let ClientEvent::Bench(notice) = event(&mut events) else {
        panic!("missing change")
    };
    assert_eq!(&*notice, &safe);
    let close = block_on(control.close_bench(&id)).unwrap();
    assert!(!close.closed);
    assert_eq!(
        close.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Unknown))
    );
    assert_eq!(close.state, Known::Known(c::BenchPhase::SafeUnconfirmed));
    assert!(
        matches!(block_on(control.shutdown()),Err(ClientError::Remote(e)) if e.data.kind==Known::Known(c::ErrorKind::Busy))
    );
    control.close();
    check_journal(&exe, TRANSCRIPT);

    const COLD: &str = include_str!("../../../../fixtures/s4/control/lifetime.transcript");
    let exe = install("before-connect", COLD);
    let (mut control, _events) = launched(&exe);
    bench(&mut control);
    let error = block_on(control.issue_permit(&request(COLD, c::Method::IssuePermit))).unwrap_err();
    let ClientError::Remote(e) = error else {
        panic!("{error:?}")
    };
    assert_eq!(e.data.kind, Known::Known(c::ErrorKind::InvalidRequest));
    assert_eq!(e.data.detail.as_deref(), Some("no_open_bench"));
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, COLD);
}

#[test]
fn a_simulation_only_handshake_rejects_an_unsolicited_bench_target() {
    if supervised("bench::a_simulation_only_handshake_rejects_an_unsolicited_bench_target") {
        return;
    }
    let script = include_str!("../../../../fixtures/s4/control/unsolicited-bench.peer");
    let answer = script
        .lines()
        .find_map(|line| line.strip_prefix("< "))
        .unwrap();
    let exe = install("unsolicited", script);
    let (mut control, _events) = launched(&exe);
    let error = block_on(control.handshake(peer_info())).unwrap_err();
    assert!(
        matches!(error,ClientError::Protocol(ProtocolFault::Unexpected{ref raw}) if raw == answer),
        "{error:?}"
    );
    let refused = block_on(control.make_safe(&c::BenchConnection { session: 17 }));
    assert!(
        matches!(
            refused,
            Err(ClientError::Ended(EngineEnd::Protocol(
                ProtocolFault::Unexpected { .. }
            )))
        ),
        "{refused:?}"
    );
    control.close();
}

#[test]
fn monitor_requires_a_bench_handshake_and_positive_session_and_sequence() {
    if supervised("bench::monitor_requires_a_bench_handshake_and_positive_session_and_sequence") {
        return;
    }
    let row = include_str!("../../../../fixtures/s5/control/manual.transcript")
        .lines()
        .nth(2)
        .unwrap()
        .strip_prefix("< ")
        .unwrap();
    for (n, offered, raw) in [
        (1, false, row.to_owned()),
        (2, true, row.replace(r#""session":7"#, r#""session":0"#)),
        (3, true, row.replace(r#""sequence":1"#, r#""sequence":0"#)),
    ] {
        let script = head(if offered { SCRIPT } else { HANDSHAKE }, 3)
            + "> trigger\n< "
            + &raw
            + "\n! hold\n";
        let exe = install(&format!("monitor-mismatch-{n}"), script);
        let (mut ctrl, mut notices) = launched(&exe);
        if offered {
            bench(&mut ctrl)
        } else {
            handshake(&mut ctrl)
        }
        let trigger = ctrl.shutdown();
        let end = ended(&mut notices);
        assert_eq!(end, EngineEnd::Protocol(ProtocolFault::Unexpected { raw }));
        assert_eq!(block_on(trigger), Err(ClientError::Ended(end)));
    }
}
#[test]
fn debug_observations_require_the_started_debug_run_target_and_a_strictly_newer_token() {
    if supervised(
        "bench::debug_observations_require_the_started_debug_run_target_and_a_strictly_newer_token",
    ) {
        return;
    }
    const DEBUG: &str = include_str!("../../../../fixtures/s5/control/debug-session.transcript");
    let notify = DEBUG.lines().nth(3).unwrap().strip_prefix("< ").unwrap();
    let start_reply = BOOT.lines().nth(4).unwrap();
    for (n, debug, prior, raw) in [
        (1, false, false, notify.to_owned()),
        (
            2,
            true,
            false,
            include_str!("../../../../fixtures/s5/control/wrong-run.notification")
                .trim_end()
                .to_owned(),
        ),
        (3, true, false, notify.replace("simulated", "bench")),
        (4, true, true, notify.to_owned()),
        (
            5,
            true,
            true,
            notify.replace(r#""token":3"#, r#""token":2"#),
        ),
    ] {
        let mut script = head(HANDSHAKE, 3) + "> start\n" + start_reply + "\n";
        if prior {
            script += "< ";
            script += notify;
            script += "\n";
        }
        script += "< ";
        script += &raw;
        script += "\n! hold\n";
        let exe = install(&format!("bad-debug-{n}"), script);
        let (mut ctrl, mut notices) = launched(&exe);
        handshake(&mut ctrl);
        if debug {
            assert!(matches!(
                block_on(ctrl.start_debug(request(DEBUG, c::Method::DebugStart))).unwrap(),
                StartOutcome::Started(_)
            ));
        } else {
            started(&mut ctrl);
        }
        if prior {
            assert!(matches!(event(&mut notices),ClientEvent::Debug(d) if d.token==3));
        }
        assert_eq!(
            ended(&mut notices),
            EngineEnd::Protocol(ProtocolFault::Unexpected { raw })
        );
    }
}

/// FX-SAFE (FR-GAP-12, `hbs_wire.md` 29.1): the real client sends a recovery once, without a
/// connection, and gives the engine's answer as it came (a confirmed and settled channel, a
/// failed one that stays). Catches a recovery that needs a session, an answer read into other
/// outcomes, a lost answer turned into a result or sent again, and a recovery sent to an
/// engine that did not offer bench control.
#[test]
fn a_recovery_is_sent_once_and_its_answer_or_its_loss_is_kept() {
    if supervised("bench::a_recovery_is_sent_once_and_its_answer_or_its_loss_is_kept") {
        return;
    }
    const ANSWERED: &str = include_str!("../../../../fixtures/s9/safe/recover.transcript");
    const LOST: &str = include_str!("../../../../fixtures/s9/safe/recover-lost.script");
    let exe = install("recover", ANSWERED);
    let (mut control, _events) = launched(&exe);
    bench(&mut control);
    let asked: c::BenchRecovery = request(ANSWERED, c::Method::Recover);
    let report = block_on(control.recover(&asked)).unwrap();
    assert!(!report.all_confirmed);
    assert_eq!(
        report
            .channels
            .iter()
            .map(|c| (c.channel.as_str(), c.outcome.clone(), c.settled))
            .collect::<Vec<_>>(),
        [
            ("1", Some(Known::Known(c::ChannelOutcome::Confirmed)), true),
            ("2", Some(Known::Known(c::ChannelOutcome::Failed)), false)
        ]
    );
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, ANSWERED);

    let exe = install("recover-lost", LOST);
    let (mut control, mut events) = launched(&exe);
    bench(&mut control);
    let Err(ClientError::Ended(reason)) = block_on(control.recover(&asked)) else {
        panic!("a lost answer supplied a recovery result")
    };
    assert!(matches!(reason, EngineEnd::Transport(_)), "{reason:?}");
    assert_eq!(ended(&mut events), reason);
    check_journal(&exe, LOST);

    let exe = install("recover-simulation", HANDSHAKE);
    let (mut control, _events) = launched(&exe);
    handshake(&mut control);
    assert_eq!(
        block_on(control.recover(&asked)),
        Err(ClientError::NotReady)
    );
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, HANDSHAKE);
}

/// Package UXR-W3I (`hbs_engine_client.md` "꾸러미 UXR-W3I"): `permit.manage` goes on the bench
/// connection as the hand transcript `fixtures/s16/control/permits.transcript` writes it (its
/// ids those of this session) and its answers come back as they are: the list with its moment,
/// the revoke's list and id, an id the engine does not hold as the engine's refusal with its
/// detail and reason. To an engine without bench control nothing is sent. Catches a request of
/// other bytes, a refusal turned into an answer or a revoke sent twice (the journal would hold
/// another line), and a request sent to a simulation-only engine.
#[test]
fn permits_are_listed_and_revoked_as_the_hand_transcript_writes_them() {
    if supervised("bench::permits_are_listed_and_revoked_as_the_hand_transcript_writes_them") {
        return;
    }
    const HAND: &str = include_str!("../../../../fixtures/s16/control/permits.transcript");
    const SESSION: &str = include_str!("../../../../fixtures/s9/safe/recover.transcript");
    // The hand exchange between this session's handshake and its end, its ids this session's.
    let mut script = head(SESSION, 4);
    for line in HAND.lines().skip(1) {
        let line = line
            .replacen(":8,", ":\"rpc:2\",", 1)
            .replacen(":9,", ":\"rpc:3\",", 1)
            .replacen(":10,", ":\"rpc:4\",", 1);
        script.push_str(&line);
        script.push('\n');
    }
    let lines: Vec<&str> = SESSION.lines().collect();
    for end in &lines[lines.len() - 2..] {
        script.push_str(&end.replace("\"rpc:3\"", "\"rpc:5\""));
        script.push('\n');
    }
    let list = c::PermitAction {
        operation: Known::Known(c::PermitOperation::List),
        permit: None,
    };
    let revoke = |id: &str| c::PermitAction {
        operation: Known::Known(c::PermitOperation::Revoke),
        permit: Some(id.into()),
    };
    let exe = install("permits", &script);
    let (mut control, _events) = launched(&exe);
    bench(&mut control);
    let listed = block_on(control.manage_permit(&list)).unwrap();
    assert_eq!(listed.listed_utc, Some(1_900_000_000));
    assert_eq!(
        listed
            .permits
            .iter()
            .map(|p| (p.permit.as_str(), p.expired))
            .collect::<Vec<_>>(),
        [
            ("example_permit", Some(false)),
            ("expired_permit", Some(true))
        ]
    );
    let revoked = block_on(control.manage_permit(&revoke("expired_permit"))).unwrap();
    assert_eq!(revoked.revoked.as_deref(), Some("expired_permit"));
    assert_eq!(revoked.permits.len(), 1);
    let Err(ClientError::Remote(refused)) =
        block_on(control.manage_permit(&revoke("absent_permit")))
    else {
        panic!("an id the engine does not hold came back as an answer")
    };
    assert_eq!(refused.data.detail.as_deref(), Some(c::PERMIT_UNKNOWN));
    assert_eq!(
        refused.data.reason.as_deref().map(|r| r.korean.as_str()),
        Some("허가 absent_permit 없음")
    );
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, &script);

    let exe = install("permits-simulation", HANDSHAKE);
    let (mut control, _events) = launched(&exe);
    handshake(&mut control);
    assert_eq!(
        block_on(control.manage_permit(&list)),
        Err(ClientError::NotReady)
    );
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, HANDSHAKE);
}

/// Package UXR-W3L (`hbs_engine_client.md` "꾸러미 UXR-W3L"): a manual read goes as the hand
/// transcript `fixtures/s16/control/manual-values.transcript` writes it, asking for its values and
/// not, and each answer comes back as it is: with the fields read, and with none. A verb that asks
/// is not sent. An answer with values to a read that did not ask ends the session as a protocol
/// fault with the raw line. Catches a request of other bytes, the values lost or made up, the
/// verb sent (the journal would hold another line), and values taken by a request that asked for
/// none.
#[test]
fn a_manual_reads_values_come_only_to_the_request_that_asked() {
    if supervised("bench::a_manual_reads_values_come_only_to_the_request_that_asked") {
        return;
    }
    const HAND: &str = include_str!("../../../../fixtures/s16/control/manual-values.transcript");
    const SESSION: &str = include_str!("../../../../fixtures/s9/safe/recover.transcript");
    let hand: Vec<&str> = HAND.lines().skip(1).collect();
    // The journal's masked form of a request: the output folder is a host path.
    let masked = |line: &str| line.replace("\"example/runs\"", "\"*\"");
    let asked = |n: usize| -> c::ManualRequest {
        let message = hbs_rpc::Message::parse(&hand[n].as_bytes()[2..]).unwrap();
        c::ManualRequest::decode(message.field("params").unwrap())
            .unwrap()
            .value
    };
    // This session's handshake, the hand exchange of the two reads, this session's end.
    let mut script = head(SESSION, 4);
    for line in &hand[..4] {
        script.push_str(&masked(line));
        script.push('\n');
    }
    let lines: Vec<&str> = SESSION.lines().collect();
    for end in &lines[lines.len() - 2..] {
        script.push_str(&end.replace("\"rpc:3\"", "\"rpc:4\""));
        script.push('\n');
    }
    let exe = install("manual-values", &script);
    let (mut control, _events) = launched(&exe);
    bench(&mut control);
    let valued = block_on(control.manual(&asked(0))).unwrap();
    assert_eq!(
        valued
            .readings
            .unwrap()
            .iter()
            .map(|r| (r.field.as_str(), r.value.clone(), r.origin.clone()))
            .collect::<Vec<_>>(),
        [
            (
                "voltage",
                Some(EvidenceValue::Quantity {
                    value: hbs_schema::Decimal::from_parts(12, 0).unwrap(),
                    unit: "V".into()
                }),
                Known::Known(hbs_schema::Origin::Measured)
            ),
            (
                "mode",
                Some(EvidenceValue::Text("CV".into())),
                Known::Known(hbs_schema::Origin::SetpointReadback)
            ),
        ]
    );
    assert_eq!(block_on(control.manual(&asked(2))).unwrap().readings, None);
    let mut verb = asked(0);
    verb.kind = Known::Known(c::ManualKind::Invoke);
    assert!(matches!(
        block_on(control.manual(&verb)),
        Err(ClientError::Protocol(ProtocolFault::Body { .. }))
    ));
    block_on(control.shutdown()).unwrap();
    check_journal(&exe, &script);

    // The values answered to the read that did not ask.
    let answer = hand[1];
    let request = masked(hand[2]).replace("\"rpc:3\"", "\"rpc:2\"");
    let script = format!("{}{request}\n{answer}\n! hold\n", head(SESSION, 4));
    let exe = install("manual-values-unasked", &script);
    let (mut control, mut events) = launched(&exe);
    bench(&mut control);
    let Err(ClientError::Protocol(fault)) = block_on(control.manual(&asked(2))) else {
        panic!("values came to a read that did not ask")
    };
    assert!(
        matches!(&fault, ProtocolFault::Unexpected { raw } if answer.ends_with(raw.trim_end())),
        "{fault:?}"
    );
    assert_eq!(ended(&mut events), EngineEnd::Protocol(fault));
}
