#![allow(clippy::unwrap_used)]
use hbs_hilbench::*;
use hbs_rpc::Message;
use serde_json::json;

const NORMAL: &str = include_str!("../fixtures/summary-normal.json");
const EMPTY_TC: &str = include_str!("../fixtures/summary-empty-tc.json");
const INCOMPLETE: &str = include_str!("../fixtures/summary-incomplete.json");
const EMPTY: &str = include_str!("../fixtures/summary-empty.json");
const NOT_FOUND: &str = include_str!("../fixtures/summary-not-found.json");

fn result(raw: &str) -> Message {
    Message::parse(format!(r#"{{"jsonrpc":"2.0","id":1,"result":{raw}}}"#).as_bytes()).unwrap()
}
fn text(raw: &str) -> Message {
    result(&json!({"content":[{"type":"text","text":raw}]}).to_string())
}
fn data(raw: &str) -> Message {
    text(&format!(r#"{{"schema_version":1,"ok":true,"data":{raw}}}"#))
}
fn job(status: &str) -> JobSnapshot {
    let message = data(&format!(
        r#"{{"status":"{status}","exit_code":-0,"error":{{"FAKE-ONLY":1}}}}"#
    ));
    let GetJobOutcome::Snapshot(job) =
        GetJobOutcome::decode(&message, &JobId::from_saved("FAKE-ONLY-id".into()))
    else {
        panic!()
    };
    job
}
fn summary(message: &Message, job: &JobSnapshot) -> ResultSummary {
    let SummaryOutcome::Summary(summary) = SummaryOutcome::decode(message, job) else {
        panic!("{message:?}")
    };
    *summary
}

#[test]
fn summary_facts_preserve_spelling_units_and_prior_job_without_a_verdict() {
    // HC-112/120/220/224; document 05 §4 L63 and §5 L75. No exit-code meaning.
    for status in ["passed", "failed", "error", "cancelled"] {
        let observed = job(status);
        let before = observed.clone();
        let summary = summary(&text(NORMAL), &observed);
        assert_eq!(observed, before);
        assert_eq!(summary.observed_job, before);
        assert_eq!(
            summary.observed_job.observed_exit_code.as_deref(),
            Some("-0")
        );
        assert_eq!(summary.facts.reported_passed(), Some(true));
        assert_eq!(summary.facts.executed_tc_count(), Some(2));
        assert_eq!(
            summary.facts.test_cases.as_ref().unwrap()[1].as_str(),
            r#"{"FAKE-ONLY-tc-b":184467440737095516160009}"#
        );
        assert_eq!(
            summary.facts.command_results.as_ref().unwrap().as_str(),
            r#"{"FAKE-ONLY-count":999,"FAKE-ONLY-decimal":1.2300e-999}"#
        );
        assert!(
            summary
                .facts
                .run
                .as_ref()
                .unwrap()
                .raw
                .as_str()
                .contains("한글 🚀")
        );
        assert!(summary.facts.data.as_str().contains("FAKE-ONLY-identity"));
        assert_eq!(
            summary
                .limitations
                .contains(&SummaryLimitation::JobNotPassed(observed.status)),
            status != "passed"
        );
        assert_eq!(
            summary.limitations.len(),
            if status == "passed" { 6 } else { 7 }
        );
    }
    // HC-196/224: only opaque interiors may contain duplicate/unknown keys.
    let opaque = r#"{"x":1,"x":2,"s":"\ud83d\ude80 한글","n":1.000,"e":-2E+999}"#;
    let raw = format!(
        r#"{{"run":{{"passed":false,"FAKE-ONLY":{opaque}}},"test_cases":[{opaque},null],"command_results":{opaque},"warnings":[{opaque},null],"files":{{"FAKE-ONLY":{{"exists":true,"extra":{opaque}}}}},"extra":{opaque}}}"#
    );
    let parsed = summary(&data(&raw), &job("passed"));
    assert_eq!(parsed.facts.data.as_str(), raw);
    assert_eq!(
        parsed.facts.test_cases.as_ref().unwrap()[0].as_str(),
        opaque
    );
    assert_eq!(
        parsed.facts.test_cases.as_ref().unwrap()[1].as_str(),
        "null"
    );
    assert_eq!(
        parsed.facts.command_results.as_ref().unwrap().as_str(),
        opaque
    );
    assert_eq!(parsed.facts.warnings.as_ref().unwrap()[0].as_str(), opaque);
    assert_eq!(parsed.facts.reported_passed(), Some(false));
    assert_eq!(parsed.observed_job.status.state, JobState::Passed);
}

#[test]
fn every_missing_or_incomplete_fact_has_its_own_reason() {
    // Decision E; HC-113/121/224, document 05 §4 L64, §5 L76, §7 L98–99.
    let normal = r#""run":{"passed":true},"test_cases":["FAKE-ONLY"],"reporting_complete":true"#;
    for (raw, expected) in [
        (
            format!("{{{normal}}}").replace(r#"["FAKE-ONLY"]"#, "[]"),
            SummaryLimitation::NoExecutedTestCases,
        ),
        (
            format!("{{{normal}}}").replace(r#""test_cases":["FAKE-ONLY"],"#, ""),
            SummaryLimitation::ExecutedTcCountNotProvided,
        ),
        (
            format!("{{{normal}}}").replace(r#""run":{"passed":true},"#, ""),
            SummaryLimitation::VerdictNotProvided,
        ),
        (
            format!("{{{normal}}}").replace(
                r#""reporting_complete":true"#,
                r#""reporting_complete":false"#,
            ),
            SummaryLimitation::ReportingIncomplete,
        ),
        (
            r#"{"run":{"passed":true},"test_cases":["FAKE-ONLY"]}"#.into(),
            SummaryLimitation::ReportingCompletenessNotProvided,
        ),
    ] {
        let parsed = summary(&data(&raw), &job("passed"));
        assert!(parsed.limitations.contains(&expected), "{raw}");
        assert_eq!(parsed.limitations.len(), 7, "{raw}");
    }
    for (extra, reason) in [
        (
            r#""files":{"FAKE-ONLY":{"exists":false}}"#,
            SummaryLimitation::FileAbsent("FAKE-ONLY".into()),
        ),
        (
            r#""files":{"FAKE-ONLY":{}}"#,
            SummaryLimitation::FileExistenceUnknown("FAKE-ONLY".into()),
        ),
        (
            r#""warnings":["FAKE-ONLY"]"#,
            SummaryLimitation::WarningsPresent,
        ),
    ] {
        let parsed = summary(&data(&format!("{{{normal},{extra}}}")), &job("passed"));
        assert!(parsed.limitations.contains(&reason));
        assert_eq!(parsed.limitations.len(), 7);
    }
    let empty = summary(&text(EMPTY), &job("passed"));
    assert_eq!(empty.facts.executed_tc_count(), None);
    assert_eq!(empty.facts.run, None);
    assert_eq!(empty.facts.test_cases, None);
    assert_eq!(empty.facts.command_results, None);
    assert_eq!(empty.facts.reporting_complete, None);
    assert_eq!(empty.facts.warnings, None);
    assert_eq!(empty.facts.files, None);
    for reason in [
        SummaryLimitation::ExecutedTcCountNotProvided,
        SummaryLimitation::VerdictNotProvided,
        SummaryLimitation::ReportingCompletenessNotProvided,
    ] {
        assert!(empty.limitations.contains(&reason));
    }
    assert_eq!(empty.limitations.len(), 9);
    let empty_tc = summary(&text(EMPTY_TC), &job("passed"));
    assert_eq!(empty_tc.facts.executed_tc_count(), Some(0));
    assert_eq!(empty_tc.facts.warnings, Some(vec![]));
    assert!(
        empty_tc
            .limitations
            .contains(&SummaryLimitation::NoExecutedTestCases)
    );
    let incomplete = summary(&text(INCOMPLETE), &job("passed"));
    for reason in [
        SummaryLimitation::ReportingIncomplete,
        SummaryLimitation::WarningsPresent,
        SummaryLimitation::FileAbsent("FAKE-ONLY-absent".into()),
        SummaryLimitation::FileExistenceUnknown("FAKE-ONLY-unknown".into()),
    ] {
        assert!(incomplete.limitations.contains(&reason));
    }
    let missing_passed = summary(&data(r#"{"run":{}}"#), &job("passed"));
    assert!(missing_passed.facts.run.is_some());
    assert_eq!(missing_passed.facts.reported_passed(), None);
    assert!(
        missing_passed
            .limitations
            .contains(&SummaryLimitation::VerdictNotProvided)
    );
}

#[test]
fn file_existence_never_provides_contents_or_measured_time() {
    // Decision A, HC-216: no matching of opaque file names to artifact kinds.
    for exists in [true, false] {
        let parsed = summary(
            &data(&format!(
                r#"{{"files":{{"FAKE-ONLY":{{"exists":{exists}}}}}}}"#
            )),
            &job("passed"),
        );
        assert_eq!(
            parsed.facts.files.as_ref().unwrap()["FAKE-ONLY"].exists,
            Some(exists)
        );
        assert_eq!(
            parsed.unavailable.map(|entry| entry.kind),
            [
                ContentKind::ResultRows,
                ContentKind::Timing,
                ContentKind::Trace,
                ContentKind::Snapshots,
                ContentKind::Blf,
                ContentKind::BatchSummary
            ]
        );
        for entry in parsed.unavailable {
            assert_eq!(
                entry.reason,
                ContentUnavailableReason::NoRetrievalToolAssumed
            );
            assert!(
                parsed
                    .limitations
                    .contains(&SummaryLimitation::ContentUnavailable(entry))
            );
            assert!(entry.contracts().iter().any(|row| row.id == "HC-216"));
        }
    }
}

#[test]
fn every_known_type_and_null_error_rejects_the_whole_summary() {
    // Decision D, HC-196/223/224. command_results has no assumed type, but no null.
    for (template, path, problem) in [
        ("VALUE", "$.data", ShapeProblem::ExpectedObject),
        (
            r#"{"run":VALUE}"#,
            "$.data.run",
            ShapeProblem::ExpectedObject,
        ),
        (
            r#"{"run":{"passed":VALUE}}"#,
            "$.data.run.passed",
            ShapeProblem::ExpectedBoolean,
        ),
        (
            r#"{"test_cases":VALUE}"#,
            "$.data.test_cases",
            ShapeProblem::ExpectedArray,
        ),
        (
            r#"{"reporting_complete":VALUE}"#,
            "$.data.reporting_complete",
            ShapeProblem::ExpectedBoolean,
        ),
        (
            r#"{"warnings":VALUE}"#,
            "$.data.warnings",
            ShapeProblem::ExpectedArray,
        ),
        (
            r#"{"files":VALUE}"#,
            "$.data.files",
            ShapeProblem::ExpectedObject,
        ),
        (
            r#"{"files":{"FAKE-ONLY":VALUE}}"#,
            "$.data.files.FAKE-ONLY",
            ShapeProblem::ExpectedObject,
        ),
        (
            r#"{"files":{"FAKE-ONLY":{"exists":VALUE}}}"#,
            "$.data.files.FAKE-ONLY.exists",
            ShapeProblem::ExpectedBoolean,
        ),
    ] {
        for value in ["null", "17", r#""FAKE-ONLY""#] {
            let raw = template.replace("VALUE", value);
            let message = data(&raw);
            let SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                path: actual,
                problem: actual_problem,
                excerpt,
            })) = SummaryOutcome::decode(&message, &job("passed"))
            else {
                panic!("{raw}")
            };
            assert_eq!(actual, path);
            assert_eq!(
                actual_problem,
                if value == "null" {
                    ShapeProblem::Null
                } else {
                    problem.clone()
                }
            );
            assert_eq!(excerpt.bytes, value.as_bytes());
            assert!(message.raw().contains("data"));
        }
    }
    assert!(matches!(
        SummaryOutcome::decode(&data(r#"{"command_results":null}"#), &job("passed")),
        SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
            problem: ShapeProblem::Null,
            ..
        }))
    ));
    for raw in ["0", "1.20e999", "false", r#""FAKE-ONLY""#, "[]", "{}"] {
        let parsed = summary(
            &data(&format!(r#"{{"command_results":{raw}}}"#)),
            &job("passed"),
        );
        assert_eq!(parsed.facts.command_results.as_ref().unwrap().as_str(), raw);
        assert_eq!(parsed.facts.executed_tc_count(), None);
    }
}

#[test]
fn read_objects_reject_decoded_duplicate_keys_with_path_key_and_raw_evidence() {
    // HC-196, decision D: even unknown keys duplicate only where we read keys.
    for (raw, path, key) in [
        (
            r#"{"test_cases":[],"\u0074est_cases":[]}"#,
            "$.data",
            "test_cases",
        ),
        (r#"{"FAKE-ONLY":1,"FAKE-ONLY":2}"#, "$.data", "FAKE-ONLY"),
        (
            r#"{"run":{"passed":true,"\u0070assed":false}}"#,
            "$.data.run",
            "passed",
        ),
        (
            r#"{"run":{"FAKE-ONLY":1,"FAKE-ONLY":2}}"#,
            "$.data.run",
            "FAKE-ONLY",
        ),
        (
            r#"{"files":{"FAKE-ONLY":{},"FAKE-ONLY":{}}}"#,
            "$.data.files",
            "FAKE-ONLY",
        ),
        (
            r#"{"files":{"FAKE-ONLY":{"exists":true,"\u0065xists":false}}}"#,
            "$.data.files.FAKE-ONLY",
            "exists",
        ),
        (
            r#"{"files":{"FAKE-ONLY":{"x":1,"x":2}}}"#,
            "$.data.files.FAKE-ONLY",
            "x",
        ),
    ] {
        let message = data(raw);
        let SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
            path: actual,
            problem: ShapeProblem::DuplicateKey { key: actual_key },
            excerpt,
        })) = SummaryOutcome::decode(&message, &job("passed"))
        else {
            panic!("{raw}")
        };
        assert_eq!(actual, path);
        assert_eq!(actual_key, key);
        assert!(!excerpt.bytes.is_empty());
        let carrier: serde_json::Value = serde_json::from_str(message.raw()).unwrap();
        assert!(
            carrier["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains(raw)
        );
    }
}

#[test]
fn summary_rejections_carriers_and_tool_failures_remain_distinct() {
    // HC-107/108/215: request rejection is not job completion or TC failure.
    for code in [
        "not_found",
        "unknown_job",
        "access_denied",
        "FAKE-ONLY-future",
        "",
    ] {
        let envelope = json!({"schema_version":1,"ok":false,"error":{"code":code,"message":" FAKE-ONLY 한글 🚀 "}}).to_string();
        let outcome = SummaryOutcome::decode(&text(&envelope), &job("passed"));
        let rejection = match outcome {
            SummaryOutcome::NotFound(e) => {
                assert!(matches!(code, "not_found" | "unknown_job"));
                e
            }
            SummaryOutcome::Envelope(e) => {
                assert!(!matches!(code, "not_found" | "unknown_job"));
                e
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(rejection.code, code);
        assert_eq!(rejection.message, " FAKE-ONLY 한글 🚀 ");
        let failure = result(
            &json!({"isError":true,"content":[{"type":"text","text":envelope}]}).to_string(),
        );
        assert!(
            matches!(SummaryOutcome::decode(&failure, &job("passed")), SummaryOutcome::Failed(JobFailure::ToolFailure { envelope }) if matches!(&*envelope, Err(ErrorKind::Envelope { code: c, .. }) if c == code))
        );
    }
    assert!(matches!(
        SummaryOutcome::decode(&text(NOT_FOUND), &job("passed")),
        SummaryOutcome::NotFound(_)
    ));
    for raw in [
        r#"{"content":[]}"#,
        r#"{"content":[],"structuredContent":{"schema_version":1,"ok":true,"data":{}}}"#,
    ] {
        assert!(matches!(
            SummaryOutcome::decode(&result(raw), &job("passed")),
            SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                problem: ShapeProblem::ExpectedSingleText,
                ..
            }))
        ));
    }
    let two = result(
        &json!({"content":[{"type":"text","text":EMPTY},{"type":"text","text":EMPTY}]}).to_string(),
    );
    assert!(matches!(
        SummaryOutcome::decode(&two, &job("passed")),
        SummaryOutcome::Failed(JobFailure::Invalid(_))
    ));
    for raw in [EMPTY, "FAKE-ONLY broken"] {
        let failure =
            result(&json!({"isError":true,"content":[{"type":"text","text":raw}]}).to_string());
        assert!(matches!(
            SummaryOutcome::decode(&failure, &job("passed")),
            SummaryOutcome::Failed(JobFailure::ToolFailure { .. })
        ));
    }
}

#[test]
fn small_arbitrary_bytes_and_summary_mutations_are_deterministic_and_unverified() {
    // ER-5, HC-215/216/223/224: small inputs, no processes, panic is test failure.
    let observed = job("passed");
    let check = |message: &Message| {
        let a = SummaryOutcome::decode(message, &observed);
        let b = SummaryOutcome::decode(message, &observed);
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        for (id, status) in [
            ("HC-091", ContractStatus::DocumentedUnverified),
            ("HC-112", ContractStatus::DocumentedUnverified),
            ("HC-113", ContractStatus::DocumentedUnverified),
            ("HC-120", ContractStatus::DocumentedUnverified),
            ("HC-121", ContractStatus::DocumentedUnverified),
            ("HC-215", ContractStatus::AssumedUnverified),
            ("HC-216", ContractStatus::AssumedUnverified),
            ("HC-223", ContractStatus::AssumedUnverified),
            ("HC-224", ContractStatus::AssumedUnverified),
        ] {
            assert!(a.contracts().contains(&Contract { id, status }));
        }
    };
    let mut seed = 41_u64;
    for size in 0..512 {
        let bytes = (0..size % 97)
            .map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                (seed >> 32) as u8
            })
            .collect::<Vec<_>>();
        if let Ok(message) = Message::parse(&bytes) {
            check(&message);
        }
        let noise = String::from_utf8_lossy(&bytes);
        check(&text(&noise));
        check(&data(
            &json!({"run":noise,"test_cases":[noise],"command_results":noise}).to_string(),
        ));
        check(&result(
            &json!({"content":noise,"isError":true}).to_string(),
        ));
    }
    for raw in [NORMAL, EMPTY_TC, INCOMPLETE, EMPTY, NOT_FOUND] {
        check(&text(raw));
        for (index, ch) in raw.char_indices() {
            check(&text(&raw[..index]));
            let mut changed = raw.to_owned();
            changed.replace_range(index..index + ch.len_utf8(), "!");
            check(&text(&changed));
        }
    }
}

#[test]
fn summary_fixtures_are_utf8_lf_without_bom() {
    for raw in [
        include_str!("../fixtures/summary-tools.json"),
        NORMAL,
        EMPTY_TC,
        INCOMPLETE,
        EMPTY,
        NOT_FOUND,
    ] {
        assert!(!raw.as_bytes().starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(!raw.contains('\r'));
        assert!(raw.ends_with('\n'));
    }
}
