//! The plan IR: what the test files of a run become after binding, and the gate a plan passes
//! before it runs.
//!
//! The shapes and their invariants are in the description document
//! (`docs/interfaces/hbs_plan.md`, sections 2, 3 and 5). A [`Plan`] cannot be assembled or
//! changed outside this crate: its fields are private, and no public function takes plan parts
//! back.

use std::ops::Range;

use hbs_schema::{
    Diagnostic, Digest, EffectClass, Name, Severity, SkipReason, StepRef, StopOn, TypeId,
};
use hbs_script::OnFail;
use hbs_text::{ByteRange, LineId};

use crate::node::{Observation, Observer, PlanNode, PlanSlot, SlotId};
use crate::preflight::{ImageFact, Selection};

/// Where a plan part came from: a line of one of the document snapshots the plan was built
/// from.
///
/// Valid for that snapshot only. `file` is the index of the file in [`Plan::files`]. `range`
/// is the line's content without indentation and without a trailing comment, as the script
/// node of the line has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceMap {
    pub file: u32,
    pub line: LineId,
    pub range: ByteRange,
}

/// The deterministic lowering of the test files of a run: the files its parts come from, the
/// bound roles, one file scope per test file with its tests, the names a run fills in, and
/// every diagnostic of the scripts and of the binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    files: Vec<Digest>,
    profile: Option<Name>,
    roles: Vec<PlanRole>,
    scopes: Vec<FileScope>,
    tests: Vec<PlanTest>,
    slots: Vec<PlanSlot>,
    diagnostics: Vec<Diagnostic>,
    foreign: Vec<(u32, Diagnostic)>,
    suite: Option<SuiteScope>,
    /// The starts of the streams that declare `max_rate` (contract change P3-C1): what the
    /// estimate of `capture-lines-exceeded` reads.
    captures: Vec<Capture>,
    /// What binds the lines a running test asks for (ADR 0076); `None` for a plan whose lines
    /// are its test files'.
    pub(crate) driven: Option<crate::program::live::Driven>,
}

/// The start of a stream that declares `max_rate`: its handle, the rate, and where its handle
/// name is written (the input file and the range), for the capture estimate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Capture {
    pub(crate) slot: SlotId,
    pub(crate) max_rate: hbs_schema::Quantity,
    pub(crate) file: usize,
    pub(crate) handle: hbs_text::ByteRange,
}

/// Everything a plan holds, for the constructors inside the crate.
pub(crate) struct PlanParts {
    pub(crate) files: Vec<Digest>,
    pub(crate) profile: Option<Name>,
    pub(crate) roles: Vec<PlanRole>,
    pub(crate) scopes: Vec<FileScope>,
    pub(crate) tests: Vec<PlanTest>,
    pub(crate) slots: Vec<PlanSlot>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) foreign: Vec<(u32, Diagnostic)>,
    pub(crate) suite: Option<SuiteScope>,
    pub(crate) captures: Vec<Capture>,
}

impl Plan {
    /// The digests of the files the plan's parts come from. Index 0 is the first test file;
    /// a [`SourceMap::file`] and a [`CallOrigin`](crate::CallOrigin) index this list.
    pub fn files(&self) -> &[Digest] {
        &self.files
    }

    /// The name of the DUT profile the plan was bound to. `None`: the plan was built without
    /// one, the checks that need a profile did not run, and the plan is not runnable (plan
    /// OD-70 (a)).
    pub fn profile(&self) -> Option<&Name> {
        self.profile.as_ref()
    }

    /// The bound roles, in the order of their `uses` lines (test files in argument order).
    pub fn roles(&self) -> &[PlanRole] {
        &self.roles
    }

    /// One file scope per test file, in argument order.
    pub fn scopes(&self) -> &[FileScope] {
        &self.scopes
    }

    /// The tests of every file scope: the scopes in order, each scope's tests in file order.
    pub fn tests(&self) -> &[PlanTest] {
        &self.tests
    }

    /// The names a run fills in (`let` names, loop variables, handles), in the order the
    /// plan names them. A [`SlotId`](crate::SlotId) is an index into this list.
    pub fn slots(&self) -> &[PlanSlot] {
        &self.slots
    }

    /// The diagnostics of the first test file, script and binding, sorted by the start of
    /// their range.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// The diagnostics of every other file, each with its index in [`Plan::files`]: by file,
    /// then by the start of their range. A range means nothing without its document.
    pub fn foreign_diagnostics(&self) -> &[(u32, Diagnostic)] {
        &self.foreign
    }

    /// The scope of the run suite the plan was built for (ADR 0058, [`build_suite`]): the
    /// outermost scope of the plan, around every file scope. `None`: the plan is no suite's.
    ///
    /// [`build_suite`]: crate::build_suite
    pub fn suite(&self) -> Option<&SuiteScope> {
        self.suite.as_ref()
    }

