//! Ratings and address ranges: two plain shapes several contracts share.

use crate::name::Name;
use crate::unit::Quantity;

/// What a device can take for one limit kind: what an opened endpoint reports, what a twin
/// declares, and what the intersection with a DUT limit takes. The one rating type.
///
/// `min` is `None` when no lower rating is declared; `None` is not zero. The fields are
/// public and nothing checks that `min` and `max` measure what `kind` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rating {
    /// The limit kind the rating is for (`voltage`).
    pub kind: Name,
    pub min: Option<Quantity>,
    pub max: Quantity,
}

/// A run of addresses, both ends included (`first ..= last`): an image segment, a flash
/// region, an image fact. The one address range type.
///
/// `first <= last`; the fields are public and the one who builds a value keeps that.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddressRange {
    pub first: u64,
    pub last: u64,
}
