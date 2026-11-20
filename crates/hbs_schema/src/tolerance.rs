//! A value with a tolerance (`v +- tol`, design 6.3).

use crate::unit::{Quantity, QuantityError};

/// A centre and a tolerance around it, as written (`12 V +- 0.5 V`, `12 V +- 5 %`).
///
/// A tolerance of the centre's dimension is absolute; a tolerance of dimension `Ratio`
/// (`%`, `ppm`) and another dimension than the centre's is a ratio of the centre. The fields
/// are public and nothing checks them when a value is built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tolerance {
    pub center: Quantity,
    pub tolerance: Quantity,
}

impl Tolerance {
    /// The two ends `center - t` and `center + t`, both included, in the unit of the centre:
    /// exact, or an error, never rounded.
    ///
    /// Stage stub (plan C-1): `Err(QuantityError::NotInThisStage)`.
    pub fn bounds(&self) -> Result<(Quantity, Quantity), QuantityError> {
        Err(QuantityError::NotInThisStage)
    }
}
