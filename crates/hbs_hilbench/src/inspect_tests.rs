//! T027 test-only peer. No installed hilbench, desktop, network or sleep.
#![allow(clippy::unwrap_used)]
use super::*;
use futures::{Future, Stream, StreamExt, future::poll_fn};
use hbs_rpc as test_rpc;
#[path = "../../hbs_rpc/tests/support/bounded.rs"]
pub(crate) mod bounded;
#[path = "drive_tests.rs"]
pub(crate) mod drive_tests;
use bounded::block_on;
use hbs_rpc::{Environment, Event, LaunchSpec, MessageKind, Termination, mcp::*};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    task::{Context, Poll},
};

const INIT: &str = r#"{"protocolVersion":"2025-11-25","capabilities":{"tools":{"listChanged":true}},"serverInfo":{"name":"FAKE-ONLY","version":"1"}}"#;
const TOOL: &str = include_str!("../fixtures/inspect-tool.json");
const EMPTY: &str = include_str!("../fixtures/inspect-empty.json");

pub(crate) fn plan() -> Value {
    // Independent hand-written HC-209 descriptor, HC-207/208/211 envelope.
    json!({"initialize": INIT, "list": format!(r#"{{"tools":[{}],"extra":{{"raw":1e-999}}}}"#, TOOL.trim()),
        "call": json!({"content":[{"type":"text","text":EMPTY}],"extension":{"raw":true}}).to_string()})
}

fn send(value: &str) {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{value}").unwrap();
    stdout.flush().unwrap();
}
fn receive(input: &mut impl BufRead, record: &mut impl Write) -> Option<Value> {
    let mut line = String::new();
    if input.read_line(&mut line).unwrap() == 0 {
        return None;
    }
    record.write_all(line.as_bytes()).unwrap();
    record.flush().unwrap();
    Some(serde_json::from_str(&line).unwrap())
}

#[test]
fn peer_entry() {
    let Ok(plan) = std::env::var("T027_FAKE_PLAN") else {
        return;
    };
    let plan: Value = serde_json::from_str(&plan).unwrap();
    let mut input = io::stdin().lock();
    let mut record = std::fs::File::create("received.jsonl").unwrap();
    let mut initialized = false;
    while let Some(request) = receive(&mut input, &mut record) {
        let method = request["method"].as_str().unwrap();
        if method == "notifications/initialized" {
            assert!(!initialized);
            initialized = true;
            continue;
        }
        let phase = match method {
            "initialize" => "initialize",
            "tools/list" => {
                assert!(initialized);
                "list"
            }
            "tools/call" => {
                assert!(initialized);
                "call"
            }
            _ => panic!("unexpected request: {request}"),
        };
        let name = request["params"]["name"].as_str().unwrap_or(phase);
        if plan["exit"] == phase || plan["exit"] == name {
            std::process::exit(7);
        }
        if plan["silence"] == phase || plan["silence"] == name {
            send(r#"{"jsonrpc":"2.0","method":"fixture/request_seen"}"#);
            continue;
        }
        if plan["ping"] == true && phase != "list" {
            send(r#"{"jsonrpc":"2.0","id":"server-ping","method":"ping"}"#);
            let Some(reply) = receive(&mut input, &mut record) else {
                std::process::exit(0);
            };
            assert_eq!(
                reply,
                json!({"jsonrpc":"2.0","id":"server-ping","result":{}})
            );
        }
        if phase == "call" {
            send(r#"{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}"#);
        }
        let field = if plan["reject"] == phase || plan["reject"] == name {
            "error"
        } else {
            "result"
        };
        let body = if field == "error" {
            r#"{"code":-32602,"message":"FAKE-ONLY rejection","data":{"opaque":184467440737095516160009}}"#
        } else {
            plan["calls"][name]
                .as_str()
                .unwrap_or_else(|| plan[phase].as_str().unwrap())
        };
        send(&format!(
            r#"{{"jsonrpc":"2.0","id":{},"{field}":{body}}}"#,
            request["id"]
        ));
        if phase == "list" && !plan["termination_barriers"].is_null() {
            crate::termination_tests::close_stdout_after_prepare(&plan, &mut input);
        }
        if phase == "list" && plan["after_list_ping"] == true {
            send(r#"{"jsonrpc":"2.0","id":"post-list-ping","method":"ping"}"#);
            let reply = receive(&mut input, &mut record).unwrap();
            assert_eq!(
                reply,
                json!({"jsonrpc":"2.0","id":"post-list-ping","result":{}})
            );
            send(r#"{"jsonrpc":"2.0","method":"fixture/list_ping_done"}"#);
        }
    }
    std::process::exit(0);
}

pub(crate) async fn drive<T>(
    events: &mut McpEvents,
    future: impl Future<Output = T>,
) -> (T, Vec<McpEvent>) {
    drive_until(events, future, None).await
}

fn is_ping_reply(event: &McpEvent) -> bool {
    matches!(event, McpEvent::ServerRequest { request, .. }
        if matches!(&request.kind, MessageKind::Request { id: test_rpc::Id::String(id), method }
            if id == "server-ping" && method == "ping"))
}

pub(crate) async fn drive_ping<T>(
    events: &mut McpEvents,
    future: impl Future<Output = T>,
) -> (T, Vec<McpEvent>) {
    drive_until(events, future, Some("server-ping reply write completion")).await
}

// I10 does not order response readiness against server reply write events.
// The caller names the event its assertions need; response-only callers do
// not wait for unrelated events. bounded::supervise limits the entire case,
// including this wait and fixture Drop, to its fixed case limit (TS-11).
async fn drive_until<T>(
    events: &mut (impl Stream<Item = McpEvent> + Unpin),
    future: impl Future<Output = T>,
    required_ping: Option<&str>,
) -> (T, Vec<McpEvent>) {
    futures::pin_mut!(future);
    let mut seen = Vec::new();
    let mut response = None;
    let mut event_seen = required_ping.is_none();
    let mut ended = false;
    let result = poll_fn(|cx| {
        loop {
            // Never poll a completed response again while awaiting its event.
            if response.is_none()
                && let Poll::Ready(value) = future.as_mut().poll(cx)
            {
                response = Some(value);
                if !event_seen {
                    // Diagnostic failure must not panic during fixture cleanup.
                    let _ = writeln!(io::stderr(), "drive: response ready; waiting for {required_ping:?}; observed={seen:?}");
                }
            }
            if event_seen && let Some(value) = response.take() {
                return Poll::Ready(value);
            }
            if ended {
                return Poll::Pending;
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(event)) => {
                    event_seen |= is_ping_reply(&event);
                    seen.push(event);
                }
                Poll::Ready(None) => {
                    assert!(event_seen, "event stream ended before {required_ping:?}; response_ready={}; observed={seen:?}", response.is_some());
                    ended = true;
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    })
    .await;
    (result, seen)
}

pub(crate) struct Fixture {
    pub(crate) session: Session,
    pub(crate) events: McpEvents,
    pub(crate) directory: PathBuf,
}
impl Fixture {
    pub(crate) fn start(plan: Value) -> Self {
        Self::start_at(plan, bounded::directory("peer"))
    }
    pub(crate) fn start_at(plan: Value, directory: PathBuf) -> Self {
        std::fs::create_dir_all(&directory).unwrap();
        // Do not canonicalize: the \?\ namespace is deliberately not accepted
        // by the product lexical policy. The absolute directory contains '..'.
        let (connection, events) = block_on(hbs_rpc::connect(LaunchSpec {
            executable: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "inspect_tests::peer_entry",
                "--nocapture",
                "--quiet",
            ]
            .map(Into::into)
            .into(),
            cwd: directory.clone(),
            environment: Environment::ExplicitOnly(vec![(
                "T027_FAKE_PLAN".into(),
                plan.to_string().into(),
            )]),
            termination: Termination::Cooperative,
        }))
        .unwrap();
        let (client, events) = McpClient::new(connection, events);
        Self {
            session: Session::new(client, directory.clone()),
            events,
            directory,
        }
    }
    pub(crate) fn prepare(&mut self) -> Result<SessionReady, Unavailable> {
        block_on(drive(&mut self.events, self.session.prepare())).0
    }
    pub(crate) fn path(&self) -> PathBuf {
        self.directory.join("FAKE-ONLY 한글 공백.csv")
    }
    pub(crate) fn finish(&mut self) -> Vec<Value> {
        let close = self.session.close();
        block_on(drive(&mut self.events, close)).0.unwrap();
        std::fs::read_to_string(self.directory.join("received.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Runs outside block_on in all tests, also during assertion unwinding.
        // Keep ownership until the peer exits on EOF and RPC reaps all IO.
        let close = self.session.close();
        let _ = block_on(drive(&mut self.events, close));
    }
}

pub(crate) fn count(messages: &[Value], method: &str) -> usize {
    messages.iter().filter(|m| m["method"] == method).count()
}

#[test]
fn launch_spec_and_lexical_paths_are_exact_without_process_or_file_reads() {
    // Document 04 §1 L15, §6 L84–85; HC-005/210/212. All paths fake.
    let workspace = PathBuf::from(r"C:\FAKE-ONLY\한글 작업 폴더");
    let executable = PathBuf::from(r"C:\FAKE-ONLY\가짜 실행 파일.exe");
    let request = SessionRequest::new(Some(executable.clone()), workspace.clone()).unwrap();
    let spec = request.launch_spec();
    assert_eq!(spec.executable, executable);
    assert_eq!(spec.cwd, workspace);
    assert_eq!(
        spec.args,
        [
            std::ffi::OsString::from("mcp"),
            "serve".into(),
            "--workspace".into(),
            workspace.as_os_str().to_owned()
        ]
    );
    assert!(matches!(spec.termination, Termination::Cooperative));
    assert!(
        matches!(&spec.environment, Environment::InheritAndOverride(pairs) if pairs == &vec![("HILBENCH_BUSY_POLICY".into(), "fail".into())])
    );
    assert!(matches!(
        *SessionRequest::new(None, workspace.clone())
            .unwrap_err()
            .reason,
        UnavailableReason::MissingExecutable
    ));
    for (path, expected) in [
        ("", InspectPathProblem::Empty),
        ("relative", InspectPathProblem::Relative),
    ] {
        assert!(
            matches!(*SessionRequest::new(Some(executable.clone()), path.into()).unwrap_err().reason, UnavailableReason::Workspace(p) if p == expected)
        );
    }
    let base = Path::new(r"C:\FAKE-ONLY\w");
    for (path, expected) in [
        ("", InspectPathProblem::Empty),
        ("a.csv", InspectPathProblem::Relative),
        (r"C:a.csv", InspectPathProblem::Relative),
        (r"\a.csv", InspectPathProblem::Relative),
        (
            r"C:\FAKE-ONLY\w2\a.csv",
            InspectPathProblem::OutsideWorkspace,
        ),
        (
            r"C:\FAKE-ONLY\w\..\a.csv",
            InspectPathProblem::OutsideWorkspace,
        ),
        (
            r"D:\FAKE-ONLY\w\a.csv",
            InspectPathProblem::OutsideWorkspace,
        ),
        (r"C:\..\a.csv", InspectPathProblem::EscapesRoot),
        (r"C:\FAKE-ONLY\w", InspectPathProblem::WorkspaceItself),
        (r"\\?\C:\FAKE-ONLY\w\a.csv", InspectPathProblem::DevicePath),
        (
            r"C:\FAKE-ONLY\w\sub.\a.csv",
            InspectPathProblem::AmbiguousComponent,
        ),
        (
            r"C:\FAKE-ONLY\w\a.csv:stream",
            InspectPathProblem::AmbiguousComponent,
        ),
    ] {
        assert_eq!(
            inspect_path::contained(base, Path::new(path)),
            Err(expected),
            "{path}"
        );
    }
    for path in [
        r"c:\fake-only\W\a.csv",
        r"C:/FAKE-ONLY/w/sub/../한글 공백.csv",
        r"C:\FAKE-ONLY\w\.\a.csv",
    ] {
        inspect_path::contained(base, Path::new(path)).unwrap();
        let (sent, args) = wire::inspect_arguments(path).unwrap();
        assert_eq!(sent, path.replace('\\', "/"));
        assert_eq!(
            serde_json::from_str::<Value>(args.get()).unwrap(),
            json!({"path":sent})
        );
    }
    inspect_path::contained(
        Path::new(r"\\FAKE-SERVER\FAKE-SHARE\w"),
        Path::new(r"\\fake-server\fake-share\w\a.csv"),
    )
    .unwrap();
    assert_eq!(
        inspect_path::contained(
            Path::new(r"\\FAKE-SERVER\FAKE-SHARE\w"),
            Path::new(r"\\FAKE-SERVER\OTHER-SHARE\w\a.csv")
        ),
        Err(InspectPathProblem::OutsideWorkspace)
    );
}

#[test]
fn prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // AC2/3/5/10/11/12: ping gates both initialize and the inspect response.
    let mut input = plan();
    input["ping"] = true.into();
    input["call"] = json!({"content":[{"type":"text","text":include_str!("../fixtures/inspect-mixed.json")}],"unknown":{"kept":true}}).to_string().into();
    let mut fixture = Fixture::start(input.clone());
    let ready = block_on(drive_ping(&mut fixture.events, fixture.session.prepare()))
        .0
        .unwrap();
    assert_eq!(ready.server.protocol_version(), "2025-11-25");
    assert_eq!(ready.inspect.as_ref().unwrap().as_str(), TOOL.trim());
    assert_eq!(ready.tool_list.pages.len(), 1);
    assert!(ready.tool_list.pages[0].raw().contains("1e-999"));
    assert!(matches!(
        *fixture.prepare().unwrap_err().reason,
        UnavailableReason::PreparationAlreadyStarted
    ));
    let path = fixture.path();
    let pending = fixture.session.inspect(path.clone()).unwrap();
    // Hold the real ping write event until the response has been observed.
    // This ordering must pass the same assertions as ordinary delivery.
    let (response, events) = block_on(drive_tests::response_before_ping(
        &mut fixture.events,
        pending,
    ));
    assert!(matches!(response.outcome, InspectOutcome::Inspection(_)));
    assert_eq!(response.request.path, path);
    assert_eq!(
        response.request.sent_path,
        path.to_str().unwrap().replace('\\', "/")
    );
    assert_eq!(response.request.workspace, fixture.directory);
    assert_eq!(response.request.protocol_version, "2025-11-25");
    assert_eq!(response.request.tool, ready.inspect.unwrap());
    assert_eq!(
        response
            .response
            .as_ref()
            .unwrap()
            .field("result")
            .unwrap()
            .get(),
        input["call"].as_str().unwrap()
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))
    );
    let rows = response.contracts;
    for id in [
        "HC-005", "HC-085", "HC-095", "HC-163", "HC-192", "HC-193", "HC-212", "HC-164", "HC-166",
        "HC-196", "HC-207", "HC-208", "HC-209", "HC-210", "HC-211",
    ] {
        assert!(rows.iter().any(|row| row.id == id));
    }
    assert!(rows.iter().all(|row| matches!(
        row.status,
        ContractStatus::DocumentedUnverified | ContractStatus::AssumedUnverified
    )));
    let journal = fixture.finish();
    assert_eq!(count(&journal, "initialize"), 1);
    assert_eq!(count(&journal, "notifications/initialized"), 1);
    assert_eq!(count(&journal, "tools/list"), 1); // Even after list_changed.
    assert_eq!(count(&journal, "tools/call"), 1);
    assert_eq!(
        journal.iter().filter(|m| m["id"] == "server-ping").count(),
        2
    );
    let call = journal
        .iter()
        .find(|m| m["method"] == "tools/call")
        .unwrap();
    assert_eq!(
        call["params"],
        json!({"name":"hilbench_inspect_script","arguments":{"path":response.request.sent_path}})
    );
}

#[test]
fn bad_paths_never_reach_server() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-210 / AC4: preflight rejection, no file read or network substitute.
    let mut fixture = Fixture::start(plan());
    fixture.prepare().unwrap();
    for path in [
        PathBuf::new(),
        "relative.csv".into(),
        fixture.directory.join("../outside.csv"),
        PathBuf::from(format!("{}2/a.csv", fixture.directory.display())),
        fixture.directory.clone(),
    ] {
        let error = match fixture.session.inspect(path.clone()) {
            Err(e) => e,
            Ok(_) => panic!(),
        };
        assert!(matches!(*error.reason, UnavailableReason::File(_)));
        assert_eq!(error.requested_path, Some(path));
        assert_eq!(error.contracts, wire::inspect_contracts());
    }
    let journal = fixture.finish();
    assert_eq!(count(&journal, "tools/call"), 0);
}

#[test]
fn tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-209 / FB-9: malformed opaque properties are this module's error;
    // duplicate descriptor/list keys retain T026 InvalidResult unchanged.
    for (list, expected) in [
        (r#"{"tools":[]}"#, "absent"),
        (
            r#"{"tools":[{"name":"hilbench_inspect_script_like","inputSchema":{"type":"object","properties":{"path":{}}}}]}"#,
            "absent",
        ),
        (
            r#"{"tools":[{"name":"hilbench_inspect_script","inputSchema":{"type":"object"}}]}"#,
            "path",
        ),
        (
            r#"{"tools":[{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{"path":{}},"required":["path","other"]}}]}"#,
            "required",
        ),
        (
            r#"{"tools":[{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{"path":{},"\u0070ath":{}}}}]}"#,
            "domain",
        ),
        (r#"{"tools":[],"tools":[]}"#, "rpc"),
        (
            r#"{"tools":[{"name":"x","name":"hilbench_inspect_script","inputSchema":{"type":"object"}}]}"#,
            "rpc",
        ),
    ] {
        let mut input = plan();
        input["list"] = list.into();
        let mut fixture = Fixture::start(input);
        let error = match fixture.prepare() {
            Err(error) => error,
            Ok(_) => fixture.session.inspect(fixture.path()).err().unwrap(),
        };
        assert_eq!(
            error.contracts,
            if expected == "rpc" {
                wire::session_contracts()
            } else {
                wire::inspect_contracts()
            }
        );
        match (expected, &*error.reason) {
            ("absent", UnavailableReason::ToolAbsent) => {}
            ("path", UnavailableReason::ArgumentAbsent(key)) => assert_eq!(key, "path"),
            ("required", UnavailableReason::UnsupportedRequired(keys)) => {
                assert_eq!(keys, &["other"])
            }
            (
                "domain",
                UnavailableReason::Shape(ErrorKind::Shape {
                    problem: ShapeProblem::DuplicateKey { key },
                    path,
                    ..
                }),
            ) => {
                assert_eq!(key, "path");
                assert_eq!(path, "$[0].inputSchema.properties");
            }
            (
                "rpc",
                UnavailableReason::Mcp(McpError::InvalidResult {
                    operation: Operation::ListTools,
                    kind: InvalidKind::DuplicateKey { .. },
                    response,
                    ..
                }),
            ) => {
                assert_eq!(response.field("result").unwrap().get(), list);
            }
            _ => panic!("{error:?}"),
        }
        if expected != "rpc" {
            assert_eq!(
                error.tool_list.as_ref().unwrap().pages[0]
                    .field("result")
                    .unwrap()
                    .get(),
                list
            );
        }
        assert_eq!(fixture.session.ready().is_none(), expected == "rpc");
        assert!(fixture.session.inspect(fixture.path()).is_err());
        let journal = fixture.finish();
        assert_eq!(count(&journal, "tools/list"), 1);
        assert_eq!(count(&journal, "tools/call"), 0);
    }
    // Absence of required and explicit [] or [path] all satisfy HC-209.
    for required in ["", r#", "required":[]"#, r#", "required":["path"]"#] {
        let mut input = plan();
        input["list"] = format!(r#"{{"tools":[{{"name":"hilbench_inspect_script","inputSchema":{{"type":"object","properties":{{"path":{{"x":1,"x":2}}}}{required}}}}}]}}"#).into();
        let mut fixture = Fixture::start(input);
        fixture.prepare().unwrap();
        fixture.finish();
    }
    let mut input = plan();
    input["list"] = format!(r#"{{"tools":[{},{}]}}"#, TOOL.trim(), TOOL.trim()).into();
    let mut fixture = Fixture::start(input);
    fixture.prepare().unwrap();
    let error = fixture.session.inspect(fixture.path()).err().unwrap();
    assert!(matches!(*error.reason, UnavailableReason::AmbiguousTool));
    assert_eq!(error.tool_list.unwrap().tools.len(), 2);
    assert_eq!(count(&fixture.finish(), "tools/call"), 0);
}

#[test]
fn initialization_failures_remain_unavailable_with_original_mcp_reason() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-163/192; AC2. No alternate protocol attempt, enumeration or call.
    for mode in ["reject", "version", "shape", "exit", "capability"] {
        let mut input = plan();
        match mode {
            "reject" => input["reject"] = "initialize".into(),
            "version" => input["initialize"] = INIT.replace("2025-11-25", "2099-01-01").into(),
            "shape" => input["initialize"] = "{}".into(),
            "exit" => input["exit"] = "initialize".into(),
            "capability" => {
                input["initialize"] = INIT.replace(r#""tools":{"listChanged":true}"#, "").into()
            }
            _ => panic!(),
        }
        let mut fixture = Fixture::start(input);
        let error = fixture.prepare().unwrap_err();
        match (mode, &*error.reason) {
            (
                "reject",
                UnavailableReason::Mcp(McpError::Rejected {
                    operation: Operation::Initialize,
                    response,
                }),
            ) => assert!(response.raw().contains("184467440737095516160009")),
            (
                "version",
                UnavailableReason::Mcp(McpError::UnsupportedVersion { version, response }),
            ) => {
                assert_eq!(version, "2099-01-01");
                assert!(response.raw().contains(version));
            }
            (
                "shape",
                UnavailableReason::Mcp(McpError::InvalidResult {
                    operation: Operation::Initialize,
                    response,
                    ..
                }),
            ) => assert_eq!(response.field("result").unwrap().get(), "{}"),
            ("exit", UnavailableReason::Mcp(McpError::NoResponse(_))) => {}
            (
                "capability",
                UnavailableReason::Mcp(McpError::ToolsUnavailable { initialization }),
            ) => {
                assert!(initialization.raw().contains(r#""capabilities":{}"#));
            }
            _ => panic!("{error:?}"),
        }
        assert!(matches!(
            *fixture.prepare().unwrap_err().reason,
            UnavailableReason::PreparationAlreadyStarted
        ));
        // Failure itself closes stdin; the peer must exit before explicit close.
        block_on(async { while fixture.events.next().await.is_some() {} });
        assert!(fixture.session.end_reason().is_some());
        let journal = fixture.finish();
        assert_eq!(count(&journal, "initialize"), 1);
        assert_eq!(count(&journal, "tools/list"), 0);
    }
}

#[test]
fn call_failures_preserve_original_mcp_results_and_never_resend() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // AC5/6: T026 duplicate failures must not become domain parser errors.
    for mode in [
        "reject",
        "exit",
        "duplicate-result",
        "duplicate-content",
        "envelope",
        "tool",
        "domain-shape",
    ] {
        let mut input = plan();
        match mode {
            "reject" => input["reject"] = "call".into(),
            "exit" => input["exit"] = "call".into(),
            "duplicate-result" => input["call"] = r#"{"content":[],"content":[]}"#.into(),
            "duplicate-content" => input["call"] = r#"{"content":[{"type":"text","text":"{}","text":"{}"}]}"#.into(),
            "envelope" | "tool" => input["call"] = json!({"isError":mode == "tool","content":[{"type":"text","text":include_str!("../fixtures/inspect-busy.json")}]}).to_string().into(),
            "domain-shape" => input["call"] = json!({"content":[{"type":"text","text":r#"{"schema_version":1,"ok":true,"data":{"errors":["before",17]}}"#}]}).to_string().into(),
            _ => panic!(),
        }
        let mut fixture = Fixture::start(input.clone());
        fixture.prepare().unwrap();
        let pending = fixture.session.inspect(fixture.path()).unwrap();
        let result = block_on(drive(&mut fixture.events, pending)).0;
        assert_eq!(result.contracts, wire::inspect_contracts());
        match (mode, &result.outcome) {
            (
                "reject",
                InspectOutcome::Mcp(McpError::Rejected {
                    operation: Operation::CallTool,
                    response,
                }),
            ) => assert!(response.raw().contains("184467440737095516160009")),
            ("exit", InspectOutcome::Mcp(McpError::NoResponse(_))) => {}
            (
                "duplicate-result" | "duplicate-content",
                InspectOutcome::Mcp(McpError::InvalidResult {
                    operation: Operation::CallTool,
                    kind: InvalidKind::DuplicateKey { .. },
                    response,
                    ..
                }),
            ) => assert_eq!(
                response.field("result").unwrap().get(),
                input["call"].as_str().unwrap()
            ),
            ("envelope", InspectOutcome::Envelope { code, .. }) => assert_eq!(code, "busy"),
            ("tool", InspectOutcome::ToolFailure { envelope }) => assert!(
                matches!(&**envelope, Err(ErrorKind::Envelope { code, .. }) if code == "busy")
            ),
            ("domain-shape", InspectOutcome::Invalid(ErrorKind::Shape { path, excerpt, .. })) => {
                assert_eq!(path, "$.data.errors[1]");
                assert_eq!(excerpt.bytes, b"17");
                assert_eq!(
                    result
                        .response
                        .as_ref()
                        .unwrap()
                        .field("result")
                        .unwrap()
                        .get(),
                    input["call"].as_str().unwrap()
                );
            }
            _ => panic!("{:?}", result.outcome),
        }
        let journal = fixture.finish();
        assert_eq!(count(&journal, "tools/call"), 1);
        assert_eq!(count(&journal, "initialize"), 1);
        assert_eq!(count(&journal, "tools/list"), 1);
    }
}

async fn seen(events: &mut McpEvents) {
    loop {
        match events.next().await {
            Some(McpEvent::Transport(Event::Message(message))) => {
                if matches!(message.kind, MessageKind::Notification { ref method } if method == "fixture/request_seen")
                {
                    return;
                }
            }
            Some(_) => {}
            None => panic!("peer ended before receipt"),
        }
    }
}

#[test]
fn silence_remains_pending_until_close_or_caller_abandonment_without_retry() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // No timer/sleep. Peer acknowledgement is the barrier before Pending.
    // HC-163/192/193, I7/I8, ST-3, AC3/5/12.
    let mut input = plan();
    input["silence"] = "call".into();
    let mut fixture = Fixture::start(input);
    fixture.prepare().unwrap();
    let mut pending = fixture.session.inspect(fixture.path()).unwrap();
    block_on(seen(&mut fixture.events));
    assert!(
        pending
            .as_mut()
            .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
            .is_pending()
    );
    fixture.session.close_stdin();
    let response = block_on(drive(&mut fixture.events, pending)).0;
    assert!(matches!(
        response.outcome,
        InspectOutcome::Mcp(McpError::NoResponse(_))
    ));
    let journal = fixture.finish();
    assert_eq!(count(&journal, "tools/call"), 1);

    let mut input = plan();
    input["silence"] = "call".into();
    let mut fixture = Fixture::start(input);
    fixture.prepare().unwrap();
    let pending = fixture.session.inspect(fixture.path()).unwrap();
    block_on(seen(&mut fixture.events));
    drop(pending);
    let journal = fixture.finish();
    assert_eq!(count(&journal, "tools/call"), 1);
    assert_eq!(journal.len(), 4); // initialize, initialized, list, call; no cancel.

    let mut input = plan();
    input["silence"] = "initialize".into();
    let mut fixture = Fixture::start(input);
    let mut pending = Box::pin(fixture.session.prepare());
    // Poll prepare to send initialize, then await the peer's receipt event.
    assert!(
        pending
            .as_mut()
            .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
            .is_pending()
    );
    block_on(seen(&mut fixture.events));
    assert!(
        pending
            .as_mut()
            .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
            .is_pending()
    );
    drop(pending);
    assert!(matches!(
        *fixture.prepare().unwrap_err().reason,
        UnavailableReason::PreparationAlreadyStarted
    ));
    let journal = fixture.finish();
    assert_eq!(count(&journal, "initialize"), 1);
    assert_eq!(journal.len(), 1);
}
