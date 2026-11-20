//! What a world is built from, checked once by [`World::new`](crate::World::new): the twins
//! of its roles and the rules of its model (description document, section 4). Every name the
//! twins and the model use is looked up here and every value is held against the kind of its
//! place, so a world that exists holds only twins and rules that fit their types. Nothing here
//! changes after the world is built; what calls and the clock change is in `run`.

use hbs_bench::{Rule, RuleEffect, SimModel};
use hbs_catalog::{
    DeviceType, Param, Reading, ReadingClass, ReadingField, Twin, TwinExpr, TwinReading, TwinVar,
    TwinVerb,
};
use hbs_schema::{Name, Nanos, Quantity, UnitTable, Value, ValueType};
use hbs_script::{Condition, Operand};

use crate::condition::{Kind, Left, Test};
use crate::error::SimError;
use crate::run::{Live, Phase, RoleState};
use crate::world::SimRole;

/// The twins and the rules of one world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setup {
    /// In the order of the roles given to the world. No two have one role name.
    pub(crate) twins: Vec<TwinSetup>,
    /// In model order.
    pub(crate) rules: Vec<RuleSetup>,
}

/// The twin of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TwinSetup {
    pub(crate) role: Name,
    /// The type as given. Its verbs and readings say what a call names.
    pub(crate) device_type: DeviceType,
    /// The type's twin: its state and inputs give the start values and the base values.
    pub(crate) data: Twin,
    /// The twin's verb entries, in type-file order.
    pub(crate) verbs: Vec<VerbSetup>,
    /// The twin's reading entries, in type-file order.
    pub(crate) readings: Vec<ReadingSetup>,
}

/// What a verb does to the twin: each state variable gets the value of its expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VerbSetup {
    pub(crate) verb: Name,
    /// One entry per state variable, the first the entry lists for it.
    pub(crate) set: Vec<(Name, Expr)>,
}

/// Where the values of a reading come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReadingSetup {
    /// The reading the type declares under the entry's name.
    pub(crate) declared: Reading,
    /// The conditions over the twin's variables.
    pub(crate) when: Vec<VarTest>,
    /// One expression per field, the first the entry lists for it, in the entry's order.
    pub(crate) values: Vec<(Name, Expr)>,
    /// The value of the first field while a condition of `when` does not hold. Present exactly
    /// when `when` is not empty; then `values` has one field.
    pub(crate) otherwise: Option<Value>,
}

/// A condition of a twin reading: a test of one twin variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VarTest {
    pub(crate) var: Name,
    pub(crate) test: Test,
}

/// One rule of the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleSetup {
    pub(crate) when: Vec<FieldTest>,
    pub(crate) after: Nanos,
    /// In model order.
    pub(crate) draws: Vec<Draw>,
}

/// A condition of a rule: a test of one field of a reading of one role's twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldTest {
    pub(crate) role: Name,
    pub(crate) reading: Name,
    /// The reading's own name when the condition names no field.
    pub(crate) field: Name,
    pub(crate) test: Test,
}

/// What an active rule adds to an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Draw {
    pub(crate) role: Name,
    pub(crate) input: Name,
    pub(crate) value: Quantity,
}

/// A twin expression whose names were looked up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    /// The argument of this parameter of the verb.
    Param(Name),
    /// The current value of a state variable or an input.
    Var(Name),
    /// This value.
    Literal(Value),
}

/// What an expression gives, as far as the checks of section 4.2 see it.
enum Gives<'a> {
    Param(&'a ValueType),
    Var(Kind),
    Literal(&'a Value),
}

impl Gives<'_> {
    /// Whether it fits a state variable of `kind` (section 4.2, table "맞음").
    fn fits_var(&self, kind: Kind) -> bool {
        match (&kind, self) {
            (Kind::Quantity(dimension), Gives::Param(ValueType::Quantity(param))) => {
                param == dimension
            }
            (Kind::Word, Gives::Param(ValueType::Enum(_))) => true,
            (_, Gives::Param(_)) => false,
            (_, Gives::Var(var)) => *var == kind,
            (_, Gives::Literal(value)) => Kind::of(value) == Some(kind),
        }
    }

    /// Whether it fits a reading field. A field takes a quantity when it declares a unit, or a
    /// word of its list; no other field takes anything a twin holds.
    fn fits_field(&self, field: &ReadingField) -> bool {
        match (&field.value_type, &field.unit, self) {
            (ValueType::Quantity(dimension), Some(_), Gives::Var(Kind::Quantity(var))) => {
                var == dimension
            }
            (ValueType::Quantity(dimension), Some(_), Gives::Literal(Value::Quantity(value))) => {
                value.unit.dimension == *dimension
            }
            (ValueType::Enum(_), _, Gives::Var(Kind::Word)) => true,
            (ValueType::Enum(words), _, Gives::Literal(Value::Word(word))) => words.contains(word),
            _ => false,
        }
    }
}

