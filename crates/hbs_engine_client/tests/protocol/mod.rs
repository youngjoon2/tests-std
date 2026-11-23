use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::control as c;

const CASES: &str = include_str!("../../../../fixtures/s3/control/client_faults.lines");
fn line(name: &str) -> &str {
    assert_eq!(
        CASES.lines().next(),
        Some("hbs-lines 1 control client faults")
    );
    CASES
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(" = "))
        .find(|(key, _)| *key == name)
        .unwrap()
        .1
}

#[test]
fn failed_handshakes_keep_the_cause_and_write_no_later_request() {
    if supervised("protocol::failed_handshakes_keep_the_cause_and_write_no_later_request") {
        return;
    }
    for name in ["version", "target", "member", "body"] {
        let script = head(HANDSHAKE, 2) + "< " + line(name) + "\n! hold\n";
        let executable = install(name, &script);
        let (mut control, mut events) = launched(&executable);
        let Err(ClientError::Protocol(fault)) = block_on(control.handshake(peer_info())) else {
            panic!("{name} accepted");
        };
        match (&fault, name) {
            (
                ProtocolFault::Version {
                    expected: 1,
                    received: 9,
                },
                "version",
            ) => {}
            (ProtocolFault::UnknownMembers { fields, raw }, "member") => {
                assert_eq!(fields, &["future"]);
                assert_eq!(raw, line(name));
            }
            (ProtocolFault::Body { raw, .. }, "body")
            | (ProtocolFault::Unexpected { raw }, "target") => assert_eq!(raw, line(name)),
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            block_on(control.start(request(BOOT, c::Method::Start))),
            Err(ClientError::Ended(_))
        ));
        assert!(matches!(
            block_on(control.heartbeat()),
            Err(ClientError::Ended(_))
        ));
        assert_eq!(ended(&mut events), EngineEnd::Protocol(fault));
        check_journal(&executable, &script);
    }
}

#[test]
fn unknown_start_answers_are_unknown_but_remote_and_unknown_refusal_data_are_retained() {
    if supervised(
        "protocol::unknown_start_answers_are_unknown_but_remote_and_unknown_refusal_data_are_retained",
    ) {
        return;
    }
    for name in [
        "start-unknown",
        "start-target",
        "start-member",
        "outcome",
        "remote",
        "refusal-unknown",
    ] {
        let script = head(BOOT, 4) + "< " + line(name) + "\n! hold\n";
        let executable = install(name, &script);
        let (mut control, mut events) = launched(&executable);
        handshake(&mut control);
        let result = block_on(control.start(request(BOOT, c::Method::Start)));
        match (name, result) {
            (
                "outcome",
                Ok(StartOutcome::OutcomeUnknown {
                    reason: EngineEnd::Remote(error),
                }),
            ) => {
                assert_eq!(error.code, 102);
                assert_eq!(error.message, "시작 확인 불가");
                assert_eq!(error.data.detail.as_deref(), Some("example evidence"));
                assert_eq!(ended(&mut events), EngineEnd::Remote(error.clone()));
                assert_eq!(
                    block_on(control.start(request(BOOT, c::Method::Start))),
                    Err(ClientError::Ended(EngineEnd::Remote(error)))
                );
            }
            ("remote", Err(ClientError::Remote(value))) => {
                assert_eq!(value.code, 107);
                assert_eq!(value.message, "엔진이 쓴 글 그대로");
                assert_eq!(value.data.kind, Known::Known(c::ErrorKind::Busy));
                assert_eq!(value.data.detail.as_deref(), Some("unchanged detail"));
                control.close();
                ended(&mut events);
            }
            ("refusal-unknown", Ok(StartOutcome::NotStarted(value))) => {
                assert_eq!(value.message, "알 수 없는 거부 원문");
                let RefusalData::Unrecognized { kind, data } = value.reason else {
                    panic!("unknown kind discarded");
                };
                assert_eq!(kind, "future");
                assert_eq!(data.get(), "{\"opaque\":17}");
                control.close();
                ended(&mut events);
            }
            (
                _,
                Ok(StartOutcome::OutcomeUnknown {
                    reason: EngineEnd::Protocol(fault),
                }),
            ) => {
                match &fault {
                    ProtocolFault::Unexpected { raw }
                    | ProtocolFault::UnknownMembers { raw, .. } => assert_eq!(raw, line(name)),
                    other => panic!("{other:?}"),
                }
                assert_eq!(ended(&mut events), EngineEnd::Protocol(fault));
            }
            other => panic!("{other:?}"),
        }
        check_journal(&executable, &script);
    }
}

