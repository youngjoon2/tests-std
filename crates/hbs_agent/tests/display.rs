// Test setup intentionally fails on malformed fabricated inputs.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hbs_agent::acp::*;
use std::sync::Arc;

fn decode(update: &str) -> DisplayEvent {
    let json = format!(
        r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"fake","update":{update}}}}}"#
    );
    let event = ReplayDecoder::new("fake".into()).event(&json).unwrap();
    let display = DisplayEvent::decode(Arc::new(event));
    let raw = match display.event.as_ref() {
        Event::Update { message, .. } | Event::InvalidMessage { message, .. } => message,
        other => panic!("{other:?}"),
    };
    assert_eq!(raw.raw(), json);
    display
}
#[test]
fn chunks_and_all_known_raw_variants_preserve_payloads() {
    // ACP excerpt 4.1: all fourteen known variants, with optional messageId.
    for (kind, speaker) in [
        ("user_message_chunk", Speaker::User),
        ("agent_message_chunk", Speaker::Agent),
        ("agent_thought_chunk", Speaker::Thought),
    ] {
        let display = decode(&format!(
            r#"{{"sessionUpdate":"{kind}","messageId":"m","content":{{"type":"text","text":" 가\n나 "}}}}"#
        ));
        assert!(
            matches!(display.content, DisplayContent::Chunk(MessageChunk { speaker: s, message_id: Some(id), content: ContentBlock::Text(text) }) if s == speaker && id == "m" && text == " 가\n나 ")
        );
    }
    for kind in [
        "available_commands_update",
        "current_mode_update",
        "config_option_update",
        "session_info_update",
        "compaction_update",
        "compaction_summary_chunk",
    ] {
        assert!(
            matches!(decode(&format!(r#"{{"sessionUpdate":"{kind}","opaque":{{"x":1,"x":2}}}}"#)).content, DisplayContent::Raw(UpdateKind::Known(k)) if k == kind)
        );
    }
    assert!(
        matches!(decode(r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"image","opaque":{"x":1,"x":2}}}"#).content, DisplayContent::Chunk(MessageChunk { message_id: None, content: ContentBlock::Other { kind, raw }, .. }) if kind == "image" && raw.get().contains(r#""x":1,"x":2"#))
    );
}
#[test]
fn tool_fields_patch_absence_and_content_variants_are_explicit() {
    // ACP excerpt 5: title required only on creation; oldText null = new file.
    let display = decode(
        r#"{"sessionUpdate":"tool_call","toolCallId":"t","title":"agent title","kind":"edit","status":"pending","locations":[{"path":"C:\\FAKE\\a","line":3}],"content":[{"type":"content","content":{"type":"text","text":"body"}},{"type":"diff","path":"C:\\FAKE\\a","oldText":null,"newText":"new"},{"type":"terminal","terminalId":"term"},{"type":"future","n":1e-999}]}"#,
    );
    let DisplayContent::ToolCall(call) = display.content else {
        panic!()
    };
    assert_eq!(call.id, "t");
    assert_eq!(call.title.as_deref(), Some("agent title"));
    assert_eq!(call.kind, Some(ToolKind::Edit));
    assert_eq!(call.status, Some(ToolStatus::Pending));
    assert_eq!(call.locations.unwrap()[0].line, Some(3));
    let content = call.content.unwrap();
    assert!(matches!(&content[0], ToolContent::Content(ContentBlock::Text(s)) if s == "body"));
    assert!(
        matches!(&content[1], ToolContent::Diff { old_text: OldText::NewFile, new_text, .. } if new_text == "new")
    );
    assert!(matches!(&content[2], ToolContent::Terminal { id } if id == "term"));
    assert!(
        matches!(&content[3], ToolContent::Unknown { kind, raw } if kind == "future" && raw.get().contains("1e-999"))
    );
    let DisplayContent::ToolCall(call) =
        decode(r#"{"sessionUpdate":"tool_call_update","toolCallId":"t"}"#).content
    else {
        panic!()
    };
    assert!(
        call.is_update
            && call.title.is_none()
            && call.kind.is_none()
            && call.status.is_none()
            && call.content.is_none()
            && call.locations.is_none()
    );
    let DisplayContent::ToolCall(call) = decode(r#"{"sessionUpdate":"tool_call_update","toolCallId":"t","kind":"future-kind","status":"future-status","content":[{"type":"diff","path":"x","oldText":"","newText":""}]}"#).content else { panic!() };
    assert_eq!(call.kind, Some(ToolKind::Unknown("future-kind".into())));
    assert_eq!(
        call.status,
        Some(ToolStatus::Unknown("future-status".into()))
    );
    assert!(
        matches!(&call.content.unwrap()[0], ToolContent::Diff { old_text: OldText::Text(s), .. } if s.is_empty())
    );
}

#[test]
fn tool_enum_values_and_nullable_patches_are_not_invented_defaults() {
    for (name, expected) in [
        ("read", ToolKind::Read),
        ("edit", ToolKind::Edit),
        ("delete", ToolKind::Delete),
        ("move", ToolKind::Move),
        ("search", ToolKind::Search),
        ("execute", ToolKind::Execute),
        ("think", ToolKind::Think),
        ("fetch", ToolKind::Fetch),
        ("switch_mode", ToolKind::SwitchMode),
        ("other", ToolKind::Other),
    ] {
        let DisplayContent::ToolCall(call) = decode(&format!(
            r#"{{"sessionUpdate":"tool_call_update","toolCallId":"t","kind":"{name}"}}"#
        ))
        .content
        else {
            panic!()
        };
        assert_eq!(call.kind, Some(expected));
    }
    for (name, expected) in [
        ("pending", ToolStatus::Pending),
        ("in_progress", ToolStatus::InProgress),
        ("completed", ToolStatus::Completed),
        ("failed", ToolStatus::Failed),
    ] {
        let DisplayContent::ToolCall(call) = decode(&format!(
            r#"{{"sessionUpdate":"tool_call_update","toolCallId":"t","status":"{name}"}}"#
        ))
        .content
        else {
            panic!()
        };
        assert_eq!(call.status, Some(expected));
    }
    let DisplayContent::ToolCall(call) = decode(r#"{"sessionUpdate":"tool_call_update","toolCallId":"t","title":null,"kind":null,"status":null,"content":null,"locations":null}"#).content else { panic!() };
    assert!(
        call.title.is_none()
            && call.kind.is_none()
            && call.status.is_none()
            && call.content.is_none()
            && call.locations.is_none()
    );
    let DisplayContent::ToolCall(call) = decode(
        r#"{"sessionUpdate":"tool_call_update","toolCallId":"t","content":[],"locations":[]}"#,
    )
    .content
    else {
        panic!()
    };
    assert!(call.content.unwrap().is_empty() && call.locations.unwrap().is_empty());
}
#[test]
fn plan_usage_and_notices_keep_missing_values_and_exact_numbers() {
    let DisplayContent::Plan(plan) = decode(r#"{"sessionUpdate":"plan","entries":[{"content":"step","priority":"future","status":"pending"}]}"#).content else { panic!() };
    assert_eq!(
        (&*plan[0].content, &*plan[0].priority, &*plan[0].status),
        ("step", "future", "pending")
    );
    let DisplayContent::Usage(usage) =
        decode(r#"{"sessionUpdate":"usage_update","used":12,"size":100}"#).content
    else {
        panic!()
    };
    assert_eq!((usage.used, usage.size), (12, 100));
    assert!(usage.cost.is_none());
    let DisplayContent::Usage(usage) = decode(r#"{"sessionUpdate":"usage_update","used":0,"size":0,"cost":{"amount":1e-999,"currency":"credits"}}"#).content else { panic!() };
    let cost = usage.cost.unwrap();
    assert_eq!(cost.amount.get(), "1e-999");
    assert_eq!(cost.currency, "credits");
    for (severity, expected) in [
        ("info", Severity::Info),
        ("warning", Severity::Warning),
        ("error", Severity::Error),
        ("future", Severity::Unknown("future".into())),
    ] {
        let DisplayContent::Notice(notice) = decode(&format!(r#"{{"sessionUpdate":"notice","severity":"{severity}","title":"title","description":null}}"#)).content else { panic!() };
        assert_eq!(notice.severity, expected);
        assert_eq!(notice.title, "title");
        assert!(notice.description.is_none());
    }
}
#[test]
fn malformed_known_payloads_have_paths_and_unknown_is_distinct() {
    for (json, path, kind) in [
        (
            r#"{"sessionUpdate":"agent_message_chunk"}"#,
            "params.update.content",
            InvalidKind::MissingField,
        ),
        (
            r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":1}}"#,
            "params.update.content.text",
            InvalidKind::WrongType,
        ),
        (
            r#"{"sessionUpdate":"tool_call","toolCallId":"t"}"#,
            "params.update.title",
            InvalidKind::MissingField,
        ),
        (
            r#"{"sessionUpdate":"tool_call_update","status":"pending"}"#,
            "params.update.toolCallId",
            InvalidKind::MissingField,
        ),
        (
            r#"{"sessionUpdate":"usage_update","size":1}"#,
            "params.update.used",
            InvalidKind::MissingField,
        ),
        (
            r#"{"sessionUpdate":"usage_update","used":1}"#,
            "params.update.size",
            InvalidKind::MissingField,
        ),
        (
            r#"{"sessionUpdate":"usage_update","used":"1","size":1}"#,
            "params.update.used",
            InvalidKind::WrongType,
        ),
        (
            r#"{"sessionUpdate":"notice","severity":"info","title":""}"#,
            "params.update.title",
            InvalidKind::InvalidValue,
        ),
        (
            r#"{"sessionUpdate":"plan","entries":[{"content":"x","priority":0,"status":"pending"}]}"#,
            "params.update.entries[0].priority",
            InvalidKind::WrongType,
        ),
        (
            r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"a","te\u0078t":"b"}}"#,
            "params.update.content",
            InvalidKind::DuplicateKey { key: "text".into() },
        ),
    ] {
        let DisplayContent::Malformed(problem) = decode(json).content else {
            panic!("{json}")
        };
        assert_eq!(problem.field, path);
        assert_eq!(problem.kind, kind);
    }
    assert!(
        matches!(decode(r#"{"sessionUpdate":"future","anything":false}"#).content, DisplayContent::Raw(UpdateKind::Unknown(s)) if s == "future")
    );
}
