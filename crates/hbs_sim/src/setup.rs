//! What a world is built from, checked once by [`World::new`](crate::World::new): the twins
//! of its roles and the rules of its model (description document, sections 4 and 4.6). Every
//! name the twins and the model use is looked up here and every value is held against the kind
//! or the type of its place, so a world that exists holds only twins and rules that fit their
//! types. Nothing here changes after the world is built; what calls and the clock change is in
//! `run`.

use hbs_bench::{Rule, RuleEffect, SimModel};
use hbs_catalog::hbt_value;
use hbs_catalog::{
    DeviceType, Reading, ReadingClass, Twin, TwinEmit, TwinLater, TwinPut, TwinReading, TwinRule,
    TwinTable, TwinVerb,
};
use hbs_schema::{Name, Nanos, Quantity, Spanned, UnitTable, Value, ValueType};
use hbs_script::{Argument, Condition, Operand, ValueExpr};

use crate::condition::{Kind, Left, Test, Unfit, written};
use crate::error::SimError;
use crate::expr::{Expr, Scope, Target, Vars, fits, is_delay, mismatch, resolve, unknown};
use crate::run::{Live, Phase, RoleState, Standing, TableState};
use crate::session::check::{AggregateSetup, SessionSetup, aggregates, sessions};
use crate::session::live::Sessions;
use crate::world::SimRole;

/// The twins and the rules of one world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setup {
    /// In the order of the roles given to the world. No two have one role name.
    pub(crate) twins: Vec<TwinSetup>,
    /// The rule list of the world (section 3.1): the model's rules in file order, then, in role
    /// order, the rules of each twin in list order. The answer rules are not in it.
    pub(crate) rules: Vec<RuleSetup>,
    /// The model's answer rules, in file order (section 6.5).
    pub(crate) answers: Vec<AnswerSetup>,
}

/// An answer rule of the model (section 6.5): the calls it answers, the conditions that must
/// hold from such a call to its answer, the delay of the answer, and what the answer does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AnswerSetup {
    pub(crate) role: Name,
    /// A verb of the role's type with a twin entry.
    pub(crate) verb: Name,
    /// The arguments a call must give, each read by its parameter's type, in model order.
    pub(crate) args: Vec<(Name, Value)>,
    pub(crate) when: Vec<FieldTest>,
    pub(crate) after: Nanos,
    /// The writes and events of one answer, in model order.
    pub(crate) effects: Vec<Effect>,
}

/// The twin of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TwinSetup {
    pub(crate) role: Name,
    /// The type as given. Its verbs and readings say what a call names.
    pub(crate) device_type: DeviceType,
    /// The type's twin: its state and inputs give the start values and the base values, its
    /// tables their types, and its groups and ratings what an open reports.
    pub(crate) data: Twin,
    /// The twin's verb entries, in type-file order.
    pub(crate) verbs: Vec<VerbSetup>,
    /// The twin's reading entries, in type-file order.
    pub(crate) readings: Vec<ReadingSetup>,
    /// The sessions the twin serves, in type-file order ("P3-C1").
    pub(crate) sessions: Vec<SessionSetup>,
    /// The aggregate readings the twin gives primitives for, in type-file order ("P3-C1").
    pub(crate) aggregates: Vec<AggregateSetup>,
}

impl TwinSetup {
    pub(crate) fn session(&self, name: &Name) -> Option<&SessionSetup> {
        self.sessions
            .iter()
            .find(|entry| entry.declared.name == *name)
    }

    pub(crate) fn aggregate(&self, reading: &Name) -> Option<&AggregateSetup> {
        self.aggregates
            .iter()
            .find(|entry| entry.declared.name == *reading)
    }
}

/// What a verb does to the twin (section 5.5, item 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VerbSetup {
    pub(crate) verb: Name,
    /// One entry per state variable, the first the entry lists for it.
    pub(crate) set: Vec<(Name, Expr)>,
    /// In list order.
    pub(crate) put: Vec<PutSetup>,
    /// In list order.
    pub(crate) emit: Vec<EmitSetup>,
    /// In list order.
    pub(crate) later: Vec<LaterSetup>,
    /// The parameters the entry reads (`{p}`): a call must give them.
    pub(crate) uses: Vec<Name>,
}

/// One entry a verb writes into a table of its twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PutSetup {
    pub(crate) table: Name,
    pub(crate) key: Expr,
    pub(crate) value: Expr,
}

