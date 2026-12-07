//! The replay of a plan: positions in plan order without devices, walked with the six
//! manipulations by the replay table (sections 4.2, 5.3 and 5.4 of the description document).

use std::collections::HashSet;
use std::sync::Arc;

use hbs_plan::RunnablePlan;
use hbs_schema::StepRef;
use hbs_text::LineId;

use crate::breakpoint::DebugDocument;
use crate::error::DebugError;
use crate::index::{Entry, Index, Kind};
use crate::operation::{Operation, Unavailable};
use crate::position::{
    Basis, BasisChange, Freshness, Location, Position, PositionClock, PositionSource,
};
use crate::table::{Arrival, ReplayCell, ReplayRow, replay_cell};
use crate::walk::Cursor;
use crate::{Breakpoint, Resolution};

/// The replay of one runnable plan.
#[derive(Clone, Debug)]
pub struct Replay {
    index: Arc<Index>,
    basis: Basis,
    cursor: Option<Cursor>,
    opening: Option<Unavailable>,
    freshness: Freshness,
    stopped: bool,
    breaks: Vec<bool>,
    hits: Vec<Vec<(u32, LineId)>>,
}

/// What a manipulation of a replay did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayOutcome {
    /// The replay is at another place ([`Replay::position`]). `hit` lists the breakpoints that
    /// name that place, as (plan file, line), in the order of the documents and of their sets;
    /// it is empty when none does.
    Moved { hit: Vec<(u32, LineId)> },
    /// The replay ended where it was.
    Stopped,
    /// Nothing changed, for this reason.
    Unavailable(Unavailable),
}

