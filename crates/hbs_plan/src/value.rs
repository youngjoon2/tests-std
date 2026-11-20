//! Written values bound to the type a declaration gives them (description document, sections
//! 4.3, 4.4 and 4.6). A bound value is the value as written: the unit is the written one,
//! looked up in the unit table, never converted.

use hbs_schema::{
    DecimalError, Dimension, Quantity, QuantityError, Spanned, UnitTable, Value, ValueType,
};
use hbs_script::ValueExpr;
use hbs_text::ByteRange;

use crate::kind::PlanKind;

/// The words that are the two values of a `bool` (design 6.3).
const TRUE: &str = "true";
const FALSE: &str = "false";

/// Why a written value gives no bound value: a finding of the binding layer, on this range.
pub(crate) struct NoValue(pub(crate) PlanKind, pub(crate) ByteRange);

/// Whether a written value is of a form this crate binds: a number, a quantity or a word.
/// Every other form of the grammar (contract 22) is `not-supported-yet` here on the value,
/// whatever the parser made of it (plan W-4): the stage-1 parser holds such a value as a value
/// of a later form, the full parser as the form itself.
pub(crate) fn is_bound_form(value: &ValueExpr) -> bool {
    matches!(
        value,
        ValueExpr::Number(_) | ValueExpr::Quantity { .. } | ValueExpr::Word(_)
    )
}

/// The written value bound to the declared type, or why it does not bind.
///
/// A quantity needs a unit of the table (`unit-missing`, `unit-unknown` on the unit word) of
/// the declared dimension (`dimension-mismatch`). An integer is a number without a fraction,
/// a `bool` the word `true` or `false`, an enumeration one of its words. Anything else is
/// `value-type`. A value of another form than these three (a string, a tolerance, ...) is
/// `not-supported-yet` before any of this.
pub(crate) fn bind(
    written: &Spanned<ValueExpr>,
    declared: &ValueType,
    units: &UnitTable,
) -> Result<Value, NoValue> {
    let range = written.range;
    if !is_bound_form(&written.value) {
        return Err(NoValue(PlanKind::NotSupportedYet, range));
    }
    let not_this = NoValue(PlanKind::ValueType, range);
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
            None => Err(NoValue(PlanKind::UnitUnknown, unit.range)),
            Some(found) if found.dimension != dimension => {
                Err(NoValue(PlanKind::DimensionMismatch, written.range))
            }
            Some(found) => Ok(Quantity {
                value: *number,
                unit: found.clone(),
            }),
        },
        ValueExpr::Number(_) => Err(NoValue(PlanKind::UnitMissing, written.range)),
        ValueExpr::Word(_) => Err(NoValue(PlanKind::ValueType, written.range)),
        _ => Err(NoValue(PlanKind::NotSupportedYet, written.range)),
    }
}

/// The written duration of a `wait` or a `within`, as written: a quantity of time that is a
/// whole number of nanoseconds (`duration-not-whole-ns`). A time below zero or beyond `u64` ns
/// does not fit a duration (`value-type`).
pub(crate) fn duration(
    written: &Spanned<ValueExpr>,
    units: &UnitTable,
) -> Result<Quantity, NoValue> {
    let time = quantity(written, Dimension::Duration, units)?;
    match time.to_nanos() {
        Ok(_) => Ok(time),
        Err(error) => Err(NoValue(not_a_duration(&error), written.range)),
    }
}

/// The finding of a time that is no duration. Every error of `to_nanos` is named, so an error
/// a later widening adds does not fall to a kind by a wildcard.
fn not_a_duration(error: &QuantityError) -> PlanKind {
    match error {
        QuantityError::Number(DecimalError::Inexact) => PlanKind::DurationNotWholeNs,
        QuantityError::Number(_) => PlanKind::ValueType,
        QuantityError::DimensionMismatch { .. } => PlanKind::DimensionMismatch,
        QuantityError::TemperatureScales { .. } => PlanKind::TemperatureScales,
        QuantityError::ToleranceBelowZero => PlanKind::ToleranceBelowZero,
        QuantityError::RatioOfTemperature => PlanKind::RatioOfTemperature,
    }
}