    /// The suite scope when a run of the tests `selected` (indices in [`Plan::tests`]) runs it
    /// (ADR 0058): a suite's plan with a selected test that is not skipped. A suite none of whose
    /// selected tests runs runs nothing, as a file scope without such a test does not (16.9, S4).
    pub fn suite_runs(&self, selected: &[usize]) -> Option<&SuiteScope> {
        let runs = selected.iter().any(|index| {
            self.tests
                .get(*index)
                .is_some_and(|test| test.skip.is_none())
        });
        self.suite.as_ref().filter(|_| runs)
    }

    /// Whether, in a suite's plan, the selection of the entry of the test's file chooses the
    /// test `index` of [`Plan::tests`]. Every test of a plan that is no suite's.
    pub(crate) fn suite_chooses(&self, index: usize) -> bool {
        let Some(suite) = &self.suite else {
            return true;
        };
        let Some(test) = self.tests.get(index) else {
            return false;
        };
        self.scopes
            .iter()
            .zip(&suite.selections)
            .find(|(scope, _)| scope.tests.contains(&index))
            .is_some_and(|(_, selection)| {
                crate::preflight::chooses(selection, &test.title, test.id.as_ref(), &test.tags)
            })
    }

    /// The plan as a runnable plan, or the plan back when a diagnostic of any file has
    /// severity [`Severity::Error`] or [`Severity::Unresolved`], or when the plan was built
    /// without a DUT profile. Warnings and hints do not stop it.
    #[expect(
        clippy::result_large_err,
        reason = "contract 43 fixes the signature: the plan comes back whole so that the caller writes its refusal from it; a plan is made once per run, so its size is not a cost"
    )]
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan> {
        let refusing = |diagnostic: &Diagnostic| {
            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
        };
        let refused = self.diagnostics.iter().any(refusing)
            || self
                .foreign
                .iter()
                .any(|(_, diagnostic)| refusing(diagnostic))
            || self
                .suite
                .as_ref()
                .is_some_and(|suite| suite.diagnostics.iter().any(refusing))
            || self.profile.is_none();
        if refused {
            Err(self)
        } else {
            Ok(RunnablePlan::of(self))
        }
    }

    /// A plan from its parts, as the builder made them.
    pub(crate) fn new(parts: PlanParts) -> Plan {
        let PlanParts {
            files,
            profile,
            roles,
            scopes,
            tests,
            slots,
            diagnostics,
            foreign,
            suite,
            captures,
        } = parts;
        Plan {
            files,
            profile,
            roles,
            scopes,
            tests,
            slots,
            diagnostics,
            foreign,
            suite,
            captures,
            driven: None,
        }
    }

    /// The starts of the streams that declare `max_rate`.
    pub(crate) fn captures(&self) -> &[Capture] {
        &self.captures
    }

    /// The findings `made` (each with its plan file) added to the plan's: those of file 0 to
    /// [`Plan::diagnostics`], the others to [`Plan::foreign_diagnostics`], each list kept in
    /// the order of its files and the starts of the ranges (a finding made later stands after
    /// one of the same start).
    pub(crate) fn add_diagnostics(&mut self, made: Vec<(usize, Diagnostic)>) {
        for (file, diagnostic) in made {
            match u32::try_from(file) {
                Ok(0) => self.diagnostics.push(diagnostic),
                Ok(file) => self.foreign.push((file, diagnostic)),
                Err(_) => {}
            }
        }
        self.diagnostics
            .sort_by_key(|diagnostic| diagnostic.range.start);
        self.foreign
            .sort_by_key(|(file, diagnostic)| (*file, diagnostic.range.start));
    }

    /// A plan from its parts, unchecked: for the hand-made plans of the fixture module.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(parts: PlanParts) -> Plan {
        Plan::new(parts)
    }
}

/// The part of a plan that belongs to one test file: its file `setup` and `teardown` and its
/// tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileScope {
    /// The test file, by its index in [`Plan::files`].
    pub file: u32,
    /// The lines of the file-level `setup`. Their path is `file`, `setup`.
    pub setup: Vec<PlanNode>,
    /// The lines of the file-level `teardown`. Their path is `file`, `teardown`.
    pub teardown: Vec<PlanNode>,
    /// The indices of the file's tests in [`Plan::tests`].
    pub tests: Range<usize>,
}

