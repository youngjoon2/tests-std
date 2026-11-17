// 대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).
// T037: direct stdio assertions from HC-215..224, without client code or types.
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
const START: &str = "hilbench_start_run";
const GET: &str = "hilbench_get_job";
const CANCEL: &str = "hilbench_cancel_job";
const SUMMARY: &str = "hilbench_result_summary";
const JOB: &str = "placeholder-job-id";

struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Vec<u8>>,
    reader: Option<JoinHandle<()>>,
    errors: Option<JoinHandle<Vec<u8>>>,
    directory: PathBuf,
    next_id: u64,
}

impl Peer {
    fn new(scenario: &str) -> Self {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("crates directory")
            .parent()
            .expect("workspace directory");
        let directory = workspace.join("target").join(format!(
            "JOB 대역 시험 {} {}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).expect("create own target directory");
        let mut executable = directory.join(format!("hbs_hilbench_double-{scenario}"));
        if !std::env::consts::EXE_EXTENSION.is_empty() {
            executable.set_extension(std::env::consts::EXE_EXTENSION);
        }
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &executable)
            .expect("copy only this workspace's surrogate");
        let mut command = Command::new(executable);
        // HC-005, document 04 section 1 L15: exact argv, opaque fake workspace.
        command
            .args(["mcp", "serve", "--workspace", "FAKE-ONLY 작업 폴더"])
            .current_dir(&directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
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
                let mut bytes = Vec::new();
                if stdout.read_until(b'\n', &mut bytes).expect("read stdout") == 0 {
                    break;
                }
                if sender.send(bytes).is_err() {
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
            next_id: 1,
        }
    }

    fn send(&mut self, value: Value) {
        let mut bytes = serde_json::to_vec(&value).expect("serialize request");
        bytes.push(b'\n');
        let input = self.input.as_mut().expect("open stdin");
        input.write_all(&bytes).expect("write request");
        input.flush().expect("flush request");
    }

    fn send_request(&mut self, method: &str, params: Value) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        id
    }

    fn response(&self, id: u64) -> (String, Value) {
        let bytes = self
            .lines
            .recv_timeout(Duration::from_secs(10))
            .expect("bounded MCP response, without sleep or polling");
        // HC-192 / document 04 section 1 L20: one UTF-8 JSON message and LF.
        assert_eq!(bytes.last(), Some(&b'\n'));
        assert!(!bytes.contains(&b'\r'));
        let raw = String::from_utf8(bytes).expect("UTF-8 MCP message");
        let value: Value = serde_json::from_str(&raw).expect("one JSON message");
        assert_eq!(value["jsonrpc"], "2.0");
        assert_eq!(value["id"], id);
        assert!(value.get("method").is_none());
        assert_ne!(value.get("result").is_some(), value.get("error").is_some());
        (raw, value)
    }

    fn request(&mut self, method: &str, params: Value) -> (String, Value) {
        let id = self.send_request(method, params);
        self.response(id)
    }

    fn call(&mut self, name: &str, arguments: Value) -> (String, Value) {
        self.request("tools/call", json!({"name":name,"arguments":arguments}))
    }

    fn initialize(&mut self) {
        let (_, response) = self.request(
            "initialize",
            json!({
                "protocolVersion":"2025-11-25","capabilities":{},
                "clientInfo":{"name":"placeholder-test-client","version":"placeholder-version"}
            }),
        );
        assert_eq!(response["result"]["protocolVersion"], "2025-11-25");
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    }

    fn finish(&mut self, code: i32) {
        self.input.take();
        let end = self.lines.recv_timeout(Duration::from_secs(10));
        assert!(
            matches!(end, Err(mpsc::RecvTimeoutError::Disconnected)),
            "no unanswered or extra output after EOF: {end:?}"
        );
        assert_eq!(
            self.child.wait().expect("reap surrogate").code(),
            Some(code)
        );
        self.reader
            .take()
            .expect("stdout reader")
            .join()
            .expect("join stdout");
        assert!(
            self.errors
                .take()
                .expect("stderr reader")
                .join()
                .expect("join stderr")
                .is_empty()
        );
        // The server may not create state, result, or workspace files.
        assert_eq!(
            fs::read_dir(&self.directory)
                .expect("own directory")
                .count(),
            1
        );
    }
    fn finish_after_exit(&mut self, code: i32) {
        // An injected exit must happen while stdin is still open. Closing it
        // first would let a mutant that waits for EOF satisfy the same check.
        assert!(self.input.is_some());
        let end = self.lines.recv_timeout(Duration::from_secs(10));
        assert!(
            matches!(end, Err(mpsc::RecvTimeoutError::Disconnected)),
            "exit without response or caller EOF: {end:?}"
        );
        self.finish(code);
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.input.take();
        // Every failed bounded receive still reaps only this test's child PID.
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

fn start_args() -> Value {
    json!({"script":"placeholder-script","mode":"mock"})
}

fn job_args(job: &str) -> Value {
    json!({"job_id":job})
}

fn envelope(response: &Value) -> Value {
    // HC-215 -> HC-207/208: exactly one text block and schema 1 envelope.
    assert!(matches!(
        response["result"].get("isError"),
        None | Some(Value::Bool(false))
    ));
    let content = response["result"]["content"]
        .as_array()
        .expect("content array");
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "text");
    let value: Value = serde_json::from_str(content[0]["text"].as_str().expect("text"))
        .expect("one envelope JSON document");
    assert_eq!(value["schema_version"].as_u64(), Some(1));
    assert!(value["ok"].is_boolean());
    value
}

fn data(response: &Value) -> Value {
    let envelope = envelope(response);
    assert_eq!(envelope["ok"], true);
    assert!(envelope.get("error").is_none());
    envelope["data"].clone()
}

fn error_code(response: &Value) -> String {
    let envelope = envelope(response);
    assert_eq!(envelope["ok"], false);
    assert!(envelope.get("data").is_none());
    assert!(
        envelope["error"]["message"]
            .as_str()
            .expect("error message")
            .starts_with("placeholder")
    );
    envelope["error"]["code"]
        .as_str()
        .expect("error code")
        .to_owned()
}

fn assert_rpc_error(response: &Value, code: i64) {
    assert_eq!(response["error"]["code"].as_i64(), Some(code));
    assert!(response["error"]["message"].is_string());
    assert!(response.get("result").is_none());
}

// Test-only direct-member slices preserve duplicates erased by serde_json::Value.
fn raw_parts(source: &str, delimiter: u8) -> Vec<&str> {
    let mut result = Vec::new();
    let (mut depth, mut quoted, mut escaped, mut start) = (0, false, false, 0);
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
                    result.push(source[start..at].trim());
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    if !source[start..].trim().is_empty() {
        result.push(source[start..].trim());
    }
    result
}

fn raw_members<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    let source = source.trim();
    assert!(
        serde_json::from_str::<Value>(source)
            .expect("valid object")
            .is_object()
    );
    raw_parts(&source[1..source.len() - 1], b',')
        .into_iter()
        .filter_map(|part| {
            let pair = raw_parts(part, b':');
            assert_eq!(pair.len(), 2);
            let name: String = serde_json::from_str(pair[0]).expect("member name");
            (name == key).then_some(pair[1])
        })
        .collect()
}

fn raw_member<'a>(source: &'a str, key: &str) -> &'a str {
    let members = raw_members(source, key);
    assert_eq!(members.len(), 1, "one {key} member");
    members[0]
}

