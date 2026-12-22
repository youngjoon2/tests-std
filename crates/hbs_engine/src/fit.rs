//! Fitting a runnable plan to the declarations the engine was given (description document,
//! sections 3 and 16.11 "조건의 묶음"), and the roles a run opens (section 16.9).
//!
//! A plan was built against some registry and some DUT profile; the engine may be given others.
//! [`fit`] checks every role and every line of the plan against the declarations the engine
//! holds, so that the guard and the judging rules never fail to find what a line names: the
//! role in the profile with the type of the plan, the type in the registry by its exact id, the
//! safe state as the type declares it for the role's position, the verbs (with a side known for
//! the role), readings, fields, arguments and poll periods of every line, the streams of every
//! `start`, and the conditions of `[identify]` when the plan holds a call that needs the
//! identity (`hbs_plan::needs_identity`: a `destructive` call, or a holding the scope's end
//! releases with a `destructive` safe verb). The first role with a problem is the answer. The
//! values of the arguments and the limits are not looked at here: the guard holds every call
//! against the profile when it is made.
//!
//! The engine walks the plan IR of contract 25 itself: nothing is lowered. A form this version
//! does not know (a later variant of one of the non-exhaustive enumerations of contract 25) is
//! answered before the fit with the error that names no role, `UnexpectedInput` (section 16.2,
//! plan 9: S1-11 F5). An event reading is observed only where the design lets it be: by a
//! window's `expect` or `never`, a `let` in a window, a `watch never` (E9, design 6.6); the
//! planner refuses the other places, and a plan that holds one does not fit. A derived reading
//! (`console.number`) is computed by its extractor (`hbs_catalog::extract`, section 3.1): a plan
//! that observes one fits when its line names the declared reading and gives the extractor's
//! inputs known values (a pattern the extractor reads, a unit); a derived reading whose
//! declaration the extractor cannot read is not run (`Unsupported` with `DerivedReading`). Nor
//! does the engine run a role whose type breaks the rule of safe verbs
//! (`hbs_catalog::safe_verb_faults`, the decoder's rule, `SafeVerbRule`), or a `start` with
//! arguments (`StartArguments`, bundle B's named limit 7).
//!
//! Only what the run applies is looked at (FR judgment 96, FR-ALL-06, section 3.1): the tests
//! the selection chose that are not skipped (`duts`, `needs`: a skipped test has no nodes), and
//! the file `setup` and `teardown` of a file with such a test. A test the selection left out
//! holds nothing that stops the run of the chosen ones, a form this version does not know
//! included. The roles of the plan are fitted all, as the `uses` lines bind them, and the rule
//! of safe verbs is held for each of them: it is about a role's type, not about a line.

use hbs_bench::DutProfile;
use hbs_catalog::extract::{NumberPattern, PATTERN, UNIT, number_source};
use hbs_catalog::{DeviceType, Param, ReadingClass, Registry, SafeLookup, safe_verb_faults};
use hbs_plan::program::live::LiveBound;
use hbs_plan::session::{HandleField, HandleRead, PlanSessionStart};
use hbs_plan::step_slot::{SlotEntry, StepSlot};
use hbs_plan::{
    Observation, ObserveMode, ObservedReading, ObservedSource, Plan, PlanNode, PlanNodeKind,
    PlanRole, PlanTestExpr, PlanValue, PlanWindow, RoleSafe, RunnablePlan, WindowEntry,
    identity_check, needs_identity,
};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, UnitTable, Value, human_text};
use hbs_script::{Condition, Operand};

use crate::engine::{EngineError, UnsupportedCause};
use crate::guard::IdentityCheck;
use crate::value::{self, Slots, bind_test};

/// What the fit found: per role of the plan (plan order) its type and safe state, the bound
/// conditions of `[identify]` (empty when the plan has no call that needs the identity or the
/// profile no `[identify]`), and the roles the run opens ([`crate::roles_to_open`]).
#[derive(Clone, Debug)]
pub(crate) struct Fitted {
    pub(crate) roles: Vec<RoleFit>,
    pub(crate) identify: Vec<IdentityCheck>,
    pub(crate) open: Vec<Name>,
}

/// A role of the plan with its type (an index into the registry's types), the safe position
/// word the profile gives it, and its safe state.
#[derive(Clone, Debug)]
pub(crate) struct RoleFit {
    pub(crate) role: Name,
    pub(crate) kind: usize,
    pub(crate) position: Option<Name>,
    pub(crate) safe: SafeFit,
}

/// What the end safing sends a role.
#[derive(Clone, Debug)]
pub(crate) enum SafeFit {
    /// The safe verb and the observation that confirms it.
    Reach {
        verb: Name,
        confirm: Box<Observation>,
    },
    /// The role's position sends nothing (OD-64 (a)).
    Nothing(Name),
    /// The type declares no safe state.
    NoneDeclared,
}

