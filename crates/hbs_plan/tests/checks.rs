#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_catalog::{Catalog, CommandKind, CommandRole};
use hbs_doc::Document;
use hbs_plan::*;

fn analyze(body: &str, catalog: &Catalog) -> Analysis {
    calculate_analysis(
        &Document::from_text(&format!("{}{body}", fixture::HEADER)),
        Some(catalog),
    )
}

fn role_catalog() -> Catalog {
    fixture::catalog(vec![
        fixture::supplied(
            "FakeStart",
            CommandKind::Action,
            vec![CommandRole::ResourceStart],
            "key",
        ),
        fixture::supplied(
            "FakeStop",
            CommandKind::Action,
            vec![CommandRole::ResourceStop],
            "key",
        ),
        fixture::supplied(
            "FakeDefine",
            CommandKind::Action,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
        fixture::supplied(
            "FakeReference",
            CommandKind::Action,
            vec![CommandRole::ContextReference],
            "key",
        ),
    ])
}

#[test]
fn explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent() {
    let catalog = fixture::snapshot();
    // 문서 02 §3 L54; 문서 03 §3 L48; HC-056/189; T017 decision 2.
    for (params, expected) in [
        ("waitTime=100", CheckMatch::DoesNotApply),
        ("waitTime=", CheckMatch::Applies),
        ("waitTime=0", CheckMatch::Applies),
        ("waitTime=00", CheckMatch::Applies),
        ("waitTime=001", CheckMatch::DoesNotApply),
        ("waitTime=\"\"", CheckMatch::Applies),
    ] {
        let csv_params = format!("\"{}\"", params.replace('"', "\"\""));
        let a = analyze(&format!("1,1,Wait,{csv_params},0,fake\n"), &catalog);
        let checks: Vec<_> = a
            .checks
            .iter()
            .filter(|c| c.kind == CheckKind::ExplicitWaitTime)
            .collect();
        assert_eq!(checks.len(), 1, "{params}");
        assert_eq!(checks[0].fact.value(), Some(&expected), "{params}");
        assert_eq!(checks[0].source, CheckSource::Studio);
        assert_eq!(checks[0].fact.rows, vec![a.plan.rows[0].id]);
        assert!(
            checks[0]
                .fact
                .basis
                .rules
                .contains(&Rule::ExplicitWaitTimeCondition)
        );
        assert!(checks[0].fact.basis.assumptions.contains(&"HC-056"));
    }
    for params in [
        "waitTime=-1",
        "waitTime=1.5",
        "waitTime=1ms",
        "waitTime= 1",
        "waitTime=1 ",
        "WaitTime=100",
        "waitTime=1;WaitTime=2",
        "waitTime=0;waitTime=1",
        "waitTime=false",
        "waitTime=+0",
        "waitTime=-",
        "waitTime=０",
        "waitTime=18446744073709551616",
        "broken",
    ] {
        let a = analyze(&format!("1,1,Wait,{params},0,fake\n"), &catalog);
        let summary = a.check_summary(CheckKind::ExplicitWaitTime);
        assert_eq!(
            summary,
            CheckSummary {
                applies: 0,
                does_not_apply: 0,
                cannot_check: 1
            },
            "{params}"
        );
        let fact = &a.checks[0].fact;
        assert!(matches!(&fact.outcome, Outcome::Undetermined(issues) if !issues.is_empty()));
        assert!(Rule::ExplicitWaitTimeCondition.reference().contains("Q-43"));
    }
    for window in ["0", "bad"] {
        let a = analyze(&format!("1,1,Wait,,{window},fake\n"), &catalog);
        assert_eq!(
            a.check_summary(CheckKind::ExplicitWaitTime),
            CheckSummary::default()
        );
        assert!(
            !a.checks
                .iter()
                .any(|c| c.kind == CheckKind::ExplicitWaitTime)
        );
    }
}

#[test]
fn supplied_graph_conditions_preserve_candidate_certainty_and_source() {
    let catalog = role_catalog();
    let a = analyze(
        concat!(
            "1,1,FakeStart,key=FAKE-A,0,fake\n",
            "1,2,FakeStart,key=FAKE-A,0,fake\n",
            "1,3,FakeStop,key=FAKE-A,0,fake\n",
            "1,4,FakeStop,key=FAKE-ORPHAN,0,fake\n",
            "1,5,FakeReference,key=FAKE-MISSING,0,fake\n",
            "1,6,FakeDefine,key=FAKE-KNOWN,0,fake\n",
            "2,1,FakeReference,key=FAKE-KNOWN,0,fake\n",
        ),
        &catalog,
    );
    // HC-072: restart and orphan stop; HC-109: missing definition. T015 states only.
    assert_eq!(
        a.check_summary(CheckKind::ActiveResource),
        CheckSummary {
            applies: 2,
            does_not_apply: 1,
            cannot_check: 0
        }
    );
    assert_eq!(
        a.check_summary(CheckKind::ReferenceBeforeDefinition),
        CheckSummary {
            applies: 1,
            does_not_apply: 1,
            cannot_check: 0
        }
    );
    assert!(!a.has_unchecked());
    assert!(
        a.relations
            .resources
            .iter()
            .all(|link| link.certainty == ConnectionCertainty::Candidate)
    );
    assert!(
        a.relations
            .contexts
            .iter()
            .all(|link| link.certainty == ConnectionCertainty::Candidate)
    );
    for c in &a.checks {
        assert_eq!(c.source, CheckSource::Studio);
        assert!(!c.fact.rows.is_empty());
        let contract = if c.kind == CheckKind::ActiveResource {
            "HC-072"
        } else {
            "HC-109"
        };
        assert!(c.fact.basis.assumptions.contains(&contract));
        assert!(!c.fact.basis.catalog_evidence.is_empty());
    }
    assert_eq!(
        a.plan.inputs.catalog.as_ref().unwrap().commands,
        catalog.commands()
    );
    assert!(a.plan.inputs.document_source.contains("FAKE-MISSING"));
}

#[test]
fn unknown_roles_block_graph_claims_and_remain_visible_without_any_links() {
    let catalog = role_catalog();
    let a = analyze(
        concat!(
            "1,1,FakeStart,key=FAKE-A,0,fake\n",
            "1,2,FakeStart,key=FAKE-A,0,fake\n",
            "1,3,FakeStop,key=FAKE-ORPHAN,0,fake\n",
            "1,4,FakeReference,key=FAKE-MISSING,0,fake\n",
            "1,5,FakeUnknown,,0,fake\n",
        ),
        &catalog,
    );
    // HC-190: no absence proof from an incomplete role list.
    for kind in [
        CheckKind::ActiveResource,
        CheckKind::ReferenceBeforeDefinition,
    ] {
        let summary = a.check_summary(kind);
        assert_eq!(summary.applies, 0);
        assert_eq!(summary.does_not_apply, 0);
        assert!(summary.cannot_check > 0);
    }
    for c in &a.checks {
        if let CheckTarget::ResourceConnection(i) = c.target {
            assert_eq!(
                c.fact.outcome,
                Outcome::Undetermined(a.relations.resources[i].state.issues_for_test())
            );
        }
    }
    let a = analyze("1,1,FakeUnknown,,0,fake\n", &catalog);
    assert!(a.relations.resources.is_empty() && a.relations.contexts.is_empty());
    assert!(a.has_unchecked());
    for kind in [
        CheckKind::ExplicitWaitTime,
        CheckKind::ActiveResource,
        CheckKind::ReferenceBeforeDefinition,
    ] {
        assert_eq!(
            a.check_summary(kind),
            CheckSummary {
                applies: 0,
                does_not_apply: 0,
                cannot_check: 1
            }
        );
    }
    // Explicit empty role list is also incomplete, even for a recognized command.
    let a = analyze("1,1,Wait,waitTime=100,0,fake\n", &fixture::snapshot());
    assert!(a.has_unchecked());
    assert_eq!(a.check_summary(CheckKind::ActiveResource).cannot_check, 1);
}

trait TestIssues {
    fn issues_for_test(&self) -> Vec<Issue>;
}
impl<T> TestIssues for Fact<T> {
    fn issues_for_test(&self) -> Vec<Issue> {
        match &self.outcome {
            Outcome::Undetermined(issues) => issues.clone(),
            _ => panic!("expected uncertainty"),
        }
    }
}

#[test]
fn relation_order_keys_and_unplaced_reasons_are_forwarded_exactly() {
    // 문서 03 §1 L9 (Action only), HC-069/190; no endpoint or state promotion.
    let mut commands = role_catalog().commands().to_vec();
    commands[3].kind = hbs_catalog::Knowledge::known(CommandKind::Expect);
    let catalog = fixture::catalog(commands);
    for body in [
        "1,1,FakeDefine,key=FAKE-A,0,fake\n1,1,FakeReference,key=FAKE-A,0,fake\n",
        "1,1,FakeStart,key=FAKE-A,0,fake\n1,,FakeStop,key=FAKE-A,0,fake\n",
        "1,1,FakeStart,,0,fake\n1,2,FakeStop,key=FAKE-A,0,fake\n",
    ] {
        let a = analyze(body, &catalog);
        let mut count = 0;
        for check in &a.checks {
            let issues = match check.target {
                CheckTarget::ResourceConnection(i) => {
                    a.relations.resources[i].state.issues_for_test()
                }
                CheckTarget::ContextConnection(i) => {
                    a.relations.contexts[i].state.issues_for_test()
                }
                _ => continue,
            };
            assert_eq!(check.fact.outcome, Outcome::Undetermined(issues));
            count += 1;
        }
        assert!(count > 0);
        assert!(a.has_unchecked());
    }
}

#[test]
fn document_02_same_slot_reference_is_uncheckable_not_missing_definition() {
    // 문서 02 §3 L52~L53 and HC-041: Expect order is not file order.
    let a = calculate_analysis(
        &Document::from_text(fixture::CONTEXT),
        Some(&fixture::snapshot()),
    );
    assert_eq!(
        a.check_summary(CheckKind::ReferenceBeforeDefinition),
        CheckSummary {
            applies: 0,
            does_not_apply: 0,
            cannot_check: 1
        }
    );
}
