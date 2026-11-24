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
