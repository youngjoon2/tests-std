//! Hand-transcribed, unverified HC-215..224 fixtures and process-local state.
//! No client code, filesystem, clock, environment or job-id lookup is used.

use serde_json::{Value, json};

pub(crate) const SCENARIOS: &[&str] = &[
    "job-busy",
    "job-start-exit",
    "job-start-silent",
    "job-start-no-id",
    "job-start-duplicate-envelope",
    "job-start-duplicate-result",
    "job-start-rpc-error",
    "job-start-tool-error-text",
    "job-reconnect",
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
    "job-start-tool-error-envelope",
    "job-start-tool-error-success",
    "job-get-exit",
    "job-cancel-rpc-error",
    "job-summary-exit",
    "job-cancel-rejected",
    "job-get-error",
    "job-terminal-error",
    "job-queued",
    "job-summary-no-id",
];

// HC-216 (04 section 3 L40-L42), HC-217 (04 section 4 L49-L57).
const START: &str = "hilbench_start_run";
const GET: &str = "hilbench_get_job";
const CANCEL: &str = "hilbench_cancel_job";
const SUMMARY: &str = "hilbench_result_summary";
const START_KEYS: &[&str] = &["script", "mode", "bench_config", "elf_path", "report"];
const JOB_KEYS: &[&str] = &["job_id"];

pub(crate) fn is_tool(name: &str) -> bool {
    matches!(name, START | GET | CANCEL | SUMMARY)
}

pub(crate) fn tools(scenario: &str) -> Vec<Value> {
    // HC-216/217/220/222/223. String property types and required arrays are
    // choices of this double (T037 criterion 1), not verified hilbench schemas.
    if scenario == "job-no-tools" {
        return Vec::new();
    }
    [START, GET, CANCEL, SUMMARY]
        .into_iter()
        .filter(|name| *name != START || scenario != "job-no-start")
        .map(|name| {
            let (keys, mut required) = if name == START {
                (START_KEYS, json!(["script", "mode"]))
            } else {
                (JOB_KEYS, json!(["job_id"]))
            };
            let mut properties = serde_json::Map::new();
            for key in keys {
                properties.insert((*key).into(), json!({"type": "string"}));
            }
            if name == START && scenario == "job-extra-required" {
                properties.insert("placeholder-required".into(), json!({"type": "string"}));
                required = json!(["script", "mode", "placeholder-required"]);
            }
            if name == START && crate::debug::enabled(scenario) {
                properties.insert("debug".into(), json!({"type":"object"}));
            }
            if name == SUMMARY && scenario == "job-summary-no-id" {
                properties.clear();
            }
            json!({"name": name, "inputSchema": {
                "type": "object", "properties": properties, "required": required
            }})
        })
        .collect()
}

fn valid_arguments(name: &str, arguments: &Value) -> bool {
    // Deliberately strict double-only -32602 policy. Opaque strings are never
    // paths to open. HB-3 / T037 decision 3 permits only MCP mode "mock".
    let Some(arguments) = arguments.as_object() else {
        return false;
    };
    let keys = if name == START { START_KEYS } else { JOB_KEYS };
    arguments
        .iter()
        .all(|(key, value)| keys.contains(&key.as_str()) && value.is_string())
        && if name == START {
            arguments.contains_key("script")
                && arguments.get("mode").and_then(Value::as_str) == Some("mock")
        } else {
            arguments.contains_key("job_id")
        }
}