fn assert_tools(response: &Value, scenario: &str) {
    // HC-216 and T037 decision 1; schema types/required are the double's choices.
    let tools = response["result"]["tools"].as_array().expect("tools array");
    let mut expected = vec!["hilbench_inspect_script", START, GET, CANCEL, SUMMARY];
    if scenario == "job-no-tools" {
        expected.truncate(1);
    } else if scenario == "job-no-start" {
        expected.retain(|name| *name != START);
    }
    let actual: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("name"))
        .collect();
    assert_eq!(actual, expected);
    assert!(response["result"].get("nextCursor").is_none());
    for tool in tools {
        let name = tool["name"].as_str().expect("tool name");
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object");
        let keys: &[&str] = match name {
            "hilbench_inspect_script" => &["path"],
            START if scenario == "job-extra-required" => &[
                "script",
                "mode",
                "bench_config",
                "elf_path",
                "report",
                "placeholder-required",
            ],
            START => &["script", "mode", "bench_config", "elf_path", "report"],
            _ => &["job_id"],
        };
        let properties = schema["properties"].as_object().expect("properties");
        assert_eq!(properties.len(), keys.len());
        for key in keys {
            assert_eq!(properties[*key], json!({"type":"string"}));
        }
        let required = schema["required"].as_array().expect("required");
        if name == START {
            if scenario == "job-extra-required" {
                assert_eq!(required.len(), 3);
                assert_eq!(required[0], "script");
                assert_eq!(required[1], "mode");
                assert!(
                    required[2]
                        .as_str()
                        .expect("unknown required key")
                        .starts_with("placeholder")
                );
            } else {
                assert_eq!(required, &vec![json!("script"), json!("mode")]);
            }
        } else {
            assert_eq!(required, &vec![json!(keys[0])]);
        }
    }
}

