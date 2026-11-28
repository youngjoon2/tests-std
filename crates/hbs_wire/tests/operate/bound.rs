//! The line bounds (6.3, 6.5, 7's size): a result whose channel line would be longer than
//! `CHANNEL_LINE_BYTES`, or whose MCP reply line (the result escaped, to an id of
//! `MCP_ID_BYTES`) longer than `MCP_LINE_BYTES`, has its list cut and says so; no longer line is
//! written.

use std::num::NonZeroU32;

use super::facts::{text, words};
use hbs_schema::Source;
use hbs_wire::RawJson;
use hbs_wire::knowledge::mcp;
use hbs_wire::operate::{
    Approval, Basis, CHANNEL_LINE_BYTES, DiagnosticFact, DiagnosticScope, DiagnosticsFacts, Fact,
    Facts, Freshness, MCP_ID_BYTES, MCP_LINE_BYTES, OperateError, Operation, Outcome, PlanFacts,
    RecordEntry, RecordsFacts, RequestId, Severity, TestEntry, TestFile, TestFileTests, TestsFacts,
    encode_outcome, performed, tool_result,
};
use serde_json::Value;
use serde_json::value::RawValue;

/// The longest id a reply answers.
fn widest() -> RequestId {
    RequestId(format!("op:{}", u64::MAX))
}

fn facts_of(outcome: &Outcome) -> Value {
    let Outcome::Performed { facts, .. } = outcome else {
        panic!("not performed");
    };
    serde_json::from_str(facts.get()).unwrap_or_else(|error| panic!("{error}"))
}

/// `count` tests of one file, each with a title of `size` bytes.
fn tests(count: usize, size: usize) -> TestsFacts {
    TestsFacts {
        files: vec![TestFile {
            path: text("tests/big.hbt"),
            basis: Basis::Saved,
            tests: TestFileTests::Read(
                (0..count)
                    .map(|n| TestEntry {
                        id: Some(text(&format!("T{n}"))),
                        title: format!("{n:0>size$}"),
                        tags: Fact::Known(vec![]),
                        line: u32::try_from(n + 1)
                            .ok()
                            .and_then(NonZeroU32::new)
                            .unwrap_or_else(|| panic!("line {n}")),
                    })
                    .collect(),
            ),
        }],
    }
}

fn list_tests(facts: TestsFacts) -> Result<Outcome, OperateError> {
    performed(
        &Operation::ListTests { file: None },
        1,
        Approval::None,
        &Facts::ListTests(facts),
    )
}

/// A `list_tests` whose line would pass the bound keeps the longest prefix of its tests that
/// fits, in order, says `truncated`, and its line fits for any id: that prefix alone is not
/// cut, and one more test is. Catches a cut that drops tests from the middle, that cuts more
/// than it must or not enough, that says nothing, or that measures without the longest id.
#[test]
fn a_test_list_over_the_bound_keeps_the_longest_prefix_and_says_so() {
    let all = tests(400, 1000);
    let outcome = list_tests(all.clone()).unwrap();
    let line = encode_outcome(&widest(), &outcome).unwrap();
    assert!(line.len() <= CHANNEL_LINE_BYTES);
    let facts = facts_of(&outcome);
    assert_eq!(facts["truncated"], Value::Bool(true));
    let kept = facts["files"][0]["tests"].as_array().unwrap();
    assert!(!kept.is_empty() && kept.len() < 400, "{}", kept.len());
    for (n, test) in kept.iter().enumerate() {
        assert_eq!(test["id"], Value::String(format!("T{n}")));
    }
    let exactly = tests(kept.len(), 1000);
    assert_eq!(
        facts_of(&list_tests(exactly).unwrap())["truncated"],
        Value::Bool(false)
    );
    let one_more = tests(kept.len() + 1, 1000);
    assert_eq!(
        facts_of(&list_tests(one_more).unwrap())["truncated"],
        Value::Bool(true)
    );
}

