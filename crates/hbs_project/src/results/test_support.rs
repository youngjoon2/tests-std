#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Minimal records for branches the product cannot construct. Consumer scenes
//! continue to use the shared fixture at the public model boundary.
use super::*;
use serde_json::json;

pub(super) fn record(status: &str, summary: Option<&str>) -> RunRecord {
    let message = |data: &str| {
        ResultMessage::parse(json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":format!(r#"{{"schema_version":1,"ok":true,"data":{data}}}"#)}]}}).to_string().as_bytes()).unwrap()
    };
    let job = JobId::from_saved("FAKE-text-job".into());
    let GetJobOutcome::Snapshot(snapshot) =
        GetJobOutcome::decode(&message(&json!({"status":status}).to_string()), &job)
    else {
        panic!()
    };
    let summary = summary.map(message);
    RunRecord {
        id: RunId(1),
        source: RunSource {
            path: "C:/FAKE/source.csv".into(),
            bytes: Arc::from(b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n".as_slice()),
            revision_label: "FAKE".into(), revision: None, stamp: None, authoring: None,
        },
        input: MockRun { script: "C:/FAKE/source.csv".into(), bench_config: None, elf_path: None, report: None },
        start: StartState::Started, start_evidence: Evidence::default(),
        job: Some(job), status: Some(snapshot.status.clone()), observation: Observation::Terminal,
        last_query: Some(GetJobOutcome::Snapshot(snapshot.clone())), query_evidence: Evidence::default(),
        snapshot: Some(snapshot.clone()), snapshot_evidence: Evidence::default(),
        cancel_attempted: false, cancel_outcome: None, cancel_evidence: Evidence::default(),
        summary_attempted: summary.is_some(), result: summary.as_ref().map(|m| ResultState::Received(Box::new(SummaryOutcome::decode(m, &snapshot)))).unwrap_or(ResultState::BeforeSummary),
        summary_evidence: Evidence { response: summary.map(|m| m.raw().into()), ..Evidence::default() },
        disagreement: None, retained: true, debug_start: None, debug: None, debug_error: None,
    }
}
