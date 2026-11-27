//! The line bound (6.3, 7's size): a result whose line would be longer than
//! `CHANNEL_LINE_BYTES` has its page cut and says so; no longer line is written.

use std::num::NonZeroU32;

use super::facts::{text, words};
use hbs_schema::Source;
use hbs_wire::RawJson;
use hbs_wire::operate::{
    Approval, Basis, CHANNEL_LINE_BYTES, DiagnosticFact, DiagnosticScope, DiagnosticsFacts, Fact,
    Facts, Freshness, OperateError, Operation, Outcome, PlanFacts, RecordEntry, RecordsFacts,
    RequestId, Severity, TestEntry, TestFile, TestFileTests, TestsFacts, encode_outcome, performed,
};
use serde_json::Value;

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
                        tags: vec![],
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
