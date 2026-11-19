//! Studio state format 3 (reads 1, 2 and 3). These keys describe local checkpoints, not hilbench
//! protocol fields. Raw client arguments and JSON-RPC responses are opaque text;
//! only hbs_hilbench decoders interpret the latter. Missing optional values are
//! omitted, never null. Store rejects duplicate JSON keys before this layer.
//!
//! `phase` is intent/unknown/job; every saved row is retained. A prior summary
//! attempt is restored as PreviousAttempt, never retried. The last successful
//! observation has separate evidence because a later query may fail/not-find.

use super::*;
use hbs_rpc::{Message, MessageKind, mcp::McpError};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub(super) fn encode(
    workspace: &Path,
    records: &[RunRecord],
    next: u64,
) -> Result<Value, RunError> {
    let identity = workspace_identity(workspace).map_err(invalid)?;
    let saved = records
        .iter()
        .filter(|record| record.retained)
        .map(encode_record)
        .collect::<Result<Vec<_>, _>>()?;
    let value = json!({
        "format": 3,
        "workspace": identity,
        "next": next,
        "runs": saved,
    });
    // Do not write a checkpoint which the next process would have to reject.
    decode(&value, workspace).map_err(invalid)?;
    Ok(value)
}

fn encode_record(record: &RunRecord) -> Result<Value, RunError> {
    let phase = match record.start {
        StartState::Requesting => "intent",
        StartState::Unknown => "unknown",
        StartState::Started => "job",
        StartState::NotStarted(_)
        | StartState::Unavailable(_)
        | StartState::DebugUnavailable(_) => {
            return Err(invalid("a non-started run cannot be retained"));
        }
    };
    let text = std::str::from_utf8(&record.source.bytes)
        .map_err(|error| invalid(format!("run source is not UTF-8: {error}")))?;
    let mut input = Map::new();
    input.insert(
        "script_path".into(),
        Value::String(path_text(&record.input.script)?),
    );
    if let Some(path) = &record.input.bench_config {
        input.insert("selected_bench".into(), Value::String(path_text(path)?));
    }
    if let Some(path) = &record.input.elf_path {
        input.insert("selected_image".into(), Value::String(path_text(path)?));
    }
    if let Some(report) = &record.input.report {
        input.insert("selected_report".into(), Value::String(report.clone()));
    }
    let mut saved = Map::new();
    saved.insert("local_id".into(), json!(record.id.0));
    saved.insert("phase".into(), json!(phase));
    saved.insert(
        "source".into(),
        json!({
            "path": path_text(&record.source.path)?,
            "text": text,
            "revision": record.source.revision_label,
        }),
    );
    saved.insert("input".into(), Value::Object(input));
    if let Some(debug) = &record.debug_start {
        saved.insert("debug_start".into(), json!({
            "entry_pause": debug.pause_on_entry,
            "initial_slots": debug.breakpoints.keys().map(|key| [key.tc, key.sequence]).collect::<Vec<_>>(),
        }));
    }
    if let Some(authoring) = &record.source.authoring {
        let text = std::str::from_utf8(&authoring.bytes)
            .map_err(|error| invalid(format!("authoring source is not UTF-8: {error}")))?;
        if let Some(Value::Object(source)) = saved.get_mut("source") {
            source.insert(
                "authoring".into(),
                json!({ "path": path_text(&authoring.path)?, "text": text }),
            );
        }
    }
    saved.insert("start".into(), evidence_value(&record.start_evidence));
    saved.insert("last_query".into(), evidence_value(&record.query_evidence));
    saved.insert("cancel_sent".into(), json!(record.cancel_attempted));
    saved.insert("cancel".into(), evidence_value(&record.cancel_evidence));
    saved.insert("summary_sent".into(), json!(record.summary_attempted));
    saved.insert("summary".into(), evidence_value(&record.summary_evidence));
    if let Some(id) = &record.job {
        saved.insert("remote_id".into(), json!(id.as_str()));
    }
    if let Some(snapshot) = &record.snapshot {
        let message = evidence_message(&record.snapshot_evidence)
            .map_err(invalid)?
            .ok_or_else(|| invalid("an observation has no source response"))?;
        match GetJobOutcome::decode(&message, &snapshot.id) {
            GetJobOutcome::Snapshot(decoded) if &decoded == snapshot => {}
            _ => return Err(invalid("observation does not match its source response")),
        }
        saved.insert("observed".into(), evidence_value(&record.snapshot_evidence));
    }
    Ok(Value::Object(saved))
}

