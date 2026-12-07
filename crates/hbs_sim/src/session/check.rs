//! The twin's sessions and aggregate primitives as [`World::new`](crate::World::new) checks them
//! (`hbs_sim.md`, "P3-C1" and section 4.6): the names they use against the type and the twin,
//! and the types of their values. The type decoder looked at all of this already
//! (`hbs_catalog.md`, "P3-C1"); a hand-built value that breaks it is `UnknownName` or `Mismatch` at
//! its place.

use hbs_catalog::session::{Ends, Resides, Session, TwinAggregate, TwinSession, TwinSessionValue};
use hbs_catalog::{DeviceType, Param, Reading, ReadingClass, Twin, TwinExpr};
use hbs_schema::{Dimension, Name, Unit, UnitTable, ValueType};

use crate::error::SimError;
use crate::expr::{Expr, Scope, Target, Vars, fits, is_delay, mismatch, resolve, unknown};
use crate::run::delay;
use crate::setup::{EmitSetup, assignments, emit_params, emits};

/// A session the twin serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SessionSetup {
    /// The session the type declares under that name.
    pub(crate) declared: Session,
    /// The period of the ticks: a duration parameter of the session or a duration above 0.
    pub(crate) every: Option<Expr>,
    /// How long the session lasts, in the same form. Present exactly when it ends by itself.
    pub(crate) lasts: Option<Expr>,
    /// What a tick does: one entry per state variable, then the events in list order.
    pub(crate) set: Vec<(Name, Expr)>,
    pub(crate) emit: Vec<EmitSetup>,
    /// The fields the twin gives, in the order the session declares them: the place of each
    /// among `declared.fields`, and its value.
    pub(crate) fields: Vec<(usize, FieldValue)>,
    /// The parameters the entry reads (`{p}`): a start must give them.
    pub(crate) uses: Vec<Name>,
}

/// The value of one field of a twin session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FieldValue {
    Expr(Expr),
    /// The ticks since the start.
    Ticks,
}

/// An aggregate reading the twin serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AggregateSetup {
    /// The reading the type declares under that name.
    pub(crate) declared: Reading,
    /// The event reading whose items it summarises.
    pub(crate) of: Name,
    /// The parameter that gives the window.
    pub(crate) over: Name,
    /// The parameters that narrow the items, and the field of `of` each is held against.
    pub(crate) filters: Vec<(Name, Name)>,
    /// One primitive per field, the first the entry lists for it.
    pub(crate) fields: Vec<(Name, TwinAggregate)>,
    /// The unit a gap is counted in before it is given in its field's unit.
    pub(crate) nanosecond: Unit,
}

impl AggregateSetup {
    /// The fields of `of` whose values an answer looks at.
    pub(crate) fn reads(&self) -> impl Iterator<Item = &Name> {
        let filters = self.filters.iter().map(|(_, field)| field);
        let ends = self
            .fields
            .iter()
            .filter_map(|(_, primitive)| match primitive {
                TwinAggregate::Min { field } | TwinAggregate::Max { field } => Some(field),
                TwinAggregate::Count | TwinAggregate::MaxGap => None,
            });
        filters.chain(ends)
    }
}

/// The sessions of a twin, in list order. Of two entries for one session the first counts
/// (section 4.4): a look-up finds it first.
pub(crate) fn sessions(
    role: &Name,
    device_type: &DeviceType,
    twin: &Twin,
    vars: &Vars<'_>,
) -> Result<Vec<SessionSetup>, SimError> {
    device_type
        .resources
        .twin_sessions
        .iter()
        .map(|entry| session(role, device_type, twin, vars, entry))
        .collect()
}

/// One session of a twin: the session is the type's; its `every` and `lasts` are times; its
/// `set` and `emit` are a verb's with the session's parameters; its fields are the session's,
/// each with a value its type takes; a session the device keeps going has a stopping verb the
/// twin models. A secret parameter is no name an expression reads.
fn session(
    role: &Name,
    device_type: &DeviceType,
    twin: &Twin,
    vars: &Vars<'_>,
    entry: &TwinSession,
) -> Result<SessionSetup, SimError> {
    let Some(declared) = device_type.resources.session(&entry.session) else {
        return Err(unknown(role, &entry.session));
    };
    let params: Vec<Param> = declared
        .params
        .iter()
        .filter(|param| param.value_type != ValueType::Secret)
        .cloned()
        .collect();
    let scope = Scope {
        params: Some(&params),
        vars,
        tables: &twin.tables,
    };
    let time = |expr: &Option<TwinExpr>| {
        expr.as_ref()
            .map(|expr| time(role, &entry.session, expr, &scope))
            .transpose()
    };
    let every = time(&entry.every)?;
    let lasts = time(&entry.lasts)?;
    if lasts.is_some() != (declared.ends == Ends::ByItself) {
        return Err(mismatch(role, &entry.session));
    }
    let set = assignments(role, &entry.set, &scope)?;
    let emit = emits(role, device_type, &entry.emit, &scope)?;
    let mut fields: Vec<(usize, FieldValue)> = Vec::new();
    for (field, value) in &entry.fields {
        let place = declared
            .fields
            .iter()
            .enumerate()
            .find(|(_, known)| known.field.name == *field);
        let Some((place, known)) = place else {
            return Err(unknown(role, field));
        };
        let value = match value {
            TwinSessionValue::Ticks if known.field.value_type == ValueType::Int => {
                FieldValue::Ticks
            }
            TwinSessionValue::Ticks => return Err(mismatch(role, field)),
            TwinSessionValue::Expr(expr) => {
                let expr = resolve(role, field, expr, &scope)?;
                if !fits(&expr, Target::Field(&known.field), &scope) {
                    return Err(mismatch(role, field));
                }
                FieldValue::Expr(expr)
            }
        };
        if fields.iter().all(|(earlier, _)| *earlier != place) {
            fields.push((place, value));
        }
    }
    fields.sort_by_key(|(place, _)| *place);
    if declared.resides == Resides::Device {
        match &declared.stopped_by {
            None => return Err(mismatch(role, &entry.session)),
            Some(verb) if twin.verbs.iter().all(|entry| entry.verb != *verb) => {
                return Err(unknown(role, verb));
            }
            Some(_) => {}
        }
    }
    let mut uses = Vec::new();
    for expr in every.iter().chain(&lasts) {
        expr.params(&mut uses);
    }
    for (_, expr) in &set {
        expr.params(&mut uses);
    }
    emit_params(&emit, &mut uses);
    for (_, value) in &fields {
        if let FieldValue::Expr(expr) = value {
            expr.params(&mut uses);
        }
    }
    Ok(SessionSetup {
        declared: declared.clone(),
        every,
        lasts,
        set,
        emit,
        fields,
        uses,
    })
}