fn assert_started(response: &Value) {
    // HC-218 / document 04 section 5 L67. All values are fake fixture values.
    assert_eq!(data(response), json!({"job_id":JOB,"status":"queued"}));
}

fn assert_running(value: &Value, job: &str, reporting: bool, location: bool) {
    // HC-220/221, document 04 section 5 L79~80: 100/reporting stays active;
    // sequence is a record counter and must not replace current_sequence.
    assert_eq!(
        value["job_id"].as_str().expect("opaque job id").as_bytes(),
        job.as_bytes()
    );
    assert_eq!(value["status"], "running");
    assert_eq!(value["progress"], if reporting { 100 } else { 25 });
    assert_eq!(
        value["phase"],
        if reporting {
            "reporting"
        } else {
            "placeholder-running"
        }
    );
    assert_eq!(value["sequence"], if reporting { 12 } else { 11 });
    assert_eq!(value["current_tc"], "007");
    if location {
        assert_eq!(value["current_sequence"], 3);
    } else {
        assert!(value.get("current_sequence").is_none());
    }
    assert!(value.get("exit_code").is_none());
}

fn assert_terminal(value: &Value, job: &str, status: &str, code: i64) {
    // HC-220: preserve the code as an integer, without applying bench meanings.
    assert_eq!(
        value,
        &json!({"job_id":job,"status":status,"exit_code":code})
    );
}

fn assert_summary(value: &Value, scenario: &str) {
    // HC-223/224, document 05 section 5 L69/L75~76. Fake opaque contents,
    // TC count and command aggregation deliberately have different shapes.
    let tcs = if scenario == "job-empty-tc" {
        json!([])
    } else {
        json!(["placeholder-tc-first", "placeholder-tc-second"])
    };
    let complete = scenario != "job-report-incomplete";
    assert_eq!(
        value,
        &json!({
            "run":{"passed":true}, "test_cases":tcs,
            "command_results":{"placeholder-command-result":"placeholder-only"},
            "reporting_complete":complete, "warnings":[],
            "files":{"placeholder-result":{"exists":true},"placeholder-timing":{"exists":complete}}
        })
    );
}

fn assert_normal_inspect(response: &Value) {
    // HC-211 / T029: job scenarios must leave inspection unchanged.
    assert_eq!(
        data(response),
        json!({
            "errors":["placeholder-string-error",{
                "message":"placeholder-location-error","line":7,"tc":"007",
                "sequence":3,"command":"placeholder-command"}],
            "command_samples":{"placeholder-sample":"placeholder-only"},"truncated":false
        })
    );
}

