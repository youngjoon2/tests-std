//! Fitting a runnable plan to the declarations the engine was given (description document,
//! section 3), and the program the run walks.
//!
//! A plan was built against some registry and some DUT profile; the engine may be given others.
//! [`fit`] checks every role and every node of the plan against the declarations the engine
//! holds, so that the guard and the judging rules never fail to find what a node names: the
//! role in the profile with the type of the plan, the type in the registry by its exact id, the
//! safe state as the type declares it, the verbs, readings, fields and poll periods of every
//! node, and the argument names of every action. The first role with a problem is the answer.
//! The values of the arguments and the limits are not looked at here: the guard holds every call
//! against the profile when it is made (section 6).
//!
//! The plan IR is contract 25's; this engine runs the forms of contract 21 only. [`fit`] lowers
//! a plan into the program's own shapes below, which are the forms of stage 1: a plan that
//! holds a form of contract 25 beyond them, and declarations this engine would leave out (a
//! declared safe order, a member of a capability group, a verb of a state pair, a "not known"
//! word, `[identify]` with a `destructive` call, `allow_unguarded` naming a call), are not in
//! this stage (`NotInThisStage`, description document section 16.2; S2-C plan section 2 item
//! 1, S2-C decisions 29 item 1 and 39). The wave package of contract 29d (S2-N14) runs those
//! forms.

use hbs_bench::DutProfile;
use hbs_catalog::{DeviceType, EffectDecl, ReadingClass, Registry, SafeDecl};
use hbs_plan::{
    Observation as PlanObservation, ObserveMode as PlanMode, ObservedSource, Plan, PlanNode,
    PlanNodeKind, PlanRole, PlanTestExpr, PlanValue, PlanWindow, RoleSafe, WindowAnchor,
    WindowEntry,
};
use hbs_schema::{EffectClass, Name, Nanos, StepRef, TypeId, UnitTable, Value, ValueType};
use hbs_script::{CompareOp, ConditionTest, OnFail, Operand, ValueExpr};

use crate::engine::EngineError;

/// The words of the two values of a `bool`, as the binding layer reads them (`hbs_plan`).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// The plan as the run walks it: the roles in plan order and the tests in file order, every
/// node of a kind the engine runs.
#[derive(Clone, Debug)]
pub(crate) struct Program {
    pub(crate) roles: Vec<Role>,
    pub(crate) tests: Vec<Test>,
}

/// A role of the plan with the safe state its type declares for every role.
#[derive(Clone, Debug)]
pub(crate) struct Role {
    pub(crate) role: Name,
    pub(crate) type_id: TypeId,
    pub(crate) safe: Safe,
}

/// The verb that reaches a role's safe state, its effect class and the observation that
/// confirms it.
#[derive(Clone, Debug)]
pub(crate) struct Safe {
    pub(crate) verb: Name,
    pub(crate) effect: EffectClass,
    pub(crate) confirm: Observation,
}

#[derive(Clone, Debug)]
pub(crate) struct Test {
    pub(crate) step: StepRef,
    pub(crate) title: String,
    pub(crate) setup: Vec<Node>,
    pub(crate) body: Vec<Node>,
    pub(crate) teardown: Vec<Node>,
}

#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub(crate) step: StepRef,
    pub(crate) kind: NodeKind,
}

#[derive(Clone, Debug)]
pub(crate) enum NodeKind {
    Invoke(Invoke),
    Wait(Nanos),
    Check(Observation),
}

/// One action: the role, the verb, the arguments as written and the one window under it. The
/// plan's notes below a minimum are for display; the guard computes its own (section 6).
#[derive(Clone, Debug)]
pub(crate) struct Invoke {
    pub(crate) role: Name,
    pub(crate) verb: Name,
    pub(crate) args: Vec<(Name, Value)>,
    pub(crate) window: Option<Window>,
}

/// The window under an action: no delay, not `full`, its length in ns, its judging lines.
#[derive(Clone, Debug)]
pub(crate) struct Window {
    pub(crate) length: Nanos,
    pub(crate) observers: Vec<Observer>,
}

/// The modes of the judging lines this engine runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObserveMode {
    Expect,
    Always,
}

/// One judging line in a window.
#[derive(Clone, Debug)]
pub(crate) struct Observer {
    pub(crate) step: StepRef,
    pub(crate) mode: ObserveMode,
    pub(crate) observation: Observation,
}

