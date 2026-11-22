//! Twin interpreter, DUT rules and virtual time, without IO (contracts 44 and 24, pure part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`. [`World::new`] builds one twin
//! per role from its type, checks every name and value that the twins and the DUT simulation
//! model use against the types, starts the state the model names and settles the rules at time
//! 0. [`World::invoke`] calls a verb or a reading of a twin at the current virtual time, with
//! the arguments the member declares; a verb may write the twin's tables, produce events and
//! schedule `later` blocks, and a rated argument outside the twin's own rating is refused
//! with its own answer, the device's refusal.
//! [`World::advance`] moves the virtual time and applies, in time order, every block, rule
//! activation and removal on the way; one advance passes a bounded number of change instants.
//! The model's rules and the twins' own rules settle together at every instant, and a rule's
//! `emit`, `put` and `set` apply once, when it becomes active. A call that fails leaves the
//! world as it was.
//!
//! [`World::take_events`] and [`World::pending_events`] hand out the events twins produced,
//! oldest first, from a bounded queue: a call that would leave more is refused. A host knows
//! the subscriptions; the world produces every event whether anyone listens or not.
//! [`World::next_event_time`] answers the next instant at which something scheduled changes
//! the world; [`World::opened`] is what a simulated open of a role reports.
//!
//! A twin does only what its type file and the DUT simulation model say. Nothing here reads a
//! wall clock, draws a random number or reads a meaning from a name or from an enumeration
//! word. A simulated pass proves the test, the plan and the engine, not a driver.
//!
//! Stage 3 widens contracts 24 and 44 with the faults of the safety gate (description document
//! section 28): a [`FaultPlan`] names, per call of a member of a role, a [`FaultKind`].
//! [`World::with_faults`] builds a world that carries a plan out; it is not in this stage
//! ([`SimError::NotInThisStage`], package S3-F1). A world [`World::new`] builds has no fault
//! plan, and nothing it does changes with this widening.

mod arguments;
mod condition;
mod error;
mod event;
mod expr;
mod fault;
mod reply;
mod run;
mod setup;
mod world;

pub use error::SimError;
pub use event::{TwinEvent, TwinOpened};
pub use fault::{Fault, FaultAt, FaultKind, FaultPlan};
pub use reply::{TwinReply, TwinValue};
pub use world::{MAX_ACTIVATIONS, SimRole, World};
