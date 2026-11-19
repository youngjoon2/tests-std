#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Handwritten fake inputs. Include after importing results::* and run::*.
use super::*;
use std::{path::PathBuf, sync::Arc};

pub const SOURCE: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n";
pub const RESULT: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n";
pub const BROKEN: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\nbroken,line\n";
pub const HEADER_ONLY: &[u8] =
    b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n";
pub const NON_UTF8: &[u8] = b"\xef\xbb\xbf\xff\r\n";
pub const BOM_CRLF: &[u8] = b"\xef\xbb\xbfTC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\r\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\r\n";

pub const STARTED: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"job_id\":\"FAKE-results-job\",\"status\":\"running\"}}"}]}}"#;

pub const CANCELLED: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"cancelled\",\"exit_code\":-0}}"}]}}"#;
pub const ERROR: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"error\",\"exit_code\":987654321012345678901234567890,\"error\":{\"fake_error\":\"unchanged\"}}}"}]}}"#;
pub const RUNNING: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"running\",\"exit_code\":0}}"}]}}"#;
pub const UNKNOWN: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"fake_future_state\"}}"}]}}"#;
pub const PASSED_ZERO: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"run\":{\"passed\":true},\"test_cases\":[],\"command_results\":[1,2,3],\"reporting_complete\":false,\"warnings\":[\"fake warning\"],\"files\":{\"fake_absent\":{\"exists\":false},\"fake_unknown\":{},\"fake_present\":{\"exists\":true}},\"fake_extra\":{\"opaque\":1e-10}}}"}]}}"#;
pub const FAILED_MISSING: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"run\":{\"passed\":false},\"command_results\":[1,2,3]}}"}]}}"#;
pub const EMPTY: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{}}"}]}}"#;
pub const NOT_FOUND: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"not_found\",\"message\":\"fake absent\"}}"}]}}"#;
pub const REJECTED: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"fake_future_code\",\"message\":\"fake rejected\"}}"}]}}"#;
pub const INVALID: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"run\":{\"passed\":42}}}"}]}}"#;

pub fn record(job: &[u8], result: Option<&[u8]>) -> RunRecord {
    let id = JobId::from_saved("FAKE-results-job".into());
    let GetJobOutcome::Snapshot(snapshot) =
        GetJobOutcome::decode(&ResultMessage::parse(job).unwrap(), &id)
    else {
        panic!("fake job must decode")
    };
    let outcome = result
        .map(|bytes| SummaryOutcome::decode(&ResultMessage::parse(bytes).unwrap(), &snapshot));
    let disagreement = match &outcome {
        Some(SummaryOutcome::Summary(value))
            if snapshot.status.state == JobState::Cancelled
                && value.facts.reported_passed() == Some(true) =>
        {
            Some(SummaryDisagreement {
                job_status: snapshot.status.clone(),
                reported_passed: true,
            })
        }
        _ => None,
    };
    RunRecord {
        id: RunId(1),
        source: RunSource {
            path: PathBuf::from("C:/FAKE-results/source.csv"),
            bytes: Arc::from(SOURCE),
            revision_label: "fake".into(),
            revision: None,
            stamp: None,
            authoring: None,
        },
        input: MockRun {
            script: PathBuf::from("C:/FAKE-results/source.csv"),
            bench_config: None,
            elf_path: None,
            report: Some("fake-report-input".into()),
        },
        start: StartState::Started,
        start_evidence: Evidence {
            response: Some(String::from_utf8(STARTED.to_vec()).unwrap()),
            ..Evidence::default()
        },
        job: Some(id),
        status: Some(snapshot.status.clone()),
        observation: if snapshot.status.is_terminal() {
            Observation::Terminal
        } else {
            Observation::Watching
        },
        last_query: Some(GetJobOutcome::Snapshot(snapshot.clone())),
        query_evidence: Evidence {
            response: Some(String::from_utf8(job.to_vec()).unwrap()),
            ..Evidence::default()
        },
        snapshot: Some(snapshot),
        snapshot_evidence: Evidence {
            response: Some(String::from_utf8(job.to_vec()).unwrap()),
            ..Evidence::default()
        },
        cancel_attempted: false,
        cancel_outcome: None,
        cancel_evidence: Evidence::default(),
        summary_attempted: outcome.is_some(),
        result: outcome
            .map(|value| ResultState::Received(Box::new(value)))
            .unwrap_or(ResultState::BeforeSummary),
        summary_evidence: Evidence {
            response: result.map(|value| String::from_utf8(value.to_vec()).unwrap()),
            ..Evidence::default()
        },
        disagreement,
        retained: true,
        debug_start: None,
        debug: None,
        debug_error: None,
    }
}
pub fn summary_unavailable() -> RunRecord {
    let mut run = record(ERROR, None);
    run.result = ResultState::Unavailable(Unavailable {
        reason: Box::new(UnavailableReason::ToolAbsent),
        workspace: "C:/FAKE-results".into(),
        requested_path: None,
        tool_list: None,
        contracts: Feature::Summary.contracts(),
    });
    run
}
pub fn read_error(kind: FileErrorKind) -> ResultInput {
    ResultInput::ReadFailed(FileError {
        path: "C:/FAKE-results/selected.csv".into(),
        operation: "fake read",
        kind,
    })
}

