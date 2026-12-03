//! The stage `format`: the bytes of the sources, the PowerShell catch clause rule and
//! `cargo fmt --all -- --check` (tools\README.md, "Gate stages").
//!
//! The files are the tree's files: tracked and untracked, not ignored by git, that exist on disk.
//! Those below `vendor/` are only the vendor stage's; the rules here read the others:
//!
//! - `.cmd` (any letter case, any folder): ASCII, every line ended by CRLF (a lone LF or CR fails).
//! - LF and no CR byte: `.rs .toml .ps1 .psm1 .psd1 .cs` and every file below `tools/policy/` or
//!   `ops/hooks/`; ASCII in the PowerShell and C# sources.
//! - No file-system link among them.
//! - No try with more than two catch clauses in a `.ps1` file under `tools/` or `ops/`, counted
//!   in the syntax tree of PowerShell's own parser. That parser runs only in PowerShell, so the
//!   rule runs there: `powershell.exe -NoProfile -ExecutionPolicy Bypass -File
//!   <this gate's tree>\crates\hbs_gate\catch-clauses.ps1 <paths>` in the tree (ADR 0069,
//!   decision 7). The script asks PowerShell for English messages, so that the lines are the same
//!   whatever console the gate runs in.
//!   Core mode gives it the changed scripts, full mode every script; with none, PowerShell is not
//!   started. Where it cannot run (a PC whose execution policy refuses scripts), the stage fails
//!   and says so; the rule is never imitated here.
//!
//! The messages are those of tools\gate.ps1 before E-1.

use std::path::Path;

use crate::gate::Failure;
use crate::host::{Entry, Host, Output, Program, RunError};
use crate::inputs::{self, Inputs};
use crate::paths::below_vendor;

/// The tree's files the later stages read: below `vendor/` and the others, each in ordinal order.
#[derive(Debug, PartialEq, Eq)]
pub struct Files {
    pub outside: Vec<String>,
    pub vendor: Vec<String>,
}

/// The script that counts the catch clauses, below the gate's own tree: beside this crate's
/// sources, as part of the gate that starts it.
pub const CATCH_SCRIPT: [&str; 3] = ["crates", "hbs_gate", "catch-clauses.ps1"];

/// Whether `path` ends with `suffix`, ASCII letters in any case.
fn ends_with_ignoring_case(path: &str, suffix: &str) -> bool {
    path.len() >= suffix.len()
        && path
            .get(path.len() - suffix.len()..)
            .is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
}

fn starts_with_ignoring_case(path: &str, prefix: &str) -> bool {
    path.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn is_cmd(path: &str) -> bool {
    ends_with_ignoring_case(path, ".cmd")
}

fn needs_lf(path: &str) -> bool {
    [".rs", ".toml", ".ps1", ".psm1", ".psd1", ".cs"]
        .iter()
        .any(|suffix| ends_with_ignoring_case(path, suffix))
        || starts_with_ignoring_case(path, "tools/policy/")
        || starts_with_ignoring_case(path, "ops/hooks/")
}

fn needs_ascii(path: &str) -> bool {
    [".ps1", ".psm1", ".psd1", ".cs"]
        .iter()
        .any(|suffix| ends_with_ignoring_case(path, suffix))
}

/// Whether the catch clause rule covers the tree path: a `.ps1` file under `tools/` or `ops/`,
/// in any letter case (Windows opens `Tools\X.PS1` for `tools\x.ps1`).
pub fn is_catch_script(path: &str) -> bool {
    ["tools/", "ops/"].iter().any(|folder| {
        starts_with_ignoring_case(path, folder)
            && path.len() > folder.len() + ".ps1".len()
            && ends_with_ignoring_case(path, ".ps1")
    }) && !path.contains('\n')
}

/// The problems of the bytes of one `.cmd` file: a lone LF, else a lone CR; then a byte above 127.
fn cmd_problems(path: &str, bytes: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    for (at, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' && (at == 0 || bytes[at - 1] != b'\r') {
            problems.push(format!(
                "CRLF required in cmd.exe scripts; LF without CR found: {path}"
            ));
            break;
        }
        if *byte == b'\r' && bytes.get(at + 1) != Some(&b'\n') {
            problems.push(format!(
                "CRLF required in cmd.exe scripts; CR without LF found: {path}"
            ));
            break;
        }
    }
    if bytes.iter().any(|byte| *byte > 127) {
        problems.push(format!("cmd.exe scripts must be ASCII: {path}"));
    }
    problems
}

