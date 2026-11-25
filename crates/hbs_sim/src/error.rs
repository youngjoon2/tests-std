//! Why a world cannot be built or cannot go on.

use hbs_schema::{Name, Nanos, QuantityError};

use crate::fault::FaultAt;

/// Why [`World::new`](crate::World::new) refuses its inputs, or why a call of a world has no
/// answer. The description document (section 8) says, for each variant, where it comes from
/// and what the world is after it: a call that answers with an error leaves the world as it
/// was before the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimError {
    /// The model or the call names a role the world does not have.
    UnknownRole(Name),
    /// Two roles given to [`World::new`](crate::World::new) have this name. The world does not
    /// pick one of them.
    DuplicateRole(Name),
    /// The type's twin or the model names, for this role, something its twin or its type does
    /// not have where it is used: a verb, a reading, a field, a state variable, an input, a
    /// parameter, a table, a group, a stream or a limit kind.
    UnknownName { role: Name, name: Name },
    /// A value does not fit the place it is written for or read from: another kind, another
    /// dimension, a unit the unit table does not have, a word outside the declared words, a
    /// text the type of its place does not read, or a comparison the value kind does not take.
    /// `name` is the state variable, input, field, table, argument, limit kind or verb of that
    /// place.
    Mismatch { role: Name, name: Name },
    /// [`World::advance`](crate::World::advance) was asked for a time before the current one.
    TimeBackwards { now: Nanos, to: Nanos },
    /// At this instant the rules do not reach a state that holds: a rule with no delay
    /// switches itself, or another rule, off and on again, or the states of the rules and the
    /// values still change after the most rounds that one instant takes (a bound of the crate).
    Unsettled { at: Nanos },
    /// [`World::advance`](crate::World::advance) would pass more change instants than one
    /// advance passes (a bound of the crate). `at` is the first change instant beyond the
    /// bound. Every instant before it settled, so an advance to a time before `at` is taken.
    TooManyActivations { at: Nanos },
    /// A calculation of exact numbers has no result (a conversion to the unit of a field, the
    /// sum of what drives an input, a comparison).
    Value(QuantityError),
    /// The role's type declares no twin (`twin = "none"`): it cannot be simulated.
    NoTwin(Name),
    /// A call would leave more events waiting to be taken than the world keeps (`limit` is the
    /// bound, a constant of the crate). The call changes nothing: no event is dropped.
    EventOverflow { limit: usize },
    /// Two faults of a fault plan are at this one call
    /// ([`World::with_faults`](crate::World::with_faults), description document 28.7). The
    /// world does not pick one of them.
    DuplicateFault(FaultAt),
    /// A call would leave more answers of the model's answer rules waiting than the world keeps
    /// (`limit` is the bound, a constant of the crate; description document 6.5, package
    /// FX-TWIN). The call changes nothing: no answer is dropped.
    AnswerOverflow { limit: usize },
}
