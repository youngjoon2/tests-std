//! Twin interpreter, DUT rules and virtual time, without IO (contract 44, pure part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`. [`World::new`] builds one twin
//! per role from its type, checks every name and value that the twins and the DUT simulation
//! model use against the types, starts the state the model names and settles the rules at time
//! 0. [`World::invoke`] calls a verb or a reading of a twin at the current virtual time.
//! [`World::advance`] moves the virtual time and applies, in time order, every rule activation
//! and removal on the way; one advance passes a bounded number of activation times. A call that
//! fails leaves the world as it was.
//!
//! A twin does only what its type file and the DUT simulation model say. Nothing here reads a
//! wall clock, draws a random number or reads a meaning from a name or from an enumeration
//! word. A simulated pass proves the test, the plan and the engine, not a driver.
//!
//! Contract 24 widens the world (description document, section 2.1): [`World::take_events`]
//! and [`World::pending_events`] hand out the events twins produced, oldest first;
//! [`World::next_event_time`] answers the next instant at which something scheduled changes
//! the world; [`World::opened`] is what a simulated open of a role reports. The world does not
//! run the twin and model forms of contract 24 yet: a world given one is refused with
//! [`SimError::NotInThisStage`], so no twin runs with a part left out.

mod arguments;
mod condition;
mod error;
mod event;
mod reply;
mod run;
mod setup;
mod world;

pub use error::SimError;
pub use event::{TwinEvent, TwinOpened};
pub use reply::{TwinReply, TwinValue};
pub use world::{SimRole, World};
