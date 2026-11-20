//! `Decimal` arithmetic: the exact results and their scales (contract 14, 3.4), the errors
//! and their boundaries, and the cases a floating-point implementation gets wrong.

use std::cmp::Ordering;

use hbs_schema::fixtures::decimal;
use hbs_schema::{Decimal, DecimalError};
use proptest::prelude::*;

/// A decimal written as (mantissa, scale).
type Parts = (i128, u8);

fn of((mantissa, scale): Parts) -> Decimal {
    decimal(mantissa, scale)
}

fn parts(result: Result<Decimal, DecimalError>) -> Result<Parts, DecimalError> {
    result.map(|value| (value.mantissa(), value.scale()))
}

const TEN_POW_37: i128 = 10_i128.pow(37);
const TEN_POW_38: i128 = 10_i128.pow(38);

#[test]
fn the_table_of_the_contract() {
    // 0.1 + 0.2 = 0.3
    assert_eq!(parts(of((1, 1)).checked_add(&of((2, 1)))), Ok((3, 1)));
    // 1 + 0.50 = 1.50
    assert_eq!(parts(of((1, 0)).checked_add(&of((50, 2)))), Ok((150, 2)));
    // 12 - 0.5 = 11.5
    assert_eq!(parts(of((12, 0)).checked_sub(&of((5, 1)))), Ok((115, 1)));
    // 0.5 * 0.2 = 0.10
    assert_eq!(parts(of((5, 1)).checked_mul(&of((2, 1)))), Ok((10, 2)));
    // 1 / 4 = 0.25
    assert_eq!(parts(of((1, 0)).checked_div(&of((4, 0)))), Ok((25, 2)));
    // 1.000 / 4 = 0.250
    assert_eq!(parts(of((1000, 3)).checked_div(&of((4, 0)))), Ok((250, 3)));
    // 6 / 3 = 2
    assert_eq!(parts(of((6, 0)).checked_div(&of((3, 0)))), Ok((2, 0)));
    // 1 / 3
    assert_eq!(
        of((1, 0)).checked_div(&of((3, 0))),
        Err(DecimalError::Inexact)
    );
    // 1 / 0
    assert_eq!(
        of((1, 0)).checked_div(&of((0, 0))),
        Err(DecimalError::DivisionByZero)
    );
}

#[test]
fn a_sum_and_a_difference_are_at_the_larger_scale() {
    let cases: [(Parts, Parts, Parts, Parts); 5] = [
        // left, right, left + right, left - right
        ((110, 2), (90, 2), (200, 2), (20, 2)),
        ((5, 1), (1, 0), (15, 1), (-5, 1)),
        ((0, 0), (0, 3), (0, 3), (0, 3)),
        ((-25, 2), (-3, 1), (-55, 2), (5, 2)),
        (
            (1, 30),
            (1, 0),
            (10_i128.pow(30) + 1, 30),
            (1 - 10_i128.pow(30), 30),
        ),
    ];
    for (left, right, sum, difference) in cases {
        assert_eq!(
            parts(of(left).checked_add(&of(right))),
            Ok(sum),
            "{left:?} + {right:?}"
        );
        assert_eq!(
            parts(of(left).checked_sub(&of(right))),
            Ok(difference),
            "{left:?} - {right:?}"
        );
    }
}

#[test]
fn a_product_is_at_the_sum_of_the_scales() {
    let cases: [(Parts, Parts, Parts); 5] = [
        ((12, 0), (0, 1), (0, 1)),
        ((-15, 1), (2, 0), (-30, 1)),
        ((-15, 1), (-15, 1), (225, 2)),
        ((25, 2), (4, 0), (100, 2)),
        ((1, 15), (1, 15), (1, 30)),
    ];
    for (left, right, product) in cases {
        assert_eq!(
            parts(of(left).checked_mul(&of(right))),
            Ok(product),
            "{left:?} * {right:?}"
        );
    }
}

#[test]
fn a_product_above_thirty_digits_drops_zeros_at_the_end_or_is_too_precise() {
    // 10^10 at scale 40: ten zeros dropped.
    assert_eq!(
        parts(of((10_i128.pow(10), 20)).checked_mul(&of((1, 20)))),
        Ok((1, 30))
    );
    // Only the zeros needed to reach scale 30 are dropped.
    assert_eq!(
        parts(of((10_i128.pow(11), 20)).checked_mul(&of((1, 20)))),
        Ok((10, 30))
    );
    assert_eq!(parts(of((50, 16)).checked_mul(&of((2, 16)))), Ok((1, 30)));
    // Zero is zero at scale 30.
    assert_eq!(parts(of((0, 20)).checked_mul(&of((0, 20)))), Ok((0, 30)));
    // 10 at scale 32: one zero, then the digit 1 at scale 31.
    assert_eq!(
        of((5, 16)).checked_mul(&of((2, 16))),
        Err(DecimalError::TooPrecise)
    );
    assert_eq!(
        of((1, 20)).checked_mul(&of((10, 20))),
        Err(DecimalError::TooPrecise)
    );
}

