use hbs_testkit::{Limits, Role, run_bounded, supervise};
use serde_json::Value;
use std::{path::Path, time::Duration};

const LIMITS: Limits = Limits {
    case: Duration::from_secs(30),
    reap: Duration::from_secs(5),
};

#[test]
fn child_serves_the_immutable_page_and_refuses_an_execution_tool() {
    if supervise(
        "queries::stdio::child_serves_the_immutable_page_and_refuses_an_execution_tool",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s6/knowledge/snapshot-v2.json");
    let cwd = std::env::current_dir().unwrap();
    let result = run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs_knowledge_mcp")),
        &hbs_knowledge_mcp::server_args(&source).unwrap(),
        &cwd,
        include_bytes!("../../../../fixtures/s6/knowledge/read-only-v2.jsonl"),
        LIMITS,
    );
    assert_eq!(result.exit_code, Some(0), "{:?}", result.stderr);
    let replies: Vec<Value> = std::str::from_utf8(&result.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), 5);
    assert_eq!(replies[0]["error"]["code"], -32010);
    let page: Value =
        serde_json::from_str(replies[3]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        (page["total"].as_u64(), page["offset"].as_u64()),
        (Some(3), Some(1))
    );
    assert_eq!(page["entries"][0]["name"], "cooler");
    assert_eq!(page["entries"][1]["value"]["value"], "850 rpm");
    assert_eq!(replies[4]["error"]["code"], -32601);
}

#[test]
fn child_checks_and_projects_the_exact_submitted_text() {
    if supervise(
        "queries::stdio::child_checks_and_projects_the_exact_submitted_text",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s6/knowledge/static-v2.json");
    let result = run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs_knowledge_mcp")),
        &hbs_knowledge_mcp::server_args(&source).unwrap(),
        &std::env::current_dir().unwrap(),
        include_bytes!("../../../../fixtures/s6/knowledge/static-v2.jsonl"),
        LIMITS,
    );
    assert_eq!(result.exit_code, Some(0));
    let replies: Vec<Value> = std::str::from_utf8(&result.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 4);
    let bodies: Vec<Value> = replies[1..]
        .iter()
        .map(|r| serde_json::from_str(r["result"]["content"][0]["text"].as_str().unwrap()).unwrap())
        .collect();
    let expected = "sha256:c7bbef8223f296472f7375c6141cac2d3235644d8983ef80959f6ea269592789";
    assert_eq!(bodies[0]["source_digest"], expected);
    assert_eq!(bodies[0]["diagnostics"], serde_json::json!([]));
    assert!(bodies[0].get("timeline").is_none());
    assert_eq!(bodies[1]["source_digest"], expected);
    assert_ne!(bodies[1]["registry_digest"], expected);
    assert!(bodies[1]["plan"].as_str().unwrap().contains(expected));
    let row = &bodies[1]["timeline"]["tests"][0]["body"][0];
    assert_eq!(row["line"], 2);
    assert_eq!(row["item"]["length"]["nanoseconds"], 5_000_000);
    let diag = bodies[2]["diagnostics"].as_array().unwrap();
    assert!(
        diag.iter()
            .any(|d| d["excerpt"].as_str().is_some_and(|s| s.contains("missing"))),
        "{diag:?}"
    );
}
