use std::collections::HashMap;

use hbs_catalog::{Catalog, EvidenceKind, Knowledge};
use hbs_doc::{Document, RowId};

use crate::{
    Basis, Fact, Issue, Outcome, Plan, PlannedMillis, PlannedSlot, Reason, RowKind, Rule, SlotKey,
    row::supplied_command,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceShape {
    /// Offsets relative to this slot only, never an accumulated or measured clock.
    ReceptionWindow {
        slot: SlotKey,
        start: PlannedMillis,
        end: PlannedMillis,
    },
    /// The number is the observation boundary, NOT an exact capture timestamp.
    NearObservationEnd {
        slot: SlotKey,
        observation_end: PlannedMillis,
    },
    /// No interval. The supplier does not identify the other endpoint.
    StoredResult { producer: StoredResultProducer },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredResultProducer {
    Unspecified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceStatus {
    Expect {
        /// Three known shapes or Undetermined(reason), never an invented kind.
        representation: Fact<EvidenceShape>,
        /// Always Undetermined(JudgmentTimeUnspecified), HC-063 / Q-52.
        /// Unit deliberately cannot carry a timestamp or evidence interval.
        judgment: Fact<()>,
    },
    /// Unknown classification or supplied kind on a known non-Expect row.
    /// No evidence representation is manufactured in either case.
    CannotCheck(Fact<()>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowEvidence {
    pub row: RowId,
    /// Shared observation provenance lives in Analysis::plan.slots, once per slot.
    pub slot: Option<SlotKey>,
    /// Supplier kind, Other raw text, lookup failure or NotProvided, with evidence.
    pub kind: Fact<EvidenceKind>,
    pub status: EvidenceStatus,
}

pub(crate) fn evidence_for_plan(
    document: &Document,
    catalog: Option<&Catalog>,
    plan: &Plan,
) -> Vec<RowEvidence> {
    let slots: HashMap<_, _> = plan
        .slots
        .iter()
        .flat_map(|slot| slot.rows.iter().map(move |row| (*row, slot)))
        .collect();
    let mut result = Vec::new();
    for (row, planned) in document.rows().iter().zip(&plan.rows) {
        let mut basis = Basis::default();
        basis.rule(Rule::CatalogEvidence);
        basis.assume("HC-190");
        let supplied =
            supplied_command(row, catalog, &mut basis).and_then(|command| {
                match &command.evidence_kind {
                    Knowledge::NotProvided => Err(Reason::EvidenceKindNotProvided),
                    Knowledge::Provided { value, evidence } => {
                        basis.evidence(evidence);
                        Ok(value.clone())
                    }
                }
            });
        let kind = row_fact(row.id, basis, supplied);
        let classification = planned.classification.value();
        if matches!(classification, Some(RowKind::Action | RowKind::Wait)) && kind.value().is_none()
        {
            continue;
        }
        let slot = slots.get(&row.id).copied();
        let mut basis = kind.basis.clone();
        basis.merge(&planned.classification.basis);
        basis.rule(Rule::EvidenceEligibility);
        let status = match classification {
            Some(RowKind::Expect) => {
                let representation = representation(row.id, &kind, slot, basis);
                let mut basis = planned.classification.basis.clone();
                basis.rule(Rule::JudgmentTiming);
                basis.assume("HC-063");
                EvidenceStatus::Expect {
                    representation,
                    judgment: row_fact(row.id, basis, Err(Reason::JudgmentTimeUnspecified)),
                }
            }
            Some(_) => EvidenceStatus::CannotCheck(row_fact(
                row.id,
                basis,
                Err(Reason::ClassificationEvidenceMismatch),
            )),
            None => EvidenceStatus::CannotCheck(Fact {
                outcome: Outcome::Undetermined(planned.classification.issues().to_vec()),
                rows: vec![row.id],
                basis,
            }),
        };
        result.push(RowEvidence {
            row: row.id,
            slot: slot.map(|slot| slot.key),
            kind,
            status,
        });
    }
    result
}

fn representation(
    row: RowId,
    kind: &Fact<EvidenceKind>,
    slot: Option<&PlannedSlot>,
    mut basis: Basis,
) -> Fact<EvidenceShape> {
    let value = match &kind.outcome {
        Outcome::Undetermined(issues) => {
            return Fact {
                outcome: Outcome::Undetermined(issues.clone()),
                rows: vec![row],
                basis,
            };
        }
        Outcome::Determined(value) => value,
    };
    let value = match value {
        EvidenceKind::Other(raw) => Err(Reason::OtherEvidenceKind(raw.clone())),
        EvidenceKind::StoredResult => {
            basis.rule(Rule::StoredEvidence);
            basis.assume("HC-064");
            Ok(EvidenceShape::StoredResult {
                producer: StoredResultProducer::Unspecified,
            })
        }
        EvidenceKind::ReceptionWindow | EvidenceKind::StateCapture => {
            let reception = *value == EvidenceKind::ReceptionWindow;
            if reception {
                basis.rule(Rule::ReceptionEvidence);
                for id in ["HC-060", "HC-061", "HC-205"] {
                    basis.assume(id);
                }
            } else {
                basis.rule(Rule::StateEvidence);
                for id in ["HC-062", "HC-206"] {
                    basis.assume(id);
                }
            }
            match slot {
                None => Err(Reason::EvidenceRowUnplaced),
                Some(slot) => match slot.observation.value() {
                    None => Err(Reason::SlotObservationIncomplete(slot.key)),
                    Some(observation) => Ok(if reception {
                        EvidenceShape::ReceptionWindow {
                            slot: slot.key,
                            start: PlannedMillis(0),
                            end: observation.duration,
                        }
                    } else {
                        EvidenceShape::NearObservationEnd {
                            slot: slot.key,
                            observation_end: observation.duration,
                        }
                    }),
                },
            }
        }
    };
    row_fact(row, basis, value)
}

fn row_fact<T>(row: RowId, basis: Basis, value: Result<T, Reason>) -> Fact<T> {
    Fact {
        outcome: match value {
            Ok(value) => Outcome::Determined(value),
            Err(reason) => Outcome::Undetermined(vec![Issue {
                row: Some(row),
                reason,
            }]),
        },
        rows: vec![row],
        basis,
    }
}