#[test]
fn a_quotient_is_at_the_smallest_exact_scale_from_the_scale_of_the_dividend() {
    let cases: [(Parts, Parts, Parts); 12] = [
        ((1, 0), (8, 0), (125, 3)),
        ((1, 0), (25, 2), (4, 0)),
        ((10, 1), (25, 2), (40, 1)),
        ((3, 1), (1, 1), (30, 1)),
        ((3, 0), (15, 1), (2, 0)),
        ((10, 0), (4, 0), (25, 1)),
        ((100, 0), (4, 0), (25, 0)),
        ((-1, 0), (4, 0), (-25, 2)),
        ((1, 0), (-4, 0), (-25, 2)),
        ((-1, 0), (-4, 0), (25, 2)),
        // Zero is zero at the scale of the dividend.
        ((0, 0), (7, 0), (0, 0)),
        ((0, 2), (-7, 1), (0, 2)),
    ];
    for (left, right, quotient) in cases {
        assert_eq!(
            parts(of(left).checked_div(&of(right))),
            Ok(quotient),
            "{left:?} / {right:?}"
        );
    }
}

#[test]
fn a_quotient_without_thirty_digits_that_hold_it_is_inexact() {
    for (left, right) in [((1, 0), (7, 0)), ((2, 0), (6, 0)), ((1, 0), (3, 1))] {
        assert_eq!(
            of(left).checked_div(&of(right)),
            Err(DecimalError::Inexact),
            "{left:?} / {right:?}"
        );
    }
    // 1 / 2^30 needs thirty digits after the point; 1 / 2^31 needs thirty-one.
    assert_eq!(
        parts(of((1, 0)).checked_div(&of((1 << 30, 0)))),
        Ok((5_i128.pow(30), 30))
    );
    assert_eq!(
        of((1, 0)).checked_div(&of((1 << 31, 0))),
        Err(DecimalError::Inexact)
    );
    // The dividend's own scale counts: 0.1 / 2^30 needs thirty-one.
    assert_eq!(
        of((1, 1)).checked_div(&of((1 << 30, 0))),
        Err(DecimalError::Inexact)
    );
}

#[test]
fn a_zero_divisor_is_a_division_by_zero_also_for_a_zero_dividend() {
    for (left, right) in [
        ((1, 0), (0, 0)),
        ((0, 0), (0, 0)),
        ((0, 1), (0, 2)),
        ((-5, 3), (0, 30)),
    ] {
        assert_eq!(
            of(left).checked_div(&of(right)),
            Err(DecimalError::DivisionByZero),
            "{left:?} / {right:?}"
        );
    }
}

#[test]
fn a_result_outside_the_range_is_an_overflow() {
    assert_eq!(
        of((i128::MAX, 0)).checked_add(&of((1, 0))),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        of((i128::MIN, 0)).checked_sub(&of((1, 0))),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        of((i128::MAX, 0)).checked_mul(&of((2, 0))),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        of((i128::MAX, 0)).checked_div(&of((1, 1))),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        of((i128::MIN, 0)).checked_div(&of((-1, 0))),
        Err(DecimalError::Overflow)
    );
    // The ends of the range are results.
    assert_eq!(
        parts(of((i128::MAX - 1, 0)).checked_add(&of((1, 0)))),
        Ok((i128::MAX, 0))
    );
    assert_eq!(
        parts(of((i128::MIN, 0)).checked_div(&of((1, 0)))),
        Ok((i128::MIN, 0))
    );
    assert_eq!(
        parts(of((-(1 << 126), 0)).checked_div(&of((5, 1)))),
        Ok((i128::MIN, 0))
    );
}

#[test]
fn a_value_on_the_way_outside_the_range_is_an_overflow_even_if_the_result_would_fit() {
    // 2 * 10^37 + (-10^37), with the right side written with one digit after the point.
    // The sum, 10^38 at scale 1, fits; the left side brought to scale 1, 2 * 10^38, does not.
    assert!(TEN_POW_38 < i128::MAX && TEN_POW_38.checked_mul(2).is_none());
    assert_eq!(
        of((2 * TEN_POW_37, 0)).checked_add(&of((-TEN_POW_38, 1))),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        of((2 * TEN_POW_37, 0)).checked_sub(&of((TEN_POW_38, 1))),
        Err(DecimalError::Overflow)
    );
    // 10^20 at scale 20, squared: the product of the mantissas, 10^40, does not fit, though
    // with ten zeros dropped it would be 10^30 at scale 30.
    let ten_pow_20 = 10_i128.pow(20);
    assert_eq!(
        of((ten_pow_20, 20)).checked_mul(&of((ten_pow_20, 20))),
        Err(DecimalError::Overflow)
    );
}

#[test]
fn a_quotient_meets_no_value_larger_than_its_mantissa() {
    // 10^20 / (10^12 at scale 30) = 10^38. Bringing the dividend to the divisor's scale
    // first would need 10^50; the quotient is found without it.
    assert_eq!(
        parts(of((10_i128.pow(20), 0)).checked_div(&of((10_i128.pow(12), 30)))),
        Ok((TEN_POW_38, 0))
    );
    // A divisor at scale 30 whose quotient has no end is inexact, not an overflow.
    assert_eq!(
        of((1, 0)).checked_div(&of((3, 30))),
        Err(DecimalError::Inexact)
    );
}

