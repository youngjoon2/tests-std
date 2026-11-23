//! The profile's `[identify]` against a plan (description document, 6.2 and 6.4;
//! `hbs_engine.md` 16.11 step 7 and "조건의 묶음"): which calls of a plan the guard reads the
//! run's identity before, and each condition bound to a level reading of a role of the plan.
//!
//! Preflight and the engine's fit use these two and no other rule, so the conditions a run
//! reads are the ones preflight held and a condition that does not bind is a refusal of
//! preflight before anything is opened, not an error of the engine after the simulator started.

use hbs_catalog::{DeviceType, ReadingClass, Registry, SafeLookup};
use hbs_schema::{EffectClass, Name, Origin, Quantity, Spanned, UnitTable, Value, ValueType};
use hbs_script::{Condition, ConditionTest, Operand, ValueExpr};

use crate::node::{Invoke, PlanTestExpr, PlanValue};
use crate::plan::{Plan, PlanRole};
use crate::value::literal;

/// One condition of the profile's `[identify]` bound to the plan (`hbs_engine.md` 16.11
/// "조건의 묶음"): the level reading of a role of the plan it reads, with its arguments, the
/// field, the test with its values bound to the field's type, and what the reading declares of
/// the field's values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityCheck {
    pub role: Name,
    pub reading: Name,
    pub field: Name,
    /// The arguments the condition writes, in its order, then every parameter of the reading
    /// it does not write that declares a default, with that default, in declared order (the
    /// rule of a line's arguments, 3.4).
    pub args: Vec<(Name, Value)>,
    /// The test with every value written ([`PlanValue::Literal`]), bound to the field's type.
    pub test: PlanTestExpr,
    /// The origin the reading declares: only that origin shows a match.
    pub origin: Origin,
    /// The words of the field that mean "not known".
    pub not_known: Vec<Name>,
}

/// The type of the plan's role `role` in `registry`, with the role.
fn role_of<'r, 'p>(
    plan: &'p Plan,
    registry: &'r Registry,
    role: &Name,
) -> Option<(&'p PlanRole, &'r DeviceType)> {
    let planned = plan.roles().iter().find(|planned| planned.role == *role)?;
    Some((planned, registry.type_by_id(&planned.type_id)?))
}

/// Whether the guard reads the run's identity before the call `invoke` of a line of `plan`, or
/// before the release of the holding it takes (`hbs_engine.md` 16.11 step 7, 16.10 H2): its verb
/// is `destructive` for the role (`DeviceType::effect_of` with the role's position), or it is a
/// verb of a state pair that is not the role's safe verb and the role's safe verb, which the
/// scope's end calls through the guard to release that holding, is `destructive` for the role.
/// A call of a role the plan does not bind, or of a type `registry` does not hold, reads none.
pub fn needs_identity(plan: &Plan, registry: &Registry, invoke: &Invoke) -> bool {
    // A vendor name does not inherit the effect or state pair of an ordinary verb.
    if invoke.vendor.is_some() {
        return false;
    }
    let Some((planned, kind)) = role_of(plan, registry, &invoke.role) else {
        return false;
    };
    let position = planned.position.as_ref();
    let destructive =
        |verb: &Name| kind.effect_of(verb, position) == Some(EffectClass::Destructive);
    if destructive(&invoke.verb) {
        return true;
    }
    let SafeLookup::Reach(state) = kind.safe_for(position) else {
        return false;
    };
    let holds = kind
        .verb(&invoke.verb)
        .is_some_and(|verb| verb.pair.is_some() && verb.name != state.verb);
    holds && destructive(&state.verb)
}

/// The condition bound to the plan (`hbs_engine.md` 16.11 "조건의 묶음"), or `None` when it does
/// not bind: its left side is a level reading of a role of `plan` whose type `registry` holds,
/// its field is the one it names, or the reading's default field, or the reading's one field,
/// every argument it writes is a parameter of the reading and binds to that parameter's type,
/// every required parameter it does not write declares a default, and its test is one of a
/// level (not "it happens") whose values bind to the field's type. A value binds as a line's
/// written value binds (3.3, `value::literal`); `contains` and `matches` take a text.
pub fn identity_check(
    condition: &Condition,
    plan: &Plan,
    registry: &Registry,
) -> Option<IdentityCheck> {
    let Operand::Reading { role, .. } = &condition.left else {
        return None;
    };
    let (_, kind) = role_of(plan, registry, &role.value)?;
    identity_check_for_type(condition, kind, registry.units())
}

