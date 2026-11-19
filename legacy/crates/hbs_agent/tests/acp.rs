#![cfg(windows)]
// Test assertions and synthetic child programs intentionally fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "acp_support/peer.rs"]
mod peer;
#[path = "acp_support/mod.rs"]
mod support;

use futures::StreamExt;
use hbs_agent::acp::*;
use hbs_rpc::{EndReason, ErrorKind as TransportErrorKind};
use serde_json::{Value, json};
use support::bounded::block_on;
use support::*;

// Expectations: supplied ACP excerpts 2, 3, 4.1/4.2 and T032 decisions 1,3,6.
// https://agentclientprotocol.com/protocol/v1/initialization
// https://agentclientprotocol.com/protocol/v1/session-setup
// https://agentclientprotocol.com/protocol/v1/prompt-turn
#[test]
fn handshake_raw_fields_updates_and_all_stop_reasons() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let stops = [
            "end_turn",
            "max_tokens",
            "max_turn_requests",
            "refusal",
            "cancelled",
            "future-stop",
        ];
        let turns: Vec<Value> = stops
            .iter()
            .map(|stop| {
                json!([
                    {"send":update("agent_message_chunk")}, {"send":update("future-update")},
                    {"result":format!(r#"{{"stopReason":"{stop}","_meta":{{"a":1,"a":2}}}}"#)}
                ])
            })
            .collect();
        let mut fixture = Fixture::start(plan(json!(turns))).await;
        assert!(matches!(
            fixture.client().new_session(SessionOptions::default()),
            Err(Error {
                kind: ErrorKind::WrongPhase,
                ..
            })
        ));
        let (initialization, session) = fixture.open().await;
        assert!(
            initialization
                .response
                .raw()
                .contains("1.23000000000000009")
        );
        assert!(initialization.capabilities.get().contains(r#""x":1,"x":2"#));
        assert_eq!(initialization.auth_methods.unwrap().get(), "[]");
        assert_eq!(session.id, "synthetic-session");
        assert!(session.response.raw().contains(r#""x":1,"x":2"#));
        assert!(fixture.client().initialize().is_err());
        assert!(
            fixture
                .client()
                .new_session(SessionOptions::default())
                .is_err()
        );
        let expected = [
            StopReason::EndTurn,
            StopReason::MaxTokens,
            StopReason::MaxTurnRequests,
            StopReason::Refusal,
            StopReason::Cancelled,
            StopReason::Unknown("future-stop".into()),
        ];
        for reason in expected {
            let pending = fixture
                .client()
                .prompt(&[
                    raw(r#"{"type":"text","text":"hello","_meta":{"x":1,"x":2}}"#),
                    raw(r#"{"type":"resource_link","uri":"fixture:case","name":"case.csv"}"#),
                ])
                .unwrap();
            let (result, events) = drive_until(&mut fixture.events, pending, |seen| {
                seen.iter()
                    .filter(|event| matches!(event, Event::Update { .. }))
                    .count()
                    >= 2
            })
            .await;
            assert_eq!(result.unwrap().stop_reason, reason);
            let variants: Vec<_> = events
                .iter()
                .filter_map(|event| match event {
                    Event::Update { kind, .. } => Some(kind.clone()),
                    _ => None,
                })
                .collect();
            assert_eq!(
                variants,
                [
                    UpdateKind::Known("agent_message_chunk".into()),
                    UpdateKind::Unknown("future-update".into())
                ]
            );
        }
        let cwd = fixture.cwd.to_str().unwrap().to_owned();
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 8); // initialize + session/new + six explicit turns; no retries.
        assert_eq!(
            journal[0]["params"],
            json!({"protocolVersion":1,"clientCapabilities":{},"clientInfo":{"name":"hbstudio","version":"0.1.0"}})
        );
        assert_eq!(journal[1]["params"], json!({"cwd":cwd,"mcpServers":[]}));
        assert!(journal[2..].iter().all(|m| m["method"] == "session/prompt"));
    });
}

#[test]
fn launch_errors_are_original_and_do_not_fallback() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let cwd = std::env::current_dir().unwrap();
        for (executable, expected) in [
            (
                "synthetic.exe".into(),
                TransportErrorKind::RelativeExecutable,
            ),
            (cwd.join("synthetic.cmd"), TransportErrorKind::ScriptShim),
            (cwd.join("synthetic.bat"), TransportErrorKind::ScriptShim),
            (
                cwd.join("missing-synthetic-agent.exe"),
                TransportErrorKind::MissingExecutable,
            ),
        ] {
            let error = Client::launch(Launch {
                executable: executable.clone(),
                args: Vec::new(),
                workspace: cwd.clone(),
                environment: Vec::new(),
                confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
            })
            .await
            .err()
            .unwrap();
            let ErrorKind::Transport(error) = error.kind else {
                panic!("lost original launch error");
            };
            assert_eq!(error.kind, expected);
            assert_eq!(error.path.as_ref(), Some(&executable)); // T032 criterion 1; interface 10.
        }
    });
}

// ACP initialization 2.1: mismatch closes; error 1.3/authentication 7.3: preserve
// all errors and never authenticate. T032 decisions 6/7 and I7 no retransmission.
#[test]
fn startup_mismatch_authentication_errors_and_duplicates_close_tree() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        for case in 0..5 {
            let mut p = plan(json!([]));
            match case {
                0 => p["initialize"] = json!(r#"{"protocolVersion":2,"agentCapabilities":{}}"#),
                1 => {
                    p["initialize_error"] = json!(
                        r#"{"code":-32099,"message":"synthetic rejection","data":{"x":1,"x":2}}"#
                    )
                }
                2 => {
                    p["new_error"] = json!(
                        r#"{"code":-32000,"message":"synthetic auth required","data":{"hint":"vendor CLI"}}"#
                    )
                }
                3 => {
                    p["initialize"] = json!(
                        r#"{"protocolVersion":1,"protocol\u0056ersion":2,"agentCapabilities":{}}"#
                    )
                }
                _ => p["new"] = json!(r#"{"modes":{}}"#),
            }
            let mut fixture = Fixture::start(p).await;
            let pending = fixture.client().initialize().unwrap();
            let initialized = drive(&mut fixture.events, pending).await.0;
            let error = if case == 2 || case == 4 {
                initialized.unwrap();
                let pending = fixture
                    .client()
                    .new_session(SessionOptions::default())
                    .unwrap();
                drive(&mut fixture.events, pending).await.0.unwrap_err()
            } else {
                initialized.unwrap_err()
            };
            match case {
                0 => assert!(matches!(error.kind, ErrorKind::VersionMismatch { .. })),
                1 => assert!(matches!(
                    error.kind,
                    ErrorKind::Rejected {
                        authentication_required: false,
                        operation: Operation::Initialize
                    }
                )),
                2 => assert!(matches!(
                    error.kind,
                    ErrorKind::Rejected {
                        authentication_required: true,
                        operation: Operation::NewSession
                    }
                )),
                3 => assert!(matches!(
                    error.kind,
                    ErrorKind::Invalid(Invalid {
                        kind: InvalidKind::DuplicateKey { .. },
                        ..
                    })
                )),
                _ => assert!(matches!(
                    error.kind,
                    ErrorKind::Invalid(Invalid {
                        kind: InvalidKind::MissingField,
                        ..
                    })
                )),
            }
            assert!(error.message.is_some());
            assert!(error.cleanup.as_ref().unwrap().is_ok());
            assert!(fixture.client().initialize().is_err());
            assert!(
                fixture
                    .client()
                    .new_session(SessionOptions::default())
                    .is_err()
            );
            assert!(fixture.client().prompt(&text_prompt()).is_err());
            assert_eq!(
                journal(&fixture.cwd).len(),
                if case == 2 || case == 4 { 2 } else { 1 }
            );
        }
    });
}

