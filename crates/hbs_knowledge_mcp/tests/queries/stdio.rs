use hbs_testkit::{Limits, Role, run_bounded, supervise};
use hbs_wire::knowledge::mcp::names;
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
    let script = include_str!("../../../../fixtures/s6/knowledge/read-only-v2.jsonl");
    let mut child = hbs_testkit::start_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs_knowledge_mcp")),
        &["--snapshot".into(), source.into_os_string()],
        &cwd,
        b"",
        LIMITS,
    );
    let mut replies = Vec::new();
    for (i, line) in script.lines().enumerate() {
        child.write(format!("{line}\n").as_bytes());
        if i != 2 {
            replies.push(serde_json::from_slice::<Value>(&child.read_line()).unwrap());
        }
    }
    child.close_input();
    let result = child.finish();
    assert_eq!(result.exit_code, Some(0), "{:?}", result.stderr);
    assert_eq!(replies.len(), 5);
    assert_eq!(replies[0][names::ERROR][names::CODE], -32010);
    let page: Value = serde_json::from_str(
        replies[3][names::RESULT][names::CONTENT][0][names::TEXT]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        (page[names::TOTAL].as_u64(), page[names::OFFSET].as_u64()),
        (Some(3), Some(1))
    );
    assert_eq!(page[names::ENTRIES][0][names::NAME], "cooler");
    assert_eq!(
        page[names::ENTRIES][1][names::VALUE][names::VALUE],
        "850 rpm"
    );
    assert_eq!(replies[4][names::ERROR][names::CODE], -32602);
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
        &["--snapshot".into(), source.as_os_str().to_owned()],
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
        .map(|r| {
            serde_json::from_str(
                r[names::RESULT][names::CONTENT][0][names::TEXT]
                    .as_str()
                    .unwrap(),
            )
            .unwrap()
        })
        .collect();
    let expected = "sha256:c7bbef8223f296472f7375c6141cac2d3235644d8983ef80959f6ea269592789";
    assert_eq!(bodies[0][names::SOURCE_DIGEST], expected);
    assert_eq!(bodies[0][names::DIAGNOSTICS], serde_json::json!([]));
    assert!(bodies[0].get("timeline").is_none());
    assert_eq!(bodies[1][names::SOURCE_DIGEST], expected);
    assert_ne!(bodies[1][names::REGISTRY_DIGEST], expected);
    assert!(bodies[1][names::PLAN].as_str().unwrap().contains(expected));
    let row = &bodies[1][names::TIMELINE][names::TESTS][0][names::BODY][0];
    assert_eq!(row[names::LINE], 2);
    assert_eq!(
        row[names::ITEM][names::LENGTH][names::NANOSECONDS],
        5_000_000
    );
    let diag = bodies[2][names::DIAGNOSTICS].as_array().unwrap();
    assert!(
        diag.iter().any(|d| d[names::EXCERPT]
            .as_str()
            .is_some_and(|s| s.contains("missing"))),
        "{diag:?}"
    );
}
