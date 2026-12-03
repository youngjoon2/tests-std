//! One run of the gate: the arguments, the tree, the scope file, then the stages. The lines and
//! the exit code follow tools\gate.ps1 (tools\README.md, "Commands" and "Gate stages"):
//!
//! - `[gate] PASS (<mode>: <stages>)`, exit 0: every stage of the mode ran here and passed. No run
//!   ends so until every stage has moved here (ADR 0069).
//! - `[gate] FAIL [<stage>]: <reason>`, exit 1, after the details as `[gate]   <detail>` lines.
//! - `[gate] INCOMPLETE (not run here: <stages>)`, exit 2: the stages of the mode that have not
//!   moved here; nothing failed in what ran. Never PASS while one stage is left out.

use std::path::{Path, PathBuf};

use crate::args::{self, Run};
use crate::scope::{self, ScopeError};
use crate::stages;

pub const EXIT_FAIL: u8 = 1;
pub const EXIT_INCOMPLETE: u8 = 2;

/// The line before INCOMPLETE: where the stages left out run.
const NOTE: &str = "[gate] Stages that have not moved to hbs-gate.exe run in tools\\gate.ps1, on a PC where PowerShell runs scripts (ADR 0069)";

/// At most this many detail lines before a failure, then one line with the number left out
/// (as tools\gate.ps1 does).
const DETAILS_SHOWN: usize = 200;

/// What a run reads from the disk.
pub trait Disk {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>>;
    fn is_dir(&self, path: &Path) -> bool;
}

/// The lines a run prints, in order, and its exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub lines: Vec<String>,
    pub code: u8,
}

impl Outcome {
    /// A failure of `stage`: the details, then the last line with the reason on one line.
    pub fn fail(stage: &str, details: &[String], reason: &str) -> Outcome {
        let mut lines = Vec::new();
        for (shown, detail) in details.iter().enumerate() {
            if shown == DETAILS_SHOWN {
                lines.push(format!("[gate]   ... and {} more", details.len() - shown));
                break;
            }
            lines.push(format!("[gate]   {detail}"));
        }
        let reason: Vec<&str> = reason
            .lines()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect();
        lines.push(format!("[gate] FAIL [{stage}]: {}", reason.join(" ")));
        Outcome {
            lines,
            code: EXIT_FAIL,
        }
    }
}

/// A path given on the command line, taken from `cwd` when relative, as an absolute path.
fn full_path(cwd: &Path, given: &str) -> Result<PathBuf, String> {
    std::path::absolute(cwd.join(given))
        .map_err(|error| format!("'{given}' is not a path of this PC: {error}"))
}