/// The problems of the bytes of one file that keeps LF.
fn lf_problems(path: &str, bytes: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    if bytes.contains(&b'\r') {
        problems.push(format!("LF required; CR byte found: {path}"));
    }
    if needs_ascii(path) && bytes.iter().any(|byte| *byte > 127) {
        problems.push(format!(
            "PowerShell 5.1 sources (and C# loaded by them) must be ASCII: {path}"
        ));
    }
    problems
}

/// The tree's files: `git ls-files` (tracked, untracked, not ignored), each that is no folder.
fn tree_files(tree: &Path, host: &dyn Host) -> Result<Files, Failure> {
    let mut all = inputs::git_paths(
        tree,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
        host,
    )?;
    inputs::sort_ordinal(&mut all);
    let mut files = Files {
        outside: Vec::new(),
        vendor: Vec::new(),
    };
    for path in all {
        if !matches!(host.entry(&tree.join(&path)), Entry::File { .. }) {
            continue;
        }
        if below_vendor(&path) {
            files.vendor.push(path);
        } else {
            files.outside.push(path);
        }
    }
    Ok(files)
}

/// What the PowerShell check said.
enum Catch {
    /// Not needed: no script to check.
    None,
    /// The problems of each script, by its place in the list given.
    Counted(Vec<Vec<String>>),
    /// It did not run; why.
    NotRun(String),
}

/// Runs crates\hbs_gate\catch-clauses.ps1 of `repo` on `scripts` in the tree. Its lines (UTF-8):
/// `problem<TAB><index><TAB><text>` for each problem, then `checked<TAB><count>`; exit code 0.
fn count_catch_clauses(tree: &Path, repo: &Path, scripts: &[&String], host: &dyn Host) -> Catch {
    if scripts.is_empty() {
        return Catch::None;
    }
    let script = CATCH_SCRIPT
        .iter()
        .fold(repo.to_path_buf(), |path, part| path.join(part));
    let program = Program::new("powershell", tree, Output::CaptureAll)
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script.as_os_str())
        .args(scripts.iter().map(|path| path.as_str()));
    let ran = match host.run(&program) {
        Ok(ran) => ran,
        Err(RunError::NotFound) => {
            return Catch::NotRun("powershell.exe is not on PATH".to_string());
        }
        Err(RunError::Other(reason)) => {
            return Catch::NotRun(format!("powershell.exe did not start: {reason}"));
        }
    };
    let said = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_string)
    };
    if !ran.succeeded() {
        let words = said(&ran.stderr)
            .or_else(|| said(&ran.stdout))
            .unwrap_or_else(|| "no output".to_string());
        return Catch::NotRun(format!(
            "powershell.exe ended with exit {}: {words}",
            ran.exit()
        ));
    }
    let Ok(text) = String::from_utf8(ran.stdout) else {
        return Catch::NotRun("its output is not UTF-8".to_string());
    };
    let mut problems = vec![Vec::new(); scripts.len()];
    let mut checked = None;
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        if checked.is_some() {
            return Catch::NotRun(format!("it printed a line after its last one: {line}"));
        }
        let mut fields = line.splitn(3, '\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("problem"), Some(index), Some(problem)) => {
                match index
                    .parse::<usize>()
                    .ok()
                    .and_then(|at| problems.get_mut(at))
                {
                    Some(list) => list.push(problem.to_string()),
                    None => return Catch::NotRun(format!("it printed a line it may not: {line}")),
                }
            }
            (Some("checked"), Some(count), None) => checked = Some(count.to_string()),
            _ => return Catch::NotRun(format!("it printed a line it may not: {line}")),
        }
    }
    if checked != Some(scripts.len().to_string()) {
        return Catch::NotRun(format!(
            "its output did not end with the line that says it read all {} script(s)",
            scripts.len()
        ));
    }
    Catch::Counted(problems)
}