fn assert_same_result_bytes(first: &(String, Value), second: &(String, Value)) {
    // Compare actual transmitted bytes, allowing only the caller's request id.
    let old = format!("\"id\":{}", first.1["id"]);
    let new = format!("\"id\":{}", second.1["id"]);
    assert_eq!(second.0, first.0.replacen(&old, &new, 1));
}

fn invalid_arguments_keep_connection(peer: &mut Peer) {
    // T037 criteria 10/11: strict errors belong to the double, not hilbench.
    for name in [START, GET, CANCEL, SUMMARY] {
        let good = if name == START {
            start_args()
        } else {
            job_args(JOB)
        };
        let keys: &[&str] = if name == START {
            &["script", "mode", "bench_config", "elf_path", "report"]
        } else {
            &["job_id"]
        };
        let mut invalid = vec![Value::Null, json!([]), json!({})];
        let mut unknown = good.clone();
        unknown["placeholder-unknown"] = json!("placeholder-value");
        invalid.push(unknown);
        for key in keys {
            let mut wrong = good.clone();
            wrong[*key] = json!(17);
            invalid.push(wrong);
        }
        if name == START {
            invalid.extend([
                json!({"script":"placeholder-script"}),
                json!({"mode":"mock"}),
                json!({"script":"placeholder-script","mode":"hardware"}),
                json!({"script":"placeholder-script","mode":""}),
            ]);
        }
        for arguments in invalid {
            let response = peer.call(name, arguments).1;
            assert_rpc_error(&response, -32602);
            assert_eq!(response["error"]["message"], "Invalid job arguments");
            // An ordered ping proves the error did not close the connection.
            assert_eq!(peer.request("ping", json!({})).1["result"], json!({}));
        }
    }
}

#[test]
fn normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary() {
    let mut peer = Peer::new("normal");
    for name in [START, GET, CANCEL, SUMMARY] {
        let args = if name == START {
            start_args()
        } else {
            job_args(JOB)
        };
        // T029 ordering contract applies to every new execution tool.
        assert_rpc_error(&peer.call(name, args).1, -32002);
    }
    peer.initialize();
    assert_tools(&peer.request("tools/list", json!({})).1, "normal");
    invalid_arguments_keep_connection(&mut peer);
    assert_started(&peer.call(START, start_args()).1);
    assert_eq!(error_code(&peer.call(START, start_args()).1), "busy");
    assert_eq!(
        error_code(&peer.call(SUMMARY, job_args(JOB)).1),
        "placeholder-job-not-terminal"
    );

    // HC-220 and criterion 4: all input UTF-8 bytes survive the opaque echo,
    // including Hangul, spaces, quotes, and the empty string.
    for (index, job) in ["placeholder 한글 \"따옴표\"", " 공백 ", ""]
        .iter()
        .enumerate()
    {
        let response = peer.call(GET, job_args(job));
        let value = data(&response.1);
        if index < 2 {
            assert_running(&value, job, index == 1, true);
        } else {
            assert_terminal(&value, job, "passed", 0);
        }
        let text = response.1["result"]["content"][0]["text"]
            .as_str()
            .expect("envelope text");
        assert_eq!(
            raw_member(raw_member(text, "data"), "job_id"),
            serde_json::to_string(job).expect("encoded opaque id")
        );
    }
    let first = peer.call(GET, job_args(""));
    let second = peer.call(GET, job_args(""));
    assert_same_result_bytes(&first, &second);
    assert_terminal(&data(&second.1), "", "passed", 0);
    let first = peer.call(SUMMARY, job_args("placeholder-summary-a"));
    let second = peer.call(SUMMARY, job_args(""));
    assert_same_result_bytes(&first, &second);
    assert_summary(&data(&first.1), "normal");
    // One start per process, including after the job is terminal.
    assert_eq!(error_code(&peer.call(START, start_args()).1), "busy");
    assert_eq!(
        data(&peer.call(CANCEL, job_args("placeholder-other-id")).1),
        json!({})
    );
    assert_terminal(&data(&peer.call(GET, job_args(JOB)).1), JOB, "passed", 0);
    peer.finish(0);
}

