//! One run of the gate: the stages that have moved here, in the order of tools\gate.ps1
//! (tools\README.md, "Commands" and "Gate stages"). Each stage prints `[gate] START <stage>`
//! first. A run ends with one of:
//!
//! - `[gate] FAIL [<stage>]: <reason>`, exit 1, after the details as `[gate]   <detail>` lines.
//! - `[gate] INCOMPLETE (not run here: <stages>)`, exit 2: every stage here passed, and these
//!   stages of the mode have not moved here. Never PASS while one stage is left out (ADR 0069).
//! - With `-Handoff <file>` (tools\gate.ps1 runs it so): every stage here passed, the values the
//!   stages of tools\gate.ps1 read are in that file (`handoff.rs`), and the last line is
//!   `[gate] HANDED OVER to tools\gate.ps1 (not run here: <stages>)`, exit 4. That is no verdict
//!   and never 0, the code of PASS: only tools\gate.ps1 goes on from it, runs the remaining stages
//!   and prints the last line (it does not print that one).

use std::path::Path;

use crate::host::Host;
use crate::{format, handoff, inputs, paths, stages, toolchain};

pub const EXIT_FAIL: u8 = 1;
pub const EXIT_INCOMPLETE: u8 = 2;
/// Not 0, the code of PASS, and not 3, the code of a refusal of tools\gate.cmd and tools\gate.ps1.
pub const EXIT_HANDED_OVER: u8 = 4;

/// The line before INCOMPLETE: where the stages left out run.
pub const NOTE: &str = "[gate] Stages that have not moved to hbs-gate.exe run in tools\\gate.ps1, on a PC where PowerShell runs scripts (ADR 0069)";

/// At most this many detail lines before a failure, then one line with the number left out
/// (as tools\gate.ps1 does).
const DETAILS_SHOWN: usize = 200;

/// Why a stage failed: the details (each a `[gate]   ` line) and the reason of the last line.
#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    pub details: Vec<String>,
    pub reason: String,
}

impl Failure {
    pub fn new(reason: impl Into<String>) -> Failure {
        Failure {
            details: Vec::new(),
            reason: reason.into(),
        }
    }

    pub fn listed(details: Vec<String>, reason: impl Into<String>) -> Failure {
        Failure {
            details,
            reason: reason.into(),
        }
    }
}

/// Prints the failure of `stage` and gives the exit code.
pub fn report(host: &dyn Host, stage: &str, failure: &Failure) -> u8 {
    for (shown, detail) in failure.details.iter().enumerate() {
        if shown == DETAILS_SHOWN {
            host.line(&format!(
                "[gate]   ... and {} more",
                failure.details.len() - shown
            ));
            break;
        }
        host.line(&format!("[gate]   {detail}"));
    }
    let reason: Vec<&str> = failure
        .reason
        .lines()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    host.line(&format!("[gate] FAIL [{stage}]: {}", reason.join(" ")));
    EXIT_FAIL
}

fn start(host: &dyn Host, stage: &'static str, run: &mut Vec<&'static str>) {
    run.push(stage);
    host.line(&format!("[gate] START {stage}"));
}

