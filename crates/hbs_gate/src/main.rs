//! hbs-gate.exe: the native gate (ADR 0069). tools\gate.cmd builds it and runs it from cmd.exe,
//! so that the gate runs on a PC whose execution policy refuses PowerShell scripts; it takes the
//! arguments of tools\gate.ps1 and prints its lines (tools\README.md, "Commands", "Gate stages").
//! tools\gate.ps1 builds and runs it too, for the stages that have moved here (`-Handoff`).
//!
//! The stages move here from tools\gate.ps1 one package at a time; until all have, a run ends with
//! `[gate] INCOMPLETE (not run here: <stages>)` and exit code 2, never with PASS.

mod args;
mod format;
mod gate;
mod handoff;
mod host;
mod inputs;
mod paths;
mod scope;
#[cfg(test)]
mod scripted;
mod stages;
mod toolchain;

use std::cell::RefCell;
use std::io::Write;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use host::{Entry, Host, Output, Program, Ran, RunError};

/// The attribute bits of a folder and of a file-system link (a reparse point).
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// The files, the environment and the programs of this PC; the lines go to standard output.
struct ThisPc {
    /// The first error writing a line: the run then gives no verdict.
    lost: RefCell<Option<std::io::Error>>,
}

impl Host for ThisPc {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn entry(&self, path: &Path) -> Entry {
        match std::fs::symlink_metadata(path) {
            Err(_) => Entry::Missing,
            Ok(metadata) => {
                let attributes = metadata.file_attributes();
                if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                    Entry::Folder
                } else {
                    Entry::File {
                        link: attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0,
                    }
                }
            }
        }
    }

    fn is_set(&self, variable: &str) -> bool {
        std::env::var_os(variable).is_some_and(|value| !value.is_empty())
    }

    fn run(&self, program: &Program) -> Result<Ran, RunError> {
        // The program's output follows every line printed before it.
        if let Err(error) = std::io::stdout().flush() {
            self.keep(error);
        }
        let mut command = Command::new(program.name);
        command
            .args(&program.args)
            .current_dir(&program.dir)
            .stdin(Stdio::null());
        for (name, value) in &program.vars {
            command.env(name, value);
        }
        match program.output {
            Output::Capture => {
                command.stdout(Stdio::piped()).stderr(Stdio::inherit());
            }
            Output::CaptureAll => {
                command.stdout(Stdio::piped()).stderr(Stdio::piped());
            }
            Output::Pass => {
                command.stdout(Stdio::inherit()).stderr(Stdio::inherit());
            }
            Output::Quiet => {
                command.stdout(Stdio::null()).stderr(Stdio::null());
            }
        }
        match command.output() {
            Ok(output) => Ok(Ran {
                code: output.status.code(),
                stdout: output.stdout,
                stderr: output.stderr,
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(RunError::NotFound),
            Err(error) => Err(RunError::Other(error.to_string())),
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        // A new file only: one that is there (another run's, or any other) is an error.
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(bytes)?;
        file.flush()
    }

    fn line(&self, text: &str) {
        let mut out = std::io::stdout().lock();
        if let Err(error) = writeln!(out, "{text}").and_then(|()| out.flush()) {
            self.keep(error);
        }
    }
}

impl ThisPc {
    fn keep(&self, error: std::io::Error) {
        let mut lost = self.lost.borrow_mut();
        if lost.is_none() {
            *lost = Some(error);
        }
    }
}

/// The tree this gate was built from: the folder two above this crate's (crates\hbs_gate).
fn own_tree() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
}

fn main() -> ExitCode {
    let this_pc = ThisPc {
        lost: RefCell::new(None),
    };
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let code = match (std::env::current_dir(), own_tree()) {
        (Ok(cwd), Some(repo)) => gate::run(&arguments, &cwd, &repo, &this_pc),
        (Err(error), _) => gate::report(
            &this_pc,
            "inputs",
            &gate::Failure::new(format!("the current folder cannot be read: {error}")),
        ),
        (_, None) => gate::report(
            &this_pc,
            "inputs",
            &gate::Failure::new(format!(
                "the tree of this gate cannot be told from where it was built ({})",
                env!("CARGO_MANIFEST_DIR")
            )),
        ),
    };
    if let Some(error) = this_pc.lost.borrow().as_ref() {
        // The lines did not all reach their reader, so no verdict is given: the run fails.
        eprintln!("[gate] FAIL [inputs]: the gate's lines cannot be written: {error}");
        return ExitCode::from(gate::EXIT_FAIL);
    }
    ExitCode::from(code)
}
