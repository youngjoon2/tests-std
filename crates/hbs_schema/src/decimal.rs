//! The exact decimal number.

use std::cmp::Ordering;
use std::fmt;

/// An exact decimal: `mantissa / 10^scale`.
///
/// The scale is the number of digits after the point and is kept as written, so `12.0` and
/// `12` are two values. `==` and `Hash` mean "same spelling": the same mantissa and the same
/// scale. The numeric comparison is [`Decimal::cmp_value`]. There is no `Ord`, so that an
/// order by spelling cannot be taken for the numeric order:
///
/// ```compile_fail,E0369
/// fn ordered(a: hbs_schema::Decimal, b: hbs_schema::Decimal) -> bool {
///     a < b
/// }
/// ```
///
/// Invariant of every value: `scale <= Decimal::MAX_SCALE`. Zero has no sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Decimal {
    mantissa: i128,
    scale: u8,
}

/// Why a text is not a decimal, or why a calculation has no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecimalError {
    /// The text is not a number. `at` is the byte length of the longest start of the text
    /// that an accepted number can start with.
    Syntax { at: usize },
    /// The number or the result needs more than [`Decimal::MAX_SCALE`] digits after the point.
    TooPrecise,
    /// The mantissa of the result, or a value met on the way to it, does not fit the type.
    Overflow,
    /// No scale up to [`Decimal::MAX_SCALE`] holds the exact result.
    Inexact,
    /// The divisor is zero. This is not [`DecimalError::Inexact`].
    DivisionByZero,
}

impl Decimal {
    /// The most digits after the point.
    pub const MAX_SCALE: u8 = 30;

    /// The decimal `mantissa / 10^scale`. `None` when `scale` is above
    /// [`Decimal::MAX_SCALE`].
    pub fn from_parts(mantissa: i128, scale: u8) -> Option<Decimal> {
        (scale <= Decimal::MAX_SCALE).then_some(Decimal { mantissa, scale })
    }

    /// A value for the constant tables of this crate. A scale above the limit stops the
    /// compilation of the table that names it.
    pub(crate) const fn constant(mantissa: i128, scale: u8) -> Decimal {
        assert!(scale <= Decimal::MAX_SCALE);
        Decimal { mantissa, scale }
    }

    pub fn mantissa(&self) -> i128 {
        self.mantissa
    }

    /// The number of digits after the point.
    pub fn scale(&self) -> u8 {
        self.scale
    }

    /// Reads a decimal number and keeps the number of digits written after the point.
    ///
    /// The text is `[+|-] digits [. digits]` in ASCII digits; the whole part is `0` or starts
    /// with a digit other than `0`. The errors are looked at in this order: the grammar
    /// ([`DecimalError::Syntax`]), more than [`Decimal::MAX_SCALE`] digits after the point
    /// ([`DecimalError::TooPrecise`]), a mantissa outside `i128` ([`DecimalError::Overflow`]).
    pub fn parse(text: &str) -> Result<Decimal, DecimalError> {
        let spelling = Spelling::read(text.as_bytes())?;
        let scale = match u8::try_from(spelling.fraction.len()) {
            Ok(scale) if scale <= Decimal::MAX_SCALE => scale,
            _ => return Err(DecimalError::TooPrecise),
        };
        let mut mantissa: i128 = 0;
        for &byte in spelling.whole.iter().chain(spelling.fraction) {
            let digit = i128::from(byte - b'0');
            let shifted = mantissa.checked_mul(10).ok_or(DecimalError::Overflow)?;
            // A negative number is gathered below zero, so that `i128::MIN` is a value.
            mantissa = if spelling.negative {
                shifted.checked_sub(digit)
            } else {
                shifted.checked_add(digit)
            }
            .ok_or(DecimalError::Overflow)?;
        }
        Ok(Decimal { mantissa, scale })
    }