#[test]
fn normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated() {
    // A second normal process is necessary to cover cancellation before
    // terminal independently of the successful terminal/summary branch.
    let mut peer = Peer::new("normal");
    peer.initialize();
    assert_started(
        &peer
            .call(
                START,
                json!({
                    "script":"", "mode":"mock", "bench_config":"placeholder-config",
                    "elf_path":"placeholder-image", "report":"placeholder-report"
                }),
            )
            .1,
    );
    assert_running(&data(&peer.call(GET, job_args(JOB)).1), JOB, false, true);
    let first = peer.call(CANCEL, job_args("placeholder cancel 한글 \"값\""));
    assert_eq!(data(&first.1), json!({}));
    // HC-222, HC-172, document 04 section 5 L77: accepted is not completed.
    assert_eq!(
        data(&peer.call(GET, job_args(JOB)).1),
        json!({"job_id":JOB,"status":"cancelling"})
    );
    assert_eq!(
        error_code(&peer.call(SUMMARY, job_args(JOB)).1),
        "placeholder-job-not-terminal"
    );
    let repeated = peer.call(CANCEL, job_args(""));
    assert_same_result_bytes(&first, &repeated);
    assert_terminal(&data(&peer.call(GET, job_args(JOB)).1), JOB, "cancelled", 0);
    assert_summary(&data(&peer.call(SUMMARY, job_args(JOB)).1), "normal");
    assert_eq!(data(&peer.call(CANCEL, job_args(JOB)).1), json!({}));
    assert_terminal(&data(&peer.call(GET, job_args(JOB)).1), JOB, "cancelled", 0);
    peer.finish(0);
}

// Each injection has one process; reconnect below needs a distinct second
// process. These names are the executable-name contract, never request inputs.
const SCENARIOS: &[&str] = &[
    "job-busy",
    "job-start-exit",
    "job-start-silent",
    "job-start-no-id",
    "job-start-duplicate-envelope",
    "job-start-duplicate-result",
    "job-start-rpc-error",
    "job-start-tool-error-text",
    "job-reporting",
    "job-no-location",
    "job-cancel-passed",
    "job-cancel-exit",
    "job-empty-tc",
    "job-report-incomplete",
    "job-summary-not-found",
    "job-summary-empty",
    "job-unknown-status",
    "job-unknown-error",
    "job-unknown-job",
    "job-not-found",
    "job-access-denied",
    "job-id-mismatch",
    "job-exit-code",
    "job-no-tools",
    "job-no-start",
    "job-extra-required",
];

fn assert_start_scenario(scenario: &str, response: &(String, Value)) {
    match scenario {
        // HC-103/107/218, document 04 section 5 L71 and section 6 L89.
        "job-busy" => assert_eq!(error_code(&response.1), "busy"),
        "job-access-denied" => assert_eq!(error_code(&response.1), "access_denied"),
        "job-unknown-error" => assert!(error_code(&response.1).starts_with("placeholder")),
        "job-start-no-id" => {
            // HC-219: an ok:true envelope without job_id leaves start unknown.
            let value = data(&response.1);
            assert!(value.is_object());
            assert_eq!(value["status"], "queued");
            assert!(value.get("job_id").is_none());
        }
        "job-start-duplicate-envelope" => {
            // HC-196(7)/215/219: both ok keys are DIRECT members of the
            // SAME envelope, not nested values or different content elements.
            let text = response.1["result"]["content"][0]["text"]
                .as_str()
                .expect("text");
            assert_eq!(raw_members(text, "ok"), ["false", "true"]);
            assert_eq!(data(&response.1), json!({"job_id":JOB,"status":"queued"}));
        }
        "job-start-duplicate-result" => {
            // HC-215 -> HC-207 / interfaces 4.10: duplicate result keys must
            // survive transport as direct members in one result object.
            assert_eq!(
                raw_members(raw_member(&response.0, "result"), "isError"),
                ["true", "false"]
            );
            assert_started(&response.1);
        }
        "job-start-rpc-error" => {
            assert_rpc_error(&response.1, -32000);
            assert_eq!(
                response.1["error"]["message"],
                "placeholder-job-start-error"
            );
        }
        "job-start-tool-error-text" => {
            // HC-219: isError without an envelope is a different failure form.
            let result = &response.1["result"];
            assert_eq!(result["isError"], true);
            let content = result["content"].as_array().expect("content");
            assert_eq!(content.len(), 1);
            assert_eq!(content[0]["type"], "text");
            let text = content[0]["text"].as_str().expect("plain error text");
            assert!(text.starts_with("placeholder"));
            assert!(serde_json::from_str::<Value>(text).is_err());
        }
        _ => assert_started(&response.1),
    }
}

