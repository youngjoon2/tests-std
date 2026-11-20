//! `Decimal`: construction from parts, equality by spelling, the numeric comparison, the
//! error of its own for a zero divisor, reading a number and its canonical spelling.

use std::cmp::Ordering;
use std::collections::HashSet;

use hbs_schema::fixtures::decimal;
use hbs_schema::{Decimal, DecimalError};
use proptest::prelude::*;

#[test]
fn from_parts_keeps_the_mantissa_and_the_scale() {
    let twelve_point_zero = Decimal::from_parts(120, 1).unwrap();
    assert_eq!(twelve_point_zero.mantissa(), 120);
    assert_eq!(twelve_point_zero.scale(), 1);

    let negative = Decimal::from_parts(-5, 3).unwrap();
    assert_eq!((negative.mantissa(), negative.scale()), (-5, 3));

    // The whole range of the mantissa and the largest scale are values.
    let low = Decimal::from_parts(i128::MIN, 30).unwrap();
    assert_eq!((low.mantissa(), low.scale()), (i128::MIN, 30));
    let high = Decimal::from_parts(i128::MAX, 0).unwrap();
    assert_eq!((high.mantissa(), high.scale()), (i128::MAX, 0));
}

#[test]
fn a_scale_above_the_limit_is_not_a_decimal() {
    assert_eq!(Decimal::MAX_SCALE, 30);
    assert!(Decimal::from_parts(1, 30).is_some());
    assert_eq!(Decimal::from_parts(1, 31), None);
    assert_eq!(Decimal::from_parts(0, u8::MAX), None);
}

#[test]
fn equality_and_hash_are_the_spelling_not_the_number() {
    // 12 and 12.0 are the same number and two spellings.
    assert_ne!(decimal(12, 0), decimal(120, 1));
    assert_eq!(decimal(120, 1), decimal(120, 1));
    assert_ne!(decimal(0, 0), decimal(0, 2));

    let spellings: HashSet<Decimal> = [decimal(12, 0), decimal(120, 1), decimal(120, 1)]
        .into_iter()
        .collect();
    assert_eq!(spellings.len(), 2);
}

#[test]
fn cmp_value_is_the_numeric_order_whatever_the_scales() {
    let cases = [
        // 12 and 12.0
        ((12, 0), (120, 1), Ordering::Equal),
        // 0.25 and 0.3: the larger mantissa is the smaller number
        ((25, 2), (3, 1), Ordering::Less),
        // -0.25 and -0.3
        ((-25, 2), (-3, 1), Ordering::Greater),
        // 1 and 0.999
        ((1, 0), (999, 3), Ordering::Greater),
        // 0 and 0 with thirty digits
        ((0, 0), (0, 30), Ordering::Equal),
        // the smallest step below zero, and zero
        ((-1, 30), (0, 0), Ordering::Less),
        ((0, 0), (-1, 30), Ordering::Greater),
        // 0.5 and -0.5
        ((5, 1), (-5, 1), Ordering::Greater),
        // 250 m and 0.25: the factor 1000 between the scales
        ((250, 3), (25, 2), Ordering::Equal),
        ((251, 3), (25, 2), Ordering::Greater),
        ((249, 3), (25, 2), Ordering::Less),
    ];
    for ((left_mantissa, left_scale), (right_mantissa, right_scale), expected) in cases {
        let left = decimal(left_mantissa, left_scale);
        let right = decimal(right_mantissa, right_scale);
        assert_eq!(
            left.cmp_value(&right),
            expected,
            "{left:?} against {right:?}"
        );
        assert_eq!(
            right.cmp_value(&left),
            expected.reverse(),
            "{right:?} against {left:?}"
        );
    }
}

#[test]
fn cmp_value_keeps_integers_apart_that_a_float_cannot() {
    // 2^53 + 1 and 2^53, the second written with one digit after the point.
    let odd = decimal(9_007_199_254_740_993, 0);
    let even = decimal(90_071_992_547_409_920, 1);
    assert_eq!(odd.cmp_value(&even), Ordering::Greater);
    assert_eq!(even.cmp_value(&odd), Ordering::Less);

    // 28 digits after the point: the last digit decides.
    let one = decimal(10_i128.pow(28), 28);
    let just_above = decimal(10_i128.pow(28) + 1, 28);
    assert_eq!(one.cmp_value(&decimal(1, 0)), Ordering::Equal);
    assert_eq!(just_above.cmp_value(&decimal(1, 0)), Ordering::Greater);
}