    /// The numeric order of two decimals, whatever their scales: `12.0` and `12` are equal
    /// here. It is total and has no failure: it never leaves the range of the mantissa type.
    pub fn cmp_value(&self, other: &Decimal) -> Ordering {
        if self.scale <= other.scale {
            cmp_shifted(self.mantissa, other.scale - self.scale, other.mantissa)
        } else {
            cmp_shifted(other.mantissa, self.scale - other.scale, self.mantissa).reverse()
        }
    }

    /// The exact sum, at the larger of the two scales.
    ///
    /// The operand with the smaller scale is first brought to the larger one. When that
    /// value leaves `i128` the answer is [`DecimalError::Overflow`], even if the sum would fit.
    pub fn checked_add(&self, other: &Decimal) -> Result<Decimal, DecimalError> {
        let (left, right, scale) = self.aligned(other)?;
        let mantissa = left.checked_add(right).ok_or(DecimalError::Overflow)?;
        Ok(Decimal { mantissa, scale })
    }

    /// The exact difference, at the larger of the two scales. Overflow as for
    /// [`Decimal::checked_add`].
    pub fn checked_sub(&self, other: &Decimal) -> Result<Decimal, DecimalError> {
        let (left, right, scale) = self.aligned(other)?;
        let mantissa = left.checked_sub(right).ok_or(DecimalError::Overflow)?;
        Ok(Decimal { mantissa, scale })
    }

    /// The exact product, at the sum of the two scales.
    ///
    /// Above [`Decimal::MAX_SCALE`] the zeros at the end of the product are dropped until the
    /// scale is at the limit. When a digit other than zero is met first, the answer is
    /// [`DecimalError::TooPrecise`]. The product of the two mantissas is formed first: when
    /// it leaves `i128` the answer is [`DecimalError::Overflow`], even if dropping zeros
    /// would have brought it back.
    pub fn checked_mul(&self, other: &Decimal) -> Result<Decimal, DecimalError> {
        let mut mantissa = self
            .mantissa
            .checked_mul(other.mantissa)
            .ok_or(DecimalError::Overflow)?;
        let mut scale = self.scale + other.scale;
        while scale > Decimal::MAX_SCALE {
            if mantissa % 10 != 0 {
                return Err(DecimalError::TooPrecise);
            }
            mantissa /= 10;
            scale -= 1;
        }
        Ok(Decimal { mantissa, scale })
    }

    /// The exact quotient, at the smallest scale not below the scale of `self` that holds it.
    ///
    /// [`DecimalError::DivisionByZero`] when `other` is zero, also when `self` is zero.
    /// [`DecimalError::Inexact`] when no scale up to [`Decimal::MAX_SCALE`] holds the
    /// quotient. [`DecimalError::Overflow`] when its mantissa at that scale leaves `i128`; no
    /// value on the way is larger than that mantissa.
    pub fn checked_div(&self, other: &Decimal) -> Result<Decimal, DecimalError> {
        // self / other = |m1| / |m2| * 10^-(s1 - s2), with the sign of the two signs.
        Exact {
            negative: (self.mantissa < 0) != (other.mantissa < 0),
            numerator: [self.mantissa.unsigned_abs(), 1],
            denominator: other.mantissa.unsigned_abs(),
            shift: i32::from(self.scale) - i32::from(other.scale),
        }
        .at_least(self.scale, Decimal::MAX_SCALE)
    }

    /// The two mantissas at the larger of the two scales, and that scale.
    fn aligned(&self, other: &Decimal) -> Result<(i128, i128, u8), DecimalError> {
        let scale = self.scale.max(other.scale);
        let left = raise(self.mantissa, scale - self.scale)?;
        let right = raise(other.mantissa, scale - other.scale)?;
        Ok((left, right, scale))
    }
}

