//! Whether what a twin session gives fits the place it gives it to (`hbs_catalog.md`, "P3-C1";
//! package P3-N2K): the values of `set`, of the fields of `emit` and of `fields`, held against the
//! decoded state variables, event readings and session fields.
//!
//! The rules are those `hbs_sim` builds a world by (`hbs_sim.md` 4.2 and 4.6, "식의 맞음"), so that
//! a declaration no world takes is a finding of its file. What has a finding of its own is not
//! leaned on (section 5.1, principle 3).

use hbs_schema::{Name, TreeEntry, TreeKind, TreeValue, Value, ValueType};
use hbs_text::ByteRange;

use crate::decode::Decoder;
use crate::findings::wording;
use crate::kind::CatalogKind;
use crate::model::{Param, Reading, TwinExpr, TwinTable, TwinVar};
use crate::session::{TwinSession, TwinSessionValue};

/// What one twin session gives, held once the file is decoded.
pub(crate) struct SessionFit {
    session: Name,
    given: Vec<Given>,
}

/// One value a twin session gives, its place and its range.
struct Given {
    place: Place,
    value: TwinSessionValue,
    range: ByteRange,
}

enum Place {
    /// A state variable of the twin (`set`).
    State(Name),
    /// A field of an event reading (`emit`).
    Event { reading: Name, field: Name },
    /// A field of the session (`fields`).
    Field(Name),
}

impl SessionFit {
    /// What the twin session `decoded` from these entries gives. Its lists are in file order, one
    /// item per entry.
    pub(crate) fn of(
        decoded: &TwinSession,
        set: Option<&TreeEntry>,
        emit: Option<&TreeEntry>,
        fields: Option<&TreeEntry>,
    ) -> SessionFit {
        let mut given = Vec::new();
        for ((var, expr), written) in decoded.set.iter().zip(values(set)) {
            given.push(Given {
                place: Place::State(var.clone()),
                value: TwinSessionValue::Expr(expr.clone()),
                range: written.range,
            });
        }
        for (event, written) in decoded.emit.iter().zip(values(emit)) {
            // A value that is no table is the expression of the event's default field.
            let parts = match &written.kind {
                TreeKind::Table(table) => table.entries.iter().map(|entry| &entry.value).collect(),
                _ => vec![written],
            };
            for ((field, expr), written) in event.fields.iter().zip(parts) {
                given.push(Given {
                    place: Place::Event {
                        reading: event.reading.clone(),
                        field: field.clone(),
                    },
                    value: TwinSessionValue::Expr(expr.clone()),
                    range: written.range,
                });
            }
        }
        for ((field, value), written) in decoded.fields.iter().zip(values(fields)) {
            given.push(Given {
                place: Place::Field(field.clone()),
                value: value.clone(),
                range: written.range,
            });
        }
        SessionFit {
            session: decoded.session.clone(),
            given,
        }
    }
}

/// The values of the table an entry holds, in file order.
fn values(entry: Option<&TreeEntry>) -> Vec<&TreeValue> {
    match entry.map(|entry| &entry.value.kind) {
        Some(TreeKind::Table(table)) => table.entries.iter().map(|entry| &entry.value).collect(),
        _ => Vec::new(),
    }
}

impl Decoder<'_, '_> {
    /// Every value of every twin session fits its place (`value-type` on the value).
    pub(crate) fn session_fit_rule(&mut self, readings: &[&Reading]) {
        for fit in std::mem::take(&mut self.session_fits) {
            let Some(session) = self.resources.session(&fit.session) else {
                continue;
            };
            let names = Names {
                params: &session.params,
                vars: &self.twin_vars,
                tables: &self.twin_tables,
            };
            for given in &fit.given {
                let (takes, named) = match &given.place {
                    Place::State(var) => (names.kind(var).map(Takes::Kind), var),
                    Place::Event { reading, field } => {
                        let declared = readings
                            .iter()
                            .find(|known| known.name == *reading)
                            .and_then(|known| known.fields.iter().find(|of| of.name == *field));
                        let takes = declared.map(|of| Takes::Type(of.value_type.clone()));
                        (takes, field)
                    }
                    Place::Field(field) => {
                        let declared = session.fields.iter().find(|of| of.field.name == *field);
                        let takes = declared.map(|of| Takes::Type(of.field.value_type.clone()));
                        (takes, field)
                    }
                };
                let Some(takes) = takes else {
                    continue;
                };
                let fault = match &given.value {
                    TwinSessionValue::Expr(expr)
                        if matches!(given.place, Place::State(_)) && reads_table(expr) =>
                    {
                        wording!(
                            "set cannot read a twin table: a key that is not in it has no value.",
                            "`set`에는 쌍둥이의 표를 쓸 수 없다. 표에 없는 열쇠에는 값이 없다"
                        )
                    }
                    TwinSessionValue::Expr(expr) if names.fits(expr, &takes) != Some(false) => {
                        continue;
                    }
                    TwinSessionValue::Ticks if takes.takes_type(&ValueType::Int) => continue,
                    TwinSessionValue::Expr(_) | TwinSessionValue::Ticks => wording!(
                        "The value does not have the type of {}.",
                        "`{}`의 타입에 맞는 값이 아니다",
                        named.as_str()
                    ),
                };
                self.findings
                    .report(CatalogKind::ValueType, given.range, fault);
            }
        }
    }
}