#[test]
fn cmp_value_has_an_answer_at_the_ends_of_the_mantissa_range() {
    // The same mantissa at scale 0 and at scale 30: bringing the first to the scale of the
    // second leaves the range of the mantissa type.
    let highest = decimal(i128::MAX, 0);
    let lowest = decimal(i128::MIN, 0);
    assert_eq!(
        highest.cmp_value(&decimal(i128::MAX, 30)),
        Ordering::Greater
    );
    assert_eq!(decimal(i128::MAX, 30).cmp_value(&highest), Ordering::Less);
    assert_eq!(lowest.cmp_value(&decimal(i128::MIN, 30)), Ordering::Less);
    assert_eq!(decimal(i128::MIN, 30).cmp_value(&lowest), Ordering::Greater);
    assert_eq!(highest.cmp_value(&lowest), Ordering::Greater);
    assert_eq!(lowest.cmp_value(&highest), Ordering::Less);
    assert_eq!(highest.cmp_value(&highest), Ordering::Equal);
    assert_eq!(lowest.cmp_value(&lowest), Ordering::Equal);

    // i128::MAX / 10^30 is about 1.7e8.
    assert_eq!(
        decimal(i128::MAX, 30).cmp_value(&decimal(1, 0)),
        Ordering::Greater
    );
    assert_eq!(
        decimal(i128::MAX, 30).cmp_value(&decimal(1_000_000_000, 0)),
        Ordering::Less
    );
    assert_eq!(
        decimal(i128::MIN, 30).cmp_value(&decimal(-1, 0)),
        Ordering::Less
    );
}

#[test]
fn cmp_value_is_exact_on_both_sides_of_the_range_limit() {
    // i128::MAX is 170141183460469231731687303715884105727. Written with one digit after
    // the point it is ...410572.7.
    let limit_tenths = decimal(i128::MAX, 1);
    // ...410572 times ten still fits the mantissa type; ...410573 times ten does not.
    let below = decimal(17_014_118_346_046_923_173_168_730_371_588_410_572, 0);
    let above = decimal(17_014_118_346_046_923_173_168_730_371_588_410_573, 0);
    assert_eq!(below.cmp_value(&limit_tenths), Ordering::Less);
    assert_eq!(limit_tenths.cmp_value(&below), Ordering::Greater);
    assert_eq!(above.cmp_value(&limit_tenths), Ordering::Greater);
    assert_eq!(limit_tenths.cmp_value(&above), Ordering::Less);

    // The same at the negative end: i128::MIN is ...410572.8 below zero.
    let low_tenths = decimal(i128::MIN, 1);
    assert_eq!(
        decimal(-17_014_118_346_046_923_173_168_730_371_588_410_572, 0).cmp_value(&low_tenths),
        Ordering::Greater
    );
    assert_eq!(
        decimal(-17_014_118_346_046_923_173_168_730_371_588_410_573, 0).cmp_value(&low_tenths),
        Ordering::Less
    );
}

/// `left * right` as the high and low half of a 256-bit number.
fn wide_product(left: u128, right: u128) -> (u128, u128) {
    const LOW: u128 = (1 << 64) - 1;
    let (left_high, left_low) = (left >> 64, left & LOW);
    let (right_high, right_low) = (right >> 64, right & LOW);
    let low_low = left_low * right_low;
    let low_high = left_low * right_high;
    let high_low = left_high * right_low;
    let high_high = left_high * right_high;
    let middle = (low_low >> 64) + (low_high & LOW) + (high_low & LOW);
    let low = (low_low & LOW) | ((middle & LOW) << 64);
    let high = high_high + (low_high >> 64) + (high_low >> 64) + (middle >> 64);
    (high, low)
}

/// The order of `left.0 / 10^left.1` and `right.0 / 10^right.1`, by cross multiplication in
/// 256 bits: another way than the one under test, which scales one side by the difference of
/// the scales.
fn reference_order(left: (i128, u8), right: (i128, u8)) -> Ordering {
    let scaled = |mantissa: i128, other_scale: u8| {
        wide_product(mantissa.unsigned_abs(), 10_u128.pow(u32::from(other_scale)))
    };
    match (left.0 < 0, right.0 < 0) {
        (false, true) => Ordering::Greater,
        (true, false) => Ordering::Less,
        (false, false) => scaled(left.0, right.1).cmp(&scaled(right.0, left.1)),
        (true, true) => scaled(right.0, left.1).cmp(&scaled(left.0, right.1)),
    }
}

