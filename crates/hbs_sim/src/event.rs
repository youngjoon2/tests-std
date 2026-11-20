//! What a world gives besides the answers of its calls (contract 24): the events its twins
//! produce, and what a simulated open of a role reports.

use hbs_schema::{Name, Nanos, Rating};

use crate::reply::TwinValue;

/// One event a twin produced (description document, section 3.1): an event reading of the
/// role's type, at the virtual instant it was produced, with the fields the producer gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinEvent {
    pub role: Name,
    /// The event reading of the role's type.
    pub reading: Name,
    /// The virtual time at which the twin produced it.
    pub at: Nanos,
    /// The fields the producer gave, in the order the type declares them, each with the
    /// origin the type declares for the reading. A field it does not give is not here.
    pub fields: Vec<TwinValue>,
}

/// What a simulated `device.open` of a role reports (section 2.1): what the twin declares,
/// nothing inferred from its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinOpened {
    /// The capability groups the twin declares (`twin.groups`), in its order.
    pub groups: Vec<Name>,
    /// One channel named `1` for a type with channels, none otherwise.
    pub channels: Vec<String>,
    /// The twin's own ratings (`twin.rating`), in its order.
    pub rating: Vec<Rating>,
}
