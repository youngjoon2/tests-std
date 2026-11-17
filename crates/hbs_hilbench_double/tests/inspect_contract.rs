// 대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// Expectations: HC-207..212, interface 7 §9, double README "MCP 검사 서버".
// Only public client APIs and the built double are used; no wire/fixture imports.
#![allow(clippy::expect_used)]

use futures::{Future, Stream, StreamExt, executor::block_on, future::poll_fn};
use hbs_hilbench::{
    BuildInspection, Contract, ContractStatus, ErrorKind, Excerpt, InspectDiagnostic,
    InspectOutcome, InspectPathProblem, InspectResponse, InspectTruncation, Inspection,
    InspectionScope, Query, Reply, Request, SessionReady, SessionRequest, ShapeProblem, Surrogate,
    Unavailable, UnavailableReason,
};
use serde_json::{Value, json, value::RawValue};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fmt::Debug,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
    task::Poll,
};

static DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct Double {
    directory: PathBuf,
    workspace: PathBuf,
    executable: PathBuf,
    file: PathBuf,
}

impl Double {
    fn new(scenario: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crates")
            .parent()
            .expect("workspace");
        let directory = root.join("target").join(format!(
            "검사 계약 시험 {} {}",
            std::process::id(),
            DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        let workspace = directory.join("작업 폴더 w");
        fs::create_dir_all(&workspace).expect("create own workspace before connect");
        let stem = if scenario == "normal" {
            "hbs_hilbench_double".to_owned()
        } else {
            format!("hbs_hilbench_double-{scenario}")
        };
        let executable = directory
            .join(stem)
            .with_extension(std::env::consts::EXE_EXTENSION);
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable)
            .expect("copy built double");
        let file = workspace.join("가짜 검사 파일.csv");
        fs::write(
            &file,
            b"TC#,Sequence,Command,Params,WindowTime,Description\n",
        )
        .expect("fake CSV");
        Self {
            directory,
            workspace,
            executable,
            file,
        }
    }

    fn request(&self) -> SessionRequest {
        let request = SessionRequest::new(Some(self.executable.clone()), self.workspace.clone())
            .expect("explicit native executable and absolute workspace");
        // HC-005/210/212; interface 7 §9.1: actual argv, CWD, cooperative ownership.
        let spec = request.launch_spec();
        assert_eq!(spec.executable, self.executable);
        assert_eq!(spec.cwd, self.workspace);
        assert_eq!(
            spec.args,
            vec![
                OsString::from("mcp"),
                "serve".into(),
                "--workspace".into(),
                self.workspace.clone().into_os_string()
            ]
        );
        assert_eq!(format!("{:?}", spec.termination), "Cooperative");
        assert_session_contracts(request.contracts());
        request
    }
}

impl Drop for Double {
    fn drop(&mut self) {
        // Only this test's constructed directory under this worktree's target.
        fs::remove_dir_all(&self.directory).expect("remove completed test directory");
    }
}

// Only futures is approved as a new dev dependency (T030 decision 3).
// RPC types are exposed by hbs_hilbench but not re-exported. Infer stream types;
// inspect their public Debug variants at that boundary, as T024 does for RPC.
// Domain enums/fields below use typed matches. Never infer a kind from a message.
async fn drive<S, F>(events: &mut S, future: F, journal: &mut Vec<String>) -> F::Output
where
    S: Stream + Unpin,
    S::Item: Debug,
    F: Future,
{
    drive_to_boundary(events, future, journal, None).await
}

// The no-tools double sends list response -> boundary -> ping, in that order.
// Once the boundary is consumed, only prepare is polled until it returns. This
// also covers a list response arriving BETWEEN the future and event polls: the
// ping cannot be answered before preparation has either succeeded or failed.
async fn drive_to_boundary<S, F>(
    events: &mut S,
    future: F,
    journal: &mut Vec<String>,
    boundary: Option<&str>,
) -> F::Output
where
    S: Stream + Unpin,
    S::Item: Debug,
    F: Future,
{
    futures::pin_mut!(future);
    let mut paused = false;
    poll_fn(|cx| {
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            if paused {
                return Poll::Pending;
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(event)) => {
                    let event = format!("{event:?}");
                    paused = boundary.is_some_and(|method| is_notification(&event, method));
                    journal.push(event);
                }
                Poll::Ready(None) | Poll::Pending => return Poll::Pending,
            }
        }
    })
    .await
}