/// The cut of `get_diagnostics` is the same: the first diagnostics, `truncated`, the layers
/// that did not run kept. Catches a cut that loses `not_run` or says nothing.
#[test]
fn a_diagnostics_list_over_the_bound_is_cut_and_says_so() {
    let diagnostic = |n: u32| DiagnosticFact {
        path: text("tests/a.hbt"),
        line: NonZeroU32::new(n).unwrap(),
        column: NonZeroU32::new(1).unwrap(),
        severity: Severity::Error,
        kind: text("syntax"),
        excerpt: "x".repeat(2000),
    };
    let facts = Facts::GetDiagnostics(DiagnosticsFacts {
        scope: DiagnosticScope::Document,
        freshness: Freshness::Current,
        diagnostics: (1..=300).map(diagnostic).collect(),
        not_run: vec![words("Plan", "계획")],
    });
    let outcome = performed(
        &Operation::GetDiagnostics { file: None },
        1,
        Approval::None,
        &facts,
    )
    .unwrap();
    assert!(encode_outcome(&widest(), &outcome).unwrap().len() <= CHANNEL_LINE_BYTES);
    let written = facts_of(&outcome);
    assert_eq!(written["truncated"], Value::Bool(true));
    assert!(written["diagnostics"].as_array().unwrap().len() < 300);
    assert_eq!(written["not_run"][0]["en"], "Plan");
}

/// A page of records over the bound is a shorter page whose `next_offset` names the first
/// record left out. Catches a shorter page whose `next_offset` still points past the records it
/// dropped.
#[test]
fn a_record_page_over_the_bound_is_shorter_with_its_next_offset() {
    let long = "x".repeat(6000);
    let records = (0..64)
        .map(|n| RecordEntry {
            id: text(&format!("run-{n}")),
            started_utc: Fact::Known(text("2026-11-27T00:00:00Z")),
            target: Fact::Known(Source::Simulated),
            exit_code: None,
            complete: None,
            started_by: Fact::Known(None),
            unreadable: Some(words(&long, &long)),
        })
        .collect();
    let facts = Facts::ListRecords(RecordsFacts {
        total: 200,
        offset: 64,
        records,
    });
    let outcome = performed(
        &Operation::ListRecords { offset: Some(64) },
        1,
        Approval::None,
        &facts,
    )
    .unwrap();
    assert!(encode_outcome(&widest(), &outcome).unwrap().len() <= CHANNEL_LINE_BYTES);
    let written = facts_of(&outcome);
    let kept = written["records"].as_array().unwrap().len();
    assert!(kept > 0 && kept < 64, "{kept}");
    assert_eq!(written["next_offset"], Value::from(64 + kept));
    assert_eq!(written["records"][0]["id"], "run-0");
}

/// Facts that have no page and do not fit are not written, and no line over the bound is
/// written whatever its facts. Catches a writer that lets a long line through.
#[test]
fn a_line_over_the_bound_is_not_written() {
    let plan = Facts::GetPlan(PlanFacts {
        path: text("tests/a.hbt"),
        profile: text("board"),
        freshness: Freshness::Current,
        basis: Basis::Saved,
        plan: "x".repeat(CHANNEL_LINE_BYTES),
        diagnostics: vec![],
    });
    let result = performed(
        &Operation::GetPlan {
            file: "tests/a.hbt".to_owned(),
            profile: None,
        },
        1,
        Approval::None,
        &plan,
    );
    assert!(
        matches!(result, Err(OperateError::LineTooLong { bytes }) if bytes > CHANNEL_LINE_BYTES),
        "{result:?}"
    );
    let facts = RawJson::new(
        serde_json::value::RawValue::from_string(format!(
            r#"{{"x":"{}"}}"#,
            "y".repeat(CHANNEL_LINE_BYTES)
        ))
        .unwrap(),
    );
    let outcome = Outcome::Performed {
        card: 1,
        approval: Approval::None,
        facts,
    };
    assert!(matches!(
        encode_outcome(&RequestId("op:2".to_owned()), &outcome),
        Err(OperateError::LineTooLong { .. })
    ));
}

/// The MCP reply line that carries `outcome` to a request of the longest id the server takes,
/// as the server writes it with contract 41's envelope.
fn widest_mcp_line(outcome: &Outcome) -> String {
    let id = format!("\"{}\"", "x".repeat(MCP_ID_BYTES - 2));
    assert_eq!(id.len(), MCP_ID_BYTES);
    let id = RawValue::from_string(id).unwrap_or_else(|error| panic!("{error}"));
    let body = tool_result(outcome).unwrap_or_else(|error| panic!("{error:?}"));
    let body = serde_json::from_str(body.get()).unwrap_or_else(|error| panic!("{error}"));
    mcp::success(&id, &body)
}

