//! Minimal stdio peer for the double, not a general MCP implementation.
//! HC-005/163/192/193; lifecycle, ping and JSON-RPC details are linked in README.

use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use serde_json::{Value, json};

use crate::job::{self, Job, Reply};
use crate::mcp_responses::{self as fixtures, INSPECT, PATH};

// Double-only resource bound, not a hilbench fact or a user setting. Oversized
// lines are drained through their delimiter without retaining their contents.
const MAX_LINE: usize = 1024 * 1024;

#[derive(PartialEq, Eq)]
enum Phase {
    New,
    Initialized,
    Ready,
    Rejected,
}

enum PingTarget {
    Inspection(Value),
    Ready,
}

struct Session<'a> {
    scenario: &'a str,
    phase: Phase,
    pending_ping: Option<(Value, PingTarget)>,
    ping_sequence: u64,
    job: Job,
    debug_job: crate::debug::DebugJob,
}

// MCP 2025-11-25 framing: UTF-8, one JSON message per LF-terminated line.
fn send(output: &mut impl Write, message: &str) -> io::Result<()> {
    writeln!(output, "{message}")?;
    output.flush()
}

fn result(output: &mut impl Write, id: &Value, body: &str) -> io::Result<()> {
    // Body is a hand-transcribed fixture, including intentional raw duplicates.
    send(
        output,
        &format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{body}}}"#),
    )
}

fn error(output: &mut impl Write, id: &Value, code: i32, message: &str) -> io::Result<()> {
    // JSON-RPC 2.0 sections 5/5.1: matching id (null if undetectable), integer
    // code and string message. Standard codes from MCP schema.ts L162-L168.
    send(
        output,
        &json!({"jsonrpc":"2.0", "id":id,
        "error":{"code":code, "message":message}})
        .to_string(),
    )
}

fn diagnostic(stderr: &mut impl Write, message: &str) -> io::Result<()> {
    writeln!(stderr, "hbs_hilbench_double MCP: {message}")
}

fn valid_id(value: &Value) -> bool {
    value.is_string() || value.is_i64() || value.is_u64()
}

fn valid_initialize(params: &Value) -> bool {
    // MCP InitializeRequestParams and Implementation required fields.
    params.get("protocolVersion").is_some_and(Value::is_string)
        && params.get("capabilities").is_some_and(Value::is_object)
        && params.get("clientInfo").is_some_and(|info| {
            info.get("name").is_some_and(Value::is_string)
                && info.get("version").is_some_and(Value::is_string)
        })
}

// serde_json validates the entire document first. This scan only retains object
// keys, since Value alone would erase duplicates before request validation.
// FB-9: compare decoded keys, including escaped spellings, without choosing a
// winning value. This is an input error of the double, not a hilbench behavior.
fn unique_keys(bytes: &[u8]) -> bool {
    let mut objects: Vec<BTreeSet<String>> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'{' => objects.push(BTreeSet::new()),
            b'}' => {
                objects.pop();
            }
            b'"' => {
                let start = at;
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    if bytes[at] == b'\\' {
                        at += 1;
                    }
                    at += 1;
                }
                let end = at + 1;
                let mut next = end;
                while bytes.get(next).is_some_and(u8::is_ascii_whitespace) {
                    next += 1;
                }
                if bytes.get(next) == Some(&b':') {
                    let Some(raw) = bytes.get(start..end) else {
                        return false;
                    };
                    let Ok(key) = serde_json::from_slice::<String>(raw) else {
                        return false;
                    };
                    if objects.last_mut().is_none_or(|keys| !keys.insert(key)) {
                        return false;
                    }
                }
            }
            _ => {}
        }
        at += 1;
    }
    true
}

