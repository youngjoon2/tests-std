//! Dimensions, units, the product unit table and quantities.

use std::cmp::Ordering;

use crate::decimal::{Decimal, DecimalError};
use crate::time::Nanos;

/// What a unit measures. Temperature and the data dimensions arrive with a later contract.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dimension {
    Voltage,
    Current,
    Power,
    Resistance,
    Frequency,
    Duration,
    Ratio,
}

/// One spelled unit.
///
/// `factor` converts a number in this unit to the base unit of the dimension by
/// multiplication. Symbols are ASCII and are listed one by one: no prefix is applied to a
/// unit by rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub symbol: String,
    pub dimension: Dimension,
    pub factor: Decimal,
}

/// The units a registry knows, by symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitTable {
    units: Vec<Unit>,
}

/// The product table of stage 1, in the order `UnitTable::units` gives it. Base units have
/// the factor 1; the base of a ratio is the pure number.
const PRODUCT_UNITS: [(&str, Dimension, Decimal); 26] = [
    ("uV", Dimension::Voltage, Decimal::constant(1, 6)),
    ("mV", Dimension::Voltage, Decimal::constant(1, 3)),
    ("V", Dimension::Voltage, Decimal::constant(1, 0)),
    ("kV", Dimension::Voltage, Decimal::constant(1000, 0)),
    ("uA", Dimension::Current, Decimal::constant(1, 6)),
    ("mA", Dimension::Current, Decimal::constant(1, 3)),
    ("A", Dimension::Current, Decimal::constant(1, 0)),
    ("mW", Dimension::Power, Decimal::constant(1, 3)),
    ("W", Dimension::Power, Decimal::constant(1, 0)),
    ("kW", Dimension::Power, Decimal::constant(1000, 0)),
    ("mohm", Dimension::Resistance, Decimal::constant(1, 3)),
    ("ohm", Dimension::Resistance, Decimal::constant(1, 0)),
    ("kohm", Dimension::Resistance, Decimal::constant(1000, 0)),
    (
        "Mohm",
        Dimension::Resistance,
        Decimal::constant(1_000_000, 0),
    ),
    ("Hz", Dimension::Frequency, Decimal::constant(1, 0)),
    ("kHz", Dimension::Frequency, Decimal::constant(1000, 0)),
    ("MHz", Dimension::Frequency, Decimal::constant(1_000_000, 0)),
    (
        "GHz",
        Dimension::Frequency,
        Decimal::constant(1_000_000_000, 0),
    ),
    ("ns", Dimension::Duration, Decimal::constant(1, 9)),
    ("us", Dimension::Duration, Decimal::constant(1, 6)),
    ("ms", Dimension::Duration, Decimal::constant(1, 3)),
    ("s", Dimension::Duration, Decimal::constant(1, 0)),
    ("min", Dimension::Duration, Decimal::constant(60, 0)),
    ("h", Dimension::Duration, Decimal::constant(3600, 0)),
    ("%", Dimension::Ratio, Decimal::constant(1, 2)),
    ("ppm", Dimension::Ratio, Decimal::constant(1, 6)),
];

impl UnitTable {
    /// The units the product defines. Packs add theirs with a later contract.
    pub fn product() -> UnitTable {
        let units = PRODUCT_UNITS
            .iter()
            .map(|&(symbol, dimension, factor)| Unit {
                symbol: symbol.to_owned(),
                dimension,
                factor,
            })
            .collect();
        UnitTable { units }
    }

    /// Every unit of the table, in table order.
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The unit with exactly this symbol. Letter case counts.
    pub fn lookup(&self, symbol: &str) -> Option<&Unit> {
        self.units.iter().find(|unit| unit.symbol == symbol)
    }
}

/// A number with a unit. There is no quantity without a unit.
///
/// `==` compares the spelling of the number and the unit, so `1 V` and `1000 mV` are not
/// equal here. The numeric comparison is [`Quantity::compare`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub value: Decimal,
    pub unit: Unit,
}

/// Why a calculation with quantities has no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuantityError {
    /// The two sides measure different things. `left` is the dimension of the receiver.
    DimensionMismatch { left: Dimension, right: Dimension },
    /// The number calculation has no result.
    Number(DecimalError),
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// Why a text is not a quantity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuantityParseError {
    /// The number part is not a number.
    Number(DecimalError),
    /// The text ends after the number.
    UnitMissing,
    /// The table has no unit with this symbol. The symbol is kept as written.
    UnitUnknown { symbol: String },
    /// Something follows the unit, from this byte on.
    Trailing { at: usize },
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

impl Quantity {
    /// Reads a number and a unit of `units`, written with or without a space (`12 V`, `12V`).
    pub fn parse(_text: &str, _units: &UnitTable) -> Result<Quantity, QuantityParseError> {
        Err(QuantityParseError::NotInThisStage)
    }

    /// The number in the base unit of the dimension.
    pub fn to_base(&self) -> Result<Decimal, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }

    /// The numeric order of two quantities of one dimension. Two dimensions are an error,
    /// never an order.
    pub fn compare(&self, _other: &Quantity) -> Result<Ordering, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }

    /// The same quantity in another unit of the same dimension, exact or an error.
    pub fn convert(&self, _to: &Unit) -> Result<Quantity, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }

    /// The exact sum, in the unit of `self`.
    pub fn checked_add(&self, _other: &Quantity) -> Result<Quantity, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }

    /// The exact difference, in the unit of `self`.
    pub fn checked_sub(&self, _other: &Quantity) -> Result<Quantity, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }

    /// A duration as whole nanoseconds.
    pub fn to_nanos(&self) -> Result<Nanos, QuantityError> {
        Err(QuantityError::NotInThisStage)
    }
}
