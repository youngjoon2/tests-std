//! hbs-gate.exe: the native gate (ADR 0069). tools\gate.cmd builds it and runs it from cmd.exe,
//! so that the gate runs on a PC whose execution policy refuses PowerShell scripts; it takes the
//! arguments of tools\gate.ps1 and prints its lines (tools\README.md, "Commands", "Gate stages").
//!
//! The stages move here from tools\gate.ps1 one package at a time; until all have, a run ends with
//! `[gate] INCOMPLETE (not run here: <stages>)` and exit code 2, never with PASS. Errors in the
//! arguments and the scope file are failures of `inputs` with their reasons.

mod args;
mod gate;
mod scope;
mod stages;

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

/// The files and folders of this PC.
struct RealDisk;

impl gate::Disk for RealDisk {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }
}

fn main() -> ExitCode {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let outcome = match std::env::current_dir() {
        Ok(cwd) => gate::run(&arguments, &cwd, &RealDisk),
        Err(error) => gate::Outcome::fail(
            "inputs",
            &[],
            &format!("the current folder cannot be read: {error}"),
        ),
    };
    let mut out = std::io::stdout().lock();
    for line in &outcome.lines {
        if let Err(error) = writeln!(out, "{line}") {
            // The lines cannot reach their reader, so no verdict is given: the run fails.
            eprintln!("[gate] FAIL [inputs]: the gate's lines cannot be written: {error}");
            return ExitCode::from(gate::EXIT_FAIL);
        }
    }
    if let Err(error) = out.flush() {
        eprintln!("[gate] FAIL [inputs]: the gate's lines cannot be written: {error}");
        return ExitCode::from(gate::EXIT_FAIL);
    }
    ExitCode::from(outcome.code)
}
