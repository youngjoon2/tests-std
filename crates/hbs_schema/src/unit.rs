//! Dimensions, units, the product unit table and quantities.

use std::cmp::Ordering;
use std::fmt;

use crate::decimal::{Decimal, DecimalError, Exact};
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
}

impl Quantity {
    /// Reads a number and a unit of `units`, written with or without a space (`12 V`, `12V`).
    ///
    /// The number part is the longest run of `+`, `-`, digits and `.` at the start, read by
    /// [`Decimal::parse`]. Spaces (U+0020) may follow. The unit part is the longest run after
    /// them without a space. The errors are looked at in this order: the number, a missing
    /// unit, an unknown unit, text after the unit.
    pub fn parse(text: &str, units: &UnitTable) -> Result<Quantity, QuantityParseError> {
        let number_end = text
            .find(|letter: char| !matches!(letter, '+' | '-' | '.' | '0'..='9'))
            .unwrap_or(text.len());
        let (number, rest) = text.split_at(number_end);
        let value = Decimal::parse(number).map_err(QuantityParseError::Number)?;
        let rest = rest.trim_start_matches(' ');
        let (symbol, trailing) = rest.split_at(rest.find(' ').unwrap_or(rest.len()));
        if symbol.is_empty() {
            return Err(QuantityParseError::UnitMissing);
        }
        let unit = units
            .lookup(symbol)
            .ok_or_else(|| QuantityParseError::UnitUnknown {
                symbol: symbol.to_owned(),
            })?;
        if !trailing.is_empty() {
            return Err(QuantityParseError::Trailing {
                at: text.len() - trailing.len(),
            });
        }
        Ok(Quantity {
            value,
            unit: unit.clone(),
        })
    }

    /// The number in the base unit of the dimension: the value times the factor, at the
    /// smallest scale not below the scale of the value that holds it exactly.
    pub fn to_base(&self) -> Result<Decimal, QuantityError> {
        let (value, factor) = (self.value, self.unit.factor);
        Exact {
            negative: (value.mantissa() < 0) ^ (factor.mantissa() < 0),
            numerator: [
                value.mantissa().unsigned_abs(),
                factor.mantissa().unsigned_abs(),
            ],
            denominator: 1,
            shift: i32::from(value.scale()) + i32::from(factor.scale()),
        }
        .at_least(value.scale(), Decimal::MAX_SCALE)
        .map_err(QuantityError::Number)
    }

    /// The numeric order of two quantities of one dimension, by their numbers in the base
    /// unit. Two dimensions are an error, never an order.
    pub fn compare(&self, other: &Quantity) -> Result<Ordering, QuantityError> {
        self.same_dimension(other.unit.dimension)?;
        Ok(self.to_base()?.cmp_value(&other.to_base()?))
    }

    /// The same quantity in another unit of the same dimension, exact or an error: the value
    /// times the factor of its unit divided by the factor of `to`, at the smallest scale not
    /// below the scale of the value that holds it. A factor of zero in `to` is a division by
    /// zero.
    pub fn convert(&self, to: &Unit) -> Result<Quantity, QuantityError> {
        self.same_dimension(to.dimension)?;
        let (value, from, into) = (self.value, self.unit.factor, to.factor);
        // value * from / into = |v| * |f| / |t| * 10^-(scale v + scale f - scale t).
        let value = Exact {
            negative: (value.mantissa() < 0) ^ (from.mantissa() < 0) ^ (into.mantissa() < 0),
            numerator: [
                value.mantissa().unsigned_abs(),
                from.mantissa().unsigned_abs(),
            ],
            denominator: into.mantissa().unsigned_abs(),
            shift: i32::from(value.scale()) + i32::from(from.scale()) - i32::from(into.scale()),
        }
        .at_least(value.scale(), Decimal::MAX_SCALE)
        .map_err(QuantityError::Number)?;
        Ok(Quantity {
            value,
            unit: to.clone(),
        })
    }

    /// The exact sum, in the unit of `self`: `other` is converted to that unit first.
    pub fn checked_add(&self, other: &Quantity) -> Result<Quantity, QuantityError> {
        let other = self.in_my_unit(other)?;
        let value = self
            .value
            .checked_add(&other)
            .map_err(QuantityError::Number)?;
        Ok(Quantity {
            value,
            unit: self.unit.clone(),
        })
    }

    /// The exact difference, in the unit of `self`: `other` is converted to that unit first.
    pub fn checked_sub(&self, other: &Quantity) -> Result<Quantity, QuantityError> {
        let other = self.in_my_unit(other)?;
        let value = self
            .value
            .checked_sub(&other)
            .map_err(QuantityError::Number)?;
        Ok(Quantity {
            value,
            unit: self.unit.clone(),
        })
    }

    /// A duration as whole nanoseconds. A part of a nanosecond is looked at before the range:
    /// [`DecimalError::Inexact`] first, then [`DecimalError::Overflow`] for a negative time or
    /// one beyond `u64`.
    pub fn to_nanos(&self) -> Result<Nanos, QuantityError> {
        self.same_dimension(Dimension::Duration)?;
        let (value, factor) = (self.value, self.unit.factor);
        // The number of seconds times 10^9, which must be held at scale 0.
        let nanos = Exact {
            negative: (value.mantissa() < 0) ^ (factor.mantissa() < 0),
            numerator: [
                value.mantissa().unsigned_abs(),
                factor.mantissa().unsigned_abs(),
            ],
            denominator: 1,
            shift: i32::from(value.scale()) + i32::from(factor.scale()) - 9,
        }
        .at_least(0, 0)
        .map_err(QuantityError::Number)?;
        u64::try_from(nanos.mantissa())
            .map(Nanos)
            .map_err(|_| QuantityError::Number(DecimalError::Overflow))
    }

    /// The number of `other` in the unit of `self`, after the dimension check that names the
    /// dimension of `self` on the left.
    fn in_my_unit(&self, other: &Quantity) -> Result<Decimal, QuantityError> {
        self.same_dimension(other.unit.dimension)?;
        Ok(other.convert(&self.unit)?.value)
    }

    fn same_dimension(&self, right: Dimension) -> Result<(), QuantityError> {
        let left = self.unit.dimension;
        if left == right {
            Ok(())
        } else {
            Err(QuantityError::DimensionMismatch { left, right })
        }
    }
}

/// The spaced canonical form: the number, one space (U+0020) and the symbol (`12 V`).
impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit.symbol)
    }
}