fn is_notification(event: &str, method: &str) -> bool {
    event.starts_with("Transport(Message(")
        && event.contains(&format!("Notification {{ method: {method:?} }}"))
}

async fn confirm_ready_input<S>(events: &mut S, journal: &mut Vec<String>) -> bool
where
    S: Stream + Unpin,
    S::Item: Debug,
{
    // README's confirmation is emitted only after the double receives the
    // matching empty ping reply. A local write receipt alone is insufficient.
    while let Some(event) = events.next().await {
        let event = format!("{event:?}");
        let confirmed = is_notification(&event, "notifications/placeholder-ready-confirmed");
        journal.push(event);
        if confirmed {
            return true;
        }
    }
    false
}

// Interface 7 §9.5: exact order and status, independent of the implementation's list.
const DOCUMENTED: &[&str] = &[
    "HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-095", "HC-102",
    "HC-103", "HC-107", "HC-109",
];
const ASSUMED: &[&str] = &[
    "HC-163", "HC-164", "HC-166", "HC-167", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207",
    "HC-208", "HC-209", "HC-210", "HC-211", "HC-212",
];

// Interface 7 §9.5 + §10.6: the session uses the sorted union, not the
// inspection-only list. These IDs are transcribed from those two document lists.
const SESSION_DOCUMENTED: &[&str] = &[
    "HC-005", "HC-077", "HC-082", "HC-085", "HC-086", "HC-087", "HC-088", "HC-089", "HC-090",
    "HC-092", "HC-094", "HC-095", "HC-096", "HC-097", "HC-098", "HC-099", "HC-100", "HC-101",
    "HC-102", "HC-103", "HC-107", "HC-108", "HC-109",
];
const SESSION_ASSUMED: &[&str] = &[
    "HC-163", "HC-164", "HC-165", "HC-166", "HC-167", "HC-168", "HC-169", "HC-170", "HC-171",
    "HC-173", "HC-192", "HC-193", "HC-196", "HC-200", "HC-207", "HC-208", "HC-209", "HC-210",
    "HC-211", "HC-212", "HC-215", "HC-216", "HC-217", "HC-218", "HC-219", "HC-220", "HC-221",
    "HC-222",
];

fn assert_inspect_contracts(contracts: &[Contract]) {
    assert_contracts(contracts, DOCUMENTED, ASSUMED);
}

fn assert_session_contracts(contracts: &[Contract]) {
    assert_contracts(contracts, SESSION_DOCUMENTED, SESSION_ASSUMED);
}

fn assert_contracts(contracts: &[Contract], documented: &[&str], assumed: &[&str]) {
    assert_eq!(
        contracts.iter().map(|c| c.id).collect::<Vec<_>>(),
        documented
            .iter()
            .chain(assumed)
            .copied()
            .collect::<Vec<_>>()
    );
    for contract in contracts {
        assert_eq!(
            contract.status,
            if documented.contains(&contract.id) {
                ContractStatus::DocumentedUnverified
            } else {
                ContractStatus::AssumedUnverified
            }
        );
    }
}

fn raw_field(raw: &str, key: &str) -> String {
    let fields: BTreeMap<String, Box<RawValue>> = serde_json::from_str(raw).expect("object");
    fields.get(key).expect("required field").get().to_owned()
}

fn raw_envelope(response: &InspectResponse) -> String {
    let message = response.response.as_ref().expect("original MCP Message");
    let result: Value =
        serde_json::from_str(message.field("result").expect("result").get()).expect("result JSON");
    result["content"][0]["text"]
        .as_str()
        .expect("envelope text")
        .to_owned()
}

fn assert_excerpt(excerpt: &Excerpt, raw: &str) {
    // Interface 7 §9.3: exact prefix, never a reserialized or partial success value.
    assert_eq!(excerpt.bytes, raw.as_bytes()[..raw.len().min(512)]);
    assert_eq!(excerpt.truncated, raw.len() > 512);
}

