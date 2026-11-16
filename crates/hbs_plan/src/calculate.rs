use std::collections::{BTreeMap, BTreeSet};

use hbs_catalog::Catalog;
use hbs_doc::{Column, Document, HeaderStatus, Input};

use crate::{
    Basis, CatalogInput, ExecutionOrder, Issue, OrderGap, OrderScope, Plan, PlanInputs, Reason,
    Rule, SlotKey, TimeSource, row::plan_row, window::plan_slot,
};

/// Calculate from exact in-memory inputs. `None` is knowledge not yet available;
/// `Some(empty_catalog)` is an available snapshot with no matching commands.
pub fn calculate(document: &Document, catalog: Option<&Catalog>) -> Plan {
    let rows: Vec<_> = document
        .rows()
        .iter()
        .map(|row| plan_row(row, catalog))
        .collect();
    let mut groups: BTreeMap<SlotKey, Vec<usize>> = BTreeMap::new();
    let mut gaps = Vec::new();
    let mut all_tcs_uncertain = false;
    let mut uncertain_tcs = BTreeSet::new();
    let mut uncertain_sequences = BTreeSet::new();
    let mut basis = Basis::default();
    basis.rule(Rule::NumericSlotOrder);
    basis.rule(Rule::FileRowOrder);
    basis.assume("HC-149");
    for (index, row) in rows.iter().enumerate() {
        for assumption in row.tc.assumptions.iter().chain(row.sequence.assumptions) {
            basis.assume(assumption.contract_id());
        }
        if let (Input::Value(tc), Input::Value(sequence)) = (&row.tc.input, &row.sequence.input) {
            groups
                .entry(SlotKey {
                    tc: *tc,
                    sequence: *sequence,
                })
                .or_default()
                .push(index);
        } else {
            let scope = match row.tc.input {
                Input::Value(tc) => {
                    uncertain_tcs.insert(tc);
                    OrderScope::TestCase(tc)
                }
                _ => {
                    if let Input::Value(sequence) = row.sequence.input {
                        uncertain_sequences.insert(sequence);
                    } else {
                        all_tcs_uncertain = true;
                    }
                    OrderScope::AllTestCases
                }
            };
            let mut issues = Vec::new();
            for (column, reading) in [(Column::Tc, &row.tc), (Column::Sequence, &row.sequence)] {
                if !matches!(reading.input, Input::Value(_)) {
                    issues.push(Issue {
                        row: Some(row.id),
                        reason: Reason::IdentityUnavailable {
                            column,
                            input: reading.input.clone(),
                        },
                    });
                }
            }
            gaps.push(OrderGap {
                row: row.id,
                scope,
                issues,
            });
        }
    }
    let legacy = document
        .header()
        .is_some_and(|header| header.status == HeaderStatus::LegacyTimeout);
    let slots = groups
        .iter()
        .map(|(key, indices)| {
            let members: Vec<_> = indices.iter().map(|index| &rows[*index]).collect();
            let scope = if all_tcs_uncertain || uncertain_sequences.contains(&key.sequence) {
                Some(OrderScope::AllTestCases)
            } else if uncertain_tcs.contains(&key.tc) {
                Some(OrderScope::TestCase(key.tc))
            } else {
                None
            };
            plan_slot(*key, &members, scope, legacy)
        })
        .collect();
    Plan {
        source: TimeSource::StudioPlan,
        inputs: PlanInputs {
            document_source: document.source().to_owned(),
            catalog: catalog.map(|catalog| CatalogInput {
                versions: catalog.versions().clone(),
                commands: catalog.commands().to_vec(),
            }),
        },
        order: ExecutionOrder {
            known_slots: groups.into_keys().collect(),
            gaps,
            basis,
        },
        rows,
        slots,
    }
}
