//! The plan IR: what one test file becomes after binding, and the gate a plan passes before it
//! runs.
//!
//! The shapes and their invariants are in the description document
//! (`docs/interfaces/hbs_plan.md`, sections 3 and 5). A [`Plan`] cannot be assembled or changed
//! outside this crate: its fields are private, and no public function takes plan parts back.

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_schema::{
    Diagnostic, Digest, EffectClass, LimitNote, Name, Nanos, Severity, StepRef, TypeId, Value,
};
use hbs_script::{CompareOp, Script};
use hbs_text::{ByteRange, LineId, TextDocument};

/// Where a plan node came from: a line of the document snapshot the plan was built from.
///
/// Valid for that snapshot only. `range` is the line's content without indentation and
/// without a trailing comment, as the script node of the line has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceMap {
    pub line: LineId,
    pub range: ByteRange,
}

/// Everything a plan is built from. The plan holds none of it.
#[derive(Clone, Copy, Debug)]
pub struct PlanInput<'a> {
    /// The snapshot the script was parsed from.
    pub document: &'a TextDocument,
    /// The script of that snapshot.
    pub script: &'a Script,
    /// The digest of the file's bytes: the `input` of every step reference of the plan.
    pub file: &'a Digest,
    /// The types the roles bind to.
    pub registry: &'a Registry,
    /// The DUT profile the roles and limits bind to.
    pub dut: &'a DutProfile,
}

/// The deterministic lowering of one test file: its bound roles, its tests and every
/// diagnostic of the script and of the binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    roles: Vec<PlanRole>,
    tests: Vec<PlanTest>,
    diagnostics: Vec<Diagnostic>,
}

impl Plan {
    /// The bound roles, in the order of their `uses` lines.
    pub fn roles(&self) -> &[PlanRole] {
        &self.roles
    }

    /// The tests, in file order.
    pub fn tests(&self) -> &[PlanTest] {
        &self.tests
    }

    /// The diagnostics of the script and of the binding, sorted by the start of their range.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// The plan as a runnable plan, or the plan back when a diagnostic has severity
    /// [`Severity::Error`] or [`Severity::Unresolved`]. Warnings and hints do not stop it.
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan> {
        let refusing = self.diagnostics.iter().any(|diagnostic| {
            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
        });
        if refusing {
            Err(self)
        } else {
            Ok(RunnablePlan { plan: self })
        }
    }

    /// A plan from its parts, as [`build`](crate::build) made them.
    pub(crate) fn new(
        roles: Vec<PlanRole>,
        tests: Vec<PlanTest>,
        diagnostics: Vec<Diagnostic>,
    ) -> Plan {
        Plan {
            roles,
            tests,
            diagnostics,
        }
    }

    /// A plan from its parts, unchecked: for the hand-made plans of the fixture module.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(
        roles: Vec<PlanRole>,
        tests: Vec<PlanTest>,
        diagnostics: Vec<Diagnostic>,
    ) -> Plan {
        Plan::new(roles, tests, diagnostics)
    }
}

/// A plan that passed preflight: no diagnostic of severity error or unresolved.
///
/// Only [`Plan::into_runnable`] and the fixture module make one. It is no permission to call a
/// device: the engine's guard decides every call from the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnablePlan {
    plan: Plan,
}

impl RunnablePlan {
    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// A runnable plan from a plan, unchecked: for the hand-made plans of the fixture module.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(plan: Plan) -> RunnablePlan {
        RunnablePlan { plan }
    }
}

/// A role of the file bound to a type of the registry and to the DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRole {
    pub role: Name,
    pub type_id: TypeId,
    pub safe: PlanSafe,
}

/// The type's safe state lowered for one role: the verb that reaches it, that verb's effect
/// class, and the observation that confirms it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSafe {
    pub verb: Name,
    pub effect: EffectClass,
    pub confirm: Observation,
}

/// One test: its `test` line and the nodes of its three sections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanTest {
    /// The step of the `test` line.
    pub step: StepRef,
    pub source: SourceMap,
    /// The title as written, to the end of the line.
    pub title: String,
    pub setup: Vec<PlanNode>,
    pub body: Vec<PlanNode>,
    pub teardown: Vec<PlanNode>,
}

/// One executable line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanNode {
    pub step: StepRef,
    pub source: SourceMap,
    pub kind: PlanNodeKind,
}

/// What an executable line does.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanNodeKind {
    /// `ROLE.VERB ...`, with its window when a `within` stands under it.
    Invoke(Invoke),
    /// `wait D`: at least `duration`.
    Wait { duration: Nanos },
    /// `expect C` outside a window: one read, judged at once.
    Check(Observation),
}

/// One action as written and bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoke {
    pub role: Name,
    pub verb: Name,
    /// The arguments in the order the line writes them, each as written (`12V` is `12 V`).
    pub args: Vec<(Name, Value)>,
    /// The arguments below a minimum of the role's limits, as the static check saw them. For
    /// display: the guard computes its own.
    pub below_min: Vec<LimitNote>,
    pub window: Option<PlanWindow>,
}

/// The window opened by a `within` line under an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanWindow {
    /// The step of the `within` line.
    pub step: StepRef,
    pub source: SourceMap,
    pub length: Nanos,
    /// The judging lines of the window, in line order.
    pub observers: Vec<Observer>,
}

/// Which judging line an observer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObserveMode {
    Expect,
    Always,
}

/// One judging line in a window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observer {
    pub step: StepRef,
    pub source: SourceMap,
    pub mode: ObserveMode,
    pub observation: Observation,
}

/// What is read and how it is judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub role: Name,
    pub reading: Name,
    /// The field of the reading. A single-valued reading has one field with its own name.
    pub field: Name,
    /// The reading's declared poll period.
    pub poll_period: Nanos,
    pub test: PlanTestExpr,
}

/// The test of an observation. The operands are values as written, not converted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanTestExpr {
    Compare { op: CompareOp, value: Value },
    InRange { low: Value, high: Value },
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
    use hbs_text::ByteRange;

    use super::Plan;

    fn plan(severity: Severity) -> Plan {
        let diagnostic = Diagnostic {
            severity,
            layer: Layer::Binding,
            kind: DiagnosticKind("unresolved"),
            range: ByteRange { start: 0, end: 4 },
            message: String::new(),
            data: DiagnosticData::None,
        };
        Plan::new(Vec::new(), Vec::new(), vec![diagnostic])
    }

    #[test]
    fn unresolved_and_error_keep_a_plan_back_and_a_warning_does_not() {
        assert_eq!(
            plan(Severity::Unresolved).into_runnable(),
            Err(plan(Severity::Unresolved))
        );
        assert_eq!(
            plan(Severity::Error).into_runnable(),
            Err(plan(Severity::Error))
        );
        let warned = plan(Severity::Warning).into_runnable();
        assert!(warned.is_ok_and(|runnable| runnable.plan() == &plan(Severity::Warning)));
    }
}
