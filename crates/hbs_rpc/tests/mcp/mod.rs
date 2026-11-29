#![cfg(windows)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod peer;

use crate::support::kit;
use futures::{Future, FutureExt, StreamExt, executor::block_on, future::poll_fn};
use hbs_rpc::{mcp::*, *};
use kit::supervised;
use serde_json::{Value, json};
use std::{
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::PathBuf,
    task::Poll,
};

fn raw(text: &str) -> Box<RawValue> {
    RawValue::from_string(text.into()).unwrap()
}
fn initialize_result(revision: &str) -> String {
    format!(
        r#"{{"protocolVersion":"{revision}","capabilities":{{"tools":{{"listChanged":true}},"extension":184467440737095516160123}},"serverInfo":{{"name":"fixture","version":"1","unknown":1.23000000000000000000009}},"instructions":"fixture instructions","extension":{{"keep":true}}}}"#
    )
}
struct Fixture {
    client: Option<McpClient>,
    events: McpEvents,
    cwd: PathBuf,
    process: OwnedHandle,
}
impl Fixture {
    async fn start(plan: Value) -> Self {
        let cwd = kit::directory("peer").canonicalize().unwrap();
        let (connection, events) = connect(LaunchSpec {
            executable: std::env::current_exe().unwrap(),
            args: ["--exact", "mcp::peer::entry", "--nocapture", "--quiet"]
                .map(Into::into)
                .into(),
            cwd: cwd.clone(),
            environment: Environment::ExplicitOnly(vec![(
                "MCP_T020_FIXTURE".into(),
                plan.to_string().into(),
            )]),
            termination: Termination::Cooperative,
        })
        .await
        .unwrap();
        let process = unsafe {
            use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
            OwnedHandle::from_raw_handle(
                OpenProcess(PROCESS_SYNCHRONIZE, false, connection.pid())
                    .unwrap()
                    .0,
            )
        };
        let (client, events) = McpClient::new(connection, events);
        Self {
            client: Some(client),
            events,
            cwd,
            process,
        }
    }
    fn client(&mut self) -> &mut McpClient {
        self.client.as_mut().unwrap()
    }
    async fn open(&mut self) -> ServerInfo {
        let pending = self.client().initialize().unwrap();
        drive(&mut self.events, pending).await.0.unwrap()
    }
    async fn finish(&mut self) -> Vec<Message> {
        let close = self.client().close();
        let (exit, _) = drive(&mut self.events, close).await;
        assert!(exit.is_ok());
        journal(&self.cwd)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(client) = self.client.take() {
            client.close_stdin();
            drop(client);
            // Preserve the EOF assertion path. The outer bounded worker owns
            // the time limit and tree cleanup even if this Drop never returns.
            unsafe {
                use windows::Win32::{
                    Foundation::HANDLE,
                    System::Threading::{INFINITE, WaitForSingleObject},
                };
                WaitForSingleObject(HANDLE(self.process.as_raw_handle()), INFINITE);
            }
        }
    }
}
fn journal(cwd: &std::path::Path) -> Vec<Message> {
    std::fs::read_to_string(cwd.join("received.jsonl"))
        .unwrap()
        .lines()
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .collect()
}
async fn drive<T>(events: &mut McpEvents, future: impl Future<Output = T>) -> (T, Vec<McpEvent>) {
    futures::pin_mut!(future);
    let mut seen = Vec::new();
    let result = poll_fn(|cx| {
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(event)) => seen.push(event),
                Poll::Ready(None) | Poll::Pending => return Poll::Pending,
            }
        }
    })
    .await;
    (result, seen)
}
async fn request_seen(events: &mut McpEvents) {
    loop {
        if let McpEvent::Transport(Event::Message(message)) = events
            .next()
            .await
            .expect("peer ended before request receipt")
            && message.field("method").unwrap().get() == "\"fixture/request_seen\""
        {
            return;
        }
    }
}
fn methods(messages: &[Message]) -> Vec<&str> {
    messages
        .iter()
        .filter_map(|message| match &message.kind {
            MessageKind::Request { method, .. } | MessageKind::Notification { method } => {
                Some(method.as_str())
            }
            _ => None,
        })
        .collect()
}

