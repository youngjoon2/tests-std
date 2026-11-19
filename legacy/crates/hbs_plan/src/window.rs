use hbs_catalog::WaitBehavior;

use crate::{
    Basis, DirectWaitSource, Fact, Issue, Observation, OrderScope, Outcome, PlannedMillis,
    PlannedRow, PlannedSlot, Reason, RowKind, Rule, SlotKey, waits::classification_mismatch,
};

pub(crate) fn plan_slot(
    key: SlotKey,
    rows: &[&PlannedRow],
    placement: Option<OrderScope>,
    legacy: bool,
) -> PlannedSlot {
    let ids: Vec<_> = rows.iter().map(|row| row.id).collect();
    let mut basis = Basis::default();
    basis.rule(Rule::FileRowOrder);
    basis.assume("HC-149");
    let mut issues = Vec::new();
    if let Some(scope) = placement {
        issues.push(Issue {
            row: None,
            reason: Reason::UnplacedRows(scope),
        });
    }
    let mut actions = Vec::new();
    for row in rows {
        basis.merge(&row.classification.basis);
        issues.extend_from_slice(row.classification.issues());
        match row.classification.value() {
            Some(RowKind::Action) => actions.push(row.id),
            Some(RowKind::Wait) => {
                actions.push(row.id);
                basis.assume("HC-153");
            }
            _ => {}
        }
    }
    let action_order = Fact {
        outcome: if issues.is_empty() {
            Outcome::Determined(actions)
        } else {
            Outcome::Undetermined(issues.clone())
        },
        rows: ids.clone(),
        basis: basis.clone(),
    };
    for row in rows {
        basis.merge(&row.window.basis);
        issues.extend_from_slice(row.window.issues());
        if matches!(
            row.wait_behavior.value(),
            Some(WaitBehavior::Conditional { .. })
        ) {
            basis.merge(&row.wait_behavior.basis);
            basis.rule(Rule::ConditionalWaitCycle);
            basis.assume("HC-058");
            issues.push(Issue {
                row: Some(row.id),
                reason: Reason::ConditionalWaitCycleUnspecified,
            });
        }
        if row.direct_wait.is_none()
            && classification_mismatch(&row.classification, &row.wait_behavior)
        {
            basis.merge(&row.conditional_wait_maximum.basis);
            issues.push(Issue {
                row: Some(row.id),
                reason: Reason::ClassificationWaitMismatch,
            });
        }
        if let Some(wait) = &row.direct_wait {
            basis.merge(&wait.basis);
            issues.extend_from_slice(wait.issues());
        }
    }
    if legacy {
        basis.assume("HC-147");
        if !issues
            .iter()
            .any(|issue| issue.reason == Reason::LegacyTimeoutMeaning)
        {
            issues.push(Issue {
                row: None,
                reason: Reason::LegacyTimeoutMeaning,
            });
        }
    }
    let waits: Vec<_> = rows
        .iter()
        .filter(|row| row.classification.value() == Some(&RowKind::Wait))
        .collect();
    if !waits.is_empty() {
        basis.assume("HC-153");
        let supported = rows.len() == 1
            && waits.iter().all(|row| {
                row.direct_wait
                    .as_ref()
                    .and_then(Fact::value)
                    .is_some_and(|wait| wait.source == DirectWaitSource::ExplicitParam)
            });
        if !supported {
            for row in waits {
                issues.push(Issue {
                    row: Some(row.id),
                    reason: Reason::WaitCompositionUnspecified,
                });
            }
        } else {
            basis.rule(Rule::SingleWaitCycle);
        }
    }
    let outcome = if issues.is_empty() {
        observation(rows, &mut basis)
    } else {
        Outcome::Undetermined(issues)
    };
    PlannedSlot {
        key,
        rows: ids.clone(),
        action_order,
        observation: Fact {
            outcome,
            rows: ids,
            basis,
        },
    }
}

fn observation(rows: &[&PlannedRow], basis: &mut Basis) -> Outcome<Observation> {
    // All classification/time uncertainties have been collected before choosing candidates.
    let has_action = rows.iter().any(|row| {
        matches!(
            row.classification.value(),
            Some(RowKind::Action | RowKind::Wait)
        )
    });
    let has_expect = rows
        .iter()
        .any(|row| row.classification.value() == Some(&RowKind::Expect));
    let candidates: Vec<_> = rows
        .iter()
        .filter(|row| {
            if has_action {
                matches!(
                    row.classification.value(),
                    Some(RowKind::Action | RowKind::Wait)
                )
            } else {
                row.classification.value() == Some(&RowKind::Expect)
            }
        })
        .collect();
    let maximum = candidates
        .iter()
        .filter_map(|row| row.window.value().map(|duration| duration.0))
        .max();
    let Some(maximum) = maximum else {
        // No default duration even if future callers extend the row classification vocabulary.
        return Outcome::Undetermined(vec![Issue {
            row: None,
            reason: Reason::WaitCompositionUnspecified,
        }]);
    };
    if has_action {
        basis.assume("HC-151");
    }
    let (duration, rule, determined_by) = if has_action && maximum == 0 {
        basis.assume("HC-152");
        if has_expect {
            (
                5,
                Rule::ActionExpectZeroMinimum,
                rows.iter().map(|row| row.id).collect(),
            )
        } else {
            (
                0,
                Rule::ActionOnlyZero,
                candidates.iter().map(|row| row.id).collect(),
            )
        }
    } else {
        let winners = candidates
            .iter()
            .filter(|row| row.window.value() == Some(&PlannedMillis(maximum)))
            .map(|row| row.id)
            .collect();
        (
            maximum,
            if has_action {
                Rule::ActionMaximum
            } else {
                Rule::ExpectMaximum
            },
            winners,
        )
    };
    basis.rule(rule);
    Outcome::Determined(Observation {
        duration: PlannedMillis(duration),
        rule,
        determined_by,
    })
}