/// One event a verb, a block or a twin rule produces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EmitSetup {
    /// The event reading the type declares under that name.
    pub(crate) declared: Reading,
    /// One expression per field, the first the entry lists for it, in the entry's order.
    pub(crate) fields: Vec<(Name, Expr)>,
}

/// What a verb does after a delay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaterSetup {
    /// A duration parameter of the verb or a duration literal.
    pub(crate) after: Expr,
    pub(crate) set: Vec<(Name, Expr)>,
    pub(crate) emit: Vec<EmitSetup>,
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
    /// The further cases, in the entry's order (section 5.6, package FX-TWIN): looked at while a
    /// condition of `when` does not hold. Empty unless `when` is not empty.
    pub(crate) cases: Vec<CaseSetup>,
    /// The value of the first field while a condition of `when` does not hold and no case
    /// holds. Present exactly when `when` is not empty; then `values` has one field.
    pub(crate) otherwise: Option<Value>,
    /// The parameters the entry reads (`{p}`): a call must give them.
    pub(crate) uses: Vec<Name>,
}

/// A further case of a reading entry (section 5.6): its conditions over the twin's variables,
/// and the expression of the first field in it, or none (the twin does not know the value).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CaseSetup {
    pub(crate) when: Vec<VarTest>,
    pub(crate) value: Option<Expr>,
}

/// A condition of a twin: a test of one twin variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VarTest {
    pub(crate) var: Name,
    pub(crate) test: Test,
}

/// One rule of the world's rule list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleSetup {
    /// The delay of a model rule. A twin rule has none.
    pub(crate) after: Nanos,
    pub(crate) body: RuleBody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RuleBody {
    Model(ModelRule),
    Twin(TwinRuleSetup),
}

/// One rule of the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelRule {
    pub(crate) when: Vec<FieldTest>,
    /// In model order. They drive their inputs while the rule is active.
    pub(crate) draws: Vec<Draw>,
    /// The writes and events, in model order, applied once when the rule becomes active.
    pub(crate) effects: Vec<Effect>,
}

/// What a model rule does at the instant it becomes active (section 6.4), its texts read by
/// the types of their places (section 4.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Put {
        role: Name,
        table: Name,
        key: Value,
        value: Value,
    },
    Emit {
        role: Name,
        /// The event reading the role's type declares under that name.
        declared: Reading,
        /// The fields as given, each once.
        fields: Vec<(Name, Value)>,
    },
}

/// One rule of a twin: no delay, conditions over the twin's variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TwinRuleSetup {
    pub(crate) role: Name,
    pub(crate) when: Vec<VarTest>,
    pub(crate) set: Vec<(Name, Expr)>,
    pub(crate) emit: Vec<EmitSetup>,
}

/// A condition of a model rule: a test of one field of a reading of one role's twin, read with
/// these arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldTest {
    pub(crate) role: Name,
    pub(crate) reading: Name,
    /// The reading's own name when the condition names no field.
    pub(crate) field: Name,
    /// The reading's arguments, as written.
    pub(crate) args: Vec<(Name, Value)>,
    /// The words of the field that mean "not known" (section 7.3).
    pub(crate) not_known: Vec<Name>,
    pub(crate) test: Test,
}

/// What an active model rule adds to an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Draw {
    pub(crate) role: Name,
    pub(crate) input: Name,
    pub(crate) value: Quantity,
}

/// Checks the roles, the twins of their types and the model, in the order of sections 4 and
/// 4.6, and gives the setup with the start state at time 0, before the rules are settled
/// (section 4.5). The first failure is the answer.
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
    let mut twins = Vec::with_capacity(roles.len());
    let mut twin_rules = Vec::new();
    for role in roles {
        let (twin, rules) = twin(role.role, role.device_type, units)?;
        twins.push(twin);
        twin_rules.extend(rules);
    }
    let mut state: Vec<RoleState> = twins.iter().map(start).collect();
    let mut rules = Vec::new();
    let mut answers = Vec::new();
    if let Some(model) = model {
        initial(model, &mut state)?;
        for rule in &model.rules {
            match model_rule(rule, &twins, units)? {
                Checked::Rule(rule) => rules.push(rule),
                Checked::Answer(answer) => answers.push(answer),
            }
        }
    }
    rules.extend(twin_rules.into_iter().map(|rule| RuleSetup {
        after: Nanos(0),
        body: RuleBody::Twin(rule),
    }));
    let live = Live {
        now: Nanos(0),
        standing: Standing {
            phases: vec![Phase::Resting; rules.len()],
            roles: state,
        },
        blocks: Vec::new(),
        answers: Vec::new(),
        sessions: Sessions::default(),
    };
    Ok((
        Setup {
            twins,
            rules,
            answers,
        },
        live,
    ))
}

