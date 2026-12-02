//! `hbs check` and `hbs plan` (contract 50, `hbs_cli.md` 20.5 and 20.6).
//!
//! Both load with the loader of 20.4 (steps A0 to A10), which writes every diagnostic of the
//! files it read and every registry problem line to the error stream, and neither starts a
//! simulator, runs an engine or writes a file. Both then write the line of each refusal of
//! preflight about the profile's `[identify]` (`hbs_plan::identity_refusals`, 20.5 item 2) and
//! about the roles and the twin names the simulation model names (`hbs_plan::model_refusals`,
//! FR-VER-4; `hbs_plan::model_name_refusals`, FX-MRG request 2): the run would be refused
//! before anything is opened, so the check does not read as clean.
//! `check` then names on the output every test the plan skips with the given profile, under
//! the stage label `정적 검사`; `plan` writes the plan text (`hbs_plan::render`). A load error is
//! a [`CliError`] whose message the loader wrote.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use hbs_files::{FileKind, InputClass, kind_of, parse_toml, profile_name_of, read_input_limited};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, TreeEntry, TreeKind,
};
use hbs_text::TextDocument;

use crate::command::{CheckRequest, PlanRequest, SuitePlanRequest};
use crate::error::CliError;
use crate::install::Install;
use crate::load_text;
use crate::loader::{self, Loaded, Request, Tests};
use crate::output;
use crate::text::{self, say};

/// The stage label of `hbs check` (plan 3.2, `spec/ux.md` 3). A check is not a run, so no
/// verdict word follows it.
const STAGE: &str = "정적 검사";

/// The exit code of `hbs check` and `hbs plan` when they finish (`hbs_cli.md` 20.5): no
/// diagnostic of severity `error` or `unresolved` in the checked files and no refusal of
/// preflight about the profile's `[identify]` or the roles of its model, or some. A load error
/// is a [`CliError`], whose exit code is 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckCode {
    Clean = 0,
    Findings = 1,
}

impl CheckCode {
    /// The code of a load whose written diagnostics hold an error or an unresolved line, or
    /// that a refusal of preflight follows, or not. The registry problem lines are not counted
    /// (`hbs_cli.md` 20.5 item 4).
    pub(crate) fn of(findings: bool) -> CheckCode {
        if findings {
            CheckCode::Findings
        } else {
            CheckCode::Clean
        }
    }
}

/// `hbs check` (`hbs_cli.md` 20.5): loads the test files, in the order given, and the profile
/// as `hbs run` does (20.4 A0 to A10, `build_run`), writes every diagnostic and registry problem
/// line to `err`, then the line of each refusal of preflight about the profile's `[identify]`
/// and the roles of its model ([`preflight_refused`]), and one line `[정적 검사] 건너뜀(<이유>): <제목>` on `out` for each
/// test the plan skips with that profile, in plan order: a test that was not checked against
/// the profile does not read as a clean check. A plan without tests is the one line
/// `[정적 검사] 검사한 테스트 없음` instead. Nothing else is written to `out`.
///
/// When `out` cannot be written, the `Output` line of 8.5 goes to `err` once, no later line is
/// tried, and the code stays the one of the check.
pub fn check(
    request: &CheckRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    check_one(request, install, out, err, false).map(|checked| checked.code)
}

/// What one `hbs check` found, for the summary of the checks of several profiles (`hbs_cli.md`
/// 20.5.3): its code, the number of tests of the plan, and how many the plan skips with each
/// reason, as the skipped-test lines say the reason, in the order the reasons first come.
#[derive(Debug)]
pub(crate) struct Checked {
    pub(crate) code: CheckCode,
    pub(crate) tests: usize,
    pub(crate) skipped: Vec<(String, usize)>,
}

