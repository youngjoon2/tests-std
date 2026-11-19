//! Prepared review data for one immutable proposal. No IO or editing here.
//! Apply only through ConversationService::apply; grouping is not validation.
mod text;
pub use text::*;

use crate::conversation::Proposal;
use hbs_doc::{ChangeKind, SlotKey};
use std::{collections::HashMap, sync::Arc};

pub const UNCONFIRMED: &str = "반영 불가: 미확정값(사용자가 확정하기 전에는 반영하지 않음)";
pub const NO_SLOT: &str = "슬롯 없음";

/// Counts physical lines, not CSV records or cross-document row identities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowCounts {
    pub added: usize,
    pub removed: usize,
    /// Sum of max(base lines, target lines) for each modified change.
    pub modified: usize,
    pub base: usize,
    pub target: usize,
}
impl RowCounts {
    pub fn total(self) -> usize {
        self.added + self.removed + self.modified
    }
    pub fn description(self) -> String {
        format!(
            "추가 {}행 · 삭제 {}행 · 변경 {}행 (기준 {}행 · 대상 {}행)",
            self.added, self.removed, self.modified, self.base, self.target
        )
    }
    fn add(&mut self, other: Self) {
        self.added += other.added;
        self.removed += other.removed;
        self.modified += other.modified;
        self.base += other.base;
        self.target += other.target;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewSlot {
    pub key: SlotKey,
    pub in_base: bool,
    pub in_target: bool,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct ReviewUnit {
    /// Zero-based indices in Proposal::diff().changes(), ascending.
    pub changes: Vec<usize>,
    /// Distinct keys in first-evidence order; both sides remain explicit.
    pub slots: Vec<ReviewSlot>,
    pub rows: RowCounts,
    pub row_description: String,
    /// Indices into this review's proposal. Reasons remain source spans.
    pub unknown_markers: Vec<usize>,
}
impl ReviewUnit {
    /// None is only absence of a marker, never proof that values are confirmed.
    pub fn blocked_reason(&self) -> Option<&'static str> {
        (!self.unknown_markers.is_empty()).then_some(UNCONFIRMED)
    }
    pub fn slot_notice(&self) -> Option<&'static str> {
        self.slots.is_empty().then_some(NO_SLOT)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewSummary {
    /// Distinct SlotKeys in the union of changed base and target lines.
    pub slots: usize,
    pub rows: RowCounts,
    pub units: usize,
    pub unknown_markers: usize,
    pub description: String,
}

/// Borrowed exact reason; even nested markers never duplicate source strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerText<'a> {
    pub change_index: usize,
    pub target_line: usize,
    pub reason: Option<&'a str>,
    pub description: &'static str,
}

#[derive(Clone, Debug)]
pub struct ProposalReview {
    proposal: Arc<Proposal>,
    units: Vec<ReviewUnit>,
    change_units: Vec<usize>,
    summary: ReviewSummary,
}

/// Call once per proposal from the model/consumer's background preparation.
pub fn prepare(
    executor: &gpui::BackgroundExecutor,
    proposal: Arc<Proposal>,
) -> gpui::Task<ProposalReview> {
    executor.spawn(async move { ProposalReview::new(proposal) })
}

impl ProposalReview {
    /// CPU-only synchronous builder, for callers already on a background worker.
    /// Bipartite graph traversal: expected O(changes + lines + markers) time/space.
    /// Hash-map iteration order is never exposed. No sorting or source copying.
    pub fn new(proposal: Arc<Proposal>) -> Self {
        struct SlotNode {
            key: SlotKey,
            base: bool,
            target: bool,
            changes: Vec<usize>,
        }
        let changes = proposal.diff().changes();
        let mut keys = HashMap::new();
        let mut slots: Vec<SlotNode> = Vec::new();
        let mut edges = vec![Vec::new(); changes.len()];
        for (index, change) in changes.iter().enumerate() {
            for (base, range) in [(true, &change.base), (false, &change.target)] {
                for key in range.lines.iter().filter_map(|line| line.slot) {
                    let slot = *keys.entry((key.tc, key.sequence)).or_insert_with(|| {
                        slots.push(SlotNode {
                            key,
                            base: false,
                            target: false,
                            changes: Vec::new(),
                        });
                        slots.len() - 1
                    });
                    let node = &mut slots[slot];
                    if base {
                        node.base = true;
                    } else {
                        node.target = true;
                    }
                    // Repeated incidences are bounded by the input line count.
                    node.changes.push(index);
                    edges[index].push(slot);
                }
            }
        }
        let mut change_units = vec![usize::MAX; changes.len()];
        let mut visited_slots = vec![false; slots.len()];
        let mut units = Vec::new();
        let mut pending = Vec::new();
        for first in 0..changes.len() {
            if change_units[first] != usize::MAX {
                continue;
            }
            let unit = units.len();
            units.push(ReviewUnit {
                changes: Vec::new(),
                slots: Vec::new(),
                rows: RowCounts::default(),
                row_description: String::new(),
                unknown_markers: Vec::new(),
            });
            change_units[first] = unit;
            pending.push(first);
            while let Some(change) = pending.pop() {
                for &slot in &edges[change] {
                    if std::mem::replace(&mut visited_slots[slot], true) {
                        continue;
                    }
                    for &neighbor in &slots[slot].changes {
                        if change_units[neighbor] == usize::MAX {
                            change_units[neighbor] = unit;
                            pending.push(neighbor);
                        }
                    }
                }
            }
        }
        let mut rows = RowCounts::default();
        for (index, change) in changes.iter().enumerate() {
            let base = change.base.lines.len();
            let target = change.target.lines.len();
            let mut count = RowCounts {
                base,
                target,
                ..Default::default()
            };
            match change.kind {
                ChangeKind::Insert => count.added = target,
                ChangeKind::Delete => count.removed = base,
                ChangeKind::Modify => count.modified = base.max(target),
            }
            let unit = &mut units[change_units[index]];
            unit.changes.push(index);
            unit.rows.add(count);
            rows.add(count);
        }
        let slot_count = slots.len();
        for slot in slots {
            let side = match (slot.base, slot.target) {
                (true, true) => "기준·대상",
                (true, false) => "기준",
                _ => "대상",
            };
            units[change_units[slot.changes[0]]].slots.push(ReviewSlot {
                key: slot.key,
                in_base: slot.base,
                in_target: slot.target,
                description: format!(
                    "{side} · TC {} / Sequence {}",
                    slot.key.tc, slot.key.sequence
                ),
            });
        }
        for (index, marker) in proposal.unknown_markers().iter().enumerate() {
            units[change_units[marker.change_index]]
                .unknown_markers
                .push(index);
        }
        for unit in &mut units {
            unit.row_description = unit.rows.description();
        }
        let summary = ReviewSummary {
            slots: slot_count,
            rows,
            units: units.len(),
            unknown_markers: proposal.unknown_markers().len(),
            description: format!(
                "변경 제안: 슬롯 {slot_count}개, 행 {}개 · 검토 단위 {}개 · 미확정 표시 {}개",
                rows.total(),
                units.len(),
                proposal.unknown_markers().len()
            ),
        };
        Self {
            proposal,
            units,
            change_units,
            summary,
        }
    }
    pub fn proposal(&self) -> &Arc<Proposal> {
        &self.proposal
    }
    pub fn units(&self) -> &[ReviewUnit] {
        &self.units
    }
    pub fn summary(&self) -> &ReviewSummary {
        &self.summary
    }
    pub fn unit_for_change(&self, index: usize) -> Option<usize> {
        self.change_units.get(index).copied()
    }
    pub fn marker(&self, index: usize) -> Option<MarkerText<'_>> {
        let marker = self.proposal.unknown_markers().get(index)?;
        let reason = self.proposal.unknown_reason(marker);
        Some(MarkerText {
            change_index: marker.change_index,
            target_line: marker.line,
            reason,
            description: if reason.is_some() {
                "미확정 이유 원문"
            } else {
                "깨진 미확정 표시"
            },
        })
    }
}