pub const MIXED_LINES: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n\n# FAKE comment\n   \n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n2,1,Other,,,fake,\"FAKE quoted\",Fail,FAKE_REASON\n2,1,Unknown,,,fake,,Fail,FAKE_REASON\n9,9,Other,,,fake,,Fail,FAKE_REASON\nbroken,line\n1,1,\"Fake\"tail,,,fake,,Fail,FAKE_REASON\n";
pub const UNBOUND: &[u8] = b"FAKE,header\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n";
pub const OPEN_QUOTE: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,fake,\"FAKE open\n";

pub const INVALID_ENVELOPE: &[u8] =
    br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{}"}]}}"#;

pub fn cancel_record(reply: Option<&[u8]>) -> RunRecord {
    let mut run = record(RUNNING, None);
    run.cancel_attempted = true;
    run.cancel_outcome = reply.map(|r| CancelOutcome::decode(&ResultMessage::parse(r).unwrap()));
    run.cancel_evidence = Evidence {
        arguments: Some(r#"{"FAKE":" exact "}"#.into()),
        response: reply.map(|r| String::from_utf8(r.to_vec()).unwrap()),
        detail: Some("FAKE cancel detail".into()),
    };
    run
}
pub fn observation_records() -> Vec<RunRecord> {
    let mut stopped = record(RUNNING, None);
    stopped.observation = Observation::Stopped;
    let mut not_found = record(RUNNING, None);
    let GetJobOutcome::NotFound(mut reason) = GetJobOutcome::decode(
        &ResultMessage::parse(NOT_FOUND).unwrap(),
        not_found.job.as_ref().unwrap(),
    ) else {
        panic!()
    };
    reason.code = "FAKE_CODE".into();
    reason.message = " FAKE missing ".into();
    not_found.observation = Observation::NotFound(reason);
    vec![
        stopped,
        record(RUNNING, None),
        not_found,
        record(CANCELLED, None),
    ]
}
pub fn without_status() -> RunRecord {
    let mut run = record(RUNNING, None);
    run.status = None;
    run.snapshot = None;
    run.last_query = None;
    run
}
pub fn terminal_start_only() -> RunRecord {
    let mut run = record(CANCELLED, None);
    run.snapshot = None;
    run.last_query = None;
    run.observation = Observation::Watching;
    run
}
pub fn summary_states() -> Vec<RunRecord> {
    let mut requested = record(RUNNING, None);
    requested.result = ResultState::Requested;
    let mut previous = record(RUNNING, None);
    previous.result = ResultState::PreviousAttempt;
    vec![
        record(RUNNING, None),
        requested,
        previous,
        summary_unavailable(),
        record(CANCELLED, Some(PASSED_ZERO)),
        record(ERROR, Some(NOT_FOUND)),
        record(ERROR, Some(REJECTED)),
        record(ERROR, Some(INVALID)),
    ]
}