fn complete_scenario(peer: &mut Peer, scenario: &str) {
    let echoed = if scenario == "job-id-mismatch" {
        "placeholder-mismatched-job-id"
    } else {
        JOB
    };
    let location = scenario != "job-no-location";
    assert_running(
        &data(&peer.call(GET, job_args(JOB)).1),
        echoed,
        false,
        location,
    );
    assert_running(
        &data(&peer.call(GET, job_args(JOB)).1),
        echoed,
        true,
        location,
    );
    let (status, code) = if scenario == "job-exit-code" {
        ("failed", 17)
    } else {
        ("passed", 0)
    };
    let terminal = peer.call(GET, job_args(JOB));
    assert_terminal(&data(&terminal.1), echoed, status, code);
    let repeated = peer.call(GET, job_args(JOB));
    assert_same_result_bytes(&terminal, &repeated);
}

#[test]
fn each_job_injection_has_one_process_and_keeps_other_messages_normal() {
    for scenario in SCENARIOS {
        let mut peer = Peer::new(scenario);
        peer.initialize();
        assert_tools(&peer.request("tools/list", json!({})).1, scenario);
        assert_normal_inspect(
            &peer
                .call(
                    "hilbench_inspect_script",
                    json!({"path":"placeholder-inspect"}),
                )
                .1,
        );
        if matches!(*scenario, "job-start-exit" | "job-start-silent") {
            // HC-099/219: the test sends start once and receives no answer.
            peer.send_request("tools/call", json!({"name":START,"arguments":start_args()}));
            if *scenario == "job-start-exit" {
                peer.finish_after_exit(17);
            } else {
                // An ordered ping establishes silence without a timing guess.
                assert_eq!(peer.request("ping", json!({})).1["result"], json!({}));
                peer.finish(0);
            }
            continue;
        }
        let started = peer.call(START, start_args());
        assert_start_scenario(scenario, &started);
        if *scenario == "job-cancel-exit" {
            // HC-222: no cancellation response and no retry.
            peer.send_request(
                "tools/call",
                json!({"name":CANCEL,"arguments":job_args(JOB)}),
            );
            peer.finish_after_exit(17);
            continue;
        }
        match *scenario {
            "job-reporting" => {
                // HC-100/221, document 04 section 5 L79: repeated 100 is active.
                let first = peer.call(GET, job_args(JOB));
                assert_running(&data(&first.1), JOB, true, true);
                for _ in 0..3 {
                    let next = peer.call(GET, job_args(JOB));
                    assert_same_result_bytes(&first, &next);
                    assert_running(&data(&next.1), JOB, true, true);
                }
                assert_eq!(
                    error_code(&peer.call(SUMMARY, job_args(JOB)).1),
                    "placeholder-job-not-terminal"
                );
                peer.finish(0);
                continue;
            }
            "job-unknown-status" => {
                // HC-220/FB-2: a deliberately unknown state is never terminal.
                let first = peer.call(GET, job_args(JOB));
                assert_eq!(
                    data(&first.1),
                    json!({"job_id":JOB,"status":"placeholder-status"})
                );
                let second = peer.call(GET, job_args(JOB));
                assert_same_result_bytes(&first, &second);
                assert_eq!(
                    error_code(&peer.call(SUMMARY, job_args(JOB)).1),
                    "placeholder-job-not-terminal"
                );
                peer.finish(0);
                continue;
            }
            "job-unknown-job" | "job-not-found" => {
                // HC-107/220: missing job is an envelope failure, not a state.
                let first = peer.call(GET, job_args(JOB));
                let code = if *scenario == "job-unknown-job" {
                    "unknown_job"
                } else {
                    "not_found"
                };
                assert_eq!(error_code(&first.1), code);
                let second = peer.call(GET, job_args(""));
                assert_same_result_bytes(&first, &second);
                peer.finish(0);
                continue;
            }
            "job-cancel-passed" => {
                // HC-098/172/222: accepted cancellation need not end cancelled.
                assert_eq!(data(&peer.call(CANCEL, job_args(JOB)).1), json!({}));
                assert_eq!(
                    data(&peer.call(GET, job_args(JOB)).1),
                    json!({"job_id":JOB,"status":"cancelling"})
                );
                assert_terminal(&data(&peer.call(GET, job_args(JOB)).1), JOB, "passed", 0);
                assert_terminal(&data(&peer.call(GET, job_args(JOB)).1), JOB, "passed", 0);
            }
            _ => complete_scenario(&mut peer, scenario),
        }
        let summary = peer.call(SUMMARY, job_args(JOB));
        match *scenario {
            // HC-107/223/224: absent summary and missing keys are distinct.
            "job-summary-not-found" => assert_eq!(error_code(&summary.1), "not_found"),
            "job-summary-empty" => assert_eq!(data(&summary.1), json!({})),
            _ => assert_summary(&data(&summary.1), scenario),
        }
        let repeated = peer.call(SUMMARY, job_args("placeholder-different-job"));
        assert_same_result_bytes(&summary, &repeated);
        peer.finish(0);
    }
}