/// The start state of one twin: the type's start values and empty tables.
fn start(twin: &TwinSetup) -> RoleState {
    RoleState {
        role: twin.role.clone(),
        values: twin
            .data
            .state
            .iter()
            .map(|var| (var.name.clone(), var.initial.clone()))
            .collect(),
        tables: twin
            .data
            .tables
            .iter()
            .map(|table| TableState {
                name: table.name.clone(),
                entries: Vec::new(),
            })
            .collect(),
    }
}

/// The twin of one role (sections 4.2 and 4.6), and its rules: no twin is `NoTwin` before
/// anything else; then the kinds of its variables, its tables, groups and streams, ratings,
/// verb entries, reading entries, rules, sessions and aggregate readings, each in list order.
fn twin(
    role: &Name,
    device_type: &DeviceType,
    units: &UnitTable,
) -> Result<(TwinSetup, Vec<TwinRuleSetup>), SimError> {
    let Some(twin) = &device_type.twin else {
        return Err(SimError::NoTwin(role.clone()));
    };
    let vars = Vars {
        state: Vars::of(&twin.state).map_err(|var| mismatch(role, var))?,
        inputs: Vars::of(&twin.inputs).map_err(|var| mismatch(role, var))?,
    };
    for table in &twin.tables {
        if !is_table_type(&table.key) || !is_table_type(&table.value) {
            return Err(mismatch(role, &table.name));
        }
    }
    for group in &twin.groups {
        if !device_type.groups.contains(group) {
            return Err(unknown(role, group));
        }
    }
    for stream in &twin.streams {
        if device_type.stream(stream).is_none() {
            return Err(unknown(role, stream));
        }
    }
    ratings(role, device_type, twin)?;
    let verbs = twin
        .verbs
        .iter()
        .map(|entry| verb(role, device_type, &vars, &twin.tables, entry))
        .collect::<Result<Vec<_>, _>>()?;
    let readings = twin
        .readings
        .iter()
        .map(|entry| reading(role, device_type, &vars, &twin.tables, entry, units))
        .collect::<Result<Vec<_>, _>>()?;
    let rules = twin
        .rules
        .iter()
        .map(|rule| twin_rule(role, device_type, &vars, &twin.tables, rule, units))
        .collect::<Result<Vec<_>, _>>()?;
    let sessions = sessions(role, device_type, twin, &vars)?;
    let aggregates = aggregates(role, device_type, units)?;
    let setup = TwinSetup {
        role: role.clone(),
        device_type: device_type.clone(),
        data: twin.clone(),
        verbs,
        readings,
        sessions,
        aggregates,
    };
    Ok((setup, rules))
}

/// The eight types a table's keys and values may have (section 3.1).
fn is_table_type(value_type: &ValueType) -> bool {
    matches!(
        value_type,
        ValueType::Quantity(_)
            | ValueType::Enum(_)
            | ValueType::Int
            | ValueType::Bool
            | ValueType::Text
            | ValueType::Bytes
            | ValueType::Address
            | ValueType::Path
    )
}

/// The twin's ratings (section 4.6, item 5): each of a limit kind the type declares, with a
/// `min` of the dimension of its `max`, and every verb parameter held against that kind a
/// quantity of that dimension.
fn ratings(role: &Name, device_type: &DeviceType, twin: &Twin) -> Result<(), SimError> {
    for rating in &twin.rating {
        if !device_type.limit_kinds.contains(&rating.kind) {
            return Err(unknown(role, &rating.kind));
        }
        let dimension = &rating.max.unit.dimension;
        let min_fits = rating
            .min
            .as_ref()
            .is_none_or(|min| min.unit.dimension == *dimension);
        let bound_fit = device_type
            .verbs
            .iter()
            .flat_map(|verb| &verb.params)
            .filter(|param| param.limit.as_ref() == Some(&rating.kind))
            .all(|param| param.value_type == ValueType::Quantity(dimension.clone()));
        if !min_fits || !bound_fit {
            return Err(mismatch(role, &rating.kind));
        }
    }
    Ok(())
}

