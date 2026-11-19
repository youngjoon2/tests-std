//! The exact decimal number.

use std::cmp::Ordering;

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
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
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
    pub fn parse(_text: &str) -> Result<Decimal, DecimalError> {
        Err(DecimalError::NotInThisStage)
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
    pub fn checked_add(&self, _other: &Decimal) -> Result<Decimal, DecimalError> {
        Err(DecimalError::NotInThisStage)
    }

    /// The exact difference, at the larger of the two scales.
    pub fn checked_sub(&self, _other: &Decimal) -> Result<Decimal, DecimalError> {
        Err(DecimalError::NotInThisStage)
    }

    /// The exact product, at the sum of the two scales.
    pub fn checked_mul(&self, _other: &Decimal) -> Result<Decimal, DecimalError> {
        Err(DecimalError::NotInThisStage)
    }

    /// The exact quotient, at the smallest scale not below the scale of `self` that holds it.
    /// [`DecimalError::DivisionByZero`] when `other` is zero.
    pub fn checked_div(&self, _other: &Decimal) -> Result<Decimal, DecimalError> {
        Err(DecimalError::NotInThisStage)
    }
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