/// `every` or `lasts` of the session `session`: a duration parameter of it, or a duration above
/// 0 in whole nanoseconds.
fn time(role: &Name, session: &Name, expr: &TwinExpr, scope: &Scope<'_>) -> Result<Expr, SimError> {
    let expr = resolve(role, session, expr, scope)?;
    let fit = is_delay(&expr, scope)
        && match &expr {
            Expr::Literal(value) => delay(value).is_some(),
            _ => true,
        };
    if fit {
        Ok(expr)
    } else {
        Err(mismatch(role, session))
    }
}

/// The aggregate readings of a twin, in list order. Of two entries for one reading the first
/// counts (section 4.4): a look-up finds it first.
pub(crate) fn aggregates(
    role: &Name,
    device_type: &DeviceType,
    units: &UnitTable,
) -> Result<Vec<AggregateSetup>, SimError> {
    device_type
        .resources
        .twin_aggregates
        .iter()
        .map(|(reading, fields)| aggregate(role, device_type, reading, fields, units))
        .collect()
}

/// One aggregate reading of a twin: the reading is a level of the type that declares an
/// aggregate, of an event reading, over a duration parameter; every parameter that filters is
/// held against a field of its own type; every field is the reading's and has the type of what
/// its primitive gives.
fn aggregate(
    role: &Name,
    device_type: &DeviceType,
    reading: &Name,
    entries: &[(Name, TwinAggregate)],
    units: &UnitTable,
) -> Result<AggregateSetup, SimError> {
    let (Some(declared), Some(aggregate)) = (
        device_type.reading(reading),
        device_type.resources.aggregate(reading),
    ) else {
        return Err(unknown(role, reading));
    };
    if declared.class != ReadingClass::Level {
        return Err(mismatch(role, reading));
    }
    let Some(of) = device_type
        .reading(&aggregate.of)
        .filter(|of| of.class == ReadingClass::Event)
    else {
        return Err(unknown(role, &aggregate.of));
    };
    let Some(over) = declared
        .params
        .iter()
        .find(|param| param.name == aggregate.over)
    else {
        return Err(unknown(role, &aggregate.over));
    };
    if over.value_type != ValueType::Quantity(Dimension::Duration) {
        return Err(mismatch(role, &over.name));
    }
    let event_type = |field: &Name| {
        of.fields
            .iter()
            .find(|known| known.name == *field)
            .map(|known| &known.value_type)
            .ok_or_else(|| unknown(role, field))
    };
    let mut filters = Vec::new();
    for param in &declared.params {
        let Some(field) = &param.filter else {
            continue;
        };
        if !comparable(&param.value_type, event_type(field)?) {
            return Err(mismatch(role, &param.name));
        }
        filters.push((param.name.clone(), field.clone()));
    }
    let mut fields: Vec<(Name, TwinAggregate)> = Vec::new();
    for (field, primitive) in entries {
        let Some(known) = declared.fields.iter().find(|known| known.name == *field) else {
            return Err(unknown(role, field));
        };
        let fit = match primitive {
            TwinAggregate::Count => known.value_type == ValueType::Int,
            TwinAggregate::MaxGap => {
                known.value_type == ValueType::Quantity(Dimension::Duration) && known.unit.is_some()
            }
            TwinAggregate::Min { field: of } | TwinAggregate::Max { field: of } => {
                let given = event_type(of)?;
                *given == known.value_type
                    && matches!(given, ValueType::Int | ValueType::Quantity(_))
            }
        };
        if !fit {
            return Err(mismatch(role, field));
        }
        if fields.iter().all(|(earlier, _)| earlier != field) {
            fields.push((field.clone(), primitive.clone()));
        }
    }
    // Every unit table holds the product's units; a gap has no value without this one.
    let Some(nanosecond) = units.lookup("ns") else {
        return Err(mismatch(role, reading));
    };
    Ok(AggregateSetup {
        declared: declared.clone(),
        of: of.name.clone(),
        over: over.name.clone(),
        filters,
        fields,
        nanosecond: nanosecond.clone(),
    })
}

/// Whether a value of the parameter's type can be the value of a field of that type: the same
/// type, or two enumerations (their words are held against each other). Values of other types
/// are never equal, so such a filter would leave no item and the count would be a made-up 0.
fn comparable(param: &ValueType, field: &ValueType) -> bool {
    param == field || matches!((param, field), (ValueType::Enum(_), ValueType::Enum(_)))
}
