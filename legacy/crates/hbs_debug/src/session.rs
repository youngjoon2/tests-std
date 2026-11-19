use std::{collections::BTreeMap, ops::Bound, sync::Arc};

use hbs_doc::{Revision, RowId};
use hbs_plan::{CatalogInput, OrderGap, Outcome, Plan, RowKind};

use crate::{
    index::{Index, Placement},
    *,
};

/// One session bound either to an editor snapshot or to a live job's execution copy.
/// The backend type fixes which inputs and breakpoint identities the session accepts.
#[derive(Debug)]
pub struct Session<B = Replay> {
    pub(crate) plan: Arc<Plan>,
    pub(crate) backend: B,
}

/// Plan-replay state; constructed only through Session::start.
#[derive(Debug)]
pub struct Replay {
    revision: Revision,
    freshness: Freshness,
    state: SessionState,
    index: Index,
    cursor: usize,
    breakpoints: Breakpoints,
    stops: BTreeMap<usize, Vec<RowId>>,
}

impl Session {
    /// Unknown classifications and order gaps are valid; inconsistent DTO references are errors.
    pub fn start(
        plan: Arc<Plan>,
        revision: Revision,
        breakpoints: &Breakpoints,
    ) -> Result<Self, InvalidPlan> {
        let index = Index::build(&plan)?;
        let mut session = Self {
            plan,
            backend: Replay {
                revision,
                freshness: Freshness::Current,
                state: SessionState::Paused,
                index,
                cursor: 0,
                breakpoints: Breakpoints::default(),
                stops: BTreeMap::new(),
            },
        };
        session.replace_breakpoints(breakpoints);
        Ok(session)
    }

    pub fn mode(&self) -> Mode {
        Mode::PlanReplay
    }
    pub fn progress_unit(&self) -> ProgressUnit {
        ProgressUnit::Command
    }
    pub fn revision(&self) -> Revision {
        self.backend.revision
    }
    pub fn freshness(&self) -> Freshness {
        self.backend.freshness
    }
    pub fn state(&self) -> SessionState {
        self.backend.state
    }
    pub fn breakpoints(&self) -> &Breakpoints {
        &self.backend.breakpoints
    }

