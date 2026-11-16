use hbs_catalog::{Catalog, Knowledge, WaitBehavior};
use hbs_doc::{Input, ParamLookup, ParamValue, Row, Uncertainty};

use crate::{
    Basis, ConditionalWaitMaximum, ConditionalWaitSemantics, Fact, Outcome, PlannedMillis, Reason,
    RowKind, Rule, TimeSource,
    row::{fact, supplied_command},
};

pub(crate) fn supplied_wait_behavior(row: &Row, catalog: Option<&Catalog>) -> Fact<WaitBehavior> {
    let mut basis = Basis::default();
    basis.rule(Rule::CatalogWaitBehavior);
    basis.assume("HC-213");
    let value = (|| {
        let command = supplied_command(row, catalog, &mut basis)?;
        match &command.wait_behavior {
            Knowledge::NotProvided => Err(Reason::WaitBehaviorNotProvided),
            Knowledge::Provided { value, evidence } => {
                basis.evidence(evidence);
                Ok(value.clone())
            }
        }
    })();
    fact(row, basis, value)
}

pub(crate) fn classification_mismatch(
    classification: &Fact<RowKind>,
    behavior: &Fact<WaitBehavior>,
) -> bool {
    matches!(
        (classification.value(), behavior.value()),
        (Some(RowKind::Wait), Some(WaitBehavior::Conditional { .. }))
            | (
                Some(RowKind::Action | RowKind::Expect),
                Some(WaitBehavior::Direct)
            )
    )
}

pub(crate) fn direct_wait_issue(
    classification: &Fact<RowKind>,
    behavior: &Fact<WaitBehavior>,
) -> Option<Reason> {
    if classification_mismatch(classification, behavior) {
        Some(Reason::ClassificationWaitMismatch)
    } else if let Some(WaitBehavior::Other(raw)) = behavior.value() {
        Some(Reason::OtherWaitBehavior(raw.clone()))
    } else {
        None
    }
}

pub(crate) fn conditional_maximum(
    row: &Row,
    classification: &Fact<RowKind>,
    behavior: &Fact<WaitBehavior>,
) -> Fact<ConditionalWaitMaximum> {
    let mut basis = behavior.basis.clone();
    basis.merge(&classification.basis);
    basis.rule(Rule::WaitClassificationCompatibility);
    // Preserve lookup failures without replacing them with a classification failure.
    let supplied = match &behavior.outcome {
        Outcome::Determined(value) => value,
        Outcome::Undetermined(issues) => {
            return Fact {
                outcome: Outcome::Undetermined(issues.clone()),
                rows: vec![row.id],
                basis,
            };
        }
    };
    if classification_mismatch(classification, behavior) {
        return fact(row, basis, Err(Reason::ClassificationWaitMismatch));
    }
    let key = match supplied {
        WaitBehavior::Direct => {
            return fact(row, basis, Err(Reason::DirectWaitHasNoConditionalMaximum));
        }
        WaitBehavior::Other(raw) => {
            return fact(row, basis, Err(Reason::OtherWaitBehavior(raw.clone())));
        }
        WaitBehavior::Conditional { timeout_param } => timeout_param,
    };
    basis.rule(Rule::ConditionalWaitMaximum);
    basis.assume("HC-057");
    basis.assume("HC-214");
    for assumption in row.params.assumptions {
        basis.assume(assumption.contract_id());
    }
    // Exact supplied spelling, including whitespace/Unicode. No allowed-key filter.
    let maximum = match row.params.lookup(key) {
        ParamLookup::Missing => Err(Reason::MissingConditionalWaitParam(key.clone())),
        ParamLookup::Ambiguous(_) => Err(Reason::AmbiguousConditionalWaitParam(key.clone())),
        ParamLookup::Unresolved { reason, .. } => Err(Reason::DocumentInput(reason)),
        ParamLookup::Unique(pair) => {
            wait_value(&pair.value).map_err(|reason| reason.conditional_reason())
        }
    };
    fact(
        row,
        basis,
        maximum.map(|upper_bound| ConditionalWaitMaximum {
            upper_bound,
            source: TimeSource::StudioPlan,
            semantics: ConditionalWaitSemantics::UpperBoundMayCompleteEarlier,
        }),
    )
}

/// HC-189 and HC-214 share a notation, but expose separate direct/maximum reasons.
pub(crate) enum WaitValueIssue {
    Empty,
    Document(Uncertainty),
    NonPositive,
    Notation,
    Overflow,
}

impl WaitValueIssue {
    pub(crate) fn direct_reason(self) -> Reason {
        match self {
            Self::Empty => Reason::EmptyWaitTime,
            Self::Document(reason) => Reason::DocumentInput(reason),
            Self::NonPositive => Reason::NonPositiveWaitTime,
            Self::Notation => Reason::WaitTimeNotation,
            Self::Overflow => Reason::WaitTimeOverflow,
        }
    }

    fn conditional_reason(self) -> Reason {
        match self {
            Self::Empty => Reason::EmptyConditionalWaitMaximum,
            Self::Document(reason) => Reason::DocumentInput(reason),
            Self::NonPositive => Reason::NonPositiveConditionalWaitMaximum,
            Self::Notation => Reason::ConditionalWaitMaximumNotation,
            Self::Overflow => Reason::ConditionalWaitMaximumOverflow,
        }
    }
}

pub(crate) fn wait_value(value: &Input<ParamValue>) -> Result<PlannedMillis, WaitValueIssue> {
    let text = match value {
        Input::Empty | Input::DashAsEmpty => return Err(WaitValueIssue::Empty),
        Input::Unresolved(reason) => return Err(WaitValueIssue::Document(*reason)),
        Input::Value(ParamValue::ZeroLiteral) => return Err(WaitValueIssue::NonPositive),
        Input::Value(ParamValue::FalseLiteral) => return Err(WaitValueIssue::Notation),
        Input::Value(ParamValue::Text(text)) => text,
    };
    if text.is_empty() {
        return Err(WaitValueIssue::Empty);
    }
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(WaitValueIssue::Notation);
    }
    match text.parse::<u64>() {
        Ok(0) => Err(WaitValueIssue::NonPositive),
        Ok(ms) => Ok(PlannedMillis(ms)),
        Err(_) => Err(WaitValueIssue::Overflow),
    }
}
