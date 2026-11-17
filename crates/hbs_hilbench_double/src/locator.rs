//! Hand-written P4 / HC-236..240 fixtures. No client types or real script reads.
use serde_json::{Value, json};

pub(crate) const SCENARIOS: &[&str] = &[
    "inspect-locator",
    "job-locator",
    "job-debug-locator",
    "locator-all",
    "locator-not-object",
    "locator-missing",
    "locator-duplicate",
    "locator-type",
    "locator-schema",
    "locator-partial",
    "locator-line-zero",
    "locator-line-negative",
    "locator-line-string",
    "locator-hash-uppercase",
    "locator-hash-short",
];
pub(crate) fn enabled(scenario: &str) -> bool {
    SCENARIOS.contains(&scenario)
}

// An obvious placeholder, NOT the hash of any actual bytes.
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(crate) fn capability(scenario: &str) -> &'static str {
    match scenario {
        "locator-not-object" => "false",
        "locator-missing" => r#"{"schema":1}"#,
        "locator-duplicate" => r#"{"schema":1,"schema":1,"attached":[]}"#,
        "locator-type" => r#"{"schema":1,"attached":false}"#,
        "locator-schema" => r#"{"schema":2,"attached":[]}"#,
        "inspect-locator" => r#"{"schema":1,"attached":["inspect","results"]}"#,
        "job-locator" => r#"{"schema":1,"attached":["progress","results"]}"#,
        "job-debug-locator" => r#"{"schema":1,"attached":["events","results"]}"#,
        "locator-partial" => r#"{"schema":1,"attached":["inspect","placeholder-future"]}"#,
        _ => r#"{"schema":1,"attached":["inspect","progress","events","results"]}"#,
    }
}
pub(crate) fn line(scenario: &str, normal: u64) -> Value {
    match scenario {
        "locator-line-zero" => json!(0),
        "locator-line-negative" => json!(-1),
        "locator-line-string" => json!("5"),
        _ => json!(normal),
    }
}
pub(crate) fn hash(scenario: &str) -> Value {
    match scenario {
        "locator-hash-uppercase" => {
            json!("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")
        }
        "locator-hash-short" => {
            json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        }
        _ => json!(HASH),
    }
}
pub(crate) fn add_hash(scenario: &str, data: &mut Value) {
    if enabled(scenario) {
        data["script_sha256"] = if scenario == "locator-partial" {
            json!({"placeholder-hash":null})
        } else {
            hash(scenario)
        };
    }
}
pub(crate) fn progress(scenario: &str, data: &mut Value, position: Option<u64>) {
    add_hash(scenario, data);
    if enabled(scenario) {
        if scenario == "locator-partial" {
            data["source_line"] = json!({"placeholder-row":null});
        } else if let Some(position) = position {
            data["source_line"] = line(scenario, position);
        }
    }
}
pub(crate) fn event_line(event: &Value) -> Option<u64> {
    // Fixed fake slots in debug.rs. This is a fixture table, not a script lookup.
    match (event["tc"].as_u64(), event["sequence"].as_u64()) {
        (Some(1), Some(1)) => Some(21),
        (Some(1), Some(2)) => Some(22),
        (Some(2), Some(1)) => Some(31),
        (Some(2), Some(2)) => Some(32),
        (Some(3), Some(1)) => Some(41),
        _ => None,
    }
}
