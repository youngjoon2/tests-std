#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/evidence.rs"]
mod fixture;

use hbs_catalog::{Catalog, CommandKind, CommandRole, EvidenceKind, Knowledge};
use hbs_doc::Document;
use hbs_plan::*;

struct Generator(u64);
impl Generator {
    fn next(&mut self, limit: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % limit
    }
}

fn assert_fact<T>(fact: &Fact<T>, document: &Document) {
    assert!(fact.rows.iter().all(|id| document.row(*id).is_some()));
    assert!(!fact.basis.rules.is_empty());
    if let Outcome::Undetermined(issues) = &fact.outcome {
        assert!(!issues.is_empty());
        assert!(
            issues
                .iter()
                .all(|issue| issue.row.is_none_or(|id| document.row(id).is_some()))
        );
    }
}

#[test]
fn arbitrary_bounded_inputs_preserve_totality_determinism_and_explicit_unknowns() {
    // interfaces.md 4.6 / I4/I5; 384 independent cases, <= 20 pieces, <= 6 commands.
    let mut rng = Generator(17017);
    let pieces = [
        "\0",
        "한글🧪",
        "\u{feff}",
        "\r\n",
        "\"",
        ",",
        "# fake\n",
        " ",
        "1,1,FakeAction,key=FAKE-A,300,fake\n",
        "1,1,FakeEvidence,key=FAKE-A,1000,fake\n",
        "1,,FakeAction,key=FAKE-A,0,fake\n",
        "1,2,FakeEvidence,waitTime=0,0,fake\n",
        "1,2, FakeEvidence,waitTime=1.5,bad,fake\n",
        "1,3,Unknown,,0,fake\n",
        "1,1,FakeAction,\"open\n",
    ];
    for case in 0..384 {
        let mut source = if rng.next(2) == 0 {
            fixture::DOCUMENT.to_owned()
        } else {
            String::new()
        };
        for _ in 0..rng.next(21) {
            source.push_str(pieces[rng.next(pieces.len())]);
        }
        let document = Document::from_text(&source);
        let base = fixture::snapshot(Knowledge::NotProvided);
        let mut commands = Vec::new();
        for index in 0..rng.next(7) {
            let mut command = base.commands()[rng.next(2)].clone();
            command.kind = match rng.next(5) {
                0 => Knowledge::NotProvided,
                1 => Knowledge::known(CommandKind::Action),
                2 => Knowledge::known(CommandKind::Expect),
                3 => Knowledge::known(CommandKind::Wait),
                _ => Knowledge::known(CommandKind::Other("future".into())),
            };
            command.evidence_kind = match (case + index) % 5 {
                0 => Knowledge::NotProvided,
                choice => {
                    let kind = match choice {
                        1 => EvidenceKind::ReceptionWindow,
                        2 => EvidenceKind::StateCapture,
                        3 => EvidenceKind::StoredResult,
                        _ => EvidenceKind::Other(" raw 🧪\n".into()),
                    };
                    if rng.next(2) == 0 {
                        Knowledge::known(kind)
                    } else {
                        fixture::unverified(kind)
                    }
                }
            };
            command.roles = match rng.next(6) {
                0 => Knowledge::NotProvided,
                1 => Knowledge::known(vec![]),
                2 => Knowledge::known(vec![CommandRole::ResourceStart]),
                3 => Knowledge::known(vec![CommandRole::ResourceStop]),
                4 => Knowledge::known(vec![CommandRole::ContextReference]),
                _ => Knowledge::known(vec![CommandRole::Other("future role".into())]),
            };
            command.lifecycle.context_param = Knowledge::known("key".into());
            commands.push(command);
        }
        let catalog = Catalog::new(base.versions().clone(), commands);
        let catalog = if rng.next(5) == 0 {
            None
        } else {
            Some(&catalog)
        };
        let a = calculate_analysis(&document, catalog);
        assert_eq!(a, calculate_analysis(&document, catalog), "case {case}");
        assert_eq!(a.plan.inputs.document_source, source);
        assert_eq!(document.source(), source);
        assert!(a.evidence.len() <= document.rows().len());
        assert!(a.checks.len() <= document.rows().len() * 4);
        for row in &a.evidence {
            assert_fact(&row.kind, &document);
            match &row.status {
                EvidenceStatus::Expect {
                    representation,
                    judgment,
                } => {
                    assert_fact(representation, &document);
                    assert_fact(judgment, &document);
                    assert!(
                        matches!(&judgment.outcome, Outcome::Undetermined(issues) if issues[0].reason == Reason::JudgmentTimeUnspecified)
                    );
                    assert_eq!(
                        a.plan
                            .rows
                            .iter()
                            .find(|p| p.id == row.row)
                            .unwrap()
                            .classification
                            .value(),
                        Some(&RowKind::Expect)
                    );
                    assert_eq!(representation.rows.len(), 1);
                }
                EvidenceStatus::CannotCheck(fact) => {
                    assert_fact(fact, &document);
                    assert!(matches!(fact.outcome, Outcome::Undetermined(_)));
                }
            }
        }
        for check in &a.checks {
            assert_fact(&check.fact, &document);
        }
        assert_eq!(
            a.has_unchecked(),
            a.checks
                .iter()
                .any(|c| matches!(c.fact.outcome, Outcome::Undetermined(_)))
        );
    }
}

