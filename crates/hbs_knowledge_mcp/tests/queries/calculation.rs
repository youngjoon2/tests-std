use crate::exchange;
use hbs_knowledge_mcp::{Snapshot, project};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn payload(reply: &Value) -> Value {
    serde_json::from_str(
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_else(|| panic!("{reply}")),
    )
    .unwrap_or_else(|e| panic!("Malformed tool response {reply}: {e}"))
}
fn conversation(snapshot: Snapshot, tool: &str, text: &str) -> Value {
    let fixture = include_str!("../../../../fixtures/s6/knowledge/static-v2.jsonl");
    let handshake = fixture.lines().take(2).collect::<Vec<_>>().join("\n");
    let sample = match tool {
        "check" => fixture.lines().nth(2),
        "plan" => fixture.lines().nth(3),
        _ => None,
    }
    .unwrap_or_else(|| panic!("No hand request for {tool}"));
    let mut call: Value =
        serde_json::from_str(sample).unwrap_or_else(|e| panic!("Invalid hand request: {e}"));
    call["params"]["arguments"]["text"] = json!(text);
    let replies = exchange(Ok(snapshot), &format!("{handshake}\n{call}\n"))
        .unwrap_or_else(|e| panic!("Protocol exchange failed: {e}"));
    replies[1].clone()
}
#[test]
fn typed_snapshot_binds_pack_units_and_dut_limits_after_roundtrip() {
    let registry = hbs_catalog::fixtures::demo_snapshot();
    let dut = hbs_bench::fixtures::dut_rig_a();
    let snapshot = project(&registry, Some(&dut), &BTreeMap::new());
    let snapshot = Snapshot::decode(&snapshot.encode().unwrap()).unwrap();
    let text = "uses demo.fan cooler\n\ntest Fan\n  cooler.set_speed speed=3500rpm\n";
    let invalid = payload(&conversation(snapshot.clone(), "check", text));
    let trouble = invalid["diagnostics"].as_array().unwrap();
    assert!(
        trouble.iter().any(
            |d| d["excerpt"].as_str().is_some_and(|s| s.contains("3500"))
                && d["kind"].as_str().is_some_and(|s| s.contains("limit"))
        ),
        "{invalid}"
    );
    let valid = payload(&conversation(
        snapshot,
        "plan",
        &text.replace("3500", "1200"),
    ));
    assert_eq!(
        valid["timeline"]["tests"][0]["body"][0]["item"]["verb"], "set_speed",
        "{valid}"
    );
    assert_eq!(
        valid["timeline"]["tests"][0]["body"][0]["item"]["length"]["unknown"],
        "action"
    );
    assert_ne!(valid["source_digest"], invalid["source_digest"]);
    assert_eq!(valid["registry_digest"], registry.content.as_str());
}
#[test]
fn line_budget_is_bytes_without_bom_or_crlf_and_missing_declarations_are_named() {
    let old = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/snapshot-v2.json"
    ))
    .unwrap();
    assert_eq!(
        conversation(old, "plan", "test Example\n")["error"]["code"],
        -32020
    );
    let current = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/static-v2.json"
    ))
    .unwrap();
    let limit = format!("\u{feff}#{}\r\n", "a".repeat(65_535));
    assert!(conversation(current.clone(), "check", &limit)["result"].is_object());
    let bad = conversation(current, "check", &limit.replace("#", "#가"));
    assert_eq!(bad["error"]["code"], -32013);
    assert_eq!(bad["error"]["data"], json!([1, 65_536]));
}

#[test]
fn an_import_outside_the_snapshot_retains_its_exact_source_location() {
    let snapshot = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/static-v2.json"
    ))
    .unwrap();
    let text = "import 'groups/power.hbt'\ntest Example\n  wait 1 ms\n";
    let body = payload(&conversation(snapshot, "plan", text));
    let diagnostic = body["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["kind"] == "import-missing")
        .unwrap();
    let range = diagnostic["range"].as_array().unwrap();
    let start = usize::try_from(range[0].as_u64().unwrap()).unwrap();
    let end = usize::try_from(range[1].as_u64().unwrap()).unwrap();
    assert_eq!(diagnostic["excerpt"], &text[start..end]);
    assert!(text[start..end].contains("groups/power.hbt"));
}