// The cases below are the ones an implementation with binary floating point gets wrong.

#[test]
fn a_tenth_and_two_tenths_are_three_tenths() {
    let sum = of((1, 1)).checked_add(&of((2, 1))).unwrap();
    assert_eq!(sum.cmp_value(&of((3, 1))), Ordering::Equal);
    assert_eq!(sum, of((3, 1)));
    assert_eq!(sum.to_string(), "0.3");
    // And back: 0.3 - 0.1 is 0.2.
    assert_eq!(parts(of((3, 1)).checked_sub(&of((1, 1)))), Ok((2, 1)));
}

#[test]
fn twenty_eight_digits_after_the_point_are_kept() {
    let one_and_a_bit = Decimal::parse("1.0000000000000000000000000001").unwrap();
    assert_eq!(one_and_a_bit.scale(), 28);
    assert_eq!(one_and_a_bit.cmp_value(&of((1, 0))), Ordering::Greater);
    let bit = one_and_a_bit.checked_sub(&of((1, 0))).unwrap();
    assert_eq!(bit.to_string(), "0.0000000000000000000000000001");
    assert_eq!(parts(bit.checked_mul(&of((3, 0)))), Ok((3, 28)));
    assert_eq!(parts(bit.checked_div(&of((4, 0)))), Ok((25, 30)));
}

#[test]
fn integers_above_two_to_the_fifty_three_stay_exact() {
    let two_pow_53 = 1_i128 << 53;
    let next = of((two_pow_53, 0)).checked_add(&of((1, 0))).unwrap();
    assert_eq!(next.to_string(), "9007199254740993");
    assert_eq!(next.cmp_value(&of((two_pow_53, 0))), Ordering::Greater);
    assert_eq!(
        Decimal::parse("9007199254740993").map(|value| value.mantissa()),
        Ok(9_007_199_254_740_993)
    );
    assert_eq!(
        parts(next.checked_mul(&of((3, 0)))),
        Ok((27_021_597_764_222_979, 0))
    );
    assert_eq!(
        parts(next.checked_div(&of((10, 0)))),
        Ok((9_007_199_254_740_993, 1))
    );
}

/// Whether `|dividend| * 10^power` is a multiple of `divisor`, by arithmetic modulo the
/// divisor: a way to decide exactness that does not form the large product.
fn multiple_of(divisor: u128, dividend: u128, power: u32) -> bool {
    let mut rest = dividend % divisor;
    for _ in 0..power {
        rest = rest * 10 % divisor;
    }
    rest == 0
}

fn small() -> impl Strategy<Value = Parts> {
    (-30_000_i128..=30_000, 0_u8..=3)
}

fn medium() -> impl Strategy<Value = Parts> {
    (any::<i64>().prop_map(i128::from), 0_u8..=18)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn subtracting_what_was_added_gives_the_number_back(left in medium(), right in medium()) {
        let sum = of(left).checked_add(&of(right)).unwrap();
        prop_assert_eq!(sum.scale(), left.1.max(right.1));
        prop_assert_eq!(of(right).checked_add(&of(left)), Ok(sum));
        let back = sum.checked_sub(&of(right)).unwrap();
        prop_assert_eq!(back.cmp_value(&of(left)), Ordering::Equal);
        prop_assert_eq!(back.scale(), left.1.max(right.1));
    }

    #[test]
    fn a_quotient_is_exact_when_and_only_when_some_scale_holds_it(
        left in small(),
        right in small().prop_filter("a divisor other than zero", |(mantissa, _)| *mantissa != 0),
    ) {
        // Exact at some scale up to 30 if and only if exact at scale 30.
        let power = u32::from(30 - left.1 + right.1);
        let exact = multiple_of(right.0.unsigned_abs(), left.0.unsigned_abs(), power);
        let quotient = of(left).checked_div(&of(right));
        if exact {
            let quotient = quotient.unwrap();
            // Not below the scale of the dividend, and the smallest: one digit fewer would
            // need a last digit of zero.
            prop_assert!(quotient.scale() >= left.1);
            prop_assert!(quotient.scale() == left.1 || quotient.mantissa() % 10 != 0);
            let product = quotient.checked_mul(&of(right)).unwrap();
            prop_assert_eq!(product.cmp_value(&of(left)), Ordering::Equal);
        } else {
            prop_assert_eq!(quotient, Err(DecimalError::Inexact));
        }
    }

    #[test]
    fn dividing_what_was_multiplied_gives_the_number_back(left in small(), right in small()) {
        let product = of(left).checked_mul(&of(right)).unwrap();
        prop_assert_eq!(product.scale(), left.1 + right.1);
        if right.0 != 0 {
            let back = product.checked_div(&of(right)).unwrap();
            prop_assert_eq!(back.cmp_value(&of(left)), Ordering::Equal);
        }
    }
}
