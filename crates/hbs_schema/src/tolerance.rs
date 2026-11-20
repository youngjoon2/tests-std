//! A value with a tolerance (`v +- tol`, design 6.3).

use crate::decimal::Decimal;
use crate::unit::{Dimension, Quantity, QuantityError};

/// A centre and a tolerance around it, as written (`12 V +- 0.5 V`, `12 V +- 5 %`).
///
/// A tolerance of the centre's dimension is absolute; a tolerance of dimension `Ratio`
/// (`%`, `ppm`) and another dimension than the centre's is a ratio of the size of the centre.
/// The fields are public and nothing checks them when a value is built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tolerance {
    pub center: Quantity,
    pub tolerance: Quantity,
}

const ZERO: Decimal = Decimal::constant(0, 0);

impl Tolerance {
    /// The two ends `center - t` and `center + t`, both included, in the unit of the centre:
    /// exact, or an error, never rounded.
    ///
    /// `t` is the tolerance converted to the unit of the centre when the two have one
    /// dimension. Else, for a tolerance of dimension `Ratio`, it is the product of the number
    /// of the centre and the tolerance in its base unit, with its sign turned when the centre
    /// is below zero: a part of the size of the centre, so `-12 V +- 5 %` is `-12.60 V` to
    /// `-11.40 V`. A ratio of a temperature is [`QuantityError::RatioOfTemperature`], and any
    /// other dimension is [`QuantityError::DimensionMismatch`]. The errors of finding `t` come
    /// first; then a tolerance whose number is below zero, or a `t` below zero, is
    /// [`QuantityError::ToleranceBelowZero`]: neither is taken as its absolute value and the
    /// ends are never swapped, so the first end is never above the second. A zero `t` gives
    /// two equal ends.
    pub fn bounds(&self) -> Result<(Quantity, Quantity), QuantityError> {
        let (center, tolerance) = (&self.center, &self.tolerance);
        let amount = if tolerance.unit.dimension == center.unit.dimension {
            tolerance.convert(&center.unit)?.value
        } else if tolerance.unit.dimension == Dimension::Ratio {
            if center.unit.dimension == Dimension::Temperature {
                return Err(QuantityError::RatioOfTemperature);
            }
            let product = center
                .value
                .checked_mul(&tolerance.to_base()?)
                .map_err(QuantityError::Number)?;
            if center.value.mantissa() < 0 {
                ZERO.checked_sub(&product).map_err(QuantityError::Number)?
            } else {
                product
            }
        } else {
            return Err(QuantityError::DimensionMismatch {
                left: center.unit.dimension.clone(),
                right: tolerance.unit.dimension.clone(),
            });
        };
        if tolerance.value.mantissa() < 0 || amount.mantissa() < 0 {
            return Err(QuantityError::ToleranceBelowZero);
        }
        let low = center
            .value
            .checked_sub(&amount)
            .map_err(QuantityError::Number)?;
        let high = center
            .value
            .checked_add(&amount)
            .map_err(QuantityError::Number)?;
        let end = |value| Quantity {
            value,
            unit: center.unit.clone(),
        };
        Ok((end(low), end(high)))
    }
}