impl Replay {
    /// Opens a replay of `plan` at its first place, on `basis`, with the breakpoints of
    /// `documents` resolved against it (section 3.2).
    ///
    pub fn start(
        plan: Arc<RunnablePlan>,
        basis: Basis,
        documents: &[DebugDocument<'_>],
    ) -> Result<Replay, DebugError> {
        basis.validate(&plan)?;
        let mut seen = std::collections::HashSet::new();
        for document in documents {
            crate::position::validate_file(&plan, document.file)?;
            if !seen.insert(document.file) {
                return Err(DebugError::FileTwice {
                    file: document.file,
                });
            }
        }
        let index = Arc::new(Index::new(&plan)?);
        let mut hits = vec![Vec::new(); index.entries.len()];
        for document in documents {
            for (breakpoint, resolution) in crate::breakpoint::resolve(&index, document) {
                if let Breakpoint::Set(line) = breakpoint {
                    let nodes = match resolution {
                        Resolution::At { nodes } | Resolution::Moved { nodes, .. } => nodes,
                        Resolution::NotSettable(_) | Resolution::Lost | Resolution::Off => {
                            continue;
                        }
                    };
                    for (at, entry) in index.entries.iter().enumerate() {
                        if breaks_at(entry) && nodes.contains(&entry.step) {
                            hits[at].push((document.file, line));
                        }
                    }
                }
            }
        }
        Ok(Self::opened(index, basis, hits))
    }

    /// Opens a replay of `plan` at its first place, on `basis`, whose breakpoint places are the
    /// places of the nodes `nodes` names (section 4.4): plan-form step references of place
    /// nodes, as the resolution of section 3.2 gives them in `At` and `Moved`. The caller
    /// resolved its documents' breakpoints itself (with the block heads only it knows) and gives
    /// what they name. A reference that names no place node of a selected test names no place.
    /// The `hit` of a move names the node's own line (its plan file and line): which breakpoint
    /// named the node is the caller's to know.
    pub fn start_at_nodes(
        plan: Arc<RunnablePlan>,
        basis: Basis,
        nodes: &[StepRef],
    ) -> Result<Replay, DebugError> {
        basis.validate(&plan)?;
        let index = Arc::new(Index::new(&plan)?);
        let named: HashSet<&StepRef> = nodes.iter().collect();
        let hits = index
            .entries
            .iter()
            .map(|entry| {
                if breaks_at(entry) && named.contains(&entry.step) {
                    vec![(entry.source.file, entry.source.line)]
                } else {
                    Vec::new()
                }
            })
            .collect();
        Ok(Self::opened(index, basis, hits))
    }

    /// The replay at the first place of `index`, current and not stopped, with a breakpoint at
    /// every place `hits` names one for.
    fn opened(index: Arc<Index>, basis: Basis, hits: Vec<Vec<(u32, LineId)>>) -> Replay {
        let (cursor, opening) = match index.first_cursor() {
            Ok(cursor) => (cursor, None),
            Err(reason) => (None, Some(reason)),
        };
        let breaks = hits.iter().map(|hits| !hits.is_empty()).collect();
        Self {
            index,
            basis,
            cursor,
            opening,
            freshness: Freshness::Current,
            stopped: false,
            breaks,
            hits,
        }
    }

    /// The position of the replay: source `PlanReplay`, clock `Plan`.
    pub fn position(&self) -> Position {
        let location = match &self.cursor {
            Some(cursor) => Location::Before(self.index.step(cursor.at, &cursor.rounds)),
            None if self.opening.is_some() => Location::NotKnown,
            None => Location::End,
        };
        Position {
            source: PositionSource::PlanReplay,
            location,
            clock: PositionClock::Plan,
            freshness: self.freshness,
        }
    }

    /// The row of the replay table the replay is in now.
    pub fn row(&self) -> ReplayRow {
        if self.stopped {
            ReplayRow::Stopped
        } else if self.freshness == Freshness::Stale {
            ReplayRow::Stale
        } else {
            match &self.cursor {
                Some(cursor)
                    if matches!(
                        self.index.entries[cursor.at].kind,
                        Kind::Place { scope: true }
                    ) =>
                {
                    ReplayRow::Scope
                }
                Some(_) => ReplayRow::Line,
                None if self.opening.is_some() => ReplayRow::Line,
                None => ReplayRow::End,
            }
        }
    }

    /// Whether `operation` can be done now, without doing it: the cell of the table for the
    /// row, and the answer of its arrival rule.
    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable> {
        self.arrival(operation).map(|_| ())
    }

    /// Does `operation` by the replay table.
    pub fn execute(&mut self, operation: Operation) -> ReplayOutcome {
        let arrival = match self.arrival(operation) {
            Ok(arrival) => arrival,
            Err(reason) => return ReplayOutcome::Unavailable(reason),
        };
        if operation == Operation::Stop {
            self.stopped = true;
            return ReplayOutcome::Stopped;
        }
        let hit = arrival
            .as_ref()
            .map_or_else(Vec::new, |cursor| self.hits[cursor.at].clone());
        self.cursor = arrival;
        ReplayOutcome::Moved { hit }
    }

    /// Takes a change of the basis and answers the freshness after it (section 4.3).
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness {
        self.basis.observe(&mut self.freshness, change)
    }

    fn arrival(&self, operation: Operation) -> Result<Option<Cursor>, Unavailable> {
        match replay_cell(self.row(), operation) {
            ReplayCell::Unavailable(reason) => Err(reason),
            ReplayCell::Arrive(Arrival::EndReplay) => Ok(self.cursor.clone()),
            ReplayCell::Arrive(arrival) => {
                if let Some(reason) = self.opening {
                    return Err(reason);
                }
                match &self.cursor {
                    Some(cursor) => self.index.advance(cursor, arrival, &self.breaks),
                    None => Err(Unavailable::PlanEnd),
                }
            }
        }
    }
}

/// Whether a breakpoint can stop at `entry`: a place node of a selected test.
fn breaks_at(entry: &Entry) -> bool {
    entry.selected && matches!(entry.kind, Kind::Place { .. })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use hbs_plan::{PlanValue, SlotId};

    #[test]
    fn a_failed_arrival_keeps_the_exact_position_and_can_still_stop() {
        let index = Arc::new(crate::index::tests::million_index());
        let cursor = index.first_cursor().expect("known count");
        let mut replay = Replay {
            index,
            cursor,
            basis: Basis { documents: vec![] },
            opening: None,
            freshness: Freshness::Current,
            stopped: false,
            breaks: vec![],
            hits: vec![],
        };
        Arc::make_mut(&mut replay.index).entries[2].kind =
            Kind::Repeat(PlanValue::Slot(SlotId(99)));
        let before = replay.position();
        for operation in [
            Operation::Continue,
            Operation::StepOver,
            Operation::StepIn,
            Operation::StepOut,
        ] {
            assert_eq!(
                replay.availability(operation),
                Err(Unavailable::RoundsUnknown)
            );
            assert_eq!(
                replay.execute(operation),
                ReplayOutcome::Unavailable(Unavailable::RoundsUnknown)
            );
            assert_eq!(replay.position(), before);
        }
        assert_eq!(replay.execute(Operation::Stop), ReplayOutcome::Stopped);
        assert_eq!(replay.position(), before);
    }
}
