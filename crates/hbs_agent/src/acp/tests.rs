// Small deterministic malformed-input survey; no external generator/runtime.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use hbs_rpc::Message;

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
