#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/evidence.rs"]
mod fixture;

use hbs_catalog::{Catalog, CommandKind, Evidence, EvidenceKind, Knowledge};
use hbs_doc::Document;
use hbs_plan::*;

fn representation(row: &RowEvidence) -> &Fact<EvidenceShape> {
    let EvidenceStatus::Expect {
        representation,
        judgment,
    } = &row.status
    else {
        panic!("expected Expect")
    };
    // 문서 03 §4 L58 / §7 L93, HC-063, Q-52: never the evidence time.
    assert_eq!(
        judgment.outcome,
        Outcome::Undetermined(vec![Issue {
            row: Some(row.row),
            reason: Reason::JudgmentTimeUnspecified
        }])
    );
    assert!(judgment.basis.rules.contains(&Rule::JudgmentTiming));
    assert!(judgment.basis.assumptions.contains(&"HC-063"));
    representation
}

fn has_reason<T>(fact: &Fact<T>, reason: Reason) -> bool {
    matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| issue.reason == reason))
}

#[test]
fn document_03_example_has_three_distinct_shapes_and_missing_kind() {
    let document = Document::from_text(fixture::DOCUMENT);
    let slot = SlotKey { tc: 1, sequence: 1 };
    for (kind, expected, assumption) in [
        (
            EvidenceKind::ReceptionWindow,
            EvidenceShape::ReceptionWindow {
                slot,
                start: PlannedMillis(0),
                end: PlannedMillis(300),
            },
            "HC-205",
        ),
        (
            EvidenceKind::StateCapture,
            EvidenceShape::NearObservationEnd {
                slot,
                observation_end: PlannedMillis(300),
            },
            "HC-206",
        ),
        (
            EvidenceKind::StoredResult,
            EvidenceShape::StoredResult {
                producer: StoredResultProducer::Unspecified,
            },
            "HC-064",
        ),
    ] {
        // 문서 03 §1 L19~L20; §2 L27~L36; §4 L55~L59. 300, never 1000.
        let catalog = fixture::snapshot(fixture::unverified(kind.clone()));
        let analysis = calculate_analysis(&document, Some(&catalog));
        assert_eq!(analysis.evidence.len(), 1);
        let row = &analysis.evidence[0];
        assert_eq!(row.row, document.rows()[2].id);
        assert_eq!(row.kind.value(), Some(&kind));
        let fact = representation(row);
        assert_eq!(fact.value(), Some(&expected));
        assert!(fact.basis.assumptions.contains(&assumption));
        assert_eq!(fact.rows, vec![document.rows()[2].id]);
        assert!(fact.basis.catalog_evidence.iter().any(|e| matches!(e, Evidence::Unverified(b) if b.contracts().any(|id| id.as_str() == "HC-190"))));
        assert_eq!(
            analysis.plan.slots[0]
                .observation
                .value()
                .unwrap()
                .determined_by,
            vec![document.rows()[1].id]
        );
        assert_eq!(
            analysis.plan.inputs.catalog.as_ref().unwrap().commands,
            catalog.commands()
        );
    }
    let analysis = calculate_analysis(&document, Some(&fixture::snapshot(Knowledge::NotProvided)));
    assert!(has_reason(
        representation(&analysis.evidence[0]),
        Reason::EvidenceKindNotProvided
    ));
}

#[test]
fn nonadjacent_members_share_only_their_own_slot_window() {
    let document = Document::from_text(concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "1,1,FakeEvidence,,1000,fake\n",
        "1,2,FakeEvidence,,50,fake\n",
        "1,1,FakeAction,,300,fake\n",
    ));
    let analysis = calculate_analysis(
        &document,
        Some(&fixture::snapshot(Knowledge::known(
            EvidenceKind::ReceptionWindow,
        ))),
    );
    // HC-149, HC-060/061/205: no file-order accumulation or cross-slot frames.
    for (row, sequence, duration) in [
        (&analysis.evidence[0], 1, 300),
        (&analysis.evidence[1], 2, 50),
    ] {
        assert_eq!(
            representation(row).value(),
            Some(&EvidenceShape::ReceptionWindow {
                slot: SlotKey { tc: 1, sequence },
                start: PlannedMillis(0),
                end: PlannedMillis(duration),
            })
        );
    }
}

