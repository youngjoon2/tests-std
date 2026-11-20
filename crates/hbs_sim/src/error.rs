//! Why a world cannot be built or cannot go on.

use hbs_schema::{Name, Nanos, QuantityError};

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
    /// not have where it is used: a verb, a reading, a field, a state variable, an input or a
    /// parameter.
    UnknownName { role: Name, name: Name },
    /// A value does not fit the place it is written for or read from: another kind, another
    /// dimension, a unit the unit table does not have, a word outside the declared words, or a
    /// comparison the value kind does not take. `name` is the state variable, input or field
    /// of that place.
    Mismatch { role: Name, name: Name },
    /// [`World::advance`](crate::World::advance) was asked for a time before the current one.
    TimeBackwards { now: Nanos, to: Nanos },
    /// At this instant the rules do not reach a state that holds: a rule with no delay
    /// switches itself, or another rule, off and on again, or the states of the rules still
    /// change after the most rounds that one instant takes (a bound of the crate).
    Unsettled { at: Nanos },
    /// [`World::advance`](crate::World::advance) would pass more activation times than one
    /// advance passes (a bound of the crate). `at` is the first activation time beyond the
    /// bound. Every activation time before it settled, so an advance to a time before `at` is
    /// taken.
    TooManyActivations { at: Nanos },
    /// A calculation of exact numbers has no result (a conversion to the unit of a field, the
    /// sum of what drives an input, a comparison).
    Value(QuantityError),
    /// The role's type declares no twin (`twin = "none"`, contract 24): it cannot be
    /// simulated.
    NoTwin(Name),
    /// A call would leave more events waiting to be taken than the world keeps (contract 24;
    /// `limit` is the bound, a constant of the crate). The call changes nothing: no event is
    /// dropped.
    EventOverflow { limit: usize },
    /// The world was given a form of contract 24 that it does not run yet, or a function of
    /// contract 24 was called whose body is not written yet (description document, section
    /// 2.1): a twin's table, declared group or stream, rating or rule; a verb entry with
    /// `put`, `emit` or `later`; a twin entry for a reading with parameters or for a member
    /// with a parameter of a value type of contract 22; a model effect `emit` or `put`; a
    /// model condition with reading arguments; [`World::opened`](crate::World::opened). No
    /// twin runs with a part left out. The wave package of this crate removes it (S2-C plan
    /// C-1, W-2).
    NotInThisStage,
}