    pub fn position(&self) -> Position<'_> {
        let node = &self.backend.index.nodes[self.backend.cursor];
        let command = match node.location {
            Location::Command { row, .. } => self
                .backend
                .index
                .rows
                .get(&row)
                .map(|entry| &self.plan.rows[entry.row]),
            _ => None,
        };
        Position {
            source: Source::Plan,
            revision: self.backend.revision,
            freshness: self.backend.freshness,
            location: node.location,
            order_basis: &self.plan.order.basis,
            slot: node.slot.map(|index| &self.plan.slots[index]),
            command,
            observations: node.slot.map_or(&[], |index| {
                self.backend.index.slots[index].observations.as_slice()
            }),
            order_incomplete: node.order_incomplete,
        }
    }

    /// Sticky: even returning to the previous input does not revive a stale replay.
    /// Compare the full catalog input, not only its version labels (hbs_plan interface §2).
    pub fn observe_inputs(
        &mut self,
        revision: Revision,
        catalog: Option<&CatalogInput>,
    ) -> Freshness {
        if revision != self.backend.revision || catalog != self.plan.inputs.catalog.as_ref() {
            self.backend.freshness = Freshness::Stale;
        }
        self.backend.freshness
    }

    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable<'_>> {
        if operation == Operation::Pause {
            return Err(Unavailable::NoPauseTarget);
        }
        if self.backend.state == SessionState::Stopped {
            return Err(Unavailable::Stopped);
        }
        if operation == Operation::Stop {
            return Ok(());
        }
        if self.backend.freshness == Freshness::Stale {
            return Err(Unavailable::Stale);
        }
        if self.plan.slots.is_empty() {
            return Err(Unavailable::NothingToWalk { gaps: self.gaps() });
        }
        let node = &self.backend.index.nodes[self.backend.cursor];
        if node.location == Location::PlanEnd {
            return Err(Unavailable::PlanEnd);
        }
        if operation == Operation::StepIn
            && let Some(index) = node.slot
            && matches!(node.location, Location::SlotBoundary(_))
            && let Outcome::Undetermined(issues) = &self.plan.slots[index].action_order.outcome
        {
            return Err(Unavailable::SlotOrderUndetermined {
                slot: self.plan.slots[index].key,
                issues,
            });
        }
        Ok(())
    }

    pub fn execute(&mut self, operation: Operation) -> OperationResult<'_> {
        if self.availability(operation).is_err() {
            // Reborrow after the mutation branch has been ruled out; the same reason is returned.
            return OperationResult {
                source: Source::Plan,
                position: self.position(),
                skipped_slots: Vec::new(),
                outcome: match self.availability(operation) {
                    Err(reason) => OperationOutcome::Unavailable(reason),
                    Ok(()) => unreachable!("availability query is pure"),
                },
            };
        }
        if operation == Operation::Stop {
            self.backend.state = SessionState::Stopped;
            return OperationResult {
                source: Source::Plan,
                position: self.position(),
                outcome: OperationOutcome::Stopped,
                skipped_slots: Vec::new(),
            };
        }
        let node = self.backend.index.nodes[self.backend.cursor];
        let end = self.backend.index.nodes.len() - 1;
        let destination = match (operation, node.location, node.slot) {
            (Operation::Continue, _, _) => end,
            (Operation::StepOver, Location::SlotBoundary(_), Some(slot)) => {
                self.backend.index.slots[slot].next_boundary
            }
            (Operation::StepOut, Location::SlotBoundary(_), Some(slot)) => {
                self.backend.index.slots[slot].next_tc
            }
            (Operation::StepOut, Location::Command { .. }, Some(slot)) => {
                // Command nodes only exist for determined action orders with a slot end.
                match self.backend.index.slots[slot].end {
                    Some(end) => end,
                    None => unreachable!("indexed command has a slot end"),
                }
            }
            _ => self.backend.cursor + 1,
        };
        let hit = self
            .backend
            .stops
            .range((
                Bound::Excluded(self.backend.cursor),
                Bound::Included(destination),
            ))
            .next()
            .map(|(&at, _)| at);
        let previous = self.backend.cursor;
        self.backend.cursor = hit.unwrap_or(destination);
        let hit_breakpoints = hit
            .and_then(|at| self.backend.stops.get(&at))
            .map_or(&[][..], Vec::as_slice);
        let skipped_slots = self
            .backend
            .index
            .blocked
            .range(previous..self.backend.cursor)
            .map(|(_, &slot)| &self.plan.slots[slot])
            .collect();
        OperationResult {
            source: Source::Plan,
            position: self.position(),
            outcome: OperationOutcome::Moved { hit_breakpoints },
            skipped_slots,
        }
    }

    pub fn row(&self, id: RowId) -> Option<ReplayRow<'_>> {
        let entry = self.backend.index.rows.get(&id)?;
        let row = &self.plan.rows[entry.row];
        let disposition = match entry.placement {
            Placement::Gap(index) => RowDisposition::Unplaced {
                gap: &self.gaps()[index],
            },
            Placement::Slot {
                command: Some(node),
                ..
            } => RowDisposition::Command(self.backend.index.nodes[node].location),
            Placement::Slot {
                slot,
                command: None,
            } => {
                let planned_slot = &self.plan.slots[slot];
                match &row.classification.outcome {
                    Outcome::Determined(RowKind::Expect) => RowDisposition::Observation {
                        slot: planned_slot.key,
                    },
                    Outcome::Undetermined(issues) => RowDisposition::ClassificationUndetermined {
                        slot: planned_slot.key,
                        issues,
                    },
                    Outcome::Determined(_) => match &planned_slot.action_order.outcome {
                        Outcome::Undetermined(issues) => RowDisposition::SlotOrderUndetermined {
                            slot: planned_slot.key,
                            issues,
                        },
                        Outcome::Determined(_) => {
                            unreachable!("validated action has a command node")
                        }
                    },
                }
            }
        };
        Some(ReplayRow {
            source: Source::Plan,
            row,
            disposition,
        })
    }

    pub fn rows(&self) -> impl Iterator<Item = ReplayRow<'_>> {
        self.plan.rows.iter().filter_map(|row| self.row(row.id))
    }

    fn target(&self, id: RowId) -> Option<usize> {
        match self.backend.index.rows.get(&id)?.placement {
            Placement::Gap(_) => None,
            Placement::Slot { slot, command } => {
                Some(command.unwrap_or(self.backend.index.slots[slot].boundary))
            }
        }
    }

    fn resolve(&self, row: RowId) -> ResolvedBreakpoint<'_> {
        let resolution = match self
            .backend
            .index
            .rows
            .get(&row)
            .map(|entry| entry.placement)
        {
            None => Resolution::Unresolved(UnresolvedBreakpoint::RowAbsent),
            Some(Placement::Gap(index)) => Resolution::Unresolved(UnresolvedBreakpoint::Unplaced {
                gap: &self.gaps()[index],
            }),
            Some(Placement::Slot {
                command: Some(node),
                ..
            }) => Resolution::Command(self.backend.index.nodes[node].location),
            Some(Placement::Slot {
                slot,
                command: None,
            }) => Resolution::SlotBoundary {
                location: Location::SlotBoundary(self.plan.slots[slot].key),
                reason: if self.backend.index.slots[slot].end.is_none() {
                    CoarseReason::SlotOrderUndetermined
                } else {
                    CoarseReason::Observation
                },
            },
        };
        ResolvedBreakpoint {
            source: Source::Plan,
            row,
            resolution,
        }
    }

    pub fn breakpoint_resolutions(&self) -> impl Iterator<Item = ResolvedBreakpoint<'_>> {
        self.backend
            .breakpoints
            .rows()
            .iter()
            .map(|&row| self.resolve(row))
    }

    /// Atomically adopt the caller's complete set. Unresolved IDs are retained.
    pub fn replace_breakpoints(&mut self, breakpoints: &Breakpoints) {
        self.backend.breakpoints = breakpoints.clone();
        self.backend.stops.clear();
        for &id in breakpoints.rows() {
            if let Some(target) = self.target(id) {
                self.backend.stops.entry(target).or_default().push(id);
            }
        }
    }

    /// Update the persistent caller set and immediately resolve it against this session's plan.
    /// Disabled IDs are also resolved in the return value, but no longer stop replay.
    pub fn set_breakpoint(
        &mut self,
        breakpoints: &mut Breakpoints,
        row: RowId,
        enabled: bool,
    ) -> ResolvedBreakpoint<'_> {
        breakpoints.set(row, enabled);
        self.replace_breakpoints(breakpoints);
        self.resolve(row)
    }
}

impl<B> Session<B> {
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn gaps(&self) -> &[OrderGap] {
        &self.plan.order.gaps
    }
}
