//! Reusable, output-sharing lookup. No interpreter or external-reference policy here.
use super::*;
use std::{collections::HashMap, sync::Arc};

/// Same outcomes as RowLookup; candidate lists are shared, never chosen or copied per query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexedRowLookup {
    Exact {
        slot: SlotKey,
        row: RowId,
    },
    Ambiguous {
        slot: SlotKey,
        candidates: Arc<[RowId]>,
    },
    SlotOnly {
        slot: SlotKey,
        rows: Arc<[RowId]>,
    },
    NotFound,
}

impl IndexedRowLookup {
    /// Explicit output-sized allocation for consumers needing the original owned DTO.
    pub fn materialize(&self) -> RowLookup {
        match self {
            Self::Exact { slot, row } => RowLookup::Exact {
                slot: *slot,
                row: *row,
            },
            Self::Ambiguous { slot, candidates } => RowLookup::Ambiguous {
                slot: *slot,
                candidates: candidates.to_vec(),
            },
            Self::SlotOnly { slot, rows } => RowLookup::SlotOnly {
                slot: *slot,
                rows: rows.to_vec(),
            },
            Self::NotFound => RowLookup::NotFound,
        }
    }
}

/// Four disjoint, file-ordered lists, merged lazily in O(number of emitted rows).
/// Cloning this value does not copy the underlying rows/problems.
#[derive(Clone, Debug)]
pub struct IndexedUnresolved {
    groups: [Arc<[UnresolvedLookupRow]>; 4],
}

impl IndexedUnresolved {
    pub fn len(&self) -> usize {
        self.groups.iter().map(|group| group.len()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|group| group.is_empty())
    }
    pub fn iter(&self) -> impl Iterator<Item = &UnresolvedLookupRow> {
        let mut positions = [0; 4];
        std::iter::from_fn(move || {
            let (group, row) = self
                .groups
                .iter()
                .enumerate()
                .filter_map(|(i, rows)| rows.get(positions[i]).map(|row| (i, row)))
                .min_by_key(|(_, row)| row.line)?;
            positions[group] += 1;
            Some(row)
        })
    }
}

#[derive(Clone, Debug)]
pub enum IndexedLookupError {
    UnresolvedReference {
        problems: Vec<LookupProblem>,
    },
    Incomplete {
        observed: IndexedRowLookup,
        unresolved: IndexedUnresolved,
    },
}

impl IndexedLookupError {
    pub fn materialize(&self) -> LookupError {
        match self {
            Self::UnresolvedReference { problems } => LookupError::UnresolvedReference {
                problems: problems.clone(),
            },
            Self::Incomplete {
                observed,
                unresolved,
            } => LookupError::Incomplete {
                observed: observed.materialize(),
                unresolved: unresolved.iter().cloned().collect(),
            },
        }
    }
}

pub type IndexedLookup = Result<IndexedRowLookup, IndexedLookupError>;

#[derive(Default)]
struct PartialRows {
    without_command: Vec<UnresolvedLookupRow>,
    with_command: Vec<UnresolvedLookupRow>,
}

type PartialLists = [Arc<[UnresolvedLookupRow]>; 2];

impl PartialRows {
    fn push(&mut self, row: &Row) {
        let mut problems = Vec::new();
        field_value(&row.tc.input, Column::Tc, &mut problems);
        field_value(&row.sequence.input, Column::Sequence, &mut problems);
        self.without_command.push(UnresolvedLookupRow {
            row: row.id,
            line: row.line,
            problems: problems.clone(),
        });
        if let Err(reason) = row.command_name() {
            problems.push(LookupProblem {
                column: Column::Command,
                reason,
            });
        }
        self.with_command.push(UnresolvedLookupRow {
            row: row.id,
            line: row.line,
            problems,
        });
    }
    fn finish(self) -> PartialLists {
        [self.without_command.into(), self.with_command.into()]
    }
}

#[derive(Default)]
struct SlotBuilder {
    rows: Vec<RowId>,
    names: HashMap<String, Vec<RowId>>,
    unreadable: Vec<UnresolvedLookupRow>,
}

struct IndexedSlot {
    rows: Arc<[RowId]>,
    names: HashMap<String, Arc<[RowId]>>,
    unreadable: Arc<[UnresolvedLookupRow]>,
}

