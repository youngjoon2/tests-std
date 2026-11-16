use std::{collections::BTreeMap, ops::Bound, sync::Arc};

use hbs_doc::{Revision, RowId};
use hbs_plan::{CatalogInput, OrderGap, Outcome, Plan, RowKind};

use crate::{
    index::{Index, Placement},
    *,
};

/// A paused replay bound to one document lineage/revision and the exact plan catalog input.
#[derive(Debug)]
pub struct Session {
    plan: Arc<Plan>,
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
            revision,
            freshness: Freshness::Current,
            state: SessionState::Paused,
            index,
            cursor: 0,
            breakpoints: Breakpoints::default(),
            stops: BTreeMap::new(),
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
        self.revision
    }
    pub fn freshness(&self) -> Freshness {
        self.freshness
    }
    pub fn state(&self) -> SessionState {
        self.state
    }
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
    pub fn gaps(&self) -> &[OrderGap] {
        &self.plan.order.gaps
    }
    pub fn breakpoints(&self) -> &Breakpoints {
        &self.breakpoints
    }

    pub fn position(&self) -> Position<'_> {
        let node = &self.index.nodes[self.cursor];
        let command = match node.location {
            Location::Command { row, .. } => self
                .index
                .rows
                .get(&row)
                .map(|entry| &self.plan.rows[entry.row]),
            _ => None,
        };
        Position {
            source: Source::Plan,
            revision: self.revision,
            freshness: self.freshness,
            location: node.location,
            order_basis: &self.plan.order.basis,
            slot: node.slot.map(|index| &self.plan.slots[index]),
            command,
            observations: node
                .slot
                .map_or(&[], |index| self.index.slots[index].observations.as_slice()),
            order_incomplete: node.slot.map_or(!self.gaps().is_empty(), |index| {
                self.index.slots[index].incomplete
            }),
        }
    }

    /// Sticky: even returning to the previous input does not revive a stale replay.
    /// Compare the full catalog input, not only its version labels (hbs_plan interface §2).
    pub fn observe_inputs(
        &mut self,
        revision: Revision,
        catalog: Option<&CatalogInput>,
    ) -> Freshness {
        if revision != self.revision || catalog != self.plan.inputs.catalog.as_ref() {
            self.freshness = Freshness::Stale;
        }
        self.freshness
    }

    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable<'_>> {
        if operation == Operation::Pause {
            return Err(Unavailable::NoPauseTarget);
        }
        if self.state == SessionState::Stopped {
            return Err(Unavailable::Stopped);
        }
        if operation == Operation::Stop {
            return Ok(());
        }
        if self.freshness == Freshness::Stale {
            return Err(Unavailable::Stale);
        }
        if self.plan.slots.is_empty() {
            return Err(Unavailable::NothingToWalk { gaps: self.gaps() });
        }
        let node = &self.index.nodes[self.cursor];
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
            self.state = SessionState::Stopped;
            return OperationResult {
                source: Source::Plan,
                position: self.position(),
                outcome: OperationOutcome::Stopped,
                skipped_slots: Vec::new(),
            };
        }
        let node = self.index.nodes[self.cursor];
        let end = self.index.nodes.len() - 1;
        let destination = match (operation, node.location, node.slot) {
            (Operation::Continue, _, _) => end,
            (Operation::StepOver, Location::SlotBoundary(_), Some(slot)) => {
                self.index.slots[slot].next_boundary
            }
            (Operation::StepOut, Location::SlotBoundary(_), Some(slot)) => {
                self.index.slots[slot].next_tc
            }
            (Operation::StepOut, Location::Command { .. }, Some(slot)) => {
                // Command nodes only exist for determined action orders with a slot end.
                match self.index.slots[slot].end {
                    Some(end) => end,
                    None => unreachable!("indexed command has a slot end"),
                }
            }
            _ => self.cursor + 1,
        };
        let hit = self
            .stops
            .range((Bound::Excluded(self.cursor), Bound::Included(destination)))
            .next()
            .map(|(&at, _)| at);
        let previous = self.cursor;
        self.cursor = hit.unwrap_or(destination);
        let hit_breakpoints = hit
            .and_then(|at| self.stops.get(&at))
            .map_or(&[][..], Vec::as_slice);
        let skipped_slots = self
            .index
            .blocked
            .range(previous..self.cursor)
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
        let entry = self.index.rows.get(&id)?;
        let row = &self.plan.rows[entry.row];
        let disposition = match entry.placement {
            Placement::Gap(index) => RowDisposition::Unplaced {
                gap: &self.gaps()[index],
            },
            Placement::Slot {
                command: Some(node),
                ..
            } => RowDisposition::Command(self.index.nodes[node].location),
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
        match self.index.rows.get(&id)?.placement {
            Placement::Gap(_) => None,
            Placement::Slot { slot, command } => {
                Some(command.unwrap_or(self.index.slots[slot].boundary))
            }
        }
    }

    fn resolve(&self, row: RowId) -> ResolvedBreakpoint<'_> {
        let resolution = match self.index.rows.get(&row).map(|entry| entry.placement) {
            None => Resolution::Unresolved(UnresolvedBreakpoint::RowAbsent),
            Some(Placement::Gap(index)) => Resolution::Unresolved(UnresolvedBreakpoint::Unplaced {
                gap: &self.gaps()[index],
            }),
            Some(Placement::Slot {
                command: Some(node),
                ..
            }) => Resolution::Command(self.index.nodes[node].location),
            Some(Placement::Slot {
                slot,
                command: None,
            }) => Resolution::SlotBoundary {
                location: Location::SlotBoundary(self.plan.slots[slot].key),
                reason: if self.index.slots[slot].end.is_none() {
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
        self.breakpoints.rows().iter().map(|&row| self.resolve(row))
    }

    /// Atomically adopt the caller's complete set. Unresolved IDs are retained.
    pub fn replace_breakpoints(&mut self, breakpoints: &Breakpoints) {
        self.breakpoints = breakpoints.clone();
        self.stops.clear();
        for &id in breakpoints.rows() {
            if let Some(target) = self.target(id) {
                self.stops.entry(target).or_default().push(id);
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