#[test]
fn uncertain_observation_and_placement_block_only_dependent_shapes() {
    for kind in [EvidenceKind::ReceptionWindow, EvidenceKind::StateCapture] {
        let catalog = fixture::snapshot(Knowledge::known(kind));
        for body in [
            "1,1,FakeAction,,bad,fake\n1,1,FakeEvidence,,1000,fake\n",
            "1,1,FakeEvidence,,1000,fake\n1,,FakeAction,,300,fake\n",
        ] {
            let doc = Document::from_text(&format!(
                "TC#,Sequence,Command,Params,WindowTime,Description\n{body}"
            ));
            let a = calculate_analysis(&doc, Some(&catalog));
            assert!(has_reason(
                representation(&a.evidence[0]),
                Reason::SlotObservationIncomplete(SlotKey { tc: 1, sequence: 1 })
            ));
            assert!(matches!(
                a.plan.slots[0].observation.outcome,
                Outcome::Undetermined(_)
            ));
        }
        let doc = Document::from_text(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,,FakeEvidence,,1,fake\n",
        );
        let a = calculate_analysis(&doc, Some(&catalog));
        assert!(has_reason(
            representation(&a.evidence[0]),
            Reason::EvidenceRowUnplaced
        ));
        assert_eq!(a.plan.order.gaps[0].row, a.evidence[0].row);
    }
    // 문서 03 §4 L59: stored data has no interval to invalidate or manufacture.
    let doc = Document::from_text(&fixture::DOCUMENT.replace(",300,", ",bad,"));
    let a = calculate_analysis(
        &doc,
        Some(&fixture::snapshot(Knowledge::known(
            EvidenceKind::StoredResult,
        ))),
    );
    assert!(matches!(
        representation(&a.evidence[0]).value(),
        Some(EvidenceShape::StoredResult { .. })
    ));
}

#[test]
fn supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded() {
    // HC-190/065; T017 decision 3: kind is independent from name/classification.
    for raw in ["", "FakeFuture🧪\n "] {
        let catalog = fixture::snapshot(Knowledge::known(EvidenceKind::Other(raw.into())));
        let a = calculate_analysis(&Document::from_text(fixture::DOCUMENT), Some(&catalog));
        assert!(has_reason(
            representation(&a.evidence[0]),
            Reason::OtherEvidenceKind(raw.into())
        ));
        assert_eq!(
            a.evidence[0].kind.value(),
            Some(&EvidenceKind::Other(raw.into()))
        );
    }
    for class in [CommandKind::Action, CommandKind::Wait] {
        for kind in [
            EvidenceKind::ReceptionWindow,
            EvidenceKind::StateCapture,
            EvidenceKind::StoredResult,
            EvidenceKind::Other("future".into()),
        ] {
            let catalog = fixture::snapshot(Knowledge::known(kind.clone()));
            let mut commands = catalog.commands().to_vec();
            commands[1].kind = Knowledge::known(class.clone());
            let a = calculate_analysis(
                &Document::from_text(fixture::DOCUMENT),
                Some(&Catalog::new(catalog.versions().clone(), commands)),
            );
            assert_eq!(a.evidence.len(), 1);
            assert_eq!(a.evidence[0].kind.value(), Some(&kind));
            let EvidenceStatus::CannotCheck(fact) = &a.evidence[0].status else {
                panic!("non-Expect represented")
            };
            assert!(has_reason(fact, Reason::ClassificationEvidenceMismatch));
        }
    }
}

#[test]
fn unknown_catalog_command_classification_and_kind_have_distinct_reasons() {
    let doc = Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeEvidence,,1,fake\n",
    );
    let catalog = fixture::snapshot(Knowledge::NotProvided);
    let mut missing_class = catalog.commands().to_vec();
    missing_class[1].kind = Knowledge::NotProvided;
    let mut other_class = catalog.commands().to_vec();
    other_class[1].kind = Knowledge::known(CommandKind::Other("condition wait".into()));
    for (catalog, reason) in [
        (None, Reason::CatalogUnavailable),
        (
            Some(Catalog::new(catalog.versions().clone(), vec![])),
            Reason::CommandMissing,
        ),
        (
            Some(Catalog::new(catalog.versions().clone(), missing_class)),
            Reason::ClassificationNotProvided,
        ),
        (
            Some(Catalog::new(catalog.versions().clone(), other_class)),
            Reason::OtherClassification("condition wait".into()),
        ),
        (
            Some(Catalog::new(
                catalog.versions().clone(),
                vec![catalog.commands()[1].clone(), catalog.commands()[1].clone()],
            )),
            Reason::AmbiguousCommand {
                candidates: vec![0, 1],
            },
        ),
    ] {
        let a = calculate_analysis(&doc, catalog.as_ref());
        assert_eq!(a.evidence.len(), 1);
        let EvidenceStatus::CannotCheck(fact) = &a.evidence[0].status else {
            panic!("unknown classification represented")
        };
        assert!(has_reason(fact, reason));
    }
    let a = calculate_analysis(&doc, Some(&catalog));
    assert!(has_reason(
        representation(&a.evidence[0]),
        Reason::EvidenceKindNotProvided
    ));
}

#[test]
fn suggestive_names_params_and_metadata_never_supply_evidence() {
    let catalog = fixture::snapshot(Knowledge::NotProvided);
    let mut commands = catalog.commands().to_vec();
    commands[1].name = "ExpectFakeDumpRx".into();
    commands[1].lifecycle.role = Knowledge::known("ReceptionWindow".into());
    commands[1].effect = Knowledge::known("StateCapture".into());
    let catalog = Catalog::new(catalog.versions().clone(), commands);
    let document = Document::from_text(
        &fixture::DOCUMENT.replace("FakeEvidence,,", "ExpectFakeDumpRx,evidence=StoredResult,"),
    );
    let a = calculate_analysis(&document, Some(&catalog));
    assert!(has_reason(
        representation(&a.evidence[0]),
        Reason::EvidenceKindNotProvided
    ));
}
