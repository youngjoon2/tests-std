//! The twin's sessions and aggregate primitives (contract change P3-C1, ADR 0061;
//! `hbs_sim.md`, "P3-C1"): a session of a role starts, ticks on the virtual clock, takes
//! updates, gives its fields, ends by itself or stops; an aggregate reading summarises the
//! events the twin produced over a window.
//!
//! The answers are the contract's plain data. What [`World::new`](crate::World::new) checks of
//! the declarations is in `check`, what the calls and the clock change in `live`, the bounded
//! history and the primitives in `aggregate`. The calls themselves are methods of
//! [`World`](crate::World).

use hbs_catalog::session::SessionState;
use hbs_schema::Nanos;

use crate::error::SimError;
use crate::reply::TwinValue;

pub(crate) mod aggregate;
pub(crate) mod check;
pub(crate) mod live;

/// The most items of one event reading of one role a world keeps for its aggregate readings
/// (`hbs_sim.md`, "P3-C1"). One item more drops the oldest one, and the answers then say how far
/// back they cover ([`TwinBasis::from`]): nothing is counted that the twin no longer holds, and
/// no loss is made up.
///
/// Why a bound: a session produces events for as long as a run goes on, so without one the world
/// would grow without end. Only the event readings that an aggregate of the twin reads are kept,
/// and of each item only its time and the fields those aggregates read.
pub const MAX_AGGREGATE_ITEMS: usize = 65_536;

/// The handle the world gives a started session: 1 for the first start of a world, then the
/// next number. A handle names one session for the world's life; it is never given again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionHandle(pub u32);

/// The answer of a twin session to a start, an update, a read or a stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinSessionReply {
    /// The call was carried out. `values` are the session's fields in declared order, those the
    /// twin knows; a stopped or finished session gives none.
    Done {
        handle: SessionHandle,
        state: SessionState,
        values: Vec<TwinValue>,
    },
    /// The type has no such session, or the twin does not serve it. Nothing changed.
    Unsupported,
    /// The twin refused the call: its arguments do not fit, an update names an argument the
    /// session does not update, the session's `max_live` is reached, or the handle names no
    /// session the call can be carried out on. Nothing changed. `detail` is a text for people in
    /// both languages; its wording is not part of the contract.
    Rejected {
        detail: hbs_schema::language::LocalizedText,
    },
}

/// What an aggregate's answer stands on (the wire's `basis`, contract change P3-C2): the items
/// counted, the items the twin no longer held, and the interval it covered, on the virtual clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwinBasis {
    pub samples: u64,
    /// Always 0 for a twin: when its bounded history dropped items, `from` says how far back it
    /// covers instead (no loss is made up).
    pub lost: u64,
    /// The start of what the twin covers: the latest of the window's start, the world's start
    /// and the instant after the newest item its bounded history dropped.
    pub from: Nanos,
    pub to: Nanos,
}

/// The answer of a twin to an aggregate reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinAggregateReply {
    /// The fields the primitives give, in declared order; a field with no value (the `min` or
    /// `max` of no item) is not listed.
    Done {
        basis: TwinBasis,
        values: Vec<TwinValue>,
    },
    /// The type has no such aggregate reading, or the twin does not serve it.
    Unsupported,
    /// The arguments do not fit what the reading declares. `detail` is in both languages.
    Rejected {
        detail: hbs_schema::language::LocalizedText,
    },
}

/// Why a session or aggregate call of a world has no answer. Nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionError {
    /// What a call of the world answers otherwise ([`World::invoke`](crate::World::invoke)'s
    /// errors).
    Sim(SimError),
}

impl From<SimError> for SessionError {
    fn from(error: SimError) -> Self {
        SessionError::Sim(error)
    }
}