#[test]
fn generated_evidence_follows_document_window_oracle_not_expect_cell() {
    // Independent numeric oracle: 文書 03 §1 L14/L16/L19 and HC-205/206.
    let mut rng = Generator(17018);
    for _ in 0..96 {
        let first = [0, 10, 100, 300][rng.next(4)];
        let second = [0, 20, 200, 400][rng.next(4)];
        let window = if first == 0 && second == 0 {
            5
        } else {
            first.max(second)
        };
        let source = format!(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeAction,,{first},fake\n1,1,FakeAction,,{second},fake\n1,1,FakeEvidence,,1000,fake\n"
        );
        for kind in [EvidenceKind::ReceptionWindow, EvidenceKind::StateCapture] {
            let a = calculate_analysis(
                &Document::from_text(&source),
                Some(&fixture::snapshot(fixture::unverified(kind.clone()))),
            );
            let EvidenceStatus::Expect { representation, .. } = &a.evidence[0].status else {
                panic!("missing evidence")
            };
            let slot = SlotKey { tc: 1, sequence: 1 };
            let expected = if kind == EvidenceKind::ReceptionWindow {
                EvidenceShape::ReceptionWindow {
                    slot,
                    start: PlannedMillis(0),
                    end: PlannedMillis(window),
                }
            } else {
                EvidenceShape::NearObservationEnd {
                    slot,
                    observation_end: PlannedMillis(window),
                }
            };
            assert_eq!(representation.value(), Some(&expected));
        }
    }
}

#[test]
fn a_large_shared_unknown_slot_does_not_duplicate_all_observation_causes_per_expect() {
    // Small structural test, no timing threshold: shared provenance avoids N*N output.
    for count in [16, 64] {
        let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
        for _ in 0..count {
            source.push_str("1,1,FakeEvidence,,bad,fake\n");
        }
        let a = calculate_analysis(
            &Document::from_text(&source),
            Some(&fixture::snapshot(Knowledge::known(
                EvidenceKind::ReceptionWindow,
            ))),
        );
        assert_eq!(a.evidence.len(), count);
        for row in &a.evidence {
            let EvidenceStatus::Expect { representation, .. } = &row.status else {
                panic!("missing evidence")
            };
            assert_eq!(representation.rows.len(), 1);
            assert!(
                matches!(&representation.outcome, Outcome::Undetermined(issues) if issues.len() == 1 && issues[0].reason == Reason::SlotObservationIncomplete(SlotKey { tc: 1, sequence: 1 }))
            );
        }
    }
}
