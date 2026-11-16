#![allow(clippy::unwrap_used)]
use hbs_hilbench::*;
use hbs_rpc::Message;
use serde_json::json;

fn result(raw: &str) -> Message {
    Message::parse(format!(r#"{{"jsonrpc":"2.0","id":1,"result":{raw}}}"#).as_bytes()).unwrap()
}
fn text(raw: &str) -> Message {
    result(&json!({"content":[{"type":"text","text":raw}]}).to_string())
}
fn data(raw: &str) -> Message {
    text(&format!(r#"{{"schema_version":1,"ok":true,"data":{raw}}}"#))
}
fn snapshot(raw: &str) -> JobSnapshot {
    let GetJobOutcome::Snapshot(job) =
        GetJobOutcome::decode(&data(raw), &JobId::from_saved("opaque".into()))
    else {
        panic!("{raw}")
    };
    job
}

#[test]
fn three_start_outcomes_preserve_opaque_identifiers_status_and_errors() {
    // Document 04 §5 L66–78, HC-218/219; status and ok are not TC verdicts.
    for id in ["한글", "  ", "a\"b\\c\n", ""] {
        let message =
            data(&json!({"job_id":id,"status":"future state","extra":{"fake":true}}).to_string());
        let StartOutcome::Started(start) = StartOutcome::decode(&message) else {
            panic!()
        };
        assert_eq!(start.id.as_str().as_bytes(), id.as_bytes());
        assert_eq!(JobId::from_saved(start.id.as_str().to_owned()), start.id);
        assert_eq!(start.status.raw, "future state");
        assert_eq!(start.status.state, JobState::Unknown);
        assert!(!start.status.is_active());
        assert!(!start.status.is_terminal());
        assert!(start.data.as_str().contains("extra"));
    }
    for code in ["busy", "future code", ""] {
        let envelope =
            json!({"schema_version":1,"ok":false,"error":{"code":code,"message":" raw reason "}})
                .to_string();
        for is_error in [false, true] {
            let m = result(
                &json!({"isError":is_error,"content":[{"type":"text","text":envelope}]})
                    .to_string(),
            );
            let StartOutcome::NotStarted(error) = StartOutcome::decode(&m) else {
                panic!()
            };
            assert_eq!(error.code, code);
            assert_eq!(error.message, " raw reason ");
            assert_eq!(error.is_busy(), code == "busy");
        }
    }
    for raw in [
        r#"{"status":"queued"}"#,
        r#"{"job_id":"x"}"#,
        r#"{"job_id":1,"status":"queued"}"#,
    ] {
        assert!(matches!(
            StartOutcome::decode(&data(raw)),
            StartOutcome::Unknown(JobFailure::Invalid(_))
        ));
    }
    let m = result(r#"{"isError":true,"content":[]}"#);
    assert!(matches!(
        StartOutcome::decode(&m),
        StartOutcome::Unknown(JobFailure::ToolFailure { .. })
    ));
    let m = result(&json!({"isError":true,"content":[{"type":"text","text":r#"{"schema_version":1,"ok":true,"data":{"job_id":"x","status":"queued"}}"#}]}).to_string());
    assert!(matches!(
        StartOutcome::decode(&m),
        StartOutcome::Unknown(JobFailure::ToolFailure { .. })
    ));
}

#[test]
fn states_progress_and_exit_code_are_independent_observations() {
    // Document 04 §5 L75, L79–80; HC-096/100/101/220/221.
    for (status, expected, active, terminal) in [
        ("queued", JobState::Queued, true, false),
        ("running", JobState::Running, true, false),
        ("cancelling", JobState::Cancelling, true, false),
        ("passed", JobState::Passed, false, true),
        ("failed", JobState::Failed, false, true),
        ("error", JobState::Error, false, true),
        ("cancelled", JobState::Cancelled, false, true),
        ("future", JobState::Unknown, false, false),
        ("", JobState::Unknown, false, false),
    ] {
        let job = snapshot(&format!(
            r#"{{"status":"{status}","progress":100,"phase":"reporting","exit_code":184467440737095516160000,"error":{{"x":1,"x":2}}}}"#
        ));
        assert_eq!(job.status.state, expected);
        assert_eq!(job.status.raw, status);
        assert_eq!(job.status.is_active(), active);
        assert_eq!(job.status.is_terminal(), terminal);
        assert_eq!(job.progress.progress.as_deref(), Some("100"));
        assert_eq!(job.progress.phase.as_deref(), Some("reporting"));
        assert_eq!(
            job.observed_exit_code.as_deref(),
            Some("184467440737095516160000")
        );
        assert_eq!(
            job.terminal_exit_code(),
            terminal.then_some("184467440737095516160000")
        );
        assert_eq!(job.error.unwrap().as_str(), r#"{"x":1,"x":2}"#);
        assert_eq!(job.progress.row_reference(), None);
    }
    let terminal = snapshot(r#"{"status":"passed"}"#);
    assert!(terminal.status.is_terminal());
    assert_eq!(terminal.terminal_exit_code(), None);
    assert_eq!(terminal.error, None);
    assert_eq!(terminal.progress.progress, None);
    assert_eq!(terminal.progress.phase, None);
    assert_eq!(terminal.progress.sequence, None);
    assert_eq!(terminal.progress.current_tc, None);
    assert_eq!(terminal.progress.current_sequence, None);
    for token in ["-0", "1e-999", "100.000", "1e999"] {
        let job = snapshot(&format!(r#"{{"status":"running","progress":{token}}}"#));
        assert_eq!(job.progress.progress.as_deref(), Some(token));
    }
}

#[test]
fn location_spelling_is_exact_and_record_sequence_never_becomes_position() {
    // HC-221, document 03 §6 L85–86; raw spellings match InspectLocation.
    let job = snapshot(
        r#"{"status":"running","sequence":{"counter":1,"counter":2},"current_tc":184467440737095516160009,"current_sequence":" 002 "}"#,
    );
    assert_eq!(
        job.progress.row_reference(),
        Some(("184467440737095516160009", " 002 "))
    );
    assert_eq!(
        job.progress.sequence.unwrap().as_str(),
        r#"{"counter":1,"counter":2}"#
    );
    let job = snapshot(r#"{"status":"running","current_tc":"","current_sequence":-0}"#);
    assert_eq!(job.progress.row_reference(), Some(("", "-0")));
    for raw in [
        r#"{"status":"running","sequence":99}"#,
        r#"{"status":"running","current_tc":"1","sequence":2}"#,
        r#"{"status":"running","current_sequence":2,"sequence":1}"#,
    ] {
        assert_eq!(snapshot(raw).progress.row_reference(), None);
    }
}

#[test]
fn query_rejection_tool_failure_and_cancel_acceptance_remain_distinct() {
    // HC-107/108/220/222; document 04 §5 L77 and §6 L89–90.
    let id = JobId::from_saved("opaque".into());
    for code in ["unknown_job", "not_found", "busy", "future"] {
        let envelope =
            json!({"schema_version":1,"ok":false,"error":{"code":code,"message":" raw "}})
                .to_string();
        let m = text(&envelope);
        let get = GetJobOutcome::decode(&m, &id);
        let rejection = match get {
            GetJobOutcome::NotFound(e) => {
                assert!(matches!(code, "unknown_job" | "not_found"));
                e
            }
            GetJobOutcome::Envelope(e) => {
                assert!(matches!(code, "busy" | "future"));
                e
            }
            _ => panic!(),
        };
        assert_eq!(rejection.code, code);
        assert_eq!(rejection.message, " raw ");
        assert!(matches!(CancelOutcome::decode(&m), CancelOutcome::Rejected(e) if e == rejection));
        let m = result(
            &json!({"isError":true,"content":[{"type":"text","text":envelope}]}).to_string(),
        );
        assert!(
            matches!(GetJobOutcome::decode(&m, &id), GetJobOutcome::Failed(JobFailure::ToolFailure { envelope }) if matches!(*envelope, Err(ErrorKind::Envelope { .. })))
        );
        assert!(matches!(
            CancelOutcome::decode(&m),
            CancelOutcome::Unknown(JobFailure::ToolFailure { .. })
        ));
    }
    for raw in [
        "{}",
        r#"{"accepted":true,"status":"cancelled"}"#,
        r#""opaque""#,
    ] {
        let CancelOutcome::Accepted { data: observed } = CancelOutcome::decode(&data(raw)) else {
            panic!()
        };
        assert_eq!(observed.as_str(), raw); // No inferred job state in this type.
    }
    assert!(matches!(
        GetJobOutcome::decode(&data(r#"{"job_id":"different","status":"passed"}"#), &id),
        GetJobOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
            problem: ShapeProblem::JobIdMismatch,
            ..
        }))
    ));
    assert_eq!(snapshot(r#"{"job_id":"opaque","status":"running"}"#).id, id);
}

#[test]
fn carrier_envelope_duplicates_and_all_known_types_are_strict() {
    // HC-196/207/208/215: all three operations share one carrier reader.
    let id = JobId::from_saved("opaque".into());
    for raw in [
        "",
        "{}",
        "null",
        "{} {}",
        r#"{"schema_version":2,"ok":true,"data":{}}"#,
        r#"{"schema_version":1.0,"ok":true,"data":{}}"#,
        r#"{"schema_version":1,"ok":"true","data":{}}"#,
        r#"{"schema_version":1,"ok":true,"data":null}"#,
        r#"{"schema_version":1,"ok":true,"data":{},"error":{}}"#,
        r#"{"schema_version":1,"ok":false,"error":{"code":"busy"}}"#,
        r#"{"schema_version":1,"ok":false,"ok":true,"data":{}}"#,
        r#"{"schema_version":1,"ok":false,"error":{"code":"busy","code":"other","message":"x"}}"#,
    ] {
        let m = text(raw);
        assert!(
            matches!(
                StartOutcome::decode(&m),
                StartOutcome::Unknown(JobFailure::Invalid(_))
            ),
            "{raw}"
        );
        assert!(
            matches!(
                GetJobOutcome::decode(&m, &id),
                GetJobOutcome::Failed(JobFailure::Invalid(_))
            ),
            "{raw}"
        );
        assert!(
            matches!(
                CancelOutcome::decode(&m),
                CancelOutcome::Unknown(JobFailure::Invalid(_))
            ),
            "{raw}"
        );
    }
    let valid = r#"{"schema_version":1,"ok":true,"data":{"job_id":"opaque","status":"queued"}}"#;
    for raw in [
        r#"{}"#.to_string(),
        r#"{"content":null}"#.to_string(),
        r#"{"content":[]}"#.to_string(),
        r#"{"content":[],"content":[]}"#.to_string(),
        json!({"content":[{"type":"text","text":valid},{"type":"text","text":valid}]}).to_string(),
        json!({"content":[{"type":"image","text":valid}]}).to_string(),
    ] {
        let m = result(&raw);
        assert!(matches!(
            StartOutcome::decode(&m),
            StartOutcome::Unknown(JobFailure::Invalid(_))
        ));
        assert!(matches!(
            GetJobOutcome::decode(&m, &id),
            GetJobOutcome::Failed(JobFailure::Invalid(_))
        ));
        assert!(matches!(
            CancelOutcome::decode(&m),
            CancelOutcome::Unknown(JobFailure::Invalid(_))
        ));
    }
    // Types fixed by HC-218/220/221; null is not absence.
    for (field, bad, expected) in [
        ("job_id", "2", ShapeProblem::ExpectedString),
        ("status", "2", ShapeProblem::ExpectedString),
        ("exit_code", "1.0", ShapeProblem::ExpectedInteger),
        ("progress", "\"100\"", ShapeProblem::ExpectedNumber),
        ("phase", "2", ShapeProblem::ExpectedString),
        ("current_tc", "1.5", ShapeProblem::ExpectedStringOrInteger),
        (
            "current_sequence",
            "true",
            ShapeProblem::ExpectedStringOrInteger,
        ),
        ("sequence", "null", ShapeProblem::Null),
        ("error", "null", ShapeProblem::Null),
    ] {
        for (value, expected) in [(bad, expected), ("null", ShapeProblem::Null)] {
            let base = if field == "status" {
                String::new()
            } else {
                r#""status":"running","#.into()
            };
            let m = data(&format!(r#"{{{base}"{field}":{value}}}"#));
            let GetJobOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape { problem, .. })) =
                GetJobOutcome::decode(&m, &id)
            else {
                panic!("{field}={value}")
            };
            assert_eq!(problem, expected);
        }
    }
    for raw in [
        r#"{"job_id":"opaque","status":"queued","status":"passed"}"#,
        r#"{"job_id":"opaque","status":"queued","x":1,"\u0078":2}"#,
    ] {
        let m = data(raw);
        assert!(matches!(
            StartOutcome::decode(&m),
            StartOutcome::Unknown(JobFailure::Invalid(ErrorKind::Shape {
                problem: ShapeProblem::DuplicateKey { .. },
                ..
            }))
        ));
        assert!(matches!(
            GetJobOutcome::decode(&m, &id),
            GetJobOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                problem: ShapeProblem::DuplicateKey { .. },
                ..
            }))
        ));
    }
    // Unknown data keys and opaque interiors are retained, including duplicates.
    let job = snapshot(r#"{"status":"running","future":{"a":1,"a":2},"exit_code":-0}"#);
    assert!(job.data.as_str().contains(r#""future":{"a":1,"a":2}"#));
    assert_eq!(job.observed_exit_code.as_deref(), Some("-0"));
}

#[test]
fn arbitrary_small_job_results_are_total_deterministic_and_unverified() {
    // ER-5, HC-196/215; small fixed budget, no IO or timing assumptions.
    fn check(m: &Message) {
        let id = JobId::from_saved("opaque".into());
        let a = StartOutcome::decode(m);
        let b = GetJobOutcome::decode(m, &id);
        let c = CancelOutcome::decode(m);
        assert_eq!(format!("{a:?}"), format!("{:?}", StartOutcome::decode(m)));
        assert_eq!(
            format!("{b:?}"),
            format!("{:?}", GetJobOutcome::decode(m, &id))
        );
        assert_eq!(format!("{c:?}"), format!("{:?}", CancelOutcome::decode(m)));
        for rows in [a.contracts(), b.contracts(), c.contracts()] {
            for id in [
                "HC-005", "HC-089", "HC-090", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100",
                "HC-101", "HC-163", "HC-165", "HC-167", "HC-192", "HC-193", "HC-196", "HC-207",
                "HC-208", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220",
                "HC-221", "HC-222",
            ] {
                assert!(rows.iter().any(|row| row.id == id));
            }
            assert!(rows.iter().all(|r| matches!(
                r.status,
                ContractStatus::DocumentedUnverified | ContractStatus::AssumedUnverified
            )));
        }
    }
    let mut seed = 36_u64;
    for case in 0..512 {
        let mut noise = String::new();
        for _ in 0..case % 97 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            noise.push(char::from((seed >> 32) as u8));
        }
        check(&text(&noise));
        check(&data(
            &json!({"job_id":noise,"status":noise,"current_tc":noise,"current_sequence":-1})
                .to_string(),
        ));
        check(&result(
            &json!({"content":noise,"isError":true}).to_string(),
        ));
    }
    for raw in [
        include_str!("../fixtures/job-start.json"),
        include_str!("../fixtures/job-running.json"),
        include_str!("../fixtures/job-busy.json"),
    ] {
        check(&text(raw));
        for (i, ch) in raw.char_indices() {
            check(&text(&raw[..i]));
            let mut damaged = raw.to_string();
            damaged.replace_range(i..i + ch.len_utf8(), "!");
            check(&text(&damaged));
        }
    }
}

#[test]
fn job_fixture_bytes_are_utf8_lf_without_bom() {
    for bytes in [
        include_bytes!("../fixtures/job-tools.json").as_slice(),
        include_bytes!("../fixtures/job-start.json").as_slice(),
        include_bytes!("../fixtures/job-running.json").as_slice(),
        include_bytes!("../fixtures/job-busy.json").as_slice(),
    ] {
        assert!(std::str::from_utf8(bytes).is_ok());
        assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(!bytes.contains(&b'\r'));
        assert!(bytes.ends_with(b"\n"));
    }
}
