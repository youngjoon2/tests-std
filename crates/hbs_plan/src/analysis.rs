use hbs_catalog::Catalog;
use hbs_doc::Document;

use crate::{
    CheckKind, CheckMatch, CheckSummary, Outcome, Plan, Relations, RowEvidence, StudioCheck,
    calculate, checks::checks_for_plan, evidence::evidence_for_plan, relations::relations_for_plan,
};

/// One owned snapshot: all references in evidence/checks resolve within this result.
/// The exact inputs and original bytes are retained once in `plan.inputs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
    pub plan: Plan,
    pub relations: Relations,
    pub evidence: Vec<RowEvidence>,
    pub checks: Vec<StudioCheck>,
}

/// Pure, total calculation. No runner checks or verdicts are executed.
pub fn calculate_analysis(document: &Document, catalog: Option<&Catalog>) -> Analysis {
    let plan = calculate(document, catalog);
    let relations = relations_for_plan(document, catalog, &plan);
    let evidence = evidence_for_plan(document, catalog, &plan);
    let checks = checks_for_plan(document, &plan, &relations);
    Analysis {
        plan,
        relations,
        evidence,
        checks,
    }
}

impl Analysis {
    /// Zero matches never implies completeness: inspect `cannot_check` as well.
    pub fn check_summary(&self, kind: CheckKind) -> CheckSummary {
        let mut summary = CheckSummary::default();
        for check in self.checks.iter().filter(|check| check.kind == kind) {
            match check.fact.outcome {
                Outcome::Determined(CheckMatch::Applies) => summary.applies += 1,
                Outcome::Determined(CheckMatch::DoesNotApply) => summary.does_not_apply += 1,
                Outcome::Undetermined(_) => summary.cannot_check += 1,
            }
        }
        summary
    }

    pub fn has_unchecked(&self) -> bool {
        self.checks
            .iter()
            .any(|check| matches!(check.fact.outcome, Outcome::Undetermined(_)))
    }
}