/// A polled level of a role, its field and poll period, and the test held against it.
#[derive(Clone, Debug)]
pub(crate) struct Observation {
    pub(crate) role: Name,
    pub(crate) reading: Name,
    pub(crate) field: Name,
    pub(crate) poll_period: Nanos,
    pub(crate) test: TestExpr,
}

/// The test of an observation, the operands as written.
#[derive(Clone, Debug)]
pub(crate) enum TestExpr {
    Compare { op: CompareOp, value: Value },
    InRange { low: Value, high: Value },
}

/// Something a node asks of a role: a call of a verb or an observation of a reading.
enum Use<'p> {
    Invoke(&'p Invoke),
    Observe(&'p Observation),
}

impl Use<'_> {
    fn role(&self) -> &Name {
        match self {
            Use::Invoke(invoke) => &invoke.role,
            Use::Observe(observation) => &observation.role,
        }
    }
}

/// The program of `plan` when it fits the declarations. First the stage: `NotInThisStage` for
/// a plan that holds a form beyond stage 1, then for a declaration this engine does not honour
/// yet (description document, section 16.2). Then the fit: `ContextMismatch` for the first
/// role, in plan order, with a problem, then for the first node, in plan order, that names a
/// role the plan does not bind.
pub(crate) fn fit(
    plan: &Plan,
    registry: &Registry,
    dut: &DutProfile,
) -> Result<Program, EngineError> {
    let program = program(plan)?;
    let uses = uses(&program);
    if !declarations_in_this_stage(&program, &uses, registry, dut) {
        return Err(EngineError::NotInThisStage);
    }
    for role in &program.roles {
        if !role_fits(role, &uses, registry, dut) {
            return Err(mismatch(&role.role));
        }
    }
    for used in &uses {
        let role = used.role();
        if !program.roles.iter().any(|bound| bound.role == *role) {
            return Err(mismatch(role));
        }
    }
    Ok(program)
}

fn mismatch(role: &Name) -> EngineError {
    EngineError::ContextMismatch { role: role.clone() }
}

/// Whether the declarations hold nothing the guard, the scope ends and the end safing of this
/// stage's engine leave out (description document, section 16.2 item 3). The profile declares
/// no safe order (this engine safes in the stage-1 order only), and for every role the
/// [`Declared`] checks hold for its safe state and every call and observation of its lines. A
/// role whose type the registry does not hold is left to the fit, which names it; so is a
/// member the type does not have.
fn declarations_in_this_stage(
    program: &Program,
    uses: &[Use<'_>],
    registry: &Registry,
    dut: &DutProfile,
) -> bool {
    if dut.safe_order.is_some() {
        return false;
    }
    program.roles.iter().all(|role| {
        let Some(kind) = registry.types().iter().find(|kind| kind.id == role.type_id) else {
            return true;
        };
        let declared = Declared { role, kind, dut };
        declared.safe()
            && uses
                .iter()
                .filter(|used| *used.role() == role.role)
                .all(|used| match used {
                    Use::Invoke(invoke) => declared.invoke(invoke),
                    Use::Observe(observation) => declared.observe(observation),
                })
    })
}

/// One role's type and the profile, as the stage check of [`declarations_in_this_stage`] reads
/// them.
struct Declared<'d> {
    role: &'d Role,
    kind: &'d DeviceType,
    dut: &'d DutProfile,
}