/// Bound to one immutable Document. Build once on a background executor, then reuse.
/// Expected O(source bytes + reference bytes) preparation/queries with std HashMap.
/// Iterating/materializing shared output costs O(output size), separately.
pub struct RowLookupIndex<'doc> {
    _document: &'doc Document,
    slots: HashMap<(u64, u64), IndexedSlot>,
    tc_only: HashMap<u64, PartialLists>,
    sequence_only: HashMap<u64, PartialLists>,
    neither: PartialLists,
}

impl Document {
    pub fn lookup_index(&self) -> RowLookupIndex<'_> {
        let mut slots: HashMap<(u64, u64), SlotBuilder> = HashMap::new();
        let mut tc_only: HashMap<u64, PartialRows> = HashMap::new();
        let mut sequence_only: HashMap<u64, PartialRows> = HashMap::new();
        let mut neither = PartialRows::default();
        for row in self.rows() {
            match (&row.tc.input, &row.sequence.input) {
                (Input::Value(tc), Input::Value(sequence)) => {
                    let slot = slots.entry((*tc, *sequence)).or_default();
                    slot.rows.push(row.id);
                    match row.command_name() {
                        Ok(name) => slot
                            .names
                            .entry(name.to_ascii_lowercase())
                            .or_default()
                            .push(row.id),
                        Err(reason) => slot.unreadable.push(UnresolvedLookupRow {
                            row: row.id,
                            line: row.line,
                            problems: vec![LookupProblem {
                                column: Column::Command,
                                reason,
                            }],
                        }),
                    }
                }
                (Input::Value(tc), _) => tc_only.entry(*tc).or_default().push(row),
                (_, Input::Value(sequence)) => {
                    sequence_only.entry(*sequence).or_default().push(row)
                }
                _ => neither.push(row),
            }
        }
        RowLookupIndex {
            _document: self,
            slots: slots
                .into_iter()
                .map(|(key, slot)| {
                    (
                        key,
                        IndexedSlot {
                            rows: slot.rows.into(),
                            names: slot
                                .names
                                .into_iter()
                                .map(|(key, rows)| (key, rows.into()))
                                .collect(),
                            unreadable: slot.unreadable.into(),
                        },
                    )
                })
                .collect(),
            tc_only: tc_only
                .into_iter()
                .map(|(key, rows)| (key, rows.finish()))
                .collect(),
            sequence_only: sequence_only
                .into_iter()
                .map(|(key, rows)| (key, rows.finish()))
                .collect(),
            neither: neither.finish(),
        }
    }
}

impl RowLookupIndex<'_> {
    pub fn lookup(&self, reference: ExternalReference<'_>) -> IndexedLookup {
        let (key, command) = read_reference(reference)
            .map_err(|problems| IndexedLookupError::UnresolvedReference { problems })?;
        let slot = self.slots.get(&(key.tc, key.sequence));
        let observed = match slot {
            None => IndexedRowLookup::NotFound,
            Some(slot) => match command.and_then(|name| slot.names.get(&name.to_ascii_lowercase()))
            {
                Some(rows) if rows.len() == 1 => IndexedRowLookup::Exact {
                    slot: key,
                    row: rows[0],
                },
                Some(rows) => IndexedRowLookup::Ambiguous {
                    slot: key,
                    candidates: rows.clone(),
                },
                None => IndexedRowLookup::SlotOnly {
                    slot: key,
                    rows: slot.rows.clone(),
                },
            },
        };
        let variant = usize::from(command.is_some());
        let group = |lists: Option<&PartialLists>| match lists {
            Some(lists) => lists[variant].clone(),
            None => Arc::from([]),
        };
        let unresolved = IndexedUnresolved {
            groups: [
                self.neither[variant].clone(),
                group(self.tc_only.get(&key.tc)),
                group(self.sequence_only.get(&key.sequence)),
                match slot.filter(|_| command.is_some()) {
                    Some(slot) => slot.unreadable.clone(),
                    None => Arc::from([]),
                },
            ],
        };
        if unresolved.is_empty() {
            Ok(observed)
        } else {
            Err(IndexedLookupError::Incomplete {
                observed,
                unresolved,
            })
        }
    }
}
