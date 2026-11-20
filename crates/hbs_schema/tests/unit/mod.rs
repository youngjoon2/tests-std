//! The product unit table, the lookup, quantities: reading and writing them, converting,
//! comparing and adding them, and the rule that two dimensions never meet.
//!
//! The expected table is written here by hand from design 6.3 without the temperature and
//! data rows (contract 14, stage-1 unit table). A factor is the number that turns a value
//! in the unit into the base unit of its dimension by multiplication.

use std::cmp::Ordering;
use std::collections::HashSet;

use hbs_schema::fixtures::{amps, decimal, millis, seconds, type_name, unit, volts};
use hbs_schema::{
    Decimal, DecimalError, Dimension, Nanos, Quantity, QuantityError, QuantityParseError,
    Tolerance, Unit, UnitDecl, UnitProblem, UnitTable,
};
use proptest::prelude::*;

use crate::decimal::canonical_text;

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
                unit.dimension.clone(),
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
        .map(|unit| (unit.symbol.as_str(), unit.dimension.clone()))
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

/// A quantity of a product unit.
fn quantity(mantissa: i128, scale: u8, symbol: &str) -> Quantity {
    Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    }
}

/// A unit made by hand whose factor is zero. The product table has none.
fn zero_factor_volt() -> Unit {
    Unit {
        symbol: "zV".to_owned(),
        dimension: Dimension::Voltage,
        factor: decimal(0, 0),
    }
}

#[test]
fn reading_a_quantity_takes_the_number_and_the_unit_with_or_without_a_space() {
    let table = UnitTable::product();
    let cases = [
        // the table of the contract
        ("12 V", quantity(12, 0, "V")),
        ("12V", quantity(12, 0, "V")),
        ("0.25 A", quantity(25, 2, "A")),
        ("100  ms", quantity(100, 0, "ms")),
        // more
        ("12.0V", quantity(120, 1, "V")),
        ("-5 mA", quantity(-5, 0, "mA")),
        ("+5 V", quantity(5, 0, "V")),
        ("0.5%", quantity(5, 1, "%")),
        ("50 %", quantity(50, 0, "%")),
        ("3 Mohm", quantity(3, 0, "Mohm")),
        ("1 min", quantity(1, 0, "min")),
    ];
    for (text, expected) in cases {
        assert_eq!(Quantity::parse(text, &table), Ok(expected), "{text:?}");
    }
}

#[test]
fn what_is_not_a_quantity_is_refused_and_the_errors_come_in_order() {
    let table = UnitTable::product();
    let unknown = |symbol: &str| QuantityParseError::UnitUnknown {
        symbol: symbol.to_owned(),
    };
    let syntax = |at| QuantityParseError::Number(DecimalError::Syntax { at });
    let cases = [
        // the table of the contract
        ("12", QuantityParseError::UnitMissing),
        ("12 ", QuantityParseError::UnitMissing),
        ("V", syntax(0)),
        (" 12 V", syntax(0)),
        ("1.5.2 V", syntax(3)),
        ("12 Ms", unknown("Ms")),
        ("1e3 V", unknown("e3")),
        ("12 V x", QuantityParseError::Trailing { at: 4 }),
        ("12 V ", QuantityParseError::Trailing { at: 4 }),
        // more
        ("", syntax(0)),
        ("012 V", syntax(1)),
        ("12-V", syntax(2)),
        (
            "0.0000000000000000000000000000001 V",
            QuantityParseError::Number(DecimalError::TooPrecise),
        ),
        (
            "170141183460469231731687303715884105728 V",
            QuantityParseError::Number(DecimalError::Overflow),
        ),
        ("12 v", unknown("v")),
        ("12 \u{00B5}V", unknown("\u{00B5}V")),
        // Only U+0020 separates: a tab is part of the unit.
        ("12\tV", unknown("\tV")),
        ("12 V\t", unknown("V\t")),
        // An unknown unit is reported before the text after it.
        ("12 Ms x", unknown("Ms")),
        ("12  V  ", QuantityParseError::Trailing { at: 5 }),
        ("12 V V", QuantityParseError::Trailing { at: 4 }),
    ];
    for (text, error) in cases {
        assert_eq!(Quantity::parse(text, &table), Err(error), "{text:?}");
    }
}