/// [`check`] of one request. `marked`: the check is one of several profiles' (judgment D-28),
/// and its output begins with the line `[정적 검사] DUT 프로필: <이름>` that names the profile
/// it checked, as the result lines of a run begin (7.1, row 0), once the profile is loaded.
pub(crate) fn check_one(
    request: &CheckRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
    marked: bool,
) -> Result<Checked, CliError> {
    let loaded = loader::load(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &request.dut,
            selection: &request.selection,
            out: None,
            suite: request.suite.as_ref(),
        },
        install,
        err,
    )?;
    bench_profiles(&loaded, err);
    let refused = preflight_refused(&loaded, &request.selection, err);
    let stage = crate::presentation::label("Static check", STAGE);
    let mut lines = Lines { out, failed: false };
    if marked {
        let line = crate::console_format!(
            "[{stage}] DUT profile: {}\n",
            "[{stage}] DUT 프로필: {}\n",
            loaded.inputs.profile.name.as_str()
        );
        lines.write(line.as_bytes(), err);
    }
    if loaded.plan.tests().is_empty() {
        // A file without tests checks nothing: that is said, not shown as a clean check
        // (FR-VER-14, ux 3).
        let line = crate::console_format!(
            "[{stage}] No tests checked\n",
            "[{stage}] 검사한 테스트 없음\n"
        );
        lines.write(line.as_bytes(), err);
    }
    let mut skipped: Vec<(String, usize)> = Vec::new();
    for test in loaded.plan.tests() {
        if let Some(reason) = test.skip {
            let word =
                crate::console_format!("Skipped ({})", "건너뜀({})", output::skipped(reason));
            let line = format!("[{stage}] {word}: {}\n", test.title);
            lines.write(line.as_bytes(), err);
            match skipped.iter_mut().find(|(known, _)| *known == word) {
                Some((_, count)) => *count += 1,
                None => skipped.push((word, 1)),
            }
        }
    }
    lines.flush(err);
    let pinned = pinned_pack_problems(
        &loaded.inputs.snapshot.registry,
        &loaded.inputs.pinned_packs,
    );
    Ok(Checked {
        code: CheckCode::of(loaded.findings || refused || pinned),
        tests: loaded.plan.tests().len(),
        skipped,
    })
}

/// GEN-V-13: whether a registry problem names a pack the project file pins (`[pack]`, `pinned`):
/// a problem of its files (a type file, a descriptor, a command file), of its pin or its
/// places, of its types, commands or units. The problem lines are written already (20.9);
/// `hbs check` counts these, so a change that breaks the project's own pack does not read as
/// a clean check. A problem of a pack the project does not pin stays uncounted (20.5 item 4).
pub(crate) fn pinned_pack_problems(
    registry: &hbs_catalog::Registry,
    pinned: &[hbs_schema::TypeName],
) -> bool {
    use hbs_catalog::RegistryProblem;
    use hbs_schema::UnitProblem;
    let is_pinned = |pack: &str| pinned.iter().any(|pin| pin.as_str() == pack);
    registry.problems().iter().any(|problem| match problem {
        // The folder of a pack is its id, then its version in the user place.
        RegistryProblem::Pack { folder, .. } => {
            folder.split(['/', '\\']).next().is_some_and(is_pinned)
        }
        RegistryProblem::PackConflict { id, .. }
        | RegistryProblem::PackPinUnsatisfied { id, .. }
        | RegistryProblem::PackPinAmbiguous { id, .. } => is_pinned(id.as_str()),
        RegistryProblem::TwinNoneOutsideProduct { pack, .. }
        | RegistryProblem::ReleaseUnfit { pack, .. }
        | RegistryProblem::GroupNotDefinedOnce { pack, .. } => is_pinned(pack.as_str()),
        RegistryProblem::DuplicateType { packs, .. }
        | RegistryProblem::DuplicateCommand { packs, .. } => {
            packs.iter().any(|pack| is_pinned(pack.as_str()))
        }
        RegistryProblem::Unit(problem) => match problem {
            UnitProblem::SymbolInvalid { pack, .. }
            | UnitProblem::FactorNotPositive { pack, .. }
            | UnitProblem::DimensionUnknown { pack, .. }
            | UnitProblem::BaseMissing { pack, .. } => is_pinned(pack.as_str()),
            UnitProblem::SymbolTaken { packs, .. } | UnitProblem::DimensionTaken { packs, .. } => {
                packs.iter().any(|pack| is_pinned(pack.as_str()))
            }
            _ => false,
        },
        _ => false,
    })
}

