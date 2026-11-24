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
    assert_eq!(reply[4][names::ERROR][names::CODE], -32601);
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
