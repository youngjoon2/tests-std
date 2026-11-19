// Deterministic malformed-input survey and in-flight request boundary.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use hbs_rpc as test_rpc;
use hbs_rpc::Message;
#[path = "../../../hbs_rpc/tests/support/bounded.rs"]
mod bounded;

#[test]
fn duplicate_cancellation_depends_on_response_state_not_caller_polling() {
    // Interface 9: AlreadyCancelled belongs to an active turn. Completion is
    // observed from the shared response even if the caller has not polled it.
    let (complete, response_receiver) = futures::channel::oneshot::channel();
    let pending_response = async move { response_receiver.await.unwrap() }
        .boxed()
        .shared();
    let caller_response = pending_response.clone();
    let mut client = Client {
        state: Arc::new(Mutex::new(State {
            connection: None, // Both rejection paths must stop before any IO.
            phase: Phase::Ready,
            workspace: "synthetic-workspace".into(),
            session: None,
            opening_response: None,
            active: Some(Active {
                response: pending_response,
                cancelled: true,
            }),
            turn_cancelled: true,
            permissions: BTreeMap::new(),
            peer_ids: BTreeMap::new(),
            next_token: 1,
        })),
        pid: 0,
    };
    assert!(matches!(
        client.cancel(),
        Err(Error {
            kind: ErrorKind::AlreadyCancelled,
            ..
        })
    ));
    complete
        .send(Ok(response(r#"{"stopReason":"cancelled"}"#)))
        .unwrap();
    assert!(matches!(
        client.cancel(),
        Err(Error {
            kind: ErrorKind::WrongPhase,
            ..
        })
    ));
    assert!(client.is_cancelled());
    assert_eq!(
        wire::turn(caller_response.now_or_never().unwrap().unwrap())
            .unwrap()
            .stop_reason,
        StopReason::Cancelled
    );
}

#[test]
fn sixteen_inflight_peer_requests_are_accepted_but_seventeenth_closes_input() {
    if bounded::supervise("acp-tests") {
        return;
    }
    bounded::block_on(async {
        use futures::StreamExt;
        let (mut client, mut events) = Client::launch(Launch {
            executable: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "acp::tests::request_limit_peer",
                "--nocapture",
                "--quiet",
            ]
            .map(Into::into)
            .into(),
            workspace: bounded::directory("request-limit"),
            environment: Vec::new(),
            confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
        })
        .await
        .unwrap();
        // hbs_agent interface, permission section: 16 *in-flight* requests,
        // independent of the eight undecided permissions. Model the first 15
        // uncompleted writes explicitly, avoiding nondeterministic pipe filling
        // and relying on neither writer speed nor large input/sleep.
        assert_eq!(MAX_PEER_REQUESTS, 16);
        {
            let mut state = lock(&client.state);
            state.phase = Phase::Ready;
            state.session = Some(SessionInfo {
                id: "s".into(),
                response: response(r#"{"sessionId":"s"}"#),
            });
            state.active = Some(Active {
                response: futures::future::pending().boxed().shared(),
                cancelled: false,
            });
            for id in 1..16 {
                state.peer_ids.insert(
                    Id::Number(id.to_string()),
                    Some(futures::future::pending().boxed().shared()),
                );
            }
            state
                .connection()
                .unwrap()
                .notify("fixture/go", None)
                .unwrap();
        }
        loop {
            if let Event::Permission {
                permission,
                resolution,
            } = events.next().await.unwrap()
            {
                assert_eq!(permission.request.field("id").unwrap().get(), "16");
                assert!(matches!(resolution, Resolution::AwaitingDecision));
                break;
            }
        }
        assert_eq!(lock(&client.state).peer_ids.len(), 16);
        assert!(matches!(lock(&client.state).phase, Phase::Ready));
        let overflow = events.next().await.unwrap();
        assert!(
            matches!(overflow, Event::RequestLimit(ref m) if m.field("id").unwrap().get() == "17"),
            "{overflow:?}"
        );
        assert_eq!(lock(&client.state).peer_ids.len(), 16);
        assert!(matches!(lock(&client.state).phase, Phase::Failed));
        assert!(matches!(
            client.prompt(&[]),
            Err(Error {
                kind: ErrorKind::WrongPhase,
                ..
            })
        ));
        // Check the actual transport writer, not only the ACP phase gate.
        assert!(matches!(
            lock(&client.state)
                .connection()
                .unwrap()
                .notify("fixture/probe", None),
            Err(hbs_rpc::Error {
                kind: hbs_rpc::ErrorKind::Closed,
                ..
            })
        ));
        // EOF must be visible to the peer before explicit client cleanup.
        loop {
            if let Event::UnknownNotification(message) = events.next().await.unwrap()
                && message.field("method").unwrap().get() == "\"fixture/eof\""
            {
                break;
            }
        }
        let mut connection = lock(&client.state).connection.take().unwrap();
        assert_eq!(connection.wait().await.unwrap().code, Some(0));
        connection.terminate().await.unwrap();
    });
}

#[test]
fn request_limit_peer() {
    use std::io::{BufRead, Write};
    // No new env variable: only the exact supervised fixture invocation reads.
    if !std::env::args().any(|arg| arg == "acp::tests::request_limit_peer") {
        return;
    }
    let mut input = std::io::stdin().lock();
    let mut line = String::new();
    assert_ne!(input.read_line(&mut line).unwrap(), 0);
    for id in [16, 17] {
        println!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"session/request_permission","params":{{"sessionId":"s","toolCall":{{"toolCallId":"synthetic","kind":"edit","locations":[]}},"options":[{{"optionId":"yes","name":"Once","kind":"allow_once"}}]}}}}"#
        );
    }
    std::io::stdout().flush().unwrap();
    line.clear();
    assert_eq!(input.read_line(&mut line).unwrap(), 0);
    println!(r#"{{"jsonrpc":"2.0","method":"fixture/eof"}}"#);
    std::io::stdout().flush().unwrap();
    std::process::exit(0);
}

fn response(body: &str) -> Message {
    Message::parse(format!(r#"{{"jsonrpc":"2.0","id":1,"result":{body}}}"#).as_bytes()).unwrap()
}
fn request(body: &str) -> Message {
    Message::parse(
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session/request_permission","params":{body}}}"#
        )
        .as_bytes(),
    )
    .unwrap()
}
#[test]
fn every_interpreted_object_rejects_decoded_duplicate_keys() {
    // T032 criterion 14, FB-9; object_fields is the sole duplicate-key reader.
    for body in [
        r#"{"protocolVersion":1,"protocol\u0056ersion":2,"agentCapabilities":{}}"#,
        r#"{"protocolVersion":1,"agentCapabilities":{},"future":1,"future":2}"#,
    ] {
        assert!(matches!(
            wire::initialization(response(body)),
            Err(Error {
                kind: ErrorKind::Invalid(Invalid {
                    kind: InvalidKind::DuplicateKey { .. },
                    ..
                }),
                ..
            })
        ));
    }
    let base = r#"{"sessionId":"s","toolCall":{"toolCallId":"t","kind":"edit","locations":[{"path":"relative"}]},"options":[{"optionId":"a","name":"once","kind":"allow_once"}]}"#;
    for body in [
        base.replace(r#""sessionId":"s""#, r#""sessionId":"s","sessionId":"x""#),
        base.replace(r#""kind":"edit""#, r#""kind":"edit","kind":"execute""#),
        base.replace(
            r#""path":"relative""#,
            r#""path":"relative","p\u0061th":"other""#,
        ),
        base.replace(r#""optionId":"a""#, r#""optionId":"a","optionId":"b""#),
    ] {
        assert!(matches!(
            wire::permission(&request(&body), PermissionToken(1)),
            Err(Invalid {
                kind: InvalidKind::DuplicateKey { .. },
                ..
            })
        ));
    }
    let opaque = base.replace(
        r#""toolCallId":"t""#,
        r#""toolCallId":"t","rawInput":{"x":1,"x":2},"_meta":{"y":1,"y":2}"#,
    );
    assert!(wire::permission(&request(&opaque), PermissionToken(1)).is_ok());
    assert!(wire::session(response(r#"{"sessionId":"s","extension":{"x":1,"x":2}}"#)).is_ok());
}

#[test]
fn all_fourteen_updates_are_known_future_variants_are_not_errors() {
    // ACP v1 prompt-turn, excerpt 4.1; interfaces.md 4.9 L136.
    for kind in [
        "user_message_chunk",
        "agent_message_chunk",
        "agent_thought_chunk",
        "tool_call",
        "tool_call_update",
        "plan",
        "available_commands_update",
        "current_mode_update",
        "config_option_update",
        "session_info_update",
        "usage_update",
        "notice",
        "compaction_update",
        "compaction_summary_chunk",
    ] {
        let message = request(&format!(
            r#"{{"sessionId":"s","update":{{"sessionUpdate":"{kind}"}}}}"#
        ));
        assert_eq!(
            wire::update(&message).unwrap(),
            UpdateKind::Known(kind.into())
        );
    }
    assert_eq!(
        wire::update(&request(
            r#"{"sessionId":"s","update":{"sessionUpdate":"future","x":{"x":1,"x":2}}}"#
        ))
        .unwrap(),
        UpdateKind::Unknown("future".into())
    );
}

#[test]
fn small_malformed_bytes_and_field_permutations_do_not_panic() {
    // T032 criterion 15 / ER-5. Every byte value, small reversed/truncated
    // messages, missing/wrong-typed fields and unrelated message shapes.
    for byte in 0..=255u8 {
        let _ = Message::parse(&[byte]);
        let _ = Message::parse(&[b'{', byte, b'}']);
    }
    let values = [
        "null",
        "false",
        "0",
        "-1",
        "[]",
        "{}",
        r#""text""#,
        r#"{"x":1,"x":2}"#,
    ];
    for value in values {
        for template in [
            format!(r#"{{"protocolVersion":{value},"agentCapabilities":{{}}}}"#),
            format!(r#"{{"sessionId":{value}}}"#),
            format!(r#"{{"stopReason":{value}}}"#),
        ] {
            let message = response(&template);
            let _ = wire::initialization(message.clone());
            let _ = wire::session(message.clone());
            let _ = wire::turn(message);
        }
        for key in ["sessionId", "toolCall", "options", "update"] {
            let message = request(&format!(r#"{{"{key}":{value}}}"#));
            let _ = wire::session_id(&message);
            let _ = wire::permission(&message, PermissionToken(1));
            let _ = wire::update(&message);
        }
    }
    let message = response(r#"{"stopReason":"end_turn"}"#);
    for end in 0..message.raw().len() {
        assert!(Message::parse(&message.raw().as_bytes()[..end]).is_err());
    }
}