/// A twin verb entry (sections 4.2 and 4.6, item 6): the verb is the type's; its `set`, `put`,
/// `emit` and `later`, in that order, each in list order.
fn verb(
    role: &Name,
    device_type: &DeviceType,
    vars: &Vars<'_>,
    tables: &[TwinTable],
    entry: &TwinVerb,
) -> Result<VerbSetup, SimError> {
    let Some(declared) = device_type.verb(&entry.verb) else {
        return Err(unknown(role, &entry.verb));
    };
    let scope = Scope {
        params: Some(&declared.params),
        vars,
        tables,
    };
    let set = assignments(role, &entry.set, &scope)?;
    let put = entry
        .put
        .iter()
        .map(|put| put_setup(role, put, &scope))
        .collect::<Result<Vec<_>, _>>()?;
    let emit = emits(role, device_type, &entry.emit, &scope)?;
    let later = entry
        .later
        .iter()
        .map(|later| later_setup(role, &entry.verb, device_type, later, &scope))
        .collect::<Result<Vec<_>, _>>()?;
    let mut uses = Vec::new();
    for (_, expr) in &set {
        expr.params(&mut uses);
    }
    for put in &put {
        put.key.params(&mut uses);
        put.value.params(&mut uses);
    }
    emit_params(&emit, &mut uses);
    for later in &later {
        later.after.params(&mut uses);
        for (_, expr) in &later.set {
            expr.params(&mut uses);
        }
        emit_params(&later.emit, &mut uses);
    }
    Ok(VerbSetup {
        verb: entry.verb.clone(),
        set,
        put,
        emit,
        later,
        uses,
    })
}

pub(crate) fn emit_params(emits: &[EmitSetup], into: &mut Vec<Name>) {
    for emit in emits {
        for (_, expr) in &emit.fields {
            expr.params(into);
        }
    }
}

/// The `set` of a verb entry, a block, a twin rule or a session: each left side is a state variable
/// (inputs are driven by the model, not by verbs), and its expression gives a value of the
/// variable's kind without reading a table (section 4.6: a table entry may have no value, and
/// an assignment without a value would leave a state half applied).
pub(crate) fn assignments(
    role: &Name,
    pairs: &[(Name, hbs_catalog::TwinExpr)],
    scope: &Scope<'_>,
) -> Result<Vec<(Name, Expr)>, SimError> {
    let mut set: Vec<(Name, Expr)> = Vec::new();
    for (left, expr) in pairs {
        let Some(kind) = scope.vars.state(left) else {
            return Err(unknown(role, left));
        };
        let expr = resolve(role, left, expr, scope)?;
        if expr.has_lookup() || !fits(&expr, Target::Var(&kind), scope) {
            return Err(mismatch(role, left));
        }
        if set.iter().all(|(earlier, _)| earlier != left) {
            set.push((left.clone(), expr));
        }
    }
    Ok(set)
}

/// A `put` of a verb entry: the table is the twin's, and key and value fit its key and value
/// types without reading a table.
fn put_setup(role: &Name, put: &TwinPut, scope: &Scope<'_>) -> Result<PutSetup, SimError> {
    let Some(table) = scope.table(&put.table) else {
        return Err(unknown(role, &put.table));
    };
    let key = resolve(role, &put.table, &put.key, scope)?;
    let value = resolve(role, &put.table, &put.value, scope)?;
    let fit = !key.has_lookup()
        && !value.has_lookup()
        && fits(&key, Target::Type(&table.key), scope)
        && fits(&value, Target::Type(&table.value), scope);
    if !fit {
        return Err(mismatch(role, &put.table));
    }
    Ok(PutSetup {
        table: put.table.clone(),
        key,
        value,
    })
}

pub(crate) fn emits(
    role: &Name,
    device_type: &DeviceType,
    emits: &[TwinEmit],
    scope: &Scope<'_>,
) -> Result<Vec<EmitSetup>, SimError> {
    emits
        .iter()
        .map(|emit| emit_setup(role, device_type, emit, scope))
        .collect()
}

/// An event of a twin (section 4.6, "사건"): an event reading of the type, and per field (list
/// order) a field of that reading and an expression that fits it.
fn emit_setup(
    role: &Name,
    device_type: &DeviceType,
    emit: &TwinEmit,
    scope: &Scope<'_>,
) -> Result<EmitSetup, SimError> {
    let Some(declared) = device_type
        .reading(&emit.reading)
        .filter(|reading| reading.class == ReadingClass::Event)
    else {
        return Err(unknown(role, &emit.reading));
    };
    let mut fields: Vec<(Name, Expr)> = Vec::new();
    for (field, expr) in &emit.fields {
        let Some(declared_field) = declared.fields.iter().find(|known| known.name == *field) else {
            return Err(unknown(role, field));
        };
        let expr = resolve(role, field, expr, scope)?;
        if !fits(&expr, Target::Field(declared_field), scope) {
            return Err(mismatch(role, field));
        }
        if fields.iter().all(|(earlier, _)| earlier != field) {
            fields.push((field.clone(), expr));
        }
    }
    Ok(EmitSetup {
        declared: declared.clone(),
        fields,
    })
}

