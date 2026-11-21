//! The debug model: breakpoints and their resolution against a plan, one position model with
//! four sources, the six manipulations with the replay table and the live table, and the
//! mirror of the run position (design 8 and 11; contract 54).
//!
//! The description document is `docs/interfaces/hbs_debug.md`. The crate reads a runnable plan
//! (`hbs_plan`) and line ids (`hbs_text`) and nothing else: no file, no clock, no engine, no
//! record. What a run reports comes in through this crate's own input vocabulary, which the
//! caller translates from the engine's events (stage 5). Reasons are code spellings only; the
//! layer that shows them holds the words.
//!
//! Stage 3 brings the contract (package S3-C4, row d): the names, the spellings, the data of
//! both tables and the breakpoint set are real. The bodies of [`resolve_breakpoints`],
//! [`reattach`], [`Replay`] and [`Live`] answer [`DebugError::NotInThisStage`] until the
//! implementation package S3-N7 fills them (section 9 of the description document).

/// Declares a fieldless enum of code spellings: the variants in order, `ALL` with every value
/// in that order, and `as_str`. The discriminant of a value is its place in `ALL`; the two
/// tables are laid out by it.
macro_rules! spelled {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident => $spelling:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every value, in declaration order. The place of a value here is its discriminant.
            pub const ALL: &[$name] = &[$($name::$variant,)+];

            /// The code spelling of this value (section 5 of the description document). It is
            /// not a screen text.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $spelling,)+
                }
            }
        }
    };
}

mod breakpoint;
mod error;
mod live;
mod operation;
mod position;
mod replay;
mod table;

pub use breakpoint::{
    BlockHead, Breakpoint, Breakpoints, DebugDocument, HeadOf, LineMapping, NotSettable,
    Resolution, reattach, resolve_breakpoints,
};
pub use error::DebugError;
pub use live::{ControlRequest, GuardToken, Live, LiveInput, RunState, StateReport};
pub use operation::{Operation, Unavailable};
pub use position::{
    Basis, BasisChange, Freshness, Location, Position, PositionClock, PositionSource,
};
pub use replay::{Replay, ReplayOutcome};
pub use table::{
    Arrival, LIVE_TABLE, LiveCell, LiveEntry, LiveState, REPLAY_TABLE, ReplayCell, ReplayEntry,
    ReplayRow, Request, live_cell, replay_cell,
};