#[test]
fn the_output_is_the_number_a_space_and_the_symbol() {
    assert_eq!(volts(12, 0).to_string(), "12 V");
    assert_eq!(volts(120, 1).to_string(), "12.0 V");
    assert_eq!(quantity(-5, 3, "mA").to_string(), "-0.005 mA");
    assert_eq!(quantity(0, 2, "%").to_string(), "0.00 %");
    assert_eq!(quantity(3, 0, "kohm").to_string(), "3 kohm");
}

#[test]
fn the_conversion_table_of_the_contract() {
    let base = |value: Quantity| value.to_base().map(|base| (base.mantissa(), base.scale()));
    // 250 mA in A is 0.25 A; 12.0 V in mV is 12000.0 mV; 1500 mV in V is 1.5 V.
    assert_eq!(quantity(250, 0, "mA").convert(&unit("A")), Ok(amps(25, 2)));
    assert_eq!(
        volts(120, 1).convert(&unit("mV")),
        Ok(quantity(120_000, 1, "mV"))
    );
    assert_eq!(
        quantity(1500, 0, "mV").convert(&unit("V")),
        Ok(volts(15, 1))
    );
    // 0 A + 250 mA is 0.25 A; 12 V - 500 mV is 11.5 V.
    assert_eq!(
        amps(0, 0).checked_add(&quantity(250, 0, "mA")),
        Ok(amps(25, 2))
    );
    assert_eq!(
        volts(12, 0).checked_sub(&quantity(500, 0, "mV")),
        Ok(volts(115, 1))
    );
    // In the base unit: 250 mA is 0.25, 5 min is 300, 50 % is 0.5.
    assert_eq!(base(quantity(250, 0, "mA")), Ok((25, 2)));
    assert_eq!(base(quantity(5, 0, "min")), Ok((300, 0)));
    assert_eq!(base(quantity(50, 0, "%")), Ok((5, 1)));
    // 1 V and 1000 mV are equal; 12 V and 2 A do not compare.
    assert_eq!(
        volts(1, 0).compare(&quantity(1000, 0, "mV")),
        Ok(Ordering::Equal)
    );
    assert_eq!(
        volts(12, 0).compare(&amps(2, 0)),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        })
    );
    // As nanoseconds: 100 ms, 1.5 ms, 0.5 ns, 12 V.
    assert_eq!(millis(100, 0).to_nanos(), Ok(Nanos(100_000_000)));
    assert_eq!(millis(15, 1).to_nanos(), Ok(Nanos(1_500_000)));
    assert_eq!(
        quantity(5, 1, "ns").to_nanos(),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    assert_eq!(
        volts(12, 0).to_nanos(),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Duration,
        })
    );
}

#[test]
fn a_conversion_is_exact_at_the_smallest_scale_from_the_scale_of_the_value() {
    let cases = [
        // 90 s is 1.5 min; 1 h is 3600 s; 1 kV is 10^9 uV.
        (quantity(90, 0, "s"), "min", quantity(15, 1, "min")),
        (quantity(1, 0, "h"), "s", quantity(3600, 0, "s")),
        (quantity(1, 0, "kV"), "uV", quantity(1_000_000_000, 0, "uV")),
        // 0.1 V is 100.0 mV, not a number near it.
        (volts(1, 1), "mV", quantity(1000, 1, "mV")),
        // 1 ppm is 0.0001 %.
        (quantity(1, 0, "ppm"), "%", quantity(1, 4, "%")),
        (quantity(-250, 0, "mA"), "A", amps(-25, 2)),
        // The same unit keeps the spelling.
        (volts(1250, 2), "V", volts(1250, 2)),
        // 0.1 ms is 100000 ns.
        (millis(1, 1), "ns", quantity(1_000_000, 1, "ns")),
    ];
    for (from, to, expected) in cases {
        assert_eq!(from.convert(&unit(to)), Ok(expected), "{from:?} to {to}");
    }
}

