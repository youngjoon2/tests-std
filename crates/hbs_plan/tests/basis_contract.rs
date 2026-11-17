// Unwrap only fixed fake IDs and facts whose documented outcomes are asserted.
#![allow(clippy::unwrap_used)]

#[path = "support/basis.rs"]
mod basis;

use basis::assert_basis_with_t052_gap;
use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, EvidenceKind, Knowledge, Versions,
};
use hbs_doc::Document;
use hbs_plan::{
    Basis, CheckKind, CheckMatch, CheckSource, CheckTarget, DirectWait, DirectWaitSource,
    EvidenceShape, EvidenceStatus, Issue, Outcome, PlannedMillis, Reason, RowKind, Rule, SlotKey,
    StoredResultProducer, calculate, calculate_analysis,
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn unverified(id: &str) -> Evidence {
    Evidence::unverified(ContractId::new(id).unwrap())
}

fn catalog(evidence_kind: EvidenceKind) -> Catalog {
    let commands = [
        ("FakeWait", CommandKind::Wait),
        ("FakeAction", CommandKind::Action),
        ("FakeExpect", CommandKind::Expect),
    ]
    .into_iter()
    .map(|(name, kind)| {
        let mut command = Command::new(name, unverified("HC-159"));
        command.kind = Knowledge::Provided {
            value: kind,
            evidence: unverified("HC-154"),
        };
        // Supply an unused field on Action/Wait too. Merely having this
        // evidence in the snapshot must not add it to order or direct waits.
        command.evidence_kind = Knowledge::Provided {
            value: evidence_kind.clone(),
            evidence: unverified("HC-190"),
        };
        command
    })
    .collect();
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

fn classification_evidence() -> Vec<Evidence> {
    // hbs_plan.md §3/8: lookup policy, supplied name, supplied classification.
    vec![
        unverified("HC-188"),
        unverified("HC-159"),
        unverified("HC-154"),
    ]
}

#[test]
fn classification_assumption_is_independent_of_supplier_evidence_with_t052_gap() {
    let document = Document::from_text(&format!("{HEADER}1,1,FakeWait,,100,fake\n"));
    for evidence in [Evidence::Confirmed, unverified("HC-190")] {
        let original = catalog(EvidenceKind::StoredResult);
        let mut commands = original.commands().to_vec();
        commands[0].kind = Knowledge::Provided {
            value: CommandKind::Wait,
            evidence: evidence.clone(),
        };
        let supplied = Catalog::new(original.versions().clone(), commands);
        let plan = calculate(&document, Some(&supplied));
        let classification = &plan.rows[0].classification;
        assert_eq!(classification.value(), Some(&RowKind::Wait));
        // §3/3.1: CatalogClassification relies on HC-154 regardless of the
        // supplier's verification claim or HC IDs. §3.3: T052 has not yet
        // fixed its omission; the helper only permits that known missing ID.
        assert_basis_with_t052_gap(
            &classification.basis,
            Basis {
                rules: vec![Rule::CatalogClassification],
                assumptions: vec!["HC-146", "HC-147", "HC-154"],
                catalog_evidence: vec![unverified("HC-188"), unverified("HC-159"), evidence],
            },
        );
    }
}

#[test]
fn direct_wait_basis_tracks_only_the_selected_time_source() {
    let catalog = catalog(EvidenceKind::StoredResult);
    for (params, source, duration, rules, assumptions) in [
        (
            "waitTime=50",
            DirectWaitSource::ExplicitParam,
            50,
            vec![Rule::CatalogClassification, Rule::ExplicitDirectWait],
            vec!["HC-146", "HC-147", "HC-150", "HC-154", "HC-189"],
        ),
        (
            "other=1",
            DirectWaitSource::WindowTime,
            100,
            vec![
                Rule::CatalogClassification,
                Rule::WindowTimeDirectWait,
                Rule::WindowTimeInput,
            ],
            vec!["HC-146", "HC-147", "HC-150", "HC-154", "HC-187"],
        ),
    ] {
        // 문서 03 §3 L43~L45; hbs_plan.md §3/6/8: name and Params reading
        // are common; only the chosen time source contributes its basis.
        // Neither slot membership nor the unused evidence kind is needed.
        let document = Document::from_text(&format!("{HEADER}1,1,FakeWait,{params},100,fake\n"));
        let plan = calculate(&document, Some(&catalog));
        let wait = plan.rows[0].direct_wait.as_ref().unwrap();
        assert_eq!(
            wait.value(),
            Some(&DirectWait {
                duration: PlannedMillis(duration),
                source,
            })
        );
        assert_eq!(wait.rows, vec![plan.rows[0].id]);
        assert_basis_with_t052_gap(
            &wait.basis,
            Basis {
                rules,
                assumptions,
                catalog_evidence: classification_evidence(),
            },
        );
    }
}

#[test]
fn execution_and_action_order_have_separate_exact_bases() {
    let document = Document::from_text(&format!(
        "{HEADER}{}",
        concat!(
            "2,1,FakeAction,,77,fake\n",
            "1,2,FakeWait,waitTime=50,100,fake\n",
            "1,2,FakeExpect,,300,fake\n",
            "1,2,FakeAction,,200,fake\n",
        )
    ));
    let plan = calculate(&document, Some(&catalog(EvidenceKind::StoredResult)));
    // 문서 03 §1 L8~L9; hbs_plan.md §3/4/8: numeric keys and file grouping
    // use CSV/header/identity readings, but no command or time knowledge.
    assert_eq!(
        plan.order.known_slots,
        vec![
            SlotKey { tc: 1, sequence: 2 },
            SlotKey { tc: 2, sequence: 1 }
        ]
    );
    assert!(plan.order.gaps.is_empty());
    assert_basis_with_t052_gap(
        &plan.order.basis,
        Basis {
            rules: vec![Rule::NumericSlotOrder, Rule::FileRowOrder],
            assumptions: vec!["HC-146", "HC-147", "HC-149"],
            catalog_evidence: vec![],
        },
    );
    // §4: Wait joins Action file order under HC-153; Expect is excluded.
    // Time parsing and observation rules do not establish this order.
    let order = &plan.slots[0].action_order;
    assert_eq!(order.value(), Some(&vec![plan.rows[1].id, plan.rows[3].id]));
    assert_basis_with_t052_gap(
        &order.basis,
        Basis {
            rules: vec![Rule::FileRowOrder, Rule::CatalogClassification],
            assumptions: vec!["HC-146", "HC-147", "HC-149", "HC-153", "HC-154"],
            catalog_evidence: classification_evidence(),
        },
    );
}

#[test]
fn evidence_shapes_and_judgment_keep_exact_direct_bases() {
    let document = Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,,300,fake\n1,1,FakeExpect,,1000,fake\n"
    ));
    let slot = SlotKey { tc: 1, sequence: 1 };
    for (kind, rule, assumption, expected) in [
        (
            EvidenceKind::ReceptionWindow,
            Rule::ReceptionEvidence,
            Some("HC-205"),
            EvidenceShape::ReceptionWindow {
                slot,
                start: PlannedMillis(0),
                end: PlannedMillis(300),
            },
        ),
        (
            EvidenceKind::StateCapture,
            Rule::StateEvidence,
            Some("HC-206"),
            EvidenceShape::NearObservationEnd {
                slot,
                observation_end: PlannedMillis(300),
            },
        ),
        (
            EvidenceKind::StoredResult,
            Rule::StoredEvidence,
            None,
            EvidenceShape::StoredResult {
                producer: StoredResultProducer::Unspecified,
            },
        ),
    ] {
        let analysis = calculate_analysis(&document, Some(&catalog(kind)));
        let row = analysis
            .evidence
            .iter()
            .find(|row| row.row == analysis.plan.rows[1].id)
            .unwrap();
        let EvidenceStatus::Expect {
            representation,
            judgment,
        } = &row.status
        else {
            panic!("supplied Expect must have separate evidence and judgment facts");
        };
        // 문서 03 §4 L55~L59; hbs_plan.md §3/13: representation carries
        // kind + eligibility + shape, not the indirectly referenced slot basis.
        assert_eq!(representation.value(), Some(&expected));
        assert_eq!(representation.rows, vec![row.row]);
        assert_eq!(row.slot, Some(slot));
        let mut assumptions = vec!["HC-146", "HC-147", "HC-154", "HC-190"];
        assumptions.extend(assumption);
        let mut evidence = classification_evidence();
        evidence.push(unverified("HC-190"));
        assert_basis_with_t052_gap(
            &representation.basis,
            Basis {
                rules: vec![
                    Rule::CatalogEvidence,
                    Rule::CatalogClassification,
                    Rule::EvidenceEligibility,
                    rule,
                ],
                assumptions,
                catalog_evidence: evidence,
            },
        );
        // 문서 03 §4 L58, §7 L93; §13: judgment is independently unknown.
        // HC-063 is "문서 명시"; its optional list presence is not asserted.
        assert_eq!(
            judgment.outcome,
            Outcome::Undetermined(vec![Issue {
                row: Some(row.row),
                reason: Reason::JudgmentTimeUnspecified,
            }])
        );
        assert_basis_with_t052_gap(
            &judgment.basis,
            Basis {
                rules: vec![Rule::CatalogClassification, Rule::JudgmentTiming],
                assumptions: vec!["HC-146", "HC-147", "HC-154"],
                catalog_evidence: classification_evidence(),
            },
        );
    }
}

