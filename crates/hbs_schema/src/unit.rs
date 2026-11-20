//! Dimensions, units, the product unit table, pack unit declarations and quantities.

use std::cmp::Ordering;
use std::fmt;

use crate::decimal::{Decimal, DecimalError, Exact};
use crate::name::TypeName;
use crate::time::Nanos;

/// What a unit measures.
///
/// A pack dimension is named by its qualified name (`<pack id>.<word>`), never by an index
/// into a table, so it is the same value in every table and in none. That name is why a
/// dimension is not `Copy`.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Dimension {
    Voltage,
    Current,
    Power,
    Resistance,
    Frequency,
    Duration,
    Ratio,
    Temperature,
    /// An amount of data (`bit`, `byte`, `kB`, `MB`).
    Data,
    /// Data per time (`bps`, `kbps`, `Mbps`).
    DataRate,
    /// A dimension a pack declares, by its qualified name (`demo.speed`).
    Pack(TypeName),
}

/// The words of the product dimensions that have one (design 6.8). `Data` and `DataRate`
/// have no word: the design names none.
const DIMENSION_WORDS: [(&str, Dimension); 8] = [
    ("voltage", Dimension::Voltage),
    ("current", Dimension::Current),
    ("power", Dimension::Power),
    ("resistance", Dimension::Resistance),
    ("frequency", Dimension::Frequency),
    ("duration", Dimension::Duration),
    ("temperature", Dimension::Temperature),
    ("ratio", Dimension::Ratio),
];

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
/// the factor 1; the base of a ratio is the pure number. The temperature and data units of
/// contract 14 widened are appended by its implementation package (S2-N1); until then a
/// stage-1 test pins this table (plan W-1).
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

/// One unit a pack declares, as the declaration writes it: the symbol, the dimension (a
/// product dimension word or the qualified name of a pack dimension) and the exact factor
/// to the base unit of that dimension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitDecl {
    pub symbol: String,
    pub dimension: String,
    pub factor: Decimal,
}

/// Why a declared unit is not in the table [`UnitTable::with_units`] gives. Nothing wins
/// silently: a unit in conflict is left out for every pack that declares it, and the problem
/// names them all.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitProblem {
    /// The symbol is not a name (`[A-Za-z_][A-Za-z0-9_]*`).
    SymbolInvalid { pack: TypeName, symbol: String },
    /// The factor is zero or below zero.
    FactorNotPositive { pack: TypeName, symbol: String },
    /// The dimension is neither a product dimension word nor a dimension name of the
    /// declaring pack. `dimension` is kept as written.
    DimensionUnknown {
        pack: TypeName,
        symbol: String,
        dimension: String,
    },
    /// The table already has the symbol, or two or more declarations carry it. `packs` are
    /// the declaring packs in the order given, each once.
    SymbolTaken {
        symbol: String,
        packs: Vec<TypeName>,
    },
    /// The table already has the pack dimension, or two or more entries name it. `packs` are
    /// the declaring packs in the order given, each once.
    DimensionTaken {
        dimension: TypeName,
        packs: Vec<TypeName>,
    },
    /// A new pack dimension has no unit whose factor is one.
    BaseMissing { pack: TypeName, dimension: TypeName },
    /// The stage stub (plan C-1): no declaration was looked at.
    NotInThisStage,
}