/// The kinds of a twin's variables. A name is looked up among the state variables first, then
/// among the inputs, and the first with that name is the one.
struct Vars<'a> {
    state: Vec<(&'a Name, Kind)>,
    inputs: Vec<(&'a Name, Kind)>,
}

impl Vars<'_> {
    fn state(&self, name: &Name) -> Option<Kind> {
        find_kind(&self.state, name)
    }

    fn any(&self, name: &Name) -> Option<Kind> {
        self.state(name).or_else(|| find_kind(&self.inputs, name))
    }
}

fn find_kind(vars: &[(&Name, Kind)], name: &Name) -> Option<Kind> {
    vars.iter()
        .find(|(var, _)| *var == name)
        .map(|(_, kind)| kind.clone())
}

/// Checks the roles, the twins of their types and the model, in the order of section 4, and
/// gives the setup with the start state at time 0, before the rules are settled (section 4.5).
/// The first failure is the answer.
pub(crate) fn build(
    roles: &[SimRole<'_>],
    model: Option<&SimModel>,
    units: &UnitTable,
) -> Result<(Setup, Live), SimError> {
    for (at, role) in roles.iter().enumerate() {
        if roles
            .iter()
            .take(at)
            .any(|earlier| earlier.role == role.role)
        {
            return Err(SimError::DuplicateRole(role.role.clone()));
        }
    }
    let twins = roles
        .iter()
        .map(|role| twin(role.role, role.device_type, units))
        .collect::<Result<Vec<_>, _>>()?;
    let mut state: Vec<RoleState> = twins
        .iter()
        .map(|twin| RoleState {
            role: twin.role.clone(),
            values: twin
                .data
                .state
                .iter()
                .map(|var| (var.name.clone(), var.initial.clone()))
                .collect(),
        })
        .collect();
    let rules = match model {
        None => Vec::new(),
        Some(model) => {
            initial(model, &mut state)?;
            model
                .rules
                .iter()
                .map(|rule| rule_setup(rule, &twins, units))
                .collect::<Result<Vec<_>, _>>()?
        }
    };
    let live = Live {
        now: Nanos(0),
        state,
        phases: vec![Phase::Resting; rules.len()],
        events: Vec::new(),
    };
    Ok((Setup { twins, rules }, live))
}

/// The twin of one role (section 4.2): the kinds of its variables, then its verb entries, then
/// its reading entries, each in list order.
///
/// A type without a twin (`twin = "none"`, contract 24) is `NoTwin`. A twin that holds a form
/// contract 24 added, or an entry for a member this world cannot call yet (section 4.6), is
/// `NotInThisStage`: this world does not run those forms yet, and runs no twin with a part
/// left out (S2-C plan W-2; the wave package of this crate runs them).
fn twin(role: &Name, device_type: &DeviceType, units: &UnitTable) -> Result<TwinSetup, SimError> {
    let Some(twin) = &device_type.twin else {
        return Err(SimError::NoTwin(role.clone()));
    };
    if holds_later_forms(twin) || calls_later_members(device_type, twin) {
        return Err(SimError::NotInThisStage);
    }
    let vars = Vars {
        state: kinds(role, &twin.state)?,
        inputs: kinds(role, &twin.inputs)?,
    };
    let verbs = twin
        .verbs
        .iter()
        .map(|entry| verb(role, device_type, &vars, entry))
        .collect::<Result<Vec<_>, _>>()?;
    let readings = twin
        .readings
        .iter()
        .map(|entry| reading(role, device_type, &vars, entry, units))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(TwinSetup {
        role: role.clone(),
        device_type: device_type.clone(),
        data: twin.clone(),
        verbs,
        readings,
    })
}

/// Whether a twin holds a form of contract 24 that this world does not run.
fn holds_later_forms(twin: &Twin) -> bool {
    !twin.tables.is_empty()
        || !twin.groups.is_empty()
        || !twin.streams.is_empty()
        || !twin.rating.is_empty()
        || !twin.rules.is_empty()
        || twin
            .verbs
            .iter()
            .any(|entry| !entry.put.is_empty() || !entry.emit.is_empty() || !entry.later.is_empty())
}

/// Whether a twin has an entry for a member whose declaration takes what this world does not
/// check yet (section 4.6): a reading with parameters (the arguments of a reading are contract
/// 24's), or a member with a parameter of a value type of contract 22 (bytes, an address, a
/// path, an image, a role, a unit symbol), whose values this world would refuse as not
/// fitting. A member without an entry answers `Unsupported` and is not looked at.
fn calls_later_members(device_type: &DeviceType, twin: &Twin) -> bool {
    let later_params = |params: &[Param]| {
        params
            .iter()
            .any(|param| !is_stage_one_type(&param.value_type))
    };
    twin.verbs.iter().any(|entry| {
        device_type
            .verb(&entry.verb)
            .is_some_and(|verb| later_params(&verb.params))
    }) || twin.readings.iter().any(|entry| {
        device_type
            .reading(&entry.reading)
            .is_some_and(|reading| !reading.params.is_empty())
    })
}

/// The value types of the parameters stage 1 calls with (section 5.2).
fn is_stage_one_type(value_type: &ValueType) -> bool {
    matches!(
        value_type,
        ValueType::Quantity(_)
            | ValueType::Enum(_)
            | ValueType::Int
            | ValueType::Bool
            | ValueType::Text
    )
}

/// The kind of each variable, from its start value: a quantity or a word, nothing else.
fn kinds<'a>(role: &Name, vars: &'a [TwinVar]) -> Result<Vec<(&'a Name, Kind)>, SimError> {
    vars.iter()
        .map(|var| match Kind::of(&var.initial) {
            Some(kind) => Ok((&var.name, kind)),
            None => Err(mismatch(role, &var.name)),
        })
        .collect()
}

