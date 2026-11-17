//! Independent transcription of P1 / HC-231..235. Proposal-only fixtures.
//! No script reading, clock, subprocess, network, or client implementation.
use crate::job::{Job, Reply, failure, success};
use serde_json::{Value, json};

pub(crate) const SCENARIOS: &[&str] = &[
    "job-debug",
    "job-debug-stale",
    "job-debug-not-paused",
    "job-debug-not-enabled",
    "job-debug-silent",
    "job-debug-limit",
    "job-debug-event-gap",
    "job-debug-missing-tool",
    "job-debug-recovery",
];
pub(crate) fn enabled(scenario: &str) -> bool {
    SCENARIOS.contains(&scenario) || crate::locator::enabled(scenario)
}
const CONTINUE: &str = "hilbench_debug_continue";
const STEP: &str = "hilbench_debug_step";
const PAUSE: &str = "hilbench_debug_pause";
const BREAKPOINTS: &str = "hilbench_debug_set_breakpoints";
const EVENTS: &str = "hilbench_get_job_events";
// Fictional slots, ordered by document 03 section 1. Never read from script.
const SLOTS: [(u64, u64); 5] = [(1, 1), (1, 2), (2, 1), (2, 2), (3, 1)];

pub(crate) fn is_tool(name: &str) -> bool {
    matches!(name, CONTINUE | STEP | PAUSE | BREAKPOINTS | EVENTS)
}
pub(crate) fn tools(scenario: &str) -> Vec<Value> {
    if !enabled(scenario) {
        return Vec::new();
    }
    [CONTINUE, STEP, PAUSE, BREAKPOINTS, EVENTS].into_iter()
        .filter(|name| !(scenario == "job-debug-missing-tool" && *name == STEP))
        .map(|name| {
            let keys: &[&str] = match name {
                CONTINUE => &["job_id", "pause_seq"], STEP => &["job_id", "pause_seq", "unit"],
                PAUSE => &["job_id"], BREAKPOINTS => &["job_id", "breakpoints"],
                _ => &["job_id", "after_seq", "limit", "wait_ms"],
            };
            let required: Vec<_> = keys.iter().copied().filter(|k| !matches!(*k,"limit"|"wait_ms")).collect();
            let properties: serde_json::Map<_,_> = keys.iter().map(|key| {
                let kind = match *key {"job_id"|"unit" => "string", "breakpoints" => "array", _ => "integer"};
                ((*key).into(), json!({"type":kind}))
            }).collect();
            json!({"name":name,"inputSchema":{"type":"object","properties":properties,"required":required}})
        }).collect()
}

