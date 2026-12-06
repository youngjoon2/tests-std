//! The stage `inputs`: the arguments, the tree (`-Tree`, the top-level folder of a git working
//! tree), and in core mode the scope file, its base (a commit, an ancestor of HEAD) and the
//! changed paths since the base: committed, in the index, in the working tree and untracked. The
//! checks, their order and their messages are those of tools\gate.ps1 before E-1.

use std::path::{Path, PathBuf};

use crate::args::{self, Mode, Run};
use crate::gate::Failure;
use crate::host::{Entry, Host, Output, Program, RunError};
use crate::scope::{self, Scope, ScopeError};

/// What the later stages read from this one.
#[derive(Debug)]
pub struct Inputs {
    pub run: Run,
    /// The tree, a full path without a separator at its end.
    pub tree: PathBuf,
    /// Core mode: the scope file.
    pub scope: Option<Scope>,
    /// Core mode: every changed path since the base, once, in ordinal order.
    pub changed: Vec<String>,
    /// Where tools\gate.ps1 reads the values of the stages here.
    pub handoff: Option<PathBuf>,
}

impl Inputs {
    pub fn mode(&self) -> Mode {
        self.run.mode()
    }
}

/// A path given on the command line, taken from `cwd` when relative, as an absolute path.
fn full_path(cwd: &Path, given: &str) -> Result<PathBuf, String> {
    std::path::absolute(cwd.join(given))
        .map_err(|error| format!("'{given}' is not a path of this PC: {error}"))
}

/// A path as the gate prints and compares it: without separators at its end.
fn trimmed(path: &Path) -> String {
    path.display()
        .to_string()
        .trim_end_matches(['\\', '/'])
        .to_string()
}

/// Two paths compared as Windows compares names: letter case ignored.
fn same_path(left: &str, right: &str) -> bool {
    let fold = |text: &str| -> Vec<char> { text.chars().flat_map(char::to_uppercase).collect() };
    fold(left) == fold(right)
}

/// Orders paths by their UTF-16 code units, as tools\gate.ps1 sorts them (`StringComparer.Ordinal`).
pub fn sort_ordinal(paths: &mut Vec<String>) {
    paths.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    paths.dedup();
}

/// A git command in the tree, its arguments as the messages write them.
fn git(tree: &Path, arguments: &[&str], output: Output) -> Program {
    Program::new("git", tree, output)
        .arg("-C")
        .arg(tree.as_os_str())
        .args(arguments.iter().copied())
}

/// The standard output of a git command in the tree, or why there is none.
pub fn read_git(tree: &Path, arguments: &[&str], host: &dyn Host) -> Result<Vec<u8>, Failure> {
    let shown = arguments.join(" ");
    match host.run(&git(tree, arguments, Output::Capture)) {
        Ok(ran) if ran.succeeded() => Ok(ran.stdout),
        Ok(ran) => Err(Failure::new(format!(
            "git {shown} failed (exit {})",
            ran.exit()
        ))),
        Err(error) => Err(Failure::new(format!(
            "git {shown} did not start: {}",
            not_started(&error)
        ))),
    }
}

/// Whether a git command in the tree ends with exit code 0 (its output is not kept).
fn git_succeeds(tree: &Path, arguments: &[&str], host: &dyn Host) -> Result<bool, Failure> {
    match host.run(&git(tree, arguments, Output::Quiet)) {
        Ok(ran) => Ok(ran.succeeded()),
        Err(error) => Err(Failure::new(format!(
            "git {} did not start: {}",
            arguments.join(" "),
            not_started(&error)
        ))),
    }
}

pub fn not_started(error: &RunError) -> String {
    match error {
        RunError::NotFound => "it is not on PATH".to_string(),
        RunError::Other(reason) => reason.clone(),
    }
}

