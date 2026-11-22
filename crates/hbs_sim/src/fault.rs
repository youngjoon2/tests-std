//! The fault plan of a world (contracts 24 and 44 widened, `hbs_sim.md` section 28): the faults
//! of the stage-3 safety gate that a simulator brings about.
//!
//! A fault is at one call: the `occurrence`-th call of a member (a verb or a reading) of a role
//! that the world gets, counted from 1. Two kinds are the twin's: the world answers that call
//! otherwise than its type and model say ([`FaultKind::Reject`], [`FaultKind::OutOfLimit`]).
//! Three are the host's: the world answers that call as it would without the fault, and the
//! simulator host withholds that answer, writes it late, or ends ([`FaultKind::NoReply`],
//! [`FaultKind::LateReply`], [`FaultKind::Exit`]). A fault changes neither the rules of the
//! twins and of the model nor what the call it is at does to the twin; the world knows no limit,
//! so it does not look at whether a value is outside one.
//!
//! Building a world with a fault plan ([`World::with_faults`](crate::World::with_faults)) is not
//! in this stage: package S3-F1 writes it.

use std::num::NonZeroU32;

use hbs_schema::Name;

/// The faults of one world, each at one call (`hbs_sim.md` 28.2). No two are at the same call:
/// the world does not pick one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaultPlan {
    pub faults: Vec<Fault>,
}

/// One fault and the call it is at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub at: FaultAt,
    pub kind: FaultKind,
}

/// The call a fault is at: the `occurrence`-th call of `member` (a verb or a reading of the
/// role's type) of `role` that the world gets, the first being 1. Every call of
/// [`World::invoke`](crate::World::invoke) that names that role and member counts, whatever
/// its answer, also the calls of a simulator host's `device.safe` entries and of its confirming
/// reads at the end of stdin (`hbs_sim.md` 28.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaultAt {
    pub role: Name,
    pub member: Name,
    pub occurrence: NonZeroU32,
}

/// What happens at the call a fault is at (`hbs_sim.md` 28.4).
///
/// A later contract may add kinds, so a caller outside this crate keeps a wildcard arm:
///
/// ```compile_fail,E0004
/// fn hosts(kind: &hbs_sim::FaultKind) -> bool {
///     match kind {
///         hbs_sim::FaultKind::Reject { .. } | hbs_sim::FaultKind::OutOfLimit { .. } => false,
///         hbs_sim::FaultKind::NoReply
///         | hbs_sim::FaultKind::LateReply
///         | hbs_sim::FaultKind::Exit { .. } => true,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FaultKind {
    /// The twin's share: the twin refuses the call as the device would. The world answers
    /// [`TwinReply::Refused`](crate::TwinReply::Refused) with `detail`, which a host carries as
    /// the device's refusal; the call is not carried out. `detail` is a text for people.
    Reject { detail: String },
    /// The twin's share, at a reading only: the reading answers as it would, except that its
    /// field `field` has the value `value`, read as that field's type by the rules of the
    /// model's texts (`hbs_sim.md` 4.6) and given in the field's unit. The plan's author picks
    /// a value outside a limit; the world knows no limit.
    OutOfLimit { field: Name, value: String },
    /// The host's share: the world answers the call as without the fault, and the host never
    /// writes that answer.
    NoReply,
    /// The host's share: the world answers the call as without the fault, and the host writes
    /// that answer only after it has received the next request, just before it answers that
    /// one: late by an event, not by a time.
    LateReply,
    /// The host's share: the world answers the call as without the fault, and the host writes
    /// no answer and ends with exit code `code`, without the safe plan of the end of stdin.
    Exit { code: u8 },
}