pub(super) fn decode(value: &Value, workspace: &Path) -> Result<(Vec<RunRecord>, u64), String> {
    let root = object(
        value,
        &["format", "workspace", "next", "runs"],
        &[],
        "state",
    )?;
    let format = integer(root, "format")?;
    if !matches!(format, 1..=3) {
        return Err("unsupported run-state format".into());
    }
    if string(root, "workspace")? != workspace_identity(workspace)? {
        return Err("run-state workspace identity does not match".into());
    }
    let next = integer(root, "next")?;
    if next == 0 {
        return Err("next local run identifier must be positive".into());
    }
    let rows = root
        .get("runs")
        .and_then(Value::as_array)
        .ok_or_else(|| "runs must be an array".to_owned())?;
    let mut ids = BTreeSet::new();
    let mut records = Vec::with_capacity(rows.len());
    for row in rows {
        let record = decode_record(row, format)?;
        if record.id.0 == 0 || record.id.0 >= next || !ids.insert(record.id.0) {
            return Err("duplicate, zero, or out-of-sequence local run identifier".into());
        }
        records.push(record);
    }
    Ok((records, next))
}

fn decode_record(value: &Value, format: u64) -> Result<RunRecord, String> {
    let row = object(
        value,
        &[
            "local_id",
            "phase",
            "source",
            "input",
            "start",
            "last_query",
            "cancel_sent",
            "cancel",
            "summary_sent",
            "summary",
        ],
        if format == 3 {
            &["remote_id", "observed", "debug_start"]
        } else {
            &["remote_id", "observed"]
        },
        "run",
    )?;
    let source = object(
        field(row, "source")?,
        &["path", "text", "revision"],
        if format >= 2 { &["authoring"] } else { &[] },
        "source",
    )?;
    let source_path = PathBuf::from(string(source, "path")?);
    if !source_path.is_absolute() {
        return Err("source path must be absolute".into());
    }
    let text = string(source, "text")?;
    if text.len() as u64 > crate::MAX_FILE_BYTES {
        return Err("saved source exceeds the document byte limit".into());
    }
    let revision = string(source, "revision")?;
    if revision.is_empty() {
        return Err("saved revision display is empty".into());
    }
    let authoring = source
        .get("authoring")
        .map(|value| -> Result<RunAuthoringSource, String> {
            let source = object(value, &["path", "text"], &[], "authoring source")?;
            let path = PathBuf::from(string(source, "path")?);
            if !path.is_absolute() {
                return Err("authoring source path must be absolute".into());
            }
            let bytes = string(source, "text")?.as_bytes();
            if bytes.len() as u64 > crate::MAX_FILE_BYTES {
                return Err("authoring source exceeds the document byte limit".into());
            }
            Ok(RunAuthoringSource {
                path,
                bytes: Arc::from(bytes),
            })
        })
        .transpose()?;
    let input = object(
        field(row, "input")?,
        &["script_path"],
        &["selected_bench", "selected_image", "selected_report"],
        "input",
    )?;
    let script = PathBuf::from(string(input, "script_path")?);
    if script != source_path {
        return Err("saved input script differs from saved source path".into());
    }
    let input = MockRun {
        script,
        bench_config: optional_string(input, "selected_bench")?.map(PathBuf::from),
        elf_path: optional_string(input, "selected_image")?.map(PathBuf::from),
        report: optional_string(input, "selected_report")?.map(str::to_owned),
    };
    let start_evidence = read_evidence(field(row, "start")?)?;
    let query_evidence = read_evidence(field(row, "last_query")?)?;
    let cancel_evidence = read_evidence(field(row, "cancel")?)?;
    let summary_evidence = read_evidence(field(row, "summary")?)?;
    let cancel_attempted = boolean(row, "cancel_sent")?;
    let summary_attempted = boolean(row, "summary_sent")?;
    let job = optional_string(row, "remote_id")?.map(|raw| JobId::from_saved(raw.to_owned()));
    let phase = string(row, "phase")?;
    let (start, mut status) = match phase {
        "job" => {
            let id = job
                .as_ref()
                .ok_or_else(|| "job checkpoint has no identifier".to_owned())?;
            if start_evidence.detail.is_some() {
                return Err("confirmed start carries failure diagnostics".into());
            }
            let message = evidence_message(&start_evidence)?
                .ok_or_else(|| "job checkpoint has no start response".to_owned())?;
            match StartOutcome::decode(&message) {
                StartOutcome::Started(started) if &started.id == id => {
                    (StartState::Started, Some(started.status))
                }
                _ => return Err("saved job identifier is not proven by its start response".into()),
            }
        }
        "intent" | "unknown" => {
            if job.is_some() {
                return Err("unresolved start cannot carry a confirmed job".into());
            }
            if phase == "intent" && !empty(&start_evidence) {
                return Err("pre-send intent cannot carry a completed start response".into());
            }
            // MCP validation failures may contain a superficially valid domain
            // envelope. Never promote that rejected transport result to a job.
            if start_evidence.detail.is_none()
                && let Some(message) = evidence_message(&start_evidence)?
                && !matches!(StartOutcome::decode(&message), StartOutcome::Unknown(_))
            {
                return Err("unresolved start contradicts its response".into());
            }
            (StartState::Unknown, None)
        }
        _ => return Err("unsupported run checkpoint phase".into()),
    };
    let snapshot_evidence = match row.get("observed") {
        Some(value) => read_evidence(value)?,
        None => Evidence::default(),
    };
    let snapshot = if row.contains_key("observed") {
        let id = job
            .as_ref()
            .ok_or_else(|| "observation has no confirmed job".to_owned())?;
        if snapshot_evidence.detail.is_some() {
            return Err("confirmed observation carries failure diagnostics".into());
        }
        let message = evidence_message(&snapshot_evidence)?
            .ok_or_else(|| "observation has no source response".to_owned())?;
        match GetJobOutcome::decode(&message, id) {
            GetJobOutcome::Snapshot(snapshot) => {
                status = Some(snapshot.status.clone());
                Some(snapshot)
            }
            _ => return Err("saved observation is not a valid job snapshot".into()),
        }
    } else {
        None
    };
    let last_query =
        match evidence_message(&query_evidence)?.filter(|_| query_evidence.detail.is_none()) {
            Some(message) => {
                let id = job
                    .as_ref()
                    .ok_or_else(|| "query evidence has no confirmed job".to_owned())?;
                Some(GetJobOutcome::decode(&message, id))
            }
            None => None,
        };
    if let Some(GetJobOutcome::Snapshot(latest)) = &last_query
        && snapshot.as_ref() != Some(latest)
    {
        return Err("latest query snapshot differs from retained observation".into());
    }
    if job.is_none() && (!empty(&query_evidence) || cancel_attempted || summary_attempted) {
        return Err("unresolved start cannot have job operations".into());
    }
    if !cancel_attempted && !empty(&cancel_evidence) {
        return Err("cancellation evidence without an attempt".into());
    }
    if !summary_attempted && !empty(&summary_evidence) {
        return Err("summary evidence without an attempt".into());
    }
    if summary_attempted
        && !snapshot
            .as_ref()
            .is_some_and(|job| job.status.is_terminal())
    {
        return Err("summary attempt without a terminal observation".into());
    }
    let cancel_outcome = if cancel_attempted && cancel_evidence.detail.is_none() {
        evidence_message(&cancel_evidence)?.map(|message| CancelOutcome::decode(&message))
    } else {
        None
    };
    let debug_start = row
        .get("debug_start")
        .map(|value| -> Result<DebugStartMetadata, String> {
            let value = object(value, &["entry_pause", "initial_slots"], &[], "debug start")?;
            let slots = field(value, "initial_slots")?
                .as_array()
                .ok_or("initial slots must be an array")?;
            let keys = slots
                .iter()
                .map(|value| {
                    let pair = value
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or("initial slot must be a pair")?;
                    Ok(hbs_plan::SlotKey {
                        tc: pair[0].as_u64().ok_or("invalid initial TC")?,
                        sequence: pair[1].as_u64().ok_or("invalid initial Sequence")?,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let breakpoints = hbs_debug::SlotBreakpoints::new(keys.iter().copied());
            if breakpoints.keys().collect::<Vec<_>>() != keys {
                return Err("initial slots must be sorted and unique".into());
            }
            Ok(DebugStartMetadata {
                pause_on_entry: boolean(value, "entry_pause")?,
                breakpoints,
            })
        })
        .transpose()?;
    Ok(RunRecord {
        id: RunId(integer(row, "local_id")?),
        source: RunSource {
            path: source_path,
            bytes: Arc::from(text.as_bytes()),
            revision_label: revision.to_owned(),
            revision: None,
            stamp: None,
            authoring,
        },
        input,
        start,
        start_evidence,
        job,
        status,
        observation: Observation::Stopped,
        last_query,
        query_evidence,
        snapshot,
        snapshot_evidence,
        cancel_attempted,
        cancel_outcome,
        cancel_evidence,
        summary_attempted,
        result: if summary_attempted {
            ResultState::PreviousAttempt
        } else {
            ResultState::BeforeSummary
        },
        summary_evidence,
        disagreement: None,
        retained: true,
        debug_start,
        debug: None,
        debug_error: None,
    })
}

fn workspace_identity(workspace: &Path) -> Result<String, String> {
    let canonical = std::fs::canonicalize(workspace)
        .map_err(|error| format!("resolve run-state workspace: {error}"))?;
    canonical
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| "run-state workspace is not Unicode".into())
}

fn path_text(path: &Path) -> Result<String, RunError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| RunError::NonUnicodePath(path.to_path_buf()))
}

fn invalid(reason: impl Into<String>) -> RunError {
    RunError::Storage(StoreError {
        path: None,
        reason: reason.into(),
        raw: None,
    })
}

fn object<'a>(
    value: &'a Value,
    required: &[&str],
    optional: &[&str],
    name: &str,
) -> Result<&'a Map<String, Value>, String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("{name} must be an object"))?;
    for key in required {
        if !object.contains_key(*key) {
            return Err(format!("{name} is missing {key}"));
        }
    }
    for key in object.keys() {
        if !required.contains(&key.as_str()) && !optional.contains(&key.as_str()) {
            return Err(format!("{name} has unsupported field {key}"));
        }
    }
    Ok(object)
}

fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    object.get(key).ok_or_else(|| format!("missing {key}"))
}

fn string<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    field(object, key)?
        .as_str()
        .ok_or_else(|| format!("{key} must be a string"))
}

fn optional_string<'a>(
    object: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a str>, String> {
    object
        .get(key)
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| format!("{key} must be a string"))
        })
        .transpose()
}

fn integer(object: &Map<String, Value>, key: &str) -> Result<u64, String> {
    field(object, key)?
        .as_u64()
        .ok_or_else(|| format!("{key} must be an unsigned integer"))
}

fn boolean(object: &Map<String, Value>, key: &str) -> Result<bool, String> {
    field(object, key)?
        .as_bool()
        .ok_or_else(|| format!("{key} must be a boolean"))
}

fn evidence_value(evidence: &Evidence) -> Value {
    let mut value = Map::new();
    for (key, text) in [
        ("arguments", &evidence.arguments),
        ("response", &evidence.response),
        ("detail", &evidence.detail),
    ] {
        if let Some(text) = text {
            value.insert(key.into(), Value::String(text.clone()));
        }
    }
    Value::Object(value)
}

fn read_evidence(value: &Value) -> Result<Evidence, String> {
    let value = object(value, &[], &["arguments", "response", "detail"], "evidence")?;
    let evidence = Evidence {
        arguments: optional_string(value, "arguments")?.map(str::to_owned),
        response: optional_string(value, "response")?.map(str::to_owned),
        detail: optional_string(value, "detail")?.map(str::to_owned),
    };
    if let Some(arguments) = &evidence.arguments {
        if arguments.len() > hbs_rpc::MAX_LINE_BYTES {
            return Err("saved request arguments exceed the transport frame limit".into());
        }
        let raw: Box<hbs_rpc::RawValue> = serde_json::from_str(arguments)
            .map_err(|error| format!("saved arguments are not JSON: {error}"))?;
        hbs_rpc::object_fields(&raw)
            .map_err(|error| format!("saved arguments are not an unambiguous object: {error:?}"))?;
    }
    evidence_message(&evidence)?;
    Ok(evidence)
}

