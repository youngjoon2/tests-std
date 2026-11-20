//! Written values bound to the type a declaration gives them (description document, sections
//! 4.3, 4.4 and 4.6). A bound value is the value as written: the unit is the written one,
//! looked up in the unit table, never converted.

use hbs_schema::{
    DecimalError, Dimension, Nanos, Quantity, QuantityError, Spanned, UnitTable, Value, ValueType,
};
use hbs_script::ValueExpr;
use hbs_text::ByteRange;

use crate::kind::PlanKind;

/// The words that are the two values of a `bool` (design 6.3).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// Why a written value gives no bound value.
pub(crate) enum NoValue {
    /// A finding of the binding layer, on this range.
    Finding(PlanKind, ByteRange),
    /// A value form of a later contract. The script gave the line its diagnostic.
    Later,
}

/// The written value bound to the declared type, or why it does not bind.
///
/// A quantity needs a unit of the table (`unit-missing`, `unit-unknown` on the unit word) of
/// the declared dimension (`dimension-mismatch`). An integer is a number without a fraction,
/// a `bool` the word `true` or `false`, an enumeration one of its words. Anything else is
/// `value-type`. Strings are a later form: the script holds them as `ValueExpr::Unsupported`.
pub(crate) fn bind(
    written: &Spanned<ValueExpr>,
    declared: &ValueType,
    units: &UnitTable,
) -> Result<Value, NoValue> {
    let range = written.range;
    if matches!(written.value, ValueExpr::Unsupported) {
        return Err(NoValue::Later);
    }
    let not_this = NoValue::Finding(PlanKind::ValueType, range);
    match declared {
        ValueType::Quantity(dimension) => {
            quantity(written, dimension.clone(), units).map(Value::Quantity)
        }
        ValueType::Int => match &written.value {
            ValueExpr::Number(number) if number.scale() == 0 => Ok(Value::Int(number.mantissa())),
            _ => Err(not_this),
        },
        ValueType::Bool => match &written.value {
            ValueExpr::Word(word) if word.as_str() == TRUE => Ok(Value::Bool(true)),
            ValueExpr::Word(word) if word.as_str() == FALSE => Ok(Value::Bool(false)),
            _ => Err(not_this),
        },
        ValueType::Enum(words) => match &written.value {
            ValueExpr::Word(word) if words.contains(word) => Ok(Value::Word(word.clone())),
            _ => Err(not_this),
        },
        // `Text` takes only string forms, which are later forms (contract 22); the value types
        // of later contracts take nothing in stage 1.
        _ => Err(not_this),
    }
}

/// The written value as a quantity of `dimension`.
fn quantity(
    written: &Spanned<ValueExpr>,
    dimension: Dimension,
    units: &UnitTable,
) -> Result<Quantity, NoValue> {
    match &written.value {
        ValueExpr::Quantity { number, unit } => match units.lookup(&unit.value) {
            None => Err(NoValue::Finding(PlanKind::UnitUnknown, unit.range)),
            Some(found) if found.dimension != dimension => {
                Err(NoValue::Finding(PlanKind::DimensionMismatch, written.range))
            }
            Some(found) => Ok(Quantity {
                value: *number,
                unit: found.clone(),
            }),
        },
        ValueExpr::Unsupported => Err(NoValue::Later),
        ValueExpr::Number(_) => Err(NoValue::Finding(PlanKind::UnitMissing, written.range)),
        _ => Err(NoValue::Finding(PlanKind::ValueType, written.range)),
    }
}

/// The written duration of a `wait` or a `within` in ns: a quantity of time that is a whole
/// number of nanoseconds (`duration-not-whole-ns`). A time below zero or beyond `u64` ns does
/// not fit a duration (`value-type`).
pub(crate) fn duration(written: &Spanned<ValueExpr>, units: &UnitTable) -> Result<Nanos, NoValue> {
    let time = quantity(written, Dimension::Duration, units)?;
    time.to_nanos().map_err(|error| {
        let kind = match error {
            QuantityError::Number(DecimalError::Inexact) => PlanKind::DurationNotWholeNs,
            _ => PlanKind::ValueType,
        };
        NoValue::Finding(kind, written.range)
    })
}
