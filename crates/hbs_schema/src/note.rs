//! Notes that travel with a finding or a result: one value against one limit, and what the
//! other side said.

use crate::name::Name;
use crate::unit::Quantity;

/// One value against one limit.
///
/// The static diagnostic, the run-time refusal and the below-minimum note all use this
/// shape, so all three name the limit and the source of the value the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitNote {
    /// The name of the limit: the path that set it in the DUT profile (`rail.vbat.max`).
    pub limit: String,
    /// The limit kind the type declares (`voltage`).
    pub limit_kind: Name,
    /// The bound of the limit.
    pub bound: Quantity,
    /// The value that was held against it.
    pub got: Quantity,
    /// Where the value came from: `arg:<name>` or `role.reading.field`.
    pub from: String,
}

/// What the other side said, kept as written.
///
/// `kind` is a spelling from the wire or a fixed host word; `text` is a raw excerpt. Nobody
/// downstream reads meaning from either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub kind: String,
    pub text: Option<String>,
}