/// Runs the gate with the arguments `raw` (without the program's name) from the folder `cwd`.
/// `repo` is the tree this gate was built from: its tools\ hold the scripts the gate starts.
pub fn run(raw: &[std::ffi::OsString], cwd: &Path, repo: &Path, host: &dyn Host) -> u8 {
    let mut stages_run = Vec::new();
    start(host, "inputs", &mut stages_run);
    let inputs = match inputs::run(raw, cwd, repo, host) {
        Ok(inputs) => inputs,
        Err(failure) => return report(host, "inputs", &failure),
    };
    start(host, "toolchain", &mut stages_run);
    if let Err(failure) = toolchain::run(&inputs.tree, host) {
        return report(host, "toolchain", &failure);
    }
    // Core mode has its scope file; full mode has no paths stage.
    if let Some(scope) = &inputs.scope {
        start(host, "paths", &mut stages_run);
        if let Err(failure) = paths::run(scope, &inputs.changed, host) {
            return report(host, "paths", &failure);
        }
    }
    start(host, "format", &mut stages_run);
    let files = match format::run(&inputs, repo, host) {
        Ok(files) => files,
        Err(failure) => return report(host, "format", &failure),
    };
    match &inputs.handoff {
        Some(path) => {
            let bytes = handoff::bytes(&inputs, &files, &stages_run);
            match host.write(path, &bytes) {
                Ok(()) => {
                    host.line(&stages::handed_over_line(inputs.mode()));
                    EXIT_HANDED_OVER
                }
                Err(error) => {
                    let reason = format!(
                        "the handoff file for tools\\gate.ps1 cannot be written ({}): {error}",
                        path.display()
                    );
                    report(host, "format", &Failure::new(reason))
                }
            }
        }
        None => {
            host.line(NOTE);
            host.line(&stages::incomplete_line(inputs.mode()));
            EXIT_INCOMPLETE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scripted::Scripted;
    use std::ffi::OsString;
    use std::path::PathBuf;

    const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

    /// A tree X:\tree whose checks all pass, with one changed Rust file and one other file.
    fn passing(scope: &str) -> Scripted {
        Scripted::default()
            .folder("X:\\tree")
            .file("X:\\tree\\s.txt", scope.as_bytes())
            .file("X:\\tree\\crates/a/src/lib.rs", b"pub fn a() {}\n")
            .file("X:\\tree\\vendor/x/lib.rs", b"crlf\r\n")
            .answer("git --version", 0, "git version 2.50.0\n")
            .answer("git -C X:\\tree rev-parse --show-toplevel", 0, "X:/tree\n")
            .answer(
                &format!("git -C X:\\tree cat-file -e {BASE}^{{commit}}"),
                0,
                "",
            )
            .answer(
                &format!("git -C X:\\tree merge-base --is-ancestor {BASE} HEAD"),
                0,
                "",
            )
            .answer(
                &format!("git -C X:\\tree diff --name-only --no-renames -z {BASE} HEAD --"),
                0,
                "crates/a/src/lib.rs\0",
            )
            .answer(
                "git -C X:\\tree diff --name-only --no-renames -z --cached --",
                0,
                "",
            )
            .answer("git -C X:\\tree diff --name-only --no-renames -z --", 0, "")
            .answer(
                "git -C X:\\tree ls-files --others --exclude-standard -z",
                0,
                "",
            )
            .answer(
                "git -C X:\\tree ls-files -z --cached --others --exclude-standard",
                0,
                "crates/a/src/lib.rs\0vendor/x/lib.rs\0",
            )
            .answer("cargo --version", 0, "cargo 1.98.1\n")
            .answer(
                "rustc -vV",
                0,
                "rustc 1.98.1\nhost: x86_64-pc-windows-msvc\nrelease: 1.98.1\n",
            )
            .answer("cargo fmt --all -- --check", 0, "")
    }

    fn gate(arguments: &[&str], host: &Scripted) -> u8 {
        let raw: Vec<OsString> = arguments.iter().map(OsString::from).collect();
        run(&raw, Path::new("X:\\tree"), Path::new("X:\\repo"), host)
    }

    #[test]
    fn core_runs_four_stages_and_is_incomplete_with_the_seven_others() {
        let host = passing(&format!("base {BASE}\npath crates/**\n"));
        assert_eq!(
            gate(&["-Mode", "core", "-Scope", "s.txt"], &host),
            EXIT_INCOMPLETE
        );
        assert_eq!(
            host.printed(),
            [
                "[gate] START inputs".to_string(),
                format!(
                    "[gate] mode=core tree=X:\\tree scope=X:\\tree\\s.txt base={BASE}; 1 changed path(s)"
                ),
                "[gate] policy from X:\\repo\\tools".to_string(),
                "[gate] START toolchain".to_string(),
                "> rustc -vV".to_string(),
                "[gate] Rust 1.98.1 / x86_64-pc-windows-msvc".to_string(),
                "[gate] START paths".to_string(),
                "[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)".to_string(),
                "[gate] START format".to_string(),
                "[gate] Catch clauses: no changed .ps1 file under tools/ or ops/; PowerShell's parser is not needed".to_string(),
                "> cargo fmt --all -- --check".to_string(),
                NOTE.to_string(),
                "[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, clippy, tests)".to_string(),
            ]
        );
    }

    #[test]
    fn full_runs_three_stages() {
        let host = passing("");
        assert_eq!(
            gate(&["-Mode", "full", "-StageEnd"], &host),
            EXIT_INCOMPLETE
        );
        let printed = host.printed();
        let starts: Vec<&String> = printed
            .iter()
            .filter(|line| line.starts_with("[gate] START "))
            .collect();
        assert_eq!(
            starts,
            [
                "[gate] START inputs",
                "[gate] START toolchain",
                "[gate] START format"
            ]
        );
        assert_eq!(printed[1], "[gate] mode=full stage-end tree=X:\\tree");
        assert_eq!(
            printed.last().map(String::as_str),
            Some(
                "[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, clippy, tests)"
            )
        );
    }

    #[test]
    fn with_handoff_the_values_are_written_and_the_end_is_no_pass() {
        let host = passing(&format!("base {BASE}\npath crates/**\ncrate hbs_b\n"));
        let code = gate(
            &[
                "-Mode",
                "core",
                "-Scope",
                "s.txt",
                "-Handoff",
                "X:\\repo\\target\\hbs-gate\\handoff-12.txt",
            ],
            &host,
        );
        assert_eq!(code, EXIT_HANDED_OVER);
        assert_ne!(code, 0);
        assert_eq!(
            host.printed().last().map(String::as_str),
            Some(
                "[gate] HANDED OVER to tools\\gate.ps1 (not run here: links, vendor, layers, scans, dependencies, clippy, tests)"
            )
        );
        let written = host.written.borrow();
        assert_eq!(written.len(), 1);
        assert_eq!(
            written[0].0,
            PathBuf::from("X:\\repo\\target\\hbs-gate\\handoff-12.txt")
        );
        assert_eq!(
            String::from_utf8_lossy(&written[0].1),
            "handoff\t1\0tree\tX:\\tree\0crate\thbs_b\0changed\tcrates/a/src/lib.rs\0\
             file\tcrates/a/src/lib.rs\0vendor-file\tvendor/x/lib.rs\0stage\tinputs\0\
             stage\ttoolchain\0stage\tpaths\0stage\tformat\0end\t10\0"
        );
    }

    #[test]
    fn a_failure_ends_the_run_in_its_stage() {
        let host = passing(&format!("base {BASE}\npath docs/**\n"));
        assert_eq!(
            gate(&["-Mode", "core", "-Scope", "s.txt"], &host),
            EXIT_FAIL
        );
        let printed = host.printed();
        assert_eq!(
            printed[printed.len() - 2..],
            [
                "[gate]   outside scope: crates/a/src/lib.rs",
                "[gate] FAIL [paths]: 1 changed path(s) not authorized by the scope (listed above)"
            ]
        );
        assert!(
            !host
                .shown_calls()
                .iter()
                .any(|call| call.starts_with("cargo fmt"))
        );
    }

    #[test]
    fn an_argument_error_fails_inputs_before_any_program() {
        let host = Scripted::default();
        assert_eq!(gate(&["-Mode", "bogus"], &host), EXIT_FAIL);
        assert_eq!(
            host.printed(),
            [
                "[gate] START inputs",
                "[gate] FAIL [inputs]: Supply -Mode core (with -Scope <scope.txt>) or -Mode full; got 'bogus'."
            ]
        );
        assert!(host.calls.borrow().is_empty());
    }

    #[test]
    fn at_most_two_hundred_details() {
        let host = Scripted::default();
        let details: Vec<String> = (0..205).map(|n| format!("problem {n}")).collect();
        report(&host, "format", &Failure::listed(details, "205 problems"));
        let printed = host.printed();
        assert_eq!(printed.len(), 202);
        assert_eq!(printed[199], "[gate]   problem 199");
        assert_eq!(printed[200], "[gate]   ... and 5 more");
        assert_eq!(printed[201], "[gate] FAIL [format]: 205 problems");
    }

    #[test]
    fn a_reason_on_several_lines_is_one_line() {
        let host = Scripted::default();
        report(
            &host,
            "inputs",
            &Failure::new("first\r\n  second\n\nthird "),
        );
        assert_eq!(host.printed(), ["[gate] FAIL [inputs]: first second third"]);
    }
}
