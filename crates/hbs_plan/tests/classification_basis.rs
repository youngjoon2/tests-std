// Unwrap only hand-written fake inputs and facts asserted by their contract.
#![allow(clippy::unwrap_used)]

use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, Evidence, EvidenceKind, Knowledge, Versions,
    WaitBehavior,
};
use hbs_doc::{Column, Document, Edit};
use hbs_plan::{
    Basis, CheckKind, EditSession, EvidenceStatus, Fact, ImpactKind, Outcome, PlannedMillis,
    Reason, Rule, calculate, calculate_analysis, compare_edits,
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn catalog(commands: Vec<Command>) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

fn command(name: &str, kind: Knowledge<CommandKind>) -> Command {
    let mut command = Command::new(name, Evidence::Confirmed);
    command.kind = kind;
    command
}

fn assert_classification_assumption(basis: &Basis, expected: usize) {
    // hbs_plan.md §3/3.2: the caller selects the expected count from the
    // documented fact boundary, never from the rules present in the output.
    assert_eq!(
        basis
            .assumptions
            .iter()
            .filter(|id| **id == "HC-154")
            .count(),
        expected,
        "HC-154 count in {basis:?}"
    );
    assert_eq!(
        basis
            .rules
            .iter()
            .filter(|rule| **rule == Rule::CatalogClassification)
            .count(),
        expected,
        "classification rule count in {basis:?}"
    );
}

fn assert_reason<T>(fact: &Fact<T>, reason: &Reason) {
    assert!(
        matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| &issue.reason == reason)),
        "missing documented reason: {reason:?}"
    );
}

#[test]
fn unknown_classification_and_lookup_failures_keep_the_assumption_in_dependent_facts() {
    let document = Document::from_text(&format!("{HEADER}1,1,Fake,waitTime=7,11,fake\n"));
    for (supplied, reason) in [
        (None, Reason::CatalogUnavailable),
        (Some(catalog(vec![])), Reason::CommandMissing),
        (
            Some(catalog(vec![command("Fake", Knowledge::NotProvided)])),
            Reason::ClassificationNotProvided,
        ),
        (
            Some(catalog(vec![command(
                "Fake",
                Knowledge::known(CommandKind::Other("FakeOther".into())),
            )])),
            Reason::OtherClassification("FakeOther".into()),
        ),
        (
            Some(catalog(vec![
                command("Fake", Knowledge::known(CommandKind::Action)),
                command("Fake", Knowledge::known(CommandKind::Expect)),
            ])),
            Reason::AmbiguousCommand {
                candidates: vec![0, 1],
            },
        ),
    ] {
        let analysis = calculate_analysis(&document, supplied.as_ref());
        let row = &analysis.plan.rows[0];
        // §3/3.2/7: failed classification is still a classification fact;
        // slot order/observation and the maximum retain its calculation basis.
        assert_reason(&row.classification, &reason);
        assert_reason(&analysis.plan.slots[0].action_order, &reason);
        assert_reason(&analysis.plan.slots[0].observation, &reason);
        assert_classification_assumption(&row.classification.basis, 1);
        assert_classification_assumption(&row.conditional_wait_maximum.basis, 1);
        assert_classification_assumption(&analysis.plan.slots[0].action_order.basis, 1);
        assert_classification_assumption(&analysis.plan.slots[0].observation.basis, 1);
        assert!(row.direct_wait.is_none());

        // §3.2/13: unknown classification produces CannotCheck; kind remains
        // an independent supplied fact even when its own lookup also fails.
        assert_eq!(analysis.evidence.len(), 1);
        assert_classification_assumption(&analysis.evidence[0].kind.basis, 0);
        let EvidenceStatus::CannotCheck(fact) = &analysis.evidence[0].status else {
            panic!("unknown classification must not produce an evidence shape");
        };
        assert_reason(fact, &reason);
        assert_classification_assumption(&fact.basis, 1);

        // §3.2/10/14: missing roles retain classification; explicit waitTime
        // on an unknown class is checked as unknown, with both role checks.
        assert_eq!(analysis.relations.unknown_roles.len(), 1);
        assert_classification_assumption(&analysis.relations.unknown_roles[0].basis, 1);
        assert_eq!(analysis.checks.len(), 3);
        for kind in [
            CheckKind::ExplicitWaitTime,
            CheckKind::ActiveResource,
            CheckKind::ReferenceBeforeDefinition,
        ] {
            let check = analysis
                .checks
                .iter()
                .find(|check| check.kind == kind)
                .unwrap();
            assert!(check.fact.value().is_none());
            assert_classification_assumption(&check.fact.basis, 1);
        }
        assert_classification_assumption(&analysis.plan.order.basis, 0);
        assert_classification_assumption(&row.window.basis, 0);
        assert_classification_assumption(&row.wait_behavior.basis, 0);
    }
}