#[test]
fn the_wide_product_of_the_reference_is_right_where_it_can_be_checked() {
    assert_eq!(wide_product(7, 6), (0, 42));
    // (2^64)^2 = 2^128: one in the high half.
    assert_eq!(wide_product(1 << 64, 1 << 64), (1, 0));
    // (2^128 - 1)^2 = 2^256 - 2^129 + 1.
    assert_eq!(wide_product(u128::MAX, u128::MAX), (u128::MAX - 1, 1));
    // (2^64 + 1) * (2^64 - 1) = 2^128 - 1.
    assert_eq!(wide_product((1 << 64) + 1, (1 << 64) - 1), (0, u128::MAX));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn cmp_value_agrees_with_cross_multiplication_in_256_bits(
        left_mantissa in any::<i128>(),
        left_scale in 0_u8..=30,
        right_mantissa in any::<i128>(),
        right_scale in 0_u8..=30,
    ) {
        let left = decimal(left_mantissa, left_scale);
        let right = decimal(right_mantissa, right_scale);
        let expected = reference_order((left_mantissa, left_scale), (right_mantissa, right_scale));
        prop_assert_eq!(left.cmp_value(&right), expected);
        prop_assert_eq!(right.cmp_value(&left), expected.reverse());
    }

    #[test]
    fn cmp_value_of_close_numbers_agrees_with_the_reference(
        mantissa in any::<i64>(),
        scale in 0_u8..=20,
        extra in 1_u8..=10,
        nudge in -1_i128..=1,
    ) {
        // The same number written with `extra` more digits, moved by at most one last digit.
        let left = (i128::from(mantissa), scale);
        let right = (
            i128::from(mantissa) * 10_i128.pow(u32::from(extra)) + nudge,
            scale + extra,
        );
        let expected = 0.cmp(&nudge);
        prop_assert_eq!(reference_order(left, right), expected);
        prop_assert_eq!(decimal(left.0, left.1).cmp_value(&decimal(right.0, right.1)), expected);
    }

    #[test]
    fn a_decimal_equals_itself_by_value(mantissa in any::<i128>(), scale in 0_u8..=30) {
        let value = decimal(mantissa, scale);
        prop_assert_eq!(value.cmp_value(&value), Ordering::Equal);
    }
}

#[test]
fn division_by_zero_is_an_error_of_its_own_and_not_inexact() {
    // A zero divisor is its own variant; `Inexact` keeps the meaning "no exact quotient
    // within the scale limit". Taking the variant away or folding it into another one stops
    // this test from compiling or makes it fail.
    let division_by_zero = DecimalError::DivisionByZero;
    assert_ne!(division_by_zero, DecimalError::Inexact);
    assert_ne!(division_by_zero, DecimalError::Overflow);
    assert_ne!(division_by_zero, DecimalError::TooPrecise);
    assert_ne!(division_by_zero, DecimalError::Syntax { at: 0 });
}

#[test]
fn reading_a_number_keeps_the_digits_written_after_the_point() {
    let cases: [(&str, i128, u8); 13] = [
        ("12", 12, 0),
        ("12.0", 120, 1),
        ("0.25", 25, 2),
        ("-0.005", -5, 3),
        ("+5", 5, 0),
        ("-0.0", 0, 1),
        ("-0", 0, 0),
        ("+0", 0, 0),
        ("0", 0, 0),
        ("0.000", 0, 3),
        ("100", 100, 0),
        ("1.050", 1050, 3),
        ("-12.5", -125, 1),
    ];
    for (text, mantissa, scale) in cases {
        assert_eq!(
            Decimal::parse(text),
            Ok(decimal(mantissa, scale)),
            "{text:?}"
        );
    }
}

