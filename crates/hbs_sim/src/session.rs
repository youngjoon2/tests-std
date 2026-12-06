//! The twin's sessions and aggregate primitives (contract change P3-C1, ADR 0061;
//! `hbs_sim.md`, "P3-C1"): a session of a role starts, ticks on the virtual clock, takes
//! updates, gives its fields, ends by itself or stops; an aggregate reading summarises the
//! events the twin produced over a window.
//!
//! The answers are the contract's plain data. The calls are skeletons in this package: each
//! answers [`SessionError::NotInThisStage`] until package P3-N2 gives the bodies (the hand
//! timeline is `fixtures/s15/session/twin/session.timeline`) and removes the variant.

use hbs_catalog::session::SessionState;
use hbs_schema::{Name, Nanos, Value};

use crate::error::SimError;
use crate::reply::TwinValue;
use crate::world::World;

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
    /// session does not update, or the session's `max_live` is reached. Nothing changed.
    /// `detail` is a text for people in both languages; its wording is not part of the
    /// contract.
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

/// Why a session or aggregate call of a world has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionError {
    /// The stage skeleton of P3-C1: package P3-N2 gives the body and removes this variant.
    NotInThisStage,
    /// What a call of the world answers otherwise ([`World::invoke`]'s errors).
    Sim(SimError),
}

impl World {
    /// Starts the session `session` of the twin of `role` with `args`, at the current virtual
    /// time. Skeleton: [`SessionError::NotInThisStage`].
    pub fn session_start(
        &mut self,
        role: &Name,
        session: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinSessionReply, SessionError> {
        let _ = (role, session, args);
        Err(SessionError::NotInThisStage)
    }

    /// Changes the arguments `args` of a running session. Skeleton.
    pub fn session_update(
        &mut self,
        handle: SessionHandle,
        args: &[(Name, Value)],
    ) -> Result<TwinSessionReply, SessionError> {
        let _ = (handle, args);
        Err(SessionError::NotInThisStage)
    }

    /// The state and fields of a session. It does not move the time. Skeleton.
    pub fn session_read(&self, handle: SessionHandle) -> Result<TwinSessionReply, SessionError> {
        let _ = handle;
        Err(SessionError::NotInThisStage)
    }

    /// Stops a session. A finished session stays finished. Skeleton.
    pub fn session_stop(
        &mut self,
        handle: SessionHandle,
    ) -> Result<TwinSessionReply, SessionError> {
        let _ = handle;
        Err(SessionError::NotInThisStage)
    }

    /// The aggregate reading `reading` of the twin of `role` with `args`, over the events the
    /// twin produced. It does not move the time. Skeleton.
    pub fn aggregate(
        &self,
        role: &Name,
        reading: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinAggregateReply, SessionError> {
        let _ = (role, reading, args);
        Err(SessionError::NotInThisStage)
    }
}
