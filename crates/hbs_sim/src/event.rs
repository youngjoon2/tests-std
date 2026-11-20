//! What a world gives besides the answers of its calls (contract 24): the events its twins
//! produce, and what a simulated open of a role reports.

use std::collections::VecDeque;

use hbs_schema::{Name, Nanos, Rating};

use crate::reply::TwinValue;

/// The most events a world keeps waiting to be taken (description document, section 3.1).
/// A call (`World::new`, `invoke`, `advance`) that would leave more is refused as a whole with
/// `EventOverflow { limit }`, and the world is as it was: no event is dropped behind the
/// caller's back.
///
/// Why a bound: a world keeps every event until a host takes it, and a model can produce
/// events at every change instant of an advance, so without a bound a host that does not take
/// them would let the world grow without end.
///
/// Why 65 536: the host takes the events after every call and every change instant (contract
/// 29e), so the bound only has to be above what one call produces. The example model produces
/// at most three events at one instant (a frame, a line and a trip, table 13.11 of the
/// description document), and one advance passes at most `MAX_ACTIVATIONS` (10 000) change
/// instants, so even an advance over the whole bound produces at most 30 000 events of that
/// model. A world holding 65 536 events of a few fields holds a few megabytes.
pub(crate) const MAX_PENDING_EVENTS: usize = 65_536;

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

/// Puts an event at the end of the queue. Once the queue holds one event more than
/// [`MAX_PENDING_EVENTS`], the call that produces it is refused when it ends and the queue is
/// put back as it was before the call; so the events after that one are not kept, and the
/// work of such a call does not grow the queue without end.
pub(crate) fn push_event(queue: &mut VecDeque<TwinEvent>, event: TwinEvent) {
    if queue.len() <= MAX_PENDING_EVENTS {
        queue.push_back(event);
    }
}