/// A `later` block of the verb `verb` (section 4.6, item 6): its delay is a duration parameter
/// of the verb or a duration literal, then its `set` and `emit` as the verb's own.
fn later_setup(
    role: &Name,
    verb: &Name,
    device_type: &DeviceType,
    later: &TwinLater,
    scope: &Scope<'_>,
) -> Result<LaterSetup, SimError> {
    let after = resolve(role, verb, &later.after, scope)?;
    if !is_delay(&after, scope) {
        return Err(mismatch(role, verb));
    }
    Ok(LaterSetup {
        after,
        set: assignments(role, &later.set, scope)?,
        emit: emits(role, device_type, &later.emit, scope)?,
    })
}

/// A twin reading entry (sections 4.2 and 4.6, item 7): the reading is the type's, its
/// conditions fit the variables they read, each field is the reading's and gets a value its
/// type takes (a parameter of the reading, a variable, a literal, a table entry, a mask), and
/// `otherwise` is a value of the first field.
fn reading(
    role: &Name,
    device_type: &DeviceType,
    vars: &Vars<'_>,
    tables: &[TwinTable],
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
    let scope = Scope {
        params: Some(&declared.params),
        vars,
        tables,
    };
    let mut values: Vec<(Name, Expr)> = Vec::new();
    for (field, expr) in &entry.values {
        let Some(declared_field) = declared.fields.iter().find(|known| known.name == *field) else {
            return Err(unknown(role, field));
        };
        let expr = resolve(role, field, expr, &scope)?;
        if !fits(&expr, Target::Field(declared_field), &scope) {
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
        let literal = Expr::Literal(otherwise.clone());
        if let Some(first) = first
            && !fits(&literal, Target::Field(first), &scope)
        {
            return Err(mismatch(role, &first.name));
        }
    }
    // The further cases (section 5.6): in list order, the conditions like the entry's, then a
    // value that fits the first field, as the entry's own value does.
    let first = entry
        .values
        .first()
        .and_then(|(field, _)| declared.fields.iter().find(|known| known.name == *field));
    let mut cases = Vec::with_capacity(entry.cases.len());
    for case in &entry.cases {
        let when = case
            .when
            .iter()
            .map(|condition| var_test(role, &entry.reading, vars, condition, units))
            .collect::<Result<Vec<_>, _>>()?;
        let value = match (&case.value, first) {
            (None, _) => None,
            (Some(expr), Some(first)) => {
                let expr = resolve(role, &first.name, expr, &scope)?;
                if !fits(&expr, Target::Field(first), &scope) {
                    return Err(mismatch(role, &first.name));
                }
                Some(expr)
            }
            // No first field breaks the shape below.
            (Some(_), None) => return Err(mismatch(role, &entry.reading)),
        };
        cases.push(CaseSetup { when, value });
    }
    // The shape the type decoder guarantees (section 4.4): `otherwise` exactly with a `when`,
    // and then a single field; further cases only with a `when`, each with a condition. A value
    // built by hand that breaks it is refused at the entry.
    let shaped = if entry.when.is_empty() {
        entry.otherwise.is_none() && entry.cases.is_empty()
    } else {
        entry.otherwise.is_some()
            && entry.values.len() == 1
            && entry.cases.iter().all(|case| !case.when.is_empty())
    };
    if !shaped {
        return Err(mismatch(role, &entry.reading));
    }
    let mut uses = Vec::new();
    for (_, expr) in &values {
        expr.params(&mut uses);
    }
    for case in &cases {
        if let Some(expr) = &case.value {
            expr.params(&mut uses);
        }
    }
    Ok(ReadingSetup {
        declared: declared.clone(),
        when,
        values,
        cases,
        otherwise: entry.otherwise.clone(),
        uses,
    })
}

/// A rule of a twin (section 4.6, item 8): its conditions read the twin's variables, its `set`
/// is a verb's `set` without parameters, its `emit` a verb's events.
fn twin_rule(
    role: &Name,
    device_type: &DeviceType,
    vars: &Vars<'_>,
    tables: &[TwinTable],
    rule: &TwinRule,
    units: &UnitTable,
) -> Result<TwinRuleSetup, SimError> {
    let when = rule
        .when
        .iter()
        .map(|condition| var_test(role, role, vars, condition, units))
        .collect::<Result<Vec<_>, _>>()?;
    let scope = Scope {
        params: None,
        vars,
        tables,
    };
    Ok(TwinRuleSetup {
        role: role.clone(),
        when,
        set: assignments(role, &rule.set, &scope)?,
        emit: emits(role, device_type, &rule.emit, &scope)?,
    })
}

/// A condition of a twin: a bare name of a variable, tested for its kind (sections 7.1 and
/// 7.3), with `$name` of another variable on the right. A left side of another form breaks the
/// shape of section 4.4 and is refused at `place` (the reading entry, or the twin's role for a
/// rule).
fn var_test(
    role: &Name,
    place: &Name,
    vars: &Vars<'_>,
    condition: &Condition,
    units: &UnitTable,
) -> Result<VarTest, SimError> {
    let Operand::Bare(var) = &condition.left else {
        return Err(mismatch(role, place));
    };
    let var = &var.value;
    let Some(kind) = vars.any(var) else {
        return Err(unknown(role, var));
    };
    let kinds = |name: &Name| vars.any(name);
    let test = Test::check(&condition.test, &Left::of_kind(&kind), units, Some(&kinds)).map_err(
        |unfit| match unfit {
            Unfit::Mismatch => mismatch(role, var),
            Unfit::Unknown(name) => unknown(role, &name),
        },
    )?;
    Ok(VarTest {
        var: var.clone(),
        test,
    })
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

/// A rule of the model as checked: a rule of the rule list, or an answer rule.
enum Checked {
    Rule(RuleSetup),
    Answer(AnswerSetup),
}

/// The calls an answer rule answers, as checked.
struct Trigger {
    role: Name,
    verb: Name,
    args: Vec<(Name, Value)>,
}

/// One rule of the model (sections 4.3, item 2, 4.6 and 6.5): its conditions, then its effects,
/// each in list order. A rule with an `on` is an answer rule: its `on` is checked at its place
/// among the effects, a second `on` is `Mismatch` at its verb, and a `draw` is `Mismatch` at its
/// input (an answer applies at an instant; a draw lasts while a rule is active, which an answer
/// rule never is).
fn model_rule(rule: &Rule, twins: &[TwinSetup], units: &UnitTable) -> Result<Checked, SimError> {
    let when = rule
        .when
        .iter()
        .map(|condition| field_test(condition, twins, units))
        .collect::<Result<Vec<_>, _>>()?;
    let answers = rule
        .effects
        .iter()
        .any(|effect| matches!(effect, RuleEffect::On { .. }));
    let mut draws = Vec::new();
    let mut effects = Vec::new();
    let mut trigger: Option<Trigger> = None;
    for effect in &rule.effects {
        match effect {
            RuleEffect::Draw { role, input, .. } if answers => return Err(mismatch(role, input)),
            RuleEffect::Draw { role, input, value } => draws.push(draw(role, input, value, twins)?),
            RuleEffect::Emit {
                role,
                reading,
                fields,
            } => effects.push(model_emit(role, reading, fields, twins, units)?),
            RuleEffect::Put {
                role,
                table,
                key,
                value,
            } => effects.push(model_put(role, table, key, value, twins, units)?),
            RuleEffect::On { role, verb, .. } if trigger.is_some() => {
                return Err(mismatch(role, verb));
            }
            RuleEffect::On { role, verb, args } => {
                trigger = Some(answered(role, verb, args, twins, units)?);
            }
            // An effect form of a later contract cannot be applied, so the rules cannot be
            // settled with it at the time the world starts (section 4.4).
            _ => return Err(SimError::Unsettled { at: Nanos(0) }),
        }
    }
    Ok(match trigger {
        Some(Trigger { role, verb, args }) => Checked::Answer(AnswerSetup {
            role,
            verb,
            args,
            when,
            after: rule.after,
            effects,
        }),
        None => Checked::Rule(RuleSetup {
            after: rule.after,
            body: RuleBody::Model(ModelRule {
                when,
                draws,
                effects,
            }),
        }),
    })
}

/// The `on` of an answer rule (section 6.5): the role is in the world, the verb is a verb of its
/// type with a twin entry (a verb without one is never carried out, so it has no call to
/// answer), and each argument (in model order) is a parameter of the verb, given once, whose
/// text the parameter's type reads (section 4.6, "모델의 글을 타입으로 읽기").
fn answered(
    role: &Name,
    verb: &Name,
    args: &[(Name, Spanned<String>)],
    twins: &[TwinSetup],
    units: &UnitTable,
) -> Result<Trigger, SimError> {
    let twin = twin_of(twins, role)?;
    let declared = twin
        .device_type
        .verb(verb)
        .filter(|_| twin.verbs.iter().any(|entry| entry.verb == *verb))
        .ok_or_else(|| unknown(role, verb))?;
    let mut given: Vec<(Name, Value)> = Vec::new();
    for (name, text) in args {
        let Some(param) = declared.params.iter().find(|param| param.name == *name) else {
            return Err(unknown(role, name));
        };
        if given.iter().any(|(earlier, _)| earlier == name) {
            return Err(mismatch(role, name));
        }
        let value = typed_text(&text.value, &param.value_type, units)
            .ok_or_else(|| mismatch(role, name))?;
        given.push((name.clone(), value));
    }
    Ok(Trigger {
        role: role.clone(),
        verb: verb.clone(),
        args: given,
    })
}

fn twin_of<'a>(twins: &'a [TwinSetup], role: &Name) -> Result<&'a TwinSetup, SimError> {
    twins
        .iter()
        .find(|twin| twin.role == *role)
        .ok_or_else(|| SimError::UnknownRole(role.clone()))
}