// ACP content baseline (2.2) and content fields:
// https://agentclientprotocol.com/protocol/v1/content ; T032 criterion 4.
#[test]
fn unsupported_content_busy_turn_and_late_decisions_never_send() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut fixture = Fixture::start(plan(json!([[{"send":permission("decision", "edit", &[], true)}, {"receive":1}, {"result":r#"{"stopReason":"end_turn"}"#}]]))).await;
        fixture.open().await;
        for content in [
            r#"{"type":"image","data":"AA==","mimeType":"image/png"}"#,
            r#"{"type":"audio"}"#,
            r#"{"type":"resource","resource":{}}"#,
            r#"{"type":"text"}"#,
            r#"{"type":"resource_link","uri":"fixture:case"}"#,
        ] {
            assert!(matches!(
                fixture.client().prompt(&[raw(content)]),
                Err(Error {
                    kind: ErrorKind::InvalidPrompt { .. },
                    ..
                })
            ));
        }
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (permission, resolution) = next_permission(&mut fixture.events).await;
        assert!(matches!(resolution, Resolution::AwaitingDecision));
        assert_eq!(permission.kind.as_deref(), Some("edit"));
        assert_eq!(permission.title.as_deref(), Some("Agent supplied title"));
        assert!(matches!(
            fixture.client().prompt(&text_prompt()),
            Err(Error {
                kind: ErrorKind::TurnInProgress,
                ..
            })
        ));
        for option in ["always", "never", "future", "missing"] {
            assert!(matches!(
                fixture
                    .client()
                    .decide(permission.token, Decision::Select(option.into())),
                Err(Error {
                    kind: ErrorKind::OptionNotSelectable,
                    ..
                })
            ));
        }
        let decision = fixture
            .client()
            .decide(permission.token, Decision::Select("yes".into()))
            .unwrap()
            .await;
        assert!(matches!(
            decision,
            DecisionResult::Replied(PermissionReply {
                written: Ok(()),
                ..
            })
        ));
        assert!(matches!(
            fixture.client().decide(permission.token, Decision::Reject),
            Err(Error {
                kind: ErrorKind::PermissionNotPending,
                ..
            })
        ));
        drive(&mut fixture.events, turn).await.0.unwrap();
        assert!(
            fixture
                .client()
                .decide(permission.token, Decision::Select("yes".into()))
                .is_err()
        );
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 4);
        assert_eq!(
            journal[3]["result"],
            json!({"outcome":{"outcome":"selected","optionId":"yes"}})
        );
    });
}

// T032 decision 4, interfaces.md 4.9 L134; ACP tool-calls 5.1 (advisory).
#[test]
fn fixed_policy_denies_execute_outside_and_relative_paths_once() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut fixture = Fixture::start(plan(json!([[{"send":permission("shell", "execute", &[], true)}, {"receive":1},
            {"send":permission("outside", "edit", &[r"C:\fictional\outside.csv".into()], true)}, {"receive":1},
            {"send":permission("relative", "edit", &["case.csv".into()], true)}, {"receive":1},
            {"result":r#"{"stopReason":"end_turn"}"#}]]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, events) = drive_until(&mut fixture.events, turn, |seen| {
            seen.iter()
                .filter(|event| matches!(event, Event::Permission { .. }))
                .count()
                >= 3
        })
        .await;
        result.unwrap();
        let reasons: Vec<_> = events
            .into_iter()
            .filter_map(|e| match e {
                Event::Permission {
                    resolution: Resolution::Rejected { reason, reply },
                    ..
                } => {
                    assert!(reply.written.is_ok());
                    Some(reason)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            reasons,
            [
                Denial::Execute,
                Denial::OutsideWorkspace,
                Denial::OutsideWorkspace
            ]
        );
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 6);
        for reply in &journal[3..] {
            assert_eq!(
                reply["result"],
                json!({"outcome":{"outcome":"selected","optionId":"no"}})
            );
        }
    });
}

// ACP cancellation 4.3: one notification, every pending permission cancelled,
// later updates accepted, and prompt response remains the turn result.
#[test]
fn cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut fixture = Fixture::start(plan(json!([[{"send":permission("p1", "edit", &[], true)}, {"send":permission("p2", "read", &[], true)}, {"receive":3},
            {"send":update("tool_call_update")}, {"send":permission("p3", "read", &[], true)}, {"receive":1},
            {"result":r#"{"stopReason":"cancelled"}"#}]]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (first, _) = next_permission(&mut fixture.events).await;
        next_permission(&mut fixture.events).await;
        // p3 waits for Events to send its reply before the peer can finish.
        // Thus the duplicate check is about an active turn, not writer speed.
        let cancellation = fixture.client().cancel().unwrap();
        assert!(matches!(
            fixture.client().cancel(),
            Err(Error {
                kind: ErrorKind::AlreadyCancelled,
                ..
            })
        ));
        let cancellation = cancellation.await;
        assert!(cancellation.notification.is_ok());
        assert_eq!(cancellation.permissions.len(), 2);
        assert!(
            cancellation
                .permissions
                .iter()
                .all(|r| r.outcome == PermissionOutcome::Cancelled && r.written.is_ok())
        );
        assert!(
            fixture
                .client()
                .decide(first.token, Decision::Select("yes".into()))
                .is_err()
        );
        let (result, events) = drive_until(&mut fixture.events, turn, |seen| {
            seen.iter()
                .any(|event| matches!(event, Event::Update { .. }))
                && seen
                    .iter()
                    .any(|event| matches!(event, Event::Permission { .. }))
        })
        .await;
        assert_eq!(result.unwrap().stop_reason, StopReason::Cancelled);
        assert!(events.iter().any(|e| matches!(e, Event::Update { .. })));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Permission {
                resolution: Resolution::TurnCancelled(_),
                ..
            }
        )));
        assert!(fixture.client().end_reason().is_none());
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 7);
        assert_eq!(
            journal
                .iter()
                .filter(|m| m["method"] == "session/cancel")
                .count(),
            1
        );
        for id in ["p1", "p2", "p3"] {
            let replies: Vec<_> = journal.iter().filter(|m| m["id"] == id).collect();
            assert_eq!(replies.len(), 1);
            assert_eq!(
                replies[0]["result"],
                json!({"outcome":{"outcome":"cancelled"}})
            );
        }
    });
}

#[test]
fn missing_reject_once_cancels_for_policy_and_caller_denial() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        for automatic in [true, false] {
            let kind = if automatic { "execute" } else { "edit" };
            let mut fixture = Fixture::start(plan(json!([[{"send":permission("no-reject", kind, &[], false)}, {"receive":2}, {"send":update("tool_call_update")}, {"result":r#"{"stopReason":"cancelled"}"#}]]))).await;
            fixture.open().await;
            let turn = fixture.client().prompt(&text_prompt()).unwrap();
            let (permission, resolution) = next_permission(&mut fixture.events).await;
            if automatic {
                assert!(matches!(
                    resolution,
                    Resolution::NoRejectOption {
                        reason: Some(Denial::Execute),
                        cancellation: Cancellation {
                            notification: Ok(()),
                            ..
                        }
                    }
                ));
            } else {
                assert!(matches!(resolution, Resolution::AwaitingDecision));
                let decision = fixture
                    .client()
                    .decide(permission.token, Decision::Reject)
                    .unwrap()
                    .await;
                assert!(matches!(
                    decision,
                    DecisionResult::NoRejectOption(Cancellation {
                        notification: Ok(()),
                        ..
                    })
                ));
            }
            assert_eq!(
                drive(&mut fixture.events, turn)
                    .await
                    .0
                    .unwrap()
                    .stop_reason,
                StopReason::Cancelled
            );
            let journal = fixture.finish().await;
            assert_eq!(journal.len(), 5);
            assert_eq!(journal[3]["method"], "session/cancel");
            assert_eq!(
                journal[4]["result"],
                json!({"outcome":{"outcome":"cancelled"}})
            );
        }
    });
}

// ACP error 1.3, extensibility 7.1; T032 decision 1 and criteria 11-13.
#[test]
fn unsupported_requests_reply_once_unknown_notifications_never_reply() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let methods = [
            "fs/read_text_file",
            "fs/write_text_file",
            "terminal/create",
            "terminal/output",
            "terminal/release",
            "terminal/wait_for_exit",
            "terminal/kill",
            "elicitation/create",
            "_future/request",
        ];
        let mut script = Vec::new();
        for (id, method) in methods.iter().enumerate() {
            script.push(json!({"send":json!({"jsonrpc":"2.0","id":id,"method":method,"params":{"path":"synthetic-file-never-read","content":"never-written"}}).to_string()}));
            script.push(json!({"receive":1}));
        }
        script.push(
            json!({"send":r#"{"jsonrpc":"2.0","method":"_future/notice","params":{"x":1,"x":2}}"#}),
        );
        script.push(json!({"result":r#"{"stopReason":"end_turn"}"#}));
        let mut fixture = Fixture::start(plan(json!([script]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, events) = drive_until(&mut fixture.events, turn, |seen| {
            seen.iter()
                .filter(|event| matches!(event, Event::UnsupportedRequest { .. }))
                .count()
                >= methods.len()
                && seen
                    .iter()
                    .any(|event| matches!(event, Event::UnknownNotification(_)))
        })
        .await;
        result.unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(
                    e,
                    Event::UnsupportedRequest {
                        written: Ok(()),
                        ..
                    }
                ))
                .count(),
            methods.len()
        );
        assert!(events.iter().any(
            |e| matches!(e, Event::UnknownNotification(m) if m.raw().contains(r#""x":1,"x":2"#))
        ));
        assert!(!fixture.cwd.join("synthetic-file-never-read").exists());
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 3 + methods.len());
        assert!(journal[3..].iter().all(|m| m["error"]["code"] == -32601));
    });
}

// T032 criterion 14 / FB-9: only objects whose keys we read are inspected.
#[test]
fn malformed_updates_permissions_and_response_keep_raw_and_connection() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut p = permission("duplicate", "edit", &[], true);
        p = p.replace(r#""kind":"edit""#, r#""kind":"edit","k\u0069nd":"execute""#);
        let mut opaque = permission("opaque", "execute", &[], true);
        opaque = opaque.replace(r#""opaque":true"#, r#""opaque":1,"opaque":2"#);
        let script = json!([
            {"send":r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"synthetic-session","update":{"sessionUpdate":"plan","session\u0055pdate":"future"}}}"#},
            {"send":r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"another-session","update":{"sessionUpdate":"plan"}}}"#},
            {"send":r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"synthetic-session"}}"#},
            {"send":p}, {"receive":1}, {"send":opaque}, {"receive":1},
            {"send":update("plan")}, {"result":r#"{"stopReason":"end_turn","stop\u0052eason":"cancelled"}"#}
        ]);
        let mut fixture = Fixture::start(plan(
            json!([script, [{"result":r#"{"stopReason":"end_turn"}"#}]]),
        ))
        .await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, events) = drive_until(&mut fixture.events, turn, |seen| {
            seen.iter()
                .filter(|event| matches!(event, Event::InvalidMessage { .. }))
                .count()
                >= 3
                && seen
                    .iter()
                    .any(|event| matches!(event, Event::ForeignSession { .. }))
                && seen
                    .iter()
                    .any(|event| matches!(event, Event::Permission { .. }))
                && seen
                    .iter()
                    .any(|event| matches!(event, Event::Update { .. }))
        })
        .await;
        let error = result.unwrap_err();
        assert!(matches!(
            error.kind,
            ErrorKind::Invalid(Invalid {
                kind: InvalidKind::DuplicateKey { .. },
                ..
            })
        ));
        assert!(error.message.unwrap().raw().contains("stop\\u0052eason"));
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::InvalidMessage { .. }))
                .count(),
            3
        );
        assert!(events.iter().any(
            |e| matches!(e, Event::ForeignSession { received, .. } if received == "another-session")
        ));
        assert!(events.iter().any(|e| matches!(e, Event::Permission { permission, resolution: Resolution::Rejected { .. } } if permission.request.raw().contains(r#""opaque":1,"opaque":2"#))));
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        drive(&mut fixture.events, turn).await.0.unwrap();
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 6);
        assert_eq!(journal[3]["error"]["code"], -32602);
    });
}

#[test]
fn response_loss_is_not_normal_stop_and_preserves_process_exit() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut fixture = Fixture::start(plan(
            json!([[{"send":update("agent_message_chunk")}, {"exit":7}]]),
        ))
        .await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, events) = drive_until(&mut fixture.events, turn, |seen| {
            seen.iter()
                .any(|event| matches!(event, Event::Update { .. }))
        })
        .await;
        let error = result.unwrap_err();
        assert!(matches!(
            error.kind,
            ErrorKind::NoResponse(ref reason) if **reason == EndReason::StdoutClosed
        ));
        assert_eq!(error.cleanup.unwrap().unwrap().code, Some(7)); // interface 10 exit; no guessed stopReason.
        assert!(events.iter().any(|e| matches!(e, Event::Update { .. })));
        assert_eq!(journal(&fixture.cwd).len(), 3);
    });
}

// ACP cancel does not end processes (excerpt 4.3, T003 observation); interface
// 4.9 L138 + T032 criterion 10 require explicit OwnedTree cleanup.
#[test]
fn close_reaps_descendant_and_does_not_touch_another_session() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut unrelated =
            Fixture::start(plan(json!([[{"result":r#"{"stopReason":"end_turn"}"#}]]))).await;
        unrelated.open().await;
        let mut fixture = Fixture::start(plan(json!([[{"descendant":true}, {"send":permission("wait", "edit", &[], true)}, {"receive":2}, {"result":r#"{"stopReason":"cancelled"}"#}]]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let child = loop {
            if let Event::UnknownNotification(message) = fixture.events.next().await.unwrap() {
                let value: Value = serde_json::from_str(message.raw()).unwrap();
                if value["method"] == "_fixture/descendant" {
                    break Process::open(value["params"]["pid"].as_u64().unwrap() as u32);
                }
            }
        };
        next_permission(&mut fixture.events).await;
        fixture.client().cancel().unwrap().await;
        drive(&mut fixture.events, turn).await.0.unwrap();
        assert!(!child.ended());
        fixture.finish().await;
        assert!(child.ended());
        let turn = unrelated.client().prompt(&text_prompt()).unwrap();
        assert_eq!(
            drive(&mut unrelated.events, turn)
                .await
                .0
                .unwrap()
                .stop_reason,
            StopReason::EndTurn
        );
        unrelated.finish().await;
    });
}

#[test]
fn pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let request = permission("reused", "edit", &[], true);
        let mut fixture = Fixture::start(plan(json!([
            [{"send":request}, {"send":request}, {"receive":1}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"send":request}, {"receive":1}, {"result":r#"{"stopReason":"end_turn"}"#}],
            [{"send":permission("late", "edit", &[], true)},
             {"send":r#"{"jsonrpc":"2.0","id":"barrier","method":"_fixture/barrier"}"#},
             {"receive":1}, {"result":r#"{"stopReason":"end_turn"}"#}]
        ]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (first, _) = next_permission(&mut fixture.events).await;
        assert!(matches!(
            fixture.events.next().await.unwrap(),
            Event::DuplicateRequest(_)
        ));
        fixture
            .client()
            .decide(first.token, Decision::Reject)
            .unwrap()
            .await;
        drive(&mut fixture.events, turn).await.0.unwrap();
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (second, _) = next_permission(&mut fixture.events).await;
        assert_ne!(first.token, second.token);
        assert!(
            fixture
                .client()
                .decide(first.token, Decision::Select("yes".into()))
                .is_err()
        );
        fixture
            .client()
            .decide(second.token, Decision::Select("yes".into()))
            .unwrap()
            .await;
        drive(&mut fixture.events, turn).await.0.unwrap();
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (late, _) = next_permission(&mut fixture.events).await;
        drive(&mut fixture.events, turn).await.0.unwrap();
        assert!(
            fixture
                .client()
                .decide(late.token, Decision::Select("yes".into()))
                .is_err()
        );
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 8);
        assert_eq!(journal.iter().filter(|m| m["id"] == "reused").count(), 2);
        assert_eq!(journal.iter().filter(|m| m["id"] == "late").count(), 0);
    });
}

#[test]
fn pending_permission_bound_denies_overflow_and_cancels_the_rest() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut script = Vec::new();
        for n in 0..=MAX_PENDING_PERMISSIONS {
            script.push(json!({"send":permission(&format!("pending-{n}"), "edit", &[], true)}));
        }
        script.push(json!({"receive":1}));
        script.push(json!({"receive":MAX_PENDING_PERMISSIONS + 1}));
        script.push(json!({"result":r#"{"stopReason":"cancelled"}"#}));
        let mut fixture = Fixture::start(plan(json!([script]))).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        for _ in 0..MAX_PENDING_PERMISSIONS {
            let (_, resolution) = next_permission(&mut fixture.events).await;
            assert!(matches!(resolution, Resolution::AwaitingDecision));
        }
        let (_, resolution) = next_permission(&mut fixture.events).await;
        assert!(matches!(
            resolution,
            Resolution::Rejected {
                reason: Denial::PendingLimit,
                ..
            }
        ));
        let cancelled = fixture.client().cancel().unwrap().await;
        assert_eq!(cancelled.permissions.len(), MAX_PENDING_PERMISSIONS);
        assert!(cancelled.permissions.iter().all(|p| p.written.is_ok()));
        assert_eq!(
            drive(&mut fixture.events, turn)
                .await
                .0
                .unwrap()
                .stop_reason,
            StopReason::Cancelled
        );
        let journal = fixture.finish().await;
        assert_eq!(journal.len(), 3 + MAX_PENDING_PERMISSIONS + 2);
    });
}

#[test]
fn updates_after_session_response_do_not_depend_on_future_poll_order() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut p = plan(json!([]));
        p["new_updates"] = json!([update("available_commands_update")]);
        let mut fixture = Fixture::start(p).await;
        let pending = fixture.client().initialize().unwrap();
        drive(&mut fixture.events, pending).await.0.unwrap();
        let pending = fixture
            .client()
            .new_session(SessionOptions::default())
            .unwrap();
        // ACP 4.1 explicitly permits idle updates after session creation.
        // Do not poll session/new's future until the update has been classified.
        loop {
            match fixture.events.next().await.unwrap() {
                Event::Update { kind, .. } => {
                    assert_eq!(kind, UpdateKind::Known("available_commands_update".into()));
                    break;
                }
                Event::Transport(_) => {}
                other => panic!("wrong classification: {other:?}"),
            }
        }
        pending.await.unwrap();
        assert_eq!(fixture.finish().await.len(), 2);
    });
}

#[test]
fn launch_requires_confirmation_before_any_process_validation() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        // T046 decision 11 / ADR 0012: no remembered or implicit confirmation.
        let error = Client::launch(Launch {
            executable: "never-launched.exe".into(),
            args: Vec::new(),
            workspace: bounded::directory("not-confirmed"),
            environment: Vec::new(),
            confirmation: None,
        })
        .await
        .err()
        .unwrap();
        assert!(matches!(error.kind, ErrorKind::LaunchNotConfirmed));
        assert!(error.cleanup.is_none());
    });
}

#[test]
fn session_options_and_environment_preserve_caller_values_without_defaults() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        for supplied in [false, true] {
            let environment = if supplied {
                vec![(
                    "HBS_SYNTHETIC_LAUNCH_VALUE".into(),
                    "synthetic value 한글".into(),
                )]
            } else {
                Vec::new()
            };
            let mut fixture = Fixture::start_with(
                |_| {
                    let mut p = plan(json!([]));
                    p["observe_env"] = json!(["HBS_SYNTHETIC_LAUNCH_VALUE"]);
                    p
                },
                environment,
            )
            .await;
            let pending = fixture.client().initialize().unwrap();
            drive(&mut fixture.events, pending).await.0.unwrap();
            let command = fixture.cwd.join("synthetic-knowledge.exe");
            let args = vec![
                "--snapshot".into(),
                fixture.cwd.join("synthetic snapshot.json").into_os_string(),
            ];
            let meta = r#"{"synthetic":{"x":1,"x":2},"number":1.23000000000000009}"#;
            let options = if supplied {
                SessionOptions {
                    mcp_servers: vec![StdioMcpServer {
                        name: "synthetic-knowledge".into(),
                        command: command.clone(),
                        args: args.clone(),
                        env: Vec::new(),
                    }],
                    meta: Some(raw(meta)),
                }
            } else {
                SessionOptions::default()
            };
            let pending = fixture.client().new_session(options).unwrap();
            drive(&mut fixture.events, pending).await.0.unwrap();
            assert!(fixture.client().is_usable());
            assert!(!fixture.client().is_cancelled());
            let journal = fixture.finish().await;
            let text = std::fs::read_to_string(fixture.cwd.join("received.jsonl")).unwrap();
            let observed: Value = serde_json::from_slice(
                &std::fs::read(fixture.cwd.join("environment.json")).unwrap(),
            )
            .unwrap();
            // T046 decision 12, ACP excerpt 3.2: pass opaque caller values only.
            if supplied {
                assert!(text.contains(meta));
                assert_eq!(
                    journal[1]["params"]["mcpServers"],
                    json!([{"name":"synthetic-knowledge","command":command,"args":args.iter().map(|a| a.to_str().unwrap()).collect::<Vec<_>>(),"env":[]}])
                );
                assert_eq!(
                    observed["HBS_SYNTHETIC_LAUNCH_VALUE"],
                    "synthetic value 한글"
                );
            } else {
                assert!(journal[1]["params"].get("_meta").is_none());
                assert_eq!(journal[1]["params"]["mcpServers"], json!([]));
                assert_eq!(observed["HBS_SYNTHETIC_LAUNCH_VALUE"], Value::Null);
            }
            assert_eq!(journal[0]["params"]["clientCapabilities"], json!({}));
        }
    });
}

#[test]
fn permission_between_turns_gets_one_rpc_error_and_no_cancellation() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let mut fixture = Fixture::start(plan(json!([
            [{"result":r#"{"stopReason":"end_turn"}"#},
             {"send":permission("idle", "edit", &[], true)}, {"receive":1},
             {"send":r#"{"jsonrpc":"2.0","method":"_fixture/idle-received"}"#}],
            [{"result":r#"{"stopReason":"end_turn"}"#}]
        ])))
        .await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, mut seen) = drive(&mut fixture.events, turn).await;
        result.unwrap();
        loop {
            if seen.iter().any(|event| matches!(event, Event::UnknownNotification(message) if message.raw().contains("_fixture/idle-received"))) { break; }
            seen.push(fixture.events.next().await.unwrap());
        }
        // T046 decision 3, ACP 4.3: idle is a protocol failure, not cancelled.
        assert_eq!(
            seen.iter()
                .filter(|event| matches!(
                    event,
                    Event::InactivePermission {
                        written: Ok(()),
                        ..
                    }
                ))
                .count(),
            1
        );
        assert!(!fixture.client().is_cancelled());
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        drive(&mut fixture.events, turn).await.0.unwrap();
        let journal = fixture.finish().await;
        let replies: Vec<_> = journal.iter().filter(|m| m["id"] == "idle").collect();
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0]["error"]["code"], -32600);
        assert!(
            replies[0]["error"]["message"]
                .as_str()
                .unwrap()
                .contains("active prompt turn")
        );
        assert!(replies[0].get("result").is_none());
        assert!(journal.iter().all(|m| m["method"] != "session/cancel"));
    });
}

#[test]
fn device_name_components_are_denied_without_caller_decision() {
    let _serial = serial();
    if bounded::supervise("acp-tests") {
        return;
    }
    block_on(async {
        let names = [r"NUL", r"sub\nul", r"COM1", r"CON.txt"];
        let mut fixture = Fixture::start_with(|cwd| {
            let mut script = Vec::new();
            for name in names {
                script.push(json!({"send":permission(name, "edit", &[cwd.join(name).to_str().unwrap().to_owned()], true)}));
                script.push(json!({"receive":1}));
            }
            script.push(json!({"result":r#"{"stopReason":"end_turn"}"#}));
            plan(json!([script]))
        }, Vec::new()).await;
        fixture.open().await;
        let turn = fixture.client().prompt(&text_prompt()).unwrap();
        let (result, mut seen) = drive(&mut fixture.events, turn).await;
        result.unwrap();
        while seen
            .iter()
            .filter(|event| matches!(event, Event::Permission { .. }))
            .count()
            < names.len()
        {
            seen.push(fixture.events.next().await.unwrap());
        }
        // T046 decision 7 / T032 review F1. The strings are never opened.
        for event in seen {
            if let Event::Permission { resolution, .. } = event {
                assert!(matches!(
                    resolution,
                    Resolution::Rejected {
                        reason: Denial::OutsideWorkspace,
                        reply: PermissionReply {
                            written: Ok(()),
                            ..
                        }
                    }
                ));
            }
        }
        let journal = fixture.finish().await;
        for name in names {
            let replies: Vec<_> = journal.iter().filter(|m| m["id"] == name).collect();
            assert_eq!(replies.len(), 1);
            assert_eq!(
                replies[0]["result"],
                json!({"outcome":{"outcome":"selected","optionId":"no"}})
            );
        }
    });
}