pub(crate) enum Reply {
    Result(String),
    Error(i32, &'static str),
    Silent,
    Exit(u8),
}

// HC-215 inherits HC-207/208/200: one text content, integer version 1,
// boolean ok and exclusive data/error. Raw wrapping preserves duplicate keys.
fn content(envelope: &str) -> String {
    format!(
        r#"{{"content":[{{"type":"text","text":{}}}],"isError":false}}"#,
        Value::String(envelope.into())
    )
}

pub(crate) fn success(data: Value) -> Reply {
    Reply::Result(content(
        &json!({"schema_version": 1, "ok": true, "data": data}).to_string(),
    ))
}

pub(crate) fn failure(code: &str) -> Reply {
    // HC-215/218/220/223 + HC-107: error.code/message are strings. Unknown
    // codes and this message are conspicuous fictional placeholders (FX-1/2).
    Reply::Result(content(
        &json!({"schema_version": 1, "ok": false, "error": {
            "code": code, "message": "placeholder-job-error-message"
        }})
        .to_string(),
    ))
}

#[derive(Default)]
pub(crate) struct Job {
    started: bool,
    step: u8,
    cancelling: bool,
    terminal: bool,
}

impl Job {
    pub(crate) fn call(&mut self, scenario: &str, name: &str, arguments: &Value) -> Reply {
        if !valid_arguments(name, arguments) {
            return Reply::Error(-32602, "Invalid job arguments");
        }
        match name {
            START => self.start(scenario),
            GET => {
                // Already checked; use a checked extraction for external input.
                let Some(id) = arguments.get("job_id").and_then(Value::as_str) else {
                    return Reply::Error(-32602, "Invalid job arguments");
                };
                self.get(scenario, id)
            }
            CANCEL => self.cancel(scenario),
            SUMMARY => self.summary(scenario),
            _ => Reply::Error(-32602, "Unknown tool"),
        }
    }

