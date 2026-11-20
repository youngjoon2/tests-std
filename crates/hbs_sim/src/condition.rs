//! The conditions of twin readings and of model rules: which tests a left side of a kind takes
//! (description document, section 7.1) and whether a value passes one (section 7.2).

use std::cmp::Ordering;

use hbs_schema::{Dimension, Name, Quantity, UnitTable, Value};
use hbs_script::{CompareOp, ConditionTest, ValueExpr};

use crate::error::SimError;

/// The kind of a twin variable, which its start value gives (section 3). It never changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A quantity of this dimension.
    Quantity(Dimension),
    /// A word. A variable declares no list of words; a reading field does.
    Word,
}

impl Kind {
    /// The kind of a value: a quantity of its dimension or a word. `None` for every other value,
    /// which no twin variable takes.
    pub(crate) fn of(value: &Value) -> Option<Kind> {
        match value {
            Value::Quantity(quantity) => Some(Kind::Quantity(quantity.unit.dimension.clone())),
            Value::Word(_) => Some(Kind::Word),
            _ => None,
        }
    }
}

/// The left side of a condition, as the check of section 7.1 sees it.
#[derive(Clone, Debug)]
pub(crate) enum Left<'a> {
    /// A quantity of this dimension: a variable of that kind, or a field of type `Quantity(d)`.
    Quantity(Dimension),
    /// A word. A model condition reads a field and holds the words it declares; a twin condition
    /// reads a variable, which declares none, so its word is not held against a list.
    Word(Option<&'a [Name]>),
}

/// A checked test: the value of the condition text read against the unit table, for the kind
/// of its left side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Test {
    Compare {
        op: CompareOp,
        value: Quantity,
    },
    /// Both ends belong to the range.
    InRange {
        low: Quantity,
        high: Quantity,
    },
    /// `==` when `equal`, `!=` otherwise.
    Word {
        equal: bool,
        word: Name,
    },
}

impl Test {
    /// The test that `test` is for a left side of kind `left`, or `None` when it does not fit
    /// (section 7.1): a quantity takes the six comparisons and `in`, with values whose unit the
    /// table has in the same dimension; a word takes `==` and `!=` with a word, from the list
    /// when the left side declares one.
    pub(crate) fn check(test: &ConditionTest, left: Left<'_>, units: &UnitTable) -> Option<Test> {
        match (left, test) {
            (Left::Quantity(dimension), ConditionTest::Compare { op, value }) => {
                Some(Test::Compare {
                    op: op.value,
                    value: quantity(&value.value, dimension, units)?,
                })
            }
            (Left::Quantity(dimension), ConditionTest::InRange { low, high }) => {
                Some(Test::InRange {
                    low: quantity(&low.value, dimension.clone(), units)?,
                    high: quantity(&high.value, dimension, units)?,
                })
            }
            (Left::Word(declared), ConditionTest::Compare { op, value }) => {
                let equal = match op.value {
                    CompareOp::Eq => true,
                    CompareOp::Ne => false,
                    CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => return None,
                };
                let ValueExpr::Word(word) = &value.value else {
                    return None;
                };
                if declared.is_some_and(|words| !words.contains(word)) {
                    return None;
                }
                Some(Test::Word {
                    equal,
                    word: word.clone(),
                })
            }
            _ => None,
        }
    }

    /// Whether `left`, the value of the place `name` of `role`, passes (section 7.2). A
    /// quantity is compared by number, not by spelling; a word by its bytes. Both ends of a
    /// range are compared, so a comparison that has no result is never hidden behind the other
    /// one. A value of another kind than the test was checked for does not fit its place.
    pub(crate) fn holds(&self, left: &Value, role: &Name, name: &Name) -> Result<bool, SimError> {
        match (self, left) {
            (Test::Compare { op, value }, Value::Quantity(left)) => {
                let order = left.compare(value).map_err(SimError::Value)?;
                Ok(passes(*op, order))
            }
            (Test::InRange { low, high }, Value::Quantity(left)) => {
                let from_low = left.compare(low).map_err(SimError::Value)?;
                let to_high = left.compare(high).map_err(SimError::Value)?;
                Ok(from_low != Ordering::Less && to_high != Ordering::Greater)
            }
            (Test::Word { equal, word }, Value::Word(left)) => Ok((left == word) == *equal),
            _ => Err(SimError::Mismatch {
                role: role.clone(),
                name: name.clone(),
            }),
        }
    }
}

/// Whether `left OP value` holds when `left` stands in `order` to `value`.
fn passes(op: CompareOp, order: Ordering) -> bool {
    match op {
        CompareOp::Eq => order == Ordering::Equal,
        CompareOp::Ne => order != Ordering::Equal,
        CompareOp::Lt => order == Ordering::Less,
        CompareOp::Le => order != Ordering::Greater,
        CompareOp::Gt => order == Ordering::Greater,
        CompareOp::Ge => order != Ordering::Less,
    }
}

/// The quantity a value of a condition is, when it is a number with a unit that `units` has
/// in `dimension`. The unit of the condition text is a spelling the parser did not look up.
fn quantity(value: &ValueExpr, dimension: Dimension, units: &UnitTable) -> Option<Quantity> {
    let ValueExpr::Quantity { number, unit } = value else {
        return None;
    };
    let unit = units.lookup(&unit.value)?;
    (unit.dimension == dimension).then(|| Quantity {
        value: *number,
        unit: unit.clone(),
    })
}
