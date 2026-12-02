//! The numbers of the calc program (`hbs_catalog.md`, "계산 코드 명령 팩 `calc`", 수와 단위, and
//! DRAFT-2 5.3, 자릿수): the canonical spelling of a result, a quotient and a captured number at
//! twelve significant digits rounded half to even, and the reading of a captured integer.
//!
//! Everything is exact decimal arithmetic on `hbs_schema::Decimal` (an `i128` mantissa and up to
//! `Decimal::MAX_SCALE` digits after the point) and `i128`: no floating point on the way. A result
//! that these cannot hold is [`Failure::Overflow`], never a value near it.

use hbs_schema::Decimal;

use crate::calc::Failure;

/// The significant digits of a quotient and of a captured number (DRAFT-2 5.3).
pub const SIGNIFICANT: usize = 12;

/// The value of `value` in its canonical spelling: the zeros at the end of its fraction dropped,
/// so `3.00` is `3` and `21.50` is `21.5` (zero has no sign in a `Decimal`).
pub fn canonical(value: Decimal) -> Result<Decimal, Failure> {
    let (mut mantissa, mut scale) = (value.mantissa(), value.scale());
    while scale > 0 && mantissa % 10 == 0 {
        mantissa /= 10;
        scale -= 1;
    }
    Decimal::from_parts(mantissa, scale).ok_or(Failure::Overflow)
}

/// `numerator / denominator * 10^shift`, rounded half to even at [`SIGNIFICANT`] digits, in its
/// canonical spelling. A denominator of zero is [`Failure::DivisionByZero`], also over a zero.
pub fn quotient(numerator: Decimal, denominator: Decimal, shift: i32) -> Result<Decimal, Failure> {
    if denominator.mantissa() == 0 {
        return Err(Failure::DivisionByZero);
    }
    if numerator.mantissa() == 0 {
        return Decimal::from_parts(0, 0).ok_or(Failure::Overflow);
    }
    let negative = (numerator.mantissa() < 0) != (denominator.mantissa() < 0);
    let top = numerator.mantissa().unsigned_abs();
    let bottom = denominator.mantissa().unsigned_abs();
    // top / bottom * 10^(scale of the denominator - scale of the numerator + shift).
    let base = i32::from(denominator.scale()) - i32::from(numerator.scale()) + shift;
    let whole = top / bottom;
    let mut rest = top % bottom;
    let mut digits: Vec<u8> = if whole == 0 {
        Vec::new()
    } else {
        whole.to_string().bytes().map(|byte| byte - b'0').collect()
    };
    // The power of ten of the last digit gathered.
    let mut last = 0i32;
    // One digit beyond the kept ones decides the rounding; a remainder after it breaks a tie.
    while digits.len() <= SIGNIFICANT && rest != 0 {
        let (digit, left) = times_ten(rest, bottom);
        rest = left;
        last -= 1;
        if digits.is_empty() && digit == 0 {
            continue;
        }
        digits.push(digit);
    }
    rounded(negative, &digits, last + base, rest != 0)
}

/// `10 * rest` divided by `bottom`: the digit and the remainder, for `rest < bottom` and a
/// `bottom` that is the magnitude of an `i128` (so no sum on the way leaves `u128`).
fn times_ten(rest: u128, bottom: u128) -> (u8, u128) {
    let mut digit = 0u8;
    let mut left = 0u128;
    for _ in 0..10 {
        // left < bottom and rest < bottom, both at most 2^127: the sum is below 2^128.
        left += rest;
        if left >= bottom {
            left -= bottom;
            digit += 1;
        }
    }
    (digit, left)
}