fn assert_ready(ready: &SessionReady, double: &Double, scenario: &str) {
    assert_session_contracts(ready.contracts);
    assert_eq!(ready.workspace, double.workspace);
    // HC-163/209, README initialization and normal descriptor.
    assert_eq!(ready.server.protocol_version(), "2025-11-25");
    assert_eq!(ready.tool_list.pages.len(), 1);
    assert_eq!(
        ready.tool_list.tools.len(),
        match scenario {
            "mcp-no-tools" => 0,
            "mcp-extra-tool" => 2,
            "normal" => 5, // T037 decision 1 / HC-216: inspection + four job tools.
            _ => 1,
        }
    );
    if inspection_unavailable(scenario) {
        assert_tool_unavailable(
            scenario,
            ready
                .inspect
                .as_ref()
                .expect_err("only inspection unavailable"),
        );
    } else {
        let raw = ready.inspect.as_ref().expect("inspection tool available");
        let tool: Value = serde_json::from_str(raw.as_str()).expect("tool JSON");
        assert_eq!(tool["name"], "hilbench_inspect_script");
        assert_eq!(
            tool["inputSchema"],
            json!({"type":"object","properties":{"path":{"type":"string"}},"required":["path"]})
        );
        assert!(
            ready
                .tool_list
                .tools
                .iter()
                .any(|t| t.get() == raw.as_str())
        );
    }
    if scenario == "normal" {
        // T037 decision 1 / HC-216: the normal list now advertises job tools.
        // T030 r2 decision 3: observe availability, do not issue job requests.
        for feature in [&ready.start, &ready.get, &ready.cancel] {
            assert!(feature.is_ok());
        }
    }
    assert!(ready.server.response.field("result").is_some());
    assert!(!ready.server.response.raw().contains("hbstudio_surrogate"));
}

fn assert_record(response: &InspectResponse, ready: &SessionReady, double: &Double) {
    assert_inspect_contracts(response.contracts);
    assert_inspect_contracts(response.outcome.contracts());
    let record = &response.request;
    assert_eq!(record.path, double.file);
    assert_eq!(record.workspace, double.workspace);
    assert_eq!(
        record.sent_path,
        double
            .file
            .to_str()
            .expect("Unicode path")
            .replace('\\', "/")
    );
    assert!(record.sent_path.contains("가짜 검사 파일.csv"));
    assert_eq!(record.protocol_version, "2025-11-25");
    assert_eq!(
        &record.tool,
        ready.inspect.as_ref().expect("inspection tool")
    );
}

fn assert_inspection(inspection: &Inspection, response: &InspectResponse, scenario: &str) {
    // HC-086/211; Q-17; interface 7 §9.3/9.6. Empty is no errors reported, not PASS.
    assert_eq!(inspection.scope, InspectionScope::LimitedStatic);
    assert_eq!(inspection.build, BuildInspection::NotProvided);
    assert!(inspection.limitation().contains("제한된 정적 검사"));
    assert_eq!(
        inspection.truncation,
        match scenario {
            "mcp-truncated" => InspectTruncation::Truncated,
            "mcp-no-truncated" => InspectTruncation::Unknown,
            _ => InspectTruncation::NotTruncated,
        }
    );
    assert_eq!(
        inspection
            .command_samples
            .as_ref()
            .expect("sample raw")
            .as_str(),
        r#"{"placeholder-sample":"placeholder-only"}"#
    );
    if scenario == "mcp-empty-errors" {
        assert!(inspection.errors.is_empty());
        return;
    }
    // README normal data table; HC-211 order, raw location and numeric spelling.
    assert_eq!(inspection.errors.len(), 2);
    assert_eq!(
        inspection.errors[0],
        InspectDiagnostic::Text("placeholder-string-error".into())
    );
    let InspectDiagnostic::Location(location) = &inspection.errors[1] else {
        panic!("second diagnostic must retain its location object");
    };
    assert_eq!(
        location.message.as_deref(),
        if scenario == "mcp-no-message" {
            None
        } else {
            Some("placeholder-location-error")
        }
    );
    assert_eq!(location.line.as_deref(), Some("7"));
    assert_eq!(location.tc.as_deref(), Some("007"));
    assert_eq!(location.sequence.as_deref(), Some("3"));
    assert_eq!(location.command.as_deref(), Some("placeholder-command"));
    assert_eq!(
        location.row_reference(),
        (Some("007"), Some("3"), Some("placeholder-command"))
    );
    let data = raw_field(&raw_envelope(response), "data");
    let errors: Vec<Box<RawValue>> =
        serde_json::from_str(&raw_field(&data, "errors")).expect("raw errors");
    assert_eq!(location.raw.as_str(), errors[1].get());
    for diagnostic in &inspection.errors {
        assert_eq!(diagnostic.source(), "hilbench 검사(inspect)");
    }
    if scenario == "mcp-no-message" {
        let location: Value = serde_json::from_str(location.raw.as_str()).expect("location");
        assert!(location.get("message").is_none());
    }
}

