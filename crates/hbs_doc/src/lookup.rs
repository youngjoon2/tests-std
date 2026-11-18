//! External values are decoded upstream; no hilbench response fields or line-number assumptions.
use std::fmt;

mod indexed;
pub use indexed::*;

use crate::{
    Column, Document, Input, Row, RowId, SlotKey, Uncertainty, has_surrounding_whitespace,
    integer_input,
};

/// Assumptions still unverified with hilbench. HC-188/191 apply by manager decision.
pub const ROW_LOOKUP_ASSUMPTIONS: &[&str] = &["HC-146", "HC-147", "HC-149", "HC-188", "HC-191"];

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

impl Row {
    /// Decoded command name, or the same typed reason used by `Document::lookup`.
    /// HC-191: surrounding whitespace is unreadable, never trimmed or treated as a nonmatch.
    /// Does not change cell readings or diagnostics, or establish command/alias support.
    pub fn command_name(&self) -> Result<&str, LookupUncertainty> {
        let cell = self
            .cell(Column::Command)
            .ok_or(LookupUncertainty::Unavailable)?;
        command_name(cell.input())
    }
}

impl Document {
    /// HC-149 numeric reader; HC-188 ASCII-only command comparison, without alias expansion.
    /// Known mismatching TC/Sequence excludes a row. All other unreadable identities block a
    /// complete answer, even if the command appears different (slot existence is also unknown).
    pub fn lookup(&self, reference: ExternalReference<'_>) -> Result<RowLookup, LookupError> {
        let (slot, command) = read_reference(reference)
            .map_err(|problems| LookupError::UnresolvedReference { problems })?;
        let SlotKey { tc, sequence } = slot;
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
            if let Some(command) = command {
                match row.command_name() {
                    Ok(name) if known_slot && name.eq_ignore_ascii_case(command) => {
                        // HC-188: no Unicode folding/normalization and no alias catalog here.
                        candidates.push(row.id);
                    }
                    Ok(_) => {}
                    Err(reason) => problems.push(LookupProblem {
                        column: Column::Command,
                        reason,
                    }),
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

fn read_reference(
    reference: ExternalReference<'_>,
) -> Result<(SlotKey, Option<&str>), Vec<LookupProblem>> {
    let tc = integer_input(reference_input(reference.tc), false);
    let sequence = integer_input(reference_input(reference.sequence), false);
    let mut problems = Vec::new();
    let tc_value = field_value(&tc, Column::Tc, &mut problems);
    let sequence_value = field_value(&sequence, Column::Sequence, &mut problems);
    let command = reference
        .command
        .map(|value| command_name(reference_input(value)));
    if let Some(Err(reason)) = command {
        problems.push(LookupProblem {
            column: Column::Command,
            reason,
        });
    }
    let (Some(&tc), Some(&sequence)) = (tc_value, sequence_value) else {
        return Err(problems);
    };
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok((SlotKey { tc, sequence }, command.and_then(Result::ok)))
}

fn command_name(input: Input<&str>) -> Result<&str, LookupUncertainty> {
    match input {
        // HC-191: use exactly the HC-149 numeric whitespace predicate on decoded values.
        Input::Value(value) if has_surrounding_whitespace(value) => Err(
            LookupUncertainty::Unresolved(Uncertainty::SurroundingWhitespace),
        ),
        Input::Value(value) => Ok(value),
        Input::Empty => Err(LookupUncertainty::Empty),
        Input::DashAsEmpty => Err(LookupUncertainty::DashAsEmpty),
        Input::Unresolved(reason) => Err(LookupUncertainty::Unresolved(reason)),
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