/// The number `digits * 10^last` (digits most significant first, the first not zero, or none for
/// zero; `last` the power of ten of the last one) with the sign, rounded half to even at
/// [`SIGNIFICANT`] digits. `beyond` says that a digit other than zero follows the given ones.
fn rounded(negative: bool, digits: &[u8], last: i32, beyond: bool) -> Result<Decimal, Failure> {
    let mut last = last;
    let mut kept: Vec<u8> = digits.iter().copied().take(SIGNIFICANT).collect();
    if digits.len() > SIGNIFICANT {
        let dropped = &digits[SIGNIFICANT..];
        last += i32::try_from(dropped.len()).map_err(|_| Failure::Overflow)?;
        let next = dropped[0];
        let after = beyond || dropped[1..].iter().any(|digit| *digit != 0);
        let odd = kept.last().is_some_and(|digit| digit % 2 == 1);
        if next > 5 || (next == 5 && (after || odd)) {
            // Carry from the last kept digit; nine nines and a carry are one digit more.
            let mut at = kept.len();
            loop {
                if at == 0 {
                    kept.insert(0, 1);
                    break;
                }
                at -= 1;
                if kept[at] == 9 {
                    kept[at] = 0;
                } else {
                    kept[at] += 1;
                    break;
                }
            }
            if kept.len() > SIGNIFICANT {
                kept.pop();
                last += 1;
            }
        }
    }
    let mut mantissa: i128 = 0;
    for digit in &kept {
        mantissa = mantissa
            .checked_mul(10)
            .and_then(|value| value.checked_add(i128::from(*digit)))
            .ok_or(Failure::Overflow)?;
    }
    while mantissa != 0 && mantissa % 10 == 0 {
        mantissa /= 10;
        last += 1;
    }
    if mantissa == 0 {
        return Decimal::from_parts(0, 0).ok_or(Failure::Overflow);
    }
    if negative {
        mantissa = -mantissa;
    }
    if last >= 0 {
        let factor = 10i128
            .checked_pow(u32::try_from(last).map_err(|_| Failure::Overflow)?)
            .ok_or(Failure::Overflow)?;
        let mantissa = mantissa.checked_mul(factor).ok_or(Failure::Overflow)?;
        return Decimal::from_parts(mantissa, 0).ok_or(Failure::Overflow);
    }
    // More digits after the point than a decimal holds: the number is too small to hold.
    let scale = u8::try_from(-last).map_err(|_| Failure::Overflow)?;
    Decimal::from_parts(mantissa, scale).ok_or(Failure::Overflow)
}

/// A captured number (`calc.capture_number`): `[+|-] digits [. digits]` in ASCII digits, zeros in
/// front taken (a device wrote it), anything else [`Failure::NotANumber`]. Rounded half to even
/// at [`SIGNIFICANT`] digits, in its canonical spelling.
pub fn read_number(text: &str) -> Result<Decimal, Failure> {
    let bytes = text.as_bytes();
    let (negative, rest) = match bytes.first() {
        Some(b'-') => (true, &bytes[1..]),
        Some(b'+') => (false, &bytes[1..]),
        _ => (false, bytes),
    };
    let whole_end = rest
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(rest.len());
    let (whole, after) = rest.split_at(whole_end);
    if whole.is_empty() {
        return Err(Failure::NotANumber);
    }
    let fraction = match after.split_first() {
        None => &after[..0],
        Some((&b'.', fraction))
            if !fraction.is_empty() && fraction.iter().all(u8::is_ascii_digit) =>
        {
            fraction
        }
        Some(_) => return Err(Failure::NotANumber),
    };
    let digits: Vec<u8> = whole
        .iter()
        .chain(fraction)
        .map(|byte| byte - b'0')
        .skip_while(|digit| *digit == 0)
        .collect();
    let last = -i32::try_from(fraction.len()).map_err(|_| Failure::Overflow)?;
    rounded(negative, &digits, last, false)
}

/// The base of a captured integer (`calc.capture_int`, the argument `base`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// `[+|-] digits` in ASCII decimal digits.
    Decimal,
    /// `[0x|0X] digits` in hexadecimal digits of either case.
    Hex,
}

