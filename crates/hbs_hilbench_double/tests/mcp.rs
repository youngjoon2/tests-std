// 대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// 대역 자체의 MCP 시험이며 클라이언트와의 계약 시험은 inspect_contract.rs에 있다.
// Expectations come from HC-207..211 and the MCP 2025-11-25 specification;
// no client implementation, client types, or client fixtures participate.
#![allow(clippy::expect_used)]

use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::Duration;

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Vec<u8>>,
    reader: Option<JoinHandle<()>>,
    errors: Option<JoinHandle<Vec<u8>>>,
    directory: PathBuf,
}

impl Peer {
    fn new(scenario: &str) -> Self {
        // HC-005 / document 04 section 1 L15; the workspace is deliberately
        // nonexistent, contains Korean/spaces, and is not created by the peer.
        Self::with_args(
            scenario,
            &["mcp", "serve", "--workspace", "FAKE-ONLY 작업 폴더"],
        )
    }

    fn with_args(scenario: &str, args: &[&str]) -> Self {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crates directory")
            .parent()
            .expect("workspace directory");
        let directory = workspace.join("target").join(format!(
            "MCP 대역 시험 {} {}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).expect("create own directory under target");
        let mut executable = directory.join(format!("hbs_hilbench_double-{scenario}"));
        if !std::env::consts::EXE_EXTENSION.is_empty() {
            executable.set_extension(std::env::consts::EXE_EXTENSION);
        }
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable)
            .expect("copy only our built surrogate");
        let mut command = Command::new(executable);
        command
            .args(args)
            .current_dir(&directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // HC-102/155: native argv invocation, no shell or desktop interaction.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = command.spawn().expect("start only this test's surrogate");
        let input = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let mut stderr = child.stderr.take().expect("stderr");
        let (sender, lines) = mpsc::channel();
        let reader = thread::spawn(move || {
            let mut stdout = BufReader::new(stdout);
            loop {
                let mut line = Vec::new();
                if stdout.read_until(b'\n', &mut line).expect("read stdout") == 0 {
                    break;
                }
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let errors = thread::spawn(move || {
            let mut bytes = Vec::new();
            stderr.read_to_end(&mut bytes).expect("read stderr");
            bytes
        });
        Self {
            child,
            input: Some(input),
            lines,
            reader: Some(reader),
            errors: Some(errors),
            directory,
        }
    }

    fn send(&mut self, value: Value) {
        let mut bytes = serde_json::to_vec(&value).expect("serialize test input");
        bytes.push(b'\n');
        self.send_bytes(&bytes);
    }

    fn send_bytes(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().expect("open stdin");
        input.write_all(bytes).expect("write input");
        input.flush().expect("flush input");
    }

    fn line(&self) -> String {
        let bytes = self
            .lines
            .recv_timeout(Duration::from_secs(10))
            .expect("receive MCP line without sleep or polling");
        // HC-192 / document 04 section 1 L20: one UTF-8 message, LF only.
        assert_eq!(bytes.last(), Some(&b'\n'));
        assert!(!bytes.contains(&b'\r'));
        let line = String::from_utf8(bytes).expect("UTF-8 MCP output");
        let value: Value = serde_json::from_str(&line).expect("one JSON message per line");
        assert_eq!(value["jsonrpc"], "2.0");
        line
    }

    fn response(&self, id: Value) -> (String, Value) {
        let line = self.line();
        let value: Value = serde_json::from_str(&line).expect("response object");
        assert_eq!(value.get("id"), Some(&id));
        assert!(value.get("method").is_none());
        assert_ne!(value.get("result").is_some(), value.get("error").is_some());
        (line, value)
    }

    fn request(&mut self, id: i64, method: &str, params: Value) -> (String, Value) {
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        self.response(json!(id))
    }

    fn initialize(&mut self) -> Value {
        let (_, value) = self.request(1, "initialize", initialization());
        assert_initialize(&value["result"]);
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        value["result"].clone()
    }

    fn finish(&mut self, code: i32) -> Vec<u8> {
        self.input.take();
        // EOF must end even an unanswered call (T029 criteria 2/9). The
        // channel disconnect is an EOF event, not a periodic process poll.
        let end = self.lines.recv_timeout(Duration::from_secs(10));
        assert!(
            matches!(end, Err(mpsc::RecvTimeoutError::Disconnected)),
            "no extra MCP output after final response/EOF: {end:?}"
        );
        assert_eq!(
            self.child.wait().expect("reap surrogate").code(),
            Some(code)
        );
        self.reader
            .take()
            .expect("stdout reader")
            .join()
            .expect("join reader");
        self.errors
            .take()
            .expect("stderr reader")
            .join()
            .expect("join stderr")
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.input.take();
        // Failure cleanup is restricted to the child PID this test created.
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        if let Some(errors) = self.errors.take() {
            let _ = errors.join();
        }
        fs::remove_dir_all(&self.directory).expect("remove only own target directory");
    }
}

fn initialization() -> Value {
    // MCP lifecycle: all three initialize request fields are required.
    json!({"protocolVersion":"2025-11-25","capabilities":{},
        "clientInfo":{"name":"placeholder-test-client","version":"placeholder-version"}})
}

fn inspect(path: &str) -> Value {
    // HC-085/210: only the path argument, with no interpretation in the double.
    json!({"name":"hilbench_inspect_script","arguments":{"path":path}})
}

fn assert_initialize(result: &Value) {
    // HC-163; MCP 2025-11-25 lifecycle / InitializeResult and Implementation.
    assert_eq!(result["protocolVersion"], "2025-11-25");
    assert!(result["capabilities"].is_object());
    assert!(result["capabilities"]["tools"].is_object());
    for key in ["name", "version"] {
        assert!(
            result["serverInfo"][key]
                .as_str()
                .expect("serverInfo string")
                .contains("placeholder")
        );
    }
}

fn assert_tool(tool: &Value) {
    // HC-209; MCP Tool schema: name and object inputSchema are required.
    assert_eq!(tool["name"], "hilbench_inspect_script");
    assert_eq!(tool["inputSchema"]["type"], "object");
    assert_eq!(tool["inputSchema"]["properties"]["path"]["type"], "string");
    assert_eq!(tool["inputSchema"]["required"], json!(["path"]));
}

fn envelope(result: &Value) -> Value {
    // HC-207: exactly one text block, containing exactly one envelope document.
    let content = result["content"]
        .as_array()
        .expect("required content array");
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "text");
    serde_json::from_str(content[0]["text"].as_str().expect("required text string"))
        .expect("one envelope document")
}

fn assert_normal(result: &Value) {
    assert!(result.get("isError").is_none() || result["isError"] == false);
    let envelope = envelope(result);
    // HC-208/200: integer one and true are separate from mere JSON presence.
    assert_eq!(envelope["schema_version"].as_u64(), Some(1));
    assert_eq!(envelope["ok"], true);
    assert!(envelope.get("error").is_none());
    let data = &envelope["data"];
    assert!(data.is_object());
    // HC-211: the normal fixture must actually exercise every known key/type.
    let errors = data["errors"].as_array().expect("required errors array");
    assert_eq!(errors.len(), 2);
    assert!(errors[0].is_string());
    assert!(errors[1].is_object());
    for key in ["message", "command"] {
        assert!(errors[1][key].is_string());
    }
    assert!(errors[1]["line"].is_i64());
    for key in ["tc", "sequence"] {
        assert!(errors[1][key].is_i64() || errors[1][key].is_string());
    }
    assert!(data.get("command_samples").is_some());
    assert_eq!(data["truncated"], false);
}

fn assert_error(value: &Value, code: i64) {
    assert!(value.get("result").is_none());
    assert_eq!(value["error"]["code"].as_i64(), Some(code));
    assert!(value["error"]["message"].is_string());
}

#[test]
fn normal_session_enforces_order_preserves_ids_and_reports_own_errors() {
    let mut peer = Peer::new("normal");
    // T029 decision 4: both tool methods require notifications/initialized.
    for (id, method, params) in [
        (10, "tools/list", json!({})),
        (11, "tools/call", inspect("C:/tc/routing.csv")),
    ] {
        assert_error(&peer.request(id, method, params).1, -32002);
    }
    let (_, initialized) = peer.request(1, "initialize", initialization());
    assert_initialize(&initialized["result"]);
    assert_error(&peer.request(12, "tools/list", json!({})).1, -32002);
    assert_error(
        &peer
            .request(13, "tools/call", inspect("C:/tc/routing.csv"))
            .1,
        -32002,
    );
    peer.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    assert_error(&peer.request(14, "initialize", initialization()).1, -32600);

    let (_, list) = peer.request(2, "tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().expect("tools array");
    // T037 decision 1 / HC-216: inspection plus the four execution tools.
    assert_eq!(tools.len(), 5);
    assert_tool(&tools[0]);
    assert!(list["result"].get("nextCursor").is_none());
    let (_, first) = peer.request(3, "tools/call", inspect("C:/tc/routing.csv"));
    assert_normal(&first["result"]);
    for (id, path) in [(4, ""), (5, "FAKE-ONLY 한글 경로 / ../ \" 인자")] {
        // T029 decision 5: no file read, path resolution, or path-dependent data.
        let (_, next) = peer.request(id, "tools/call", inspect(path));
        assert_eq!(next["result"], first["result"]);
    }
    let string_id = "placeholder-id \" 한글";
    peer.send(json!({"jsonrpc":"2.0","id":string_id,"method":"ping"}));
    assert_eq!(peer.response(json!(string_id)).1["result"], json!({}));

    // JSON-RPC 2.0 section 5: method/parse/request/params have distinct codes.
    assert_error(
        &peer.request(20, "placeholder-unknown-method", json!({})).1,
        -32601,
    );
    peer.send_bytes(b"not-json\n");
    assert_error(&peer.response(Value::Null).1, -32700);
    peer.send_bytes(b"\xff\n");
    assert_error(&peer.response(Value::Null).1, -32700);
    // FB-9: duplicate request keys must not be collapsed to the last value.
    peer.send_bytes(
        br#"{"jsonrpc":"2.0","id":30,"\u0069d":31,"method":"ping"}
"#,
    );
    assert_error(&peer.response(Value::Null).1, -32600);
    // The double's bounded-input contract: discard the rest of one oversized
    // frame, report an invalid request, then accept the next line normally.
    let mut oversized = vec![b'x'; 1024 * 1024 + 1];
    oversized.push(b'\n');
    peer.send_bytes(&oversized);
    assert_error(&peer.response(Value::Null).1, -32600);
    peer.send(json!({"jsonrpc":"2.0","method":"tools/list"}));
    assert_error(&peer.response(Value::Null).1, -32600);
    for (id, params) in [
        (
            21,
            json!({"name":"placeholder-unknown-tool","arguments":{"path":""}}),
        ),
        (22, json!({"name":"hilbench_inspect_script","arguments":{}})),
        (
            23,
            json!({"name":"hilbench_inspect_script","arguments":{"path":false}}),
        ),
    ] {
        assert_error(&peer.request(id, "tools/call", params).1, -32602);
    }
    // A valid request after every error proves the connection remains usable.
    assert_normal(
        &peer
            .request(24, "tools/call", inspect("placeholder-path"))
            .1["result"],
    );
    assert!(peer.finish(0).is_empty());
}

const SCENARIOS: &[&str] = &[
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
];

fn check_list(scenario: &str, raw: &str, result: &Value) {
    // HC-209: only the named inspect tool is usable; no guessed other tool.
    let tools = result["tools"].as_array().expect("required tools array");
    assert!(result.get("nextCursor").is_none());
    if scenario == "mcp-no-tools" {
        assert!(tools.is_empty());
        return;
    }
    assert_eq!(
        tools.len(),
        if scenario == "mcp-extra-tool" { 2 } else { 1 }
    );
    let inspect = tools
        .iter()
        .find(|tool| tool["name"] == "hilbench_inspect_script")
        .expect("named inspect descriptor");
    assert_eq!(inspect["inputSchema"]["type"], "object");
    match scenario {
        "mcp-duplicate-properties" => {
            // T030 decision 2 / interface 7 section 9.2: both path keys are
            // direct members of this one properties object on the wire.
            let result = raw_field(raw, "result");
            let tools = raw_array(raw_field(result, "tools"));
            assert_eq!(tools.len(), 1);
            let schema = raw_field(tools[0], "inputSchema");
            let values = raw_field_values(raw_field(schema, "properties"), "path");
            assert_eq!(values.len(), 2);
            for value in values {
                assert_eq!(
                    serde_json::from_str::<Value>(value).expect("path schema"),
                    json!({"type":"string"})
                );
            }
            assert_tool(inspect);
        }
        "mcp-no-path" => {
            assert!(inspect["inputSchema"]["properties"].is_object());
            assert!(inspect["inputSchema"]["properties"].get("path").is_none());
        }
        "mcp-extra-required" => {
            assert_eq!(
                inspect["inputSchema"]["properties"]["path"]["type"],
                "string"
            );
            let required = inspect["inputSchema"]["required"]
                .as_array()
                .expect("required array");
            assert_eq!(required.len(), 2);
            assert!(required.contains(&json!("path")));
            assert!(required.iter().any(|value| {
                value
                    .as_str()
                    .is_some_and(|key| key.starts_with("placeholder"))
            }));
        }
        _ => assert_tool(inspect),
    }
    if scenario == "mcp-extra-tool" {
        let other = tools
            .iter()
            .find(|tool| tool["name"] != "hilbench_inspect_script")
            .expect("one deliberately fake tool");
        assert!(
            other["name"]
                .as_str()
                .expect("tool name")
                .starts_with("placeholder")
        );
        assert_eq!(other["inputSchema"]["type"], "object");
    }
}

// Split only outside strings and nested values. serde_json validates the whole
// object/array first; these slices retain repeated members that Value erases.
// This test-side structural oracle never reads the client or double internals.
fn raw_parts(source: &str, delimiter: u8) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    for (at, byte) in source.bytes().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted = false;
            }
        } else {
            match byte {
                b'"' => quoted = true,
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth -= 1,
                byte if byte == delimiter && depth == 0 => {
                    parts.push(source[start..at].trim());
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    if !source[start..].trim().is_empty() {
        parts.push(source[start..].trim());
    }
    parts
}

fn raw_field_values<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    let source = source.trim();
    assert!(
        serde_json::from_str::<Value>(source)
            .expect("valid object")
            .is_object()
    );
    raw_parts(&source[1..source.len() - 1], b',')
        .into_iter()
        .filter_map(|member| {
            let pair = raw_parts(member, b':');
            assert_eq!(pair.len(), 2);
            let name: String = serde_json::from_str(pair[0]).expect("member name");
            (name == key).then_some(pair[1])
        })
        .collect()
}

fn raw_field<'a>(source: &'a str, key: &str) -> &'a str {
    let values = raw_field_values(source, key);
    assert_eq!(values.len(), 1, "one {key} member");
    values[0]
}

fn raw_array(source: &str) -> Vec<&str> {
    let source = source.trim();
    assert!(
        serde_json::from_str::<Value>(source)
            .expect("valid array")
            .is_array()
    );
    raw_parts(&source[1..source.len() - 1], b',')
}

#[test]
fn raw_member_checks_distinguish_nested_objects_and_array_elements() {
    // T029 review F1 mutations: nested keys and separate array elements must
    // never satisfy an expectation of two members in the same object.
    let result =
        r#"{"content":[{"text":"first","isError":true},{"text":"second"}],"isError":false}"#;
    assert_eq!(raw_field_values(result, "isError"), ["false"]);
    let content = raw_array(raw_field(result, "content"));
    assert_eq!(raw_field_values(content[0], "text"), [r#""first""#]);
    assert_eq!(raw_field_values(content[1], "text"), [r#""second""#]);
    let envelope = r#"{"ok":false,"data":{"ok":true,"errors":[]}}"#;
    assert_eq!(raw_field_values(envelope, "ok"), ["false"]);
    // JSON escaping is decoded for names, but punctuation inside strings and
    // nested values does not split the enclosing object.
    assert_eq!(
        raw_field_values(r#"{"text":"{,:}\\\"","\u0074ext":{"text":[1,2]}}"#, "text").len(),
        2
    );
}

fn check_result(scenario: &str, raw: &str, result: &Value) {
    match scenario {
        "mcp-non-text" => {
            let blocks = result["content"].as_array().expect("content array");
            assert_eq!(blocks.len(), 1);
            assert_ne!(blocks[0]["type"], "text");
        }
        "mcp-two-content" => {
            let blocks = result["content"].as_array().expect("content array");
            assert_eq!(blocks.len(), 2);
            assert!(
                blocks
                    .iter()
                    .all(|block| block["type"] == "text" && block["text"].is_string())
            );
        }
        "mcp-tool-error-text" => {
            assert_eq!(result["isError"], true);
            let blocks = result["content"].as_array().expect("content array");
            assert_eq!(blocks.len(), 1);
            assert_eq!(blocks[0]["type"], "text");
            assert!(
                serde_json::from_str::<Value>(blocks[0]["text"].as_str().expect("text")).is_err()
            );
        }
        "mcp-duplicate-result" => {
            // interfaces.md 4.10 / HC-207: inspect the wire bytes before a
            // JSON Value map would erase one of the two conflicting values.
            assert_eq!(
                raw_field_values(raw_field(raw, "result"), "isError"),
                ["true", "false"]
            );
        }
        "mcp-duplicate-content" => {
            // HC-207: duplicate text keys exist in one content object on wire.
            let result = raw_field(raw, "result");
            let content = raw_array(raw_field(result, "content"));
            assert_eq!(content.len(), 1);
            assert_eq!(raw_field(content[0], "type"), r#""text""#);
            let texts = raw_field_values(content[0], "text");
            assert_eq!(texts.len(), 2);
            assert_eq!(texts[0], texts[1]);
        }
        "mcp-duplicate-envelope" | "mcp-duplicate-data" => {
            let text = result["content"][0]["text"]
                .as_str()
                .expect("envelope text");
            // HC-196(7)/208: decoded text is still the original JSON document,
            // so direct-member slices retain duplicates and their parent.
            if scenario == "mcp-duplicate-envelope" {
                assert_eq!(raw_field_values(text, "ok"), ["false", "true"]);
            } else {
                let errors = raw_field_values(raw_field(text, "data"), "errors");
                assert_eq!(errors.len(), 2);
                assert_eq!(raw_array(errors[0]).len(), 2);
                assert_eq!(errors[1], "[]");
            }
        }
        "mcp-tool-error" | "mcp-busy" | "mcp-unknown-error" => {
            // HC-207/208: isError and envelope failure are separate evidence.
            assert_eq!(
                result.get("isError") == Some(&Value::Bool(true)),
                scenario == "mcp-tool-error"
            );
            let envelope = envelope(result);
            assert_eq!(envelope["schema_version"].as_u64(), Some(1));
            assert_eq!(envelope["ok"], false);
            assert!(envelope.get("data").is_none());
            assert!(envelope["error"]["message"].is_string());
            let code = envelope["error"]["code"]
                .as_str()
                .expect("error code string");
            if scenario == "mcp-busy" {
                assert_eq!(code, "busy");
            }
            if scenario == "mcp-unknown-error" {
                assert!(code.starts_with("placeholder"));
            }
        }
        "mcp-schema-2" => assert_eq!(envelope(result)["schema_version"].as_u64(), Some(2)),
        "mcp-null" => {
            // HC-196(4): null must exist, rather than an omitted field.
            let envelope = envelope(result);
            assert_eq!(envelope["data"].get("truncated"), Some(&Value::Null));
        }
        "mcp-extra-keys" => {
            assert_normal(result);
            let envelope = envelope(result);
            assert!(
                envelope
                    .as_object()
                    .expect("envelope object")
                    .keys()
                    .any(|key| key.starts_with("placeholder"))
                    || envelope["data"]
                        .as_object()
                        .expect("data object")
                        .keys()
                        .any(|key| key.starts_with("placeholder"))
            );
        }
        "mcp-no-message" => {
            // HC-211: accepted as an opaque location, not a malformed item.
            let envelope = envelope(result);
            let location = &envelope["data"]["errors"][1];
            assert!(location.is_object());
            assert!(location.get("message").is_none());
            assert!(location.get("tc").is_some());
        }
        "mcp-location-type" => assert!(envelope(result)["data"]["errors"][1]["tc"].is_boolean()),
        "mcp-truncated" => assert_eq!(envelope(result)["data"]["truncated"], true),
        "mcp-no-truncated" => assert!(envelope(result)["data"].get("truncated").is_none()),
        // HC-211: no reported errors is not a pass result.
        "mcp-empty-errors" => assert_eq!(envelope(result)["data"]["errors"], json!([])),
        _ => assert_normal(result),
    }
}

#[test]
fn each_injection_uses_one_process_with_its_own_ordered_session() {
    for scenario in SCENARIOS {
        let mut peer = Peer::new(scenario);
        if *scenario == "mcp-init-error" {
            assert_error(&peer.request(1, "initialize", initialization()).1, -32602);
            assert!(peer.finish(0).is_empty());
            continue;
        }
        peer.initialize();
        let (listed_raw, listed) = peer.request(2, "tools/list", json!({}));
        check_list(scenario, &listed_raw, &listed["result"]);
        if matches!(
            *scenario,
            "mcp-no-tools" | "mcp-no-path" | "mcp-extra-required" | "mcp-duplicate-properties"
        ) {
            // README: the boundary precedes the ping; only its matching empty
            // reply releases the confirmation. A client ping orders this check
            // without a timeout-based assertion that no notification arrived.
            let boundary: Value = serde_json::from_str(&peer.line()).expect("ready boundary");
            assert_eq!(
                boundary,
                json!({"jsonrpc":"2.0","method":"notifications/placeholder-ready-boundary"})
            );
            let ping: Value = serde_json::from_str(&peer.line()).expect("readiness ping");
            assert_eq!(
                ping,
                json!({"jsonrpc":"2.0","id":"placeholder-ready-ping","method":"ping"})
            );
            assert_eq!(peer.request(20, "ping", json!({})).1["result"], json!({}));
            peer.send(json!({"jsonrpc":"2.0","id":ping["id"],"result":{}}));
            let confirmed: Value = serde_json::from_str(&peer.line()).expect("ready confirmation");
            assert_eq!(
                confirmed,
                json!({"jsonrpc":"2.0","method":"notifications/placeholder-ready-confirmed"})
            );
        }
        peer.send(json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
            "params":inspect("C:/tc/routing.csv")}));
        if *scenario == "mcp-exit" {
            assert!(peer.finish(17).is_empty());
            continue;
        }
        if *scenario == "mcp-silent" {
            // A later ping is a deterministic processing barrier: no inspect
            // response may precede its response or appear after closing stdin.
            assert_eq!(peer.request(4, "ping", json!({})).1["result"], json!({}));
            assert!(peer.finish(0).is_empty());
            continue;
        }
        if *scenario == "mcp-ping" {
            let ping: Value = serde_json::from_str(&peer.line()).expect("server ping");
            assert_eq!(ping["method"], "ping");
            assert_eq!(ping["id"], "placeholder-ping-1");
            assert_eq!(peer.request(4, "ping", json!({})).1["result"], json!({}));
            peer.send(json!({"jsonrpc":"2.0","id":"placeholder-wrong-ping","result":{}}));
            peer.send(json!({"jsonrpc":"2.0","id":ping["id"],"result":{"placeholder":true}}));
            peer.send_bytes(br#"{"jsonrpc":"2.0","id":"placeholder-ping-1","result":{"placeholder":true},"result":{}}
"#);
            // Wrong id and nonempty result cannot release the pending call.
            assert_eq!(peer.request(6, "ping", json!({})).1["result"], json!({}));
            // HC-193 / MCP ping: only matching {} result releases the call.
            peer.send(json!({"jsonrpc":"2.0","id":ping["id"],"result":{}}));
            assert_normal(&peer.response(json!(3)).1["result"]);
            peer.send(json!({"jsonrpc":"2.0","id":5,"method":"tools/call",
                "params":inspect("placeholder-path")}));
            let ping: Value = serde_json::from_str(&peer.line()).expect("second ping");
            assert_eq!(ping["method"], "ping");
            assert_eq!(ping["id"], "placeholder-ping-2");
            let diagnostics = String::from_utf8(peer.finish(0)).expect("UTF-8 diagnostics");
            assert_eq!(diagnostics.lines().count(), 3);
            continue;
        }
        let (raw, first) = peer.response(json!(3));
        let (second_raw, second) = peer.request(4, "tools/call", inspect("FAKE-ONLY 다른 경로"));
        // T029 criterion 8: deterministic bytes except the request id. Repeat
        // within the existing process instead of launching another copy.
        let expected = raw.replacen("\"id\":3", "\"id\":4", 1);
        assert_eq!(second_raw, expected, "scenario {scenario}");
        if *scenario == "mcp-rpc-error" {
            assert_error(&first, -32000);
            assert_error(&second, -32000);
        } else {
            check_result(scenario, &raw, &first["result"]);
            check_result(scenario, &second_raw, &second["result"]);
        }
        assert!(peer.finish(0).is_empty(), "scenario {scenario}");
    }
}

#[test]
fn notifications_and_unmatched_responses_are_diagnostic_without_replies() {
    let mut peer = Peer::new("normal");
    assert_initialize(&peer.request(1, "initialize", initialization()).1["result"]);
    peer.send_bytes(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{"placeholder":1,"placeholder":2}}
"#);
    // A malformed notification must neither receive a response nor make the
    // server ready. The next request is the deterministic ordering barrier.
    assert_error(&peer.request(2, "tools/list", json!({})).1, -32002);
    peer.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    peer.send(json!({"jsonrpc":"2.0","method":"notifications/placeholder-unknown"}));
    peer.send(json!({"jsonrpc":"2.0","id":"placeholder-unmatched","result":{}}));
    peer.send(json!({"jsonrpc":"2.0","id":"placeholder-malformed","result":{},"error":{}}));
    // A ping after the unanswerable lines is the no-reply barrier.
    assert_eq!(peer.request(3, "ping", json!({})).1["result"], json!({}));
    let stderr = String::from_utf8(peer.finish(0)).expect("UTF-8 diagnostic");
    assert_eq!(stderr.lines().count(), 4);
    assert!(stderr.lines().all(|line| !line.is_empty()));
}

#[test]
fn argv_shape_is_exact_while_workspace_is_opaque() {
    // HC-005: the argument is opaque, including an empty string.
    let mut peer = Peer::with_args("empty-output", &["mcp", "serve", "--workspace", ""]);
    peer.initialize();
    assert_normal(&peer.request(2, "tools/call", inspect("placeholder-path")).1["result"]);
    assert!(peer.finish(0).is_empty());
    for args in [
        vec!["mcp", "serve", "--workspace"],
        vec!["mcp", "--workspace", "FAKE-ONLY", "serve"],
        vec!["mcp", "serve", "--workspace", "FAKE-ONLY", "extra"],
    ] {
        let mut peer = Peer::with_args("normal", &args);
        let stderr = String::from_utf8(peer.finish(64)).expect("UTF-8 argv error");
        // The existing T023 unknown argv contract remains unchanged.
        assert!(stderr.contains("unknown arguments"));
        for arg in args {
            assert!(stderr.contains(arg));
        }
    }
}

#[test]
fn mcp_scenario_names_leave_all_five_cli_responses_normal() {
    // T029 criterion 10: representative MCP scenario, all five CLI forms.
    // Two processes per CLI form are necessary because CLI exits after replying.
    let queries: &[&[&str]] = &[
        &["capabilities", "--json"],
        &["catalog", "--json"],
        &["kb", "status", "--json"],
        &[
            "kb",
            "search",
            "placeholder-query",
            "--kind",
            "command",
            "--top-k",
            "5",
            "--json",
        ],
        &["kb", "get", "placeholder-id", "--json"],
    ];
    for (index, args) in queries.iter().enumerate() {
        let mut normal = Peer::with_args("normal", args);
        let expected = normal
            .lines
            .recv_timeout(Duration::from_secs(10))
            .expect("CLI stdout");
        assert!(normal.finish(0).is_empty());
        let mut injected = Peer::with_args("mcp-silent", args);
        let actual = injected
            .lines
            .recv_timeout(Duration::from_secs(10))
            .expect("CLI stdout");
        assert!(injected.finish(0).is_empty());
        if index == 0 {
            let mut expected: Value = serde_json::from_slice(&expected).expect("capabilities");
            expected["hbstudio_surrogate"]["scenario"] = json!("mcp-silent");
            assert_eq!(
                serde_json::from_slice::<Value>(&actual).expect("capabilities"),
                expected
            );
        } else {
            assert_eq!(actual, expected);
        }
    }
}