/// The paths of a git command with `-z`: NUL-separated UTF-8.
pub fn git_paths(tree: &Path, arguments: &[&str], host: &dyn Host) -> Result<Vec<String>, Failure> {
    let bytes = read_git(tree, arguments, host)?;
    let text = String::from_utf8(bytes).map_err(|_| {
        Failure::new(format!(
            "git {} printed a path that is not UTF-8",
            arguments.join(" ")
        ))
    })?;
    Ok(text
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

/// The handoff file that `-Handoff` names, as tools\gate.ps1 names it: a file
/// `target\hbs-gate\handoff-<number>.txt` of this gate's own tree that does not exist yet. The
/// gate writes no other file, and never one that is there.
fn handoff_path(cwd: &Path, repo: &Path, given: &str, host: &dyn Host) -> Result<PathBuf, Failure> {
    let path =
        full_path(cwd, given).map_err(|reason| Failure::new(format!("-Handoff {reason}")))?;
    let folder = repo.join("target").join("hbs-gate");
    let named = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("handoff-"))
        .and_then(|name| name.strip_suffix(".txt"))
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    let placed = path
        .parent()
        .is_some_and(|parent| same_path(&trimmed(parent), &trimmed(&folder)));
    if !named || !placed {
        return Err(Failure::new(format!(
            "-Handoff is tools\\gate.ps1's: a file {}\\handoff-<number>.txt; got {}",
            folder.display(),
            path.display()
        )));
    }
    if host.entry(&path) != Entry::Missing {
        return Err(Failure::new(format!(
            "-Handoff names a file that is there already: {}; the gate writes only a new one",
            path.display()
        )));
    }
    Ok(path)
}

pub fn run(
    raw: &[std::ffi::OsString],
    cwd: &Path,
    repo: &Path,
    host: &dyn Host,
) -> Result<Inputs, Failure> {
    let arguments = args::parse(raw).map_err(Failure::new)?;
    let handoff = match &arguments.handoff {
        Some(given) => Some(handoff_path(cwd, repo, given, host)?),
        None => None,
    };
    match host.run(&Program::new("git", cwd, Output::Quiet).arg("--version")) {
        Ok(_) => {}
        Err(RunError::NotFound) => return Err(Failure::new("git is not on PATH.")),
        Err(RunError::Other(reason)) => {
            return Err(Failure::new(format!("git did not start: {reason}")));
        }
    }
    let given = full_path(cwd, arguments.tree.as_deref().unwrap_or("."))
        .map_err(|reason| Failure::new(format!("-Tree {reason}")))?;
    if host.entry(&given) != Entry::Folder {
        return Err(Failure::new(format!(
            "-Tree names no folder: {}",
            given.display()
        )));
    }
    let shown_tree = trimmed(&given);
    let tree = PathBuf::from(&shown_tree);
    let top = read_git(&tree, &["rev-parse", "--show-toplevel"], host)?;
    let top = String::from_utf8_lossy(&top)
        .trim_end_matches(['\r', '\n'])
        .to_string();
    let is_top = !top.is_empty()
        && matches!(std::path::absolute(Path::new(&top)), Ok(full) if same_path(&trimmed(&full), &shown_tree));
    if !is_top {
        return Err(Failure::new(format!(
            "-Tree must be the top-level folder of a git working tree; got {shown_tree} (top level: {top})."
        )));
    }
    let mut inputs = Inputs {
        run: arguments.run,
        tree,
        scope: None,
        changed: Vec::new(),
        handoff,
    };
    match &inputs.run {
        Run::Core { scope } => {
            let path =
                full_path(cwd, scope).map_err(|reason| Failure::new(format!("-Scope {reason}")))?;
            let scope = read_scope(&path, host)?;
            let base = scope.base.clone();
            if !git_succeeds(
                &inputs.tree,
                &["cat-file", "-e", &format!("{base}^{{commit}}")],
                host,
            )? {
                return Err(Failure::new(format!(
                    "Scope base {base} is not a commit in this repository."
                )));
            }
            if !git_succeeds(
                &inputs.tree,
                &["merge-base", "--is-ancestor", &base, "HEAD"],
                host,
            )? {
                return Err(Failure::new(format!(
                    "Scope base {base} is not an ancestor of HEAD."
                )));
            }
            let mut changed = Vec::new();
            for arguments in [
                &[
                    "diff",
                    "--name-only",
                    "--no-renames",
                    "-z",
                    &base,
                    "HEAD",
                    "--",
                ][..],
                &[
                    "diff",
                    "--name-only",
                    "--no-renames",
                    "-z",
                    "--cached",
                    "--",
                ],
                &["diff", "--name-only", "--no-renames", "-z", "--"],
                &["ls-files", "--others", "--exclude-standard", "-z"],
            ] {
                changed.extend(git_paths(&inputs.tree, arguments, host)?);
            }
            sort_ordinal(&mut changed);
            host.line(&format!(
                "[gate] mode=core tree={shown_tree} scope={} base={base}; {} changed path(s)",
                path.display(),
                changed.len()
            ));
            inputs.scope = Some(scope);
            inputs.changed = changed;
        }
        Run::Full { stage_end } => {
            let shown = if *stage_end { " stage-end" } else { "" };
            host.line(&format!("[gate] mode=full{shown} tree={shown_tree}"));
        }
    }
    host.line(&format!(
        "[gate] policy from {}",
        repo.join("tools").display()
    ));
    Ok(inputs)
}

/// The scope file at `path`, or its errors as details of the failure.
fn read_scope(path: &Path, host: &dyn Host) -> Result<Scope, Failure> {
    let bytes = host.read(path).map_err(|error| {
        Failure::new(format!(
            "Cannot read the scope file {}: {error}",
            path.display()
        ))
    })?;
    match scope::parse(&bytes) {
        Ok(scope) => Ok(scope),
        Err(ScopeError::NotUtf8) => Err(Failure::new(format!(
            "Scope file is not valid UTF-8: {}",
            path.display()
        ))),
        Err(ScopeError::Entries(errors)) => {
            let reason = format!(
                "Scope file has {} error(s) (listed above): {}",
                errors.len(),
                path.display()
            );
            Err(Failure::listed(errors, reason))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scripted::Scripted;
    use std::ffi::OsString;

    const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

    fn host() -> Scripted {
        Scripted::default()
            .folder("X:\\tree")
            .folder("X:\\tree\\sub")
            .answer("git --version", 0, "git version 2.50.0\n")
            .answer("git -C X:\\tree rev-parse --show-toplevel", 0, "X:/tree\n")
    }

    fn core(host: Scripted) -> Scripted {
        host.file(
            "X:\\tree\\s.txt",
            format!("base {BASE}\npath crates/**\n").as_bytes(),
        )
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
    }

    fn changes(
        host: Scripted,
        committed: &str,
        cached: &str,
        worked: &str,
        untracked: &str,
    ) -> Scripted {
        host.answer(
            &format!("git -C X:\\tree diff --name-only --no-renames -z {BASE} HEAD --"),
            0,
            committed,
        )
        .answer(
            "git -C X:\\tree diff --name-only --no-renames -z --cached --",
            0,
            cached,
        )
        .answer(
            "git -C X:\\tree diff --name-only --no-renames -z --",
            0,
            worked,
        )
        .answer(
            "git -C X:\\tree ls-files --others --exclude-standard -z",
            0,
            untracked,
        )
    }

    fn inputs(arguments: &[&str], host: &Scripted) -> Result<Inputs, Failure> {
        let raw: Vec<OsString> = arguments.iter().map(OsString::from).collect();
        run(&raw, Path::new("X:\\tree"), Path::new("X:\\repo"), host)
    }

    fn reason(result: Result<Inputs, Failure>) -> String {
        match result {
            Ok(inputs) => panic!("expected a failure, got {inputs:?}"),
            Err(failure) => failure.reason,
        }
    }

    #[test]
    fn the_changed_paths_of_four_sources_once_in_ordinal_order() {
        let host = changes(
            core(host()),
            "b.rs\0a/x.rs\0",
            "a/x.rs\0",
            "B.rs\0",
            "\u{FB01}.md\0\u{1F600}.md\0",
        );
        let inputs = match inputs(&["-Mode", "core", "-Scope", "s.txt"], &host) {
            Ok(inputs) => inputs,
            Err(failure) => panic!("{failure:?}"),
        };
        // UTF-16 order: the surrogate pair of U+1F600 (D83D) comes before U+FB01.
        assert_eq!(
            inputs.changed,
            ["B.rs", "a/x.rs", "b.rs", "\u{1F600}.md", "\u{FB01}.md"]
        );
        assert_eq!(
            host.printed(),
            [
                format!(
                    "[gate] mode=core tree=X:\\tree scope=X:\\tree\\s.txt base={BASE}; 5 changed path(s)"
                ),
                "[gate] policy from X:\\repo\\tools".to_string(),
            ]
        );
        assert!(
            host.calls
                .borrow()
                .iter()
                .all(|call| call.dir == Path::new("X:\\tree"))
        );
    }

    #[test]
    fn git_missing() {
        let host = Scripted::default().absent("git --version");
        assert_eq!(
            reason(inputs(&["-Mode", "full"], &host)),
            "git is not on PATH."
        );
    }

    #[test]
    fn a_tree_that_is_no_folder_and_one_that_is_not_the_top_level() {
        assert_eq!(
            reason(inputs(&["-Mode", "full", "-Tree", "absent"], &host())),
            "-Tree names no folder: X:\\tree\\absent"
        );
        let host = host().answer(
            "git -C X:\\tree\\sub rev-parse --show-toplevel",
            0,
            "X:/tree\n",
        );
        assert_eq!(
            reason(inputs(&["-Mode", "full", "-Tree", "sub\\"], &host)),
            "-Tree must be the top-level folder of a git working tree; got X:\\tree\\sub (top level: X:/tree)."
        );
    }

    #[test]
    fn the_top_level_is_compared_without_letter_case() {
        let host = Scripted::default()
            .folder("X:\\Tree")
            .answer("git --version", 0, "")
            .answer("git -C X:\\Tree rev-parse --show-toplevel", 0, "x:/tree\n");
        let result = inputs(&["-Mode", "full", "-Tree", "X:\\Tree"], &host);
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(host.printed()[0], "[gate] mode=full tree=X:\\Tree");
    }

    #[test]
    fn not_a_repository() {
        let host = Scripted::default()
            .folder("X:\\tree")
            .answer("git --version", 0, "")
            .answer("git -C X:\\tree rev-parse --show-toplevel", 128, "");
        assert_eq!(
            reason(inputs(&["-Mode", "full"], &host)),
            "git rev-parse --show-toplevel failed (exit 128)"
        );
    }

    #[test]
    fn scope_errors_are_details() {
        let host = host().file("X:\\tree\\s.txt", b"bass x\n");
        match inputs(&["-Mode", "core", "-Scope", "s.txt"], &host) {
            Err(failure) => {
                assert_eq!(
                    failure.details,
                    [
                        "scope line 1: unknown keyword 'bass'; expected base, path, protected or crate",
                        "scope has no base entry; exactly one \"base <40-hex commit>\" is required",
                        "scope authorizes no paths (no path or protected entry)",
                    ]
                );
                assert_eq!(
                    failure.reason,
                    "Scope file has 3 error(s) (listed above): X:\\tree\\s.txt"
                );
            }
            Ok(inputs) => panic!("{inputs:?}"),
        }
    }

    #[test]
    fn a_scope_file_that_cannot_be_read_or_is_not_utf8() {
        assert_eq!(
            reason(inputs(
                &["-Mode", "core", "-Scope", "X:\\absent.txt"],
                &host()
            )),
            "Cannot read the scope file X:\\absent.txt: no such file in the script"
        );
        let host = host().file("X:\\tree\\s.txt", &[0x62, 0xFF]);
        assert_eq!(
            reason(inputs(&["-Mode", "core", "-Scope", "s.txt"], &host)),
            "Scope file is not valid UTF-8: X:\\tree\\s.txt"
        );
    }

    #[test]
    fn a_base_that_is_no_commit_or_no_ancestor() {
        let unknown = host()
            .file(
                "X:\\tree\\s.txt",
                format!("base {BASE}\npath a\n").as_bytes(),
            )
            .answer(
                &format!("git -C X:\\tree cat-file -e {BASE}^{{commit}}"),
                128,
                "",
            );
        assert_eq!(
            reason(inputs(&["-Mode", "core", "-Scope", "s.txt"], &unknown)),
            format!("Scope base {BASE} is not a commit in this repository.")
        );
        let aside = host()
            .file(
                "X:\\tree\\s.txt",
                format!("base {BASE}\npath a\n").as_bytes(),
            )
            .answer(
                &format!("git -C X:\\tree cat-file -e {BASE}^{{commit}}"),
                0,
                "",
            )
            .answer(
                &format!("git -C X:\\tree merge-base --is-ancestor {BASE} HEAD"),
                1,
                "",
            );
        assert_eq!(
            reason(inputs(&["-Mode", "core", "-Scope", "s.txt"], &aside)),
            format!("Scope base {BASE} is not an ancestor of HEAD.")
        );
    }

    #[test]
    fn a_git_command_that_fails_names_itself() {
        let host = core(host()).answer(
            &format!("git -C X:\\tree diff --name-only --no-renames -z {BASE} HEAD --"),
            129,
            "",
        );
        assert_eq!(
            reason(inputs(&["-Mode", "core", "-Scope", "s.txt"], &host)),
            format!("git diff --name-only --no-renames -z {BASE} HEAD -- failed (exit 129)")
        );
    }

    #[test]
    fn the_handoff_file_is_a_new_one_of_the_gates_own_place() {
        let host = host();
        let given = "X:\\Repo\\target\\hbs-gate\\handoff-4711.txt";
        match inputs(&["-Mode", "full", "-Handoff", given], &host) {
            Ok(inputs) => assert_eq!(inputs.handoff, Some(PathBuf::from(given))),
            Err(failure) => panic!("{failure:?}"),
        }
        let refused = |given: &str| {
            format!(
                "-Handoff is tools\\gate.ps1's: a file X:\\repo\\target\\hbs-gate\\handoff-<number>.txt; got {given}"
            )
        };
        for given in [
            "X:\\tree\\target\\hbs-gate\\handoff-1.txt",
            "X:\\repo\\target\\hbs-gate\\handoff-.txt",
            "X:\\repo\\target\\hbs-gate\\handoff-1x.txt",
            "X:\\repo\\target\\hbs-gate\\sub\\handoff-1.txt",
            "X:\\repo\\Cargo.toml",
        ] {
            assert_eq!(
                reason(inputs(&["-Mode", "full", "-Handoff", given], &host)),
                refused(given)
            );
        }
        assert_eq!(
            reason(inputs(
                &[
                    "-Mode",
                    "full",
                    "-Handoff",
                    "target\\hbs-gate\\handoff-1.txt"
                ],
                &host
            )),
            refused("X:\\tree\\target\\hbs-gate\\handoff-1.txt")
        );
        // A file that is there is never written over; nothing else runs before the refusal.
        let there = Scripted::default().file("X:\\repo\\target\\hbs-gate\\handoff-9.txt", b"x");
        assert_eq!(
            reason(inputs(
                &[
                    "-Mode",
                    "full",
                    "-Handoff",
                    "X:\\repo\\target\\hbs-gate\\handoff-9.txt"
                ],
                &there
            )),
            "-Handoff names a file that is there already: X:\\repo\\target\\hbs-gate\\handoff-9.txt; the gate writes only a new one"
        );
        assert!(there.calls.borrow().is_empty());
    }
}
