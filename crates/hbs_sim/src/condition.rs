//! The conditions of twin readings, twin rules and model rules: which tests a left side of a
//! kind takes (description document, sections 7.1 and 7.3) and whether a value passes one
//! (sections 7.2 and 7.3).

use std::cmp::Ordering;

use hbs_schema::{Dimension, Name, Quantity, UnitTable, Value, ValueType};
use hbs_script::{CompareOp, ConditionTest, Reference, ValueExpr};

use crate::error::SimError;

/// The kind of a twin variable, which its start value gives (sections 3 and 3.1). It never
/// changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A quantity of this dimension.
    Quantity(Dimension),
    /// A word. A variable declares no list of words; a reading field does.
    Word,
    Int,
    Bool,
    Text,
}

impl Kind {
    /// The kind of a value: a quantity of its dimension, a word, an integer, a truth value or a
    /// text. `None` for every other value, which no twin variable takes.
    pub(crate) fn of(value: &Value) -> Option<Kind> {
        match value {
            Value::Quantity(quantity) => Some(Kind::Quantity(quantity.unit.dimension.clone())),
            Value::Word(_) => Some(Kind::Word),
            Value::Int(_) => Some(Kind::Int),
            Value::Bool(_) => Some(Kind::Bool),
            Value::Text(_) => Some(Kind::Text),
            _ => None,
        }
    }

    /// The kind of the values of a declared type, when a variable can hold them: a quantity of
    /// its dimension, a word of any enumeration, an integer, a truth value, a text.
    pub(crate) fn of_type(value_type: &ValueType) -> Option<Kind> {
        match value_type {
            ValueType::Quantity(dimension) => Some(Kind::Quantity(dimension.clone())),
            ValueType::Enum(_) => Some(Kind::Word),
            ValueType::Int => Some(Kind::Int),
            ValueType::Bool => Some(Kind::Bool),
            ValueType::Text => Some(Kind::Text),
            _ => None,
        }
    }
}

/// The left side of a condition, as the check of sections 7.1 and 7.3 sees it.
#[derive(Clone, Debug)]
pub(crate) enum Left<'a> {
    /// A quantity of this dimension: a variable of that kind, or a field of type `Quantity(d)`.
    Quantity(Dimension),
    /// A word. A model condition reads a field and holds the words it declares; a twin
    /// condition reads a variable, which declares none, so its word is not held against a list.
    Word(Option<&'a [Name]>),
    Int,
    /// An address: a field of a model condition (no twin variable holds one).
    Address,
    Bool,
    Text,
    /// Bytes: a field of a model condition (no twin variable holds them).
    Bytes,
}

impl Left<'_> {
    /// The left side a twin variable of this kind is.
    pub(crate) fn of_kind(kind: &Kind) -> Left<'static> {
        match kind {
            Kind::Quantity(dimension) => Left::Quantity(dimension.clone()),
            Kind::Word => Left::Word(None),
            Kind::Int => Left::Int,
            Kind::Bool => Left::Bool,
            Kind::Text => Left::Text,
        }
    }

    /// The left side a reading field or a reading argument of this type is. `None` for a type
    /// no condition reads (a path, an image, a role, a unit symbol).
    pub(crate) fn of_type(value_type: &ValueType) -> Option<Left<'_>> {
        match value_type {
            ValueType::Quantity(dimension) => Some(Left::Quantity(dimension.clone())),
            ValueType::Enum(words) => Some(Left::Word(Some(words))),
            ValueType::Int => Some(Left::Int),
            ValueType::Address => Some(Left::Address),
            ValueType::Bool => Some(Left::Bool),
            ValueType::Text => Some(Left::Text),
            ValueType::Bytes => Some(Left::Bytes),
            _ => None,
        }
    }

    /// Whether the six comparisons and `in` take it; the other kinds take `==` and `!=` only.
    fn ordered(&self) -> bool {
        matches!(self, Left::Quantity(_) | Left::Int | Left::Address)
    }

    /// Whether a variable of `kind` holds values of this left side: a quantity of the same
    /// dimension, a word, an integer, a truth value, a text.
    fn holds_kind(&self, kind: &Kind) -> bool {
        match (self, kind) {
            (Left::Quantity(left), Kind::Quantity(right)) => left == right,
            (Left::Word(_), Kind::Word)
            | (Left::Int, Kind::Int)
            | (Left::Bool, Kind::Bool)
            | (Left::Text, Kind::Text) => true,
            _ => false,
        }
    }
}