impl UnitTable {
    /// The units the product defines, in table order.
    pub fn product() -> UnitTable {
        let units = PRODUCT_UNITS
            .iter()
            .map(|(symbol, dimension, factor)| Unit {
                symbol: (*symbol).to_owned(),
                dimension: dimension.clone(),
                factor: *factor,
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

    /// This table with the units of every selected pack, given in one call: each pack's id
    /// with its declarations. The call never fails as a whole; a declaration that is not
    /// added is a problem of the list. A symbol or a pack dimension declared twice is left
    /// out for every pack that declares it, never added for one of them.
    ///
    /// Stage stub (plan C-1): this table unchanged and the one problem
    /// [`UnitProblem::NotInThisStage`].
    pub fn with_units(
        &self,
        _declared: &[(&TypeName, &[UnitDecl])],
    ) -> (UnitTable, Vec<UnitProblem>) {
        (self.clone(), vec![UnitProblem::NotInThisStage])
    }

    /// The dimension a type word names: a product dimension word (`voltage`, `current`,
    /// `power`, `resistance`, `frequency`, `duration`, `temperature`, `ratio`), or the
    /// qualified name of a pack dimension this table has a unit of. `None` for every other
    /// text. Letter case counts.
    pub fn dimension_named(&self, word: &str) -> Option<Dimension> {
        if let Some((_, dimension)) = DIMENSION_WORDS.iter().find(|(known, _)| *known == word) {
            return Some(dimension.clone());
        }
        self.units.iter().find_map(|unit| match &unit.dimension {
            Dimension::Pack(name) if name.as_str() == word => Some(unit.dimension.clone()),
            _ => None,
        })
    }

    /// The word [`UnitTable::dimension_named`] reads for this dimension: the product word, or
    /// the qualified name of a pack dimension this table has a unit of. `None` for `Data` and
    /// `DataRate`, which have no word, and for a pack dimension this table does not have.
    pub fn dimension_name(&self, dimension: &Dimension) -> Option<&str> {
        if let Some((word, _)) = DIMENSION_WORDS.iter().find(|(_, known)| known == dimension) {
            return Some(word);
        }
        self.units.iter().find_map(|unit| match &unit.dimension {
            Dimension::Pack(name) if unit.dimension == *dimension => Some(name.as_str()),
            _ => None,
        })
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
    /// Two temperatures in different units (`degC`, `K`): their zero points differ, which a
    /// factor cannot say, so they are not compared or converted. `left` is the symbol of the
    /// receiver.
    TemperatureScales { left: String, right: String },
    /// The stage stub (plan C-1) of [`Tolerance::bounds`](crate::Tolerance::bounds).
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
        self.same_dimension(&other.unit.dimension)?;
        Ok(self.to_base()?.cmp_value(&other.to_base()?))
    }

    /// The same quantity in another unit of the same dimension, exact or an error: the value
    /// times the factor of its unit divided by the factor of `to`, at the smallest scale not
    /// below the scale of the value that holds it. A factor of zero in `to` is a division by
    /// zero.
    pub fn convert(&self, to: &Unit) -> Result<Quantity, QuantityError> {
        self.same_dimension(&to.dimension)?;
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
        self.same_dimension(&Dimension::Duration)?;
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
        self.same_dimension(&other.unit.dimension)?;
        Ok(other.convert(&self.unit)?.value)
    }

    fn same_dimension(&self, right: &Dimension) -> Result<(), QuantityError> {
        let left = &self.unit.dimension;
        if left == right {
            Ok(())
        } else {
            Err(QuantityError::DimensionMismatch {
                left: left.clone(),
                right: right.clone(),
            })
        }
    }
}

/// The spaced canonical form: the number, one space (U+0020) and the symbol (`12 V`).
impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit.symbol)
    }
}

#[cfg(test)]
mod tests {
    use super::{Decimal, Dimension, Unit, UnitTable};
    use crate::name::TypeName;

    fn pack_dimension(text: &str) -> Dimension {
        match TypeName::new(text) {
            Some(name) => Dimension::Pack(name),
            None => panic!("`{text}` is no type name"),
        }
    }

    fn unit(symbol: &str, dimension: Dimension, factor: Decimal) -> Unit {
        Unit {
            symbol: symbol.to_owned(),
            dimension,
            factor,
        }
    }

    /// The product table with the units of two pack dimensions, `demo.speed` (two units) and
    /// `demo.flow`. `with_units` is the stage stub (plan C-1), so no public call gives a table
    /// with pack units yet; this module builds one from the private list.
    fn with_pack_units() -> UnitTable {
        let mut table = UnitTable::product();
        let speed = pack_dimension("demo.speed");
        table.units.extend([
            unit("rpm", speed.clone(), Decimal::constant(1, 0)),
            unit("lpm", pack_dimension("demo.flow"), Decimal::constant(1, 0)),
            unit("krpm", speed, Decimal::constant(1000, 0)),
        ]);
        table
    }

    #[test]
    fn a_pack_dimension_is_named_by_its_qualified_name_in_a_table_with_a_unit_of_it() {
        // `hbs_schema.md` 4.5: the word of a pack dimension is its qualified name, read and
        // given only when the table has a unit of that dimension.
        let table = with_pack_units();
        for word in ["demo.speed", "demo.flow"] {
            let dimension = pack_dimension(word);
            assert_eq!(
                table.dimension_named(word),
                Some(dimension.clone()),
                "{word}"
            );
            assert_eq!(table.dimension_name(&dimension), Some(word), "{word}");
        }
        // A pack dimension the table has no unit of, another spelling of a known one, and
        // the product words, which the pack units do not change.
        for text in ["demo.torque", "speed", "Demo.speed", "demo.speed ", "rpm"] {
            assert_eq!(table.dimension_named(text), None, "{text:?}");
        }
        assert_eq!(table.dimension_name(&pack_dimension("demo.torque")), None);
        assert_eq!(table.dimension_named("voltage"), Some(Dimension::Voltage));
        assert_eq!(table.dimension_name(&Dimension::Voltage), Some("voltage"));
        assert_eq!(table.dimension_name(&Dimension::Data), None);
    }
}