/// Something a line asks of a role.
pub(crate) enum Use<'p> {
    Code(&'p hbs_catalog::CommandId, &'p [(Name, Name)]),
    Invoke(&'p hbs_plan::Invoke),
    Observe(&'p ObservedReading),
    Start(&'p hbs_plan::PlanStart),
    /// A session's `start` (ADR 0061).
    Session(&'p PlanSessionStart),
    /// A read of a session's handle.
    Handle(&'p HandleRead),
    /// A session's `update`.
    Update,
    /// A role a `call` binds to a role parameter of its group.
    Bound(&'p Name),
    /// A form this version does not know (a later variant of a `#[non_exhaustive]` enum of
    /// contract 25: a node, a source, a test, a value). It names no role (plan 9, S1-11 F5).
    Unknown,
    /// A form of contract change P3-C1 this stage does not run: a secret value. The planner
    /// refuses it (`not-in-this-stage`); a runnable plan that holds one anyway is not started.
    NotInThisStage,
}

impl Use<'_> {
    fn role(&self) -> Option<&Name> {
        match self {
            Use::Invoke(invoke) => Some(&invoke.role),
            Use::Observe(reading) => Some(&reading.role),
            Use::Start(start) => Some(&start.role),
            Use::Session(start) => Some(&start.role),
            Use::Handle(read) => Some(&read.role),
            Use::Bound(role) => Some(role),
            Use::Code(..) | Use::Update | Use::Unknown | Use::NotInThisStage => None,
        }
    }
}

/// The answer to a plan with a form of contract change P3-C1 (package P3-N1) the engine does not
/// run yet (P3-N4, P3-N6).
const NOT_IN_THIS_STAGE: &str = "not in this stage: the engine does not run sensitive readings, secrets, table arguments or sessions that leave artifacts yet";

/// The declared session a line starts.
fn started<'r>(
    start: &PlanSessionStart,
    plan: &Plan,
    registry: &'r Registry,
) -> Option<&'r hbs_catalog::session::Session> {
    let role = plan.roles().iter().find(|role| role.role == start.role)?;
    let kind = registry.type_by_id(&role.type_id)?;
    kind.resources.session(&start.session)
}

/// Whether a line of the parts the run applies uses a session.
fn uses_sessions(runnable: &RunnablePlan) -> bool {
    selected_uses(runnable)
        .iter()
        .any(|used| matches!(used, Use::Session(_) | Use::Handle(_) | Use::Update))
}

/// The engine runs sessions on a simulated run only: a run whose session is armed and whose plan
/// uses one is not started. Nor is one of a live plan (ADR 0076): its lines are known only as it
/// runs, and the preflight of a bench run holds them all before anything is armed.
pub(crate) fn sessions_simulated(
    runnable: &RunnablePlan,
    config: crate::RunConfig,
) -> Result<(), EngineError> {
    if config.requires_arming() && runnable.plan().is_live() {
        return Err(EngineError::UnexpectedInput {
            detail: "a Python or CSV test does not run on a bench yet".to_owned(),
        });
    }
    if config.requires_arming() && uses_sessions(runnable) {
        return Err(EngineError::UnexpectedInput {
            detail: "not in this stage: the engine does not run sessions on a bench yet".to_owned(),
        });
    }
    Ok(())
}

/// Whether a line starts a session that reads a table file or may leave a file (contract change
/// P3-C1): what it needs of the host is not in this stage.
fn starts_with_files(uses: &[Use<'_>], plan: &Plan, registry: &Registry) -> bool {
    uses.iter().any(|used| match used {
        Use::Session(start) => started(start, plan, registry)
            .is_some_and(|session| !session.tables.is_empty() || !session.artifacts.is_empty()),
        _ => false,
    })
}

/// Whether the session a line starts is `destructive`: the guard reads the identity before it.
fn destroys(start: &PlanSessionStart, plan: &Plan, registry: &Registry) -> bool {
    started(start, plan, registry)
        .is_some_and(|session| session.effect == hbs_schema::EffectClass::Destructive)
}

/// Whether a line of the plan reads a sensitive reading of its role's type (contract change
/// P3-C1): a form this stage does not run.
fn reads_sensitive(uses: &[Use<'_>], plan: &Plan, registry: &Registry) -> bool {
    uses.iter().any(|used| {
        let Use::Observe(reading) = used else {
            return false;
        };
        plan.roles()
            .iter()
            .find(|role| role.role == reading.role)
            .and_then(|role| registry.type_by_id(&role.type_id))
            .is_some_and(|kind| kind.resources.is_sensitive(&reading.reading))
    })
}

/// The fit of `plan`, over the parts the run applies ([`applied`]). First the forms:
/// `UnexpectedInput` for a plan that holds a form this version does not know (it names no
/// role). Then the fit: `ContextMismatch` for the role of the first line that observes an event
/// reading where the design does not let it, `UnexpectedInput` for a plan whose line that reads
/// over time reads a `$name` or a `call` (FR judgment D-4), then `ContextMismatch` for the
/// first role, in plan order, with a problem, then for the first line, in plan order, that
/// names a role the plan does not bind, then for the first `[identify]` condition that does not
/// bind. Last what this engine does not run: `Unsupported` for the first role, in
/// plan order, that a line observes a derived reading of whose declaration the extractor cannot
/// read (the first such line's reading), whose type breaks the rule of safe verbs, or that a
/// `start` with arguments names (in that order).
pub(crate) fn fit(
    runnable: &RunnablePlan,
    registry: &Registry,
    dut: &DutProfile,
) -> Result<Fitted, EngineError> {
    let plan = runnable.plan();
    let parts = applied(runnable);
    let uses = part_uses(&parts);
    // Contract change P3-C1 (package P3-N1): the planner refuses these forms
    // (`not-in-this-stage`); a runnable plan that holds one anyway is not started.
    if uses.iter().any(|used| matches!(used, Use::NotInThisStage))
        || reads_sensitive(&uses, plan, registry)
        || starts_with_files(&uses, plan, registry)
    {
        return Err(EngineError::UnexpectedInput {
            detail: NOT_IN_THIS_STAGE.to_owned(),
        });
    }
    if uses.iter().any(|used| matches!(used, Use::Unknown)) {
        return Err(EngineError::UnexpectedInput {
            detail: "the plan holds a form of contract 25 this engine does not know".to_owned(),
        });
    }
    for used in &uses {
        if let Use::Code(id, _) = used
            && !matches!(registry.command(&id.name),hbs_catalog::CommandLookup::Found(def) if def.id==**id && matches!(def.kind,hbs_catalog::CommandKind::Code{..}))
        {
            return Err(crate::run::unexpected(
                "plan and registry differ on an external command",
            ));
        }
    }
    if let Some(role) = misplaced_event(&parts) {
        return Err(mismatch(role));
    }
    if unsampled(&parts) {
        return Err(crate::run::unexpected(
            "a line that reads its source over time reads a $name or a call (FR judgment D-4)",
        ));
    }
    let mut roles = Vec::new();
    for role in plan.roles() {
        let fitted = role_fit(role, &uses, registry, dut).ok_or_else(|| mismatch(&role.role))?;
        roles.push(fitted);
    }
    for role in uses.iter().filter_map(Use::role) {
        if !plan.roles().iter().any(|bound| bound.role == *role) {
            return Err(mismatch(role));
        }
    }
    // A call the guard reads the identity before: a `destructive` one, or one whose holding
    // the scope's end releases with a `destructive` safe verb (section 16.11 step 7, H2). The
    // rule is the planner's, so preflight held the same conditions.
    let destructive = |invoke: &hbs_plan::Invoke| needs_identity(plan, registry, invoke);
    let identify = if plan.is_live() {
        // Its lines are not known yet: conditions that do not bind leave a call that needs them
        // refused ([`live`]).
        dut.identify
            .iter()
            .map(|condition| bind_identity(condition, plan, registry))
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default()
    } else if uses.iter().any(|used| match used {
        Use::Invoke(invoke) => destructive(invoke),
        Use::Session(start) => destroys(start, plan, registry),
        Use::Code(id, _) => hbs_plan::code_needs_identity(registry, id),
        _ => false,
    }) {
        dut.identify
            .iter()
            .map(|condition| bind_identity(condition, plan, registry))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    if let Some((role, member, cause)) = unsupported(&roles, &uses, registry) {
        return Err(EngineError::Unsupported {
            role: role.clone(),
            member,
            cause,
        });
    }
    let open = open_roles(runnable, dut, registry, &destructive);
    Ok(Fitted {
        roles,
        identify,
        open,
    })
}

/// Whether a line a running test asks for (ADR 0076) fits the declarations the run was fitted
/// to, by the rules [`fit`] holds a planned line to.
pub(crate) fn live(
    bound: &LiveBound,
    plan: &Plan,
    registry: &Registry,
    fitted: &Fitted,
) -> Result<(), LocalizedText> {
    let mut uses = Vec::new();
    match bound {
        LiveBound::Node(node) => node_uses(std::slice::from_ref(node), &mut uses),
        LiveBound::Entry(SlotEntry::Observer(observer)) => {
            observation_uses(&observer.observation, &mut uses);
        }
        LiveBound::Entry(SlotEntry::EndRead(read)) => {
            observation_uses(&read.observation, &mut uses);
        }
        LiveBound::Entry(_) => uses.push(Use::Unknown),
    }
    let misfit = |role: &Name| {
        human_text!(
            "the line does not fit what the role {} declares",
            "줄이 역할 {}의 선언과 맞지 않음",
            role.as_str()
        )
    };
    for used in &uses {
        let Some(role) = used.role() else {
            return Err(human_text!(
                "a line of this form does not run in a Python or CSV test",
                "이 꼴의 줄은 파이썬과 CSV 테스트에서 실행하지 않음"
            ));
        };
        let found = fitted.roles.iter().find(|fit| fit.role == *role);
        let kind = found.and_then(|fit| registry.types().get(fit.kind));
        let (Some(found), Some(kind)) = (found, kind) else {
            return Err(misfit(role));
        };
        let fits = match used {
            Use::Invoke(invoke) => {
                if needs_identity(plan, registry, invoke) && fitted.identify.is_empty() {
                    return Err(human_text!(
                        "{} changes the device for good and the profile has no [identify] to check it by",
                        "{}은 되돌릴 수 없는 동작인데 프로필에 장비를 확인할 [identify]가 없음",
                        invoke.verb.as_str()
                    ));
                }
                invoke_fits(invoke, kind, found.position.as_ref())
            }
            Use::Observe(reading) => {
                reading_fits(reading, kind) && !kind.resources.is_sensitive(&reading.reading)
            }
            _ => false,
        };
        if !fits {
            return Err(misfit(role));
        }
    }
    Ok(())
}

pub(crate) fn bench(registry: &Registry, dut: &DutProfile) -> Result<Fitted, EngineError> {
    let mut roles = Vec::new();
    for declared in &dut.roles {
        let role =
            hbs_plan::bench_role(declared, registry).ok_or_else(|| mismatch(&declared.name))?;
        roles.push(role_fit(&role, &[], registry, dut).ok_or_else(|| mismatch(&declared.name))?);
    }
    if let Some((role, member, cause)) = unsupported(&roles, &[], registry) {
        return Err(EngineError::Unsupported {
            role: role.clone(),
            member,
            cause,
        });
    }
    let open = roles.iter().map(|r| r.role.clone()).collect();
    Ok(Fitted {
        roles,
        open,
        identify: Vec::new(),
    })
}

/// What this engine does not run, for the first role, in plan order, that has one (decision
/// 47's C8, stage 3's gate item I3 and bundle B's named limit 7): the derived reading the
/// first line the run applies, in plan order, that observes one of the role's derived readings
/// names, when the extractor cannot read its declaration
/// (`hbs_catalog::extract::number_source`: another extractor word, inputs other than `pattern`
/// and `unit`, a field, a source that is no event reading with a text field); else the verb of
/// the first safe state of the role's type, in declared order, that breaks the rule of safe
/// verbs (`hbs_catalog::safe_verb_faults`: the type, every position, not the role's position
/// only, so that a hand-built type the decoder would refuse is refused here whatever position
/// the role names); else the stream of the first `start`, in plan order, that gives the stream
/// arguments (the engine sends none).
fn unsupported<'r>(
    roles: &'r [RoleFit],
    uses: &[Use<'_>],
    registry: &Registry,
) -> Option<(&'r Name, Name, UnsupportedCause)> {
    roles.iter().find_map(|role| {
        let kind = registry.types().get(role.kind)?;
        let derived = uses.iter().find_map(|used| match used {
            Use::Observe(observed) if observed.role == role.role => kind
                .reading(&observed.reading)
                .is_some_and(|reading| {
                    reading.derived.is_some() && number_source(kind, reading).is_none()
                })
                .then(|| observed.reading.clone()),
            _ => None,
        });
        if let Some(reading) = derived {
            return Some((&role.role, reading, UnsupportedCause::DerivedReading));
        }
        if let Some(fault) = safe_verb_faults(&kind.safe, &kind.verbs).into_iter().next() {
            return Some((&role.role, fault.verb, UnsupportedCause::SafeVerbRule));
        }
        uses.iter().find_map(|used| match used {
            Use::Start(start) if start.role == role.role && !start.args.is_empty() => Some((
                &role.role,
                start.stream.clone(),
                UnsupportedCause::StartArguments,
            )),
            _ => None,
        })
    })
}

fn mismatch(role: &Name) -> EngineError {
    EngineError::ContextMismatch { role: role.clone() }
}

/// Rules 1 to 5 of section 3 for one role: the profile, the registry, the safe state, and every
/// line that names the role.
fn role_fit(
    role: &PlanRole,
    uses: &[Use<'_>],
    registry: &Registry,
    dut: &DutProfile,
) -> Option<RoleFit> {
    let declared = dut
        .roles
        .iter()
        .find(|declared| declared.name == role.role)?;
    if declared.type_name != role.type_id.name {
        return None;
    }
    let (index, kind) = registry
        .types()
        .iter()
        .enumerate()
        .find(|(_, kind)| kind.id == role.type_id)?;
    let position = declared.safe.as_ref().map(|word| word.value.clone());
    if role.position != position {
        return None;
    }
    let safe = safe_fit(role, kind, position.as_ref(), registry.units())?;
    let fits = uses
        .iter()
        .filter(|used| used.role() == Some(&role.role))
        .all(|used| match used {
            Use::Invoke(invoke) => invoke_fits(invoke, kind, position.as_ref()),
            Use::Observe(reading) => reading_fits(reading, kind),
            Use::Start(start) => kind
                .stream(&start.stream)
                .is_some_and(|stream| args_fit(&start.args, &stream.params)),
            Use::Session(start) => kind
                .resources
                .session(&start.session)
                .is_some_and(|session| args_fit(&start.args, &session.params)),
            Use::Handle(read) => kind
                .resources
                .session(&read.session)
                .is_some_and(|session| match &read.field {
                    HandleField::State => true,
                    HandleField::Field(field) => {
                        session.fields.iter().any(|of| of.field.name == *field)
                    }
                }),
            Use::Code(..) | Use::Bound(_) | Use::Update | Use::Unknown | Use::NotInThisStage => {
                true
            }
        });
    fits.then_some(RoleFit {
        role: role.role.clone(),
        kind: index,
        position,
        safe,
    })
}

/// Whether the plan's safe state of the role is the type's safe state for the role's position:
/// the safe verb and its effect class for the role, and the confirm condition as an observation
/// of the role (the reading the bare name names, its one field, its poll period, the operator
/// and the values bound as written); or the position that sends nothing; or no safe state.
fn safe_fit(
    role: &PlanRole,
    kind: &DeviceType,
    position: Option<&Name>,
    units: &UnitTable,
) -> Option<SafeFit> {
    match (kind.safe_for(position), &role.safe) {
        (SafeLookup::Reach(state), RoleSafe::Reach(planned)) => {
            let effect = kind.effect_of(&state.verb, position)?;
            if planned.verb != state.verb || planned.effect != effect {
                return None;
            }
            let Operand::Bare(reading) = &state.confirm.left else {
                return None;
            };
            let ObservedSource::Reading(observed) = &planned.confirm.source else {
                return None;
            };
            if observed.role != role.role || observed.reading != reading.value {
                return None;
            }
            if observed.class != ReadingClass::Level || !reading_fits(observed, kind) {
                return None;
            }
            let declared = kind.reading(&reading.value)?;
            let field = match declared.fields.as_slice() {
                [single] if single.name == declared.name => single,
                _ => return None,
            };
            let written = bind_test(&state.confirm.test, &field.value_type, units)?;
            let planned_test = literal_test(&planned.confirm.test)?;
            (observed.field == field.name && written == planned_test).then(|| SafeFit::Reach {
                verb: state.verb.clone(),
                confirm: Box::new(planned.confirm.clone()),
            })
        }
        (SafeLookup::Nothing, RoleSafe::Nothing) => position.cloned().map(SafeFit::Nothing),
        (SafeLookup::NoneDeclared, RoleSafe::NoneDeclared) => Some(SafeFit::NoneDeclared),
        _ => None,
    }
}

/// A test whose operands are all written values, resolved.
fn literal_test(test: &PlanTestExpr) -> Option<value::Test> {
    let literal = |value: &PlanValue| match value {
        PlanValue::Literal(value) => Some(value.clone()),
        _ => None,
    };
    Some(match test {
        PlanTestExpr::Compare { op, value } => value::Test::Compare {
            op: *op,
            value: literal(value)?,
        },
        PlanTestExpr::InRange { low, high } => value::Test::InRange {
            low: literal(low)?,
            high: literal(high)?,
        },
        _ => return None,
    })
}

/// Whether the argument names are the declared parameters and every required parameter is
/// there.
fn args_fit(args: &[(Name, PlanValue)], params: &[Param]) -> bool {
    let declared = args
        .iter()
        .all(|(name, _)| params.iter().any(|param| param.name == *name));
    let complete = params
        .iter()
        .filter(|param| param.required)
        .all(|param| args.iter().any(|(name, _)| *name == param.name));
    declared && complete
}

/// Rules 4 and 5 for an action: the verb is the type's and its side is known for the role
/// (`effect_of`), the argument names are the verb's parameters and every required parameter is
/// there, and every reading the verb reads before it is called is a level reading of the type.
/// A vendor action is described by no declaration of the type.
fn invoke_fits(invoke: &hbs_plan::Invoke, kind: &DeviceType, position: Option<&Name>) -> bool {
    if invoke.vendor.is_some() {
        return false;
    }
    let Some(verb) = kind.verb(&invoke.verb) else {
        return false;
    };
    let fresh = verb.requires_fresh.iter().all(|reading| {
        kind.reading(reading)
            .is_some_and(|reading| reading.class == ReadingClass::Level)
    });
    kind.effect_of(&invoke.verb, position).is_some()
        && args_fit(&invoke.args, &verb.params)
        && fresh
}

/// Rule 4 for an observation: a reading of the type of the plan's class, with the poll period
/// the plan holds for a level, the field, and arguments that are its parameters. The arguments
/// of an event reading that is not derived are its filters (E4): each names the field it
/// narrows. A derived reading (`console.number`, `hbs_catalog.md` 16.4) has no field: the line
/// reads the reading itself, as the planner names it (its own name), and its arguments are the
/// extractor's inputs, not filters, with values known before the run ([`inputs_fit`]). One whose
/// declaration the extractor cannot read fits so, and is not run ([`unsupported`]).
fn reading_fits(observed: &ObservedReading, kind: &DeviceType) -> bool {
    kind.reading(&observed.reading).is_some_and(|reading| {
        let derived = reading.derived.is_some();
        let filters = reading.class != ReadingClass::Event
            || derived
            || observed.args.iter().all(|(name, _)| {
                reading
                    .params
                    .iter()
                    .any(|param| param.name == *name && param.filter.is_some())
            });
        let field = reading
            .fields
            .iter()
            .any(|field| field.name == observed.field)
            || (derived && reading.fields.is_empty() && observed.field == reading.name);
        reading.class == observed.class
            && (reading.class != ReadingClass::Level || reading.poll_period == observed.poll_period)
            && field
            && args_fit(&observed.args, &reading.params)
            && filters
            && (!derived || inputs_fit(observed, kind, reading))
    })
}

/// The extractor's inputs of an observed derived reading whose declaration it reads
/// (`hbs_catalog::extract::number_source`): the planner gives both a value the run knows before
/// it starts (written, a `$dut.` value, a default), a pattern `NumberPattern::parse` takes and a
/// unit (section 3.1, `pattern-invalid` of `hbs_plan.md` 4.12). A derived reading whose
/// declaration the extractor cannot read has no inputs to look at here ([`unsupported`]).
fn inputs_fit(
    observed: &ObservedReading,
    kind: &DeviceType,
    reading: &hbs_catalog::Reading,
) -> bool {
    if number_source(kind, reading).is_none() {
        return true;
    }
    let known = |input: &str| {
        observed
            .args
            .iter()
            .find(|(name, _)| name.as_str() == input)
            .and_then(|(_, value)| match value {
                PlanValue::Literal(value)
                | PlanValue::Dut { value, .. }
                | PlanValue::Default(value) => Some(value),
                _ => None,
            })
    };
    matches!(known(PATTERN), Some(Value::Text(text)) if NumberPattern::parse(text).is_ok())
        && matches!(known(UNIT), Some(Value::Unit(_)))
}

/// The role an observation names when it reads an event reading.
fn event_role(source: &ObservedSource) -> Option<&Name> {
    match source {
        ObservedSource::Reading(reading) if reading.class == ReadingClass::Event => {
            Some(&reading.role)
        }
        _ => None,
    }
}

/// The role of the first window line that observes an event reading with `always` or `for D`.
fn misplaced_in_windows(windows: &[PlanWindow]) -> Option<&Name> {
    windows
        .iter()
        .flat_map(|window| &window.entries)
        .find_map(|entry| match entry {
            WindowEntry::Observer(observer) => {
                let role = event_role(&observer.observation.source)?;
                let allowed = observer.hold.is_none()
                    && matches!(observer.mode, ObserveMode::Expect | ObserveMode::Never);
                (!allowed).then_some(role)
            }
            WindowEntry::Let(_) | WindowEntry::Ordered(_) => None,
        })
}

/// The role of the first line under a step's slot that observes an event reading where the
/// design does not let it: `always` or `for D` (as in a window), an end read (ADR 0067: a level
/// only, `at-end-needs-level`).
fn misplaced_in_slot(slot: &StepSlot) -> Option<&Name> {
    slot.entries.iter().find_map(|entry| match entry {
        SlotEntry::Observer(observer) => {
            let role = event_role(&observer.observation.source)?;
            let allowed = observer.hold.is_none()
                && matches!(observer.mode, ObserveMode::Expect | ObserveMode::Never);
            (!allowed).then_some(role)
        }
        SlotEntry::EndRead(read) => event_role(&read.observation.source),
        SlotEntry::Ordered(_) | SlotEntry::Let(_) => None,
    })
}

/// The role of the first line of `nodes` that observes an event reading where the design does
/// not let it.
fn misplaced_in_nodes(nodes: &[PlanNode]) -> Option<&Name> {
    nodes.iter().find_map(|node| match &node.kind {
        PlanNodeKind::Invoke(invoke) => misplaced_in_windows(&invoke.windows),
        PlanNodeKind::Check(observation) => event_role(&observation.source),
        PlanNodeKind::WaitUntil { observation, .. } => event_role(&observation.source),
        PlanNodeKind::Let { reading, .. } => event_role(reading),
        PlanNodeKind::Window(window) => misplaced_in_windows(std::slice::from_ref(window)),
        PlanNodeKind::Start(start) => misplaced_in_windows(&start.windows),
        PlanNodeKind::StartSession(start) => misplaced_in_windows(&start.windows),
        PlanNodeKind::Update(update) => misplaced_in_windows(&update.windows),
        PlanNodeKind::Call(call) => {
            misplaced_in_nodes(&call.nodes).or_else(|| misplaced_in_windows(&call.windows))
        }
        PlanNodeKind::Step(step) => step
            .slot
            .as_ref()
            .and_then(misplaced_in_slot)
            .or_else(|| misplaced_in_nodes(&step.nodes)),
        PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
            misplaced_in_nodes(nodes)
        }
        _ => None,
    })
}

/// The role of the first line, in plan order, of the parts the run applies that observes an
/// event reading where the design does not let it (E9, design 6.6): an `expect` outside a
/// window, a `wait until`, a `let` outside a window, `always` or `for D` in a window, a `watch
/// always`. The planner refuses each; a plan that holds one does not fit, and the engine has no
/// path for it.
fn misplaced_event<'p>(parts: &[Part<'p>]) -> Option<&'p Name> {
    parts.iter().find_map(|part| match part {
        Part::Nodes(nodes) => misplaced_in_nodes(nodes),
        Part::Test(test) => test
            .watches
            .iter()
            .find_map(|watch| {
                let role = event_role(&watch.observation.source)?;
                (watch.mode != ObserveMode::Never).then_some(role)
            })
            .or_else(|| misplaced_in_nodes(&test.setup))
            .or_else(|| misplaced_in_nodes(&test.body))
            .or_else(|| misplaced_in_nodes(&test.teardown)),
    })
}

/// Whether a source is no reading of a role and no session's handle: a `$name` or a `call`.
fn not_read(source: &ObservedSource) -> bool {
    !matches!(
        source,
        ObservedSource::Reading(_) | ObservedSource::Handle(_)
    )
}

/// Whether a line of `windows` reads a `$name` or a `call`.
fn unsampled_in_windows(windows: &[PlanWindow]) -> bool {
    windows
        .iter()
        .flat_map(|window| &window.entries)
        .any(|entry| match entry {
            WindowEntry::Observer(observer) => not_read(&observer.observation.source),
            WindowEntry::Let(planned) => not_read(&planned.reading),
            WindowEntry::Ordered(ordered) => ordered
                .lines
                .iter()
                .any(|line| not_read(&line.observation.source)),
        })
}

/// Whether a line under a step's slot reads a `$name` or a `call` (ADR 0067): its lines read
/// their sources over the slot's time, and an end read reads its level once at the slot's end.
fn unsampled_in_slot(slot: &StepSlot) -> bool {
    slot.entries.iter().any(|entry| match entry {
        SlotEntry::Observer(observer) => not_read(&observer.observation.source),
        SlotEntry::Ordered(ordered) => ordered
            .lines
            .iter()
            .any(|line| not_read(&line.observation.source)),
        SlotEntry::EndRead(read) => not_read(&read.observation.source),
        SlotEntry::Let(planned) => not_read(&planned.reading),
    })
}

/// Whether a line of `nodes` that reads its source over time (a window line, a `wait until`)
/// reads a `$name` or a `call`.
fn unsampled_in_nodes(nodes: &[PlanNode]) -> bool {
    nodes.iter().any(|node| match &node.kind {
        PlanNodeKind::Invoke(invoke) => unsampled_in_windows(&invoke.windows),
        PlanNodeKind::WaitUntil { observation, .. } => not_read(&observation.source),
        PlanNodeKind::Window(window) => unsampled_in_windows(std::slice::from_ref(window)),
        PlanNodeKind::Start(start) => unsampled_in_windows(&start.windows),
        PlanNodeKind::StartSession(start) => unsampled_in_windows(&start.windows),
        PlanNodeKind::Update(update) => unsampled_in_windows(&update.windows),
        PlanNodeKind::Call(call) => {
            unsampled_in_nodes(&call.nodes) || unsampled_in_windows(&call.windows)
        }
        PlanNodeKind::Step(step) => {
            step.slot.as_ref().is_some_and(unsampled_in_slot) || unsampled_in_nodes(&step.nodes)
        }
        PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
            unsampled_in_nodes(nodes)
        }
        _ => false,
    })
}

/// Whether a line of the parts the run applies that reads its source over time (a window line,
/// a `wait until`, a `watch`) reads a `$name` or a `call` (FR judgment D-4). The planner
/// refuses each (`source-not-sampled`); a plan that holds one does not fit, and the engine has
/// no path for it.
fn unsampled(parts: &[Part<'_>]) -> bool {
    parts.iter().any(|part| match part {
        Part::Nodes(nodes) => unsampled_in_nodes(nodes),
        Part::Test(test) => {
            test.watches
                .iter()
                .any(|watch| not_read(&watch.observation.source))
                || unsampled_in_nodes(&test.setup)
                || unsampled_in_nodes(&test.body)
                || unsampled_in_nodes(&test.teardown)
        }
    })
}

/// One condition of `[identify]`, bound by the planner's rule (section 16.11 "조건의 묶음",
/// `hbs_plan::identity_check`, which preflight uses too): its left side is a level reading of
/// a role of the plan, its arguments are that reading's parameters (the written ones, then
/// every unwritten one with its declared default, in declared order), and its test's values
/// bind to the field's type. A condition that does not bind is `ContextMismatch` with the role
/// it names (the first role of the plan for a left side that names none).
fn bind_identity(
    condition: &Condition,
    plan: &Plan,
    registry: &Registry,
) -> Result<IdentityCheck, EngineError> {
    let role = match &condition.left {
        Operand::Reading { role, .. } => &role.value,
        Operand::Bare(name) => return Err(mismatch(&name.value)),
        _ => {
            let first = plan.roles().first().map(|role| role.role.clone());
            return Err(match first {
                Some(role) => mismatch(&role),
                None => EngineError::UnexpectedInput {
                    detail: "an [identify] condition reads no role".to_owned(),
                },
            });
        }
    };
    let bound = identity_check(condition, plan, registry).ok_or_else(|| mismatch(role))?;
    resolve_identity(role, bound)
}
pub(crate) fn manual_identity(cx: &crate::run::Context) -> Result<Vec<IdentityCheck>, EngineError> {
    cx.dut
        .identify
        .iter()
        .map(|condition| {
            let Operand::Reading { role, .. } = &condition.left else {
                return Err(crate::run::unexpected(
                    "manual identity condition has no declared role",
                ));
            };
            let kind = cx.kind(&role.value)?;
            let bound = hbs_plan::identity_check_for_type(condition, kind, cx.registry.units())
                .ok_or_else(|| mismatch(&role.value))?;
            resolve_identity(&role.value, bound)
        })
        .collect()
}
fn resolve_identity(
    role: &Name,
    bound: hbs_plan::IdentityCheck,
) -> Result<IdentityCheck, EngineError> {
    // Every value of the bound test is written: nothing of the run fills it.
    let (test, _) = value::resolve_test(&bound.test, &Slots::new(0)).map_err(|_| mismatch(role))?;
    Ok(IdentityCheck {
        role: bound.role,
        reading: bound.reading,
        field: bound.field,
        args: bound.args,
        test,
        origin: bound.origin,
        not_known: bound.not_known,
    })
}

/// Every use of a role by the lines of `nodes`, in plan order.
fn node_uses<'p>(nodes: &'p [PlanNode], out: &mut Vec<Use<'p>>) {
    for node in nodes {
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                invoke
                    .args
                    .iter()
                    .for_each(|(_, value)| value_uses(value, out));
                out.push(Use::Invoke(invoke));
                window_uses(&invoke.windows, out);
            }
            PlanNodeKind::Check(observation) => observation_uses(observation, out),
            PlanNodeKind::Step(step) => {
                if let Some(slot) = &step.slot {
                    slot_uses(slot, out);
                }
                node_uses(&step.nodes, out);
            }
            PlanNodeKind::Call(call) => {
                if let hbs_plan::CallOrigin::Code { id } = &call.origin {
                    out.push(Use::Code(id, &call.roles));
                }
                call.args
                    .iter()
                    .for_each(|(_, value)| value_uses(value, out));
                out.extend(call.roles.iter().map(|(_, role)| Use::Bound(role)));
                node_uses(&call.nodes, out);
                window_uses(&call.windows, out);
            }
            PlanNodeKind::WaitUntil {
                observation,
                timeout,
            } => {
                observation_uses(observation, out);
                value_uses(timeout, out);
            }
            PlanNodeKind::Let { reading, .. } => source_uses(reading, out),
            PlanNodeKind::Window(window) => window_uses(std::slice::from_ref(window), out),
            PlanNodeKind::Start(start) => {
                start
                    .args
                    .iter()
                    .for_each(|(_, value)| value_uses(value, out));
                out.push(Use::Start(start));
                window_uses(&start.windows, out);
            }
            PlanNodeKind::Repeat { count, nodes } => {
                value_uses(count, out);
                node_uses(nodes, out);
            }
            PlanNodeKind::ForEach { values, nodes, .. } => {
                values.iter().for_each(|value| value_uses(value, out));
                node_uses(nodes, out);
            }
            PlanNodeKind::Wait { duration } => value_uses(duration, out),
            // A person line uses no role (FX-ASK1): its text only.
            PlanNodeKind::Ask { text } | PlanNodeKind::Operator { text } => value_uses(text, out),
            PlanNodeKind::Stop { .. } | PlanNodeKind::Attach { .. } => {}
            PlanNodeKind::StartSession(start) => {
                start
                    .args
                    .iter()
                    .for_each(|(_, value)| value_uses(value, out));
                out.push(Use::Session(start));
                window_uses(&start.windows, out);
            }
            PlanNodeKind::Update(update) => {
                update
                    .args
                    .iter()
                    .for_each(|(_, value)| value_uses(value, out));
                out.push(Use::Update);
                window_uses(&update.windows, out);
            }
            _ => out.push(Use::Unknown),
        }
    }
}