/// Shows at most three paths, then how many more.
fn some_paths(paths: &[&String]) -> String {
    let mut shown: Vec<&str> = paths.iter().take(3).map(|path| path.as_str()).collect();
    let more = format!("and {} more", paths.len().saturating_sub(3));
    if paths.len() > 3 {
        shown.push(&more);
    }
    shown.join(", ")
}

pub fn run(inputs: &Inputs, repo: &Path, host: &dyn Host) -> Result<Files, Failure> {
    let tree = &inputs.tree;
    let files = tree_files(tree, host)?;
    // Core mode: the changed scripts that exist; full mode: every script.
    let scripts: Vec<&String> = files
        .outside
        .iter()
        .filter(|path| is_catch_script(path))
        .filter(|path| inputs.scope.is_none() || inputs.changed.contains(path))
        .collect();
    let which = if inputs.scope.is_none() {
        ""
    } else {
        "changed "
    };
    let catch = count_catch_clauses(tree, repo, &scripts, host);
    match &catch {
        Catch::None => host.line(&format!(
            "[gate] Catch clauses: no {which}.ps1 file under tools/ or ops/; PowerShell's parser is not needed"
        )),
        Catch::Counted(_) => host.line(&format!(
            "[gate] Catch clauses: {} {which}script(s) under tools/ or ops/ parsed by PowerShell ({})",
            scripts.len(),
            CATCH_SCRIPT.join("\\")
        )),
        Catch::NotRun(_) => {}
    }
    let mut errors = Vec::new();
    for path in &files.outside {
        let cmd = is_cmd(path);
        if !cmd && !needs_lf(path) {
            continue;
        }
        let full = tree.join(path);
        if host.entry(&full) == (Entry::File { link: true }) {
            errors.push(format!("source must not be a filesystem link: {path}"));
            continue;
        }
        let bytes = host
            .read(&full)
            .map_err(|error| Failure::new(format!("Cannot read {path}: {error}")))?;
        if cmd {
            errors.extend(cmd_problems(path, &bytes));
            continue;
        }
        errors.extend(lf_problems(path, &bytes));
        if let Catch::Counted(problems) = &catch
            && let Some(at) = scripts.iter().position(|script| *script == path)
        {
            errors.extend(problems[at].iter().cloned());
        }
    }
    let mut reason_tail = String::new();
    if let Catch::NotRun(why) = &catch {
        errors.push(format!(
            "{}: the catch clauses of {} script(s) are not counted: {why}",
            some_paths(&scripts),
            scripts.len()
        ));
        reason_tail = "; the catch clause rule needs PowerShell's parser: run the gate on a PC where PowerShell runs scripts (ADR 0069, decision 7)".to_string();
    }
    if !errors.is_empty() {
        let reason = format!(
            "{} source format problem(s) (listed above){reason_tail}",
            errors.len()
        );
        return Err(Failure::listed(errors, reason));
    }
    let fmt = Program::new("cargo", tree, Output::Pass)
        .args(["fmt", "--all", "--", "--check"])
        .var("CARGO_BUILD_JOBS", "2")
        .var("CARGO_INCREMENTAL", "0");
    host.line(&format!("> {}", fmt.shown()));
    match host.run(&fmt) {
        Ok(ran) if ran.succeeded() => Ok(files),
        Ok(ran) => Err(Failure::new(format!(
            "cargo fmt failed (exit {})",
            ran.exit()
        ))),
        Err(error) => Err(Failure::new(format!(
            "cargo fmt did not start: {}",
            inputs::not_started(&error)
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Run;
    use crate::scripted::Scripted;
    use std::path::PathBuf;

    const LS: &str = "git -C X:\\tree ls-files -z --cached --others --exclude-standard";
    const FMT: &str = "cargo fmt --all -- --check";
    const PS: &str = "powershell -NoProfile -ExecutionPolicy Bypass -File X:\\repo\\crates\\hbs_gate\\catch-clauses.ps1";

    fn tree_inputs(changed: Option<&[&str]>) -> Inputs {
        let scope = changed.map(|_| crate::scope::Scope {
            base: "0123456789abcdef0123456789abcdef01234567".to_string(),
            paths: vec!["**".to_string()],
            protected: Vec::new(),
            crates: Vec::new(),
        });
        Inputs {
            run: match changed {
                Some(_) => Run::Core {
                    scope: "s.txt".to_string(),
                },
                None => Run::Full { stage_end: false },
            },
            tree: PathBuf::from("X:\\tree"),
            scope,
            changed: changed
                .unwrap_or(&[])
                .iter()
                .map(|path| path.to_string())
                .collect(),
            handoff: None,
        }
    }

    /// A tree with the files given (path, bytes); `git ls-files` lists them and `listed`.
    fn tree(files: &[(&str, &[u8])], listed: &[&str]) -> Scripted {
        let mut host = Scripted::default().answer(FMT, 0, "");
        let mut ls = String::new();
        for (path, bytes) in files {
            host = host.file(&format!("X:\\tree\\{path}"), bytes);
            ls.push_str(path);
            ls.push('\0');
        }
        for path in listed {
            ls.push_str(path);
            ls.push('\0');
        }
        host.answer(LS, 0, &ls)
    }

    fn check(host: &Scripted, changed: Option<&[&str]>) -> Result<Files, Failure> {
        run(&tree_inputs(changed), Path::new("X:\\repo"), host)
    }

    fn failure(host: &Scripted, changed: Option<&[&str]>) -> Failure {
        match check(host, changed) {
            Ok(files) => panic!("expected a failure, got {files:?}"),
            Err(failure) => failure,
        }
    }

    #[test]
    fn the_files_listed_that_exist_outside_and_below_vendor() {
        let host = tree(
            &[
                ("b.rs", b"x\n"),
                ("vendor/p/x.rs", b"\r\n"),
                ("a.md", b"\r\n"),
            ],
            &["deleted.rs", "a.md"],
        )
        .folder("X:\\tree\\sub");
        let files = match check(&host, Some(&[])) {
            Ok(files) => files,
            Err(failure) => panic!("{failure:?}"),
        };
        assert_eq!(
            files,
            Files {
                outside: vec!["a.md".to_string(), "b.rs".to_string()],
                vendor: vec!["vendor/p/x.rs".to_string()],
            }
        );
        let fmt = host.calls.borrow().last().cloned();
        match fmt {
            Some(program) => {
                assert_eq!(program.shown(), FMT);
                assert_eq!(program.dir, PathBuf::from("X:\\tree"));
                assert_eq!(program.output, Output::Pass);
                assert_eq!(
                    program.vars,
                    [("CARGO_BUILD_JOBS", "2"), ("CARGO_INCREMENTAL", "0")]
                );
            }
            None => panic!("cargo fmt did not run"),
        }
    }

    #[test]
    fn cmd_files_are_ascii_with_crlf_in_any_letter_case_and_folder() {
        let host = tree(
            &[
                ("docs/upper.CMD", b"@echo off\n"),
                ("ops/good.cmd", b"@echo off\r\nexit /b 0\r\n"),
                ("ops/wide.cmd", "@echo off\r\nrem \u{D55C}\r\n".as_bytes()),
                ("tools/cr.cmd", b"@echo off\r\nexit /b 0\r"),
                ("tools/last.cmd", b"@echo off\r\nexit /b 0"),
                ("tools/lf.cmd", b"@echo off\nexit /b 0\n"),
                ("tools/mixed.cmd", b"@echo off\r\nrem one\nexit\r\n"),
                ("tools/policy/notes.cmd", b"@echo off\r\n"),
            ],
            &[],
        );
        let failure = failure(&host, Some(&[]));
        assert_eq!(
            failure.details,
            [
                "CRLF required in cmd.exe scripts; LF without CR found: docs/upper.CMD",
                "cmd.exe scripts must be ASCII: ops/wide.cmd",
                "CRLF required in cmd.exe scripts; CR without LF found: tools/cr.cmd",
                "CRLF required in cmd.exe scripts; LF without CR found: tools/lf.cmd",
                "CRLF required in cmd.exe scripts; LF without CR found: tools/mixed.cmd",
            ]
        );
        assert_eq!(failure.reason, "5 source format problem(s) (listed above)");
        assert!(!host.shown_calls().contains(&FMT.to_string()));
    }

    #[test]
    fn lf_and_ascii_by_extension_and_folder() {
        let host = tree(
            &[
                ("a.RS", b"x\r\n"),
                ("b.toml", b"x\r"),
                ("c.ps1", "\u{D55C}\n".as_bytes()),
                ("d.cs", b"\r\n\xC3\xA9"),
                ("e.psm1", b"ok\n"),
                ("f.md", b"x\r\n\xFF"),
                ("ops/hooks/pre-commit", b"x\r\n"),
                ("Tools/Policy/names.json", b"x\r\n"),
                ("g.rs", "\u{D55C}\n".as_bytes()),
            ],
            &[],
        );
        assert_eq!(
            failure(&host, Some(&[])).details,
            [
                "LF required; CR byte found: Tools/Policy/names.json",
                "LF required; CR byte found: a.RS",
                "LF required; CR byte found: b.toml",
                "PowerShell 5.1 sources (and C# loaded by them) must be ASCII: c.ps1",
                "LF required; CR byte found: d.cs",
                "PowerShell 5.1 sources (and C# loaded by them) must be ASCII: d.cs",
                "LF required; CR byte found: ops/hooks/pre-commit",
            ]
        );
    }

    #[test]
    fn a_link_is_not_read() {
        let host = tree(&[("crates/x.rs", b"")], &[]).link("X:\\tree\\crates/x.rs");
        assert_eq!(
            failure(&host, Some(&[])).details,
            ["source must not be a filesystem link: crates/x.rs"]
        );
    }

    #[test]
    fn which_scripts_the_catch_clause_rule_covers() {
        for path in [
            "tools/gate.ps1",
            "tools/lib/tokens.ps1",
            "ops/env.ps1",
            "ops/sub/deep.PS1",
            "TOOLS/x.ps1",
            "Ops/y.Ps1",
        ] {
            assert!(is_catch_script(path), "{path} is covered");
        }
        for path in [
            "crates/hbs_text/src/x.ps1",
            "docs/tools/x.ps1",
            "tools/x.psm1",
            "tools/x.ps1.txt",
            "tools.ps1",
            "opsx/y.ps1",
            "tools/x.cmd",
            "xtools/y.ps1",
            "tools/.ps1",
        ] {
            assert!(!is_catch_script(path), "{path} is not covered");
        }
    }

    #[test]
    fn core_counts_the_changed_scripts_only_and_merges_by_file() {
        let host = tree(
            &[
                ("ops/a.ps1", b"x\r\n"),
                ("ops/b.ps1", b"ok\n"),
                ("tools/old.ps1", b"ok\n"),
                ("crates/x/three.ps1", b"ok\n"),
            ],
            &[],
        )
        .answer(
            &format!("{PS} ops/a.ps1 ops/b.ps1"),
            0,
            "problem\t1\tops/b.ps1:2: try with 3 catch clauses\nproblem\t0\tops/a.ps1:1: try with 4 catch clauses\nchecked\t2\n",
        );
        let failure = failure(
            &host,
            Some(&[
                "crates/x/three.ps1",
                "ops/a.ps1",
                "ops/b.ps1",
                "ops/gone.ps1",
            ]),
        );
        assert_eq!(
            failure.details,
            [
                "LF required; CR byte found: ops/a.ps1",
                "ops/a.ps1:1: try with 4 catch clauses",
                "ops/b.ps1:2: try with 3 catch clauses",
            ]
        );
        let ps = host
            .calls
            .borrow()
            .iter()
            .find(|call| call.name == "powershell")
            .cloned();
        assert_eq!(
            ps.map(|call| (call.dir, call.output)),
            Some((PathBuf::from("X:\\tree"), Output::CaptureAll))
        );
        assert!(host.printed().contains(
            &"[gate] Catch clauses: 2 changed script(s) under tools/ or ops/ parsed by PowerShell (crates\\hbs_gate\\catch-clauses.ps1)".to_string()
        ));
    }

    #[test]
    fn full_counts_every_script() {
        let host = tree(&[("ops/a.ps1", b"ok\n"), ("tools/b.ps1", b"ok\n")], &[]).answer(
            &format!("{PS} ops/a.ps1 tools/b.ps1"),
            0,
            "checked\t2\n",
        );
        assert!(check(&host, None).is_ok());
        assert!(host.printed().contains(
            &"[gate] Catch clauses: 2 script(s) under tools/ or ops/ parsed by PowerShell (crates\\hbs_gate\\catch-clauses.ps1)".to_string()
        ));
    }

    #[test]
    fn without_a_changed_script_powershell_does_not_start() {
        let host = tree(&[("tools/old.ps1", b"ok\n")], &[]);
        assert!(check(&host, Some(&["docs/x.md"])).is_ok());
        assert!(
            !host
                .calls
                .borrow()
                .iter()
                .any(|call| call.name == "powershell")
        );
        assert_eq!(
            host.printed()[0],
            "[gate] Catch clauses: no changed .ps1 file under tools/ or ops/; PowerShell's parser is not needed"
        );
    }

    #[test]
    fn where_powershell_does_not_run_the_stage_fails_and_says_why() {
        let refused = tree(&[("tools/x.ps1", b"ok\n")], &[]).answer_err(
            &format!("{PS} tools/x.ps1"),
            1,
            "",
            "File X:\\repo\\crates\\hbs_gate\\catch-clauses.ps1 cannot be loaded. The file is not digitally signed.\r\n",
        );
        let failure = failure(&refused, Some(&["tools/x.ps1"]));
        assert_eq!(
            failure,
            Failure::listed(
                vec!["tools/x.ps1: the catch clauses of 1 script(s) are not counted: powershell.exe ended with exit 1: File X:\\repo\\crates\\hbs_gate\\catch-clauses.ps1 cannot be loaded. The file is not digitally signed.".to_string()],
                "1 source format problem(s) (listed above); the catch clause rule needs PowerShell's parser: run the gate on a PC where PowerShell runs scripts (ADR 0069, decision 7)"
            )
        );
        let absent = tree(&[("tools/x.ps1", b"ok\n")], &[]).absent(&format!("{PS} tools/x.ps1"));
        assert_eq!(
            failure_detail(&absent),
            "tools/x.ps1: the catch clauses of 1 script(s) are not counted: powershell.exe is not on PATH"
        );
        let silent =
            tree(&[("tools/x.ps1", b"ok\n")], &[]).answer(&format!("{PS} tools/x.ps1"), 0, "");
        assert_eq!(
            failure_detail(&silent),
            "tools/x.ps1: the catch clauses of 1 script(s) are not counted: its output did not end with the line that says it read all 1 script(s)"
        );
        let stray = tree(&[("tools/x.ps1", b"ok\n")], &[]).answer(
            &format!("{PS} tools/x.ps1"),
            0,
            "problem\t3\tx\nchecked\t1\n",
        );
        assert_eq!(
            failure_detail(&stray),
            "tools/x.ps1: the catch clauses of 1 script(s) are not counted: it printed a line it may not: problem\t3\tx"
        );
    }

    fn failure_detail(host: &Scripted) -> String {
        failure(host, Some(&["tools/x.ps1"])).details.join(" | ")
    }

    #[test]
    fn many_scripts_are_named_three_and_counted() {
        let paths: Vec<String> = (0..5).map(|n| format!("tools/s{n}.ps1")).collect();
        let shown: Vec<&String> = paths.iter().collect();
        assert_eq!(
            some_paths(&shown),
            "tools/s0.ps1, tools/s1.ps1, tools/s2.ps1, and 2 more"
        );
    }

    #[test]
    fn rustfmt_fails() {
        let host = Scripted::default().answer(LS, 0, "").answer(
            FMT,
            1,
            "Diff in X:\\tree\\a.rs at line 1:\n",
        );
        assert_eq!(
            failure(&host, Some(&[])),
            Failure::new("cargo fmt failed (exit 1)")
        );
        assert_eq!(
            host.printed()[1..],
            [
                "> cargo fmt --all -- --check",
                "Diff in X:\\tree\\a.rs at line 1:"
            ]
        );
    }
}
