use hbs_doc::{Document, ParamLookup, RowId};

use crate::{
    ContextState, Fact, Issue, Outcome, Plan, Reason, Relations, ResourceState, RowKind, Rule,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckSource {
    Studio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    ExplicitWaitTime,
    ActiveResource,
    ReferenceBeforeDefinition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckMatch {
    Applies,
    DoesNotApply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckTarget {
    Row(RowId),
    /// Index in the containing Analysis::relations table.
    ResourceConnection(usize),
    ContextConnection(usize),
    UnknownRoles(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioCheck {
    pub source: CheckSource,
    pub kind: CheckKind,
    pub target: CheckTarget,
    /// Determined(Applies / DoesNotApply), or Undetermined = cannot check.
    pub fact: Fact<CheckMatch>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckSummary {
    pub applies: usize,
    pub does_not_apply: usize,
    pub cannot_check: usize,
}

pub(crate) fn checks_for_plan(
    document: &Document,
    plan: &Plan,
    relations: &Relations,
) -> Vec<StudioCheck> {
    let mut result = Vec::new();
    for (row, planned) in document.rows().iter().zip(&plan.rows) {
        // L48 concerns explicit values only, regardless of classification.
        // Use the same key reader as direct_wait; unresolved is not absence.
        let wait_time = row.params.lookup("waitTime");
        if matches!(wait_time, ParamLookup::Missing) {
            continue;
        }
        match planned.classification.value() {
            None => {
                let mut fact = check(
                    CheckKind::ExplicitWaitTime,
                    CheckTarget::Row(row.id),
                    &planned.classification,
                    |_| CheckMatch::DoesNotApply,
                );
                for assumption in row.params.assumptions {
                    fact.fact.basis.assume(assumption.contract_id());
                }
                if let ParamLookup::Unresolved { reason, .. } = wait_time {
                    fact.fact.outcome = Outcome::Undetermined(vec![Issue {
                        row: Some(row.id),
                        reason: Reason::DocumentInput(reason),
                    }]);
                }
                result.push(fact);
            }
            Some(RowKind::Wait) => {
                if let Some(wait) = &planned.direct_wait {
                    let mut fact = check(
                        CheckKind::ExplicitWaitTime,
                        CheckTarget::Row(row.id),
                        wait,
                        |_| CheckMatch::DoesNotApply,
                    );
                    if let Outcome::Undetermined(issues) = &wait.outcome
                        && issues.iter().any(|issue| {
                            matches!(
                                issue.reason,
                                Reason::EmptyWaitTime | Reason::NonPositiveWaitTime
                            )
                        })
                    {
                        fact.fact.outcome = Outcome::Determined(CheckMatch::Applies);
                    }
                    result.push(fact);
                }
            }
            Some(_) => {}
        }
    }
    for (index, link) in relations.resources.iter().enumerate() {
        result.push(check(
            CheckKind::ActiveResource,
            CheckTarget::ResourceConnection(index),
            &link.state,
            |state| {
                if *state == ResourceState::StopWithoutStart || link.overlaps_previous.is_some() {
                    CheckMatch::Applies
                } else {
                    CheckMatch::DoesNotApply
                }
            },
        ));
    }
    for (index, link) in relations.contexts.iter().enumerate() {
        // Definitions alone are not references; keep their facts in Relations.
        if link.reference.is_none() {
            continue;
        }
        result.push(check(
            CheckKind::ReferenceBeforeDefinition,
            CheckTarget::ContextConnection(index),
            &link.state,
            |state| {
                if *state == ContextState::ReferenceWithoutDefinition {
                    CheckMatch::Applies
                } else {
                    CheckMatch::DoesNotApply
                }
            },
        ));
    }
    // A graph without links is not proof that there were no relevant roles.
    for (index, unknown) in relations.unknown_roles.iter().enumerate() {
        for kind in [
            CheckKind::ActiveResource,
            CheckKind::ReferenceBeforeDefinition,
        ] {
            result.push(check(
                kind,
                CheckTarget::UnknownRoles(index),
                unknown,
                |_| CheckMatch::DoesNotApply,
            ));
        }
    }
    result
}

fn check<T>(
    kind: CheckKind,
    target: CheckTarget,
    source: &Fact<T>,
    derive: impl FnOnce(&T) -> CheckMatch,
) -> StudioCheck {
    let mut basis = source.basis.clone();
    let (rule, contract) = match kind {
        CheckKind::ExplicitWaitTime => {
            basis.assume("HC-189");
            (Rule::ExplicitWaitTimeCondition, "HC-056")
        }
        CheckKind::ActiveResource => (Rule::ActiveResourceCondition, "HC-072"),
        CheckKind::ReferenceBeforeDefinition => (Rule::ReferenceCondition, "HC-109"),
    };
    basis.rule(rule);
    basis.assume(contract);
    StudioCheck {
        source: CheckSource::Studio,
        kind,
        target,
        fact: Fact {
            outcome: match &source.outcome {
                Outcome::Determined(value) => Outcome::Determined(derive(value)),
                Outcome::Undetermined(issues) => Outcome::Undetermined(issues.clone()),
            },
            rows: source.rows.clone(),
            basis,
        },
    }
}