/// A value of a form this version does not know is an unknown use.
fn value_uses(value: &PlanValue, out: &mut Vec<Use<'_>>) {
    match value {
        PlanValue::Literal(_)
        | PlanValue::Dut { .. }
        | PlanValue::Slot(_)
        | PlanValue::Default(_) => {}
        PlanValue::Secret(_) => out.push(Use::NotInThisStage),
        _ => out.push(Use::Unknown),
    }
}

/// The values of a test; a test of a form this version does not know is an unknown use.
fn test_expr_uses(test: &PlanTestExpr, out: &mut Vec<Use<'_>>) {
    match test {
        PlanTestExpr::Compare { value, .. }
        | PlanTestExpr::Contains(value)
        | PlanTestExpr::Matches(value) => value_uses(value, out),
        PlanTestExpr::InRange { low, high } => {
            value_uses(low, out);
            value_uses(high, out);
        }
        PlanTestExpr::Near {
            center, tolerance, ..
        } => {
            value_uses(center, out);
            value_uses(tolerance, out);
        }
        PlanTestExpr::Occurs => {}
        _ => out.push(Use::Unknown),
    }
}

fn window_uses<'p>(windows: &'p [PlanWindow], out: &mut Vec<Use<'p>>) {
    for window in windows {
        value_uses(&window.length, out);
        window.delay.iter().for_each(|delay| value_uses(delay, out));
        for entry in &window.entries {
            match entry {
                WindowEntry::Observer(observer) => {
                    observation_uses(&observer.observation, out);
                    observer.hold.iter().for_each(|hold| value_uses(hold, out));
                }
                WindowEntry::Let(planned) => source_uses(&planned.reading, out),
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        observation_uses(&line.observation, out);
                    }
                }
            }
        }
    }
}

