//! External values are decoded upstream; no hilbench response fields or line-number assumptions.
use std::fmt;

use crate::{Column, Document, Input, RowId, SlotKey, Uncertainty, integer_input};

/// Assumptions still unverified with hilbench. HC-188 applies by T012 manager decision.
pub const ROW_LOOKUP_ASSUMPTIONS: &[&str] = &["HC-146", "HC-147", "HC-149", "HC-188"];

#[derive(Clone, Copy, Debug)]
pub struct ExternalReference<'a> {
    /// Decoded values, not CSV field syntax. No trimming or numeric coercion.
    pub tc: &'a str,
    pub sequence: &'a str,
    pub command: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowLookup {
    Exact {
        slot: SlotKey,
        row: RowId,
    },
    Ambiguous {
        slot: SlotKey,
        candidates: Vec<RowId>,
    },
    SlotOnly {
        slot: SlotKey,
        rows: Vec<RowId>,
    },
    NotFound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookupUncertainty {
    Empty,
    DashAsEmpty,
    Unresolved(Uncertainty),
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookupProblem {
    pub column: Column,
    pub reason: LookupUncertainty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnresolvedLookupRow {
    pub row: RowId,
    pub line: usize,
    pub problems: Vec<LookupProblem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookupError {
    UnresolvedReference {
        problems: Vec<LookupProblem>,
    },
    /// Observed matches only. Never display observed Exact/NotFound as a complete answer.
    Incomplete {
        observed: RowLookup,
        unresolved: Vec<UnresolvedLookupRow>,
    },
}

impl fmt::Display for LookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "external row lookup unresolved: {self:?}")
    }
}
impl std::error::Error for LookupError {}

impl Document {
    /// HC-149 numeric reader; HC-188 ASCII-only command comparison, without alias expansion.
    /// Known mismatching TC/Sequence excludes a row. All other unreadable identities block a
    /// complete answer, even if the command appears different (slot existence is also unknown).
    pub fn lookup(&self, reference: ExternalReference<'_>) -> Result<RowLookup, LookupError> {
        let tc = integer_input(reference_input(reference.tc), false);
        let sequence = integer_input(reference_input(reference.sequence), false);
        let mut problems = Vec::new();
        let tc_value = field_value(&tc, Column::Tc, &mut problems);
        let sequence_value = field_value(&sequence, Column::Sequence, &mut problems);
        let command_input = reference.command.map(reference_input);
        if let Some(command) = &command_input {
            field_value(command, Column::Command, &mut problems);
        }
        let (Some(&tc), Some(&sequence)) = (tc_value, sequence_value) else {
            return Err(LookupError::UnresolvedReference { problems });
        };
        if !problems.is_empty() {
            return Err(LookupError::UnresolvedReference { problems });
        }
        let slot = SlotKey { tc, sequence };
        let mut rows = Vec::new();
        let mut candidates = Vec::new();
        let mut unresolved = Vec::new();
        for row in self.rows() {
            if matches!(row.tc.input, Input::Value(value) if value != tc)
                || matches!(row.sequence.input, Input::Value(value) if value != sequence)
            {
                continue;
            }
            let mut problems = Vec::new();
            field_value(&row.tc.input, Column::Tc, &mut problems);
            field_value(&row.sequence.input, Column::Sequence, &mut problems);
            let known_slot = problems.is_empty();
            if known_slot {
                rows.push(row.id);
            }
            if let Some(command) = reference.command {
                if let Some(cell) = row.cell(Column::Command) {
                    if let Some(name) = field_value(&cell.input(), Column::Command, &mut problems)
                        && known_slot
                        && name.eq_ignore_ascii_case(command)
                    {
                        // HC-188: no Unicode folding/normalization and no alias catalog here.
                        candidates.push(row.id);
                    }
                } else {
                    problems.push(LookupProblem {
                        column: Column::Command,
                        reason: LookupUncertainty::Unavailable,
                    });
                }
            }
            if !problems.is_empty() {
                unresolved.push(UnresolvedLookupRow {
                    row: row.id,
                    line: row.line,
                    problems,
                });
            }
        }
        let observed = if rows.is_empty() {
            RowLookup::NotFound
        } else if reference.command.is_none() || candidates.is_empty() {
            RowLookup::SlotOnly { slot, rows }
        } else if candidates.len() == 1 {
            RowLookup::Exact {
                slot,
                row: candidates[0],
            }
        } else {
            RowLookup::Ambiguous { slot, candidates }
        };
        if unresolved.is_empty() {
            Ok(observed)
        } else {
            Err(LookupError::Incomplete {
                observed,
                unresolved,
            })
        }
    }
}

fn reference_input(value: &str) -> Input<&str> {
    match value {
        "" => Input::Empty,
        "-" => Input::Unresolved(Uncertainty::DashIdentity),
        _ => Input::Value(value),
    }
}

fn field_value<'a, T>(
    input: &'a Input<T>,
    column: Column,
    problems: &mut Vec<LookupProblem>,
) -> Option<&'a T> {
    let reason = match input {
        Input::Value(value) => return Some(value),
        Input::Empty => LookupUncertainty::Empty,
        Input::DashAsEmpty => LookupUncertainty::DashAsEmpty,
        Input::Unresolved(reason) => LookupUncertainty::Unresolved(*reason),
    };
    problems.push(LookupProblem { column, reason });
    None
}
