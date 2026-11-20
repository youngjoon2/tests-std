//! IO-free execution core: the guard, the window judging rules, safing and the record lines of a
//! run, as a state machine the host drives (contract 21, engine part).
//!
//! The description document is `docs/interfaces/hbs_engine.md`. [`Engine::new`] fits a runnable
//! plan to the declarations it is given (the registry and the DUT profile); [`Engine::handle`]
//! takes one [`Input`] at a time and answers with the [`Effect`]s the host performs next.
//!
//! The engine has no IO, no clock and no thread. The host feeds [`Input`]s with their time
//! stamps and performs the [`Effect`]s in order. Every device call passes the guard, which reads
//! the declarations of the registry and the DUT profile, not the plan; only the guard makes a
//! [`CheckedCall`], and a refused call makes none.
//!
//! The crate has no fixture module: the cargo feature `fixtures` only switches on the fixtures
//! of the crates below, for the tests (description document, section 12).

mod call;
mod engine;
mod fit;
mod guard;
mod judge;
mod port;
mod run;
mod target;

pub use call::{CallCause, CallKind, CallParts, CallSerial};
pub use engine::{Engine, EngineError};
pub use guard::CheckedCall;
pub use port::{
    CallReply, Effect, ExchangeOutcome, Input, Observed, OpenedRole, Outstanding, RunEnd,
    SafeChannelResult, UnknownCause,
};
pub use target::{RunConfig, RunTarget};