/// The names an expression of a twin session reads.
struct Names<'a> {
    params: &'a [Param],
    vars: &'a [TwinVar],
    tables: &'a [TwinTable],
}

impl Names<'_> {
    /// The kind of a variable of the twin, which its first value gives.
    fn kind(&self, var: &Name) -> Option<ValueType> {
        let var = self.vars.iter().find(|known| known.name == *var)?;
        kind_of(&var.initial)
    }

    /// Whether what `expr` gives fits a place. `None` when it reads a name that did not decode.
    fn fits(&self, expr: &TwinExpr, takes: &Takes) -> Option<bool> {
        let int = Takes::Type(ValueType::Int);
        Some(match expr {
            TwinExpr::Param(param) => {
                let param = self.params.iter().find(|known| known.name == *param)?;
                takes.takes_type(&param.value_type)
            }
            TwinExpr::Var(var) => takes.takes_kind(&self.kind(var)?),
            TwinExpr::Literal(value) => takes.takes_value(value),
            TwinExpr::Lookup { table, key } => {
                let table = self.tables.iter().find(|known| known.name == *table)?;
                takes.takes_type(&table.value) && self.fits(key, &Takes::Type(table.key.clone()))?
            }
            TwinExpr::Masked { value, mask } => {
                takes.takes_type(&ValueType::Int)
                    && self.fits(value, &int)?
                    && self.fits(mask, &int)?
            }
        })
    }
}

/// What a place takes.
enum Takes {
    /// A state variable: every value of its kind ([`kind_of`]).
    Kind(ValueType),
    /// A field, or the key of a table: the values of its type.
    Type(ValueType),
}

impl Takes {
    /// Whether it takes the values of a declared type. An image is a path too.
    fn takes_type(&self, given: &ValueType) -> bool {
        match self {
            Takes::Kind(kind) => kind_of_type(given).as_ref() == Some(kind),
            Takes::Type(of) => {
                given == of || (*given == ValueType::Image && *of == ValueType::Path)
            }
        }
    }

    /// Whether it takes the values of a variable of this kind. The word of a variable is held
    /// against the list of an enumeration only when it is read.
    fn takes_kind(&self, given: &ValueType) -> bool {
        match self {
            Takes::Kind(kind) => kind == given,
            Takes::Type(of) => kind_of_type(of).as_ref() == Some(given),
        }
    }

    fn takes_value(&self, value: &Value) -> bool {
        match self {
            Takes::Kind(kind) => kind_of(value).as_ref() == Some(kind),
            Takes::Type(of) => is_of_type(value, of),
        }
    }
}

/// The kind of a value a twin variable holds: a quantity of its dimension, a word (an enumeration
/// without a list), an integer, a truth value or a text. No variable holds another value.
fn kind_of(value: &Value) -> Option<ValueType> {
    match value {
        Value::Quantity(quantity) => Some(ValueType::Quantity(quantity.unit.dimension.clone())),
        Value::Word(_) => Some(ValueType::Enum(Vec::new())),
        Value::Int(_) => Some(ValueType::Int),
        Value::Bool(_) => Some(ValueType::Bool),
        Value::Text(_) => Some(ValueType::Text),
        _ => None,
    }
}

/// The kind of the values of a declared type, when a twin variable can hold them.
fn kind_of_type(value_type: &ValueType) -> Option<ValueType> {
    match value_type {
        ValueType::Enum(_) => Some(ValueType::Enum(Vec::new())),
        ValueType::Quantity(_) | ValueType::Int | ValueType::Bool | ValueType::Text => {
            Some(value_type.clone())
        }
        _ => None,
    }
}

/// Whether a literal is a value of a declared type.
fn is_of_type(value: &Value, value_type: &ValueType) -> bool {
    match (value, value_type) {
        (Value::Quantity(quantity), ValueType::Quantity(dimension)) => {
            quantity.unit.dimension == *dimension
        }
        (Value::Word(word), ValueType::Enum(words)) => words.contains(word),
        (Value::Int(_), ValueType::Int)
        | (Value::Bool(_), ValueType::Bool)
        | (Value::Text(_), ValueType::Text)
        | (Value::Bytes(_), ValueType::Bytes) => true,
        // No other value is the literal of a twin (section 16.6).
        _ => false,
    }
}

/// Whether an expression reads a table, also inside a mask.
fn reads_table(expr: &TwinExpr) -> bool {
    match expr {
        TwinExpr::Param(_) | TwinExpr::Var(_) | TwinExpr::Literal(_) => false,
        TwinExpr::Lookup { .. } => true,
        TwinExpr::Masked { value, mask } => reads_table(value) || reads_table(mask),
    }
}
