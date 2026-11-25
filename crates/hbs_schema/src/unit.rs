//! Dimensions, units, the product unit table, pack unit declarations and quantities.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::decimal::{Decimal, DecimalError, Exact};
use crate::name::{TypeName, is_identifier};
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
    /// Judgment D-24: the common SI dimensions a pack had to declare as its own. Pressure,
    /// base `Pa`.
    Pressure,
    /// Force, base `N`.
    Force,
    /// Length, base `m`.
    Length,
    /// Mass, base `g` (the unit the judgment names).
    Mass,
    /// Energy, base `J`.
    Energy,
    /// Capacitance, base `F`.
    Capacitance,
    /// Inductance, base `H`.
    Inductance,
    /// A dimension a pack declares, by its qualified name (`acme.speed`).
    Pack(TypeName),
}

/// The words of the product dimensions that have one (design 6.8, then the seven of judgment
/// D-24). `Data` and `DataRate` have no word: the design names none.
const DIMENSION_WORDS: [(&str, Dimension); 15] = [
    ("voltage", Dimension::Voltage),
    ("current", Dimension::Current),
    ("power", Dimension::Power),
    ("resistance", Dimension::Resistance),
    ("frequency", Dimension::Frequency),
    ("duration", Dimension::Duration),
    ("temperature", Dimension::Temperature),
    ("ratio", Dimension::Ratio),
    ("pressure", Dimension::Pressure),
    ("force", Dimension::Force),
    ("length", Dimension::Length),
    ("mass", Dimension::Mass),
    ("energy", Dimension::Energy),
    ("capacitance", Dimension::Capacitance),
    ("inductance", Dimension::Inductance),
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

/// The product table, in the order `UnitTable::units` gives it: the twenty-six units of
/// stage 1, then the temperature and data units of contract 14 widened, then the base units of
/// the seven dimensions of judgment D-24 (a pack declares their other units). Base units have the
/// factor 1; the base of a ratio is the pure number. A temperature has no base unit: `degC`
/// and `K` have the factor 1 each, and their zero points differ, which no factor says (the
/// temperature rule of [`Quantity::compare`]). `kB` and `MB` are 1000 times, not 1024 times.
const PRODUCT_UNITS: [(&str, Dimension, Decimal); 42] = [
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
    ("degC", Dimension::Temperature, Decimal::constant(1, 0)),
    ("K", Dimension::Temperature, Decimal::constant(1, 0)),
    ("bit", Dimension::Data, Decimal::constant(1, 0)),
    ("byte", Dimension::Data, Decimal::constant(8, 0)),
    ("kB", Dimension::Data, Decimal::constant(8000, 0)),
    ("MB", Dimension::Data, Decimal::constant(8_000_000, 0)),
    ("bps", Dimension::DataRate, Decimal::constant(1, 0)),
    ("kbps", Dimension::DataRate, Decimal::constant(1000, 0)),
    ("Mbps", Dimension::DataRate, Decimal::constant(1_000_000, 0)),
    ("Pa", Dimension::Pressure, Decimal::constant(1, 0)),
    ("N", Dimension::Force, Decimal::constant(1, 0)),
    ("m", Dimension::Length, Decimal::constant(1, 0)),
    ("g", Dimension::Mass, Decimal::constant(1, 0)),
    ("J", Dimension::Energy, Decimal::constant(1, 0)),
    ("F", Dimension::Capacitance, Decimal::constant(1, 0)),
    ("H", Dimension::Inductance, Decimal::constant(1, 0)),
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
    /// The table already has the symbol with another meaning, or two or more declarations of
    /// different meanings carry it (judgment D-24: declarations of the same dimension and the
    /// same factor are one unit). `packs` are the declaring packs in the order given, each
    /// once.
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
    /// added is a problem of the list. A symbol declared with two meanings, or a pack
    /// dimension declared twice, is left out for every pack that declares it, never added for
    /// one of them. Declarations of one symbol with the same dimension and a factor of the same
    /// value are one unit (judgment D-24), also when the table has that unit already.
    ///
    /// The declarations are looked at in stages, and a declaration one stage leaves out takes
    /// no part in the next:
    ///
    /// 1. each by itself: the symbol is a name, the factor is above zero, the dimension is a
    ///    product dimension word or `<pack id>.<name>` of the declaring pack. The first
    ///    problem a declaration has is its one problem;
    /// 2. a symbol this table has with another dimension or factor, or that declarations of
    ///    different dimensions or factors carry: left out, and its problem names the packs (a
    ///    place that writes it is told it is ambiguous, judgment D-24). A symbol whose
    ///    declarations all mean the unit the table has takes no part in the next stages (the
    ///    table has it); of declarations that all agree, the first of the smallest scale goes
    ///    on;
    /// 3. a pack dimension this table has a unit of, or that two or more entries name;
    /// 4. a new pack dimension without a unit whose factor is one.
    ///
    /// The rest is appended in the order given. The problems come by stage, and within a
    /// stage in the order of their first declaration.
    pub fn with_units(
        &self,
        declared: &[(&TypeName, &[UnitDecl])],
    ) -> (UnitTable, Vec<UnitProblem>) {
        let mut problems = Vec::new();

        let mut left = Vec::new();
        for (entry, &(pack, declarations)) in declared.iter().enumerate() {
            for declaration in declarations {
                match declared_dimension(pack, declaration) {
                    Ok(dimension) => left.push(Candidate {
                        entry,
                        pack,
                        declaration,
                        dimension,
                    }),
                    Err(problem) => problems.push(problem),
                }
            }
        }

        let mut taken = BTreeSet::new();
        let mut held = BTreeSet::new();
        for (symbol, carriers) in grouped(&left, |candidate| {
            Some(candidate.declaration.symbol.clone())
        }) {
            let one_meaning = carriers.windows(2).all(|pair| pair[0].same_unit(pair[1]));
            let means = |unit: &Unit| {
                carriers.iter().all(|candidate| {
                    candidate.dimension == unit.dimension
                        && candidate.declaration.factor.cmp_value(&unit.factor) == Ordering::Equal
                })
            };
            match self.lookup(&symbol) {
                Some(unit) if means(unit) => {
                    held.insert(symbol);
                }
                None if one_meaning => {}
                _ => {
                    problems.push(UnitProblem::SymbolTaken {
                        packs: packs_of(&carriers),
                        symbol: symbol.clone(),
                    });
                    taken.insert(symbol);
                }
            }
        }
        left.retain(|candidate| {
            !taken.contains(&candidate.declaration.symbol)
                && !held.contains(&candidate.declaration.symbol)
        });
        // Of the declarations of one meaning, the first of the smallest scale stands for the
        // symbol: the same unit whatever the order of the packs.
        let mut scales: BTreeMap<String, u8> = BTreeMap::new();
        for candidate in &left {
            let scale = candidate.declaration.factor.scale();
            scales
                .entry(candidate.declaration.symbol.clone())
                .and_modify(|least| *least = (*least).min(scale))
                .or_insert(scale);
        }
        let mut first: BTreeSet<String> = BTreeSet::new();
        left.retain(|candidate| {
            let symbol = &candidate.declaration.symbol;
            scales.get(symbol) == Some(&candidate.declaration.factor.scale())
                && first.insert(symbol.clone())
        });

        let mut taken = BTreeSet::new();
        for (dimension, carriers) in grouped(&left, Candidate::pack_dimension) {
            let in_table = self
                .units
                .iter()
                .any(|unit| matches!(&unit.dimension, Dimension::Pack(name) if *name == dimension));
            let entries: BTreeSet<usize> =
                carriers.iter().map(|candidate| candidate.entry).collect();
            if in_table || entries.len() > 1 {
                problems.push(UnitProblem::DimensionTaken {
                    packs: packs_of(&carriers),
                    dimension: dimension.clone(),
                });
                taken.insert(dimension);
            }
        }
        left.retain(|candidate| !candidate.names_one_of(&taken));

        let one = Decimal::constant(1, 0);
        let mut baseless = BTreeSet::new();
        for (dimension, carriers) in grouped(&left, Candidate::pack_dimension) {
            let has_base = carriers
                .iter()
                .any(|candidate| candidate.declaration.factor.cmp_value(&one) == Ordering::Equal);
            // After the stage before, one entry, and so one pack, names the dimension.
            let Some(first) = carriers.first() else {
                continue;
            };
            if !has_base {
                problems.push(UnitProblem::BaseMissing {
                    pack: first.pack.clone(),
                    dimension: dimension.clone(),
                });
                baseless.insert(dimension);
            }
        }
        left.retain(|candidate| !candidate.names_one_of(&baseless));

        let mut units = self.units.clone();
        units.extend(left.into_iter().map(|candidate| Unit {
            symbol: candidate.declaration.symbol.clone(),
            dimension: candidate.dimension,
            factor: candidate.declaration.factor,
        }));
        (UnitTable { units }, problems)
    }

    /// The dimension a type word names: a product dimension word (`voltage`, `current`,
    /// `power`, `resistance`, `frequency`, `duration`, `temperature`, `ratio`, and judgment
    /// D-24's `pressure`, `force`, `length`, `mass`, `energy`, `capacitance`, `inductance`), or the
    /// qualified name of a pack dimension this table has a unit of. `None` for every other
    /// text. Letter case counts.
    pub fn dimension_named(&self, word: &str) -> Option<Dimension> {
        if let Some(dimension) = product_dimension(word) {
            return Some(dimension);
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

/// The product dimension a word names (design 6.8), if it is one of the words.
fn product_dimension(word: &str) -> Option<Dimension> {
    DIMENSION_WORDS
        .iter()
        .find(|(known, _)| *known == word)
        .map(|(_, dimension)| dimension.clone())
}

/// The dimension one declaration names, or the first problem the declaration has by itself:
/// the symbol, then the factor, then the dimension.
fn declared_dimension(pack: &TypeName, declaration: &UnitDecl) -> Result<Dimension, UnitProblem> {
    let symbol = &declaration.symbol;
    if !is_identifier(symbol) {
        return Err(UnitProblem::SymbolInvalid {
            pack: pack.clone(),
            symbol: symbol.clone(),
        });
    }
    if declaration.factor.mantissa() <= 0 {
        return Err(UnitProblem::FactorNotPositive {
            pack: pack.clone(),
            symbol: symbol.clone(),
        });
    }
    let text = declaration.dimension.as_str();
    if let Some(dimension) = product_dimension(text) {
        return Ok(dimension);
    }
    // A pack names only dimensions of its own name space: `<pack id>.<name>`.
    let own = text
        .strip_prefix(pack.as_str())
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(is_identifier);
    match TypeName::new(text) {
        Some(name) if own => Ok(Dimension::Pack(name)),
        _ => Err(UnitProblem::DimensionUnknown {
            pack: pack.clone(),
            symbol: symbol.clone(),
            dimension: declaration.dimension.clone(),
        }),
    }
}

/// A declaration no stage of [`UnitTable::with_units`] has left out yet: the entry of the
/// input it came in, the pack that declares it, and the dimension it names.
struct Candidate<'a> {
    entry: usize,
    pack: &'a TypeName,
    declaration: &'a UnitDecl,
    dimension: Dimension,
}

impl Candidate<'_> {
    /// The qualified name of the pack dimension the declaration names, if it names one.
    fn pack_dimension(&self) -> Option<TypeName> {
        match &self.dimension {
            Dimension::Pack(name) => Some(name.clone()),
            _ => None,
        }
    }

    /// The same unit as `other`: the same dimension and a factor of the same value.
    fn same_unit(&self, other: &Candidate<'_>) -> bool {
        self.dimension == other.dimension
            && self.declaration.factor.cmp_value(&other.declaration.factor) == Ordering::Equal
    }

    fn names_one_of(&self, dimensions: &BTreeSet<TypeName>) -> bool {
        matches!(&self.dimension, Dimension::Pack(name) if dimensions.contains(name))
    }
}

/// The distinct keys of the candidates that have one, in the order of their first candidate,
/// each with its candidates in order.
fn grouped<'c, 'a, K: Ord + Clone>(
    candidates: &'c [Candidate<'a>],
    key: impl Fn(&Candidate<'a>) -> Option<K>,
) -> Vec<(K, Vec<&'c Candidate<'a>>)> {
    let mut place: BTreeMap<K, usize> = BTreeMap::new();
    let mut groups: Vec<(K, Vec<&'c Candidate<'a>>)> = Vec::new();
    for candidate in candidates {
        let Some(key) = key(candidate) else {
            continue;
        };
        match place.get(&key).and_then(|&at| groups.get_mut(at)) {
            Some((_, members)) => members.push(candidate),
            None => {
                place.insert(key.clone(), groups.len());
                groups.push((key, vec![candidate]));
            }
        }
    }
    groups
}

/// The packs of these candidates, in their order, each once.
fn packs_of(candidates: &[&Candidate<'_>]) -> Vec<TypeName> {
    let mut packs: Vec<TypeName> = Vec::new();
    for candidate in candidates {
        if !packs.contains(candidate.pack) {
            packs.push(candidate.pack.clone());
        }
    }
    packs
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
    /// A tolerance below zero, as written or as an amount of the centre's unit
    /// ([`Tolerance::bounds`](crate::Tolerance::bounds)). It is not taken as its absolute
    /// value, and the ends are not swapped.
    ToleranceBelowZero,
    /// A ratio tolerance (`%`, `ppm`) around a temperature
    /// ([`Tolerance::bounds`](crate::Tolerance::bounds)): the zero of a temperature scale is a
    /// convention, so a part of a temperature depends on the scale (5 % of 20 degC is not
    /// 5 % of 293.15 K). An absolute tolerance around a temperature has bounds.
    RatioOfTemperature,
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
    ///
    /// The temperature rule, here and in [`Quantity::convert`], [`Quantity::checked_add`] and
    /// [`Quantity::checked_sub`]: two temperatures whose unit symbols differ are
    /// [`QuantityError::TemperatureScales`], looked at after the dimensions. Two temperatures
    /// of one symbol are calculated like any other dimension.
    pub fn compare(&self, other: &Quantity) -> Result<Ordering, QuantityError> {
        self.meets(&other.unit)?;
        Ok(self.to_base()?.cmp_value(&other.to_base()?))
    }

    /// The same quantity in another unit of the same dimension, exact or an error: the value
    /// times the factor of its unit divided by the factor of `to`, at the smallest scale not
    /// below the scale of the value that holds it. A factor of zero in `to` is a division by
    /// zero.
    pub fn convert(&self, to: &Unit) -> Result<Quantity, QuantityError> {
        self.meets(to)?;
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

    /// The number of `other` in the unit of `self`, after the checks that name `self` on the
    /// left.
    fn in_my_unit(&self, other: &Quantity) -> Result<Decimal, QuantityError> {
        self.meets(&other.unit)?;
        Ok(other.convert(&self.unit)?.value)
    }

    /// The checks before this quantity meets one in the unit `right`: one dimension, then,
    /// for a temperature, one symbol.
    fn meets(&self, right: &Unit) -> Result<(), QuantityError> {
        self.same_dimension(&right.dimension)?;
        if self.unit.dimension == Dimension::Temperature && self.unit.symbol != right.symbol {
            return Err(QuantityError::TemperatureScales {
                left: self.unit.symbol.clone(),
                right: right.symbol.clone(),
            });
        }
        Ok(())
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

impl QuantityParseError {
    /// Why the text is not a quantity, in `language` for a person to read. The symbol is shown
    /// as written. There is no `Display`: the error reaches a screen only through the language
    /// its reader passes (S7-LANG4).
    pub fn message_in(&self, language: crate::language::Language) -> String {
        match self {
            Self::UnitMissing => language
                .label("Quantity has no unit", "단위가 없는 양")
                .into(),
            Self::UnitUnknown { symbol } => crate::human_format!(
                language,
                "Unknown unit {symbol}",
                "알 수 없는 단위 {symbol}"
            ),
            Self::Trailing { at } => crate::human_format!(
                language,
                "Trailing text after unit · byte {at}",
                "단위 뒤에 남은 글자 · 바이트 {at}"
            ),
            Self::Number(DecimalError::Syntax { at }) => crate::human_format!(
                language,
                "Invalid number · byte {at}",
                "수 형식 확인 필요 · 바이트 {at}"
            ),
            Self::Number(DecimalError::TooPrecise) => language
                .label("Too many decimal places", "소수 자릿수가 한도를 넘음")
                .into(),
            Self::Number(DecimalError::Overflow) => language
                .label("Number out of range", "수 범위를 넘음")
                .into(),
            Self::Number(DecimalError::Inexact) => language
                .label(
                    "Number cannot be represented exactly",
                    "정확한 수로 나타낼 수 없음",
                )
                .into(),
            Self::Number(DecimalError::DivisionByZero) => language
                .label("Cannot divide by zero", "0으로 나눌 수 없음")
                .into(),
        }
    }
}