#[test]
fn a_conversion_without_an_exact_result_is_an_error() {
    // 1 s is 1/60 min.
    assert_eq!(
        seconds(1, 0).convert(&unit("min")),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // 10^-30 ns is 10^-39 s: no scale up to 30 holds it.
    let tiny = quantity(1, 30, "ns");
    assert_eq!(
        tiny.convert(&unit("s")),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    assert_eq!(
        tiny.to_base(),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // The largest mantissa in kV does not fit in V.
    assert_eq!(
        quantity(i128::MAX, 0, "kV").convert(&unit("V")),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
    assert_eq!(
        quantity(i128::MAX, 0, "kV").to_base(),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
}

#[test]
fn a_conversion_meets_no_value_larger_than_its_result() {
    // Into its own unit the factor cancels: the largest mantissa in h stays a value, though
    // the mantissa times 3600 would not fit.
    let most_hours = quantity(i128::MAX, 0, "h");
    assert_eq!(most_hours.convert(&unit("h")), Ok(most_hours.clone()));
    assert_eq!(
        quantity(i128::MAX - 1, 0, "h").checked_add(&quantity(1, 0, "h")),
        Ok(most_hours)
    );
}

#[test]
fn a_unit_whose_factor_is_zero_is_a_division_by_zero_and_not_inexact() {
    let zero = zero_factor_volt();
    let division_by_zero = Err(QuantityError::Number(DecimalError::DivisionByZero));
    assert_eq!(volts(1, 0).convert(&zero), division_by_zero);
    assert_eq!(volts(0, 0).convert(&zero), division_by_zero);
    // Adding and subtracting convert to the unit of the receiver.
    let in_zero = Quantity {
        value: decimal(1, 0),
        unit: zero,
    };
    assert_eq!(
        in_zero.checked_add(&volts(1, 0)),
        Err(QuantityError::Number(DecimalError::DivisionByZero))
    );
    assert_eq!(
        in_zero.checked_sub(&volts(1, 0)),
        Err(QuantityError::Number(DecimalError::DivisionByZero))
    );
}

#[test]
fn comparing_is_by_the_number_in_the_base_unit() {
    let cases = [
        (volts(1, 0), quantity(999, 0, "mV"), Ordering::Greater),
        (amps(25, 2), quantity(250, 0, "mA"), Ordering::Equal),
        (quantity(1, 0, "min"), seconds(59, 0), Ordering::Greater),
        (quantity(-1, 0, "mV"), volts(0, 0), Ordering::Less),
        (
            quantity(1, 0, "h"),
            quantity(3_600_000, 0, "ms"),
            Ordering::Equal,
        ),
        (quantity(1, 0, "ppm"), quantity(1, 4, "%"), Ordering::Equal),
    ];
    for (left, right, order) in cases {
        assert_eq!(
            left.compare(&right),
            Ok(order),
            "{left:?} against {right:?}"
        );
        assert_eq!(
            right.compare(&left),
            Ok(order.reverse()),
            "{right:?} against {left:?}"
        );
    }
}

#[test]
fn a_sum_and_a_difference_are_in_the_unit_of_the_receiver() {
    assert_eq!(
        quantity(250, 0, "mA").checked_add(&amps(1, 0)),
        Ok(quantity(1250, 0, "mA"))
    );
    assert_eq!(
        quantity(1, 0, "min").checked_sub(&seconds(30, 0)),
        Ok(quantity(5, 1, "min"))
    );
    // The other side must convert exactly.
    assert_eq!(
        quantity(1, 0, "min").checked_add(&seconds(1, 0)),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // The number calculation reports its own error.
    assert_eq!(
        volts(i128::MAX, 0).checked_add(&volts(1, 0)),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
}

#[test]
fn a_duration_counts_whole_nanoseconds_from_zero_to_the_largest_u64() {
    assert_eq!(quantity(1, 0, "h").to_nanos(), Ok(Nanos(3_600_000_000_000)));
    assert_eq!(quantity(15, 1, "us").to_nanos(), Ok(Nanos(1500)));
    assert_eq!(seconds(0, 0).to_nanos(), Ok(Nanos(0)));
    assert_eq!(seconds(0, 3).to_nanos(), Ok(Nanos(0)));
    assert_eq!(seconds(1, 9).to_nanos(), Ok(Nanos(1)));
    assert_eq!(
        quantity(i128::from(u64::MAX), 0, "ns").to_nanos(),
        Ok(Nanos(u64::MAX))
    );
    let inexact = Err(QuantityError::Number(DecimalError::Inexact));
    let overflow = Err(QuantityError::Number(DecimalError::Overflow));
    assert_eq!(seconds(1, 10).to_nanos(), inexact);
    assert_eq!(
        quantity(i128::from(u64::MAX) + 1, 0, "ns").to_nanos(),
        overflow
    );
    assert_eq!(quantity(i128::MAX, 0, "h").to_nanos(), overflow);
    // A time below zero is out of the range.
    assert_eq!(quantity(-1, 0, "ns").to_nanos(), overflow);
    // A part of a nanosecond is looked at first, also below zero and beyond the range.
    assert_eq!(quantity(-5, 1, "ns").to_nanos(), inexact);
    assert_eq!(quantity(i128::MAX, 30, "ns").to_nanos(), inexact);
    assert_eq!(quantity(i128::MAX, 10, "s").to_nanos(), inexact);
}

/// Every product unit.
fn any_unit() -> impl Strategy<Value = Unit> {
    prop::sample::select(UnitTable::product().units().to_vec())
}

/// Two product units of one dimension, maybe the same unit.
fn same_dimension_units() -> impl Strategy<Value = (Unit, Unit)> {
    any_unit().prop_flat_map(|first| {
        let same: Vec<Unit> = UnitTable::product()
            .units()
            .iter()
            .filter(|unit| unit.dimension == first.dimension)
            .cloned()
            .collect();
        (Just(first), prop::sample::select(same))
    })
}

/// A number of moderate size: no conversion between product units leaves the range.
fn moderate() -> impl Strategy<Value = Decimal> {
    (any::<i64>(), 0_u8..=12).prop_map(|(mantissa, scale)| decimal(i128::from(mantissa), scale))
}

/// A number small enough that its sum with another, both in the base unit, stays in range.
fn small() -> impl Strategy<Value = Decimal> {
    (any::<i32>(), 0_u8..=6).prop_map(|(mantissa, scale)| decimal(i128::from(mantissa), scale))
}

fn any_decimal() -> impl Strategy<Value = Decimal> {
    (any::<i128>(), 0_u8..=30).prop_map(|(mantissa, scale)| decimal(mantissa, scale))
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_quantity_is_read_back_from_its_output(value in any_decimal(), unit in any_unit()) {
        let quantity = Quantity { value, unit };
        prop_assert_eq!(
            Quantity::parse(&quantity.to_string(), &UnitTable::product()),
            Ok(quantity)
        );
    }

    #[test]
    fn a_canonical_quantity_is_written_back_as_read(number in canonical_text(), unit in any_unit()) {
        let table = UnitTable::product();
        let text = format!("{number} {}", unit.symbol);
        let read = Quantity::parse(&text, &table).unwrap();
        prop_assert_eq!(read.to_string(), text);
        // Without the space it is the same quantity.
        let joined = format!("{number}{}", unit.symbol);
        prop_assert_eq!(Quantity::parse(&joined, &table), Ok(read));
    }

    #[test]
    fn two_dimensions_never_compare_convert_add_or_subtract(
        left in any_decimal(),
        right in any_decimal(),
        units in (any_unit(), any_unit())
            .prop_filter("two dimensions", |(first, second)| first.dimension != second.dimension),
    ) {
        let (left_unit, right_unit) = units;
        let mismatch = QuantityError::DimensionMismatch {
            left: left_unit.dimension.clone(),
            right: right_unit.dimension.clone(),
        };
        let left = Quantity { value: left, unit: left_unit };
        let right = Quantity { value: right, unit: right_unit };
        prop_assert_eq!(left.compare(&right), Err(mismatch.clone()));
        prop_assert_eq!(left.convert(&right.unit), Err(mismatch.clone()));
        prop_assert_eq!(left.checked_add(&right), Err(mismatch.clone()));
        prop_assert_eq!(left.checked_sub(&right), Err(mismatch));
    }

    #[test]
    fn only_a_duration_counts_nanoseconds(value in any_decimal(), unit in any_unit()) {
        let dimension = unit.dimension.clone();
        let result = Quantity { value, unit }.to_nanos();
        if dimension == Dimension::Duration {
            let is_mismatch = matches!(result, Err(QuantityError::DimensionMismatch { .. }));
            prop_assert!(!is_mismatch);
        } else {
            prop_assert_eq!(
                result,
                Err(QuantityError::DimensionMismatch { left: dimension, right: Dimension::Duration })
            );
        }
    }

    #[test]
    fn within_one_dimension_compare_is_the_order_after_converting(
        left in moderate(),
        right in moderate(),
        units in same_dimension_units(),
    ) {
        let (left_unit, right_unit) = units;
        let left = Quantity { value: left, unit: left_unit };
        let right = Quantity { value: right, unit: right_unit };
        let order = left.compare(&right).unwrap();
        prop_assert_eq!(right.compare(&left), Ok(order.reverse()));
        if let Ok(converted) = left.convert(&right.unit) {
            prop_assert_eq!(converted.value.cmp_value(&right.value), order);
            prop_assert_eq!(converted.compare(&left), Ok(Ordering::Equal));
            // The smallest scale from the scale of the value.
            let scale = converted.value.scale();
            prop_assert!(scale >= left.value.scale());
            prop_assert!(scale == left.value.scale() || converted.value.mantissa() % 10 != 0);
        }
        if let Ok(converted) = right.convert(&left.unit) {
            prop_assert_eq!(left.value.cmp_value(&converted.value), order);
        }
    }

    #[test]
    fn a_sum_in_the_base_unit_is_the_sum_of_the_parts(
        left in small(),
        right in small(),
        units in same_dimension_units(),
    ) {
        let (left_unit, right_unit) = units;
        let left = Quantity { value: left, unit: left_unit };
        let right = Quantity { value: right, unit: right_unit };
        let parts = left.to_base().unwrap().checked_add(&right.to_base().unwrap()).unwrap();
        match left.checked_add(&right) {
            Ok(sum) => {
                prop_assert_eq!(&sum.unit, &left.unit);
                prop_assert_eq!(sum.to_base().unwrap().cmp_value(&parts), Ordering::Equal);
            }
            // Only a right side that has no exact number in the left unit stops the sum.
            Err(error) => {
                prop_assert_eq!(error.clone(), QuantityError::Number(DecimalError::Inexact));
                prop_assert_eq!(right.convert(&left.unit), Err(error));
            }
        }
    }
}

/// The product dimension words of design 6.8, by hand, with the dimension each names.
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

#[test]
fn every_product_dimension_word_names_its_dimension_and_back() {
    let table = UnitTable::product();
    for (word, dimension) in DIMENSION_WORDS {
        assert_eq!(
            table.dimension_named(word),
            Some(dimension.clone()),
            "{word}"
        );
        assert_eq!(table.dimension_name(&dimension), Some(word), "{word}");
    }
}

#[test]
fn only_the_listed_words_name_a_dimension() {
    let table = UnitTable::product();
    for text in [
        "",
        "Voltage",
        "VOLTAGE",
        "voltage ",
        " voltage",
        "volt",
        "time",
        "int",
        "bytes",
        "data",
        "data_rate",
        "datarate",
        "demo.speed",
        "speed",
    ] {
        assert_eq!(table.dimension_named(text), None, "{text:?}");
    }
}

#[test]
fn the_data_dimensions_have_no_word() {
    let table = UnitTable::product();
    assert_eq!(table.dimension_name(&Dimension::Data), None);
    assert_eq!(table.dimension_name(&Dimension::DataRate), None);
}

#[test]
fn a_pack_dimension_has_a_word_only_in_a_table_with_a_unit_of_it() {
    // The product table has no pack unit, so it names no pack dimension, whatever its name.
    let table = UnitTable::product();
    let speed = Dimension::Pack(type_name("demo.speed"));
    assert_eq!(table.dimension_name(&speed), None);
    assert_eq!(table.dimension_named("demo.speed"), None);
    assert_eq!(
        table.dimension_name(&Dimension::Pack(type_name("demo.voltage"))),
        None
    );
}

#[test]
fn adding_pack_units_answers_the_stage_stub_and_leaves_the_table_as_it_was() {
    let product = UnitTable::product();
    let rpm = UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "demo.speed".to_owned(),
        factor: decimal(1, 0),
    };
    let demo = type_name("demo");
    let declared = [rpm];
    let (table, problems) = product.with_units(&[(&demo, &declared[..])]);
    assert_eq!(table, product);
    assert_eq!(problems, [UnitProblem::NotInThisStage]);
    assert_eq!(table.lookup("rpm"), None);
}

#[test]
fn the_bounds_of_a_tolerance_answer_the_stage_stub() {
    let absolute = Tolerance {
        center: volts(12, 0),
        tolerance: volts(5, 1),
    };
    let ratio = Tolerance {
        center: volts(12, 0),
        tolerance: quantity(5, 0, "%"),
    };
    assert_eq!(absolute.bounds(), Err(QuantityError::NotInThisStage));
    assert_eq!(ratio.bounds(), Err(QuantityError::NotInThisStage));
}
