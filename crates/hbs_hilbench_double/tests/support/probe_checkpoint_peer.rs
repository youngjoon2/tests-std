//! Standalone, std-only test peer, compiled by tests/probe.rs into its owned
//! target directory. It relays the independent double's bytes unchanged.
//! Each snapshot precedes the response/exit needed to unblock the real probe.
use std::{
    fs,
    io::{self, BufRead, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
};

fn snapshot(root: &Path, stage: &str) -> io::Result<()> {
    fs::copy(root.join("report.json"), root.join(format!("{stage}.json")))?;
    Ok(())
}

fn main() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let root = executable.parent().ok_or(io::ErrorKind::NotFound)?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut command = Command::new(root.join("hbs_hilbench_double-normal.exe"));
    command.args(&args).creation_flags(0x0800_0000);
    let stage = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["capabilities", "--json"] => Some("Capabilities"),
        ["catalog", "--json"] => Some("Catalog"),
        ["kb", "status", "--json"] => Some("KbStatus"),
        ["kb", "get", _, "--json"] => Some("KbGet"),
        [
            "kb",
            "search",
            _,
            "--kind",
            "command",
            "--top-k",
            "1",
            "--json",
        ] => Some("KbSearch"),
        ["mcp", "serve", "--workspace", _] => None,
        _ => return Err(io::Error::other("unexpected probe argv")),
    };
    if let Some(stage) = stage {
        // The query has not produced any stdout or exited. The probe cannot
        // advance until this process and its inherited output pipes finish.
        snapshot(root, stage)?;
        let status = command.status()?;
        return if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("double query failed"))
        };
    }

    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut to_double = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let mut from_double = io::BufReader::new(child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
    let mut from_probe = io::stdin().lock();
    let mut to_probe = io::stdout().lock();
    for (method, stage) in [
        ("initialize", Some("McpInitialize")),
        ("notifications/initialized", None),
        ("tools/list", Some("McpListTools")),
    ] {
        let mut request = String::new();
        from_probe.read_line(&mut request)?;
        // Only recognize the client's method spelling, never parse or rebuild
        // responses. The actual double validates each forwarded JSON request.
        if !request.contains(&format!(r#""method":"{method}""#)) {
            return Err(io::Error::other("unexpected MCP request order"));
        }
        if let Some(stage) = stage {
            snapshot(root, stage)?;
        }
        to_double.write_all(request.as_bytes())?;
        to_double.flush()?;
        if stage.is_some() {
            let mut response = String::new();
            if from_double.read_line(&mut response)? == 0 {
                return Err(io::Error::other("missing double response"));
            }
            to_probe.write_all(response.as_bytes())?;
            to_probe.flush()?;
        }
    }
    let mut unexpected = String::new();
    if from_probe.read_line(&mut unexpected)? != 0 {
        return Err(io::Error::other("expected EOF after tool listing"));
    }
    drop(to_double);
    if !child.wait()?.success() {
        return Err(io::Error::other("double MCP failed"));
    }
    // stdin EOF has arrived, but this process and stdout are still alive.
    // The probe is awaiting cooperative close and cannot do its final save.
    snapshot(root, "McpClose")
}
