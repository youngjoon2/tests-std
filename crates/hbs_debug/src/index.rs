use std::collections::{BTreeMap, HashMap, HashSet};

use hbs_doc::RowId;
use hbs_plan::{Outcome, Plan, Reason, RowKind};

use crate::{InvalidPlan, Location};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Placement {
    Slot { slot: usize, command: Option<usize> },
    Gap(usize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RowEntry {
    pub row: usize,
    pub placement: Placement,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Node {
    pub location: Location,
    pub slot: Option<usize>,
}

#[derive(Debug, Default)]
pub(crate) struct SlotIndex {
    pub boundary: usize,
    pub end: Option<usize>,
    pub next_boundary: usize,
    pub next_tc: usize,
    pub observations: Vec<RowId>,
    pub incomplete: bool,
}

#[derive(Debug)]
pub(crate) struct Index {
    pub nodes: Vec<Node>,
    pub rows: HashMap<RowId, RowEntry>,
    pub slots: Vec<SlotIndex>,
    pub blocked: BTreeMap<usize, usize>,
}

impl Index {
    pub fn build(plan: &Plan) -> Result<Self, InvalidPlan> {
        let mut row_indices = HashMap::new();
        for (index, row) in plan.rows.iter().enumerate() {
            if row_indices.insert(row.id, index).is_some() {
                return Err(InvalidPlan::DuplicateRow(row.id));
            }
            if matches!(&row.classification.outcome, Outcome::Undetermined(issues) if issues.is_empty())
            {
                return Err(InvalidPlan::EmptyUncertainty);
            }
        }
        let mut slot_indices = BTreeMap::new();
        for (index, slot) in plan.slots.iter().enumerate() {
            if slot_indices.insert(slot.key, index).is_some() {
                return Err(InvalidPlan::DuplicateSlot(slot.key));
            }
        }
        let mut ordered_slots = Vec::new();
        let mut seen_slots = HashSet::new();
        for key in &plan.order.known_slots {
            let Some(index) = slot_indices.get(key) else {
                return Err(InvalidPlan::SlotOrderMismatch);
            };
            // SlotKey has no Hash contract; use the private plan index as the set key.
            if !seen_slots.insert(*index) {
                return Err(InvalidPlan::SlotOrderMismatch);
            }
            ordered_slots.push(*index);
        }
        if ordered_slots.len() != plan.slots.len() {
            return Err(InvalidPlan::SlotOrderMismatch);
        }

        let mut result = Self {
            nodes: Vec::new(),
            rows: HashMap::new(),
            slots: (0..plan.slots.len())
                .map(|_| SlotIndex::default())
                .collect(),
            blocked: BTreeMap::new(),
        };
        for (gap_index, gap) in plan.order.gaps.iter().enumerate() {
            if gap.issues.is_empty() {
                return Err(InvalidPlan::EmptyUncertainty);
            }
            result.place(&row_indices, gap.row, Placement::Gap(gap_index))?;
        }
        for &slot_index in &ordered_slots {
            let slot = &plan.slots[slot_index];
            let boundary = result.nodes.len();
            result.nodes.push(Node {
                location: Location::SlotBoundary(slot.key),
                slot: Some(slot_index),
            });
            result.slots[slot_index].boundary = boundary;
            let mut members = HashSet::new();
            let mut action_count = 0;
            let mut has_unknown = false;
            for &id in &slot.rows {
                result.place(
                    &row_indices,
                    id,
                    Placement::Slot {
                        slot: slot_index,
                        command: None,
                    },
                )?;
                members.insert(id);
                let row = &plan.rows[row_indices[&id]];
                match row.classification.value() {
                    Some(RowKind::Expect) => result.slots[slot_index].observations.push(id),
                    Some(RowKind::Action | RowKind::Wait) => action_count += 1,
                    None => has_unknown = true,
                }
            }
            match &slot.action_order.outcome {
                Outcome::Determined(actions) => {
                    if has_unknown || actions.len() != action_count {
                        return Err(InvalidPlan::InvalidActionOrder(slot.key));
                    }
                    let mut seen_actions = HashSet::new();
                    for &id in actions {
                        if !members.contains(&id) || !seen_actions.insert(id) {
                            return Err(InvalidPlan::InvalidActionOrder(slot.key));
                        }
                        let row = &plan.rows[row_indices[&id]];
                        if !matches!(
                            row.classification.value(),
                            Some(RowKind::Action | RowKind::Wait)
                        ) {
                            return Err(InvalidPlan::InvalidActionOrder(slot.key));
                        }
                        let node = result.nodes.len();
                        result.nodes.push(Node {
                            location: Location::Command {
                                slot: slot.key,
                                row: id,
                            },
                            slot: Some(slot_index),
                        });
                        if let Some(entry) = result.rows.get_mut(&id) {
                            entry.placement = Placement::Slot {
                                slot: slot_index,
                                command: Some(node),
                            };
                        }
                    }
                    result.slots[slot_index].end = Some(result.nodes.len());
                    result.nodes.push(Node {
                        location: Location::SlotEnd(slot.key),
                        slot: Some(slot_index),
                    });
                }
                Outcome::Undetermined(issues) => {
                    if issues.is_empty() {
                        return Err(InvalidPlan::EmptyUncertainty);
                    }
                    result.slots[slot_index].incomplete = issues
                        .iter()
                        .any(|issue| matches!(issue.reason, Reason::UnplacedRows(_)));
                    result.blocked.insert(boundary, slot_index);
                }
            }
        }
        for row in &plan.rows {
            if !result.rows.contains_key(&row.id) {
                return Err(InvalidPlan::UnaccountedRow(row.id));
            }
        }
        let end = result.nodes.len();
        result.nodes.push(Node {
            location: Location::PlanEnd,
            slot: None,
        });
        // Compute navigation once. Walking a long TC is never repeated on each step.
        let mut next_boundary = end;
        let mut next_tc = end;
        let mut following_tc = None;
        for &slot_index in ordered_slots.iter().rev() {
            let tc = plan.slots[slot_index].key.tc;
            if following_tc != Some(tc) {
                next_tc = next_boundary;
            }
            let meta = &mut result.slots[slot_index];
            meta.next_boundary = next_boundary;
            meta.next_tc = next_tc;
            next_boundary = meta.boundary;
            following_tc = Some(tc);
        }
        Ok(result)
    }

    fn place(
        &mut self,
        row_indices: &HashMap<RowId, usize>,
        id: RowId,
        placement: Placement,
    ) -> Result<(), InvalidPlan> {
        let Some(&row) = row_indices.get(&id) else {
            return Err(InvalidPlan::MissingRow(id));
        };
        if self.rows.insert(id, RowEntry { row, placement }).is_some() {
            return Err(InvalidPlan::DuplicatePlacement(id));
        }
        Ok(())
    }
}