/// Runs the gate with the arguments `raw` (without the program's name) from the folder `cwd`.
pub fn run(raw: &[std::ffi::OsString], cwd: &Path, disk: &dyn Disk) -> Outcome {
    let arguments = match args::parse(raw) {
        Ok(arguments) => arguments,
        Err(reason) => return Outcome::fail("inputs", &[], &reason),
    };
    let tree = match full_path(cwd, arguments.tree.as_deref().unwrap_or(".")) {
        Ok(tree) => tree,
        Err(reason) => return Outcome::fail("inputs", &[], &format!("-Tree {reason}")),
    };
    if !disk.is_dir(&tree) {
        let reason = format!("-Tree names no folder: {}", tree.display());
        return Outcome::fail("inputs", &[], &reason);
    }
    let shown_tree = tree.display().to_string();
    let shown_tree = shown_tree.trim_end_matches(['\\', '/']);
    let first = match &arguments.run {
        Run::Core { scope } => {
            let path = match full_path(cwd, scope) {
                Ok(path) => path,
                Err(reason) => return Outcome::fail("inputs", &[], &format!("-Scope {reason}")),
            };
            let bytes = match disk.read(&path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    let reason = format!("Cannot read the scope file {}: {error}", path.display());
                    return Outcome::fail("inputs", &[], &reason);
                }
            };
            let scope = match scope::parse(&bytes) {
                Ok(scope) => scope,
                Err(ScopeError::NotUtf8) => {
                    let reason = format!("Scope file is not valid UTF-8: {}", path.display());
                    return Outcome::fail("inputs", &[], &reason);
                }
                Err(ScopeError::Entries(errors)) => {
                    let reason = format!(
                        "Scope file has {} error(s) (listed above): {}",
                        errors.len(),
                        path.display()
                    );
                    return Outcome::fail("inputs", &errors, &reason);
                }
            };
            format!(
                "[gate] mode=core tree={shown_tree} scope={} base={}; {} path, {} protected and {} crate entries",
                path.display(),
                scope.base,
                scope.paths.len(),
                scope.protected.len(),
                scope.crates.len()
            )
        }
        Run::Full { stage_end } => {
            let shown = if *stage_end { " stage-end" } else { "" };
            format!("[gate] mode=full{shown} tree={shown_tree}")
        }
    };
    Outcome {
        lines: vec![
            first,
            NOTE.to_string(),
            stages::incomplete_line(arguments.run.mode()),
        ],
        code: EXIT_INCOMPLETE,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::ffi::OsString;

    const BASE: &str = "0123456789abcdef0123456789abcdef01234567";
    const CORE_INCOMPLETE: &str = "[gate] INCOMPLETE (not run here: inputs, toolchain, paths, \
        format, links, vendor, layers, scans, dependencies, clippy, tests)";

    /// Folders and files by their full path; nothing else exists.
    struct Fake {
        folders: Vec<PathBuf>,
        files: HashMap<PathBuf, Vec<u8>>,
    }

    impl Disk for Fake {
        fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
            self.files.get(path).cloned().ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "no such file in the fixture")
            })
        }

        fn is_dir(&self, path: &Path) -> bool {
            self.folders.iter().any(|folder| folder == path)
        }
    }

    fn fake(files: &[(&str, &str)]) -> Fake {
        Fake {
            folders: vec![PathBuf::from("X:\\tree"), PathBuf::from("X:\\other")],
            files: files
                .iter()
                .map(|(path, text)| (PathBuf::from(path), text.as_bytes().to_vec()))
                .collect(),
        }
    }

    fn gate(arguments: &[&str], disk: &Fake) -> Outcome {
        let raw: Vec<OsString> = arguments.iter().map(OsString::from).collect();
        run(&raw, Path::new("X:\\tree"), disk)
    }

    #[test]
    fn core_with_a_good_scope_is_incomplete_with_every_stage() {
        let scope = format!("base {BASE}\npath crates/hbs_gate/**\nprotected Cargo.lock\n");
        let disk = fake(&[("X:\\tree\\scope.txt", &scope)]);
        assert_eq!(
            gate(&["-Mode", "core", "-Scope", "scope.txt"], &disk),
            Outcome {
                lines: vec![
                    format!(
                        "[gate] mode=core tree=X:\\tree scope=X:\\tree\\scope.txt base={BASE}; \
                         1 path, 1 protected and 0 crate entries"
                    ),
                    NOTE.to_string(),
                    CORE_INCOMPLETE.to_string(),
                ],
                code: EXIT_INCOMPLETE,
            }
        );
    }

    #[test]
    fn full_with_stage_end_and_another_tree_is_incomplete_without_paths() {
        let outcome = gate(
            &["-Mode", "full", "-StageEnd", "-Tree", "..\\other\\"],
            &fake(&[]),
        );
        assert_eq!(
            outcome,
            Outcome {
                lines: vec![
                    "[gate] mode=full stage-end tree=X:\\other".to_string(),
                    NOTE.to_string(),
                    "[gate] INCOMPLETE (not run here: inputs, toolchain, format, links, vendor, \
                     layers, scans, dependencies, clippy, tests)"
                        .to_string(),
                ],
                code: EXIT_INCOMPLETE,
            }
        );
    }

    #[test]
    fn an_argument_error_fails_inputs() {
        assert_eq!(
            gate(&["-Mode", "bogus"], &fake(&[])),
            Outcome {
                lines: vec![
                    "[gate] FAIL [inputs]: Supply -Mode core (with -Scope <scope.txt>) or -Mode \
                     full; got 'bogus'."
                        .to_string()
                ],
                code: EXIT_FAIL,
            }
        );
    }

    #[test]
    fn a_tree_that_is_no_folder() {
        assert_eq!(
            gate(&["-Mode", "full", "-Tree", "absent"], &fake(&[])).lines,
            ["[gate] FAIL [inputs]: -Tree names no folder: X:\\tree\\absent"]
        );
    }

    #[test]
    fn a_scope_file_that_cannot_be_read() {
        let outcome = gate(&["-Mode", "core", "-Scope", "X:\\absent.txt"], &fake(&[]));
        assert_eq!(
            outcome.lines,
            [
                "[gate] FAIL [inputs]: Cannot read the scope file X:\\absent.txt: no such file in the fixture"
            ]
        );
        assert_eq!(outcome.code, EXIT_FAIL);
    }

    #[test]
    fn a_scope_file_that_is_not_utf8() {
        let disk = Fake {
            files: HashMap::from([(PathBuf::from("X:\\tree\\s.txt"), vec![0x62, 0xFF])]),
            ..fake(&[])
        };
        assert_eq!(
            gate(&["-Mode", "core", "-Scope", "s.txt"], &disk).lines,
            ["[gate] FAIL [inputs]: Scope file is not valid UTF-8: X:\\tree\\s.txt"]
        );
    }

    #[test]
    fn scope_errors_are_details_above_the_failure() {
        let disk = fake(&[("X:\\tree\\s.txt", "bass x\n")]);
        assert_eq!(
            gate(&["-Mode", "core", "-Scope", "s.txt"], &disk),
            Outcome {
                lines: vec![
                    "[gate]   scope line 1: unknown keyword 'bass'; expected base, path, \
                     protected or crate"
                        .to_string(),
                    "[gate]   scope has no base entry; exactly one \"base <40-hex commit>\" is \
                     required"
                        .to_string(),
                    "[gate]   scope authorizes no paths (no path or protected entry)".to_string(),
                    "[gate] FAIL [inputs]: Scope file has 3 error(s) (listed above): \
                     X:\\tree\\s.txt"
                        .to_string(),
                ],
                code: EXIT_FAIL,
            }
        );
    }

    #[test]
    fn at_most_two_hundred_details() {
        let text: String = (0..205).map(|n| format!("bass{n} x\n")).collect();
        let disk = fake(&[("X:\\tree\\s.txt", &text)]);
        let lines = gate(&["-Mode", "core", "-Scope", "s.txt"], &disk).lines;
        assert_eq!(lines.len(), 202);
        assert_eq!(
            lines[199],
            "[gate]   scope line 200: unknown keyword 'bass199'; expected base, path, protected or crate"
        );
        assert_eq!(lines[200], "[gate]   ... and 7 more");
        assert_eq!(
            lines[201],
            "[gate] FAIL [inputs]: Scope file has 207 error(s) (listed above): X:\\tree\\s.txt"
        );
    }

    #[test]
    fn a_reason_on_several_lines_is_one_line() {
        let outcome = Outcome::fail("inputs", &[], "first\r\n  second\n\nthird ");
        assert_eq!(outcome.lines, ["[gate] FAIL [inputs]: first second third"]);
    }
}
