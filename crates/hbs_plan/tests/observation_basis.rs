// Unwrap only fixed fixture IDs and documented, determined observations.
#![allow(clippy::unwrap_used)]

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::Document;
use hbs_plan::{Basis, Issue, Outcome, Plan, PlannedMillis, Reason, Rule, calculate};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn unverified(id: &str) -> Evidence {
    Evidence::unverified(ContractId::new(id).unwrap())
}

fn plan_without_wait_behavior(rows: &str) -> Plan {
    let commands = [
        ("FakeWait", Some(CommandKind::Wait)),
        ("FakeAction", Some(CommandKind::Action)),
        ("FakeExpect", Some(CommandKind::Expect)),
        ("FakeUnknown", None),
    ]
    .into_iter()
    .map(|(name, kind)| {
        let mut command = Command::new(name, unverified("HC-159"));
        if let Some(kind) = kind {
            command.kind = Knowledge::Provided {
                value: kind,
                evidence: unverified("HC-154"),
            };
        }
        command.wait_behavior = Knowledge::NotProvided;
        command
    })
    .collect();
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    );
    let document = Document::from_text(&format!("{HEADER}{rows}"));
    let plan = calculate(&document, Some(&catalog));
    for row in &plan.rows {
        assert_eq!(
            row.wait_behavior.outcome,
            Outcome::Undetermined(vec![Issue {
                row: Some(row.id),
                reason: Reason::WaitBehaviorNotProvided,
            }])
        );
    }
    plan
}

fn same_unique_items<T: PartialEq>(actual: &[T], expected: &[T]) -> bool {
    actual.len() == expected.len()
        && expected
            .iter()
            .all(|item| actual.iter().filter(|entry| *entry == item).count() == 1)
}

fn assert_observation_basis(actual: &Basis, expected: Basis) {
    // §3 preserves first-use order, but does not prescribe calculation traversal.
    // Check complete membership and deduplication without inventing that order.
    assert!(
        same_unique_items(&actual.rules, &expected.rules)
            && same_unique_items(&actual.assumptions, &expected.assumptions)
            && same_unique_items(&actual.catalog_evidence, &expected.catalog_evidence),
        "observation basis must contain exactly the documented entries once each\nactual: {actual:?}\nexpected: {expected:?}"
    );
}

// hbs_plan.md §3: compare all three complete, deduplicated lists.
// §4/8 and HC-149: slot membership; §3/8 and HC-146/147: CSV/header reading.
// §3/8: lookup HC-188, supplied name HC-159 and classification HC-154 stay
// in catalog_evidence, separate from calculation assumptions.
// §5/6.1: absent wait behavior contributes no additional observation basis.

#[test]
fn direct_wait_without_supplied_behavior_has_exact_observation_basis() {
    let plan = plan_without_wait_behavior("1,1,FakeWait,waitTime=50,100,fake\n");
    let observation = &plan.slots[0].observation;
    // 문서 03 §3 L43~L45; hbs_plan.md §6: explicit Wait and separate CSV cycle.
    // HC-150/189 read waitTime; HC-153 permits this single-Wait cycle;
    // HC-187/151 read its positive WindowTime for ActionMaximum.
    assert_eq!(observation.value().unwrap().duration, PlannedMillis(100));
    assert_observation_basis(
        &observation.basis,
        Basis {
            rules: vec![
                Rule::FileRowOrder,
                Rule::CatalogClassification,
                Rule::WindowTimeInput,
                Rule::ExplicitDirectWait,
                Rule::SingleWaitCycle,
                Rule::ActionMaximum,
            ],
            assumptions: vec![
                "HC-149", "HC-146", "HC-147", "HC-153", "HC-187", "HC-150", "HC-189", "HC-151",
            ],
            catalog_evidence: vec![
                unverified("HC-188"),
                unverified("HC-159"),
                unverified("HC-154"),
            ],
        },
    );
}

#[test]
fn action_expect_without_supplied_behavior_has_exact_observation_basis() {
    let plan = plan_without_wait_behavior(concat!(
        "1,1,FakeAction,,100,fake\n",
        "1,1,FakeAction,,300,fake\n",
        "1,1,FakeExpect,,1000,fake\n",
    ));
    let observation = &plan.slots[0].observation;
    // 문서 03 §1 L14, L19~L20; hbs_plan.md §5 and HC-151/187:
    // max(Action 100, 300) = 300; Expect 1000 does not extend the window.
    assert_eq!(observation.value().unwrap().duration, PlannedMillis(300));
    assert_observation_basis(
        &observation.basis,
        Basis {
            rules: vec![
                Rule::FileRowOrder,
                Rule::CatalogClassification,
                Rule::WindowTimeInput,
                Rule::ActionMaximum,
            ],
            assumptions: vec!["HC-149", "HC-146", "HC-147", "HC-187", "HC-151"],
            catalog_evidence: vec![
                unverified("HC-188"),
                unverified("HC-159"),
                unverified("HC-154"),
            ],
        },
    );
}

#[test]
fn unclassified_without_supplied_behavior_has_exact_observation_basis() {
    let plan = plan_without_wait_behavior("1,1,FakeUnknown,,100,fake\n");
    let observation = &plan.slots[0].observation;
    // hbs_plan.md §3/5/7: missing classification prevents choosing a window
    // rule. HC-187 still describes the read cell; no supplied kind evidence.
    assert_eq!(
        observation.outcome,
        Outcome::Undetermined(vec![Issue {
            row: Some(plan.rows[0].id),
            reason: Reason::ClassificationNotProvided,
        }])
    );
    assert_observation_basis(
        &observation.basis,
        Basis {
            rules: vec![
                Rule::FileRowOrder,
                Rule::CatalogClassification,
                Rule::WindowTimeInput,
            ],
            assumptions: vec!["HC-149", "HC-146", "HC-147", "HC-187"],
            catalog_evidence: vec![unverified("HC-188"), unverified("HC-159")],
        },
    );
}
