//! The product unit table, the lookup, quantities as plain data and the stage stubs.
//!
//! The expected table is written here by hand from design 6.3 without the temperature and
//! data rows (contract 14, stage-1 unit table). A factor is the number that turns a value
//! in the unit into the base unit of its dimension by multiplication.

use std::collections::HashSet;

use hbs_schema::fixtures::{amps, decimal, unit, volts};
use hbs_schema::{Dimension, Quantity, QuantityError, QuantityParseError, Unit, UnitTable};

/// Symbol, dimension, mantissa and scale of the factor, in table order.
const EXPECTED: [(&str, Dimension, i128, u8); 26] = [
    // voltage, base V
    ("uV", Dimension::Voltage, 1, 6),
    ("mV", Dimension::Voltage, 1, 3),
    ("V", Dimension::Voltage, 1, 0),
    ("kV", Dimension::Voltage, 1000, 0),
    // current, base A
    ("uA", Dimension::Current, 1, 6),
    ("mA", Dimension::Current, 1, 3),
    ("A", Dimension::Current, 1, 0),
    // power, base W
    ("mW", Dimension::Power, 1, 3),
    ("W", Dimension::Power, 1, 0),
    ("kW", Dimension::Power, 1000, 0),
    // resistance, base ohm
    ("mohm", Dimension::Resistance, 1, 3),
    ("ohm", Dimension::Resistance, 1, 0),
    ("kohm", Dimension::Resistance, 1000, 0),
    ("Mohm", Dimension::Resistance, 1_000_000, 0),
    // frequency, base Hz
    ("Hz", Dimension::Frequency, 1, 0),
    ("kHz", Dimension::Frequency, 1000, 0),
    ("MHz", Dimension::Frequency, 1_000_000, 0),
    ("GHz", Dimension::Frequency, 1_000_000_000, 0),
    // time, base s
    ("ns", Dimension::Duration, 1, 9),
    ("us", Dimension::Duration, 1, 6),
    ("ms", Dimension::Duration, 1, 3),
    ("s", Dimension::Duration, 1, 0),
    ("min", Dimension::Duration, 60, 0),
    ("h", Dimension::Duration, 3600, 0),
    // ratio, base the pure number
    ("%", Dimension::Ratio, 1, 2),
    ("ppm", Dimension::Ratio, 1, 6),
];

#[test]
fn the_product_table_is_the_stage_1_table_in_its_order() {
    let table = UnitTable::product();
    let actual: Vec<(&str, Dimension, i128, u8)> = table
        .units()
        .iter()
        .map(|unit| {
            (
                unit.symbol.as_str(),
                unit.dimension,
                unit.factor.mantissa(),
                unit.factor.scale(),
            )
        })
        .collect();
    assert_eq!(actual, EXPECTED);
}

#[test]
fn lookup_finds_every_unit_by_its_symbol() {
    let table = UnitTable::product();
    for (symbol, dimension, mantissa, scale) in EXPECTED {
        let expected = Unit {
            symbol: symbol.to_owned(),
            dimension,
            factor: decimal(mantissa, scale),
        };
        assert_eq!(table.lookup(symbol), Some(&expected), "{symbol}");
    }
}

#[test]
fn lookup_knows_only_the_listed_spellings() {
    let table = UnitTable::product();
    // No prefix is applied by rule: mega-volt and mega-second are not units (design 6.3).
    assert_eq!(table.lookup("MV"), None);
    assert_eq!(table.lookup("Ms"), None);
    // Letter case counts: `mv` is not `mV`, `S` is not `s`, `KV` is not `kV`.
    assert_eq!(table.lookup("mv"), None);
    assert_eq!(table.lookup("S"), None);
    assert_eq!(table.lookup("KV"), None);
    // Symbols are ASCII and exact.
    assert_eq!(table.lookup("µV"), None);
    assert_eq!(table.lookup("Ω"), None);
    assert_eq!(table.lookup(" V"), None);
    assert_eq!(table.lookup("V "), None);
    assert_eq!(table.lookup(""), None);
    // Temperature and data units are not in the stage-1 table.
    for later in [
        "degC", "K", "bit", "byte", "kB", "MB", "bps", "kbps", "Mbps",
    ] {
        assert_eq!(table.lookup(later), None, "{later}");
    }
}

#[test]
fn symbols_are_ascii_and_no_symbol_is_listed_twice() {
    let table = UnitTable::product();
    let symbols: HashSet<&str> = table
        .units()
        .iter()
        .map(|unit| unit.symbol.as_str())
        .collect();
    assert_eq!(symbols.len(), table.units().len());
    assert!(table.units().iter().all(|unit| unit.symbol.is_ascii()));
}

#[test]
fn every_dimension_has_one_unit_with_the_factor_one_except_the_ratio() {
    let table = UnitTable::product();
    let bases: Vec<(&str, Dimension)> = table
        .units()
        .iter()
        .filter(|unit| unit.factor == decimal(1, 0))
        .map(|unit| (unit.symbol.as_str(), unit.dimension))
        .collect();
    assert_eq!(
        bases,
        [
            ("V", Dimension::Voltage),
            ("A", Dimension::Current),
            ("W", Dimension::Power),
            ("ohm", Dimension::Resistance),
            ("Hz", Dimension::Frequency),
            ("s", Dimension::Duration),
        ]
    );
}

#[test]
fn the_product_table_is_the_same_value_every_time() {
    assert_eq!(UnitTable::product(), UnitTable::product());
}

#[test]
fn a_quantity_is_equal_by_spelling_of_number_and_unit() {
    assert_eq!(volts(12, 0), volts(12, 0));
    // 12 V and 12.0 V: one number, two spellings.
    assert_ne!(volts(12, 0), volts(120, 1));
    // 1 V and 1000 mV: one quantity, two spellings.
    let thousand_millivolts = Quantity {
        value: decimal(1000, 0),
        unit: unit("mV"),
    };
    assert_ne!(volts(1, 0), thousand_millivolts);
    // 1 V and 1 A.
    assert_ne!(volts(1, 0), amps(1, 0));
}

#[test]
fn reading_a_quantity_is_not_in_the_skeleton() {
    let table = UnitTable::product();
    assert_eq!(
        Quantity::parse("12 V", &table),
        Err(QuantityParseError::NotInThisStage)
    );
}

#[test]
fn quantity_arithmetic_is_not_in_the_skeleton() {
    let left = volts(12, 0);
    let right = volts(5, 0);
    assert_eq!(left.to_base(), Err(QuantityError::NotInThisStage));
    assert_eq!(left.compare(&right), Err(QuantityError::NotInThisStage));
    assert_eq!(
        left.convert(&unit("mV")),
        Err(QuantityError::NotInThisStage)
    );
    assert_eq!(left.checked_add(&right), Err(QuantityError::NotInThisStage));
    assert_eq!(left.checked_sub(&right), Err(QuantityError::NotInThisStage));
    assert_eq!(left.to_nanos(), Err(QuantityError::NotInThisStage));
}
