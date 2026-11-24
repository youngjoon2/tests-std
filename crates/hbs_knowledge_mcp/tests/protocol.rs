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
    assert_eq!(reply[0]["error"]["code"], -32010);
    assert_eq!(reply[1]["result"]["protocolVersion"], "2025-11-25");
    let names: Vec<_> = reply[2]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["knowledge_page", "check", "plan"]);
    let page: Value =
        serde_json::from_str(reply[3]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(page["registry_generation"], 7);
    assert_eq!(page["total"], 3);
    assert_eq!(page["offset"], 1);
    assert_eq!(page["next_offset"], Value::Null);
    assert_eq!(page["entries"].as_array().unwrap().len(), 2);
    assert_eq!(page["entries"][0]["name"], "cooler");
    assert_eq!(page["entries"][0]["bound"], true);
    assert_eq!(page["entries"][1]["value"]["value"], "850 rpm");
    assert_eq!(reply[4]["error"]["code"], -32601);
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
    assert_eq!(reply[0]["error"]["code"], -32020);
    assert_eq!(reply[0]["error"]["data"], "bad example version");
    assert_eq!(reply[1]["error"]["code"], -32010);
}