/// The scope of a run suite (ADR 0058, `hbs_plan.md` 「실행 묶음의 계획」): the outermost scope
/// node of a suite's plan. Its `setup` runs once before the first file scope and its `teardown`
/// after the last, whenever its setup was entered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteScope {
    /// The suite's name.
    pub name: Name,
    /// The suite's stop policy, in the order written. Empty: the suite runs to its end.
    pub stop_on: Vec<StopOn>,
    /// The scope file, by its index in [`Plan::files`]. `None`: the suite has no scope file, and
    /// its `setup` and `teardown` are empty.
    pub file: Option<u32>,
    /// The lines of the scope file's file-level `setup`. Their path is `suite`, `setup`.
    pub setup: Vec<PlanNode>,
    /// The lines of the scope file's file-level `teardown`. Their path is `suite`, `teardown`.
    pub teardown: Vec<PlanNode>,
    /// The step of the suite's `setup` scope: the scope file's `setup` line (the keyword's own
    /// line, `fixtures/s11/suites/nightly.run.jsonl`) at the path `suite`, `setup`. The `enter`
    /// and `leave` of the suite's setup and the releases that stand in that part name it. `None`
    /// when the scope file has no `setup` line.
    pub setup_step: Option<StepRef>,
    /// The step of the suite's `teardown` scope, as [`SuiteScope::setup_step`].
    pub teardown_step: Option<StepRef>,
    /// The selection of each entry, one per file scope of [`Plan::scopes`] in the same order:
    /// the meaning of `--test` and `--tag` for that file alone.
    pub selections: Vec<Selection>,
    /// The findings on the suite file itself (`suite-entry-empty`), by the start of their
    /// range: a range of the suite file, which is no file of [`Plan::files`].
    pub diagnostics: Vec<Diagnostic>,
}

/// A plan that passed the gate of [`Plan::into_runnable`]: no diagnostic of severity error or
/// unresolved, and a DUT profile.
///
/// Only [`Plan::into_runnable`] and the fixture module make one. It is no permission to call a
/// device: the engine's guard decides every call from the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnablePlan {
    plan: Plan,
    images: Vec<ImageFact>,
    selected: Vec<usize>,
}

impl RunnablePlan {
    /// A runnable plan of `plan` without image facts, every test chosen.
    fn of(plan: Plan) -> RunnablePlan {
        let selected = (0..plan.tests.len()).collect();
        RunnablePlan {
            plan,
            images: Vec::new(),
            selected,
        }
    }

    /// The tests, for the lines a running test asks for; `None` for any other plan.
    pub(crate) fn live_tests(&mut self) -> Option<&mut Vec<PlanTest>> {
        self.plan.driven.is_some().then_some(&mut self.plan.tests)
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The tests the run's selection chose: their indices in [`Plan::tests`], in plan order,
    /// each once, skipped tests included (a skipped test runs as its skipped scope,
    /// `hbs_engine.md` 16.9, S4). The engine runs these and writes no line of any other test
    /// (OD-66 (a)).
    ///
    /// [`Plan::into_runnable`] gives every test of the plan: a run without a selection chooses
    /// them all, as the record's header says when it has no `selection`. The caller that ran
    /// preflight gives its choice with [`RunnablePlan::with_selected`].
    pub fn selected(&self) -> &[usize] {
        &self.selected
    }

    /// The same runnable plan with the tests preflight chose ([`Preflight::selected`] of this
    /// plan). They replace the ones given before.
    ///
    /// `Err` with the plan unchanged when the list is not in plan order, names a test twice or
    /// names an index that is no test of the plan: nothing is dropped, sorted or repaired
    /// behind the caller's back. An empty list is a run that runs no test (exit 3), not an
    /// error.
    ///
    /// [`Preflight::selected`]: crate::Preflight::selected
    #[expect(
        clippy::result_large_err,
        reason = "the plan comes back whole and unchanged, as from `into_runnable`; a plan is made once per run, so its size is not a cost"
    )]
    pub fn with_selected(self, selected: Vec<usize>) -> Result<RunnablePlan, RunnablePlan> {
        let tests = self.plan.tests.len();
        let in_order = selected.windows(2).all(|pair| pair[0] < pair[1]);
        let in_plan = selected.iter().all(|&index| index < tests);
        if !(in_order && in_plan) {
            return Err(self);
        }
        Ok(RunnablePlan { selected, ..self })
    }

    /// What the IO layer found for the images of the run's profile, for the guard's region
    /// check (plan section 2 item 16). Empty until [`RunnablePlan::with_images`] gives them.
    pub fn images(&self) -> &[ImageFact] {
        &self.images
    }

    /// The same runnable plan with these image facts, as the caller computed them for
    /// preflight. They replace any given before.
    pub fn with_images(self, images: Vec<ImageFact>) -> RunnablePlan {
        RunnablePlan { images, ..self }
    }

    /// A runnable plan from a plan, unchecked: for the hand-made plans of the fixture module.
    /// Every test is chosen, as [`Plan::into_runnable`] chooses them.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(plan: Plan) -> RunnablePlan {
        RunnablePlan::of(plan)
    }
}