/// A twin verb entry: the verb is the type's, and each `set` entry gives a state variable a
/// value of its kind. Inputs are driven by the model, not by verbs.
fn verb(
    role: &Name,
    device_type: &DeviceType,
    vars: &Vars<'_>,
    entry: &TwinVerb,
) -> Result<VerbSetup, SimError> {
    let Some(declared) = device_type.verb(&entry.verb) else {
        return Err(unknown(role, &entry.verb));
    };
    let mut set: Vec<(Name, Expr)> = Vec::new();
    for (left, expr) in &entry.set {
        let Some(kind) = vars.state(left) else {
            return Err(unknown(role, left));
        };
        let (expr, gives) = expression(role, left, expr, Some(&declared.params), vars)?;
        if !gives.fits_var(kind) {
            return Err(mismatch(role, left));
        }
        if set.iter().all(|(earlier, _)| earlier != left) {
            set.push((left.clone(), expr));
        }
    }
    Ok(VerbSetup {
        verb: entry.verb.clone(),
        set,
    })
}

/// A twin reading entry: the reading is the type's, its conditions fit the variables they
/// read, each field is the reading's and gets a value its type takes, and `otherwise` is a
/// value of the first field.
fn reading(
    role: &Name,
    device_type: &DeviceType,
    vars: &Vars<'_>,
    entry: &TwinReading,
    units: &UnitTable,
) -> Result<ReadingSetup, SimError> {
    let Some(declared) = device_type.reading(&entry.reading) else {
        return Err(unknown(role, &entry.reading));
    };
    let when = entry
        .when
        .iter()
        .map(|condition| var_test(role, &entry.reading, vars, condition, units))
        .collect::<Result<Vec<_>, _>>()?;
    let mut values: Vec<(Name, Expr)> = Vec::new();
    for (field, expr) in &entry.values {
        let Some(declared_field) = declared.fields.iter().find(|known| known.name == *field) else {
            return Err(unknown(role, field));
        };
        let (expr, gives) = expression(role, field, expr, None, vars)?;
        if !gives.fits_field(declared_field) {
            return Err(mismatch(role, field));
        }
        if values.iter().all(|(earlier, _)| earlier != field) {
            values.push((field.clone(), expr));
        }
    }
    if let Some(otherwise) = &entry.otherwise {
        // `values` is not empty here unless the entry breaks the shape below.
        let first = entry
            .values
            .first()
            .and_then(|(field, _)| declared.fields.iter().find(|known| known.name == *field));
        if let Some(first) = first
            && !Gives::Literal(otherwise).fits_field(first)
        {
            return Err(mismatch(role, &first.name));
        }
    }
    // The shape the type decoder guarantees (section 4.4): `otherwise` exactly with a `when`,
    // and then a single field. A value built by hand that breaks it is refused at the entry.
    let shaped = if entry.when.is_empty() {
        entry.otherwise.is_none()
    } else {
        entry.otherwise.is_some() && entry.values.len() == 1
    };
    if !shaped {
        return Err(mismatch(role, &entry.reading));
    }
    Ok(ReadingSetup {
        declared: declared.clone(),
        when,
        values,
        otherwise: entry.otherwise.clone(),
    })
}

