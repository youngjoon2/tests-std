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

use hbs_bench::DutProfile;
use hbs_catalog::{DeviceType, EffectDecl, ReadingClass, Registry, SafeDecl};
use hbs_plan::{Invoke, Observation, Plan, PlanNode, PlanNodeKind, PlanRole, PlanTestExpr};
use hbs_schema::{Name, Nanos, StepRef, UnitTable, Value, ValueType};
use hbs_script::{ConditionTest, Operand, ValueExpr};

use crate::engine::EngineError;

/// The words of the two values of a `bool`, as the binding layer reads them (`hbs_plan`).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// The plan as the run walks it: the roles in plan order and the tests in file order, every
/// node of a kind the engine runs.
#[derive(Clone, Debug)]
pub(crate) struct Program {
    pub(crate) roles: Vec<PlanRole>,
    pub(crate) tests: Vec<Test>,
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

/// The program of `plan` when it fits the declarations; else `ContextMismatch` for the first
/// role, in plan order, with a problem, then for the first node, in plan order, that names a
/// role the plan does not bind.
pub(crate) fn fit(
    plan: &Plan,
    registry: &Registry,
    dut: &DutProfile,
) -> Result<Program, EngineError> {
    let program = program(plan, dut)?;
    let uses = uses(&program);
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

/// The program of the plan. Every node of stage 1 is an action, a wait or a check. A node of a
/// later contract (contract 25 widens the plan) is not run by this engine: the plan does not fit,
/// and the role named is the plan's first role, or the profile's name when the plan binds none.
fn program(plan: &Plan, dut: &DutProfile) -> Result<Program, EngineError> {
    let nodes = |nodes: &[PlanNode]| -> Result<Vec<Node>, EngineError> {
        nodes
            .iter()
            .map(|node| {
                let kind = match &node.kind {
                    PlanNodeKind::Invoke(invoke) => NodeKind::Invoke(invoke.clone()),
                    PlanNodeKind::Wait { duration } => NodeKind::Wait(*duration),
                    PlanNodeKind::Check(observation) => NodeKind::Check(observation.clone()),
                    _ => {
                        let role = plan.roles().first().map(|role| &role.role);
                        return Err(mismatch(role.unwrap_or(&dut.name)));
                    }
                };
                Ok(Node {
                    step: node.step.clone(),
                    kind,
                })
            })
            .collect()
    };
    let tests = plan
        .tests()
        .iter()
        .map(|test| {
            Ok(Test {
                step: test.step.clone(),
                title: test.title.clone(),
                setup: nodes(&test.setup)?,
                body: nodes(&test.body)?,
                teardown: nodes(&test.teardown)?,
            })
        })
        .collect::<Result<_, EngineError>>()?;
    Ok(Program {
        roles: plan.roles().to_vec(),
        tests,
    })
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
fn role_fits(role: &PlanRole, uses: &[Use<'_>], registry: &Registry, dut: &DutProfile) -> bool {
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
/// (S2-C plan W-2; contract 29d gives the engine the role's safe position).
fn safe_fits(role: &PlanRole, kind: &DeviceType, units: &UnitTable) -> bool {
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
    planned: &PlanTestExpr,
    written: &ConditionTest,
    declared: &ValueType,
    units: &UnitTable,
) -> bool {
    match (planned, written) {
        (
            PlanTestExpr::Compare { op, value },
            ConditionTest::Compare {
                op: written_op,
                value: written_value,
            },
        ) => *op == written_op.value && value_fits(value, &written_value.value, declared, units),
        (
            PlanTestExpr::InRange { low, high },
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
/// the verb alone (S2-C plan W-2).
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