/// `hbs plan` (`hbs_cli.md` 20.6): loads the one test file and the profile as `hbs check` does
/// (`build`), writes the diagnostics and the refusals of preflight about `[identify]` and the
/// roles of the model to `err` in the same order, and writes the plan text (`hbs-plan 1`) to `out` byte for byte, also when
/// an error diagnostic makes the plan not runnable: the text says what was planned. The code is
/// the one of `hbs check`.
///
/// When `out` cannot be written, the `Output` line of 8.5 goes to `err` once and the code stays
/// the one of the plan, as for `hbs check`.
pub fn plan(
    request: &PlanRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    plan_of(
        &Request {
            tests: Tests::One(&request.test),
            dut: &request.dut,
            selection: &request.selection,
            out: None,
            suite: None,
        },
        install,
        out,
        err,
    )
}

/// `hbs plan --suite` (ADR 0058, `hbs_cli.md` 「실행 묶음」): [`plan`] of the suite's plan, its
/// entries' files loaded in entry order with the suite file, each entry selecting its file's
/// tests. The plan text holds the suite's block (`hbs_plan.md` 5).
pub fn plan_suite(
    request: &SuitePlanRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    plan_of(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &request.dut,
            selection: &hbs_plan::Selection::default(),
            out: None,
            suite: Some(&request.suite),
        },
        install,
        out,
        err,
    )
}

/// The load of `request`, its refusals of preflight and its plan text: [`plan`] and
/// [`plan_suite`].
fn plan_of(
    request: &Request<'_>,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let loaded = loader::load(request, install, err)?;
    let refused = preflight_refused(&loaded, request.selection, err);
    let mut lines = Lines { out, failed: false };
    lines.write(hbs_plan::render(&loaded.plan).as_bytes(), err);
    lines.flush(err);
    // As `hbs check` counts them (20.5 item 4, 20.6; FX-DOC1 request 6f): a pinned pack's
    // problems are a finding of `plan` too.
    let pinned = pinned_pack_problems(
        &loaded.inputs.snapshot.registry,
        &loaded.inputs.pinned_packs,
    );
    Ok(CheckCode::of(loaded.findings || refused || pinned))
}

/// The refusals of preflight that need no target and no image fact, each on its line of 20.9:
///
/// - about the profile's `[identify]` of the loaded plan (`hbs: [사전 점검] identify-unbound:
///   identify.check[<n>]`): a condition that does not bind by the engine's rule while a line
///   makes a call the guard reads the identity before (`hbs_plan::identity_refusals`,
///   `hbs_plan.md` 6.2);
/// - then about the simulation model the profile names (FR-VER-4): each role the model names
///   that the profile does not have (`hbs_plan::model_refusals`, `model-role-unknown`), then
///   each name it gives a role's twin that the twin of the role's type does not have where the
///   model uses it (`hbs_plan::model_name_refusals`, `model-name-unknown`, FX-MRG request 2),
///   with the model file in its detail, since the names of a model carry no position.
///
/// `hbs run` refuses such a plan at preflight before the simulator starts; the check shows it,
/// and counts it. True when there is one.
fn preflight_refused(
    loaded: &Loaded,
    selection: &hbs_plan::Selection,
    err: &mut dyn Write,
) -> bool {
    let refusals = hbs_plan::identity_refusals(
        &loaded.plan,
        &loaded.inputs.snapshot.registry,
        &loaded.inputs.profile,
        selection,
    );
    for refusal in &refusals {
        say(
            err,
            &load_text::refusal(refusal.kind, &refusal.subject, None),
        );
    }
    let mut refused = !refusals.is_empty();
    if let Some((file, model)) = &loaded.inputs.model {
        let path = file.path.display();
        let detail = crate::console_format!(
            "named in the model {path}; the DUT profile has no such role",
            "모델 {path}에 쓰였으나 DUT 프로필에 없는 역할"
        );
        for refusal in hbs_plan::model_refusals(&loaded.inputs.profile, model) {
            say(
                err,
                &load_text::refusal(refusal.kind, &refusal.subject, Some(&detail)),
            );
            refused = true;
        }
        let detail = crate::console_format!(
            "named in the model {path}; the twin of the role's type has no such name there",
            "모델 {path}에 쓰였으나 그 역할 타입의 쌍둥이에 그 자리의 이름이 없다"
        );
        for refusal in hbs_plan::model_name_refusals(
            &loaded.inputs.profile,
            &loaded.inputs.snapshot.registry,
            model,
        ) {
            say(
                err,
                &load_text::refusal(refusal.kind, &refusal.subject, Some(&detail)),
            );
            refused = true;
        }
    }
    refused
}

