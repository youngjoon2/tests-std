//! The bounds of a tolerance (`hbs_schema.md` 4.7): absolute and ratio tolerances, mixed
//! units, exact ends or an error, never rounded, a ratio of the size of a centre below zero,
//! a tolerance below zero refused, and a ratio of a temperature refused.

use std::cmp::Ordering;

use hbs_schema::fixtures::{amps, celsius, decimal, seconds, unit, volts};
use hbs_schema::{
    Decimal, DecimalError, Dimension, Quantity, QuantityError, Tolerance, Unit, UnitTable,
};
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

/// A unit made by hand, which the product table does not have.
fn by_hand(symbol: &str, dimension: Dimension, mantissa: i128, scale: u8) -> Unit {
    Unit {
        symbol: symbol.to_owned(),
        dimension,
        factor: decimal(mantissa, scale),
    }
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
    // -12 V +- 5 %: a part of the size of the centre.
    assert_eq!(
        bounds(volts(-12, 0), percent(5, 0)),
        Ok((volts(-1260, 2), volts(-1140, 2)))
    );
    assert_eq!(
        bounds(volts(1, 0), quantity(1, 0, "ppm")),
        Ok((volts(999_999, 6), volts(1_000_001, 6)))
    );
    assert_eq!(
        bounds(percent(50, 0), percent(1, 0)),
        Ok((percent(49, 0), percent(51, 0)))
    );
    // 12 V +- 1 A.
    assert_eq!(
        bounds(volts(12, 0), amps(1, 0)),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        })
    );
    // 20 degC +- 0.5 degC; 20 degC +- 1 K (the tolerance is converted to the unit of the
    // centre); 20 degC +- 5 %.
    assert_eq!(
        bounds(celsius(20, 0), celsius(5, 1)),
        Ok((celsius(195, 1), celsius(205, 1)))
    );
    assert_eq!(
        bounds(celsius(20, 0), quantity(1, 0, "K")),
        Err(QuantityError::TemperatureScales {
            left: "K".to_owned(),
            right: "degC".to_owned(),
        })
    );
    assert_eq!(
        bounds(celsius(20, 0), percent(5, 0)),
        Err(QuantityError::RatioOfTemperature)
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
    // A ratio below zero of a centre below zero is below zero too: the signs do not cancel.
    assert_eq!(bounds(volts(-12, 0), percent(-5, 0)), below);
    assert_eq!(bounds(quantity(-1, 0, "kV"), quantity(-1, 0, "ppm")), below);
    // An amount below zero in the unit of the centre, from a unit made by hand with a factor
    // below zero: refused, so the ends are not swapped.
    let turned_volt = by_hand("nV", Dimension::Voltage, -1, 0);
    let turned_part = by_hand("np", Dimension::Ratio, -1, 2);
    let turned = |mantissa, unit: &Unit| Quantity {
        value: decimal(mantissa, 0),
        unit: unit.clone(),
    };
    assert_eq!(bounds(volts(12, 0), turned(1, &turned_volt)), below);
    assert_eq!(bounds(volts(12, 0), turned(5, &turned_part)), below);
    assert_eq!(bounds(volts(-12, 0), turned(5, &turned_part)), below);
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
    // An absolute tolerance around a centre below zero is an amount above zero, and so is a
    // ratio of it.
    assert_eq!(
        bounds(volts(-12, 0), volts(5, 1)),
        Ok((volts(-125, 1), volts(-115, 1)))
    );
    assert_eq!(
        bounds(quantity(-250, 0, "mA"), percent(2, 0)),
        Ok((quantity(-25500, 2, "mA"), quantity(-24500, 2, "mA")))
    );
    assert_eq!(
        bounds(quantity(-1, 0, "kV"), quantity(1, 0, "ppm")),
        Ok((quantity(-1_000_001, 6, "kV"), quantity(-999_999, 6, "kV")))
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
fn a_ratio_of_a_temperature_is_refused_and_an_absolute_tolerance_is_not() {
    let refused = Err(QuantityError::RatioOfTemperature);
    let kelvin = |mantissa, scale| quantity(mantissa, scale, "K");
    // 20 degC +- 5 %, 293 K +- 5 %, in either ratio unit, around any centre.
    assert_eq!(bounds(celsius(20, 0), percent(5, 0)), refused);
    assert_eq!(bounds(kelvin(293, 0), percent(5, 0)), refused);
    assert_eq!(bounds(celsius(20, 0), quantity(1, 0, "ppm")), refused);
    assert_eq!(bounds(celsius(-40, 0), percent(5, 0)), refused);
    assert_eq!(bounds(celsius(0, 0), percent(5, 0)), refused);
    // Zero is refused too: the rule is on the kind of the tolerance, not on its size.
    assert_eq!(bounds(celsius(20, 0), percent(0, 0)), refused);
    // It is an error of finding the amount, so it comes before the sign.
    assert_eq!(bounds(celsius(20, 0), percent(-5, 0)), refused);
    // A unit a pack adds to the temperature dimension is a temperature.
    let millikelvin = |mantissa| Quantity {
        value: decimal(mantissa, 0),
        unit: by_hand("mK", Dimension::Temperature, 1, 3),
    };
    assert_eq!(bounds(millikelvin(300), percent(5, 0)), refused);
    // An absolute tolerance in the unit of the centre has bounds, around any centre.
    assert_eq!(
        bounds(celsius(20, 0), celsius(5, 1)),
        Ok((celsius(195, 1), celsius(205, 1)))
    );
    assert_eq!(
        bounds(kelvin(300, 0), kelvin(2, 0)),
        Ok((kelvin(298, 0), kelvin(302, 0)))
    );
    assert_eq!(
        bounds(celsius(-40, 0), celsius(1, 0)),
        Ok((celsius(-41, 0), celsius(-39, 0)))
    );
    assert_eq!(
        bounds(millikelvin(300), millikelvin(15)),
        Ok((millikelvin(285), millikelvin(315)))
    );
    // A tolerance of another scale, or of another dimension, is the error it was.
    assert_eq!(
        bounds(kelvin(293, 0), celsius(1, 0)),
        Err(QuantityError::TemperatureScales {
            left: "degC".to_owned(),
            right: "K".to_owned(),
        })
    );
    assert_eq!(
        bounds(celsius(20, 0), volts(1, 0)),
        Err(QuantityError::DimensionMismatch {
            left: Dimension::Temperature,
            right: Dimension::Voltage,
        })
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

/// The size of a value: the value with the sign of its mantissa dropped.
fn size(value: &Decimal) -> Decimal {
    decimal(value.mantissa().abs(), value.scale())
}

/// Whether `center +- tolerance` has bounds by the rules of 4.7, taken in their order: the
/// amount `t` (rules 1 to 3: the tolerance in the unit of the centre, or the size of the centre
/// times the ratio in its base unit), a tolerance or a `t` below zero (4), then the two ends
/// (5). `Err` is the refusal of the first rule that does not hold: what a refusal of `bounds`
/// other than `ToleranceBelowZero` and `RatioOfTemperature` must be, so that a refusal stands
/// only where its cause does (the stage-wide review's tests-4). The ends are not built here;
/// the properties look at them.
fn the_rules(center: &Quantity, tolerance: &Quantity) -> Result<(), QuantityError> {
    let amount = if tolerance.unit.dimension == center.unit.dimension {
        tolerance.convert(&center.unit)?.value
    } else if tolerance.unit.dimension == Dimension::Ratio {
        if center.unit.dimension == Dimension::Temperature {
            return Err(QuantityError::RatioOfTemperature);
        }
        size(&center.value)
            .checked_mul(&tolerance.to_base()?)
            .map_err(QuantityError::Number)?
    } else {
        return Err(QuantityError::DimensionMismatch {
            left: center.unit.dimension.clone(),
            right: tolerance.unit.dimension.clone(),
        });
    };
    if tolerance.value.mantissa() < 0 || amount.mantissa() < 0 {
        return Err(QuantityError::ToleranceBelowZero);
    }
    center
        .value
        .checked_sub(&amount)
        .and_then(|_| center.value.checked_add(&amount))
        .map(drop)
        .map_err(QuantityError::Number)
}

/// The rules hold for the cases of the contract's table, so the refusals the properties
/// compare with them are the contract's: each row of 4.7's table, its refusal or none.
#[test]
fn the_rules_of_the_contract_give_the_refusals_of_its_table() {
    let rows = [
        (volts(12, 0), volts(5, 1), Ok(())),
        (volts(-12, 0), percent(5, 0), Ok(())),
        (percent(50, 0), percent(1, 0), Ok(())),
        (
            volts(12, 0),
            amps(1, 0),
            Err(QuantityError::DimensionMismatch {
                left: Dimension::Voltage,
                right: Dimension::Current,
            }),
        ),
        (
            celsius(20, 0),
            quantity(1, 0, "K"),
            Err(QuantityError::TemperatureScales {
                left: "K".to_owned(),
                right: "degC".to_owned(),
            }),
        ),
        (
            celsius(20, 0),
            percent(5, 0),
            Err(QuantityError::RatioOfTemperature),
        ),
        (
            quantity(1, 0, "min"),
            seconds(1, 0),
            Err(QuantityError::Number(DecimalError::Inexact)),
        ),
        (
            volts(12, 0),
            percent(-5, 0),
            Err(QuantityError::ToleranceBelowZero),
        ),
        (
            volts(i128::MAX, 0),
            volts(1, 0),
            Err(QuantityError::Number(DecimalError::Overflow)),
        ),
        (
            volts(1, 30),
            quantity(1, 0, "ppm"),
            Err(QuantityError::Number(DecimalError::TooPrecise)),
        ),
    ];
    for (center, tolerance, expected) in rows {
        assert_eq!(
            the_rules(&center, &tolerance),
            expected.clone(),
            "{center} +- {tolerance}"
        );
        assert_eq!(
            bounds(center.clone(), tolerance.clone()).map(drop),
            expected,
            "{center} +- {tolerance}"
        );
    }
}

fn product_units_of(dimension: Dimension) -> Vec<Unit> {
    UnitTable::product()
        .units()
        .iter()
        .filter(|unit| unit.dimension == dimension)
        .cloned()
        .collect()
}

/// The rule of an absolute tolerance `center +- tolerance` of one dimension, whose number is
/// not below zero: when it has bounds, the distance from the centre to each end is the
/// tolerance, and the tolerance with its sign turned is refused rather than taken as its
/// size.
///
/// The distance is looked at twice. In the unit of the centre, where the ends are, it is the
/// tolerance converted to that unit (4.7 rules 1 and 5); that number is in range whenever the
/// ends are. In the base unit, by `compare`, it is the same number, but there it may not be
/// held: the number of the distance in the base unit is at the scale of the ends or above, and
/// at that scale it may leave `i128` (4.4, `to_base`). That `Overflow` is taken only when the
/// tolerance in the base unit, brought to the scale of the ends, leaves `i128` too. A pair
/// without bounds is taken only when the rules refuse it with the same error ([`the_rules`]).
fn the_distance_to_each_end_is_the_tolerance(
    center: &Quantity,
    tolerance: &Quantity,
) -> Result<(), TestCaseError> {
    let (low, high) = match bounds(center.clone(), tolerance.clone()) {
        Ok(ends) => ends,
        // A refusal stands only where the rules give it (the stage-wide review's tests-4).
        Err(error) => {
            prop_assert_eq!(
                Err(error),
                the_rules(center, tolerance),
                "{} +- {}",
                center,
                tolerance
            );
            return Ok(());
        }
    };
    prop_assert_eq!(&low.unit, &center.unit);
    prop_assert_eq!(&high.unit, &center.unit);
    let Ok(amount) = tolerance.convert(&center.unit) else {
        return Err(TestCaseError::fail(
            "bounds without the tolerance in the unit of the centre",
        ));
    };
    for (from, to) in [(center, &high), (&low, center)] {
        let distance = Quantity {
            value: difference(&to.value, &from.value),
            unit: center.unit.clone(),
        };
        prop_assert_eq!(
            distance.value.cmp_value(&amount.value),
            Ordering::Equal,
            "{} - {} in the unit of the centre",
            to,
            from
        );
        match distance.compare(tolerance) {
            Ok(order) => {
                prop_assert_eq!(order, Ordering::Equal, "{} against {}", distance, tolerance)
            }
            Err(QuantityError::Number(DecimalError::Overflow)) => {
                let at_the_scale_of_the_ends = decimal(0, distance.value.scale());
                prop_assert_eq!(
                    tolerance
                        .to_base()
                        .map(|base| base.checked_add(&at_the_scale_of_the_ends)),
                    Ok(Err(DecimalError::Overflow)),
                    "{} against {}: an overflow the base number does not have",
                    distance,
                    tolerance
                );
            }
            Err(error) => {
                return Err(TestCaseError::fail(format!(
                    "{distance} against {tolerance}: {error:?}"
                )));
            }
        }
    }
    if tolerance.value.mantissa() == 0 {
        prop_assert_eq!(&low, &high);
    } else {
        let negated = Quantity {
            value: decimal(-tolerance.value.mantissa(), tolerance.value.scale()),
            unit: tolerance.unit.clone(),
        };
        prop_assert_eq!(
            bounds(center.clone(), negated),
            Err(QuantityError::ToleranceBelowZero)
        );
    }
    Ok(())
}

/// A case the property below once drew: 0 kHz, at scale 11, +- 1701411834604692318 GHz. The
/// ends are the tolerance in kHz, 1701411834604692318000000 kHz, at the scale 11 of the
/// centre. In the base unit the distance is 1701411834604692318000000000 Hz, and at the scale
/// 11 of the ends its mantissa, 1701411834604692318 * 10^20, is above `i128::MAX`,
/// 170141183460469231731687303715884105727: `compare` of the distance with the tolerance is
/// an `Overflow`, which the rule takes, while in the unit of the centre the distance is the
/// tolerance.
#[test]
fn an_absolute_tolerance_whose_distance_in_the_base_unit_leaves_the_range()
-> Result<(), TestCaseError> {
    let center = quantity(0, 11, "kHz");
    let tolerance = quantity(1_701_411_834_604_692_318, 0, "GHz");
    let end = 170_141_183_460_469_231_800_000_000_000_000_000;
    let (low, high) = (quantity(-end, 11, "kHz"), quantity(end, 11, "kHz"));
    assert_eq!(
        bounds(center.clone(), tolerance.clone()),
        Ok((low.clone(), high.clone()))
    );
    assert_eq!(
        tolerance.convert(&unit("kHz")),
        Ok(quantity(1_701_411_834_604_692_318_000_000, 0, "kHz"))
    );
    assert_eq!(
        tolerance.to_base(),
        Ok(decimal(1_701_411_834_604_692_318_000_000_000, 0))
    );
    // The centre is zero, so the distance to either end is the upper end.
    assert_eq!(high.checked_sub(&center), Ok(high.clone()));
    assert_eq!(center.checked_sub(&low), Ok(high.clone()));
    assert_eq!(
        high.compare(&tolerance),
        Err(QuantityError::Number(DecimalError::Overflow))
    );
    the_distance_to_each_end_is_the_tolerance(&center, &tolerance)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Whatever the signs and units: the ends of a result are in the unit of the centre, the
    /// first is not above the centre and the centre not above the second, the centre is in
    /// the middle, a tolerance below zero never has a result, and a ratio of a temperature
    /// never has one either. A result and every other refusal are those of the rules of 4.7
    /// ([`the_rules`]): a refusal whose cause does not stand is not taken.
    #[test]
    fn the_ends_are_ordered_around_the_centre_in_its_unit(
        center in moderate(),
        tolerance in moderate(),
        units in center_and_tolerance_units(),
    ) {
        let (center_unit, tolerance_unit) = units;
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: tolerance, unit: tolerance_unit };
        let ratio_of_temperature = center.unit.dimension == Dimension::Temperature
            && tolerance.unit.dimension == Dimension::Ratio;
        match bounds(center.clone(), tolerance.clone()) {
            Ok((low, high)) => {
                prop_assert_eq!(&low.unit, &center.unit);
                prop_assert_eq!(&high.unit, &center.unit);
                // The three are in the unit of the centre, so their numbers are ordered there,
                // where the order is always known; an error of `compare` in the base unit would
                // not be an order.
                prop_assert_ne!(low.value.cmp_value(&center.value), Ordering::Greater);
                prop_assert_ne!(center.value.cmp_value(&high.value), Ordering::Greater);
                let below = difference(&center.value, &low.value);
                let above = difference(&high.value, &center.value);
                prop_assert_eq!(below.cmp_value(&above), Ordering::Equal);
                prop_assert!(tolerance.value.mantissa() >= 0);
                prop_assert!(!ratio_of_temperature);
                // Bounds only where the rules find them: an amount that is not exact is not
                // rounded into a result.
                prop_assert_eq!(the_rules(&center, &tolerance), Ok(()));
            }
            Err(QuantityError::ToleranceBelowZero) => {
                // The units of the product table have factors above zero, so only the sign
                // of the tolerance as written may give it, whatever the sign of the centre.
                prop_assert!(tolerance.value.mantissa() < 0);
                prop_assert!(!ratio_of_temperature);
            }
            Err(QuantityError::RatioOfTemperature) => {
                prop_assert!(ratio_of_temperature);
            }
            // Any other refusal (an `Overflow` of the amount or of an end, an inexact or too
            // precise number) stands only where the rules give it: not for a pair whose amount
            // and ends the rules find.
            Err(error) => {
                prop_assert_eq!(
                    Err(error),
                    the_rules(&center, &tolerance),
                    "{} +- {}",
                    center,
                    tolerance
                );
            }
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
        the_distance_to_each_end_is_the_tolerance(&center, &tolerance)?;
    }

    /// A ratio of a centre that is not a temperature, of either sign, is the size of the
    /// centre times the ratio, exactly, on each side.
    #[test]
    fn a_ratio_is_the_size_of_the_centre_times_the_ratio_on_each_side(
        center in moderate(),
        ratio in above_zero_or_zero(),
        center_unit in any_unit().prop_filter("not a ratio or a temperature", |unit| {
            unit.dimension != Dimension::Ratio && unit.dimension != Dimension::Temperature
        }),
        ratio_symbol in prop::sample::select(vec!["%", "ppm"]),
    ) {
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: ratio, unit: unit(ratio_symbol) };
        let Ok(base) = tolerance.to_base() else {
            return Err(TestCaseError::fail("a ratio of moderate size has a base"));
        };
        let amount = size(&center.value).checked_mul(&base);
        match bounds(center.clone(), tolerance) {
            Ok((low, high)) => {
                let Ok(amount) = amount else {
                    return Err(TestCaseError::fail("a result without the amount"));
                };
                prop_assert_eq!(difference(&high.value, &center.value).cmp_value(&amount), Ordering::Equal);
                prop_assert_eq!(difference(&center.value, &low.value).cmp_value(&amount), Ordering::Equal);
            }
            Err(error) => {
                // Only the product of the size of the centre and the ratio may stop it.
                prop_assert_eq!(Err(error), amount.map_err(QuantityError::Number).map(|_| ()));
            }
        }
    }

    /// A ratio of a temperature, of any size or sign, around any temperature in either scale,
    /// is refused.
    #[test]
    fn a_ratio_of_a_temperature_is_always_refused(
        center in moderate(),
        ratio in moderate(),
        center_unit in prop::sample::select(product_units_of(Dimension::Temperature)),
        ratio_unit in prop::sample::select(product_units_of(Dimension::Ratio)),
    ) {
        let center = Quantity { value: center, unit: center_unit };
        let tolerance = Quantity { value: ratio, unit: ratio_unit };
        prop_assert_eq!(bounds(center, tolerance), Err(QuantityError::RatioOfTemperature));
    }
}