/// A role of the run bound to a type of the registry and to the DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRole {
    pub role: Name,
    pub type_id: TypeId,
    /// The safe position the role names in the DUT profile (`safe = "<word>"`). `None` when it
    /// names none.
    pub position: Option<Name>,
    pub safe: RoleSafe,
}

impl PlanRole {
    /// What safing sends for this role, when it sends something.
    pub fn reach(&self) -> Option<&PlanSafe> {
        match &self.safe {
            RoleSafe::Reach(safe) => Some(safe),
            RoleSafe::Nothing | RoleSafe::NoneDeclared | RoleSafe::NotKnown => None,
        }
    }
}

/// What safing does for a role, as its type and its position declare it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "contract 25 fixes the variant as plain data that fixtures write as a literal and consumers match; a plan holds one per role, so its size is not a cost"
)]
pub enum RoleSafe {
    /// A verb reaches the safe state and a condition confirms it.
    Reach(PlanSafe),
    /// The role's position sends nothing (a debugger left as it is).
    Nothing,
    /// The type declares `safe = "none"`.
    NoneDeclared,
    /// Not known: the type's roles choose their position, the type has no default, and the
    /// plan was built without a profile (plan OD-70 (a), S2-C decisions 35 item 3). The role
    /// is in the plan with its type; what safing does for it is the profile's.
    NotKnown,
}

/// The safe state lowered for one role: the verb that reaches it, that verb's effect class for
/// the role, and the observation that confirms it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSafe {
    pub verb: Name,
    pub effect: EffectClass,
    pub confirm: Observation,
}

/// One test: its `test` line, its head and the nodes of its three sections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanTest {
    /// The step of the `test` line.
    pub step: StepRef,
    pub source: SourceMap,
    /// The title as written, to the end of the line.
    pub title: String,
    /// `id NAME`.
    pub id: Option<Name>,
    /// `tags`, in the order written.
    pub tags: Vec<Name>,
    /// `duts`: the profiles the test applies to, in the order written. Empty: every profile.
    pub duts: Vec<Name>,
    /// `needs`: the features the test needs, in the order written.
    pub needs: Vec<Name>,
    /// `on fail`; a test head without the line stops (design 6.7).
    pub on_fail: OnFail,
    /// The `watch` lines, in line order.
    pub watches: Vec<Observer>,
    /// Why the test does not run with the run's profile. A skipped test has no nodes.
    pub skip: Option<SkipReason>,
    pub setup: Vec<PlanNode>,
    pub body: Vec<PlanNode>,
    pub teardown: Vec<PlanNode>,
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity};
    use hbs_text::ByteRange;

    use super::{Plan, PlanParts};

    fn diagnostic(severity: Severity) -> Diagnostic {
        Diagnostic::paired(
            severity,
            Layer::Binding,
            DiagnosticKind("unresolved"),
            ByteRange { start: 0, end: 4 },
            hbs_schema::language::LocalizedText {
                english: String::new(),
                korean: String::new(),
            },
            DiagnosticData::None,
        )
    }

    fn plan(severity: Severity, foreign: bool, profile: bool) -> Plan {
        let found = vec![diagnostic(severity)];
        let (diagnostics, foreign) = if foreign {
            (
                Vec::new(),
                found.into_iter().map(|found| (1, found)).collect(),
            )
        } else {
            (found, Vec::new())
        };
        Plan::new(PlanParts {
            files: Vec::new(),
            profile: Name::new("board_a").filter(|_| profile),
            roles: Vec::new(),
            scopes: Vec::new(),
            tests: Vec::new(),
            slots: Vec::new(),
            diagnostics,
            foreign,
            suite: None,
            captures: Vec::new(),
        })
    }

    #[test]
    fn unresolved_and_error_keep_a_plan_back_and_a_warning_does_not() {
        for foreign in [false, true] {
            let unresolved = plan(Severity::Unresolved, foreign, true);
            assert_eq!(unresolved.clone().into_runnable(), Err(unresolved));
            let error = plan(Severity::Error, foreign, true);
            assert_eq!(error.clone().into_runnable(), Err(error));
            for passing in [Severity::Warning, Severity::Hint] {
                let warned = plan(passing, foreign, true);
                let runnable = warned.clone().into_runnable();
                assert!(runnable.is_ok_and(|runnable| runnable.plan() == &warned));
            }
        }
    }

    #[test]
    fn a_plan_without_a_profile_is_kept_back() {
        let without = plan(Severity::Warning, false, false);
        assert_eq!(without.clone().into_runnable(), Err(without));
    }
}