/// A condition of a rule (sections 4.3 and 4.6): `role.reading[.field]` with the reading's
/// arguments, of a level reading with a twin entry of the world, tested for the type of that
/// field (sections 7.1 and 7.3).
fn field_test(
    condition: &Condition,
    twins: &[TwinSetup],
    units: &UnitTable,
) -> Result<FieldTest, SimError> {
    let (role, reading, field, args) = match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } => (
            &role.value,
            &reading.value,
            field.as_ref().map_or(&reading.value, |field| &field.value),
            args,
        ),
        // The shape of section 4.4: a model condition reads `role.reading[.field]`. A bare name
        // stands where the role stands.
        Operand::Bare(name) => return Err(SimError::UnknownRole(name.value.clone())),
        // An operand form of a later contract names nothing this world reads, so the rules
        // cannot be settled with it at the time the world starts.
        _ => return Err(SimError::Unsettled { at: Nanos(0) }),
    };
    let twin = twin_of(twins, role)?;
    let Some(entry) = twin
        .readings
        .iter()
        .find(|entry| entry.declared.name == *reading)
    else {
        return Err(unknown(role, reading));
    };
    // A model condition reads a level (section 4.6 of the model, item 2).
    if entry.declared.class != ReadingClass::Level {
        return Err(unknown(role, reading));
    }
    let args = condition_args(role, entry, args, units)?;
    let declared_field = entry
        .declared
        .fields
        .iter()
        .find(|known| known.name == *field);
    let given = entry.values.iter().any(|(known, _)| known == field);
    let Some(declared_field) = declared_field.filter(|_| given) else {
        return Err(unknown(role, field));
    };
    let Some(left) = Left::of_type(&declared_field.value_type) else {
        return Err(mismatch(role, field));
    };
    let test =
        Test::check(&condition.test, &left, units, None).map_err(|_| mismatch(role, field))?;
    Ok(FieldTest {
        role: role.clone(),
        reading: reading.clone(),
        field: field.clone(),
        args,
        not_known: declared_field.not_known.clone(),
        test,
    })
}