/// The canonical spelling: a `-` before a value below zero, the digits of the mantissa, and,
/// when the scale is above zero, a point before the last `scale` digits, with zeros added in
/// front so that one digit at least stands before the point.
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The magnitude of `i128::MIN` has 39 digits; a scale of 30 needs 31.
        const DIGITS: usize = 39;
        let mut digits = [b'0'; DIGITS];
        let mut magnitude = self.mantissa.unsigned_abs();
        let mut start = DIGITS;
        while magnitude > 0 {
            start -= 1;
            // The remainder is below ten.
            digits[start] = b'0' + (magnitude % 10) as u8;
            magnitude /= 10;
        }
        let scale = usize::from(self.scale);
        // `scale + 1` digits at least: the zeros in front are already in the buffer.
        let start = start.min(DIGITS - scale - 1);
        let text = std::str::from_utf8(&digits[start..]).map_err(|_| fmt::Error)?;
        let (whole, fraction) = text.split_at(text.len() - scale);
        if self.mantissa < 0 {
            f.write_str("-")?;
        }
        f.write_str(whole)?;
        if scale > 0 {
            f.write_str(".")?;
            f.write_str(fraction)?;
        }
        Ok(())
    }
}

/// The parts of a text that follows the grammar of a decimal number.
struct Spelling<'a> {
    negative: bool,
    whole: &'a [u8],
    fraction: &'a [u8],
}