#[derive(Default)]
pub(crate) struct DebugJob {
    started: bool,
    debug: bool,
    at: usize,
    paused: bool,
    pause_seq: u64,
    reason: Option<&'static str>,
    pending: Option<&'static str>,
    step_tc: Option<u64>,
    breakpoints: Vec<(u64, u64)>,
    events: Vec<Value>,
    terminal: Option<&'static str>,
    controls: u64,
    legacy: Job,
}
fn points(value: &Value) -> Option<Vec<(u64, u64)>> {
    value
        .as_array()?
        .iter()
        .map(|point| {
            let p = point.as_object()?;
            if p.keys().any(|k| !matches!(k.as_str(), "tc" | "sequence")) {
                return None;
            }
            Some((p.get("tc")?.as_u64()?, p.get("sequence")?.as_u64()?))
        })
        .collect()
}
impl DebugJob {
    pub(crate) fn new(scenario: &str) -> Self {
        let mut job = Self::default();
        if scenario == "job-debug-recovery" {
            // Independent fixed checkpoint for reconnect tests, NOT persistence
            // or a claim that another process inherited the previous worker.
            job.started = true;
            job.debug = true;
            job.stop("entry");
            job.event("resumed", json!({"pause_seq":1,"paused_ms":4200}));
            job.paused = false;
            job.pending = Some("slot");
            job.step_tc = Some(1);
            job.controls = 1;
            job.advance();
        }
        job
    }
    fn event(&mut self, kind: &str, mut fields: Value) {
        let seq = self.events.len() + 1;
        fields["seq"] = json!(seq);
        fields["t_ms"] = json!(seq * 10); // Fixed fixture values; no clock.
        fields["kind"] = json!(kind);
        self.events.push(fields);
    }
    fn stop(&mut self, reason: &'static str) {
        self.paused = true;
        self.reason = Some(reason);
        self.pending = None;
        self.pause_seq += 1;
        let (tc, sequence) = SLOTS[self.at];
        self.event("paused", json!({"pause_seq":self.pause_seq,"reason":reason,"next_slot":{"tc":tc,"sequence":sequence}}));
    }
    fn advance(&mut self) {
        if self.paused || self.terminal.is_some() {
            return;
        }
        let (tc, sequence) = SLOTS[self.at];
        self.event("slot_started", json!({"tc":tc,"sequence":sequence}));
        self.event("command_started",json!({"tc":tc,"sequence":sequence,"command":"FakeDebugCommand","source_line":{"placeholder-row":"opaque"}}));
        self.event("command_finished",json!({"tc":tc,"sequence":sequence,"command":"FakeDebugCommand","source_line":{"placeholder-row":"opaque"}}));
        self.event("slot_finished", json!({"tc":tc,"sequence":sequence}));
        self.at += 1;
        if self.at == SLOTS.len() {
            self.terminal = Some("passed");
            self.pending = None;
            return;
        }
        if self.pending == Some("slot") {
            self.stop(if self.step_tc.is_some() {
                "step"
            } else {
                "pause_request"
            });
        } else if self.pending == Some("tc") && self.step_tc != Some(SLOTS[self.at].0) {
            self.stop("step");
        } else if self.breakpoints.contains(&SLOTS[self.at]) {
            self.stop("breakpoint");
        }
    }
    fn data(&self, id: &str, scenario: &str) -> Value {
        // HC-234. Terminal timeout reason below is intentionally opaque,
        // double-only and not a proposed timeout-status/reason convention.
        let mut debug = json!({"schema":1,"pause_seq":self.pause_seq,
            "max_pause_ms":600000,"last_event_seq":self.events.len(),
            "breakpoints":self.breakpoints.iter().map(|&(tc,sequence)|json!({"tc":tc,"sequence":sequence,"verified":SLOTS.contains(&(tc,sequence))})).collect::<Vec<_>>()});
        if self.terminal.is_none() {
            debug["state"] = json!(if self.paused { "paused" } else { "running" });
            debug["pending_stop"] = json!(self.pending.unwrap_or("none"));
            if self.paused {
                let (tc, sequence) = SLOTS[self.at];
                debug["next_slot"] = json!({"tc":tc,"sequence":sequence});
                debug["paused_ms"] = json!(4200);
                if let Some(reason) = self.reason {
                    debug["reason"] = json!(reason);
                }
            }
        } else if scenario == "job-debug-limit" {
            debug["paused_ms"] = json!(600001);
        }
        let mut data =
            json!({"job_id":id,"status":self.terminal.unwrap_or("running"),"debug":debug});
        if scenario == "job-debug-limit" && self.terminal.is_some() {
            data["placeholder-terminal-reason"] = json!("placeholder-pause-limit");
        }
        // Independent receipt count makes any retry observable in contract tests.
        data["placeholder-control-count"] = json!(self.controls);
        data
    }
    pub(crate) fn call(&mut self, scenario: &str, name: &str, args: &Value) -> Reply {
        if name == "hilbench_start_run" {
            if self.started {
                return failure("busy");
            }
            let Some(input) = args.as_object() else {
                return Reply::Error(-32602, "Invalid debug start");
            };
            if !input.contains_key("debug") {
                let reply = self.legacy.call(scenario, name, args);
                self.started = true;
                return reply;
            }
            if input.keys().any(|k| {
                !matches!(
                    k.as_str(),
                    "script" | "mode" | "bench_config" | "elf_path" | "report" | "debug"
                )
            }) || input.get("script").is_none_or(|v| !v.is_string())
                || input.get("mode").and_then(Value::as_str) != Some("mock")
                || ["bench_config", "elf_path", "report"]
                    .iter()
                    .any(|k| input.get(*k).is_some_and(|v| !v.is_string()))
            {
                return Reply::Error(-32602, "Invalid debug start");
            }
            let Some(debug) = input["debug"].as_object() else {
                return Reply::Error(-32602, "Invalid debug options");
            };
            let Some(pause) = debug.get("pause_on_entry").and_then(Value::as_bool) else {
                return Reply::Error(-32602, "Invalid entry pause");
            };
            let Some(points) = debug.get("breakpoints").and_then(points) else {
                return Reply::Error(-32602, "Invalid breakpoints");
            };
            if debug
                .keys()
                .any(|k| !matches!(k.as_str(), "pause_on_entry" | "breakpoints"))
            {
                return Reply::Error(-32602, "Invalid debug options");
            }
            self.started = true;
            self.debug = true;
            self.breakpoints = points;
            if pause {
                self.stop("entry");
            } else if self.breakpoints.contains(&SLOTS[0]) {
                self.stop("breakpoint");
            }
            return success(self.data("placeholder-job-id", scenario));
        }
        let Some(id) = args.get("job_id").and_then(Value::as_str) else {
            return Reply::Error(-32602, "Invalid debug job id");
        };
        if !self.debug {
            return if is_tool(name) {
                failure("debug_not_enabled")
            } else {
                self.legacy.call(scenario, name, args)
            };
        }
        if name == "hilbench_get_job" {
            if scenario == "job-debug-limit" {
                self.terminal = Some("error");
            } else {
                self.advance();
            }
            let mut data = self.data(id, scenario);
            let position = if self.terminal.is_none() {
                Some([21, 22, 31, 32, 41][self.at])
            } else {
                None
            };
            crate::locator::progress(scenario, &mut data, position);
            return success(data);
        }
        if name == "hilbench_cancel_job" {
            self.terminal = Some("cancelled");
            return success(json!({}));
        }
        if name == EVENTS {
            return self.page(args, scenario);
        }
        if !is_tool(name) {
            return failure("placeholder-debug-tool-unavailable");
        }
        self.controls += 1;
        if scenario == "job-debug-stale" {
            return failure("stale_pause");
        }
        if scenario == "job-debug-not-paused" {
            return failure("not_paused");
        }
        if scenario == "job-debug-not-enabled" {
            return failure("debug_not_enabled");
        }
        if self.terminal.is_some() {
            return failure("not_paused");
        }
        match name {
            CONTINUE | STEP => {
                let Some(seq) = args.get("pause_seq").and_then(Value::as_u64) else {
                    return Reply::Error(-32602, "Invalid pause sequence");
                };
                if seq != self.pause_seq {
                    return failure("stale_pause");
                }
                if !self.paused {
                    return failure("not_paused");
                }
                let pending = if name == STEP {
                    match args.get("unit").and_then(Value::as_str) {
                        Some("slot") => Some("slot"),
                        Some("tc") => Some("tc"),
                        _ => return failure("invalid_request"),
                    }
                } else {
                    None
                };
                self.event(
                    "resumed",
                    json!({"pause_seq":self.pause_seq,"paused_ms":4200}),
                );
                self.paused = false;
                self.reason = None;
                self.pending = pending;
                self.step_tc = pending.map(|_| SLOTS[self.at].0);
                if scenario == "job-debug-silent" {
                    return Reply::Silent;
                }
            }
            PAUSE => {
                self.pending = Some("slot");
                self.step_tc = None;
            }
            BREAKPOINTS => {
                let Some(points) = args.get("breakpoints").and_then(points) else {
                    return Reply::Error(-32602, "Invalid breakpoints");
                };
                self.breakpoints = points;
            }
            _ => return Reply::Error(-32602, "Unknown debug tool"),
        }
        success(self.data(id, scenario))
    }
    fn page(&self, args: &Value, scenario: &str) -> Reply {
        let Some(after) = args.get("after_seq").and_then(Value::as_u64) else {
            return Reply::Error(-32602, "Invalid event sequence");
        };
        let limit = match args.get("limit") {
            Some(v) => match v.as_u64() {
                Some(v) if v > 0 => v,
                _ => return Reply::Error(-32602, "Invalid event limit"),
            },
            None => u64::MAX,
        };
        if args.get("wait_ms").is_some_and(|v| v.as_u64().is_none()) {
            return Reply::Error(-32602, "Invalid event wait");
        }
        // Fixed record snapshot. wait_ms is validated but never sleeps.
        let selected: Vec<_> = self
            .events
            .iter()
            .filter(|v| v["seq"].as_u64().is_some_and(|seq| seq > after))
            .enumerate()
            .take_while(|(i, _)| (*i as u64) < limit)
            .map(|(_, v)| v.clone())
            .collect();
        let last = selected
            .last()
            .and_then(|e| e["seq"].as_u64())
            .unwrap_or(after);
        let mut selected = selected;
        if scenario == "job-debug-event-gap"
            && let Some(first) = selected.first_mut()
        {
            first["seq"] = json!(after + 2);
        }
        if crate::locator::enabled(scenario) {
            for event in &mut selected {
                if event.get("command").is_some() {
                    event["source_line"] = if scenario == "locator-partial" {
                        json!({"placeholder-row":null})
                    } else {
                        let Some(line) = crate::locator::event_line(event) else {
                            return Reply::Error(-32603, "Invalid placeholder event slot");
                        };
                        crate::locator::line(scenario, line)
                    };
                }
            }
        }
        let mut data =
            json!({"events":selected,"last_seq":last,"more":last < self.events.len() as u64});
        crate::locator::add_hash(scenario, &mut data);
        success(data)
    }
}
