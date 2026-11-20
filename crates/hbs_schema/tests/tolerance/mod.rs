//! The bounds of a tolerance (`hbs_schema.md` 4.7): absolute and ratio tolerances, mixed
//! units, exact ends or an error, never rounded, and a tolerance below zero refused.

use std::cmp::Ordering;

use hbs_schema::fixtures::{amps, celsius, decimal, seconds, unit, volts};
use hbs_schema::{Decimal, DecimalError, Dimension, Quantity, QuantityError, Tolerance, Unit};
use proptest::prelude::*;

use crate::unit::{any_unit, moderate, units_that_meet};

fn quantity(mantissa: i128, scale: u8, symbol: &str) -> Quantity {
    Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    }
}

fn bounds(center: Quantity, tolerance: Quantity) -> Result<(Quantity, Quantity), QuantityError> {
    Tolerance { center, tolerance }.bounds()
}

fn percent(mantissa: i128, scale: u8) -> Quantity {
    quantity(mantissa, scale, "%")
}

#[test]
fn the_table_of_the_contract() {
    // 12 V +- 0.5 V, 12 V +- 500 mV, 12 V +- 5 %, 1 V +- 1 ppm, 50 % +- 1 %.
    assert_eq!(
        bounds(volts(12, 0), volts(5, 1)),
        Ok((volts(115, 1), volts(125, 1)))
    );
    assert_eq!(
        bounds(volts(12, 0), quantity(500, 0, "mV")),
        Ok((volts(115, 1), volts(125, 1)))
    );
    assert_eq!(
        bounds(volts(12, 0), percent(5, 0)),
        Ok((volts(1140, 2), volts(1260, 2)))
    );
    assert_eq!(
        bounds(volts(1, 0), quantity(1, 0, "ppm")),
        Ok((volts(999_999, 6), volts(1_000_001, 6)))
    );
    assert_eq!(
        bounds(percent(50, 0), percent(1, 0)),
        Ok((percent(49, 0), percent(51, 0)))
    );
    // 12 V +- 1 A; 20 degC +- 1 K (the tolerance is converted to the unit of the centre).
    assert_eq!(
        bounds(volts(12, 0), amps(1, 0)),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        })
    );
    assert_eq!(
        bounds(celsius(20, 0), quantity(1, 0, "K")),
        Err(QuantityError::TemperatureScales {
            left: "K".to_owned(),
            right: "degC".to_owned(),
        })
    );
}

#[test]
fn a_tolerance_below_zero_is_refused_and_zero_gives_two_equal_ends() {
    let below = Err(QuantityError::ToleranceBelowZero);
    // 12 V +- -0.5 V, 12 V +- -500 mV, 12 V +- -5 %: not taken as 0.5 V or 5 %.
    assert_eq!(bounds(volts(12, 0), volts(-5, 1)), below);
    assert_eq!(bounds(volts(12, 0), quantity(-500, 0, "mV")), below);
    assert_eq!(bounds(volts(12, 0), percent(-5, 0)), below);
    // A ratio below zero of a zero centre is still below zero.
    assert_eq!(bounds(volts(0, 0), percent(-5, 0)), below);
    // A ratio of a centre below zero is an amount below zero: the ends are not swapped.
    assert_eq!(bounds(volts(-12, 0), percent(5, 0)), below);
    assert_eq!(bounds(volts(-12, 0), percent(-5, 0)), below);
    // The errors of finding the amount come first: the dimension, then the conversion.
    assert_eq!(
        bounds(volts(12, 0), amps(-1, 0)),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        })
    );
    assert_eq!(
        bounds(quantity(1, 0, "min"), seconds(-1, 0)),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // An absolute tolerance around a centre below zero is an amount above zero.
    assert_eq!(
        bounds(volts(-12, 0), volts(5, 1)),
        Ok((volts(-125, 1), volts(-115, 1)))
    );
    // Zero, of either kind, in any spelling: two equal ends at the scale the rules give.
    assert_eq!(
        bounds(volts(12, 0), volts(0, 0)),
        Ok((volts(12, 0), volts(12, 0)))
    );
    assert_eq!(
        bounds(volts(12, 0), quantity(0, 2, "mV")),
        Ok((volts(1200, 2), volts(1200, 2)))
    );
    assert_eq!(
        bounds(volts(12, 0), percent(0, 0)),
        Ok((volts(12, 0), volts(12, 0)))
    );
    assert_eq!(
        bounds(volts(-12, 0), percent(0, 1)),
        Ok((volts(-120, 1), volts(-120, 1)))
    );
}