#[test]
fn mismatched_and_out_of_order_events_end_once_with_the_original_line() {
    if supervised("protocol::mismatched_and_out_of_order_events_end_once_with_the_original_line") {
        return;
    }
    for name in [
        "progress-run",
        "progress-target",
        "progress-member",
        "finished-directory",
        "finished-run",
        "finished-target",
        "wrong-direction",
        "request",
        "unknown-id",
        "invalid-line",
    ] {
        let script = head(BOOT, 5) + "< " + line(name) + "\n! hold\n";
        let executable = install(name, &script);
        let (mut control, mut events) = launched(&executable);
        handshake(&mut control);
        started(&mut control);
        let cause = ended(&mut events);
        match cause {
            EngineEnd::Protocol(
                ProtocolFault::Unexpected { raw } | ProtocolFault::UnknownMembers { raw, .. },
            ) => assert_eq!(raw, line(name)),
            EngineEnd::Transport(hbs_rpc::EndReason::Fault(error))
                if matches!(name, "unknown-id" | "invalid-line") =>
            {
                assert_eq!(error.excerpt, line(name).as_bytes())
            }
            other => panic!("{name}: {other:?}"),
        }
        assert!(!journal(&executable).contains(c::Method::Credit.as_str()));
        check_journal(&executable, &script);
    }
    let script = head(BOOT, 5) + "< " + line("finished") + "\n< " + line("finished") + "\n! hold\n";
    let executable = install("duplicate-finished", &script);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    started(&mut control);
    assert!(matches!(event(&mut events), ClientEvent::Finished(_)));
    assert!(matches!(
        ended(&mut events),
        EngineEnd::Protocol(ProtocolFault::Unexpected { .. })
    ));
}

#[test]
fn a_protocol_fault_wakes_an_outstanding_start_as_unknown() {
    if supervised("protocol::a_protocol_fault_wakes_an_outstanding_start_as_unknown") {
        return;
    }
    let script = head(BOOT, 4) + "< " + line("invalid-line") + "\n! hold\n";
    let executable = install("pending", &script);
    let (mut control, mut events) = launched(&executable);
    handshake(&mut control);
    let starting = control.start(request(BOOT, c::Method::Start));
    let (outcome, event) = block_on(futures::future::join(starting, events.next_event()));
    let Ok(StartOutcome::OutcomeUnknown { reason }) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(event, Ok(Some(ClientEvent::Ended(reason))));
    assert_eq!(block_on(events.next_event()), Ok(None));
    check_journal(&executable, &script);
}

#[test]
fn local_encoding_refusal_sends_nothing_and_dropped_events_do_not_kill_the_engine() {
    if supervised(
        "protocol::local_encoding_refusal_sends_nothing_and_dropped_events_do_not_kill_the_engine",
    ) {
        return;
    }
    let executable = install("local", format!("{HANDSHAKE}! exit 0\n"));
    let (mut control, events) = launched(&executable);
    handshake(&mut control);
    let mut invalid: StartRequest = request(BOOT, c::Method::Start);
    invalid.tests.clear();
    assert!(matches!(
        block_on(control.start(invalid)),
        Err(ClientError::Protocol(ProtocolFault::Body { .. }))
    ));
    assert_eq!(block_on(control.stop("absent")), Err(ClientError::NotReady));
    assert_eq!(
        block_on(control.handshake(peer_info())),
        Err(ClientError::NotReady)
    );
    drop(events);
    block_on(control.shutdown()).unwrap();
    // A successful shutdown reply is the event barrier for all the preceding writes.
    check_journal(&executable, HANDSHAKE);
}

#[test]
fn diagnostic_bytes_are_separate_from_protocol_and_the_terminal_event() {
    if supervised("protocol::diagnostic_bytes_are_separate_from_protocol_and_the_terminal_event") {
        return;
    }
    let executable = install("diagnostic", "hbs-transcript 1\n? not a directive\n");
    let (control, mut events) = launched(&executable);
    let mut bytes = hbs_testkit::StreamedStderr::default();
    loop {
        match event(&mut events) {
            ClientEvent::Stderr(part) => bytes.push(&part),
            ClientEvent::StderrDropped(loss) => {
                assert!(!loss.overflowed);
                bytes.dropped(loss.bytes);
            }
            ClientEvent::Ended(EngineEnd::Transport(hbs_rpc::EndReason::StdoutClosed)) => break,
            other => panic!("{other:?}"),
        }
    }
    let expected = format!(
        "replay peer: script {}: line 2: not a `> ` or `< ` line, `! exit <code>` or `! hold`\n",
        hbs_testkit::peer::script_path(&executable).display()
    );
    assert_eq!(block_on(events.next_event()), Ok(None));
    let loss = block_on(control.final_stderr_loss()).unwrap();
    bytes.finish(loss.bytes, loss.overflowed);
    bytes.assert_bytes(expected);
}