/// A checked test: the value of the condition text read against the unit table, for the kind
/// of its left side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Test {
    Compare {
        op: CompareOp,
        value: Right,
    },
    /// Both ends belong to the range.
    InRange {
        low: Right,
        high: Right,
    },
}

/// The right side of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Right {
    /// This value, of the kind of the left side.
    Value(Value),
    /// `$name`: the current value of this variable of the same twin (a twin condition only).
    Var(Name),
}

/// Why a test does not fit its left side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unfit {
    /// The test or one of its values does not fit the kind of the left side.
    Mismatch,
    /// `$name` names no variable of the twin.
    Unknown(Name),
}

/// The kinds of the variables a `$name` of a twin condition may name. A model condition has
/// none: it takes no `$name`.
pub(crate) type VarKinds<'a> = Option<&'a dyn Fn(&Name) -> Option<Kind>>;

/// The current value of the variable a `$name` names, at evaluation.
pub(crate) type VarValues<'a> = &'a dyn Fn(&Name) -> Result<Value, SimError>;

impl Test {
    /// The test that `test` is for a left side `left`, or why it does not fit (sections 7.1
    /// and 7.3). Every `$name` is looked up before anything is held against the left side, so
    /// a name the twin does not have is that name, whatever else does not fit. A quantity, an
    /// integer and an address take the six comparisons and `in`; a word, a truth value, a text
    /// and bytes take `==` and `!=`. The values are read for the kind of the left side.
    pub(crate) fn check(
        test: &ConditionTest,
        left: &Left<'_>,
        units: &UnitTable,
        vars: VarKinds<'_>,
    ) -> Result<Test, Unfit> {
        let values: Vec<&ValueExpr> = match test {
            ConditionTest::Compare { value, .. } => vec![&value.value],
            ConditionTest::InRange { low, high } => vec![&low.value, &high.value],
            _ => Vec::new(),
        };
        if let Some(vars) = vars {
            for value in values {
                if let ValueExpr::Reference(Reference::Name { name, field: None }) = value
                    && vars(name).is_none()
                {
                    return Err(Unfit::Unknown(name.clone()));
                }
            }
        }
        match test {
            ConditionTest::Compare { op, value } => {
                let equality = matches!(op.value, CompareOp::Eq | CompareOp::Ne);
                if !left.ordered() && !equality {
                    return Err(Unfit::Mismatch);
                }
                Ok(Test::Compare {
                    op: op.value,
                    value: right(&value.value, left, units, vars)?,
                })
            }
            ConditionTest::InRange { low, high } if left.ordered() => Ok(Test::InRange {
                low: right(&low.value, left, units, vars)?,
                high: right(&high.value, left, units, vars)?,
            }),
            _ => Err(Unfit::Mismatch),
        }
    }

    /// Whether `left`, the value of the place `name` of `role`, passes (sections 7.2 and 7.3).
    /// A quantity is compared by number, not by spelling; an integer and an address by number;
    /// a word, a truth value, a text and bytes by sameness. A `$name` is the variable's value
    /// now. Both ends of a range are compared, so a comparison that has no result is never
    /// hidden behind the other one. A value of another kind than the test was checked for does
    /// not fit its place.
    pub(crate) fn holds(
        &self,
        left: &Value,
        vars: VarValues<'_>,
        role: &Name,
        name: &Name,
    ) -> Result<bool, SimError> {
        match self {
            Test::Compare { op, value } => {
                let value = resolve(value, vars)?;
                Ok(passes(*op, compare(left, &value, role, name)?))
            }
            Test::InRange { low, high } => {
                let low = resolve(low, vars)?;
                let high = resolve(high, vars)?;
                let from_low = compare(left, &low, role, name)?;
                let to_high = compare(left, &high, role, name)?;
                Ok(matches!(
                    (from_low, to_high),
                    (Outcome::Order(low), Outcome::Order(high))
                        if low != Ordering::Less && high != Ordering::Greater
                ))
            }
        }
    }
}

/// The right side of a test for the left side `left`: a `$name` of a variable of the same kind
/// (a twin condition only), or a value of the condition text read for that kind.
fn right(
    value: &ValueExpr,
    left: &Left<'_>,
    units: &UnitTable,
    vars: VarKinds<'_>,
) -> Result<Right, Unfit> {
    if let ValueExpr::Reference(Reference::Name { name, field: None }) = value {
        let kind = vars
            .ok_or(Unfit::Mismatch)
            .and_then(|vars| vars(name).ok_or_else(|| Unfit::Unknown(name.clone())))?;
        return if left.holds_kind(&kind) {
            Ok(Right::Var(name.clone()))
        } else {
            Err(Unfit::Mismatch)
        };
    }
    written(value, left, units)
        .map(Right::Value)
        .ok_or(Unfit::Mismatch)
}