    fn start(&mut self, scenario: &str) -> Reply {
        // T037 criterion 3: at most one start per process, even after terminal.
        // This is the double's policy, not hilbench's scheduling behavior.
        if self.started || scenario == "job-busy" {
            return failure("busy"); // HC-103/218, document 04 section 5 L71.
        }
        match scenario {
            "job-unknown-error" => return failure("placeholder-error-code"),
            "job-access-denied" => return failure("access_denied"),
            // HC-219: isError with a valid refusal is still NotStarted.
            "job-start-tool-error-envelope" => return Reply::Result(
                r#"{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"placeholder-tool-refusal\",\"message\":\"placeholder-job-error-message\"}}"}],"isError":true}"#.into()),
            _ => {}
        }
        self.started = true;
        self.step = 0;
        self.cancelling = false;
        self.terminal = false;
        // HC-218 (04 section 5 L67), values deliberately invented.
        let data = json!({"job_id": "placeholder-job-id", "status": "queued"});
        // HC-219/196(7): model layer must retain outcome uncertainty for these
        // losses and malformed starts; neither duplicate may be normalized.
        match scenario {
            "job-start-exit" => Reply::Exit(17),
            "job-start-silent" => Reply::Silent,
            "job-start-rpc-error" => Reply::Error(-32000, "placeholder-job-start-error"),
            "job-start-no-id" => success(json!({"status": "queued"})),
            "job-start-duplicate-envelope" => Reply::Result(content(&format!(
                r#"{{"schema_version":1,"ok":false,"ok":true,"data":{data}}}"#
            ))),
            "job-start-duplicate-result" => {
                let envelope = json!({"schema_version": 1, "ok": true, "data": data});
                Reply::Result(format!(
                    r#"{{"content":[{{"type":"text","text":{}}}],"isError":true,"isError":false}}"#,
                    Value::String(envelope.to_string())
                ))
            }
            "job-start-tool-error-text" => Reply::Result(
                json!({"content": [{"type": "text", "text":
                    "placeholder-job-error-without-envelope"}], "isError": true})
                .to_string(),
            ),
            // HC-219: a tool failure carrying ok:true is NOT Started.
            "job-start-tool-error-success" => Reply::Result(json!({
                "content":[{"type":"text","text":json!({"schema_version":1,"ok":true,"data":data}).to_string()}],
                "isError":true
            }).to_string()),
            _ => success(data),
        }
    }

    fn get(&mut self, scenario: &str, id: &str) -> Reply {
        match scenario {
            "job-unknown-job" => return failure("unknown_job"),
            "job-not-found" => return failure("not_found"),
            "job-get-error" => return failure("placeholder-query-error"),
            "job-get-exit" => return Reply::Exit(17),
            _ => {}
        }
        // HC-220: echo the unparsed id, except the explicit mismatch fixture.
        // No map keyed by id: reconnection uses a fresh process-local sequence.
        let id = if scenario == "job-id-mismatch" {
            "placeholder-mismatched-job-id"
        } else {
            id
        };
        let status = if self.cancelling {
            if self.step == 0 {
                "cancelling"
            } else if scenario == "job-cancel-passed" {
                "passed"
            } else {
                "cancelled"
            }
        } else if scenario == "job-terminal-error" {
            "error"
        } else if scenario == "job-queued" {
            "queued"
        } else if scenario == "job-unknown-status" {
            "placeholder-status" // HC-220/FB-2: neither active nor terminal.
        } else if scenario == "job-reporting"
            || self.step < if scenario == "job-reconnect" { 1 } else { 2 }
        {
            "running"
        } else if scenario == "job-exit-code" {
            "failed"
        } else {
            "passed"
        };
        self.terminal = matches!(status, "passed" | "failed" | "cancelled" | "error");
        let mut data = json!({"job_id": id, "status": status}); // HC-220.
        if self.terminal {
            // HC-220: arbitrary integers, no bench CLI meaning (HC-111).
            data["exit_code"] = json!(if status == "failed" { 17 } else { 0 });
        } else if status == "running" {
            // HC-221 / 04 section 5 L79-L80. Record sequence is deliberately
            // different from the slot's current_sequence; fake coordinates.
            let reporting = self.step > 0 || scenario == "job-reporting";
            data["progress"] = json!(if reporting { 100 } else { 25 });
            data["phase"] = json!(if reporting {
                "reporting"
            } else {
                "placeholder-running"
            });
            data["sequence"] = json!(if reporting { 12 } else { 11 });
            data["current_tc"] = json!("007");
            if scenario != "job-no-location" {
                data["current_sequence"] = json!(3);
            }
        }
        crate::locator::progress(
            scenario,
            &mut data,
            if status == "running" {
                Some(11 + u64::from(self.step))
            } else {
                None
            },
        );
        // T037 decision 2: bounded cursor, final entry repeats forever.
        self.step = self.step.saturating_add(1).min(2);
        success(data)
    }

    fn cancel(&mut self, scenario: &str) -> Reply {
        // HC-222: one refusal or uncertain RPC result; no synthetic completion.
        match scenario {
            "job-cancel-rejected" => return failure("unknown_job"),
            "job-cancel-rpc-error" => return Reply::Error(-32000, "placeholder-job-cancel-error"),
            _ => {}
        }
        // HC-222/172: acceptance is not completion. Terminal or repeated cancel
        // does not rewind; this is explicitly the double's deterministic policy.
        if !self.terminal && !self.cancelling {
            self.cancelling = true;
            self.step = 0;
        }
        if scenario == "job-cancel-exit" {
            Reply::Exit(17) // Injected loss, not a job exit code (HC-222).
        } else {
            success(json!({})) // HC-222 data is opaque; empty is a double choice.
        }
    }

    fn summary(&self, scenario: &str) -> Reply {
        // HC-223: only after a terminal response has actually been observed.
        if !self.terminal {
            return failure("placeholder-job-not-terminal");
        }
        match scenario {
            "job-summary-not-found" => return failure("not_found"),
            "job-summary-empty" => return success(json!({})),
            "job-summary-exit" => return Reply::Exit(17),
            _ => {}
        }
        // HC-224 (05 section 5 L69/L75-L76): every key below is from that row;
        // all values and file labels are invented, not actual verdicts/artifacts.
        let mut data = json!({
            "run": {"passed": true},
            "test_cases": if scenario == "job-empty-tc" { json!([]) } else {
                json!(["placeholder-tc-first", "placeholder-tc-second"])
            },
            "command_results": {"placeholder-command-result": "placeholder-only"},
            "reporting_complete": scenario != "job-report-incomplete",
            "warnings": [],
            "files": {
                "placeholder-result": {"exists": true},
                "placeholder-timing": {"exists": scenario != "job-report-incomplete"}
            }
        });
        crate::locator::add_hash(scenario, &mut data);
        success(data)
    }
}