#[test]
fn a_text_outside_the_grammar_names_the_longest_start_a_number_can_have() {
    let cases: [(&str, usize); 28] = [
        // the table of the contract
        ("", 0),
        ("abc", 0),
        (".5", 0),
        ("+", 1),
        ("012", 1),
        ("1 V", 1),
        ("1e3", 1),
        ("--1", 1),
        ("1.", 2),
        ("1..2", 2),
        ("1.5x", 3),
        // a zero in front of the whole part
        ("00", 1),
        ("00.5", 1),
        ("-01", 2),
        // spaces, separators and other bases
        (" 1", 0),
        ("1 ", 1),
        ("1_000", 1),
        ("0x10", 1),
        ("0b1", 1),
        ("1,5", 1),
        ("-", 1),
        ("-.5", 1),
        ("+-1", 1),
        ("1.2.3", 3),
        ("1.5e3", 3),
        // digits that are not ASCII
        ("\u{0661}", 0),
        ("1\u{FF11}", 1),
        ("2.\u{0665}", 2),
    ];
    for (text, at) in cases {
        assert_eq!(
            Decimal::parse(text),
            Err(DecimalError::Syntax { at }),
            "{text:?}"
        );
    }
}

#[test]
fn more_than_thirty_digits_after_the_point_is_too_precise() {
    let thirty = format!("0.{}1", "0".repeat(29));
    assert_eq!(Decimal::parse(&thirty), Ok(decimal(1, 30)));
    let thirty_one = format!("0.{}1", "0".repeat(30));
    assert_eq!(Decimal::parse(&thirty_one), Err(DecimalError::TooPrecise));
    // Zeros count as digits: the scale is what is written.
    let zeros = format!("1.{}", "0".repeat(31));
    assert_eq!(Decimal::parse(&zeros), Err(DecimalError::TooPrecise));
}

#[test]
fn a_mantissa_outside_the_range_is_an_overflow() {
    assert_eq!(
        Decimal::parse("170141183460469231731687303715884105727"),
        Ok(decimal(i128::MAX, 0))
    );
    assert_eq!(
        Decimal::parse("-170141183460469231731687303715884105728"),
        Ok(decimal(i128::MIN, 0))
    );
    assert_eq!(
        Decimal::parse("170141183460469231731687303715884105728"),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        Decimal::parse("-170141183460469231731687303715884105729"),
        Err(DecimalError::Overflow)
    );
    // The point does not change the mantissa: all the digits count.
    assert_eq!(
        Decimal::parse("170141183.460469231731687303715884105728"),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        Decimal::parse("-1701411834.60469231731687303715884105728"),
        Ok(decimal(i128::MIN, 29))
    );
}

#[test]
fn the_errors_of_reading_are_looked_at_in_order() {
    // Grammar before precision: thirty-one digits after the point and a letter at the end.
    let both = format!("0.{}x", "1".repeat(31));
    assert_eq!(Decimal::parse(&both), Err(DecimalError::Syntax { at: 33 }));
    // Precision before range: thirty-one digits after the point and a mantissa that does
    // not fit.
    let wide = format!("{}.{}", "9".repeat(20), "9".repeat(31));
    assert_eq!(Decimal::parse(&wide), Err(DecimalError::TooPrecise));
    // Grammar before range.
    let long = format!("{}x", "9".repeat(50));
    assert_eq!(Decimal::parse(&long), Err(DecimalError::Syntax { at: 50 }));
}

#[test]
fn the_output_is_the_canonical_spelling() {
    let cases: [(i128, u8, &str); 12] = [
        // the table of the contract
        (12, 0, "12"),
        (120, 1, "12.0"),
        (25, 2, "0.25"),
        (-5, 3, "-0.005"),
        (0, 0, "0"),
        (0, 2, "0.00"),
        // more
        (-125, 1, "-12.5"),
        (1, 30, "0.000000000000000000000000000001"),
        (-1, 30, "-0.000000000000000000000000000001"),
        (i128::MAX, 0, "170141183460469231731687303715884105727"),
        (i128::MIN, 0, "-170141183460469231731687303715884105728"),
        (i128::MIN, 30, "-170141183.460469231731687303715884105728"),
    ];
    for (mantissa, scale, text) in cases {
        assert_eq!(decimal(mantissa, scale).to_string(), text, "{text}");
    }
}

#[test]
fn a_spelling_that_is_not_canonical_is_read_and_written_canonical() {
    for (text, canonical) in [
        ("+5", "5"),
        ("-0", "0"),
        ("+0.0", "0.0"),
        ("-0.000", "0.000"),
        ("+12.50", "12.50"),
    ] {
        let read = Decimal::parse(text).unwrap();
        assert_eq!(read.to_string(), canonical, "{text}");
    }
}

