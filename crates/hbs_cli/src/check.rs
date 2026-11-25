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

use std::io::Write;

use crate::command::{CheckRequest, PlanRequest};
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
    fn of(findings: bool) -> CheckCode {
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
    let loaded = loader::load(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &request.dut,
            out: None,
        },
        install,
        err,
    )?;
    let refused = preflight_refused(&loaded, err);
    let mut lines = Lines { out, failed: false };
    if loaded.plan.tests().is_empty() {
        // A file without tests checks nothing: that is said, not shown as a clean check
        // (FR-VER-14, ux 3).
        let stage = crate::presentation::label("Static check", STAGE);
        let line = crate::console_format!(
            "[{stage}] No tests checked\n",
            "[{stage}] 검사한 테스트 없음\n"
        );
        lines.write(line.as_bytes(), err);
    }
    for test in loaded.plan.tests() {
        if let Some(reason) = test.skip {
            let stage = crate::presentation::label("Static check", STAGE);
            let line = crate::console_format!(
                "[{stage}] Skipped ({}): {}\n",
                "[{stage}] 건너뜀({}): {}\n",
                output::skipped(reason),
                test.title
            );
            lines.write(line.as_bytes(), err);
        }
    }
    lines.flush(err);
    let pinned = pinned_pack_problems(&loaded);
    Ok(CheckCode::of(loaded.findings || refused || pinned))
}

/// GEN-V-13: whether a registry problem names a pack the project file pins (`[pack]`): a
/// problem of its files (a type file, a descriptor, a command file), of its pin or its
/// places, of its types, commands or units. The problem lines are written already (20.9);
/// `hbs check` counts these, so a change that breaks the project's own pack does not read as
/// a clean check. A problem of a pack the project does not pin stays uncounted (20.5 item 4).
fn pinned_pack_problems(loaded: &Loaded) -> bool {
    use hbs_catalog::RegistryProblem;
    use hbs_schema::UnitProblem;
    let pinned = &loaded.inputs.pinned_packs;
    let is_pinned = |pack: &str| pinned.iter().any(|pin| pin.as_str() == pack);
    loaded
        .inputs
        .snapshot
        .registry
        .problems()
        .iter()
        .any(|problem| match problem {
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
                UnitProblem::SymbolTaken { packs, .. }
                | UnitProblem::DimensionTaken { packs, .. } => {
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
    let loaded = loader::load(
        &Request {
            tests: Tests::One(&request.test),
            dut: &request.dut,
            out: None,
        },
        install,
        err,
    )?;
    let refused = preflight_refused(&loaded, err);
    let mut lines = Lines { out, failed: false };
    lines.write(hbs_plan::render(&loaded.plan).as_bytes(), err);
    lines.flush(err);
    Ok(CheckCode::of(loaded.findings || refused))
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
fn preflight_refused(loaded: &Loaded, err: &mut dyn Write) -> bool {
    let refusals = hbs_plan::identity_refusals(
        &loaded.plan,
        &loaded.inputs.snapshot.registry,
        &loaded.inputs.profile,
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
