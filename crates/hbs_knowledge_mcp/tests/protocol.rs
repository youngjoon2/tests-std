use hbs_wire::knowledge::mcp::names;
mod queries;
use hbs_knowledge_mcp::{Snapshot, serve};
use serde_json::Value;
use std::io::{self, Cursor};

const SNAPSHOT: &[u8] = include_bytes!("../../../fixtures/s6/knowledge/snapshot-v2.json");
fn exchange(snapshot: io::Result<Snapshot>, lines: &str) -> io::Result<Vec<Value>> {
    let mut out = Vec::new();
    serve(
        snapshot,
        Cursor::new(lines.as_bytes()),
        &mut out,
        io::sink(),
    )?;
    std::str::from_utf8(&out)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(io::Error::from))
        .collect()
}

#[test]
fn tools_require_initialization_and_only_reveal_the_requested_declarations() {
    let reply = exchange(
        Ok(Snapshot::decode(SNAPSHOT).unwrap()),
        include_str!("../../../fixtures/s6/knowledge/read-only-v2.jsonl"),
    )
    .unwrap();
    assert_eq!(reply.len(), 5);
    assert_eq!(reply[0][names::ERROR][names::CODE], -32010);
    assert_eq!(
        reply[1][names::RESULT][names::PROTOCOL_VERSION],
        "2025-11-25"
    );
    let names: Vec<_> = reply[2][names::RESULT][names::TOOLS]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool[names::NAME].as_str().unwrap())
        .collect();
    assert_eq!(names, ["knowledge_page", "check", "plan"]);
    let page: Value = serde_json::from_str(
        reply[3][names::RESULT][names::CONTENT][0][names::TEXT]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(page[names::REGISTRY_GENERATION], 7);
    assert_eq!(page[names::TOTAL], 3);
    assert_eq!(page[names::OFFSET], 1);
    assert_eq!(page[names::NEXT_OFFSET], Value::Null);
    assert_eq!(page[names::ENTRIES].as_array().unwrap().len(), 2);
    assert_eq!(page[names::ENTRIES][0][names::NAME], "cooler");
    assert_eq!(page[names::ENTRIES][0][names::BOUND], true);
    assert_eq!(
        page[names::ENTRIES][1][names::VALUE][names::VALUE],
        "850 rpm"
    );
    assert_eq!(reply[4][names::ERROR][names::CODE], -32602);
}

#[test]
fn malformed_snapshot_refuses_the_handshake_and_keeps_the_cause() {
    let reply = exchange(
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "bad example version",
        )),
        include_str!("../../../fixtures/s6/knowledge/invalid-v2.jsonl"),
    )
    .unwrap();
    assert_eq!(reply.len(), 2);
    assert_eq!(reply[0][names::ERROR][names::CODE], -32020);
    assert_eq!(reply[0][names::ERROR][names::DATA], "bad example version");
    assert_eq!(reply[1][names::ERROR][names::CODE], -32010);
}

#[test]
fn check_plan_and_unknown_tool_match_independent_complete_replies() {
    let replies = exchange(
        Ok(Snapshot::decode(include_bytes!(
            "../../../fixtures/s6/knowledge/static-v2.json"
        ))
        .unwrap()),
        include_str!("../../../fixtures/s6/knowledge/static-v2.jsonl"),
    )
    .unwrap();
    for (reply, hand) in [
        (
            1,
            include_str!("../../../fixtures/s6/knowledge/check-result-v2.json"),
        ),
        (
            2,
            include_str!("../../../fixtures/s6/knowledge/plan-result-v2.json"),
        ),
    ] {
        assert_eq!(
            replies[reply][names::RESULT][names::CONTENT][0][names::TEXT].as_str(),
            Some(hand)
        );
    }
    let reply = exchange(
        Ok(Snapshot::decode(SNAPSHOT).unwrap()),
        include_str!("../../../fixtures/s6/knowledge/read-only-v2.jsonl"),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_string(&reply[4]).unwrap(),
        include_str!("../../../fixtures/s6/knowledge/unknown-tool-v2.json")
    );
}