/// The digits as text.
fn digit_text(digits: Vec<u8>) -> String {
    digits
        .into_iter()
        .map(|digit| char::from(b'0' + digit))
        .collect()
}

/// A canonical spelling of a number that fits the mantissa: up to 8 digits before the point
/// and up to 30 after it, so 38 digits at most.
pub fn canonical_text() -> impl Strategy<Value = String> {
    let whole = prop_oneof![
        Just("0".to_owned()),
        (1_u8..=9, prop::collection::vec(0_u8..=9, 0..8))
            .prop_map(|(lead, rest)| format!("{lead}{}", digit_text(rest))),
    ];
    let fraction = prop::option::of(prop::collection::vec(0_u8..=9, 1..=30).prop_map(digit_text));
    (any::<bool>(), whole, fraction).prop_map(|(negative, whole, fraction)| {
        let number = match fraction {
            Some(fraction) => format!("{whole}.{fraction}"),
            None => whole,
        };
        let zero = number.bytes().all(|byte| byte == b'0' || byte == b'.');
        if negative && !zero {
            format!("-{number}")
        } else {
            number
        }
    })
}

/// Whether a number of the grammar can start with this text: an independent reading of the
/// grammar by its parts, not by the bytes one after another.
fn can_start_a_number(text: &str) -> bool {
    let body = text.strip_prefix(['+', '-']).unwrap_or(text);
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let whole_part = |part: &str| digits(part) && (part == "0" || !part.starts_with('0'));
    match body.split_once('.') {
        None => body.is_empty() || whole_part(body),
        Some((whole, fraction)) => !whole.is_empty() && whole_part(whole) && digits(fraction),
    }
}

/// Whether the text is a whole number of the grammar.
fn is_a_number(text: &str) -> bool {
    let body = text.strip_prefix(['+', '-']).unwrap_or(text);
    can_start_a_number(text) && !body.is_empty() && !body.ends_with('.')
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_decimal_is_read_back_from_its_output(mantissa in any::<i128>(), scale in 0_u8..=30) {
        let value = decimal(mantissa, scale);
        prop_assert_eq!(Decimal::parse(&value.to_string()), Ok(value));
    }

    #[test]
    fn a_canonical_spelling_is_written_back_as_read(text in canonical_text()) {
        let value = Decimal::parse(&text);
        prop_assert!(value.is_ok(), "{:?} gave {:?}", text, value);
        prop_assert_eq!(value.unwrap().to_string(), text);
    }

    #[test]
    fn a_plus_sign_and_the_sign_of_zero_are_read_and_not_written(text in canonical_text()) {
        let unsigned = text.strip_prefix('-').unwrap_or(&text).to_owned();
        let read = Decimal::parse(&format!("+{unsigned}")).unwrap();
        prop_assert_eq!(read.to_string(), unsigned.clone());
        let zero = read.mantissa() == 0;
        let negative = Decimal::parse(&format!("-{unsigned}")).unwrap();
        prop_assert_eq!(negative.mantissa(), -read.mantissa());
        if zero {
            prop_assert_eq!(negative.to_string(), unsigned);
        }
    }

    #[test]
    fn reading_agrees_with_the_grammar_read_by_its_parts(
        letters in prop::collection::vec(
            prop::sample::select(vec!['+', '-', '.', '0', '1', '9', ' ', 'x', 'e']),
            0..10,
        ),
    ) {
        let text: String = letters.into_iter().collect();
        let read = Decimal::parse(&text);
        if is_a_number(&text) {
            // The mantissa is the sign and all the digits; the scale is the digits after the
            // point. Ten letters cannot leave the range or the scale limit.
            let digits: String = text.chars().filter(char::is_ascii_digit).collect();
            let magnitude: i128 = digits.parse().unwrap();
            let mantissa = if text.starts_with('-') { -magnitude } else { magnitude };
            let scale = text.split_once('.').map_or(0, |(_, fraction)| fraction.len());
            prop_assert_eq!(read, Ok(decimal(mantissa, u8::try_from(scale).unwrap())));
        } else {
            let at = (0..=text.len())
                .filter(|&end| can_start_a_number(&text[..end]))
                .max()
                .unwrap();
            prop_assert_eq!(read, Err(DecimalError::Syntax { at }), "{:?}", text);
        }
    }
}
