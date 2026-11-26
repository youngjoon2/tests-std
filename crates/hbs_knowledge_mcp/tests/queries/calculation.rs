use crate::exchange;
use hbs_knowledge_mcp::{Snapshot, project};
use hbs_wire::knowledge::mcp::names;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn payload(reply: &Value) -> Value {
    serde_json::from_str(
        reply[names::RESULT][names::CONTENT][0][names::TEXT]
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
    call[names::PARAMS][names::ARGUMENTS][names::TEXT] = json!(text);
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
    let trouble = invalid[names::DIAGNOSTICS].as_array().unwrap();
    assert!(
        trouble.iter().any(|d| d[names::EXCERPT]
            .as_str()
            .is_some_and(|s| s.contains("3500"))
            && d[names::KIND].as_str().is_some_and(|s| s.contains("limit"))),
        "{invalid}"
    );
    let valid = payload(&conversation(
        snapshot,
        "plan",
        &text.replace("3500", "1200"),
    ));
    assert_eq!(
        valid[names::TIMELINE][names::TESTS][0][names::BODY][0][names::ITEM][names::VERB],
        "set_speed",
        "{valid}"
    );
    assert_eq!(
        valid[names::TIMELINE][names::TESTS][0][names::BODY][0][names::ITEM][names::LENGTH]
            [names::UNKNOWN],
        "action"
    );
    assert_ne!(valid[names::SOURCE_DIGEST], invalid[names::SOURCE_DIGEST]);
    assert_eq!(valid[names::REGISTRY_DIGEST], registry.content.as_str());
}
/// Package FX-ASK2 (fix round 1, item 3): the timeline of `plan` names the person lines by
/// their kind and gives their length as the unknown of the person's answer (`hbs_wire.md`, the
/// knowledge section). Catches a person line written as a kind this version does not know, and
/// its length as zero, as the device's action or as a condition's wait.
#[test]
fn the_timeline_gives_a_person_line_the_length_of_the_person_s_answer() {
    let registry = hbs_catalog::fixtures::demo_snapshot();
    let dut = hbs_bench::fixtures::dut_rig_a();
    let snapshot = project(&registry, Some(&dut), &BTreeMap::new());
    let snapshot = Snapshot::decode(&snapshot.encode().unwrap()).unwrap();
    let text =
        "uses demo.fan cooler\n\ntest Fan\n  ask \"Is the fan on?\"\n  operator \"Press reset\"\n";
    let body = payload(&conversation(snapshot, "plan", text));
    assert_eq!(body[names::DIAGNOSTICS], json!([]), "{body}");
    let rows = &body[names::TIMELINE][names::TESTS][0][names::BODY];
    for (index, line, kind) in [(0, 4, "ask"), (1, 5, "operator")] {
        let row = &rows[index];
        assert_eq!(row[names::LINE], line, "{body}");
        assert_eq!(row[names::ITEM][names::KIND], kind, "{body}");
        let length = &row[names::ITEM][names::LENGTH];
        assert_eq!(length[names::UNKNOWN], "person", "{body}");
        assert_eq!(length.as_object().map(|o| o.len()), Some(1), "{body}");
    }
}

#[test]
fn line_budget_is_bytes_without_bom_or_crlf_and_missing_declarations_are_named() {
    let old = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/snapshot-v2.json"
    ))
    .unwrap();
    let missing = conversation(old, "plan", "test Example\n");
    assert_eq!(missing[names::RESULT]["isError"], true);
    assert_eq!(payload(&missing), expected_reply("missing"));
    let current = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/static-v2.json"
    ))
    .unwrap();
    let limit = format!("\u{feff}#{}\r\n", "a".repeat(65_535));
    assert!(conversation(current.clone(), "check", &limit)[names::RESULT].is_object());
    let bad = conversation(current.clone(), "check", &limit.replace("#", "#가"));
    assert_eq!(bad[names::RESULT]["isError"], true);
    assert_eq!(payload(&bad), expected_reply("line"));
    let long = "#\n".repeat(hbs_rpc::MAX_LINE_BYTES / 4 + 1);
    let over = conversation(current.clone(), "check", &long.replace("\n", " "));
    assert_eq!(payload(&over)["reason"], "text_byte_limit");
    let mut selective = current;
    selective
        .static_input
        .as_mut()
        .unwrap()
        .unavailable
        .push("sample:withheld".into());
    assert_eq!(
        payload(&conversation(selective, "check", "test Example\n"))["unavailable"],
        json!(["sample:withheld"])
    );
}

#[test]
fn an_import_outside_the_snapshot_retains_its_exact_source_location() {
    let snapshot = Snapshot::decode(include_bytes!(
        "../../../../fixtures/s6/knowledge/static-v2.json"
    ))
    .unwrap();
    let text = "import 'groups/power.hbt'\ntest Example\n  wait 1 ms\n";
    let body = payload(&conversation(snapshot, "plan", text));
    let diagnostic = body[names::DIAGNOSTICS]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d[names::KIND] == "import-missing")
        .unwrap();
    let range = diagnostic[names::RANGE].as_array().unwrap();
    let start = usize::try_from(range[0].as_u64().unwrap()).unwrap();
    let end = usize::try_from(range[1].as_u64().unwrap()).unwrap();
    assert_eq!(diagnostic[names::EXCERPT], &text[start..end]);
    assert!(text[start..end].contains("groups/power.hbt"));
}

fn expected_reply(key: &str) -> Value {
    let reference: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/s6/knowledge/handshake-results-v2.json"
    ))
    .unwrap_or_else(|error| panic!("invalid handshake fixture: {error}"));
    reference[key].clone()
}