impl Session<'_> {
    fn response(
        &mut self,
        message: &Value,
        output: &mut impl Write,
        stderr: &mut impl Write,
    ) -> io::Result<()> {
        // HC-193, MCP ping: only the matching empty result releases the call.
        // Responses never elicit error responses; unexpected ones are diagnosed.
        let matches = self.pending_ping.as_ref().is_some_and(|(ping, _)| {
            message.get("jsonrpc").and_then(Value::as_str) == Some("2.0")
                && message.get("id") == Some(ping)
                && message
                    .get("result")
                    .and_then(Value::as_object)
                    .is_some_and(|v| v.is_empty())
                && message.get("error").is_none()
        });
        if matches {
            if let Some((_, target)) = self.pending_ping.take() {
                match target {
                    PingTarget::Inspection(call) => {
                        result(output, &call, &fixtures::call(self.scenario))?;
                    }
                    PingTarget::Ready => send(
                        output,
                        r#"{"jsonrpc":"2.0","method":"notifications/placeholder-ready-confirmed"}"#,
                    )?,
                }
            }
        } else {
            diagnostic(stderr, "unexpected or invalid ping response")?;
        }
        Ok(())
    }

    fn notification(
        &mut self,
        message: &Value,
        method: &str,
        stderr: &mut impl Write,
    ) -> io::Result<()> {
        // MCP notification: no response. An invalid ordering is visible on stderr.
        if method == "notifications/initialized"
            && self.phase == Phase::Initialized
            && message.get("params").is_none_or(Value::is_object)
        {
            self.phase = Phase::Ready;
            Ok(())
        } else {
            diagnostic(
                stderr,
                "unsupported notification or invalid initialized notification",
            )
        }
    }

    fn request(
        &mut self,
        id: &Value,
        method: &str,
        params: &Value,
        output: &mut impl Write,
    ) -> io::Result<Option<u8>> {
        match method {
            "initialize" => {
                if self.phase != Phase::New {
                    error(output, id, -32600, "Initialize already attempted")?;
                } else if !valid_initialize(params) {
                    self.phase = Phase::Rejected;
                    error(output, id, -32602, "Invalid initialize parameters")?;
                } else if self.scenario == "mcp-init-error" {
                    self.phase = Phase::Rejected;
                    error(output, id, -32602, "placeholder-initialize-rejected")?;
                } else {
                    self.phase = Phase::Initialized;
                    result(output, id, &fixtures::initialize())?;
                }
            }
            "ping" => result(output, id, "{}")?,
            "tools/list" | "tools/call" if self.phase != Phase::Ready => {
                // T029 decision 4: this stricter readiness check is the double's
                // own contract, not an assertion about actual hilbench errors.
                error(output, id, -32002, "Server is not initialized")?;
            }
            "tools/list" => {
                result(output, id, &fixtures::list(self.scenario))?;
                if matches!(
                    self.scenario,
                    "mcp-no-tools"
                        | "mcp-no-path"
                        | "mcp-extra-required"
                        | "mcp-duplicate-properties"
                ) {
                    // Double-only ordering barrier (README). The caller can
                    // finish preparation before polling the following ping.
                    send(
                        output,
                        r#"{"jsonrpc":"2.0","method":"notifications/placeholder-ready-boundary"}"#,
                    )?;
                    send(
                        output,
                        r#"{"jsonrpc":"2.0","id":"placeholder-ready-ping","method":"ping"}"#,
                    )?;
                    self.pending_ping = Some((
                        Value::String("placeholder-ready-ping".into()),
                        PingTarget::Ready,
                    ));
                }
            }
            "tools/call" => return self.call(id, params, output),
            _ => error(output, id, -32601, "Method not found")?,
        }
        Ok(None)
    }

    fn call(
        &mut self,
        id: &Value,
        params: &Value,
        output: &mut impl Write,
    ) -> io::Result<Option<u8>> {
        if crate::debug::enabled(self.scenario)
            && let Some(name) = params.get("name").and_then(Value::as_str)
            && (job::is_tool(name) || crate::debug::is_tool(name))
        {
            let advertised = job::tools(self.scenario)
                .into_iter()
                .chain(crate::debug::tools(self.scenario))
                .any(|tool| tool["name"] == name);
            if !advertised {
                error(output, id, -32602, "Unknown tool")?;
                return Ok(None);
            }
            match self.debug_job.call(
                self.scenario,
                name,
                params.get("arguments").unwrap_or(&Value::Null),
            ) {
                Reply::Result(body) => result(output, id, &body)?,
                Reply::Error(code, message) => error(output, id, code, message)?,
                Reply::Silent => {}
                Reply::Exit(code) => return Ok(Some(code)),
            }
            return Ok(None);
        }
        if let Some(name) = params.get("name").and_then(Value::as_str)
            && job::is_tool(name)
        {
            // README unknown-tool contract: only advertised job tools exist.
            if !fixtures::advertises_job(self.scenario, name) {
                error(output, id, -32602, "Unknown tool")?;
                return Ok(None);
            }
            match self.job.call(
                self.scenario,
                name,
                params.get("arguments").unwrap_or(&Value::Null),
            ) {
                Reply::Result(body) => result(output, id, &body)?,
                Reply::Error(code, message) => error(output, id, code, message)?,
                Reply::Silent => {}
                Reply::Exit(code) => return Ok(Some(code)),
            }
            return Ok(None);
        }
        if params.get("name").and_then(Value::as_str) != Some(INSPECT) {
            error(output, id, -32602, "Unknown tool")?;
        } else if !params
            .get("arguments")
            .and_then(|arguments| arguments.get(PATH))
            .is_some_and(Value::is_string)
        {
            // HC-085/210, T029 decision 5: only the type is checked, never path
            // contents/existence/workspace containment. No files are inspected.
            error(output, id, -32602, "Expected string path argument")?;
        } else {
            match self.scenario {
                "mcp-silent" => {}                 // Discard call, retaining no growing queue.
                "mcp-exit" => return Ok(Some(17)), // Double-only injected exit.
                "mcp-rpc-error" => error(output, id, -32000, "placeholder-call-error")?,
                "mcp-ping" => {
                    if self.pending_ping.is_some() {
                        error(output, id, -32002, "A ping is already pending")?;
                    } else if let Some(next) = self.ping_sequence.checked_add(1) {
                        self.ping_sequence = next;
                        let ping = Value::String(format!("placeholder-ping-{next}"));
                        send(
                            output,
                            &json!({"jsonrpc":"2.0", "id":ping, "method":"ping"}).to_string(),
                        )?;
                        self.pending_ping = Some((ping, PingTarget::Inspection(id.clone())));
                    } else {
                        error(output, id, -32000, "Ping identifiers exhausted")?;
                    }
                }
                _ => result(output, id, &fixtures::call(self.scenario))?,
            }
        }
        Ok(None)
    }

    fn line(
        &mut self,
        bytes: &[u8],
        output: &mut impl Write,
        stderr: &mut impl Write,
    ) -> io::Result<Option<u8>> {
        let message: Value = match serde_json::from_slice(bytes) {
            Ok(message) => message,
            Err(_) => {
                error(output, &Value::Null, -32700, "Parse error")?;
                return Ok(None);
            }
        };
        if !unique_keys(bytes) {
            let notification = message.get("id").is_none()
                && message
                    .get("method")
                    .and_then(Value::as_str)
                    .is_some_and(|method| {
                        !matches!(method, "initialize" | "ping" | "tools/list" | "tools/call")
                    });
            if notification {
                diagnostic(stderr, "duplicate keys in notification")?;
            } else if message.is_object()
                && message.get("method").is_none()
                && (message.get("result").is_some() || message.get("error").is_some())
            {
                diagnostic(stderr, "duplicate keys in response")?;
            } else {
                error(output, &Value::Null, -32600, "Duplicate object keys")?;
            }
            return Ok(None);
        }
        if message.is_object()
            && message.get("method").is_none()
            && (message.get("result").is_some() || message.get("error").is_some())
        {
            self.response(&message, output, stderr)?;
            return Ok(None);
        }
        let id = message.get("id").filter(|id| valid_id(id));
        if !message.is_object()
            || message.get("jsonrpc").and_then(Value::as_str) != Some("2.0")
            || !message.get("method").is_some_and(Value::is_string)
            || message.get("result").is_some()
            || message.get("error").is_some()
        {
            error(
                output,
                id.unwrap_or(&Value::Null),
                -32600,
                "Invalid Request",
            )?;
            return Ok(None);
        }
        let Some(method) = message.get("method").and_then(Value::as_str) else {
            return Ok(None); // Checked above; no unchecked external-input access.
        };
        if message.get("id").is_none()
            && !matches!(method, "initialize" | "ping" | "tools/list" | "tools/call")
        {
            self.notification(&message, method, stderr)?;
            return Ok(None);
        }
        // Request-only MCP methods require an id. T029 criterion 6 explicitly
        // diagnoses missing ids as malformed requests, not executable calls.
        let Some(id) = id else {
            error(output, &Value::Null, -32600, "Invalid Request")?;
            return Ok(None);
        };
        if message
            .get("params")
            .is_some_and(|params| !params.is_object())
        {
            if method == "initialize" && self.phase == Phase::New {
                self.phase = Phase::Rejected;
            }
            error(output, id, -32602, "Expected object parameters")?;
            return Ok(None);
        }
        self.request(
            id,
            method,
            message.get("params").unwrap_or(&Value::Null),
            output,
        )
    }
}