fn duplicate_result(error: McpError, operation: Operation, path: &str, key: &str, source: &str) {
    let McpError::InvalidResult {
        operation: actual,
        kind,
        field,
        response,
    } = error
    else {
        panic!("{error:?}")
    };
    assert_eq!(actual, operation);
    assert_eq!(field, path);
    assert_eq!(kind, InvalidKind::DuplicateKey { key: key.into() });
    assert_eq!(response.field("result").unwrap().get(), source);
}

#[test]
fn duplicate_survey_initialize_rows_fail_the_session() {
    if supervised("mcp::duplicate_survey_initialize_rows_fail_the_session") {
        return;
    }
    block_on(async {
        let base = initialize_result("2025-11-25");
        for (case, source, path, key) in [
            (
                "I1",
                base.replace(
                    r#""protocolVersion":"2025-11-25""#,
                    r#""protocolVersion":"2099-01-01","protocolVersion":"2025-11-25""#,
                ),
                "result",
                "protocolVersion",
            ),
            (
                "I2",
                base.replace(
                    r#""protocolVersion":"2025-11-25""#,
                    r#""protocolVersion":"2025-11-25","protocolVersion":"2099-01-01""#,
                ),
                "result",
                "protocolVersion",
            ),
            (
                "I3",
                base.replace(
                    r#""capabilities":{"#,
                    r#""capabilities":{"tools":{}},"capabilities":{"#,
                ),
                "result",
                "capabilities",
            ),
            (
                "I4",
                base.replace(
                    r#""tools":{"listChanged":true}"#,
                    r#""tools":{"listChanged":"x"},"tools":{}"#,
                ),
                "result.capabilities",
                "tools",
            ),
            (
                "I5",
                base.replace(r#""name":"fixture""#, r#""name":1,"name":"p""#),
                "result.serverInfo",
                "name",
            ),
            (
                "I6",
                base.replace(
                    r#""instructions":"fixture instructions""#,
                    r#""instructions":"a","instructions":"b""#,
                ),
                "result",
                "instructions",
            ),
            (
                "tools",
                base.replace(
                    r#""listChanged":true"#,
                    r#""listChanged":false,"listChanged":true"#,
                ),
                "result.capabilities.tools",
                "listChanged",
            ),
            (
                "unknown escape",
                base.replace(
                    r#""name":"fixture""#,
                    r#""extra":1,"\u0065xtra":2,"name":"fixture""#,
                ),
                "result.serverInfo",
                "extra",
            ),
        ] {
            let mut f = Fixture::start(json!({"initialize":source})).await;
            let init = f.client().initialize().unwrap();
            duplicate_result(
                drive(&mut f.events, init).await.0.unwrap_err(),
                Operation::Initialize,
                path,
                key,
                &source,
            );
            assert!(f.client().server_info().is_none(), "{case}");
            assert!(
                matches!(f.client().list_tools(), Err(McpError::NotReady)),
                "{case}"
            );
            assert_eq!(methods(&f.finish().await), ["initialize"], "{case}");
        }
    });
}

#[test]
fn duplicate_survey_list_and_call_rows_fail_whole_operations() {
    if supervised("mcp::duplicate_survey_list_and_call_rows_fail_whole_operations") {
        return;
    }
    block_on(async {
        for (case, operation, source, path, key) in [
            (
                "L1",
                Operation::ListTools,
                r#"{"tools":[{"name":"first","inputSchema":{"type":"object"}}],"tools":[{"name":"second","inputSchema":{"type":"object"}}]}"#,
                "result",
                "tools",
            ),
            (
                "L2",
                Operation::ListTools,
                r#"{"tools":[],"nextCursor":"c1","nextCursor":"c2"}"#,
                "result",
                "nextCursor",
            ),
            (
                "L3",
                Operation::ListTools,
                r#"{"tools":[{"name":"a","name":"fixture_tool","inputSchema":{"type":"object"}}]}"#,
                "result.tools[0]",
                "name",
            ),
            (
                "L4",
                Operation::ListTools,
                r#"{"tools":[{"name":"fixture_tool","name":5,"inputSchema":{"type":"object"}}]}"#,
                "result.tools[0]",
                "name",
            ),
            (
                "L5",
                Operation::ListTools,
                r#"{"tools":[{"name":"x","inputSchema":{"type":"array"},"inputSchema":{"type":"object"}}]}"#,
                "result.tools[0]",
                "inputSchema",
            ),
            (
                "L6",
                Operation::ListTools,
                r#"{"tools":[{"name":"x","inputSchema":{"type":"object","properties":{"path":{}},"properties":{}}}]}"#,
                "result.tools[0].inputSchema",
                "properties",
            ),
            (
                "L7",
                Operation::ListTools,
                r#"{"tools":[{"name":"x","inputSchema":{"type":"object","required":["path"],"required":["path","x"]}}]}"#,
                "result.tools[0].inputSchema",
                "required",
            ),
            (
                "output",
                Operation::ListTools,
                r#"{"tools":[{"name":"x","inputSchema":{"type":"object"},"outputSchema":{"type":"array","type":"object"}}]}"#,
                "result.tools[0].outputSchema",
                "type",
            ),
            (
                "C1",
                Operation::CallTool,
                r#"{"content":"x","content":[]}"#,
                "result",
                "content",
            ),
            (
                "C2",
                Operation::CallTool,
                r#"{"content":[],"isError":true,"isError":false}"#,
                "result",
                "isError",
            ),
            (
                "C3",
                Operation::CallTool,
                r#"{"content":[],"isError":"x","isError":true}"#,
                "result",
                "isError",
            ),
            (
                "C4",
                Operation::CallTool,
                r#"{"content":[{"type":"text","text":"a","text":"b"}]}"#,
                "result.content[0]",
                "text",
            ),
            (
                "C5",
                Operation::CallTool,
                r#"{"content":[],"structuredContent":1,"structuredContent":{}}"#,
                "result",
                "structuredContent",
            ),
            (
                "unknown",
                Operation::CallTool,
                r#"{"content":[{"type":"text","x":1,"x":2}]}"#,
                "result.content[0]",
                "x",
            ),
        ] {
            let mut f = Fixture::start(json!({"initialize":initialize_result("2025-11-25"), "pages":[source], "call":source})).await;
            f.open().await;
            let error = if operation == Operation::ListTools {
                let pending = f.client().list_tools().unwrap();
                drive(&mut f.events, pending).await.0.unwrap_err()
            } else {
                let pending = f.client().call_tool("x", &raw("{}")).unwrap();
                drive(&mut f.events, pending).await.0.unwrap_err()
            };
            duplicate_result(error, operation, path, key, source);
            assert_eq!(
                methods(&f.finish().await).len(),
                3,
                "{case}: no pagination or retry"
            );
        }
    });
}

#[test]
fn opaque_interiors_and_old_revision_extensions_are_preserved() {
    if supervised("mcp::opaque_interiors_and_old_revision_extensions_are_preserved") {
        return;
    }
    block_on(async {
        for revision in ["2025-11-25", "2025-06-18", "2024-11-05"] {
            let opaque = r#"{ "x":1, "\u0078":2, "n":1e-999 }"#;
            let output = if revision == "2024-11-05" {
                r#"[1,{"x":1,"x":2}]"#
            } else {
                r#"{"type":"object","properties":{"x":{"type":1,"type":2}}}"#
            };
            let structured = if revision == "2024-11-05" {
                "17"
            } else {
                opaque
            };
            let tool = format!(
                r#"{{"name":"x","inputSchema":{{"type":"object","properties":{{"x":{opaque}}}}},"outputSchema":{output},"extension":{opaque}}}"#
            );
            let page = format!(r#"{{"tools":[{tool}],"_meta":{opaque}}}"#);
            let result = format!(
                r#"{{"content":[{{"type":"extension","value":{opaque}}}],"structuredContent":{structured},"_meta":{opaque},"extension":{opaque}}}"#
            );
            let mut f = Fixture::start(
                json!({"initialize":initialize_result(revision),"pages":[page],"call":result}),
            )
            .await;
            f.open().await;
            let list = f.client().list_tools().unwrap();
            let list = drive(&mut f.events, list).await.0.unwrap();
            assert_eq!(list.tools[0].get(), tool);
            assert_eq!(list.pages[0].field("result").unwrap().get(), page);
            let call = f.client().call_tool("x", &raw(opaque)).unwrap();
            assert_eq!(
                drive(&mut f.events, call)
                    .await
                    .0
                    .unwrap()
                    .field("result")
                    .unwrap()
                    .get(),
                result
            );
            let messages = f.finish().await;
            assert!(
                messages[3]
                    .field("params")
                    .unwrap()
                    .get()
                    .contains(r#""x":1,"\u0078":2"#)
            );
        }
    });
}

#[test]
fn duplicate_server_methods_are_faults_without_replies() {
    if supervised("mcp::duplicate_server_methods_are_faults_without_replies") {
        return;
    }
    block_on(async {
        let mut f = Fixture::start(
            json!({"initialize":initialize_result("2025-11-25"),"duplicate_methods":true}),
        )
        .await;
        f.open().await;
        let call = f.client().call_tool("x", &raw("{}")).unwrap();
        let (result, mut seen) = drive(&mut f.events, call).await;
        result.unwrap();
        let close = f.client().close();
        let (exit, rest) = drive(&mut f.events, close).await;
        exit.unwrap();
        seen.extend(rest);
        while let Some(event) = f.events.next().await {
            seen.push(event);
        }
        assert_eq!(seen.iter().filter(|event| matches!(event, McpEvent::Transport(Event::Fault(error)) if error.kind == ErrorKind::DuplicateKey)).count(), 2);
        assert!(
            !seen
                .iter()
                .any(|event| matches!(event, McpEvent::ServerRequest { .. }))
        );
        let messages = journal(&f.cwd);
        assert_eq!(
            methods(&messages),
            ["initialize", "notifications/initialized", "tools/call"]
        );
        assert_eq!(messages.len(), 3);
    });
}

#[test]
fn accepted_revisions_order_raw_fields_and_tools() {
    if supervised("mcp::accepted_revisions_order_raw_fields_and_tools") {
        return;
    }
    block_on(async {
        // MCP lifecycle + schema.ts in each accepted revision (T020 AC1-3,6-10).
        for revision in ["2025-11-25", "2025-06-18", "2024-11-05"] {
            let init = initialize_result(revision);
            let tool = r#"{"name":"fixture_tool","inputSchema":{"type":"object","unknown":1e-999},"extension":184467440737095516160001}"#;
            let result = if revision == "2024-11-05" {
                r#"{"content":[{"type":"text","text":"one"},{"type":"text","text":"two"}],"extension":1.00000000000000000009}"#
            } else {
                r#"{"content":[],"structuredContent":{"n":184467440737095516160007},"isError":true,"_meta":{"n":1e-999},"extension":1.00000000000000000009}"#
            };
            let mut f = Fixture::start(json!({"initialize":init, "pages":[format!(r#"{{"tools":[{tool}],"nextCursor":"opaque \"🦀"}}"#), r#"{"tools":[],"extra":true}"#], "call":result})).await;
            assert!(matches!(
                f.client().call_tool("x", &raw("{}")),
                Err(McpError::NotReady)
            ));
            let info = f.open().await;
            assert_eq!(info.protocol_version(), revision);
            assert_eq!(info.response.field("result").unwrap().get(), init);
            assert_eq!(
                info.instructions().unwrap().get(),
                r#""fixture instructions""#
            );
            assert!(
                info.capabilities()
                    .get()
                    .contains("184467440737095516160123")
            );
            assert!(
                info.server_info()
                    .get()
                    .contains("1.23000000000000000000009")
            );
            assert!(matches!(
                f.client().initialize(),
                Err(McpError::InitializationAlreadyStarted)
            ));
            let list = f.client().list_tools().unwrap();
            let list = drive(&mut f.events, list).await.0.unwrap();
            assert_eq!(list.tools.len(), 1);
            assert_eq!(list.tools[0].get(), tool);
            assert_eq!(list.pages.len(), 2);
            let arguments = r#"{"n":184467440737095516160099,"decimal":1.234567890123456789012345,"same":1,"same":2}"#;
            let call = f
                .client()
                .call_tool("fixture_tool", &raw(arguments))
                .unwrap();
            let response = drive(&mut f.events, call).await.0.unwrap();
            assert_eq!(response.field("result").unwrap().get(), result);
            let received = f.finish().await;
            assert_eq!(
                methods(&received),
                [
                    "initialize",
                    "notifications/initialized",
                    "tools/list",
                    "tools/list",
                    "tools/call"
                ]
            );
            let params: Value =
                serde_json::from_str(received[0].field("params").unwrap().get()).unwrap();
            assert_eq!(
                params,
                json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"hbstudio","version":"0.1.0"}})
            );
            let params: std::collections::BTreeMap<String, Box<RawValue>> =
                serde_json::from_str(received[4].field("params").unwrap().get()).unwrap();
            assert_eq!(params["arguments"].get(), arguments);
            let cursor: Value =
                serde_json::from_str(received[3].field("params").unwrap().get()).unwrap();
            assert_eq!(cursor["cursor"], "opaque \"🦀");
        }
    });
}

#[test]
fn failed_initialization_is_terminal_with_original_response() {
    if supervised("mcp::failed_initialization_is_terminal_with_original_response") {
        return;
    }
    block_on(async {
        // AC4 / FB-1: unsupported revision, protocol rejection, missing and wrong
        // fields must remain distinct; never send initialized or discovery/retry.
        let mut cases = vec![
            (
                json!({"initialize":initialize_result("2025-03-26")}),
                "version",
            ),
            (
                json!({"initialize":initialize_result("unknown")}),
                "version",
            ),
            (
                json!({"initialize_error":r#"{"code":-32601,"message":"legacy refused","data":{"supported":["2026-07-28"],"n":184467440737095516160001}}"#}),
                "rpc",
            ),
        ];
        for field in ["protocolVersion", "capabilities", "serverInfo"] {
            let mut init: Value = serde_json::from_str(&initialize_result("2025-11-25")).unwrap();
            init.as_object_mut().unwrap().remove(field);
            cases.push((json!({"initialize":init.to_string()}), "missing"));
            init[field] = json!(42);
            cases.push((json!({"initialize":init.to_string()}), "type"));
        }
        for field in ["name", "version"] {
            let mut init: Value = serde_json::from_str(&initialize_result("2025-11-25")).unwrap();
            init["serverInfo"].as_object_mut().unwrap().remove(field);
            cases.push((json!({"initialize":init.to_string()}), "missing"));
            init["serverInfo"][field] = json!(false);
            cases.push((json!({"initialize":init.to_string()}), "type"));
        }
        for pointer in [
            "/capabilities/tools",
            "/capabilities/tools/listChanged",
            "/instructions",
        ] {
            let mut init: Value = serde_json::from_str(&initialize_result("2025-11-25")).unwrap();
            *init.pointer_mut(pointer).unwrap() = Value::Null;
            cases.push((json!({"initialize":init.to_string()}), "type"));
        }
        for (plan, expected) in cases {
            let mut f = Fixture::start(plan).await;
            let init = f.client().initialize().unwrap();
            let error = drive(&mut f.events, init).await.0.unwrap_err();
            match (error, expected) {
                (McpError::UnsupportedVersion { response, .. }, "version") => {
                    assert!(response.raw().contains("protocolVersion"))
                }
                (
                    McpError::Rejected {
                        operation: Operation::Initialize,
                        response,
                    },
                    "rpc",
                ) => {
                    assert_eq!(
                        response.field("error").unwrap().get(),
                        r#"{"code":-32601,"message":"legacy refused","data":{"supported":["2026-07-28"],"n":184467440737095516160001}}"#
                    );
                }
                (
                    McpError::InvalidResult {
                        kind: InvalidKind::MissingField,
                        response,
                        ..
                    },
                    "missing",
                )
                | (
                    McpError::InvalidResult {
                        kind: InvalidKind::WrongType,
                        response,
                        ..
                    },
                    "type",
                ) => assert!(response.field("result").is_some()),
                (error, expected) => panic!("{expected}: {error:?}"),
            }
            assert!(f.client().server_info().is_none());
            assert!(matches!(f.client().list_tools(), Err(McpError::NotReady)));
            assert!(matches!(
                f.client().initialize(),
                Err(McpError::InitializationAlreadyStarted)
            ));
            assert_eq!(methods(&f.finish().await), ["initialize"]);
        }
    });
}

#[test]
fn silence_is_pending_until_close_and_abnormal_exit_ends_all_requests() {
    if supervised("mcp::silence_is_pending_until_close_and_abnormal_exit_ends_all_requests") {
        return;
    }
    block_on(async {
        // AC5,9,14,15 / I7 / ST-3: no clock; peer's explicit receipt is the barrier.
        let mut f = Fixture::start(json!({"silence_initialize":true})).await;
        let mut init = f.client().initialize().unwrap();
        request_seen(&mut f.events).await;
        assert!((&mut init).now_or_never().is_none());
        assert!(f.client().server_info().is_none());
        f.client().close_stdin();
        assert!(matches!(
            drive(&mut f.events, init).await.0,
            Err(McpError::NoResponse(_))
        ));
        assert_eq!(methods(&f.finish().await), ["initialize"]);

        for mode in ["exit_initialize", "stdout_initialize"] {
            let mut f = Fixture::start(json!({mode:true})).await;
            let init = f.client().initialize().unwrap();
            assert!(matches!(
                drive(&mut f.events, init).await.0,
                Err(McpError::NoResponse(_))
            ));
            assert_eq!(methods(&f.finish().await), ["initialize"]);
        }
        let mut f = Fixture::start(
            json!({"initialize":initialize_result("2025-11-25"),"exit_after_calls":2}),
        )
        .await;
        f.open().await;
        let first = f.client().call_tool("one", &raw("{}")).unwrap();
        let second = f.client().call_tool("two", &raw("{}")).unwrap();
        let results = drive(&mut f.events, futures::future::join(first, second))
            .await
            .0;
        assert!(matches!(results.0, Err(McpError::NoResponse(_))));
        assert!(matches!(results.1, Err(McpError::NoResponse(_))));
        assert_eq!(f.client().wait().await.unwrap().code, Some(7));
        assert_eq!(
            methods(&f.finish().await),
            [
                "initialize",
                "notifications/initialized",
                "tools/call",
                "tools/call"
            ]
        );
    });
}

#[test]
fn dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart() {
    if supervised(
        "mcp::dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart",
    ) {
        return;
    }
    block_on(async {
        let mut f = Fixture::start(json!({"silence_initialize":true})).await;
        let init = f.client().initialize().unwrap();
        request_seen(&mut f.events).await;
        drop(init);
        assert!(matches!(
            f.client().initialize(),
            Err(McpError::InitializationAlreadyStarted)
        ));
        assert_eq!(methods(&f.finish().await), ["initialize"]);
        let mut f = Fixture::start(
            json!({"initialize":initialize_result("2025-11-25"),"silence_call":true}),
        )
        .await;
        f.open().await;
        let mut pending = f.client().call_tool("once", &raw("{}")).unwrap();
        request_seen(&mut f.events).await;
        assert!((&mut pending).now_or_never().is_none());
        drop(pending);
        assert_eq!(
            methods(&f.finish().await),
            ["initialize", "notifications/initialized", "tools/call"]
        );
    });
}

#[test]
fn tools_capability_empty_list_and_bad_arguments_are_explicit() {
    if supervised("mcp::tools_capability_empty_list_and_bad_arguments_are_explicit") {
        return;
    }
    block_on(async {
        let mut f = Fixture::start(json!({"initialize":r#"{"protocolVersion":"2025-11-25","capabilities":{},"serverInfo":{"name":"fixture","version":"1"}}"#})).await;
        let info = f.open().await;
        assert!(info.instructions().is_none());
        assert!(matches!(
            f.client().list_tools(),
            Err(McpError::ToolsUnavailable { .. })
        ));
        assert!(matches!(
            f.client().call_tool("x", &raw("{}")),
            Err(McpError::ToolsUnavailable { .. })
        ));
        assert_eq!(
            methods(&f.finish().await),
            ["initialize", "notifications/initialized"]
        );
        let mut f = Fixture::start(json!({"initialize":initialize_result("2025-11-25")})).await;
        f.open().await;
        assert!(matches!(
            f.client().call_tool("x", &raw("[]")),
            Err(McpError::InvalidArguments { .. })
        ));
        let pending = f.client().list_tools().unwrap();
        assert!(
            drive(&mut f.events, pending)
                .await
                .0
                .unwrap()
                .tools
                .is_empty()
        );
        assert_eq!(
            methods(&f.finish().await),
            ["initialize", "notifications/initialized", "tools/list"]
        );
    });
}

#[test]
fn malformed_tool_envelopes_are_distinct_and_preserve_source() {
    if supervised("mcp::malformed_tool_envelopes_are_distinct_and_preserve_source") {
        return;
    }
    block_on(async {
        // Official schema.ts InitializeResult/Implementation/Tool/ListToolsResult/
        // CallToolResult; only the envelope/descriptor fields documented by T020.
        let cases = [
            (false, "{}", InvalidKind::MissingField, "result.tools"),
            (
                false,
                r#"{"tools":null}"#,
                InvalidKind::WrongType,
                "result.tools",
            ),
            (
                false,
                r#"{"tools":[{}]}"#,
                InvalidKind::MissingField,
                "result.tools[0].name",
            ),
            (
                false,
                r#"{"tools":[{"name":1}]}"#,
                InvalidKind::WrongType,
                "result.tools[0].name",
            ),
            (
                false,
                r#"{"tools":[{"name":"x"}]}"#,
                InvalidKind::MissingField,
                "result.tools[0].inputSchema",
            ),
            (
                false,
                r#"{"tools":[{"name":"x","inputSchema":null}]}"#,
                InvalidKind::WrongType,
                "result.tools[0].inputSchema",
            ),
            (
                false,
                r#"{"tools":[{"name":"x","inputSchema":{}}]}"#,
                InvalidKind::MissingField,
                "result.tools[0].inputSchema.type",
            ),
            (
                false,
                r#"{"tools":[],"nextCursor":false}"#,
                InvalidKind::WrongType,
                "result.nextCursor",
            ),
            (true, "{}", InvalidKind::MissingField, "result.content"),
            (
                true,
                r#"{"content":{}}"#,
                InvalidKind::WrongType,
                "result.content",
            ),
            (
                true,
                r#"{"content":[],"isError":0}"#,
                InvalidKind::WrongType,
                "result.isError",
            ),
            (
                true,
                r#"{"content":[],"structuredContent":[]}"#,
                InvalidKind::WrongType,
                "result.structuredContent",
            ),
            (
                true,
                r#"{"content":[],"_meta":null}"#,
                InvalidKind::WrongType,
                "result._meta",
            ),
        ];
        for (call, result, expected, path) in cases {
            let mut f = Fixture::start(json!({"initialize":initialize_result("2025-11-25"),"pages":[result],"call":result})).await;
            f.open().await;
            let error = if call {
                let pending = f.client().call_tool("x", &raw("{}")).unwrap();
                drive(&mut f.events, pending).await.0.unwrap_err()
            } else {
                let pending = f.client().list_tools().unwrap();
                drive(&mut f.events, pending).await.0.unwrap_err()
            };
            match error {
                McpError::InvalidResult {
                    kind,
                    field,
                    response,
                    ..
                } => {
                    assert_eq!(kind, expected);
                    assert_eq!(field, path);
                    assert_eq!(response.field("result").unwrap().get(), result);
                }
                error => panic!("{error:?}"),
            }
            assert_eq!(f.finish().await.len(), 3);
        }
    });
}

#[test]
fn rpc_errors_and_no_response_never_become_tool_results() {
    if supervised("mcp::rpc_errors_and_no_response_never_become_tool_results") {
        return;
    }
    block_on(async {
        for operation in ["call", "list"] {
            for fault in ["error", "stdout", "exit"] {
                let mut f = Fixture::start(json!({"initialize":initialize_result("2025-11-25"),"fault_operation":operation,"fault":fault})).await;
                f.open().await;
                let error = if operation == "call" {
                    let pending = f.client().call_tool("x", &raw("{}")).unwrap();
                    drive(&mut f.events, pending).await.0.unwrap_err()
                } else {
                    let pending = f.client().list_tools().unwrap();
                    drive(&mut f.events, pending).await.0.unwrap_err()
                };
                match error {
                    McpError::Rejected { response, .. } if fault == "error" => {
                        assert_eq!(response.field("error").unwrap().get(), peer::ERROR)
                    }
                    McpError::NoResponse(_) if fault != "error" => {}
                    error => panic!("{error:?}"),
                }
                assert_eq!(f.finish().await.len(), 3);
            }
        }
    });
}

#[test]
fn pagination_has_cursor_page_tool_and_byte_bounds() {
    if supervised("mcp::pagination_has_cursor_page_tool_and_byte_bounds") {
        return;
    }
    block_on(async {
        for (mode, expected) in [
            ("repeat", PaginationLimit::RepeatedCursor),
            ("endless", PaginationLimit::Pages),
            ("tools", PaginationLimit::Tools),
            ("bytes", PaginationLimit::Bytes),
        ] {
            let mut f = Fixture::start(
                json!({"initialize":initialize_result("2025-11-25"),"pagination":mode}),
            )
            .await;
            f.open().await;
            let pending = f.client().list_tools().unwrap();
            match drive(&mut f.events, pending).await.0.unwrap_err() {
                McpError::Pagination { limit, response } => {
                    assert_eq!(limit, expected);
                    assert!(response.field("result").is_some());
                }
                error => panic!("{error:?}"),
            }
            let received = f.finish().await;
            let pages = received.len() - 2;
            match mode {
                "repeat" => assert_eq!(pages, 2),
                "endless" => assert_eq!(pages, MAX_TOOL_PAGES),
                _ => assert!(pages < MAX_TOOL_PAGES),
            }
        }
    });
}

#[test]
fn server_requests_and_unrecognized_messages_are_visible_and_connection_continues() {
    if supervised(
        "mcp::server_requests_and_unrecognized_messages_are_visible_and_connection_continues",
    ) {
        return;
    }
    block_on(async {
        // MCP ping MUST reply {}, undeclared client capabilities -> -32601.
        // AC12-13: peer waits for each response, so dropping either reply deadlocks.
        let mut f =
            Fixture::start(json!({"initialize":initialize_result("2025-11-25"),"duplex":true}))
                .await;
        let pending = f.client().initialize().unwrap();
        let (info, mut seen) = drive(&mut f.events, pending).await;
        assert!(info.is_ok());
        let pending = f.client().call_tool("x", &raw("{}")).unwrap();
        let (result, events) = drive(&mut f.events, pending).await;
        assert!(result.is_ok());
        seen.extend(events);
        let close = f.client().close();
        let (_, events) = drive(&mut f.events, close).await;
        seen.extend(events);
        while let Some(event) = f.events.next().await {
            seen.push(event);
        }
        let replies: Vec<_> = seen
            .iter()
            .filter_map(|e| match e {
                McpEvent::ServerRequest { request, reply } => {
                    assert!(reply.is_ok());
                    Some(request)
                }
                _ => None,
            })
            .collect();
        assert_eq!(replies.len(), 5);
        assert!(seen.iter().any(|e| matches!(e, McpEvent::Transport(Event::Fault(error)) if error.kind == ErrorKind::InvalidJson && error.excerpt == b"fixture noise")));
        for method in [
            "notifications/tools/list_changed",
            "notifications/message",
            "fixture/unknown",
        ] {
            assert!(seen.iter().any(|e| matches!(e, McpEvent::Transport(Event::Message(m)) if m.field("method").unwrap().get() == format!("\"{method}\""))));
        }
        let received = journal(&f.cwd);
        let responses: Vec<_> = received
            .iter()
            .filter(|m| matches!(m.kind, MessageKind::Response { .. }))
            .collect();
        assert_eq!(responses.len(), 5);
        assert_eq!(responses[0].field("result").unwrap().get(), "{}");
        for response in &responses[1..] {
            assert_eq!(
                serde_json::from_str::<Value>(response.field("error").unwrap().get()).unwrap()["code"],
                -32601
            );
        }
        assert_eq!(
            methods(&received),
            ["initialize", "notifications/initialized", "tools/call"]
        );
    });
}
