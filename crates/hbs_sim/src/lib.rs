//! Twin interpreter, DUT rules and virtual time, without IO (contract 44, pure part).
//!
//! The description document is `docs/interfaces/hbs_sim.md`. This is the contract skeleton:
//! the plain types and the clock accessor of a world are real. The three bodies that build a
//! world, move its virtual time and call its twins answer with the stage error until the
//! stage-1 implementation package fills them.
//!
//! A twin does only what its type file and the DUT simulation model say. Nothing here reads a
//! wall clock, draws a random number or reads a meaning from a name or from an enumeration
//! word. A simulated pass proves the test, the plan and the engine, not a driver.

mod error;
mod reply;
mod world;

pub use error::SimError;
pub use reply::{TwinReply, TwinValue};
pub use world::{SimRole, World};