// Returns None at EOF, Some(true) for an overlong line. Allocation is bounded
// by MAX_LINE even if an input never sends LF. Nothing survives the next line.
fn read_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Option<bool>> {
    line.clear();
    let mut oversized = false;
    let mut any = false;
    loop {
        let available = input.fill_buf()?;
        if available.is_empty() {
            return Ok(if any { Some(oversized) } else { None });
        }
        any = true;
        let newline = available.iter().position(|byte| *byte == b'\n');
        let count = newline.map_or(available.len(), |position| position + 1);
        if !oversized {
            let content_count = if newline.is_some() { count - 1 } else { count };
            if content_count > MAX_LINE - line.len() {
                oversized = true;
                line.clear();
            } else {
                line.extend_from_slice(&available[..content_count]);
            }
        }
        input.consume(count);
        if newline.is_some() {
            return Ok(Some(oversized));
        }
    }
}

pub(crate) fn serve(
    scenario: &str,
    mut input: impl BufRead,
    mut output: impl Write,
    mut stderr: impl Write,
) -> io::Result<u8> {
    let mut session = Session {
        scenario,
        phase: Phase::New,
        pending_ping: None,
        ping_sequence: 0,
        job: Job::default(),
        debug_job: crate::debug::DebugJob::new(scenario),
    };
    let mut line = Vec::new();
    while let Some(oversized) = read_line(&mut input, &mut line)? {
        if oversized {
            error(
                &mut output,
                &Value::Null,
                -32600,
                "Input line exceeds double limit",
            )?;
        } else if let Some(code) = session.line(&line, &mut output, &mut stderr)? {
            return Ok(code);
        }
    }
    // EOF is the only normal shutdown, including a pending ping/silent call.
    Ok(0)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;

    #[test]
    fn job_transcripts_repeat_bytes_and_ignore_opaque_start_values() {
        // T037 criteria 2/9: independent sessions must repeat wire bytes, even
        // if opaque script/optional values change. No extra OS processes.
        // HC-215..224 supply shapes, not real execution timing or path rules.
        for scenario in std::iter::once(&"normal").chain(job::SCENARIOS) {
            let mut observed = Vec::new();
            for arguments in [
                json!({"script": "", "mode": "mock"}),
                json!({"script": "placeholder 한글 \" script", "mode": "mock",
                    "bench_config": "", "elf_path": "placeholder-image", "report": "placeholder-report"}),
            ] {
                let mut messages = vec![
                    json!({"jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                        "protocolVersion":"2025-11-25", "capabilities":{},
                        "clientInfo":{"name":"placeholder-client","version":"placeholder-version"}
                    }}),
                    json!({"jsonrpc":"2.0", "method":"notifications/initialized"}),
                    json!({"jsonrpc":"2.0", "id":2, "method":"tools/list"}),
                    json!({"jsonrpc":"2.0", "id":3, "method":"tools/call", "params":{
                        "name":"hilbench_start_run", "arguments":arguments
                    }}),
                ];
                for (id, name) in [
                    (4, "hilbench_get_job"),
                    (5, "hilbench_cancel_job"),
                    (6, "hilbench_get_job"),
                    (7, "hilbench_get_job"),
                    (8, "hilbench_result_summary"),
                ] {
                    messages.push(
                        json!({"jsonrpc":"2.0", "id":id, "method":"tools/call", "params":{
                            "name":name, "arguments":{"job_id":"placeholder-transcript-job"}
                        }}),
                    );
                }
                let input = messages
                    .iter()
                    .map(|message| format!("{message}\n"))
                    .collect::<String>();
                let (mut output, mut stderr) = (Vec::new(), Vec::new());
                let code =
                    serve(scenario, input.as_bytes(), &mut output, &mut stderr).expect("serve");
                assert!(stderr.is_empty(), "{scenario}");
                observed.push((code, output));
            }
            assert_eq!(observed[0], observed[1], "{scenario}");
        }
    }

    #[test]
    fn rejected_initialization_cannot_be_retried() {
        // T029 criterion 4: the second initialize is an error even if the first
        // had invalid parameters. In-memory streams avoid an extra process.
        for invalid in ["{}", "[]"] {
            let input = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{invalid}}}\n\
                 {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{{}},\"clientInfo\":{{\"name\":\"placeholder\",\"version\":\"placeholder\"}}}}}}\n"
            );
            let mut output = Vec::new();
            let mut stderr = Vec::new();
            assert_eq!(
                serve("normal", input.as_bytes(), &mut output, &mut stderr).expect("serve"),
                0
            );
            let output = String::from_utf8(output).expect("UTF-8");
            let replies: Vec<Value> = output
                .lines()
                .map(|line| serde_json::from_str(line).expect("JSON"))
                .collect();
            assert_eq!(replies.len(), 2);
            assert_eq!(replies[0]["error"]["code"], -32602);
            assert_eq!(replies[1]["error"]["code"], -32600);
            assert!(stderr.is_empty());
        }
    }

    #[test]
    fn duplicate_scan_compares_keys_within_each_object_after_json_validation() {
        // FB-9: escaped spellings collide; separate objects and value strings do
        // not collide. serde_json remains responsible for all JSON syntax.
        for (source, unique) in [
            (r#"{"id":1,"\u0069d":2}"#, false),
            (r#"{"params":{"path":"a","path":"b"}}"#, false),
            (r#"{"list":[{"id":1},{"id":2}],"text":"\"id\":{\\}"}"#, true),
            (r#"{"outer":{"id":1},"id":2}"#, true),
        ] {
            let _: Value = serde_json::from_str(source).expect("valid JSON input");
            assert_eq!(unique_keys(source.as_bytes()), unique, "{source}");
        }
    }
}
