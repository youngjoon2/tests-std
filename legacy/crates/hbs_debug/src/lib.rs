//! Pure, synchronous debug sessions: Studio plan replay and observed live control.
//! Replay expresses order; live requests do not simulate execution or advance a clock.
//! See docs/interfaces/hbs_debug.md for the proposed interface 8 contract.

mod index;
mod live;
mod live_model;
mod model;
mod number;
mod session;

pub use live::Live;
pub use live_model::*;
pub use model::*;
pub use number::{InvalidNumber, Number};
pub use session::{Replay, Session};