#[test]
fn conditional_maximum_retains_classification_basis_even_when_the_class_is_unknown() {
    // hbs_plan.md §3.2/6.1: compatibility uses classification in every case;
    // a supplied Conditional maximum is allowed for unknown/Action/Expect,
    // while Wait conflicts. The standalone supplied behavior does not classify.
    for kind in [
        Knowledge::NotProvided,
        Knowledge::known(CommandKind::Other("FakeOther".into())),
        Knowledge::known(CommandKind::Action),
        Knowledge::known(CommandKind::Expect),
        Knowledge::known(CommandKind::Wait),
    ] {
        let conflicts = kind.value() == Some(&CommandKind::Wait);
        let mut supplied = command("FakeConditional", kind);
        supplied.wait_behavior = Knowledge::known(WaitBehavior::Conditional {
            timeout_param: "FakeLimit".into(),
        });
        let document = Document::from_text(&format!(
            "{HEADER}1,1,FakeConditional,FakeLimit=13,29,fake\n"
        ));
        let plan = calculate(&document, Some(&catalog(vec![supplied])));
        let row = &plan.rows[0];
        if conflicts {
            assert_reason(
                &row.conditional_wait_maximum,
                &Reason::ClassificationWaitMismatch,
            );
            let direct = row.direct_wait.as_ref().unwrap();
            assert_reason(direct, &Reason::ClassificationWaitMismatch);
            assert_classification_assumption(&direct.basis, 1);
        } else {
            assert_eq!(
                row.conditional_wait_maximum.value().unwrap().upper_bound,
                PlannedMillis(13)
            );
        }
        assert_classification_assumption(&row.conditional_wait_maximum.basis, 1);
        assert_classification_assumption(&row.wait_behavior.basis, 0);
        assert_classification_assumption(&plan.slots[0].observation.basis, 1);
    }
}

fn role_catalog() -> Catalog {
    catalog(
        [
            ("FakeBegin", CommandKind::Action, CommandRole::ResourceStart),
            ("FakeEnd", CommandKind::Action, CommandRole::ResourceStop),
            (
                "FakeDefine",
                CommandKind::Action,
                CommandRole::ContextDefinition,
            ),
            (
                "FakeRefer",
                CommandKind::Expect,
                CommandRole::ContextReference,
            ),
        ]
        .into_iter()
        .map(|(name, kind, role)| {
            let mut supplied = command(name, Knowledge::known(kind));
            supplied.roles = Knowledge::known(vec![role]);
            supplied.lifecycle.context_param = Knowledge::known("token".into());
            supplied
        })
        .collect(),
    )
}

#[test]
fn relation_events_links_groups_and_studio_checks_each_retain_classification_basis() {
    // hbs_plan.md §3.2/10/14: relations use classification for event ordering,
    // and preserve it through keys, positions, shared order groups and links.
    // Same-slot Action definition + Expect reference has no imposed ordering.
    let document = Document::from_text(&format!(
        "{HEADER}{}",
        concat!(
            "1,1,FakeBegin,token=FAKE-R,0,fake\n",
            "1,2,FakeEnd,token=FAKE-R,0,fake\n",
            "1,3,FakeDefine,token=FAKE-C,0,fake\n",
            "1,3,FakeRefer,token=FAKE-C,0,fake\n",
        )
    ));
    let analysis = calculate_analysis(&document, Some(&role_catalog()));
    let relations = &analysis.relations;
    assert_eq!(relations.events.len(), 4);
    assert_eq!(relations.resources.len(), 1);
    assert_eq!(relations.contexts.len(), 2);
    assert_eq!(relations.unordered_groups.len(), 1);
    assert!(relations.unknown_roles.is_empty());
    for event in &relations.events {
        assert_classification_assumption(&event.key.basis, 1);
        assert_classification_assumption(&event.position.basis, 1);
    }
    for link in &relations.resources {
        assert_classification_assumption(&link.key.basis, 1);
        assert_classification_assumption(&link.state.basis, 1);
    }
    for link in &relations.contexts {
        assert_classification_assumption(&link.key.basis, 1);
        assert_classification_assumption(&link.state.basis, 1);
    }
    let group = &relations.unordered_groups[0];
    assert_eq!(group.events.len(), 2);
    assert!(group.order.value().is_none());
    assert_classification_assumption(&group.order.basis, 1);
    assert_eq!(analysis.checks.len(), 2);
    for check in &analysis.checks {
        assert_classification_assumption(&check.fact.basis, 1);
    }
}