/// A captured integer in `base`, zeros in front taken; anything else is
/// [`Failure::NotANumber`], an integer beyond `i128` [`Failure::Overflow`].
pub fn read_int(text: &str, base: Base) -> Result<i128, Failure> {
    let bytes = text.as_bytes();
    let (negative, digits, radix) = match base {
        Base::Decimal => match bytes.first() {
            Some(b'-') => (true, &bytes[1..], 10),
            Some(b'+') => (false, &bytes[1..], 10),
            _ => (false, bytes, 10),
        },
        Base::Hex => match bytes {
            [b'0', b'x' | b'X', rest @ ..] => (false, rest, 16),
            _ => (false, bytes, 16),
        },
    };
    if digits.is_empty() {
        return Err(Failure::NotANumber);
    }
    let mut value: i128 = 0;
    for byte in digits {
        let digit = char::from(*byte)
            .to_digit(radix)
            .ok_or(Failure::NotANumber)?;
        let shifted = value
            .checked_mul(i128::from(radix))
            .ok_or(Failure::Overflow)?;
        // A negative number is gathered below zero, so that `i128::MIN` is a value.
        value = if negative {
            shifted.checked_sub(i128::from(digit))
        } else {
            shifted.checked_add(i128::from(digit))
        }
        .ok_or(Failure::Overflow)?;
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    //! The numbers by hand. Each case names the slip it catches.
    use super::*;

    fn number(text: &str) -> Decimal {
        Decimal::parse(text).unwrap()
    }

    fn spelled(result: Result<Decimal, Failure>) -> String {
        result.unwrap().to_string()
    }

    /// The canonical spelling drops the zeros of the fraction only. Slips: `3.00` kept, a zero
    /// of the whole part dropped (`300` as `3`), `0.0` left as `0.0`.
    #[test]
    fn the_canonical_spelling_drops_the_zeros_of_the_fraction() {
        assert_eq!(spelled(canonical(number("3.00"))), "3");
        assert_eq!(spelled(canonical(number("21.50"))), "21.5");
        assert_eq!(spelled(canonical(number("300"))), "300");
        assert_eq!(spelled(canonical(number("0.0"))), "0");
        assert_eq!(spelled(canonical(number("-0.500"))), "-0.5");
    }

    /// Twelve significant digits, rounded half to even, by hand: 1/3, 2/3 (rounds up), a whole
    /// part, a tie that stays (…2.5 to …2), a tie that rounds up (…3.5 to …4), a tie broken by a
    /// remainder, a carry through nines into one more digit. Slips: thirteen digits or eleven,
    /// half up for every tie, half down, the remainder after the tie digit ignored, the carry
    /// lost.
    #[test]
    fn a_quotient_has_twelve_significant_digits_rounded_half_to_even() {
        assert_eq!(
            spelled(quotient(number("1"), number("3"), 0)),
            "0.333333333333"
        );
        assert_eq!(
            spelled(quotient(number("2"), number("3"), 0)),
            "0.666666666667"
        );
        assert_eq!(
            spelled(quotient(number("1"), number("3"), 2)),
            "33.3333333333"
        );
        assert_eq!(
            spelled(quotient(number("1234567890125"), number("10"), 0)),
            "123456789012"
        );
        assert_eq!(
            spelled(quotient(number("1234567890135"), number("10"), 0)),
            "123456789014"
        );
        assert_eq!(
            spelled(quotient(number("12345678901250001"), number("10000"), 0)),
            "1234567890130"
        );
        assert_eq!(
            spelled(quotient(number("9999999999995"), number("1"), -1)),
            "1000000000000"
        );
        assert_eq!(spelled(quotient(number("-1"), number("8"), 0)), "-0.125");
        assert_eq!(spelled(quotient(number("5"), number("0.002"), 0)), "2500");
        assert_eq!(spelled(quotient(number("0"), number("7"), 0)), "0");
    }

    /// A quotient by zero is its own failure, also zero by zero. Slip: zero, or the numerator,
    /// taken for the answer.
    #[test]
    fn a_division_by_zero_is_its_own_failure() {
        assert_eq!(
            quotient(number("1"), number("0"), 2),
            Err(Failure::DivisionByZero)
        );
        assert_eq!(
            quotient(number("0"), number("0.000"), 0),
            Err(Failure::DivisionByZero)
        );
    }

    /// A quotient a decimal cannot hold overflows: too large for the mantissa, too small for the
    /// scale. Slips: a wrapped mantissa, a value rounded to zero.
    #[test]
    fn a_quotient_a_decimal_cannot_hold_overflows() {
        let large = Decimal::from_parts(i128::MAX, 0).unwrap();
        assert_eq!(quotient(large, number("0.001"), 0), Err(Failure::Overflow));
        let small = Decimal::from_parts(1, 30).unwrap();
        assert_eq!(quotient(small, number("1000"), 0), Err(Failure::Overflow));
        // The extreme magnitudes still divide: no sum on the way leaves u128.
        let most = Decimal::from_parts(i128::MIN, 0).unwrap();
        let near = Decimal::from_parts(i128::MAX, 0).unwrap();
        assert_eq!(spelled(quotient(near, most, 0)), "-1");
    }

    /// A captured number: zeros in front taken, a sign, the fraction's zeros dropped, rounded
    /// at twelve digits; anything else is not a number; too long a number overflows. Slips: a
    /// leading zero refused (`Decimal::parse` alone), `1.2.3` or `.5` or `5.` taken, the digits
    /// beyond twelve kept or cut without rounding, `-0` spelled.
    #[test]
    fn a_captured_number_is_read_with_zeros_in_front_and_rounded() {
        assert_eq!(spelled(read_number("11900")), "11900");
        assert_eq!(spelled(read_number("21.50")), "21.5");
        assert_eq!(spelled(read_number("0042")), "42");
        assert_eq!(spelled(read_number("+007.250")), "7.25");
        assert_eq!(spelled(read_number("-0.000")), "0");
        assert_eq!(spelled(read_number("0.1234567890125")), "0.123456789012");
        assert_eq!(spelled(read_number("98765432109876")), "98765432109900");
        for text in [
            "1.2.3", ".5", "5.", "", "-", "1e3", " 1", "1 ", "0x10", "١٢",
        ] {
            assert_eq!(read_number(text), Err(Failure::NotANumber), "{text}");
        }
        assert_eq!(
            read_number(&"9".repeat(45)),
            Err(Failure::Overflow),
            "beyond i128 after rounding"
        );
        assert_eq!(
            read_number(&format!("0.{}1", "0".repeat(31))),
            Err(Failure::Overflow),
            "more digits after the point than a decimal holds"
        );
    }

    /// A captured integer: decimal with a sign, hexadecimal with or without `0x` in either case,
    /// zeros in front taken; no digits or a stranger is not a number; beyond `i128` overflows;
    /// the least `i128` is a value. Slips: a sign taken in hexadecimal, `0x` alone taken as zero,
    /// a wrapped value, the least value refused.
    #[test]
    fn a_captured_integer_is_read_in_its_base() {
        assert_eq!(read_int("0042", Base::Decimal), Ok(42));
        assert_eq!(read_int("-17", Base::Decimal), Ok(-17));
        assert_eq!(read_int("0x1F", Base::Hex), Ok(31));
        assert_eq!(read_int("0Xff", Base::Hex), Ok(255));
        assert_eq!(read_int("ff", Base::Hex), Ok(255));
        assert_eq!(
            read_int("-170141183460469231731687303715884105728", Base::Decimal),
            Ok(i128::MIN)
        );
        for (text, base) in [
            ("", Base::Decimal),
            ("-", Base::Decimal),
            ("12a", Base::Decimal),
            ("0x", Base::Hex),
            ("-1", Base::Hex),
            ("0xg", Base::Hex),
            ("1.5", Base::Decimal),
        ] {
            assert_eq!(read_int(text, base), Err(Failure::NotANumber), "{text}");
        }
        assert_eq!(
            read_int("170141183460469231731687303715884105728", Base::Decimal),
            Err(Failure::Overflow)
        );
        assert_eq!(
            read_int(&format!("0x8{}", "0".repeat(31)), Base::Hex),
            Err(Failure::Overflow)
        );
    }
}