/// The arguments of the reading of a model condition (section 4.6 of the model, item 1): each
/// (in written order) a parameter of the reading, given once, with a value of the condition
/// grammar of its type (the table of section 7.3); then every parameter that is required or
/// that the twin entry reads is given.
fn condition_args(
    role: &Name,
    entry: &ReadingSetup,
    args: &[Argument],
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, SimError> {
    let params = &entry.declared.params;
    let mut given: Vec<(Name, Value)> = Vec::new();
    for arg in args {
        let name = &arg.name.value;
        let Some(param) = params.iter().find(|param| param.name == *name) else {
            return Err(unknown(role, name));
        };
        if given.iter().any(|(earlier, _)| earlier == name) {
            return Err(mismatch(role, name));
        }
        let value = Left::of_type(&param.value_type)
            .and_then(|left| written(&arg.value.value, &left, units))
            .ok_or_else(|| mismatch(role, name))?;
        given.push((name.clone(), value));
    }
    for param in params {
        let needed = param.required || entry.uses.contains(&param.name);
        if needed && given.iter().all(|(arg, _)| *arg != param.name) {
            return Err(mismatch(role, &param.name));
        }
    }
    Ok(given)
}

/// An effect of a rule: a draw on an input of a role's twin that holds a quantity of the
/// draw's dimension.
fn draw(
    role: &Name,
    input: &Name,
    value: &Quantity,
    twins: &[TwinSetup],
) -> Result<Draw, SimError> {
    let twin = twin_of(twins, role)?;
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

/// An `emit` of the model (section 4.6 of the model, item 3): an event reading of the role's
/// type; each field named, or the reading's default field (its only field when it declares
/// none), once, with its text read by the field's type.
fn model_emit(
    role: &Name,
    reading: &Name,
    fields: &[(Option<Name>, Spanned<String>)],
    twins: &[TwinSetup],
    units: &UnitTable,
) -> Result<Effect, SimError> {
    let twin = twin_of(twins, role)?;
    let Some(declared) = twin
        .device_type
        .reading(reading)
        .filter(|declared| declared.class == ReadingClass::Event)
    else {
        return Err(unknown(role, reading));
    };
    let mut typed: Vec<(Name, Value)> = Vec::new();
    for (field, text) in fields {
        let field = match (field, &declared.default_field, declared.fields.as_slice()) {
            (Some(field), _, _) => field.clone(),
            (None, Some(default), _) => default.clone(),
            (None, None, [only]) => only.name.clone(),
            (None, None, _) => return Err(unknown(role, reading)),
        };
        let Some(declared_field) = declared.fields.iter().find(|known| known.name == field) else {
            return Err(unknown(role, &field));
        };
        if typed.iter().any(|(earlier, _)| *earlier == field) {
            return Err(mismatch(role, &field));
        }
        let Some(value) = typed_text(&text.value, &declared_field.value_type, units) else {
            return Err(mismatch(role, &field));
        };
        typed.push((field, value));
    }
    Ok(Effect::Emit {
        role: role.clone(),
        declared: declared.clone(),
        fields: typed,
    })
}

/// A `put` of the model (section 4.6 of the model, item 4): a table of the role's twin, and
/// the texts of key and value read by its key and value types.
fn model_put(
    role: &Name,
    table: &Name,
    key: &Spanned<String>,
    value: &Spanned<String>,
    twins: &[TwinSetup],
    units: &UnitTable,
) -> Result<Effect, SimError> {
    let twin = twin_of(twins, role)?;
    let Some(declared) = twin.data.tables.iter().find(|known| known.name == *table) else {
        return Err(unknown(role, table));
    };
    let key = typed_text(&key.value, &declared.key, units).ok_or_else(|| mismatch(role, table))?;
    let value =
        typed_text(&value.value, &declared.value, units).ok_or_else(|| mismatch(role, table))?;
    Ok(Effect::Put {
        role: role.clone(),
        table: table.clone(),
        key,
        value,
    })
}

/// A text of the model read by the type of its place (section 4.6, "모델의 글을 타입으로
/// 읽기"): a quantity of the dimension that `Quantity::parse` reads with `units`, spelling
/// kept; a word of the enumeration; an integer of the `.hbt` grammar (a number without a
/// fraction, or prefixed with `0x` or `0b`), an address being one that is not below 0 and fits
/// 64 bits; `true` or `false`; a text as it is; bytes of the `.hbt` form `hex"…"`; a path as it
/// is. `None` when it is none of them, and for a role or a unit symbol. Nothing is read from a
/// name or a spelling beyond that.
pub(crate) fn typed_text(text: &str, value_type: &ValueType, units: &UnitTable) -> Option<Value> {
    match value_type {
        ValueType::Quantity(dimension) => Quantity::parse(text, units)
            .ok()
            .filter(|quantity| quantity.unit.dimension == *dimension)
            .map(Value::Quantity),
        ValueType::Enum(words) => Name::new(text)
            .filter(|word| words.contains(word))
            .map(Value::Word),
        ValueType::Int => integer(text).map(Value::Int),
        ValueType::Address => integer(text)
            .and_then(|number| u64::try_from(number).ok())
            .map(Value::Address),
        ValueType::Bool => match text {
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ => None,
        },
        ValueType::Text => Some(Value::Text(text.to_owned())),
        ValueType::Bytes => match hbt_value(text)? {
            ValueExpr::Bytes(bytes) => Some(Value::Bytes(bytes)),
            _ => None,
        },
        ValueType::Path | ValueType::Image => Some(Value::Path(text.to_owned())),
        _ => None,
    }
}

/// A whole number of the `.hbt` grammar: a prefixed integer, or a number without a fraction
/// (a sign may come before it).
fn integer(text: &str) -> Option<i128> {
    match hbt_value(text)? {
        ValueExpr::Integer { value, .. } => Some(value),
        ValueExpr::Number(number) if number.scale() == 0 => Some(number.mantissa()),
        _ => None,
    }
}