fn evidence_message(evidence: &Evidence) -> Result<Option<Message>, String> {
    evidence
        .response
        .as_ref()
        .map(|response| {
            let message = Message::parse(response.as_bytes()).map_err(|error| {
                format!("saved response is not a valid transport frame: {error}")
            })?;
            if !matches!(message.kind, MessageKind::Response { .. }) {
                return Err("saved evidence is not a response".into());
            }
            Ok(message)
        })
        .transpose()
}

fn empty(evidence: &Evidence) -> bool {
    evidence.arguments.is_none() && evidence.response.is_none() && evidence.detail.is_none()
}

pub(super) fn evidence(
    arguments: &str,
    response: Option<&Message>,
    failure: Option<&JobFailure>,
) -> Evidence {
    Evidence {
        arguments: Some(arguments.to_owned()),
        response: response
            .or_else(|| failure.and_then(failure_message))
            .map(|message| message.raw().to_owned()),
        detail: failure.map(|failure| format!("{failure:?}")),
    }
}

fn failure_message(failure: &JobFailure) -> Option<&Message> {
    let JobFailure::Mcp(error) = failure else {
        return None;
    };
    match error {
        McpError::ToolsUnavailable { initialization } => Some(initialization),
        McpError::Rejected { response, .. }
        | McpError::UnsupportedVersion { response, .. }
        | McpError::InvalidResult { response, .. }
        | McpError::Pagination { response, .. } => Some(response),
        McpError::Transport(_)
        | McpError::NoResponse(_)
        | McpError::NotReady
        | McpError::InitializationAlreadyStarted
        | McpError::InvalidArguments { .. } => None,
    }
}

