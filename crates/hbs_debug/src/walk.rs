//! Searches a folded plan. A repeat examines at most the current and one following body;
//! its iteration number cannot change a plan value. For-each values are explicit plan data.

use crate::index::{Index, Kind};
use crate::{Arrival, Unavailable};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cursor {
    pub(crate) at: usize,
    pub(crate) rounds: Vec<(usize, u32)>,
}

enum Goal {
    First,
    Breakpoint,
    Past {
        end: usize,
        rounds: Vec<(usize, u32)>,
    },
}

impl Goal {
    fn accepts(&self, at: usize, rounds: &[(usize, u32)]) -> bool {
        match self {
            Self::First => true,
            Self::Breakpoint => false,
            Self::Past {
                end,
                rounds: original,
            } => at >= *end || !rounds.starts_with(original),
        }
    }
}

struct Search<'a> {
    index: &'a Index,
    breaks: &'a [bool],
    goal: Goal,
    // Counts static node inspections, not elapsed time, for the RS-9 regression test.
    visits: usize,
}

impl Search<'_> {
    fn range(
        &mut self,
        start: usize,
        end: usize,
        rounds: &mut Vec<(usize, u32)>,
        after: Option<&Cursor>,
    ) -> Result<Option<Cursor>, Unavailable> {
        let mut at = start;
        while at < end {
            let entry = &self.index.entries[at];
            self.visits += 1;
            if !entry.selected || after.is_some_and(|after| entry.end <= after.at) {
                at = entry.end;
                continue;
            }
            let within = after.filter(|after| at <= after.at && after.at < entry.end);
            match &entry.kind {
                Kind::Place { .. } => {
                    if within.is_none()
                        && (self.goal.accepts(at, rounds) || self.breaks.get(at) == Some(&true))
                    {
                        return Ok(Some(Cursor {
                            at,
                            rounds: rounds.clone(),
                        }));
                    }
                    if let Some(found) = self.range(at + 1, entry.end, rounds, within)? {
                        return Ok(Some(found));
                    }
                }
                Kind::Frame => {
                    if let Some(found) = self.range(at + 1, entry.end, rounds, within)? {
                        return Ok(Some(found));
                    }
                }
                Kind::Repeat(_) | Kind::Each { .. } => {
                    let count = self
                        .index
                        .count(at, rounds)
                        .ok_or(Unavailable::RoundsUnknown)?;
                    let first = within
                        .and_then(|after| {
                            after
                                .rounds
                                .iter()
                                .find(|(loop_at, _)| *loop_at == at)
                                .map(|(_, round)| *round)
                        })
                        .unwrap_or(1);
                    // A full repeat body with no arrival will have no arrival in any later
                    // round. An enclosing for-each's bound values stay fixed here.
                    let last = if matches!(entry.kind, Kind::Repeat(_)) {
                        count.min(first.saturating_add(u32::from(within.is_some())))
                    } else {
                        count
                    };
                    for round in first..=last {
                        rounds.push((at, round));
                        let lower = if round == first { within } else { None };
                        let found = self.range(at + 1, entry.end, rounds, lower)?;
                        rounds.pop();
                        if found.is_some() {
                            return Ok(found);
                        }
                    }
                }
            }
            at = entry.end;
        }
        Ok(None)
    }
}

impl Index {
    pub(crate) fn first_cursor(&self) -> Result<Option<Cursor>, Unavailable> {
        Search {
            index: self,
            breaks: &[],
            goal: Goal::First,
            visits: 0,
        }
        .range(0, self.entries.len(), &mut Vec::new(), None)
    }

    pub(crate) fn advance(
        &self,
        cursor: &Cursor,
        arrival: Arrival,
        breaks: &[bool],
    ) -> Result<Option<Cursor>, Unavailable> {
        self.search(cursor, arrival, breaks).0
    }

    fn search(
        &self,
        cursor: &Cursor,
        arrival: Arrival,
        breaks: &[bool],
    ) -> (Result<Option<Cursor>, Unavailable>, usize) {
        let entry = &self.entries[cursor.at];
        let goal = match arrival {
            Arrival::Inside => Goal::First,
            Arrival::NextBreakpoint => Goal::Breakpoint,
            Arrival::PastLine => Goal::Past {
                end: entry.end,
                rounds: cursor.rounds.clone(),
            },
            Arrival::PastFrame => {
                let frame = &self.entries[entry.frame];
                Goal::Past {
                    end: frame.end,
                    rounds: cursor.rounds[..frame.loops.len()].to_vec(),
                }
            }
            Arrival::EndReplay => Goal::Breakpoint, // Stop does not call this walker.
        };
        let mut search = Search {
            index: self,
            breaks,
            goal,
            visits: 0,
        };
        let found = search.range(0, self.entries.len(), &mut Vec::new(), Some(cursor));
        (found, search.visits)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn a_million_rounds_are_skipped_in_static_node_work() {
        let index = crate::index::tests::million_index();
        let first = index
            .first_cursor()
            .expect("known rounds")
            .expect("first place");
        let (next, visits) = index.search(&first, Arrival::NextBreakpoint, &[]);
        assert_eq!(next, Ok(None));
        assert!(visits <= index.entries.len(), "unrolled repeat: {visits}");
        let inside = index
            .advance(&first, Arrival::PastLine, &[])
            .expect("known rounds")
            .expect("loop body");
        let (end, visits) = index.search(&inside, Arrival::PastFrame, &[]);
        assert_eq!(end, Ok(None));
        assert!(
            visits <= index.entries.len() * 2,
            "walked every round: {visits}"
        );
        assert_eq!(
            index.entries.len(),
            6,
            "one frame, one setup action, one loop, three body nodes"
        );
    }
}