/// The uses of a step's slot (ADR 0067): its length and the lines under it, in line order.
fn slot_uses<'p>(slot: &'p StepSlot, out: &mut Vec<Use<'p>>) {
    value_uses(&slot.length, out);
    for entry in &slot.entries {
        match entry {
            SlotEntry::Observer(observer) => {
                observation_uses(&observer.observation, out);
                observer.hold.iter().for_each(|hold| value_uses(hold, out));
            }
            SlotEntry::Ordered(ordered) => {
                for line in &ordered.lines {
                    observation_uses(&line.observation, out);
                }
            }
            SlotEntry::EndRead(read) => observation_uses(&read.observation, out),
            SlotEntry::Let(planned) => source_uses(&planned.reading, out),
        }
    }
}

fn observation_uses<'p>(observation: &'p Observation, out: &mut Vec<Use<'p>>) {
    source_uses(&observation.source, out);
    test_expr_uses(&observation.test, out);
}

fn source_uses<'p>(source: &'p ObservedSource, out: &mut Vec<Use<'p>>) {
    match source {
        ObservedSource::Reading(reading) => {
            reading
                .args
                .iter()
                .for_each(|(_, value)| value_uses(value, out));
            out.push(Use::Observe(reading));
        }
        ObservedSource::Code {
            id, args, roles, ..
        } => {
            out.push(Use::Code(id, roles));
            for (_, value) in args {
                value_uses(value, out);
            }
            out.extend(roles.iter().map(|(_, role)| Use::Bound(role)));
        }
        ObservedSource::Slot(_) => {}
        ObservedSource::Handle(read) => out.push(Use::Handle(read)),
        _ => out.push(Use::Unknown),
    }
}