/// The value a value of a condition text is for a left side (the tables of sections 7.1 and
/// 7.3): a number with a unit that `units` has in the dimension of a quantity; a word, from
/// the list a field declares; an integer, prefixed or a number written without a fraction (an
/// address is one that is not below 0 and fits 64 bits); the word `true` or `false` for a
/// truth value; a text; bytes. `None` when it is none of them. The unit of the condition text
/// is a spelling the parser did not look up.
pub(crate) fn written(value: &ValueExpr, left: &Left<'_>, units: &UnitTable) -> Option<Value> {
    match (left, value) {
        (Left::Quantity(dimension), ValueExpr::Quantity { number, unit }) => {
            let unit = units.lookup(&unit.value)?;
            (unit.dimension == *dimension).then(|| {
                Value::Quantity(Quantity {
                    value: *number,
                    unit: unit.clone(),
                })
            })
        }
        (Left::Word(declared), ValueExpr::Word(word)) => {
            if declared.is_some_and(|words| !words.contains(word)) {
                return None;
            }
            Some(Value::Word(word.clone()))
        }
        (Left::Int, value) => whole(value).map(Value::Int),
        (Left::Address, value) => whole(value)
            .and_then(|number| u64::try_from(number).ok())
            .map(Value::Address),
        (Left::Bool, ValueExpr::Word(word)) => match word.as_str() {
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ => None,
        },
        (Left::Text, ValueExpr::Text(text)) => Some(Value::Text(text.clone())),
        (Left::Bytes, ValueExpr::Bytes(bytes)) => Some(Value::Bytes(bytes.clone())),
        _ => None,
    }
}

/// A whole number of a condition text: a prefixed integer, or a number written without a
/// fraction.
fn whole(value: &ValueExpr) -> Option<i128> {
    match value {
        ValueExpr::Integer { value, .. } => Some(*value),
        ValueExpr::Number(number) if number.scale() == 0 => Some(number.mantissa()),
        _ => None,
    }
}

fn resolve(right: &Right, vars: VarValues<'_>) -> Result<Value, SimError> {
    match right {
        Right::Value(value) => Ok(value.clone()),
        Right::Var(name) => vars(name),
    }
}

/// How a left value stands to a right value: an order for the ordered kinds, sameness for the
/// others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Order(Ordering),
    Same(bool),
}

fn compare(left: &Value, right: &Value, role: &Name, name: &Name) -> Result<Outcome, SimError> {
    match (left, right) {
        (Value::Quantity(left), Value::Quantity(right)) => left
            .compare(right)
            .map(Outcome::Order)
            .map_err(SimError::Value),
        (Value::Int(left), Value::Int(right)) => Ok(Outcome::Order(left.cmp(right))),
        (Value::Address(left), Value::Address(right)) => Ok(Outcome::Order(left.cmp(right))),
        (Value::Word(left), Value::Word(right)) => Ok(Outcome::Same(left == right)),
        (Value::Bool(left), Value::Bool(right)) => Ok(Outcome::Same(left == right)),
        (Value::Text(left), Value::Text(right)) => Ok(Outcome::Same(left == right)),
        (Value::Bytes(left), Value::Bytes(right)) => Ok(Outcome::Same(left == right)),
        _ => Err(SimError::Mismatch {
            role: role.clone(),
            name: name.clone(),
        }),
    }
}

/// Whether `left OP value` holds when `left` stands to `value` as `outcome` says. A kind
/// without an order takes `==` and `!=` only (the check refuses the others).
fn passes(op: CompareOp, outcome: Outcome) -> bool {
    match (op, outcome) {
        (CompareOp::Eq, Outcome::Same(same)) => same,
        (CompareOp::Ne, Outcome::Same(same)) => !same,
        (_, Outcome::Same(_)) => false,
        (CompareOp::Eq, Outcome::Order(order)) => order == Ordering::Equal,
        (CompareOp::Ne, Outcome::Order(order)) => order != Ordering::Equal,
        (CompareOp::Lt, Outcome::Order(order)) => order == Ordering::Less,
        (CompareOp::Le, Outcome::Order(order)) => order != Ordering::Greater,
        (CompareOp::Gt, Outcome::Order(order)) => order == Ordering::Greater,
        (CompareOp::Ge, Outcome::Order(order)) => order != Ordering::Less,
    }
}
