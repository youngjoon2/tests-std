use hbs_doc::{Revision, RowId};
use hbs_plan::{Basis, Issue, OrderGap, PlannedRow, PlannedSlot, SlotKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Plan,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    PlanReplay,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressUnit {
    Command,
    SlotBoundary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    SlotBoundary(SlotKey),
    Command {
        slot: SlotKey,
        row: RowId,
    },
    SlotEnd(SlotKey),
    PlanEnd,
    /// Observed running slot; never a command location.
    RunningSlot(SlotKey),
    /// Original slot tokens and their observation remain in LivePosition::evidence.
    SlotOutsidePlan {
        phase: crate::LivePhase,
    },
    BetweenSlots,
    LiveUnknown,
    JobEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Paused,
    Stopped,
    Running,
    Unknown,
}

/// Borrowed facts prevent copying a slot's rows and evidence at every step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position<'a> {
    pub source: Source,
    pub revision: Revision,
    pub freshness: Freshness,
    pub location: Location,
    pub order_basis: &'a Basis,
    pub slot: Option<&'a PlannedSlot>,
    pub command: Option<&'a PlannedRow>,
    /// Slot observations in file order, NOT an execution order between these rows.
    pub observations: &'a [RowId],
    /// A plan gap covers this position, or a TC with no positions lies just before it.
    /// PlanEnd is incomplete whenever the plan has any gaps.
    pub order_incomplete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Continue,
    StepOver,
    StepIn,
    StepOut,
    Pause,
    Stop,
}

impl Operation {
    pub const ALL: [Self; 6] = [
        Self::Continue,
        Self::StepOver,
        Self::StepIn,
        Self::StepOut,
        Self::Pause,
        Self::Stop,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable<'a> {
    PlanEnd,
    Stale,
    Stopped,
    SlotOrderUndetermined {
        slot: SlotKey,
        issues: &'a [Issue],
    },
    NothingToWalk {
        gaps: &'a [OrderGap],
    },
    /// 진행이 즉시 끝나 멈출 대상이 없다 (ux 7 L203).
    NoPauseTarget,
    Live(crate::LiveUnavailable<'a>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationOutcome<'a> {
    Requested(crate::ControlRequest),
    Moved { hit_breakpoints: &'a [RowId] },
    Stopped,
    Unavailable(Unavailable<'a>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationResult<'a, P = Position<'a>> {
    pub source: Source,
    pub position: P,
    pub outcome: OperationOutcome<'a>,
    /// Unknown-order interiors bypassed by this move, with their original reasons.
    /// Arriving at such a boundary does not yet bypass its interior.
    pub skipped_slots: Vec<&'a PlannedSlot>,
}

/// Caller-owned row breakpoints survive session stop/drop. IDs belong to one Editor lineage.
/// Insertion order is stable; the numeric value of a RowId is never an ordering key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Breakpoints {
    rows: Vec<RowId>,
}

impl Breakpoints {
    pub fn new(rows: impl IntoIterator<Item = RowId>) -> Self {
        let mut seen = std::collections::HashSet::new();
        Self {
            rows: rows.into_iter().filter(|row| seen.insert(*row)).collect(),
        }
    }

    pub fn rows(&self) -> &[RowId] {
        &self.rows
    }

    pub fn set(&mut self, row: RowId, enabled: bool) {
        if enabled {
            if !self.rows.contains(&row) {
                self.rows.push(row);
            }
        } else {
            self.rows.retain(|candidate| *candidate != row);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoarseReason {
    Observation,
    SlotOrderUndetermined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnresolvedBreakpoint<'a> {
    RowAbsent,
    Unplaced { gap: &'a OrderGap },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Command(Location),
    SlotBoundary {
        location: Location,
        reason: CoarseReason,
    },
    Unresolved(UnresolvedBreakpoint<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedBreakpoint<'a> {
    pub source: Source,
    pub row: RowId,
    pub resolution: Resolution<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowDisposition<'a> {
    Command(Location),
    Observation { slot: SlotKey },
    ClassificationUndetermined { slot: SlotKey, issues: &'a [Issue] },
    SlotOrderUndetermined { slot: SlotKey, issues: &'a [Issue] },
    Unplaced { gap: &'a OrderGap },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayRow<'a> {
    pub source: Source,
    pub row: &'a PlannedRow,
    pub disposition: RowDisposition<'a>,
}

/// Malformed public Plan DTOs are rejected, not silently repaired or reclassified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidPlan {
    DuplicateRow(RowId),
    DuplicateSlot(SlotKey),
    SlotOrderMismatch,
    MissingRow(RowId),
    DuplicatePlacement(RowId),
    UnaccountedRow(RowId),
    InvalidActionOrder(SlotKey),
    EmptyUncertainty,
}

impl std::fmt::Display for InvalidPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "inconsistent replay plan: {self:?}")
    }
}

impl std::error::Error for InvalidPlan {}