#[test]
fn studio_wait_checks_preserve_exact_basis_for_each_outcome() {
    let catalog = catalog(EvidenceKind::StoredResult);
    for (value, expected) in [
        ("50", Ok(CheckMatch::DoesNotApply)),
        ("0", Ok(CheckMatch::Applies)),
        ("bad", Err(Reason::WaitTimeNotation)),
    ] {
        // 문서 03 §3 L48; hbs_plan.md §3/14: direct Wait basis plus the
        // explicit condition and HC-189. HC-056 is a document reference.
        let document =
            Document::from_text(&format!("{HEADER}1,1,FakeWait,waitTime={value},100,fake\n"));
        let analysis = calculate_analysis(&document, Some(&catalog));
        let checks: Vec<_> = analysis
            .checks
            .iter()
            .filter(|check| check.kind == CheckKind::ExplicitWaitTime)
            .collect();
        assert_eq!(checks.len(), 1);
        let check = checks[0];
        let row = analysis.plan.rows[0].id;
        assert_eq!(check.source, CheckSource::Studio);
        assert_eq!(check.target, CheckTarget::Row(row));
        assert_eq!(
            check.fact.outcome,
            match expected {
                Ok(value) => Outcome::Determined(value),
                Err(reason) => Outcome::Undetermined(vec![Issue {
                    row: Some(row),
                    reason,
                }]),
            }
        );
        assert_basis_with_t052_gap(
            &check.fact.basis,
            Basis {
                rules: vec![
                    Rule::CatalogClassification,
                    Rule::ExplicitDirectWait,
                    Rule::ExplicitWaitTimeCondition,
                ],
                assumptions: vec!["HC-146", "HC-147", "HC-150", "HC-154", "HC-189"],
                catalog_evidence: classification_evidence(),
            },
        );
    }
}