/// The most entries the walk of a project folder lists for GEN-X-05, and the deepest folder it
/// enters: the bounds of the app's scan of a folder (`hbs_workspace` `ScanLimits::PRODUCT`), so
/// that both see the same project. Past either, the project's profiles are not known.
const PROJECT_ENTRIES_MAX: usize = 50_000;
const PROJECT_DEPTH_MAX: usize = 64;

/// The kind of the warning on a bench file's name of a DUT profile the project does not have:
/// the spelling the plan gives a `duts` name without a profile (`hbs_plan.md` 4.12), the same
/// fact (GEN-X-05, `hbs_workspace.md` 27.40.1 item 6).
pub(crate) const DUT_PROFILE_UNKNOWN: DiagnosticKind = DiagnosticKind("dut-profile-unknown");

/// GEN-X-05, the command line's share: on the error stream, a warning on each name of the `dut`
/// table of a bench file of the project (the key of `[dut.<name>.wiring]`) that no DUT profile of
/// the project has, as the app's bench file document says it (`hbs_workspace.md` 27.40.1 item
/// 6). The project's profiles are the `*.dut.toml` files under the project folder (A2), by
/// `profile_name_of`; its bench files the `*.bench.toml` files there. The walk lists what the
/// app's scan lists (no link, no folder named `.…`, `target` or `runs`). What is not known is
/// not looked at: no project, a folder that cannot be listed, a walk past its bounds, a bench
/// file that cannot be read or is not TOML (no "missing" is made up). A key that is no name is
/// the bench decoder's finding alone. Warnings: they do not count (20.5 item 4).
fn bench_profiles(loaded: &Loaded, err: &mut dyn Write) {
    let Some(folder) = &loaded.inputs.project else {
        return;
    };
    let Some(found) = project_files(folder) else {
        return;
    };
    for bench in &found.benches {
        let Ok(file) = read_input_limited(bench, None, InputClass::Bench.limits()) else {
            continue;
        };
        let (Ok(tree), Ok(document)) = (parse_toml(&file.bytes), TextDocument::parse(&file.bytes))
        else {
            continue;
        };
        for diagnostic in removed_profiles(&tree, &found) {
            say(
                err,
                &crate::diagnostic::line(bench, &document, &diagnostic, &[]),
            );
        }
    }
}

