//! The expressions of a twin, as [`World::new`](crate::World::new) checks them (description
//! document, sections 4.2 and 4.6, tables "식의 이름" and "식의 맞음"): first the names an
//! expression reads, then whether what it gives fits its place.

use hbs_catalog::{Param, ReadingField, TwinExpr, TwinTable, TwinVar};
use hbs_schema::{Dimension, Name, Value, ValueType};

use crate::condition::Kind;
use crate::error::SimError;

/// A twin expression whose names were looked up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    /// The argument of this parameter of the call.
    Param(Name),
    /// The current value of a state variable or an input.
    Var(Name),
    /// This value.
    Literal(Value),
    /// The entry of a twin table at the key's value. No entry gives no value.
    Lookup { table: Name, key: Box<Expr> },
    /// The bitwise and of two integers. No value on one side gives no value.
    Masked { value: Box<Expr>, mask: Box<Expr> },
}

impl Expr {
    /// Adds the parameters it reads to `into`, each once.
    pub(crate) fn params(&self, into: &mut Vec<Name>) {
        match self {
            Expr::Param(param) => {
                if !into.contains(param) {
                    into.push(param.clone());
                }
            }
            Expr::Var(_) | Expr::Literal(_) => {}
            Expr::Lookup { key, .. } => key.params(into),
            Expr::Masked { value, mask } => {
                value.params(into);
                mask.params(into);
            }
        }
    }

    /// Whether a table is read in it, also inside a mask.
    pub(crate) fn has_lookup(&self) -> bool {
        match self {
            Expr::Param(_) | Expr::Var(_) | Expr::Literal(_) => false,
            Expr::Lookup { .. } => true,
            Expr::Masked { value, mask } => value.has_lookup() || mask.has_lookup(),
        }
    }
}

/// The kinds of a twin's variables. A name is looked up among the state variables first, then
/// among the inputs, and the first with that name is the one.
pub(crate) struct Vars<'a> {
    pub(crate) state: Vec<(&'a Name, Kind)>,
    pub(crate) inputs: Vec<(&'a Name, Kind)>,
}

impl<'a> Vars<'a> {
    /// The kind of each variable, from its start value, or the first variable whose start value
    /// is of no kind a variable takes.
    pub(crate) fn of(vars: &'a [TwinVar]) -> Result<Vec<(&'a Name, Kind)>, &'a Name> {
        vars.iter()
            .map(|var| {
                Kind::of(&var.initial)
                    .map(|kind| (&var.name, kind))
                    .ok_or(&var.name)
            })
            .collect()
    }

    pub(crate) fn state(&self, name: &Name) -> Option<Kind> {
        find_kind(&self.state, name)
    }

    pub(crate) fn any(&self, name: &Name) -> Option<Kind> {
        self.state(name).or_else(|| find_kind(&self.inputs, name))
    }
}

fn find_kind(vars: &[(&Name, Kind)], name: &Name) -> Option<Kind> {
    vars.iter()
        .find(|(var, _)| *var == name)
        .map(|(_, kind)| kind.clone())
}

/// The names an expression of one place may read: the parameters of its member (`None` for a
/// twin rule, which has no call), the twin's variables and its tables.
pub(crate) struct Scope<'a> {
    pub(crate) params: Option<&'a [Param]>,
    pub(crate) vars: &'a Vars<'a>,
    pub(crate) tables: &'a [TwinTable],
}

impl Scope<'_> {
    fn param(&self, name: &Name) -> Option<&Param> {
        self.params?.iter().find(|param| param.name == *name)
    }

    pub(crate) fn table(&self, name: &Name) -> Option<&TwinTable> {
        self.tables.iter().find(|table| table.name == *name)
    }

    /// The type of the parameter `name`, when the place has one of that name.
    pub(crate) fn param_type(&self, name: &Name) -> Option<&ValueType> {
        self.param(name).map(|param| &param.value_type)
    }
}