impl Declared<'_> {
    /// The safe verb is a base verb, and the confirm reading is one [`Declared::observe`]
    /// takes (the end safing sends the one and reads the other).
    fn safe(&self) -> bool {
        self.kind
            .verb(&self.role.safe.verb)
            .is_none_or(|verb| verb.group.is_none())
            && self.observe(&self.role.safe.confirm)
    }

    /// A call of a line that this engine's guard and scope ends treat as the stage-2 engine
    /// does:
    /// - a base verb whose readings before the call are base readings (no group check,
    ///   section 16.11 item 2);
    /// - not a verb of a state pair other than the role's safe verb (it takes a holding that
    ///   this engine does not release at the end of its scope, section 16.10 H1 and H2);
    /// - not `destructive` while the profile declares `[identify]` (this engine refuses it
    ///   `effect_refused` and reads no identity, section 16.11 items 1 and 7);
    /// - not an `unguarded` verb that the profile's `allow_unguarded` names (this engine
    ///   refuses it `effect_refused`, section 16.11 item 1).
    ///
    /// A verb whose effect depends on the role's position counts with either of its classes.
    fn invoke(&self, invoke: &Invoke) -> bool {
        let Some(verb) = self.kind.verb(&invoke.verb) else {
            return true;
        };
        let effects = match verb.effect {
            EffectDecl::Always(effect) => [effect, effect],
            EffectDecl::BySafeSide {
                toward_safe,
                otherwise,
            } => [toward_safe, otherwise],
        };
        let base = verb.group.is_none()
            && verb.requires_fresh.iter().all(|reading| {
                self.kind
                    .reading(reading)
                    .is_none_or(|found| found.group.is_none())
            });
        let holds = verb.pair.is_some() && verb.name != self.role.safe.verb;
        let identified =
            !self.dut.identify.is_empty() && effects.contains(&EffectClass::Destructive);
        let allowed = effects.contains(&EffectClass::Unguarded)
            && self.dut.allow_unguarded.iter().any(|entry| {
                entry.role == invoke.role && entry.vendor.is_none() && entry.verb == invoke.verb
            });
        base && !holds && !identified && !allowed
    }

    /// A reading a condition is held against: a base reading (section 16.11 item 2) whose
    /// field declares no "not known" word (this engine compares such a word as a plain word,
    /// section 16.5 L5 and the end-state row of section 16.12).
    fn observe(&self, observation: &Observation) -> bool {
        self.kind
            .reading(&observation.reading)
            .is_none_or(|reading| {
                reading.group.is_none()
                    && reading
                        .fields
                        .iter()
                        .filter(|field| field.name == observation.field)
                        .all(|field| field.not_known.is_empty())
            })
    }
}

/// The program of the plan: the plan lowered to the engine's own shapes, which are the forms of
/// stage 1. Every node is an action, a wait or a check, in one file scope without file `setup`
/// and `teardown`. A form of contract 25 beyond them is not run by this stage's engine: the
/// answer is `NotInThisStage` (S2-C plan W-2 (b), S2-C decisions 29 item 1), whatever the
/// roles; the wave package of contract 29d (S2-N14) runs those forms.
fn program(plan: &Plan) -> Result<Program, EngineError> {
    let later = || EngineError::NotInThisStage;
    let one_scope = plan.scopes().len() <= 1
        && plan
            .scopes()
            .iter()
            .all(|scope| scope.setup.is_empty() && scope.teardown.is_empty());
    if !one_scope {
        return Err(later());
    }
    let roles = plan
        .roles()
        .iter()
        .map(lower_role)
        .collect::<Option<Vec<Role>>>()
        .ok_or_else(later)?;
    let nodes = |nodes: &[PlanNode]| -> Result<Vec<Node>, EngineError> {
        nodes
            .iter()
            .map(|node| lower_node(node).ok_or_else(later))
            .collect()
    };
    let tests = plan
        .tests()
        .iter()
        .map(|test| {
            let head = test.watches.is_empty()
                && test.skip.is_none()
                && matches!(test.on_fail, OnFail::Stop);
            if !head {
                return Err(later());
            }
            Ok(Test {
                step: test.step.clone(),
                title: test.title.clone(),
                setup: nodes(&test.setup)?,
                body: nodes(&test.body)?,
                teardown: nodes(&test.teardown)?,
            })
        })
        .collect::<Result<_, EngineError>>()?;
    Ok(Program { roles, tests })
}

/// A role whose type gives every role the same safe state, without a position.
fn lower_role(role: &PlanRole) -> Option<Role> {
    let RoleSafe::Reach(safe) = &role.safe else {
        return None;
    };
    if role.position.is_some() {
        return None;
    }
    Some(Role {
        role: role.role.clone(),
        type_id: role.type_id.clone(),
        safe: Safe {
            verb: safe.verb.clone(),
            effect: safe.effect,
            confirm: lower_observation(&safe.confirm)?,
        },
    })
}

/// An action, a wait of a written duration, or a check.
fn lower_node(node: &PlanNode) -> Option<Node> {
    let kind = match &node.kind {
        PlanNodeKind::Invoke(invoke) => {
            if invoke.vendor.is_some() || invoke.windows.len() > 1 {
                return None;
            }
            let args = invoke
                .args
                .iter()
                .map(|(name, value)| Some((name.clone(), literal(value)?)))
                .collect::<Option<Vec<_>>>()?;
            let window = match invoke.windows.first() {
                Some(window) => Some(lower_window(window)?),
                None => None,
            };
            NodeKind::Invoke(Invoke {
                role: invoke.role.clone(),
                verb: invoke.verb.clone(),
                args,
                window,
            })
        }
        PlanNodeKind::Wait { duration } => NodeKind::Wait(nanos(duration)?),
        PlanNodeKind::Check(observation) => NodeKind::Check(lower_observation(observation)?),
        _ => return None,
    };
    Some(Node {
        step: node.step.clone(),
        kind,
    })
}

