//! Sessions, handle reads and secrets in a plan (contract change P3-C1, ADR 0061 and ADR 0062;
//! `hbs_plan.md`, "P3-C1"): what a session's `start`, an `update` and a handle read bind to,
//! where a secret may come from, and the estimate of a capture's items.
//!
//! The types are the contract's plain data. Package P3-N1 binds them: it adds
//! `PlanNodeKind::StartSession(PlanSessionStart)`, `PlanNodeKind::Update(PlanUpdate)`,
//! `ObservedSource::Handle(HandleRead)` and `PlanValue::Secret(SecretSource)`, the binding
//! findings of `hbs_plan.md` "P3-C1", and gives [`capture_items`] its body. Until then the
//! binder never makes one, a session's `start` is the `start` of a stream that the type does
//! not declare, and [`capture_items`] answers [`SessionPlanError::NotInThisStage`].

use hbs_schema::{Name, Nanos, Quantity};

use crate::node::{PlanValue, PlanWindow, SlotId};

/// `start ROLE.SESSION ... as HANDLE`: a session of the role's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSessionStart {
    pub role: Name,
    /// The session the line starts.
    pub session: Name,
    /// In the order the line writes them, then the declared defaults in declared order.
    pub args: Vec<(Name, PlanValue)>,
    /// The handle the line names.
    pub slot: SlotId,
    /// The windows under the line: from the start's send to its reply (design 6.5).
    pub windows: Vec<PlanWindow>,
}

/// `update HANDLE ARGS`: the arguments a running session changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanUpdate {
    /// The handle, held by a session's `start` at this line.
    pub slot: SlotId,
    /// In the order the line writes them; each is one the session declares in `update`.
    pub args: Vec<(Name, PlanValue)>,
    /// The windows under the line: from the update's send to its reply.
    pub windows: Vec<PlanWindow>,
}

/// A handle read `h.state` or `h.<field>`: a level of the session a handle holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandleRead {
    pub slot: SlotId,
    /// The role and session the handle's `start` names.
    pub role: Name,
    pub session: Name,
    pub field: HandleField,
    /// The session's `poll_period` for a field; `None` for the state, which the engine knows
    /// from the answers and the session's events without reading.
    pub poll_period: Option<Nanos>,
}

/// What a handle read reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandleField {
    /// `h.state`: one of the words of
    /// [`SessionState`](hbs_catalog::session::SessionState); `unknown` is not known.
    State,
    /// `h.<field>`: a field the session declares.
    Field(Name),
}

/// Where the value of a `secret` argument comes from. None of them is a value: the host fills
/// the value in just before the call, and every other place keeps the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecretSource {
    /// `$secret.<name>`: a secret of this PC's store.
    Stored(Name),
    /// `$<name>` of a `let` that read a sensitive reading.
    Sensitive(SlotId),
}

/// Why a rule of this module gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionPlanError {
    /// The stage skeleton of P3-C1: package P3-N1 gives the body and removes this variant.
    NotInThisStage,
}

/// The items a capture of a stream with the highest rate `max_rate` writes while it is held for
/// at least `held` (the estimate of `capture-lines-exceeded`, `hbs_plan.md` "P3-C1"). Skeleton:
/// [`SessionPlanError::NotInThisStage`].
pub fn capture_items(max_rate: &Quantity, held: Nanos) -> Result<u64, SessionPlanError> {
    let _ = (max_rate, held);
    Err(SessionPlanError::NotInThisStage)
}