/// The place an expression gives its value to.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Target<'a> {
    /// A state variable of this kind.
    Var(&'a Kind),
    /// A field of a reading or of an event.
    Field(&'a ReadingField),
    /// A key or a value of a table of this type.
    Type(&'a ValueType),
}

/// What a place takes, as the fit sees it.
enum Place<'a> {
    Kind(&'a Kind),
    Type(&'a ValueType),
    /// A field of a quantity without a unit: no expression fits it (section 4.2).
    Nothing,
}

impl<'a> Target<'a> {
    fn place(self) -> Place<'a> {
        match self {
            Target::Var(kind) => Place::Kind(kind),
            Target::Field(field) => match (&field.value_type, &field.unit) {
                (ValueType::Quantity(_), None) => Place::Nothing,
                (value_type, _) => Place::Type(value_type),
            },
            Target::Type(value_type) => Place::Type(value_type),
        }
    }
}

/// The names of an expression at the place `place` of the twin of `role` (table "식의 이름" of
/// sections 4.2 and 4.6): a parameter of the member, a variable of the twin, a table of the
/// twin. A name that is none of them is `UnknownName` with that name; a table is looked up
/// before its key. An expression form of a later contract (section 4.4) fits no place.
pub(crate) fn resolve(
    role: &Name,
    place: &Name,
    expr: &TwinExpr,
    scope: &Scope<'_>,
) -> Result<Expr, SimError> {
    match expr {
        TwinExpr::Param(param) => match scope.param(param) {
            Some(_) => Ok(Expr::Param(param.clone())),
            None => Err(unknown(role, param)),
        },
        TwinExpr::Var(var) => match scope.vars.any(var) {
            Some(_) => Ok(Expr::Var(var.clone())),
            None => Err(unknown(role, var)),
        },
        TwinExpr::Literal(value) => Ok(Expr::Literal(value.clone())),
        TwinExpr::Lookup { table, key } => {
            if scope.table(table).is_none() {
                return Err(unknown(role, table));
            }
            Ok(Expr::Lookup {
                table: table.clone(),
                key: Box::new(resolve(role, place, key, scope)?),
            })
        }
        TwinExpr::Masked { value, mask } => Ok(Expr::Masked {
            value: Box::new(resolve(role, place, value, scope)?),
            mask: Box::new(resolve(role, place, mask, scope)?),
        }),
        _ => Err(mismatch(role, place)),
    }
}

/// Whether what a resolved expression gives fits a place (table "식의 맞음" of sections 4.2
/// and 4.6). A parameter fits when its type is the place's type (an image also fits a path),
/// or, for a variable, of its kind; a variable when its kind is the place's; a literal when it
/// is a value of the place's type or kind; a table when its value type is the place's and the
/// key fits the table's key type; a mask when the place takes an integer and both sides fit an
/// integer.
pub(crate) fn fits(expr: &Expr, target: Target<'_>, scope: &Scope<'_>) -> bool {
    let place = target.place();
    match expr {
        Expr::Param(param) => scope
            .param_type(param)
            .is_some_and(|given| type_fits(given, &place)),
        Expr::Var(var) => scope
            .vars
            .any(var)
            .is_some_and(|kind| kind_fits(&kind, &place)),
        Expr::Literal(value) => match place {
            Place::Kind(kind) => Kind::of(value).as_ref() == Some(kind),
            Place::Type(value_type) => is_of_type(value, value_type),
            Place::Nothing => false,
        },
        Expr::Lookup { table, key } => scope.table(table).is_some_and(|table| {
            type_fits(&table.value, &place) && fits(key, Target::Type(&table.key), scope)
        }),
        Expr::Masked { value, mask } => {
            let integer = matches!(place, Place::Kind(Kind::Int) | Place::Type(ValueType::Int));
            integer
                && fits(value, Target::Type(&ValueType::Int), scope)
                && fits(mask, Target::Type(&ValueType::Int), scope)
        }
    }
}

/// Whether values of the declared type `given` fit the place: a variable of their kind, or a
/// place of that very type (an image fits a path too).
fn type_fits(given: &ValueType, place: &Place<'_>) -> bool {
    match place {
        Place::Kind(kind) => Kind::of_type(given).as_ref() == Some(*kind),
        Place::Type(value_type) => {
            given == *value_type || (*given == ValueType::Image && **value_type == ValueType::Path)
        }
        Place::Nothing => false,
    }
}

fn kind_fits(kind: &Kind, place: &Place<'_>) -> bool {
    match place {
        Place::Kind(place) => kind == *place,
        Place::Type(value_type) => Kind::of_type(value_type).as_ref() == Some(kind),
        Place::Nothing => false,
    }
}

/// Whether a value is one of a declared type: a quantity of its dimension, a word of its list,
/// or the value form of the type (an image is a path). No value is a unit symbol in this world
/// (section 5.5, item 1).
pub(crate) fn is_of_type(value: &Value, value_type: &ValueType) -> bool {
    match (value, value_type) {
        (Value::Quantity(quantity), ValueType::Quantity(dimension)) => {
            quantity.unit.dimension == *dimension
        }
        (Value::Word(word), ValueType::Enum(words)) => words.contains(word),
        (Value::Int(_), ValueType::Int)
        | (Value::Bool(_), ValueType::Bool)
        | (Value::Text(_), ValueType::Text)
        | (Value::Bytes(_), ValueType::Bytes)
        | (Value::Address(_), ValueType::Address)
        | (Value::Path(_), ValueType::Path | ValueType::Image)
        | (Value::Role(_), ValueType::Role(_)) => true,
        _ => false,
    }
}

/// Whether a delay of a `later` block has the form section 4.6 takes: a parameter of the verb
/// of type `Quantity(Duration)` or a duration literal.
pub(crate) fn is_delay(expr: &Expr, scope: &Scope<'_>) -> bool {
    match expr {
        Expr::Param(param) => {
            scope.param_type(param) == Some(&ValueType::Quantity(Dimension::Duration))
        }
        Expr::Literal(Value::Quantity(quantity)) => quantity.unit.dimension == Dimension::Duration,
        _ => false,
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