/// A window under an action, without a delay and `full`, whose lines are `expect` and
/// `always` without a hold.
fn lower_window(window: &PlanWindow) -> Option<Window> {
    if window.anchor != WindowAnchor::Action || window.delay.is_some() || window.full {
        return None;
    }
    let observers = window
        .entries
        .iter()
        .map(|entry| {
            let WindowEntry::Observer(observer) = entry else {
                return None;
            };
            let mode = match observer.mode {
                PlanMode::Expect => ObserveMode::Expect,
                PlanMode::Always => ObserveMode::Always,
                PlanMode::Never => return None,
            };
            if observer.hold.is_some() {
                return None;
            }
            Some(Observer {
                step: observer.step.clone(),
                mode,
                observation: lower_observation(&observer.observation)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Window {
        length: nanos(&window.length)?,
        observers,
    })
}

/// A polled level of a role without arguments, compared or held in a range with values as
/// written.
fn lower_observation(observation: &PlanObservation) -> Option<Observation> {
    let ObservedSource::Reading(reading) = &observation.source else {
        return None;
    };
    if reading.class != ReadingClass::Level || !reading.args.is_empty() {
        return None;
    }
    let test = match &observation.test {
        PlanTestExpr::Compare { op, value } => TestExpr::Compare {
            op: *op,
            value: literal(value)?,
        },
        PlanTestExpr::InRange { low, high } => TestExpr::InRange {
            low: literal(low)?,
            high: literal(high)?,
        },
        _ => return None,
    };
    Some(Observation {
        role: reading.role.clone(),
        reading: reading.reading.clone(),
        field: reading.field.clone(),
        poll_period: reading.poll_period?,
        test,
    })
}

/// A value as written in the line.
fn literal(value: &PlanValue) -> Option<Value> {
    match value {
        PlanValue::Literal(value) => Some(value.clone()),
        _ => None,
    }
}

/// A written duration in ns.
fn nanos(value: &PlanValue) -> Option<Nanos> {
    match literal(value)? {
        Value::Quantity(duration) => duration.to_nanos().ok(),
        _ => None,
    }
}

/// Every call and observation of the program's nodes, in plan order: an action, then the
/// judging lines of its window.
fn uses(program: &Program) -> Vec<Use<'_>> {
    let mut uses = Vec::new();
    for test in &program.tests {
        for node in test.setup.iter().chain(&test.body).chain(&test.teardown) {
            match &node.kind {
                NodeKind::Invoke(invoke) => {
                    uses.push(Use::Invoke(invoke));
                    let observers = invoke.window.iter().flat_map(|window| &window.observers);
                    uses.extend(observers.map(|observer| Use::Observe(&observer.observation)));
                }
                NodeKind::Check(observation) => uses.push(Use::Observe(observation)),
                NodeKind::Wait(_) => {}
            }
        }
    }
    uses
}

/// Rules 1 to 5 of section 3 for one role: the profile, the registry, the safe state, and every
/// node that names the role.
fn role_fits(role: &Role, uses: &[Use<'_>], registry: &Registry, dut: &DutProfile) -> bool {
    let declared = dut.roles.iter().find(|declared| declared.name == role.role);
    if !declared.is_some_and(|declared| declared.type_name == role.type_id.name) {
        return false;
    }
    let Some(kind) = registry.types().iter().find(|kind| kind.id == role.type_id) else {
        return false;
    };
    if !safe_fits(role, kind, registry.units()) {
        return false;
    }
    uses.iter()
        .filter(|used| *used.role() == role.role)
        .all(|used| match used {
            Use::Invoke(invoke) => invoke_fits(invoke, kind),
            Use::Observe(observation) => observation_fits(observation, kind),
        })
}

/// Whether the plan's safe state of the role is the type's `safe` lowered for it: the safe verb
/// and its effect class, and the confirm condition as an observation of the role (the reading
/// the bare name names, its one field, its poll period, the operator and the values bound as
/// written).
///
/// A safe state the role chooses, a type without one, and a safe verb whose effect depends on
/// the role (contract 24) are forms this engine does not run yet: such a role does not fit
/// (S2-C plan W-2; contract 29d gives the engine the role's safe position). The answer stays
/// `ContextMismatch`, as row d2 pinned it (`tests/fitting/`); a plan that names a position or
/// holds no safe state already answered `NotInThisStage` in its lowering. S2-N14 removes the
/// case (description document, section 16.2).
fn safe_fits(role: &Role, kind: &DeviceType, units: &UnitTable) -> bool {
    let SafeDecl::Fixed(declared) = &kind.safe else {
        return false;
    };
    let Some(verb) = kind.verb(&declared.verb) else {
        return false;
    };
    let EffectDecl::Always(effect) = verb.effect else {
        return false;
    };
    if role.safe.verb != verb.name || role.safe.effect != effect {
        return false;
    }
    let confirm = &declared.confirm;
    let Operand::Bare(reading) = &confirm.left else {
        return false;
    };
    let observed = &role.safe.confirm;
    if observed.role != role.role || observed.reading != reading.value {
        return false;
    }
    if !observation_fits(observed, kind) {
        return false;
    }
    let Some(declared) = kind.reading(&reading.value) else {
        return false;
    };
    let field = match declared.fields.as_slice() {
        [single] if single.name == declared.name => single,
        _ => return false,
    };
    observed.field == field.name
        && test_fits(&observed.test, &confirm.test, &field.value_type, units)
}

/// Whether the plan's test is the written test with its values bound to the field's type.
fn test_fits(
    planned: &TestExpr,
    written: &ConditionTest,
    declared: &ValueType,
    units: &UnitTable,
) -> bool {
    match (planned, written) {
        (
            TestExpr::Compare { op, value },
            ConditionTest::Compare {
                op: written_op,
                value: written_value,
            },
        ) => *op == written_op.value && value_fits(value, &written_value.value, declared, units),
        (
            TestExpr::InRange { low, high },
            ConditionTest::InRange {
                low: written_low,
                high: written_high,
            },
        ) => {
            value_fits(low, &written_low.value, declared, units)
                && value_fits(high, &written_high.value, declared, units)
        }
        _ => false,
    }
}

/// Whether a planned value is the written value bound to the declared type, as written: a
/// quantity keeps its number and its unit of the table, a word is one of the enumeration.
fn value_fits(
    planned: &Value,
    written: &ValueExpr,
    declared: &ValueType,
    units: &UnitTable,
) -> bool {
    match (planned, written, declared) {
        (
            Value::Quantity(quantity),
            ValueExpr::Quantity { number, unit },
            ValueType::Quantity(dimension),
        ) => {
            quantity.value == *number
                && quantity.unit.dimension == *dimension
                && units.lookup(&unit.value) == Some(&quantity.unit)
        }
        (Value::Word(word), ValueExpr::Word(written), ValueType::Enum(words)) => {
            word == written && words.contains(word)
        }
        (Value::Int(number), ValueExpr::Number(written), ValueType::Int) => {
            written.scale() == 0 && written.mantissa() == *number
        }
        (Value::Bool(truth), ValueExpr::Word(written), ValueType::Bool) => {
            written.as_str() == if *truth { TRUE } else { FALSE }
        }
        _ => false,
    }
}

/// Rules 4 and 5 for an action: the verb is the type's, the argument names are the verb's
/// parameters and every required parameter is there, and every reading the verb reads before
/// it is called is a level reading of the type. A verb whose effect depends on the role's safe
/// position (contract 24) does not fit: the guard of this engine takes the effect class from
/// the verb alone (S2-C plan W-2). The answer stays `ContextMismatch`, as row d2 pinned it
/// (`tests/fitting/`); S2-N14 removes the case with the effect of the role's position
/// (description document, sections 16.2 and 16.11).
fn invoke_fits(invoke: &Invoke, kind: &DeviceType) -> bool {
    let Some(verb) = kind.verb(&invoke.verb) else {
        return false;
    };
    if !matches!(verb.effect, EffectDecl::Always(_)) {
        return false;
    }
    let declared = invoke
        .args
        .iter()
        .all(|(name, _)| verb.params.iter().any(|param| param.name == *name));
    let complete = verb
        .params
        .iter()
        .filter(|param| param.required)
        .all(|param| invoke.args.iter().any(|(name, _)| *name == param.name));
    let fresh = verb.requires_fresh.iter().all(|reading| {
        kind.reading(reading)
            .is_some_and(|reading| reading.class == ReadingClass::Level)
    });
    declared && complete && fresh
}

/// Rule 4 for an observation: a level reading of the type with the poll period the plan holds,
/// and the field.
fn observation_fits(observation: &Observation, kind: &DeviceType) -> bool {
    kind.reading(&observation.reading).is_some_and(|reading| {
        reading.class == ReadingClass::Level
            && reading.poll_period == Some(observation.poll_period)
            && reading
                .fields
                .iter()
                .any(|field| field.name == observation.field)
    })
}