pub(super) fn start_evidence(response: &JobResponse<StartRecord, StartOutcome>) -> Evidence {
    let failure = match &response.outcome {
        StartOutcome::Unknown(failure) => Some(failure),
        _ => None,
    };
    evidence(
        response.request.call.arguments.as_str(),
        response.response.as_ref(),
        failure,
    )
}

pub(super) fn query_evidence(response: &JobResponse<JobRecord, GetJobOutcome>) -> Evidence {
    let failure = match &response.outcome {
        GetJobOutcome::Failed(failure) => Some(failure),
        _ => None,
    };
    evidence(
        response.request.arguments.as_str(),
        response.response.as_ref(),
        failure,
    )
}

pub(super) fn cancel_evidence(response: &JobResponse<JobRecord, CancelOutcome>) -> Evidence {
    let failure = match &response.outcome {
        CancelOutcome::Unknown(failure) => Some(failure),
        _ => None,
    };
    evidence(
        response.request.arguments.as_str(),
        response.response.as_ref(),
        failure,
    )
}

pub(super) fn summary_evidence(response: &JobResponse<SummaryRecord, SummaryOutcome>) -> Evidence {
    let failure = match &response.outcome {
        SummaryOutcome::Failed(failure) => Some(failure),
        _ => None,
    };
    evidence(
        response.request.call.arguments.as_str(),
        response.response.as_ref(),
        failure,
    )
}

