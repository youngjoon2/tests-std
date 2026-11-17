use hbs_catalog::{Catalog, Command, CommandKind, Knowledge, Lookup};
use hbs_doc::{Column, Input, LookupUncertainty, ParamLookup, Row, Uncertainty};

use crate::{
    Basis, DirectWait, DirectWaitSource, Fact, Issue, Outcome, PlannedMillis, PlannedRow, Reason,
    RowKind, Rule,
    waits::{conditional_maximum, direct_wait_issue, supplied_wait_behavior, wait_value},
};

pub(crate) fn plan_row(row: &Row, catalog: Option<&Catalog>) -> PlannedRow {
    let command = row.cell(Column::Command).map(|cell| match cell.input() {
        Input::Value(text) => Input::Value(text.to_owned()),
        Input::Empty => Input::Empty,
        Input::DashAsEmpty => Input::DashAsEmpty,
        Input::Unresolved(reason) => Input::Unresolved(reason),
    });
    let classification = classify(row, catalog);
    let wait_behavior = supplied_wait_behavior(row, catalog);
    let conditional_wait_maximum = conditional_maximum(row, &classification, &wait_behavior);
    let window = window_time(row);
    let direct_wait = if classification.value() == Some(&RowKind::Wait) {
        Some(match direct_wait_issue(&classification, &wait_behavior) {
            Some(reason) => {
                let mut basis = classification.basis.clone();
                basis.merge(&wait_behavior.basis);
                basis.rule(Rule::WaitClassificationCompatibility);
                fact(row, basis, Err(reason))
            }
            None => {
                let mut wait = direct_wait(row, &classification, &window);
                if wait_behavior.value().is_some() {
                    wait.basis.merge(&wait_behavior.basis);
                }
                wait
            }
        })
    } else {
        None
    };
    PlannedRow {
        id: row.id,
        line: row.line,
        span: row.span,
        tc: row.tc.clone(),
        sequence: row.sequence.clone(),
        command,
        window_time: row.window_time.clone(),
        classification,
        window,
        direct_wait,
        wait_behavior,
        conditional_wait_maximum,
    }
}

fn classify(row: &Row, catalog: Option<&Catalog>) -> Fact<RowKind> {
    let mut basis = Basis::default();
    basis.rule(Rule::CatalogClassification);
    basis.assume("HC-154");
    let result = (|| {
        let command = supplied_command(row, catalog, &mut basis)?;
        match &command.kind {
            Knowledge::NotProvided => Err(Reason::ClassificationNotProvided),
            Knowledge::Provided { value, evidence } => {
                basis.evidence(evidence);
                match value {
                    CommandKind::Action => Ok(RowKind::Action),
                    CommandKind::Expect => Ok(RowKind::Expect),
                    CommandKind::Wait => Ok(RowKind::Wait),
                    CommandKind::Other(value) => Err(Reason::OtherClassification(value.clone())),
                }
            }
        }
    })();
    fact(row, basis, result)
}

/// One name reader and lookup for classification, roles and evidence kinds.
pub(crate) fn supplied_command<'a>(
    row: &Row,
    catalog: Option<&'a Catalog>,
    basis: &mut Basis,
) -> Result<&'a Command, Reason> {
    if let Some(cell) = row.cell(Column::Command) {
        for assumption in cell.assumptions() {
            basis.assume(assumption.contract_id());
        }
    }
    let name = row.command_name().map_err(|reason| match reason {
        LookupUncertainty::Unavailable => Reason::CommandCellUnavailable,
        LookupUncertainty::Empty | LookupUncertainty::DashAsEmpty => Reason::CommandCellEmpty,
        LookupUncertainty::Unresolved(reason) => {
            if reason == Uncertainty::SurroundingWhitespace {
                basis.assume("HC-191");
            }
            Reason::DocumentInput(reason)
        }
    })?;
    let catalog = catalog.ok_or(Reason::CatalogUnavailable)?;
    basis.evidence(&catalog.matching_evidence());
    match catalog.lookup(name) {
        Lookup::Missing => Err(Reason::CommandMissing),
        Lookup::Ambiguous(matches) => {
            for matched in &matches {
                for name in &matched.names {
                    basis.evidence(name.evidence);
                }
            }
            Err(Reason::AmbiguousCommand {
                candidates: matches.iter().map(|item| item.command_index).collect(),
            })
        }
        Lookup::Unique(matched) => {
            for name in &matched.names {
                basis.evidence(name.evidence);
            }
            Ok(matched.command)
        }
    }
}

fn window_time(row: &Row) -> Fact<PlannedMillis> {
    let mut basis = Basis::default();
    basis.rule(Rule::WindowTimeInput);
    for assumption in row.window_time.assumptions {
        basis.assume(assumption.contract_id());
    }
    let value = match row.window_time.input {
        Input::Value(ms) => Ok(PlannedMillis(ms)),
        Input::Empty | Input::DashAsEmpty => {
            basis.rule(Rule::EmptyWindowTimeIsZero);
            basis.assume("HC-020");
            if row.window_time.input == Input::DashAsEmpty {
                basis.assume("HC-148");
            }
            Ok(PlannedMillis(0))
        }
        Input::Unresolved(hbs_doc::Uncertainty::LegacyTimeoutMeaning) => {
            basis.assume("HC-147");
            Err(Reason::LegacyTimeoutMeaning)
        }
        Input::Unresolved(reason) => Err(Reason::DocumentInput(reason)),
    };
    fact(row, basis, value)
}

fn direct_wait(
    row: &Row,
    classification: &Fact<RowKind>,
    window: &Fact<PlannedMillis>,
) -> Fact<DirectWait> {
    let mut basis = classification.basis.clone();
    for assumption in row.params.assumptions {
        basis.assume(assumption.contract_id());
    }
    match row.params.lookup("waitTime") {
        ParamLookup::Missing => {
            basis.rule(Rule::WindowTimeDirectWait);
            basis.merge(&window.basis);
            Fact {
                outcome: match &window.outcome {
                    Outcome::Determined(duration) => Outcome::Determined(DirectWait {
                        duration: *duration,
                        source: DirectWaitSource::WindowTime,
                    }),
                    Outcome::Undetermined(issues) => Outcome::Undetermined(issues.clone()),
                },
                rows: vec![row.id],
                basis,
            }
        }
        ParamLookup::Unique(pair) => {
            basis.rule(Rule::ExplicitDirectWait);
            basis.assume("HC-189");
            let value = wait_value(&pair.value).map_err(|reason| reason.direct_reason());
            fact(
                row,
                basis,
                value.map(|duration| DirectWait {
                    duration,
                    source: DirectWaitSource::ExplicitParam,
                }),
            )
        }
        ParamLookup::Ambiguous(_) => fact(row, basis, Err(Reason::AmbiguousWaitTime)),
        ParamLookup::Unresolved { reason, .. } => {
            fact(row, basis, Err(Reason::DocumentInput(reason)))
        }
    }
}

pub(crate) fn fact<T>(row: &Row, basis: Basis, value: Result<T, Reason>) -> Fact<T> {
    Fact {
        outcome: match value {
            Ok(value) => Outcome::Determined(value),
            Err(reason) => Outcome::Undetermined(vec![Issue {
                row: Some(row.id),
                reason,
            }]),
        },
        rows: vec![row.id],
        basis,
    }
}
