//! The slot of a step in a plan (contract change SLOT-C, ADR 0067; `hbs_plan.md`, "SLOT-C"):
//! the length and the planned anchor of a step's `slot W`, the lines under it, an ordered
//! expectation (`then`) with the key it watches, and an end read (`expect C at end`).
//!
//! The types are the contract's plain data (contract 25: fixtures write them as literals and
//! consumers match them). Package SLOT-N1 binds them (`PlanStep::slot`, the window entry of an
//! ordered expectation, the findings of `hbs_plan.md` "SLOT-C") and gives [`observed_key`] its
//! body; until then the binder never makes one and [`observed_key`] answers
//! [`StepSlotError::NotInThisStage`].

use hbs_schema::{Name, StepRef};

use crate::node::{Observation, ObservedReading, Observer, PlanLet, PlanValue};
use crate::plan::SourceMap;

/// `slot W` and the lines under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepSlot {
    /// The `slot` line.
    pub source: SourceMap,
    /// `W` as written: a duration above zero, or a name the run fills in with one.
    pub length: PlanValue,
    pub anchor: PlannedAnchor,
    /// The lines under the `slot` line, in line order.
    pub entries: Vec<SlotEntry>,
}

/// Where the plan places the start of a slot (design 6.5). The run may start it later: after
/// an overran slot, an end read or a pause it takes the instant it reached (`hbs_engine.md`
/// "SLOT-C"); the plan does not know that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlannedAnchor {
    /// The instant the slot's observers are prepared: the first slot of a chain.
    Start,
    /// The nominal end of the previous sibling step's slot in the same body (the grid).
    Grid,
}

/// One line under a `slot` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotEntry {
    /// `expect`, `always`, `never` (with `for D`), judged over [S, S + W].
    Observer(Observer),
    /// An event `expect` and its `then` lines.
    Ordered(OrderedExpect),
    /// `expect C at end`: one read at S + W.
    EndRead(EndRead),
    /// `let NAME = SOURCE`: the first value in [S, S + W] named.
    Let(PlanLet),
}

/// An event `expect` line and its `then` lines (design 6.5): the k-th line is judged on the
/// k-th event of `key` in the window (assumption A2 of `scenario-csv.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderedExpect {
    pub key: ObservedKey,
    /// The head line first, then the `then` lines in line order. Every one is an
    /// [`ObserveMode::Expect`](crate::ObserveMode::Expect) of an event, without a hold.
    pub lines: Vec<Observer>,
}

/// `expect C at end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndRead {
    pub step: StepRef,
    pub source: SourceMap,
    /// A level reading and its test.
    pub observation: Observation,
}

/// What an ordered expectation watches: the role, the reading and the values of the filter
/// arguments its type declares, in the reading's declared order. Two keys are the same when
/// these are; a filter value is compared as the value it is (`0x100` is `256`), and a name the
/// run fills in is the same only as itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedKey {
    pub role: Name,
    pub reading: Name,
    pub filters: Vec<(Name, PlanValue)>,
}

/// Why a slot rule of this module gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepSlotError {
    /// The stage skeleton of SLOT-C: package SLOT-N1 gives the body and removes this variant.
    NotInThisStage,
}

/// The key `reading` watches, for an event reading. Skeleton: [`StepSlotError::NotInThisStage`].
pub fn observed_key(reading: &ObservedReading) -> Result<ObservedKey, StepSlotError> {
    let _ = reading;
    Err(StepSlotError::NotInThisStage)
}