/// A part of the plan a run applies: a file scope's `setup` or `teardown`, or a test.
enum Part<'p> {
    Nodes(&'p [PlanNode]),
    Test(&'p hbs_plan::PlanTest),
}

/// The parts of the plan the run applies, in plan order (FR judgment 96, FR-ALL-06): per file
/// scope with a test the selection chose that is not skipped (`duts`, `needs`), its `setup`,
/// those tests and its `teardown`. A test the selection left out, a skipped test (it has no
/// nodes) and the file `setup` and `teardown` of a file without an applied test are not run,
/// so nothing in them is fitted.
fn applied(runnable: &RunnablePlan) -> Vec<Part<'_>> {
    let plan = runnable.plan();
    let mut out = Vec::new();
    // A run suite's scope runs around every file scope when a test of the run runs (ADR 0058):
    // its `setup` first, its `teardown` last.
    let suite = plan.suite_runs(runnable.selected());
    if let Some(suite) = suite {
        out.push(Part::Nodes(&suite.setup));
    }
    for scope in plan.scopes() {
        let mut chosen = scope
            .tests
            .clone()
            .filter_map(|index| {
                plan.tests().get(index).filter(|test| {
                    test.skip.is_none() && runnable.selected().binary_search(&index).is_ok()
                })
            })
            .peekable();
        if chosen.peek().is_some() {
            out.push(Part::Nodes(&scope.setup));
            out.extend(chosen.map(Part::Test));
            out.push(Part::Nodes(&scope.teardown));
        }
    }
    if let Some(suite) = suite {
        out.push(Part::Nodes(&suite.teardown));
    }
    out
}