#[test]
fn independent_facts_exclude_classification_even_when_the_supplier_has_known_values() {
    let commands = [
        ("FakeAction", CommandKind::Action),
        ("FakeExpect", CommandKind::Expect),
        ("FakeWait", CommandKind::Wait),
    ]
    .into_iter()
    .map(|(name, kind)| {
        let mut supplied = command(name, Knowledge::known(kind));
        supplied.evidence_kind = Knowledge::known(EvidenceKind::StoredResult);
        supplied.wait_behavior = Knowledge::known(WaitBehavior::Other("FakeBehavior".into()));
        supplied
    })
    .collect();
    let document = Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,,3,fake\n1,1,FakeExpect,,5,fake\n1,2,FakeWait,waitTime=7,11,fake\n"
    ));
    let analysis = calculate_analysis(&document, Some(&catalog(commands)));
    // hbs_plan.md §3.2/6.1/13: neither execution order, WindowTime,
    // independently supplied wait behavior, nor evidence kind uses classification.
    assert_classification_assumption(&analysis.plan.order.basis, 0);
    for row in &analysis.plan.rows {
        assert_classification_assumption(&row.window.basis, 0);
        assert_classification_assumption(&row.wait_behavior.basis, 0);
    }
    assert_eq!(analysis.evidence.len(), 3);
    for evidence in &analysis.evidence {
        assert_classification_assumption(&evidence.kind.basis, 0);
        match &evidence.status {
            EvidenceStatus::Expect {
                representation,
                judgment,
            } => {
                assert_classification_assumption(&representation.basis, 1);
                assert_classification_assumption(&judgment.basis, 1);
            }
            EvidenceStatus::CannotCheck(fact) => {
                assert_reason(fact, &Reason::ClassificationEvidenceMismatch);
                assert_classification_assumption(&fact.basis, 1);
            }
        }
    }
}

#[test]
fn every_edit_impact_retains_the_classification_basis_of_its_compared_facts() {
    // hbs_plan.md §3.2/11: the five comparisons retain their input bases.
    // Each small edit triggers the named comparison; no unchanged impact is
    // required to absorb facts that it did not use.
    let supplied = catalog(vec![
        command("FakeAction", Knowledge::known(CommandKind::Action)),
        command("FakeExpect", Knowledge::known(CommandKind::Expect)),
        command("FakeWait", Knowledge::known(CommandKind::Wait)),
    ]);
    for (name, params, column, value, kind) in [
        (
            "FakeAction",
            "",
            Column::WindowTime,
            "17",
            ImpactKind::ActionOrderOrTime,
        ),
        (
            "FakeExpect",
            "",
            Column::WindowTime,
            "17",
            ImpactKind::ExpectTime,
        ),
        (
            "FakeExpect",
            "",
            Column::Sequence,
            "2",
            ImpactKind::ExpectPlacement,
        ),
        (
            "FakeWait",
            "waitTime=7",
            Column::Sequence,
            "2",
            ImpactKind::WaitPlacement,
        ),
    ] {
        let mut session = EditSession::new(Document::from_text(&format!(
            "{HEADER}1,1,{name},{params},11,fake\n"
        )));
        let before = session.snapshot(Some(&supplied));
        let row = before.facts().plan.rows[0].id;
        session
            .apply(&[Edit::SetCell {
                row,
                column,
                value: value.into(),
            }])
            .unwrap();
        let result = compare_edits(&before, &session.snapshot(Some(&supplied)));
        let impact = result
            .impacts
            .iter()
            .find(|impact| impact.kind == kind)
            .unwrap();
        assert!(!impact.before.is_empty());
        assert!(!impact.after.is_empty());
        assert_classification_assumption(&impact.change.basis, 1);
        if kind == ImpactKind::WaitPlacement {
            assert_eq!(result.before.waits.len(), 1);
            assert_eq!(result.after.waits.len(), 1);
            assert_classification_assumption(&result.before.waits[0].basis, 1);
            assert_classification_assumption(&result.after.waits[0].basis, 1);
        }
    }

    let mut session = EditSession::new(Document::from_text(&format!(
        "{HEADER}1,1,FakeBegin,token=FAKE-R,0,fake\n1,2,FakeEnd,token=FAKE-R,0,fake\n"
    )));
    let supplied = role_catalog();
    let before = session.snapshot(Some(&supplied));
    session
        .apply(&[Edit::SetParamValue {
            row: before.facts().plan.rows[1].id,
            index: 0,
            value: "FAKE-S".into(),
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&supplied)));
    let relation = result
        .impacts
        .iter()
        .find(|impact| impact.kind == ImpactKind::PersistentRelations)
        .unwrap();
    assert!(!relation.before.is_empty());
    assert!(!relation.after.is_empty());
    assert_classification_assumption(&relation.change.basis, 1);
}