#[cfg(all(test, windows))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn workspace() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    fn checkpoint() -> Value {
        json!({
            "format": 1,
            "workspace": workspace_identity(workspace()).unwrap(),
            "next": 2,
            "runs": [{
                "local_id": 1,
                "phase": "intent",
                "source": {
                    "path": "C:/fake-workspace/fake.csv",
                    "text": "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,Fake,,,가짜\n",
                    "revision": "Revision(7)",
                },
                "input": {"script_path": "C:/fake-workspace/fake.csv", "selected_report": ""},
                "start": {},
                "last_query": {},
                "cancel_sent": false,
                "cancel": {},
                "summary_sent": false,
                "summary": {},
            }],
        })
    }

    fn response(envelope: Value) -> String {
        serde_json::to_string(&json!({
            "jsonrpc": "2.0", "id": "fake-response",
            "result": {"content": [{"type": "text", "text": envelope.to_string()}]},
        }))
        .unwrap()
    }

    fn started_checkpoint() -> Value {
        let mut value = checkpoint();
        let row = &mut value["runs"][0];
        row["phase"] = json!("job");
        row["remote_id"] = json!(" 가짜 \"job\" ");
        row["start"] = json!({
            "arguments": " {} ",
            "response": response(json!({"schema_version":1,"ok":true,"data":{
                "job_id":" 가짜 \"job\" ","status":"queued"
            }})),
        });
        value
    }

    #[test]
    fn interrupted_intent_reopens_unknown_with_exact_source_and_opaque_revision() {
        // T053 decisions 3/5; I7, I9, HC-123: no send is inferred from an intent.
        let value = checkpoint();
        let (records, next) = decode(&value, workspace()).unwrap();
        assert_eq!(next, 2);
        assert_eq!(records.len(), 1);
        let record = &records[0];
        assert!(matches!(record.start, StartState::Unknown));
        assert!(record.blocks_start());
        assert_eq!(record.observation, Observation::Stopped);
        assert_eq!(
            record.source.bytes.as_ref(),
            value["runs"][0]["source"]["text"]
                .as_str()
                .unwrap()
                .as_bytes()
        );
        assert_eq!(record.source.revision_label, "Revision(7)");
        assert_eq!(record.source.revision, None);
        assert!(record.source.stamp.is_none());
        assert_eq!(record.input.report.as_deref(), Some(""));
        assert!(record.input.bench_config.is_none());
        assert!(record.input.elf_path.is_none());
        let encoded = encode(workspace(), &records, next).unwrap();
        assert_eq!(encoded["runs"][0]["source"], value["runs"][0]["source"]);
        assert_eq!(encoded["runs"][0]["phase"], "unknown");
    }

    #[test]
    fn version_two_retains_authoring_bytes_and_strictly_reads_both_versions() {
        let legacy = checkpoint();
        let (old, _) = decode(&legacy, workspace()).unwrap();
        assert!(old[0].source.authoring.is_none());
        let mut value = checkpoint();
        value["format"] = json!(2);
        value["runs"][0]["source"]["revision"] = json!("r7");
        value["runs"][0]["source"]["authoring"] = json!({
            "path": "C:/fake-workspace/fake.hbtc",
            "text": "\u{feff}# fake\r\ntc 1\n  slot 1\n    Fake",
        });
        let (records, next) = decode(&value, workspace()).unwrap();
        let source = &records[0].source;
        assert_eq!(source.revision_label, "r7");
        assert_eq!(
            source.authoring.as_ref().unwrap().bytes.as_ref(),
            "\u{feff}# fake\r\ntc 1\n  slot 1\n    Fake".as_bytes()
        );
        let encoded = encode(workspace(), &records, next).unwrap();
        assert_eq!(encoded["format"], 3);
        assert_eq!(encoded["runs"][0]["source"], value["runs"][0]["source"]);
        let (restored, _) = decode(&encoded, workspace()).unwrap();
        assert!(restored[0].source.stamp.is_none());
        assert_eq!(
            restored[0].source.authoring.as_ref().unwrap().path,
            Path::new("C:/fake-workspace/fake.hbtc")
        );
        for format in [1, 4, 99] {
            let mut bad = value.clone();
            bad["format"] = json!(format);
            assert!(decode(&bad, workspace()).is_err());
        }
        for invalid in [
            Value::Null,
            json!({"path":"relative.hbtc","text":""}),
            json!({"path":"C:/fake-workspace/fake.hbtc"}),
            json!({"path":"C:/fake-workspace/fake.hbtc","text":"", "extra":true}),
            json!({"path":"C:/fake-workspace/fake.hbtc","text":7}),
        ] {
            let mut bad = value.clone();
            bad["runs"][0]["source"]["authoring"] = invalid;
            assert!(decode(&bad, workspace()).is_err());
        }
    }

    #[test]
    fn malformed_identity_schema_references_and_optional_nulls_fail_closed() {
        // T053 decision 3 / acceptance 5: never substitute an empty run list.
        let mut bad = Vec::new();
        let mut value = checkpoint();
        value["format"] = json!(99);
        bad.push(value);
        let mut value = checkpoint();
        value["workspace"] = json!("fake-other-workspace");
        bad.push(value);
        let mut value = checkpoint();
        value["unknown"] = json!(true);
        bad.push(value);
        let mut value = checkpoint();
        value["next"] = json!(1);
        bad.push(value);
        let mut value = checkpoint();
        value["runs"][0]["local_id"] = json!(0);
        bad.push(value);
        let mut value = checkpoint();
        let duplicate = value["runs"][0].clone();
        value["runs"].as_array_mut().unwrap().push(duplicate);
        bad.push(value);
        let mut value = checkpoint();
        value["runs"][0]["input"]["selected_image"] = Value::Null;
        bad.push(value);
        let mut value = checkpoint();
        value["runs"][0]["source"]["text"] = json!(12);
        bad.push(value);
        let mut value = checkpoint();
        value["runs"][0]["input"]["script_path"] = json!("C:/fake-workspace/other.csv");
        bad.push(value);
        let mut value = checkpoint();
        value["runs"][0]["summary_sent"] = json!(true);
        bad.push(value);
        let mut value = started_checkpoint();
        value["runs"][0]["remote_id"] = json!("fake-other-job");
        bad.push(value);
        for value in bad {
            assert!(
                decode(&value, workspace()).is_err(),
                "accepted malformed checkpoint: {value}"
            );
        }
    }

    #[test]
    fn terminal_evidence_survives_later_not_found_without_summary_retry() {
        // Decisions 4/5; HC-220/223: late query failure does not erase a prior
        // terminal observation, and a persisted summary attempt is not resent.
        let mut value = started_checkpoint();
        let terminal = response(json!({"schema_version":1,"ok":true,"data":{
            "job_id":" 가짜 \"job\" ","status":"passed","exit_code":0
        }}));
        let missing = response(json!({"schema_version":1,"ok":false,"error":{
            "code":"not_found","message":"fake expired lookup"
        }}));
        let row = &mut value["runs"][0];
        row["observed"] = json!({"arguments":"{}","response":terminal});
        row["last_query"] = json!({"arguments":"{}","response":missing});
        row["summary_sent"] = json!(true);
        row["summary"] = json!({"detail":"fake previous attempt without response"});
        let (records, _) = decode(&value, workspace()).unwrap();
        let record = &records[0];
        assert_eq!(record.job.as_ref().unwrap().as_str(), " 가짜 \"job\" ");
        assert_eq!(record.observation, Observation::Stopped);
        assert!(record.terminal_observed());
        assert!(!record.blocks_start());
        assert!(matches!(
            record.last_query,
            Some(GetJobOutcome::NotFound(_))
        ));
        assert!(matches!(record.result, ResultState::PreviousAttempt));
        assert_eq!(
            record.snapshot_evidence.response.as_deref(),
            Some(terminal.as_str())
        );
        let encoded = encode(workspace(), &records, 2).unwrap();
        assert_eq!(encoded["runs"][0]["observed"]["response"], terminal);
        assert_eq!(encoded["runs"][0]["last_query"]["response"], missing);
    }

    #[test]
    fn mcp_failure_cannot_be_promoted_by_a_superficially_valid_domain_envelope() {
        // HC-219: a client-level rejected response remains unknown even if its
        // embedded domain envelope looks like Started to the domain-only decoder.
        let mut value = started_checkpoint();
        let row = &mut value["runs"][0];
        row.as_object_mut().unwrap().remove("remote_id");
        row["phase"] = json!("unknown");
        row["start"]["detail"] = json!("fake MCP envelope rejection");
        let (records, _) = decode(&value, workspace()).unwrap();
        assert!(records[0].job.is_none());
        assert!(records[0].blocks_start());
        assert!(matches!(records[0].start, StartState::Unknown));
        assert_eq!(
            records[0].start_evidence.detail.as_deref(),
            Some("fake MCP envelope rejection")
        );
    }

    #[test]
    fn evidence_keeps_nested_mcp_rejection_and_rejects_nonresponse_or_large_frames() {
        // ER-2 / HC-219: MCP errors may own the only received original Message.
        let raw = response(json!({"schema_version":1,"ok":true,"data":{
            "job_id":"fake-id","status":"queued"
        }}));
        let message = Message::parse(raw.as_bytes()).unwrap();
        let failure = JobFailure::Mcp(McpError::Rejected {
            operation: hbs_rpc::mcp::Operation::CallTool,
            response: Box::new(message),
        });
        let captured = evidence(" {} ", None, Some(&failure));
        assert_eq!(captured.arguments.as_deref(), Some(" {} "));
        assert_eq!(captured.response.as_deref(), Some(raw.as_str()));
        assert!(captured.detail.as_deref().unwrap().contains("Rejected"));
        assert!(
            read_evidence(
                &json!({"response": "{\"jsonrpc\":\"2.0\",\"method\":\"fake-notification\"}"})
            )
            .is_err()
        );
        assert!(
            read_evidence(&json!({"response": " ".repeat(hbs_rpc::MAX_LINE_BYTES + 1)})).is_err()
        );
    }
}