#[test]
fn mixed_units_give_the_ends_in_the_unit_of_the_centre() {
    let cases = [
        // 1.5 s +- 20 ms; 1 kV +- 0.5 V; 100 mA +- 1 %; 1 h +- 36 s; 20 degC +- 0.5 degC.
        (
            seconds(15, 1),
            quantity(20, 0, "ms"),
            seconds(148, 2),
            seconds(152, 2),
        ),
        (
            quantity(1, 0, "kV"),
            volts(5, 1),
            quantity(9995, 4, "kV"),
            quantity(10005, 4, "kV"),
        ),
        (
            quantity(100, 0, "mA"),
            percent(1, 0),
            quantity(9900, 2, "mA"),
            quantity(10100, 2, "mA"),
        ),
        (
            quantity(1, 0, "h"),
            seconds(36, 0),
            quantity(99, 2, "h"),
            quantity(101, 2, "h"),
        ),
        (
            celsius(20, 0),
            celsius(5, 1),
            celsius(195, 1),
            celsius(205, 1),
        ),
        // A ratio centre with a tolerance in another ratio unit is absolute: 50 % +- 10000 ppm.
        (
            percent(50, 0),
            quantity(10_000, 0, "ppm"),
            percent(49, 0),
            percent(51, 0),
        ),
    ];
    for (center, tolerance, low, high) in cases {
        assert_eq!(
            bounds(center.clone(), tolerance.clone()),
            Ok((low, high)),
            "{center} +- {tolerance}"
        );
    }
}

