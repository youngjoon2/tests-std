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

mod arguments;
mod condition;
mod error;
mod reply;
mod run;
mod setup;
mod world;

pub use error::SimError;
pub use reply::{TwinReply, TwinValue};
pub use world::{SimRole, World};
