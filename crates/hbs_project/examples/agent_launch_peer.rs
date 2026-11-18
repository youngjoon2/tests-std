//! Development-only ACP fixture for tests/agent_launch.rs. Cargo test builds
//! examples; tests copy this native exe under their own target reservation.
//! No vendor agent, login, subprocess, network or product configuration here.
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, Write},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A test supplies a same-stem JSON plan beside its private exe copy. No
    // alternate path or environment plan override: missing plan is an error.
    let executable = std::env::current_exe()?;
    let plan: Value = serde_json::from_slice(&fs::read(executable.with_extension("json"))?)?;
    let mut environment = serde_json::Map::new();
    if let Some(names) = plan["observe_env"].as_array() {
        for name in names {
            let name = name.as_str().ok_or("fixture environment key")?;
            // Only the two fake values supplied by this test are observed.
            if !matches!(name, "CODEX_PATH" | "CODEX_HOME") {
                return Err("unsupported fixture environment key".into());
            }
            let value = std::env::var_os(name).ok_or("missing fake environment")?;
            environment.insert(
                name.into(),
                json!(value.to_str().ok_or("non-UTF8 fixture env")?),
            );
        }
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    // OsString serde representation is platform-specific; record UTF-8 paths
    // explicitly so the test compares the exact argv including Korean/spaces.
    let args: Vec<_> = args
        .iter()
        .map(|a| a.to_str().ok_or("non-UTF8 fixture arg"))
        .collect::<Result<_, _>>()?;
    fs::write(
        plan["startup"].as_str().ok_or("fixture startup path")?,
        serde_json::to_vec(&json!({"args":args,"environment":environment}))?,
    )?;
    let mut journal = fs::File::create(plan["journal"].as_str().ok_or("fixture journal path")?)?;
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        writeln!(journal, "{line}")?;
        journal.flush()?;
        let request: Value = serde_json::from_str(&line)?;
        let (field, body) = match request["method"].as_str() {
            Some("initialize") => (
                "result",
                json!({"protocolVersion":1,"agentCapabilities":{}}),
            ),
            Some("session/new") if plan.get("new_error").is_some() => {
                ("error", plan["new_error"].clone())
            }
            Some("session/new") => ("result", json!({"sessionId":"FAKE-session"})),
            Some("session/prompt") if plan.get("turn_error").is_some() => {
                ("error", plan["turn_error"].clone())
            }
            Some("session/prompt") => ("result", json!({"stopReason":"end_turn"})),
            _ => return Err("unexpected fixture method".into()),
        };
        let mut response = json!({"jsonrpc":"2.0","id":request["id"]});
        response[field] = body;
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(())
}