#[test]
fn a_result_that_is_not_exact_is_an_error_and_never_rounded() {
    // 1 min +- 1 s: 1/60 min has no decimal.
    assert_eq!(
        bounds(quantity(1, 0, "min"), seconds(1, 0)),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // 1 V +- 10^-30 uV: in the unit of the centre that is 10^-36 V.
    assert_eq!(
        bounds(volts(1, 0), quantity(1, 30, "uV")),
        Err(QuantityError::Number(DecimalError::Inexact))
    );
    // A ratio of a centre with thirty digits after the point needs thirty-six.
    assert_eq!(
        bounds(volts(1, 30), quantity(1, 0, "ppm")),
        Err(QuantityError::Number(DecimalError::TooPrecise))
    );
    // The ends leave the range of the mantissa.
    assert_eq!(
        bounds(volts(i128::MAX, 0), volts(1, 0)),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
    assert_eq!(
        bounds(volts(i128::MIN, 0), volts(1, 0)),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
    // A centre unit whose factor is zero, made by hand.
    let zero = Unit {
        symbol: "zV".to_owned(),
        dimension: Dimension::Voltage,
        factor: decimal(0, 0),
    };
    assert_eq!(
        bounds(
            Quantity {
                value: decimal(1, 0),
                unit: zero,
            },
            volts(1, 0)
        ),
        Err(QuantityError::Number(DecimalError::DivisionByZero))
    );
}

/// A tolerance in a unit that meets the centre's, or in a ratio unit.
fn center_and_tolerance_units() -> impl Strategy<Value = (Unit, Unit)> {
    let ratios: Vec<Unit> = ["%", "ppm"].iter().map(|symbol| unit(symbol)).collect();
    prop_oneof![
        units_that_meet(),
        (any_unit(), prop::sample::select(ratios)),
    ]
}

fn above_zero_or_zero() -> impl Strategy<Value = Decimal> {
    (0_i64..=i64::MAX, 0_u8..=12).prop_map(|(mantissa, scale)| decimal(i128::from(mantissa), scale))
}

/// `left - right` of two values, as a number.
fn difference(left: &Decimal, right: &Decimal) -> Decimal {
    match left.checked_sub(right) {
        Ok(difference) => difference,
        Err(error) => panic!("{left} - {right}: {error:?}"),
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Whatever the signs and units: the ends of a result are in the unit of the centre, the
    /// first is not above the centre and the centre not above the second, the centre is in
    /// the middle, and a tolerance below zero never has a result.
    #[test]
    fn the_ends_are_ordered_around_the_centre_in_its_unit(
        center in moderate(),
        tolerance in moderate(),
        units in center_and_tolerance_units(),
    ) {
        let (center_unit, tolerance_unit) = units;
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: tolerance, unit: tolerance_unit };
        match bounds(center.clone(), tolerance.clone()) {
            Ok((low, high)) => {
                prop_assert_eq!(&low.unit, &center.unit);
                prop_assert_eq!(&high.unit, &center.unit);
                prop_assert_ne!(low.compare(&center), Ok(Ordering::Greater));
                prop_assert_ne!(center.compare(&high), Ok(Ordering::Greater));
                let below = difference(&center.value, &low.value);
                let above = difference(&high.value, &center.value);
                prop_assert_eq!(below.cmp_value(&above), Ordering::Equal);
                prop_assert!(tolerance.value.mantissa() >= 0);
            }
            Err(QuantityError::ToleranceBelowZero) => {
                prop_assert!(tolerance.value.mantissa() < 0 || center.value.mantissa() < 0);
            }
            Err(_) => {}
        }
        if tolerance.value.mantissa() < 0 {
            prop_assert!(bounds(center, tolerance).is_err());
        }
    }

    /// An absolute tolerance is the distance from the centre to each end, and its negation is
    /// refused rather than taken as its size.
    #[test]
    fn an_absolute_tolerance_is_the_distance_to_each_end(
        center in moderate(),
        tolerance in above_zero_or_zero(),
        units in units_that_meet(),
    ) {
        let (center_unit, tolerance_unit) = units;
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: tolerance, unit: tolerance_unit };
        if let Ok((low, high)) = bounds(center.clone(), tolerance.clone()) {
            let distance = |from: &Quantity, to: &Quantity| match to.checked_sub(from) {
                Ok(distance) => distance.compare(&tolerance),
                Err(error) => panic!("{to} - {from}: {error:?}"),
            };
            prop_assert_eq!(distance(&center, &high), Ok(Ordering::Equal));
            prop_assert_eq!(distance(&low, &center), Ok(Ordering::Equal));
            if tolerance.value.mantissa() == 0 {
                prop_assert_eq!(&low, &high);
            } else {
                let negated = Quantity {
                    value: decimal(-tolerance.value.mantissa(), tolerance.value.scale()),
                    unit: tolerance.unit.clone(),
                };
                prop_assert_eq!(bounds(center, negated), Err(QuantityError::ToleranceBelowZero));
            }
        }
    }

    /// A ratio of a centre at or above zero is the centre times the ratio, exactly, on each
    /// side.
    #[test]
    fn a_ratio_is_the_centre_times_the_ratio_on_each_side(
        center in above_zero_or_zero(),
        ratio in above_zero_or_zero(),
        center_unit in any_unit().prop_filter("not a ratio", |unit| unit.dimension != Dimension::Ratio),
        ratio_symbol in prop::sample::select(vec!["%", "ppm"]),
    ) {
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: ratio, unit: unit(ratio_symbol) };
        let Ok(base) = tolerance.to_base() else {
            return Err(TestCaseError::fail("a ratio of moderate size has a base"));
        };
        let amount = center.value.checked_mul(&base);
        match bounds(center.clone(), tolerance) {
            Ok((low, high)) => {
                let Ok(amount) = amount else {
                    return Err(TestCaseError::fail("a result without the amount"));
                };
                prop_assert_eq!(difference(&high.value, &center.value).cmp_value(&amount), Ordering::Equal);
                prop_assert_eq!(difference(&center.value, &low.value).cmp_value(&amount), Ordering::Equal);
            }
            Err(error) => {
                // Only the product of the centre and the ratio may stop it.
                prop_assert_eq!(Err(error), amount.map_err(QuantityError::Number).map(|_| ()));
            }
        }
    }
}