/// A condition of a twin reading: a bare name of a variable, tested for its kind (section
/// 7.1). A left side of another form breaks the shape of section 4.4 and is refused at the
/// reading entry.
fn var_test(
    role: &Name,
    reading: &Name,
    vars: &Vars<'_>,
    condition: &Condition,
    units: &UnitTable,
) -> Result<VarTest, SimError> {
    let Operand::Bare(var) = &condition.left else {
        return Err(mismatch(role, reading));
    };
    let var = &var.value;
    let Some(kind) = vars.any(var) else {
        return Err(unknown(role, var));
    };
    let left = match kind {
        Kind::Quantity(dimension) => Left::Quantity(dimension),
        Kind::Word => Left::Word(None),
    };
    let test = Test::check(&condition.test, left, units).ok_or_else(|| mismatch(role, var))?;
    Ok(VarTest {
        var: var.clone(),
        test,
    })
}

/// An expression at the place `place` (the state variable or the field it is for): its names
/// first (table "식의 이름"), and what it gives for the fit. `params` are the parameters of the
/// verb; a reading has none.
fn expression<'a>(
    role: &Name,
    place: &Name,
    expr: &'a TwinExpr,
    params: Option<&'a [Param]>,
    vars: &Vars<'_>,
) -> Result<(Expr, Gives<'a>), SimError> {
    match expr {
        TwinExpr::Param(param) => {
            let declared = params.and_then(|params| params.iter().find(|p| p.name == *param));
            match declared {
                Some(declared) => Ok((
                    Expr::Param(param.clone()),
                    Gives::Param(&declared.value_type),
                )),
                None => Err(unknown(role, param)),
            }
        }
        TwinExpr::Var(var) => match vars.any(var) {
            Some(kind) => Ok((Expr::Var(var.clone()), Gives::Var(kind))),
            None => Err(unknown(role, var)),
        },
        TwinExpr::Literal(value) => Ok((Expr::Literal(value.clone()), Gives::Literal(value))),
        // An expression form of a later contract (section 4.4) fits no place of this one.
        _ => Err(mismatch(role, place)),
    }
}

/// The start values of the model (section 4.3, item 1), put over the type's start values in
/// entry order and value order. Only state variables take one; inputs are driven by rules.
fn initial(model: &SimModel, state: &mut [RoleState]) -> Result<(), SimError> {
    for entry in &model.initial {
        let Some(twin) = state.iter_mut().find(|twin| twin.role == entry.role) else {
            return Err(SimError::UnknownRole(entry.role.clone()));
        };
        for (name, value) in &entry.values {
            let Some((_, slot)) = twin.values.iter_mut().find(|(var, _)| var == name) else {
                return Err(unknown(&entry.role, name));
            };
            let kind = Kind::of(value);
            if kind.is_none() || kind != Kind::of(slot) {
                return Err(mismatch(&entry.role, name));
            }
            *slot = value.clone();
        }
    }
    Ok(())
}