/// Every use of a role by the lines of `parts`, in plan order: a test's head watches, setup,
/// body and teardown.
fn part_uses<'p>(parts: &[Part<'p>]) -> Vec<Use<'p>> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Part::Nodes(nodes) => node_uses(nodes, &mut out),
            Part::Test(test) => test_uses(test, &mut out),
        }
    }
    out
}

/// Uses actually reachable from the selection, including commands in a reading,
/// a test-head watch or a window and the setup/teardown of each active file.
pub(crate) fn selected_uses(runnable: &RunnablePlan) -> Vec<Use<'_>> {
    part_uses(&applied(runnable))
}

fn test_uses<'p>(test: &'p hbs_plan::PlanTest, out: &mut Vec<Use<'p>>) {
    for watch in &test.watches {
        observation_uses(&watch.observation, out);
    }
    node_uses(&test.setup, out);
    node_uses(&test.body, out);
    node_uses(&test.teardown, out);
}

/// The roles a run of `plan` opens, in plan order (section 16.9): every role a part of the plan
/// the run runs uses, and every role no line uses. The parts a run does not run are the tests
/// the selection left out and the file `setup` and `teardown` of a file with no selected test
/// or whose selected tests are all skipped. When a part the run runs holds a call `destructive`
/// says needs the identity (`hbs_plan::needs_identity`: the call is `destructive`, or the
/// scope's end releases its holding with a `destructive` safe verb), the roles the profile's
/// `[identify]` conditions read are used too: the guard reads them before that call (section
/// 16.11 step 7, decision 47's C4).
fn open_roles(
    runnable: &RunnablePlan,
    dut: &DutProfile,
    registry: &Registry,
    destructive: &dyn Fn(&hbs_plan::Invoke) -> bool,
) -> Vec<Name> {
    let plan = runnable.plan();
    let selected = runnable.selected();
    let mut run = Vec::new();
    let mut every = Vec::new();
    let mut identify = false;
    let mut runs = |used: &[Use<'_>], run: &mut Vec<Name>| {
        identify |= used.iter().any(|used| match used {
            Use::Invoke(invoke) => destructive(invoke),
            Use::Session(start) => destroys(start, plan, registry),
            Use::Code(id, _) => hbs_plan::code_needs_identity(registry, id),
            _ => false,
        });
        run.extend(used.iter().filter_map(Use::role).cloned());
    };
    // A run suite's scope (ADR 0058): its lines run when a test of the run runs.
    if let Some(suite) = plan.suite() {
        let mut scope_uses = Vec::new();
        node_uses(&suite.setup, &mut scope_uses);
        node_uses(&suite.teardown, &mut scope_uses);
        if plan.suite_runs(selected).is_some() {
            runs(&scope_uses, &mut run);
        }
        every.extend(scope_uses.iter().filter_map(Use::role).cloned());
    }
    for scope in plan.scopes() {
        let chosen: Vec<usize> = scope
            .tests
            .clone()
            .filter(|test| selected.contains(test))
            .collect();
        let all_skipped = chosen.iter().all(|test| {
            plan.tests()
                .get(*test)
                .is_some_and(|test| test.skip.is_some())
        });
        let runs_scope = !chosen.is_empty() && !all_skipped;
        let mut scope_uses = Vec::new();
        node_uses(&scope.setup, &mut scope_uses);
        node_uses(&scope.teardown, &mut scope_uses);
        if runs_scope {
            runs(&scope_uses, &mut run);
        }
        every.extend(scope_uses.iter().filter_map(Use::role).cloned());
        for index in scope.tests.clone() {
            let Some(test) = plan.tests().get(index) else {
                continue;
            };
            let mut test_used = Vec::new();
            test_uses(test, &mut test_used);
            if chosen.contains(&index) {
                runs(&test_used, &mut run);
            }
            every.extend(test_used.iter().filter_map(Use::role).cloned());
        }
    }
    if identify {
        run.extend(
            dut.identify
                .iter()
                .filter_map(|condition| match &condition.left {
                    Operand::Reading { role, .. } => Some(role.value.clone()),
                    _ => None,
                }),
        );
    }
    plan.roles()
        .iter()
        .filter(|role| run.contains(&role.role) || !every.contains(&role.role))
        .map(|role| role.role.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Use, source_uses, value_uses};
    use hbs_plan::session::{HandleField, HandleRead, SecretSource};
    use hbs_plan::{ObservedSource, PlanValue, SlotId};
    use hbs_schema::Name;

    fn name(text: &str) -> Name {
        Name::new(text).unwrap_or_else(|| panic!("`{text}` is a name"))
    }

    /// Package P3-N1, the double defense: a secret value is a form this stage does not run, told
    /// apart from a form this version does not know, and it names no role. A handle read uses the
    /// role of its session. Catches a secret taken as an unknown form or as nothing (the plan
    /// would start), and a handle read whose role is not opened.
    #[test]
    fn a_secret_is_not_in_this_stage_and_a_handle_read_uses_its_role() {
        let mut uses = Vec::new();
        value_uses(
            &PlanValue::Secret(SecretSource::Stored(name("diag_key"))),
            &mut uses,
        );
        let handle = ObservedSource::Handle(HandleRead {
            slot: SlotId(0),
            role: name("bus"),
            session: name("periodic"),
            field: HandleField::State,
            poll_period: None,
        });
        source_uses(&handle, &mut uses);
        assert_eq!(uses.len(), 2);
        assert!(matches!(uses[0], Use::NotInThisStage));
        assert_eq!(uses[0].role(), None);
        assert_eq!(uses[1].role(), Some(&name("bus")));
    }
}
