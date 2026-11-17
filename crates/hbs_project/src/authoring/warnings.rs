use super::*;
use crate::derived::{CatalogGeneration, DerivedResult};
use hbs_doc::RowId;
use hbs_plan::{DirectWaitSource, Issue, Outcome, RowKind};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitWarning {
    pub row: RowId,
    pub source: SourceLocation,
    pub slot: SourceLocation,
    pub inherited_window: String,
    /// Studio warning, with supplied classification still unverified (HC-154).
    pub basis: hbs_plan::Basis,
}
impl WaitWarning {
    pub const NOTICE: &'static str =
        "Studio 경고: 슬롯 창이 직접 대기값으로 사용됨 (문서 03 §3 L43~L44, HC-154, 연동 미검증)";
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UncheckedWait {
    pub row: RowId,
    pub issues: Vec<Issue>,
}

#[derive(Clone, Debug)]
pub enum WaitWarnings {
    NoPlan(Arc<PlanError>),
    Pending,
    Stale,
    Ready {
        stamp: RevisionStamp,
        catalog_generation: CatalogGeneration,
        warnings: Vec<WaitWarning>,
        cannot_check: Vec<UncheckedWait>,
    },
}

impl AuthoringSnapshot {
    /// Pure background calculation; never mix a previous analysis with the current map.
    pub fn wait_warnings(&self, derived: Option<&DerivedResult>) -> WaitWarnings {
        let plan = match &self.plan {
            Ok(plan) => plan,
            Err(error) => return WaitWarnings::NoPlan(error.clone()),
        };
        let Some(derived) = derived else {
            return WaitWarnings::Pending;
        };
        if derived.stamp != plan.stamp {
            return WaitWarnings::Stale;
        }
        let mappings: HashMap<_, _> = plan
            .csv
            .rows
            .iter()
            .map(|row| (row.csv_line, row))
            .collect();
        let mut warnings = Vec::new();
        let mut cannot_check = Vec::new();
        for row in &derived.analysis.plan.rows {
            let classification = match &row.classification.outcome {
                Outcome::Determined(kind) => kind,
                Outcome::Undetermined(issues) => {
                    cannot_check.push(UncheckedWait {
                        row: row.id,
                        issues: issues.clone(),
                    });
                    continue;
                }
            };
            if *classification != RowKind::Wait {
                continue;
            }
            let Some(wait) = &row.direct_wait else {
                continue;
            };
            let direct = match &wait.outcome {
                Outcome::Determined(direct) => direct,
                Outcome::Undetermined(issues) => {
                    cannot_check.push(UncheckedWait {
                        row: row.id,
                        issues: issues.clone(),
                    });
                    continue;
                }
            };
            if direct.source != DirectWaitSource::WindowTime {
                continue;
            }
            let Some(mapping) = mappings.get(&row.line) else {
                continue;
            };
            let hbs_script::WindowOrigin::Slot { line } = mapping.window else {
                continue;
            };
            if let Some(slot) = self.source.lines().get(line - 1)
                && let hbs_script::LineKind::Slot {
                    window: Some(window),
                    ..
                } = &slot.kind
                && let Some(id) = self.source.line_id(line)
                && let Ok(source) = self.locate_row(&plan.stamp, row.id)
            {
                warnings.push(WaitWarning {
                    row: row.id,
                    source,
                    slot: SourceLocation {
                        line: id,
                        number: line,
                    },
                    inherited_window: window.clone(),
                    basis: wait.basis.clone(),
                });
            }
        }
        WaitWarnings::Ready {
            stamp: plan.stamp.clone(),
            catalog_generation: derived.catalog_generation.clone(),
            warnings,
            cannot_check,
        }
    }
}