#[test]
fn reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files() {
    // HC-097/168, document 04 section 5 L76, T037/M6 decision 5. A's
    // terminal progress is deliberately NOT transferred to process B.
    let mut first = Peer::new("job-reconnect");
    first.initialize();
    let started = first.call(
        START,
        json!({"script":"placeholder-first-script","mode":"mock"}),
    );
    assert_started(&started.1);
    let job = data(&started.1)["job_id"]
        .as_str()
        .expect("job id")
        .to_owned();
    assert_running(&data(&first.call(GET, job_args(&job)).1), &job, false, true);
    assert_terminal(&data(&first.call(GET, job_args(&job)).1), &job, "passed", 0);
    first.finish(0);
    drop(first);

    let mut second = Peer::new("job-reconnect");
    second.initialize();
    // No start in B: any opaque prior job is queried using a fresh sequence.
    assert_running(
        &data(&second.call(GET, job_args(&job)).1),
        &job,
        false,
        true,
    );
    assert_terminal(
        &data(&second.call(GET, job_args(&job)).1),
        &job,
        "passed",
        0,
    );
    let terminal = second.call(GET, job_args("placeholder 새 job \"값\""));
    assert_terminal(&data(&terminal.1), "placeholder 새 job \"값\"", "passed", 0);
    assert_summary(&data(&second.call(SUMMARY, job_args(&job)).1), "normal");
    second.finish(0);
}

#[test]
fn duplicate_oracle_counts_only_direct_members_in_the_same_object() {
    // Guard the raw oracle against the T029 review failure: two keys in
    // different objects must not accidentally satisfy a duplicate assertion.
    assert_eq!(
        raw_members(r#"{"ok":true,"data":{"ok":false}}"#, "ok"),
        ["true"]
    );
    assert_eq!(
        raw_members(
            r#"{"isError":true,"content":[{"isError":false}]}"#,
            "isError"
        ),
        ["true"]
    );
    assert_eq!(
        raw_members(r#"{"ok":false,"\u006fk":true}"#, "ok"),
        ["false", "true"]
    );
    assert_eq!(
        raw_members(r#"{"text":"{,:}\"","data":{"text":"nested"}}"#, "text"),
        [r#""{,:}\"""#]
    );
}
