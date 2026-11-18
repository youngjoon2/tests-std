//! Development-only executable specification of unverified hilbench assumptions.

mod debug;
mod job;
mod locator;
mod mcp;
mod mcp_responses;
mod responses;

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use responses::{Query, SCENARIOS, response};

const BASENAME: &str = "hbs_hilbench_double";

fn scenario(executable: &OsStr) -> Result<&'static str, String> {
    let stem = Path::new(executable)
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(|| format!("unknown executable name: {executable:?}"))?;
    // T023 decision 2: Windows names are compared without ASCII case.
    let lower = stem.to_ascii_lowercase();
    if lower == BASENAME {
        return Ok("normal");
    }
    if let Some(suffix) = lower.strip_prefix("hbs_hilbench_double-")
        && let Some(known) = SCENARIOS
            .iter()
            .chain(mcp_responses::SCENARIOS)
            .chain(job::SCENARIOS)
            .chain(debug::SCENARIOS)
            .chain(locator::SCENARIOS)
            .find(|known| **known == suffix)
    {
        return Ok(known);
    }
    Err(format!("unknown executable name: {executable:?}"))
}

fn query(args: &[OsString]) -> Result<Query, String> {
    // HC-004; document 04 section 1 L10-L14. Values remain opaque argv items,
    // including empty strings and values that happen to look like options.
    match args {
        [command, json] if command == "capabilities" && json == "--json" => Ok(Query::Capabilities),
        [command, json] if command == "catalog" && json == "--json" => Ok(Query::Catalog),
        [kb, command, json] if kb == "kb" && command == "status" && json == "--json" => {
            Ok(Query::Status)
        }
        [kb, command, _, kind, _, top_k, _, json]
            if kb == "kb"
                && command == "search"
                && kind == "--kind"
                && top_k == "--top-k"
                && json == "--json" =>
        {
            Ok(Query::Search)
        }
        [kb, command, _, json] if kb == "kb" && command == "get" && json == "--json" => {
            Ok(Query::Get)
        }
        _ => Err(format!("unknown arguments: {args:?}")),
    }
}

fn run() -> Result<u8, String> {
    // Read only the current executable's path, never argv[0], cwd, a sidecar,
    // environment variables or a clock. No filesystem contents are read.
    let executable = std::env::current_exe()
        .map_err(|error| format!("cannot read own executable name: {error}"))?;
    let selected = scenario(executable.as_os_str())?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    // HC-005 (document 04 section 1 L15). The workspace is an opaque argv item;
    // it neither selects a scenario nor causes filesystem access (T029 decision 5).
    if matches!(args.as_slice(), [mcp, serve, workspace, _]
        if mcp == "mcp" && serve == "serve" && workspace == "--workspace")
    {
        return mcp::serve(
            selected,
            io::stdin().lock(),
            io::stdout().lock(),
            io::stderr().lock(),
        )
        .map_err(|error| format!("MCP I/O failed: {error}"));
    }
    let requested = query(&args)?;
    let (bytes, code) = response(selected, requested);
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(&bytes)
        .and_then(|()| stdout.flush())
        .map_err(|error| format!("cannot write response: {error}"))?;
    Ok(code)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            // This stderr format and exit 64 belong to the double, not hilbench.
            let result = writeln!(io::stderr().lock(), "hbs_hilbench_double: {error}");
            match result {
                Ok(()) => ExitCode::from(64),
                Err(_) => ExitCode::from(74),
            }
        }
    }
}