/// `count` tests whose titles are mostly what JSON escapes: quotes, backslashes and control
/// characters, so that the result grows when the server escapes it into its tool result.
fn escaped_tests(count: usize) -> TestsFacts {
    let title = "\"\\\u{1}".repeat(300);
    TestsFacts {
        files: vec![TestFile {
            path: text("tests/quotes.hbt"),
            basis: Basis::Document,
            tests: TestFileTests::Read(
                (0..count)
                    .map(|n| TestEntry {
                        id: Some(text(&format!("T{n}"))),
                        title: title.clone(),
                        tags: Fact::Known(vec![]),
                        line: u32::try_from(n + 1)
                            .ok()
                            .and_then(NonZeroU32::new)
                            .unwrap_or_else(|| panic!("line {n}")),
                    })
                    .collect(),
            ),
        }],
    }
}

/// A result whose text JSON escapes again is cut so that the server's MCP reply line, to an id
/// of the longest the server takes, stays within `MCP_LINE_BYTES` (judgment W4), with the
/// channel line within its bound too; one more test would pass the MCP bound. The channel line
/// alone would have held far more. Catches a fit that measures the channel line only (the MCP
/// line then passes its bound), one that measures the MCP line with a short id, and one that
/// cuts more than the MCP line needs.
#[test]
fn a_result_the_server_escapes_is_cut_to_fit_the_mcp_line() {
    let outcome = list_tests(escaped_tests(400)).unwrap();
    let facts = facts_of(&outcome);
    assert_eq!(facts["truncated"], Value::Bool(true));
    let kept = facts["files"][0]["tests"].as_array().unwrap().len();
    assert!(kept > 0, "{kept}");
    let channel = encode_outcome(&widest(), &outcome).unwrap();
    assert!(channel.len() <= CHANNEL_LINE_BYTES);
    assert!(
        channel.len() < CHANNEL_LINE_BYTES * 4 / 5,
        "the MCP line, not the channel line, bounds this cut: {}",
        channel.len()
    );
    assert!(widest_mcp_line(&outcome).len() <= MCP_LINE_BYTES);
    let exactly = list_tests(escaped_tests(kept)).unwrap();
    assert_eq!(facts_of(&exactly)["truncated"], Value::Bool(false));
    assert!(widest_mcp_line(&exactly).len() <= MCP_LINE_BYTES);
    let one_more = list_tests(escaped_tests(kept + 1)).unwrap();
    assert_eq!(facts_of(&one_more)["truncated"], Value::Bool(true));
}

/// Facts without a list whose channel line fits but whose MCP reply line would not are not
/// written: the plan text is quotes, twice as long once the server escapes it. Catches a writer
/// that lets through a result the server could not carry to the agent.
#[test]
fn a_result_whose_mcp_line_would_pass_its_bound_is_not_written() {
    let plan = Facts::GetPlan(PlanFacts {
        path: text("tests/a.hbt"),
        profile: text("board"),
        freshness: Freshness::Current,
        basis: Basis::Saved,
        plan: "\"".repeat(100_000),
        diagnostics: vec![],
    });
    let operation = Operation::GetPlan {
        file: "tests/a.hbt".to_owned(),
        profile: None,
    };
    let result = performed(&operation, 1, Approval::None, &plan);
    assert!(
        matches!(result, Err(OperateError::LineTooLong { bytes }) if bytes > MCP_LINE_BYTES),
        "{result:?}"
    );
    // The same facts on the channel alone fit: it is the MCP line that refuses them.
    let facts = format!(
        r#"{{"path":"tests/a.hbt","profile":"board","freshness":"current","basis":"saved","plan":{},"diagnostics":[]}}"#,
        serde_json::to_string(&"\"".repeat(100_000)).unwrap()
    );
    let outcome = Outcome::Performed {
        card: 1,
        approval: Approval::None,
        facts: RawJson::new(RawValue::from_string(facts).unwrap()),
    };
    assert!(encode_outcome(&widest(), &outcome).unwrap().len() <= CHANNEL_LINE_BYTES);
    assert!(widest_mcp_line(&outcome).len() > MCP_LINE_BYTES);
}