#[test]
fn handshake_boundaries_negotiation_schemas_and_page_end_match_the_hand_transcript() {
    let snap = Snapshot::decode(SNAPSHOT).unwrap();
    let replies = exchange(
        Ok(snap),
        include_str!("../../../fixtures/s6/knowledge/handshake-v2.jsonl"),
    )
    .unwrap();
    assert_eq!(replies.len(), 6);
    let result = &replies[0][names::RESULT];
    assert_eq!(result, &expected_reply("initialized"));
    assert_eq!(replies[1][names::ERROR][names::CODE], -32010);
    assert_eq!(replies[2][names::ERROR][names::CODE], -32010);
    let tools = replies[3][names::RESULT][names::TOOLS].as_array().unwrap();
    for (tool, (key, kind)) in tools.iter().zip([
        ("offset", "integer"),
        ("text", "string"),
        ("text", "string"),
    ]) {
        let schema = &tool["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], serde_json::json!([key]));
        assert_eq!(schema["properties"][key]["type"], kind);
    }
    let content = |index: usize| -> Value {
        serde_json::from_str(
            replies[index][names::RESULT][names::CONTENT][0][names::TEXT]
                .as_str()
                .unwrap(),
        )
        .unwrap()
    };
    assert_eq!(content(4)[names::ENTRIES], serde_json::json!([]));
    assert_eq!(content(4)[names::NEXT_OFFSET], Value::Null);
    assert_eq!(replies[5][names::RESULT]["isError"], true);
    assert_eq!(content(5), expected_reply("offset"));
}
#[test]
fn pages_fit_the_actual_escaped_frame_and_a_single_large_entry_reports_its_name() {
    use hbs_wire::knowledge::Entry;
    let mut snap = Snapshot::decode(SNAPSHOT).unwrap();
    let page = include_str!("../../../fixtures/s6/knowledge/handshake-v2.jsonl");
    let prefix = page.lines().take(4).collect::<Vec<_>>().join("\n");
    let read = |snap: Snapshot, offset: usize| {
        let mut request: Value = serde_json::from_str(page.lines().nth(5).unwrap()).unwrap();
        request[names::PARAMS][names::ARGUMENTS][names::OFFSET] = Value::from(offset);
        let replies = exchange(Ok(snap), &format!("{prefix}\n{request}\n")).unwrap();
        let reply = replies.last().unwrap();
        assert!(reply.to_string().len() <= hbs_rpc::MAX_LINE_BYTES);
        let result = &reply[names::RESULT];
        (
            result["isError"] == true,
            serde_json::from_str::<Value>(result[names::CONTENT][0][names::TEXT].as_str().unwrap())
                .unwrap(),
        )
    };
    snap.entries = (0..64)
        .map(|i| Entry::DeviceType {
            id: i.to_string(),
            title: None,
            help: Some("\"".repeat(4000)),
            groups: vec![],
        })
        .collect();
    let mut offset = 0;
    loop {
        let (error, body) = read(snap.clone(), offset);
        assert!(!error);
        let entries = body[names::ENTRIES].as_array().unwrap();
        assert!(!entries.is_empty() && entries.len() < 64);
        for e in entries {
            assert_eq!(e["id"], offset.to_string());
            offset += 1;
        }
        if offset == 64 {
            assert!(body[names::NEXT_OFFSET].is_null());
            break;
        }
        assert_eq!(body[names::NEXT_OFFSET], offset);
    }
    snap.entries = vec![Entry::DeviceType {
        id: "big".into(),
        title: None,
        help: Some("\"".repeat(hbs_rpc::MAX_LINE_BYTES)),
        groups: vec![],
    }];
    assert_eq!(read(snap, 0), (true, expected_reply("oversize")));
}

fn expected_reply(key: &str) -> Value {
    let reference: Value = serde_json::from_str(include_str!(
        "../../../fixtures/s6/knowledge/handshake-results-v2.json"
    ))
    .unwrap_or_else(|error| panic!("invalid handshake fixture: {error}"));
    reference[key].clone()
}

#[test]
fn malformed_lines_have_exact_error_codes_and_original_excerpt_bytes() {
    let mut out = Vec::new();
    serve(
        Ok(Snapshot::decode(SNAPSHOT).unwrap()),
        Cursor::new(include_bytes!(
            "../../../fixtures/s6/knowledge/parser-errors-v2.input.jsonl"
        )),
        &mut out,
        io::sink(),
    )
    .unwrap();
    assert_eq!(
        out.as_slice(),
        include_bytes!("../../../fixtures/s6/knowledge/parser-errors-v2.output.jsonl")
    );
}