/// One rule of the model (section 4.3, item 2): its conditions, then its effects.
fn rule_setup(rule: &Rule, twins: &[TwinSetup], units: &UnitTable) -> Result<RuleSetup, SimError> {
    let when = rule
        .when
        .iter()
        .map(|condition| field_test(condition, twins, units))
        .collect::<Result<Vec<_>, _>>()?;
    let draws = rule
        .effects
        .iter()
        .map(|effect| draw(effect, twins))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(RuleSetup {
        when,
        after: rule.after,
        draws,
    })
}

/// A condition of a rule: `role.reading[.field]` of a twin reading entry of the world, tested
/// for the type of that field (section 7.1).
fn field_test(
    condition: &Condition,
    twins: &[TwinSetup],
    units: &UnitTable,
) -> Result<FieldTest, SimError> {
    let (role, reading, field) = match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } if args.is_empty() => (
            &role.value,
            &reading.value,
            field.as_ref().map_or(&reading.value, |field| &field.value),
        ),
        // Reading arguments in a model condition are a form of contract 24 that this world
        // does not read yet (section 4.6).
        Operand::Reading { .. } => return Err(SimError::NotInThisStage),
        // The shape of section 4.4: a model condition reads `role.reading[.field]`. A bare name
        // stands where the role stands.
        Operand::Bare(name) => return Err(SimError::UnknownRole(name.value.clone())),
        // An operand form of a later contract names nothing this world reads, so the rules
        // cannot be settled with it at the time the world starts.
        _ => return Err(SimError::Unsettled { at: Nanos(0) }),
    };
    let Some(twin) = twins.iter().find(|twin| twin.role == *role) else {
        return Err(SimError::UnknownRole(role.clone()));
    };
    let Some(entry) = twin
        .readings
        .iter()
        .find(|entry| entry.declared.name == *reading)
    else {
        return Err(unknown(role, reading));
    };
    // The shape of section 4.4: a model condition reads a level.
    if entry.declared.class != ReadingClass::Level {
        return Err(unknown(role, reading));
    }
    let declared_field = entry
        .declared
        .fields
        .iter()
        .find(|known| known.name == *field);
    let given = entry.values.iter().any(|(known, _)| known == field);
    let Some(declared_field) = declared_field.filter(|_| given) else {
        return Err(unknown(role, field));
    };
    let left = match &declared_field.value_type {
        ValueType::Quantity(dimension) => Left::Quantity(dimension.clone()),
        ValueType::Enum(words) => Left::Word(Some(words)),
        _ => return Err(mismatch(role, field)),
    };
    let test = Test::check(&condition.test, left, units).ok_or_else(|| mismatch(role, field))?;
    Ok(FieldTest {
        role: role.clone(),
        reading: reading.clone(),
        field: field.clone(),
        test,
    })
}

/// An effect of a rule: a draw on an input of a role's twin that holds a quantity of the
/// draw's dimension. `emit` and `put` (contract 24) are not run yet (section 4.6).
fn draw(effect: &RuleEffect, twins: &[TwinSetup]) -> Result<Draw, SimError> {
    let (role, input, value) = match effect {
        RuleEffect::Draw { role, input, value } => (role, input, value),
        RuleEffect::Emit { .. } | RuleEffect::Put { .. } => {
            return Err(SimError::NotInThisStage);
        }
        // An effect form of a later contract cannot be applied, so the rules cannot be settled
        // with it at the time the world starts (section 4.4).
        _ => return Err(SimError::Unsettled { at: Nanos(0) }),
    };
    let Some(twin) = twins.iter().find(|twin| twin.role == *role) else {
        return Err(SimError::UnknownRole(role.clone()));
    };
    let Some(declared) = twin.data.inputs.iter().find(|known| known.name == *input) else {
        return Err(unknown(role, input));
    };
    match Kind::of(&declared.initial) {
        Some(Kind::Quantity(dimension)) if dimension == value.unit.dimension => Ok(Draw {
            role: role.clone(),
            input: input.clone(),
            value: value.clone(),
        }),
        _ => Err(mismatch(role, input)),
    }
}

pub(crate) fn unknown(role: &Name, name: &Name) -> SimError {
    SimError::UnknownName {
        role: role.clone(),
        name: name.clone(),
    }
}

pub(crate) fn mismatch(role: &Name, name: &Name) -> SimError {
    SimError::Mismatch {
        role: role.clone(),
        name: name.clone(),
    }
}