fn assert_debug_raw(debug: &str, fragment: &str) {
    // Message::Debug includes its full raw String. Check escaped raw bytes too,
    // not merely a decoded code/message or RawValue fields in the same Debug.
    let escaped = format!("{fragment:?}");
    assert!(
        debug.contains(&escaped[1..escaped.len() - 1]),
        "missing raw {fragment:?}: {debug}"
    );
    assert!(
        debug.contains("raw: \"{"),
        "missing original Message: {debug}"
    );
}

fn assert_mcp(response: &InspectResponse, variant: &str) -> String {
    let InspectOutcome::Mcp(error) = &response.outcome else {
        panic!("expected MCP error: {response:?}")
    };
    let debug = format!("{error:?}");
    assert!(debug.starts_with(variant), "{debug}");
    assert!(
        response.response.is_none(),
        "MCP error owns its original response"
    );
    debug
}

fn assert_outcome(scenario: &str, response: &InspectResponse) {
    match scenario {
        "mcp-silent" | "mcp-exit" => {
            assert_mcp(response, "NoResponse(");
        }
        "mcp-rpc-error" => {
            let debug = assert_mcp(response, "Rejected { operation: CallTool,");
            assert_debug_raw(&debug, r#""code":-32000,"message":"placeholder"#);
        }
        "mcp-duplicate-result" | "mcp-duplicate-content" => {
            // HC-207 / interface 10: these must not reach the domain decoder.
            let debug = assert_mcp(response, "InvalidResult { operation: CallTool,");
            // Interface 10's T026 survey C2/C4 spells these paths without '$.'.
            let (key, field) = if scenario == "mcp-duplicate-result" {
                ("isError", "result")
            } else {
                ("text", "result.content[0]")
            };
            assert!(
                debug.contains(&format!(
                    "kind: DuplicateKey {{ key: {key:?} }}, field: {field:?}"
                )),
                "{debug}"
            );
            assert_debug_raw(
                &debug,
                if key == "isError" {
                    r#""isError":true,"isError":false"#
                } else {
                    r#""type":"text","text":"#
                },
            );
        }
        "mcp-tool-error" | "mcp-tool-error-text" => {
            // HC-207: isError takes precedence over an invalid/nonexistent envelope.
            let InspectOutcome::ToolFailure { envelope } = &response.outcome else {
                panic!("{response:?}")
            };
            let text = raw_envelope(response);
            if scenario == "mcp-tool-error-text" {
                assert!(matches!(&**envelope, Err(ErrorKind::InvalidJson { .. })));
                assert!(serde_json::from_str::<Value>(&text).is_err());
                assert!(text.starts_with("placeholder"));
            } else {
                let Err(ErrorKind::Envelope { code, message }) = &**envelope else {
                    panic!("{envelope:?}")
                };
                let raw: Value = serde_json::from_str(&text).expect("error envelope");
                assert_eq!(raw["ok"], false);
                assert_eq!(raw["error"]["code"], *code);
                assert_eq!(raw["error"]["message"], *message);
                assert!(message.starts_with("placeholder"));
            }
        }
        "mcp-busy" | "mcp-unknown-error" => {
            // HC-208/200: code and message stay verbatim, including unknown code.
            let InspectOutcome::Envelope { code, message } = &response.outcome else {
                panic!("{response:?}")
            };
            if scenario == "mcp-busy" {
                assert_eq!(code, "busy");
            } else {
                assert!(code.starts_with("placeholder"));
            }
            let raw: Value = serde_json::from_str(&raw_envelope(response)).expect("error envelope");
            assert_eq!(raw["error"]["code"], *code);
            assert_eq!(raw["error"]["message"], *message);
            assert!(message.starts_with("placeholder"));
        }
        "mcp-schema-2" => {
            let InspectOutcome::Invalid(ErrorKind::UnknownSchema { excerpt }) = &response.outcome
            else {
                panic!("{response:?}")
            };
            assert_excerpt(excerpt, "2");
            assert_eq!(raw_field(&raw_envelope(response), "schema_version"), "2");
        }
        "mcp-non-text"
        | "mcp-two-content"
        | "mcp-duplicate-envelope"
        | "mcp-duplicate-data"
        | "mcp-null"
        | "mcp-location-type" => {
            let InspectOutcome::Invalid(ErrorKind::Shape {
                path,
                problem,
                excerpt,
            }) = &response.outcome
            else {
                panic!("{response:?}")
            };
            match scenario {
                "mcp-non-text" | "mcp-two-content" => {
                    assert_eq!(*problem, ShapeProblem::ExpectedSingleText);
                    assert!(path.starts_with("$.result.content"));
                    assert!(!excerpt.bytes.is_empty());
                    assert!(
                        response
                            .response
                            .as_ref()
                            .expect("Message")
                            .raw()
                            .contains("content")
                    );
                }
                "mcp-duplicate-envelope" | "mcp-duplicate-data" => {
                    let (object, key) = if scenario == "mcp-duplicate-envelope" {
                        ("$", "ok")
                    } else {
                        ("$.data", "errors")
                    };
                    assert_eq!(path, object);
                    assert_eq!(*problem, ShapeProblem::DuplicateKey { key: key.into() });
                    let raw = raw_envelope(response);
                    let object_raw = if object == "$" {
                        raw
                    } else {
                        raw_field(&raw, "data")
                    };
                    assert_excerpt(excerpt, &object_raw);
                }
                "mcp-null" => {
                    assert_eq!(path, "$.data.truncated");
                    assert_eq!(*problem, ShapeProblem::Null);
                    assert_excerpt(excerpt, "null");
                }
                "mcp-location-type" => {
                    assert_eq!(path, "$.data.errors[1].tc");
                    assert_eq!(*problem, ShapeProblem::ExpectedStringOrInteger);
                    let data = raw_field(&raw_envelope(response), "data");
                    let errors: Vec<Box<RawValue>> =
                        serde_json::from_str(&raw_field(&data, "errors")).expect("errors");
                    assert_excerpt(excerpt, errors[1].get());
                }
                _ => unreachable!(),
            }
        }
        _ => {
            let InspectOutcome::Inspection(inspection) = &response.outcome else {
                panic!("{scenario}: {response:?}")
            };
            assert_inspection(inspection, response, scenario);
        }
    }
}

fn inspection_unavailable(scenario: &str) -> bool {
    matches!(
        scenario,
        "mcp-no-tools" | "mcp-no-path" | "mcp-extra-required" | "mcp-duplicate-properties"
    )
}

fn assert_tool_unavailable(scenario: &str, reason: &UnavailableReason) {
    // HC-209, interface 7 §9.2 / §10.1: feature-local reasons at ready and call.
    match (scenario, reason) {
        ("mcp-no-tools", UnavailableReason::ToolAbsent) => {}
        ("mcp-no-path", UnavailableReason::ArgumentAbsent(key)) => {
            assert_eq!(key, "path");
        }
        ("mcp-extra-required", UnavailableReason::UnsupportedRequired(keys)) => {
            assert_eq!(keys, &["placeholder-required"]);
        }
        (
            "mcp-duplicate-properties",
            UnavailableReason::Shape(ErrorKind::Shape { path, problem, .. }),
        ) => {
            assert_eq!(path, "$[0].inputSchema.properties");
            assert_eq!(*problem, ShapeProblem::DuplicateKey { key: "path".into() });
        }
        _ => panic!("{scenario}: {reason:?}"),
    }
}

fn assert_unavailable(scenario: &str, error: &Unavailable, double: &Double) {
    assert_eq!(error.workspace, double.workspace);
    if matches!(scenario, "mcp-init-error" | "mcp-unknown-scenario") {
        assert_session_contracts(error.contracts);
        assert!(error.requested_path.is_none());
        let UnavailableReason::Mcp(source) = &*error.reason else {
            panic!("{scenario}: {error:?}")
        };
        let debug = format!("{source:?}");
        if scenario == "mcp-init-error" {
            assert!(
                debug.starts_with("Rejected { operation: Initialize,"),
                "{debug}"
            );
            assert_debug_raw(&debug, r#""code":-32602,"message":"placeholder"#);
        } else {
            assert!(debug.starts_with("NoResponse("), "{debug}");
        }
        assert!(error.tool_list.is_none());
    } else {
        assert_inspect_contracts(error.contracts);
        assert_eq!(error.requested_path.as_ref(), Some(&double.file));
        assert_tool_unavailable(scenario, &error.reason);
        let list = error
            .tool_list
            .as_ref()
            .expect("all tools/list pages retained");
        assert_eq!(list.pages.len(), 1);
        assert_eq!(
            list.tools.len(),
            if scenario == "mcp-no-tools" { 0 } else { 1 }
        );
        let tools: Vec<Box<RawValue>> = serde_json::from_str(&raw_field(
            list.pages[0].field("result").expect("result").get(),
            "tools",
        ))
        .expect("tools");
        assert_eq!(
            tools.iter().map(|t| t.get()).collect::<Vec<_>>(),
            list.tools.iter().map(|t| t.get()).collect::<Vec<_>>()
        );
        if let UnavailableReason::Shape(ErrorKind::Shape { excerpt, .. }) = &*error.reason {
            let schema = raw_field(list.tools[0].get(), "inputSchema");
            assert_excerpt(excerpt, &raw_field(&schema, "properties"));
        }
    }
}

// README MCP scenario table plus decision 2. Exactly one MCP process per row.
const SCENARIOS: &[&str] = &[
    "normal",
    "mcp-no-tools",
    "mcp-no-path",
    "mcp-extra-required",
    "mcp-duplicate-properties",
    "mcp-extra-tool",
    "mcp-non-text",
    "mcp-two-content",
    "mcp-tool-error",
    "mcp-tool-error-text",
    "mcp-busy",
    "mcp-unknown-error",
    "mcp-schema-2",
    "mcp-duplicate-envelope",
    "mcp-duplicate-data",
    "mcp-duplicate-result",
    "mcp-duplicate-content",
    "mcp-null",
    "mcp-extra-keys",
    "mcp-no-message",
    "mcp-location-type",
    "mcp-truncated",
    "mcp-no-truncated",
    "mcp-empty-errors",
    "mcp-ping",
    "mcp-silent",
    "mcp-exit",
    "mcp-rpc-error",
    "mcp-init-error",
    "mcp-unknown-scenario",
];

#[test]
fn every_mcp_scenario_obeys_the_independent_inspection_contract() {
    let mut failures = Vec::new();
    for &scenario in SCENARIOS {
        // Exercise every independent row even if an earlier contract assertion
        // fails. Each row reaps its process before payload assertions below.
        if std::panic::catch_unwind(|| exercise_scenario(scenario)).is_err() {
            failures.push(scenario);
        }
    }
    assert!(failures.is_empty(), "contract failures: {failures:?}");
}

fn exercise_scenario(scenario: &str) {
    let double = Double::new(scenario);
    let (mut session, mut events) =
        block_on(double.request().connect()).expect("connect double once");
    let mut journal = Vec::new();
    let preparation = block_on(drive_to_boundary(
        &mut events,
        session.prepare(),
        &mut journal,
        (scenario == "mcp-no-tools").then_some("notifications/placeholder-ready-boundary"),
    ));
    let events_during_preparation = journal.len();
    let mut paths = Vec::new();
    let mut responses = Vec::new();
    let mut inspect_unavailable = None;
    if preparation.is_ok() {
        if scenario == "normal" {
            // HC-210, §9.2: lexical rejection, no second process or filesystem lookup.
            let other_drive = if double
                .workspace
                .to_str()
                .expect("workspace")
                .starts_with('Z')
            {
                "Y:/fake/a.csv"
            } else {
                "Z:/fake/a.csv"
            };
            for (path, expected) in [
                (PathBuf::from("relative.csv"), InspectPathProblem::Relative),
                (
                    double.workspace.join("../outside.csv"),
                    InspectPathProblem::OutsideWorkspace,
                ),
                (
                    double.directory.join("작업 폴더 w2/a.csv"),
                    InspectPathProblem::OutsideWorkspace,
                ),
                (
                    PathBuf::from(other_drive),
                    InspectPathProblem::OutsideWorkspace,
                ),
            ] {
                paths.push((path.clone(), expected, session.inspect(path)));
            }
        }
        match session.inspect(double.file.clone()) {
            Err(error) => inspect_unavailable = Some(error),
            Ok(first) if scenario == "mcp-ping" => {
                // §9.1: inspect enqueues synchronously. Both calls precede ANY event poll,
                // so FIFO stdin puts call 2 before the ping reply regardless of scheduling.
                let second = session
                    .inspect(double.file.clone())
                    .expect("second queued call");
                let second = block_on(drive(&mut events, second, &mut journal));
                if !matches!(&second.outcome, InspectOutcome::Mcp(error)
                    if format!("{error:?}").starts_with("Rejected { operation: CallTool,"))
                {
                    // A broken double that overwrites call 1 must fail, not leave
                    // this test waiting forever for the lost first response.
                    session.close_stdin();
                }
                let first = block_on(drive(&mut events, first, &mut journal));
                responses.extend([first, second]);
            }
            Ok(first) => {
                if scenario == "mcp-silent" {
                    // Accepted writes drain before EOF (interface 10). No sleep/retry/cancel.
                    session.close_stdin();
                }
                responses.push(block_on(drive(&mut events, first, &mut journal)));
            }
        }
    }
    // §9.1 / §10.1: prepare must leave stdin open, even without any tool.
    // Observe a post-prepare reply RECEIVED by the double, not a racing EOF flag.
    // On premature close the event stream ends without the confirmation.
    let ready_input_confirmed = scenario == "mcp-no-tools"
        && preparation.is_ok()
        && block_on(confirm_ready_input(&mut events, &mut journal));
    let ready_before_close = session.ready().is_some();
    // Reap before asserting payloads: even a contract failure leaves no running double.
    let exit =
        block_on(drive(&mut events, session.close(), &mut journal)).expect("cooperative close");
    journal.extend(block_on(
        events.map(|e| format!("{e:?}")).collect::<Vec<_>>(),
    ));
    assert!(session.ready().is_none(), "close clears readiness");
    drop(session);
    assert_eq!(
        exit.code,
        Some(match scenario {
            "mcp-exit" => 17,
            "mcp-unknown-scenario" => 64,
            _ => 0,
        }),
        "{scenario}"
    );

    let mut stderr = Vec::new();
    for event in &journal {
        if let Some(bytes) = event
            .strip_prefix("Transport(Stderr(")
            .and_then(|s| s.strip_suffix("))"))
        {
            stderr.extend(serde_json::from_str::<Vec<u8>>(bytes).expect("stderr byte vector"));
        }
        assert!(
            !event.starts_with("Transport(Fault("),
            "{scenario}: {event}"
        );
        assert!(
            !event.starts_with("InvalidServerMessage"),
            "{scenario}: {event}"
        );
    }
    if scenario == "mcp-unknown-scenario" {
        let diagnostic = String::from_utf8(stderr).expect("double diagnostic UTF-8");
        assert!(
            diagnostic.contains(&format!("{:?}", double.executable.as_os_str())),
            "{diagnostic}"
        );
        assert!(
            !journal.iter().any(|e| e.starts_with("Transport(Message(")),
            "unknown name must not write stdout"
        );
    } else {
        assert!(stderr.is_empty(), "{scenario}: {stderr:?}");
    }
    assert_eq!(
        preparation.is_err(),
        matches!(scenario, "mcp-init-error" | "mcp-unknown-scenario"),
        "{scenario}: {preparation:?}"
    );
    match preparation {
        Err(error) => {
            assert_unavailable(scenario, &error, &double);
            assert!(responses.is_empty(), "unavailable never calls inspect");
            assert!(inspect_unavailable.is_none());
        }
        Ok(ready) => {
            assert_ready(&ready, &double, scenario);
            if inspection_unavailable(scenario) {
                assert!(ready_before_close, "feature rejection retains ready");
                if scenario == "mcp-no-tools" {
                    assert!(
                        ready_input_confirmed,
                        "{scenario}: double must receive the post-prepare ping reply before explicit close"
                    );
                    assert!(
                        !journal[..events_during_preparation]
                            .iter()
                            .any(|event| event.starts_with("ServerRequest {")),
                        "readiness ping must only be handled after prepare returns"
                    );
                }
                assert_unavailable(
                    scenario,
                    inspect_unavailable
                        .as_ref()
                        .expect("local inspection rejection"),
                    &double,
                );
                assert!(responses.is_empty(), "unavailable never sends a tool call");
                return;
            }
            assert!(inspect_unavailable.is_none(), "{inspect_unavailable:?}");
            for (path, expected, result) in paths {
                let error = match result {
                    Err(error) => error,
                    Ok(_) => panic!("path escaped: {path:?}"),
                };
                assert_inspect_contracts(error.contracts);
                assert_eq!(error.requested_path, Some(path));
                assert!(
                    matches!(*error.reason, UnavailableReason::File(actual) if actual == expected)
                );
            }
            for response in &responses {
                assert_record(response, &ready, &double);
            }
            assert_outcome(scenario, &responses[0]);
            if scenario == "mcp-ping" {
                // README own state error; not a claimed hilbench error code.
                let debug = assert_mcp(&responses[1], "Rejected { operation: CallTool,");
                assert_debug_raw(&debug, r#""code":-32002,"message":"#);
                let pings: Vec<_> = journal
                    .iter()
                    .filter(|e| e.starts_with("ServerRequest {"))
                    .collect();
                assert_eq!(pings.len(), 1);
                assert_debug_raw(pings[0], r#""method":"ping"#);
                assert!(pings[0].contains("reply: Ok(())"));
            }
        }
    }
    if scenario == "normal" {
        // Decision 4: one extra CLI process from this same copy, no MCP surrogate inference.
        let Reply::Capabilities(capabilities) = block_on(
            Request::new(
                Some(double.executable.clone()),
                double.workspace.clone(),
                Query::Capabilities,
            )
            .expect("capabilities request")
            .execute(),
        )
        .expect("capabilities") else {
            panic!("capabilities reply")
        };
        assert_eq!(
            capabilities.surrogate,
            Surrogate::Declared {
                scenario: "normal".into()
            }
        );
    }
}

#[test]
fn invalid_executables_are_rejected_before_any_mcp_process_launch() {
    let double = Double::new("normal"); // A copy only; this test launches no process.
    for executable in [None, Some(PathBuf::new())] {
        let error = SessionRequest::new(executable, double.workspace.clone())
            .expect_err("missing executable");
        assert!(matches!(
            *error.reason,
            UnavailableReason::MissingExecutable
        ));
        assert_session_contracts(error.contracts);
    }
    let shim = double.directory.join("fake.cmd");
    fs::write(&shim, b"@exit /b 97\n").expect("unexecuted shim fixture");
    for (executable, expected) in [
        (
            PathBuf::from("hbs_hilbench_double.exe"),
            "RelativeExecutable",
        ),
        (double.directory.join("missing.exe"), "MissingExecutable"),
        (shim, "ScriptShim"),
    ] {
        let request = SessionRequest::new(Some(executable.clone()), double.workspace.clone())
            .expect("lexical request");
        let error = match block_on(request.connect()) {
            Err(error) => error,
            Ok(_) => panic!("must reject before launch"),
        };
        assert_session_contracts(error.contracts);
        let UnavailableReason::Execution(source) = &*error.reason else {
            panic!("{error:?}")
        };
        assert_eq!(format!("{:?}", source.kind), expected);
        assert_eq!(source.path.as_ref(), Some(&executable));
        assert!(error.tool_list.is_none());
    }
}