impl<'a> Spelling<'a> {
    /// Splits the text, or gives the length of its longest start that a number can start
    /// with.
    fn read(text: &'a [u8]) -> Result<Spelling<'a>, DecimalError> {
        let (negative, whole_start) = match text.first() {
            Some(b'-') => (true, 1),
            Some(b'+') => (false, 1),
            _ => (false, 0),
        };
        let whole_end = match text.get(whole_start) {
            // A zero is the whole part by itself: no digit may follow it.
            Some(b'0') => whole_start + 1,
            Some(b'1'..=b'9') => digits_end(text, whole_start),
            _ => return Err(DecimalError::Syntax { at: whole_start }),
        };
        let (fraction, end) = match text.get(whole_end) {
            Some(b'.') => {
                let fraction_start = whole_end + 1;
                let fraction_end = digits_end(text, fraction_start);
                if fraction_end == fraction_start {
                    return Err(DecimalError::Syntax { at: fraction_start });
                }
                (&text[fraction_start..fraction_end], fraction_end)
            }
            _ => (&text[whole_end..whole_end], whole_end),
        };
        if end < text.len() {
            return Err(DecimalError::Syntax { at: end });
        }
        Ok(Spelling {
            negative,
            whole: &text[whole_start..whole_end],
            fraction,
        })
    }
}

/// The end of the run of ASCII digits that starts at `start`.
fn digits_end(text: &[u8], start: usize) -> usize {
    let run = text.get(start..).unwrap_or_default();
    start + run.iter().take_while(|byte| byte.is_ascii_digit()).count()
}

/// `mantissa * 10^shift`, or [`DecimalError::Overflow`].
fn raise(mantissa: i128, shift: u8) -> Result<i128, DecimalError> {
    10i128
        .checked_pow(u32::from(shift))
        .and_then(|factor| mantissa.checked_mul(factor))
        .ok_or(DecimalError::Overflow)
}

/// Compares `mantissa * 10^shift` with `other`.
///
/// When the product leaves the range of `i128` it lies beyond every `i128` on the side of
/// its sign, so the sign of `mantissa` is the answer and no wider number is needed.
fn cmp_shifted(mantissa: i128, shift: u8, other: i128) -> Ordering {
    if mantissa == 0 {
        return 0.cmp(&other);
    }
    let shifted = 10i128
        .checked_pow(u32::from(shift))
        .and_then(|factor| mantissa.checked_mul(factor));
    match shifted {
        Some(shifted) => shifted.cmp(&other),
        None => mantissa.cmp(&0),
    }
}

/// An exact rational number, to be written as a decimal at the smallest scale that holds it:
/// the one calculation behind the quotient, the conversion of quantities and their count of
/// nanoseconds.
///
/// The number is `numerator[0] * numerator[1] / denominator * 10^-shift`, with a sign. The
/// scale is found from the factors 2 and 5 of the parts before any product is formed, and
/// every value on the way divides the mantissa of the result: the answer is
/// [`DecimalError::Overflow`] exactly when that mantissa leaves `i128`.
pub(crate) struct Exact {
    pub(crate) negative: bool,
    pub(crate) numerator: [u128; 2],
    pub(crate) denominator: u128,
    pub(crate) shift: i32,
}

impl Exact {
    /// The number at the smallest scale from `min_scale` up that holds it exactly.
    ///
    /// [`DecimalError::DivisionByZero`] when the denominator is zero, whatever the numerator.
    /// [`DecimalError::Inexact`] when that scale is above `max_scale`, or when no scale holds
    /// the number. Zero is zero at `min_scale`.
    pub(crate) fn at_least(self, min_scale: u8, max_scale: u8) -> Result<Decimal, DecimalError> {
        if self.denominator == 0 {
            return Err(DecimalError::DivisionByZero);
        }
        let [first, second] = self.numerator;
        if first == 0 || second == 0 {
            return Ok(Decimal {
                mantissa: 0,
                scale: min_scale,
            });
        }
        // Cancel the common factors, so that numerator and denominator share none.
        let common = gcd(first, self.denominator);
        let (first, denominator) = (first / common, self.denominator / common);
        let common = gcd(second, denominator);
        let (second, denominator) = (second / common, denominator / common);

        // The number is a decimal only when the denominator is a product of twos and fives.
        let below = Powers::of(denominator);
        if below.rest != 1 {
            return Err(DecimalError::Inexact);
        }
        let first = Powers::of(first);
        let second = Powers::of(second);
        let twos = i64::from(first.twos) + i64::from(second.twos) - i64::from(below.twos);
        let fives = i64::from(first.fives) + i64::from(second.fives) - i64::from(below.fives);

        // At scale s the mantissa is the number times 10^s. With p = s - shift it is
        // rest * 2^(twos + p) * 5^(fives + p): an integer from the smallest p that keeps both
        // powers at zero or above.
        let shift = i64::from(self.shift);
        let scale = (shift - twos.min(fives)).max(i64::from(min_scale));
        if scale > i64::from(max_scale) {
            return Err(DecimalError::Inexact);
        }
        let power = scale - shift;
        let magnitude = first
            .rest
            .checked_mul(second.rest)
            .and_then(|rest| rest.checked_mul(power_of(2, twos + power)?))
            .and_then(|rest| rest.checked_mul(power_of(5, fives + power)?))
            .ok_or(DecimalError::Overflow)?;
        let mantissa = if self.negative {
            0i128.checked_sub_unsigned(magnitude)
        } else {
            i128::try_from(magnitude).ok()
        }
        .ok_or(DecimalError::Overflow)?;
        // The scale lies between `min_scale` and `max_scale`.
        let scale = u8::try_from(scale).map_err(|_| DecimalError::Overflow)?;
        Ok(Decimal { mantissa, scale })
    }
}

/// `base^exponent` for an exponent of zero or above; `None` when it leaves `u128`.
fn power_of(base: u128, exponent: i64) -> Option<u128> {
    base.checked_pow(u32::try_from(exponent).ok()?)
}

/// A number other than zero as `rest * 2^twos * 5^fives`, where `rest` has neither factor.
struct Powers {
    rest: u128,
    twos: u32,
    fives: u32,
}

impl Powers {
    fn of(number: u128) -> Powers {
        let twos = number.trailing_zeros();
        let mut rest = number >> twos;
        let mut fives = 0;
        while rest != 0 && rest.is_multiple_of(5) {
            rest /= 5;
            fives += 1;
        }
        Powers { rest, twos, fives }
    }
}

/// The greatest common divisor of two numbers, one of them not zero.
fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}