/// The warnings of GEN-X-05 on one bench file's TOML tree: one on each key of its `dut` table
/// (`[dut.<name>.wiring]`) that is a name and that no DUT profile of the project (`found`) has,
/// at the key (`hbs_cli.md` 20.5.1). A key that is no name is the bench decoder's finding alone.
pub(crate) fn removed_profiles(tree: &hbs_schema::Tree, found: &ProjectFiles) -> Vec<Diagnostic> {
    let Some(TreeEntry {
        value:
            hbs_schema::TreeValue {
                kind: TreeKind::Table(table),
                ..
            },
        ..
    }) = tree.root.get("dut")
    else {
        return Vec::new();
    };
    let mut warnings = Vec::new();
    for entry in &table.entries {
        if Name::new(&entry.key).is_none() || found.has_profile(&entry.key) {
            continue;
        }
        let profile = &entry.key;
        let words = hbs_schema::human_text!(
            "DUT profile {profile}: missing (there is no profile of this name in the project).",
            "DUT 프로필 `{profile}`이 없다(프로젝트에 이 이름의 프로필이 없다)."
        );
        warnings.push(Diagnostic {
            severity: Severity::Warning,
            layer: Layer::Binding,
            kind: DUT_PROFILE_UNKNOWN,
            range: entry.key_range,
            message: words.korean,
            translation: Some((
                hbs_schema::language::Language::English,
                words.english.into(),
            )),
            data: DiagnosticData::None,
        });
    }
    warnings
}

/// The DUT profiles and the bench files under a project folder: each profile by the name its
/// file name gives (`profile_name_of`) with its path, and each bench file, in the walk's order.
pub(crate) struct ProjectFiles {
    pub(crate) profiles: Vec<(String, PathBuf)>,
    pub(crate) benches: Vec<PathBuf>,
}

impl ProjectFiles {
    fn has_profile(&self, name: &str) -> bool {
        self.profiles.iter().any(|(known, _)| known == name)
    }
}

/// The walk of `folder` for [`bench_profiles`] and `hbs check --bench` (20.5.2), depth first,
/// children in name order: `None` when a folder cannot be listed or the walk passes its bounds.
pub(crate) fn project_files(folder: &Path) -> Option<ProjectFiles> {
    let mut found = ProjectFiles {
        profiles: Vec::new(),
        benches: Vec::new(),
    };
    let mut entries = 0usize;
    let mut stack: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    while let Some((at, depth)) = stack.pop() {
        let mut children: Vec<(PathBuf, fs::FileType)> = Vec::new();
        for entry in fs::read_dir(&at).ok()? {
            let entry = entry.ok()?;
            children.push((entry.path(), entry.file_type().ok()?));
        }
        children.sort_by(|left, right| left.0.cmp(&right.0));
        for (path, kind) in children {
            entries += 1;
            if entries > PROJECT_ENTRIES_MAX {
                return None;
            }
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                let name = path.file_name().map(|name| name.as_encoded_bytes());
                let left_out = name.is_some_and(|name| {
                    name.starts_with(b".") || name == b"target" || name == b"runs"
                });
                if left_out {
                    continue;
                }
                if depth + 1 > PROJECT_DEPTH_MAX {
                    return None;
                }
                stack.push((path, depth + 1));
                continue;
            }
            match kind_of(&path) {
                FileKind::DutProfile => {
                    if let Ok(name) = profile_name_of(&path) {
                        found.profiles.push((name, path));
                    }
                }
                FileKind::Bench => found.benches.push(path),
                _ => {}
            }
        }
    }
    found.benches.sort();
    found.profiles.sort_by(|left, right| left.1.cmp(&right.1));
    Some(found)
}

/// The output of a check or a plan: written until it fails once; that failure is said on the
/// error stream once (`hbs_cli.md` 8.5, `Output`), as `hbs fmt` says it (19.7 item 14).
struct Lines<'o, 'w> {
    out: &'o mut (dyn Write + 'w),
    failed: bool,
}

impl Lines<'_, '_> {
    fn write(&mut self, bytes: &[u8], err: &mut dyn Write) {
        if self.failed {
            return;
        }
        if let Err(error) = self.out.write_all(bytes) {
            self.fail(&error, err);
        }
    }

    /// A buffered output may fail only when it is flushed: that is the same failure.
    fn flush(&mut self, err: &mut dyn Write) {
        if self.failed {
            return;
        }
        if let Err(error) = self.out.flush() {
            self.fail(&error, err);
        }
    }

    fn fail(&mut self, error: &std::io::Error, err: &mut dyn Write) {
        self.failed = true;
        say(err, &text::output(&error.to_string()));
    }
}