/// Bind the same condition for a role on an opened bench without an authored test selection.
pub fn identity_check_for_type(
    condition: &Condition,
    kind: &DeviceType,
    units: &UnitTable,
) -> Option<IdentityCheck> {
    let Operand::Reading {
        role,
        reading,
        field,
        args,
    } = &condition.left
    else {
        return None;
    };
    let declared = kind.reading(&reading.value)?;
    if declared.class != ReadingClass::Level {
        return None;
    }
    let field = match (
        field,
        declared.default_field.as_ref(),
        declared.fields.as_slice(),
    ) {
        (Some(field), _, _) => field.value.clone(),
        (None, Some(default), _) => default.clone(),
        (None, None, [single]) => single.name.clone(),
        _ => return None,
    };
    let field_decl = declared
        .fields
        .iter()
        .find(|candidate| candidate.name == field)?;
    let mut bound: Vec<(Name, Value)> = Vec::new();
    for argument in args {
        let param = declared
            .params
            .iter()
            .find(|param| param.name == argument.name.value)?;
        if bound.iter().any(|(name, _)| *name == param.name) {
            return None;
        }
        let value = literal(&argument.value, &param.value_type, units).ok()?;
        bound.push((param.name.clone(), value));
    }
    for param in &declared.params {
        if bound.iter().any(|(name, _)| *name == param.name) {
            continue;
        }
        match &param.default {
            Some(default) => bound.push((param.name.clone(), default.clone())),
            None if param.required => return None,
            None => {}
        }
    }
    let test = test_of(&condition.test, &field_decl.value_type, units)?;
    Some(IdentityCheck {
        role: role.value.clone(),
        reading: reading.value.clone(),
        field,
        args: bound,
        test,
        origin: declared.origin,
        not_known: field_decl.not_known.clone(),
    })
}

/// The test of a condition with its values bound to the field's type `declared`: `OP value`,
/// `OP center +- tolerance` (the tolerance a quantity of the table), `in low .. high`,
/// `contains TEXT`, `matches PATTERN`. `None` for "it happens", a form this version does not
/// know, and a value that does not bind.
fn test_of(
    written: &ConditionTest,
    declared: &ValueType,
    units: &UnitTable,
) -> Option<PlanTestExpr> {
    let one = |value: &Spanned<ValueExpr>, declared: &ValueType| {
        literal(value, declared, units).ok().map(PlanValue::Literal)
    };
    match written {
        ConditionTest::Compare { op, value } => match &value.value {
            ValueExpr::Toleranced { center, tolerance } => {
                let ValueExpr::Quantity { number, unit } = &tolerance.value else {
                    return None;
                };
                let unit = units.lookup(&unit.value)?;
                Some(PlanTestExpr::Near {
                    op: op.value,
                    center: one(center.as_ref(), declared)?,
                    tolerance: PlanValue::Literal(Value::Quantity(Quantity {
                        value: *number,
                        unit: unit.clone(),
                    })),
                })
            }
            _ => Some(PlanTestExpr::Compare {
                op: op.value,
                value: one(value, declared)?,
            }),
        },
        ConditionTest::InRange { low, high } => Some(PlanTestExpr::InRange {
            low: one(low, declared)?,
            high: one(high, declared)?,
        }),
        ConditionTest::Contains(value) => {
            Some(PlanTestExpr::Contains(one(value, &ValueType::Text)?))
        }
        ConditionTest::Matches(value) => Some(PlanTestExpr::Matches(one(value, &ValueType::Text)?)),
        _ => None,
    }
}

/// Bind a declared bench role before a test file is selected. This supplies the safe verb
/// and its declared confirmation to an idle session. No test, source span or run is created.
pub fn bench_role(role: &hbs_bench::Role, registry: &Registry) -> Option<PlanRole> {
    use crate::{Observation, ObservedReading, ObservedSource, PlanSafe, RoleSafe};
    let hbs_catalog::TypeLookup::Found(kind) = registry.lookup(&role.type_name) else {
        return None;
    };
    if role.needs.iter().any(|group| !kind.groups.contains(group)) {
        return None;
    }
    let position = role.safe.as_ref().map(|word| word.value.clone());
    let safe = match kind.safe_for(position.as_ref()) {
        SafeLookup::Reach(state) => {
            let verb = kind.verb(&state.verb)?;
            let Operand::Bare(member) = &state.confirm.left else {
                return None;
            };
            let reading = kind.reading(&member.value)?;
            let [field] = reading.fields.as_slice() else {
                return None;
            };
            if reading.class != ReadingClass::Level
                || reading.derived.is_some()
                || field.name != reading.name
                || reading
                    .params
                    .iter()
                    .any(|p| p.required && p.default.is_none())
            {
                return None;
            }
            let args = reading
                .params
                .iter()
                .filter_map(|p| {
                    p.default
                        .clone()
                        .map(|v| (p.name.clone(), PlanValue::Literal(v)))
                })
                .collect();
            let confirm = Observation {
                source: ObservedSource::Reading(ObservedReading {
                    role: role.name.clone(),
                    reading: reading.name.clone(),
                    field: field.name.clone(),
                    args,
                    class: reading.class,
                    poll_period: reading.poll_period,
                    effective_period: None,
                }),
                test: test_of(&state.confirm.test, &field.value_type, registry.units())?,
            };
            RoleSafe::Reach(PlanSafe {
                verb: verb.name.clone(),
                effect: kind.effect_of(&verb.name, position.as_ref())?,
                confirm,
            })
        }
        SafeLookup::Nothing => RoleSafe::Nothing,
        SafeLookup::NoneDeclared => RoleSafe::NoneDeclared,
        _ => return None,
    };
    Some(PlanRole {
        role: role.name.clone(),
        type_id: kind.id.clone(),
        position,
        safe,
    })
}

/// An external command may request a destructive verb only when it declared
/// that effect. Its reachable roles then need the profile's identification checks.
pub fn code_needs_identity(registry: &Registry, id: &hbs_catalog::CommandId) -> bool {
    matches!(registry.command(&id.name),hbs_catalog::CommandLookup::Found(def) if def.id==*id &&
        matches!(&def.effects,hbs_catalog::Effects::Declared(effects) if effects.contains(&hbs_schema::EffectClass::Destructive)))
}
