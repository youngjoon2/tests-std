#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_catalog::{CommandKind, CommandRole, Evidence, Knowledge};
use hbs_doc::{Document, Uncertainty};
use hbs_plan::*;

fn plan(body: &str) -> Relations {
    calculate_relations(
        &Document::from_text(&format!("{}{body}", fixture::HEADER)),
        Some(&fixture::snapshot()),
    )
}
fn has<T>(fact: &Fact<T>, reason: &Reason) -> bool {
    matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| &issue.reason == reason))
}
fn evidence(basis: &Basis, id: &str) -> bool {
    basis.catalog_evidence.iter().any(|evidence| matches!(evidence, Evidence::Unverified(ids) if ids.contracts().any(|contract| contract.as_str() == id)))
}

#[test]
fn doc02_context_roles_make_candidates_and_retain_supplier_assumptions() {
    let document = Document::from_text(fixture::CONTEXT);
    let catalog = fixture::snapshot();
    let p = calculate_relations(&document, Some(&catalog));
    // 文書 02 §3 L52~L53, L59; HC-071/194. The only possible endpoint is
    // retained, but 문書 03 §1 L9 does not order an Expect against an Action.
    let link = &p.contexts[1];
    assert_eq!(
        p.events[link.definition.unwrap().0].row,
        document.rows()[0].id
    );
    assert_eq!(
        p.events[link.reference.unwrap().0].row,
        document.rows()[1].id
    );
    assert_eq!(link.key.value().unwrap(), "counter");
    assert!(has(
        &link.state,
        &Reason::RelationSlotOrderUnspecified(SlotKey { tc: 1, sequence: 1 }),
    ));
    assert_eq!(p.unordered_groups.len(), 1);
    assert_eq!(link.certainty, ConnectionCertainty::Candidate);
    assert!(
        link.state
            .basis
            .assumptions
            .contains(&CONTEXT_PARAM_KEY_ASSUMPTION)
    );
    assert!(
        link.state
            .basis
            .assumptions
            .contains(&EXACT_RESOURCE_VALUE_ASSUMPTION)
    );
    assert!(evidence(&link.state.basis, "HC-190"));
    assert!(evidence(&link.state.basis, "HC-159"));
    let mut commands = catalog.commands().to_vec();
    for command in &mut commands {
        command.roles = Knowledge::NotProvided;
    }
    let unknown = calculate_relations(&document, Some(&fixture::catalog(commands)));
    assert_eq!(unknown.unknown_roles.len(), 2);
    assert!(unknown.contexts.is_empty());
    assert!(
        unknown
            .unknown_roles
            .iter()
            .all(|fact| has(fact, &Reason::RolesNotProvided))
    );
}

#[test]
fn resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain() {
    let p = plan(concat!(
        "3,2,FakeEnd,token=FAKE-X,0,stop\n",
        "1,9,FakeBegin,token=FAKE-X,0,first\n",
        "2,1,FakeBegin,token=FAKE-X,0,restart\n",
        "4,1,FakeEnd,token=FAKE-X,0,orphan\n",
        "5,1,FakeBegin,token=FAKE-X,0,open\n",
    ));
    // 文書 03 §2 L37~L38, §5 L67~L69; HC-069/070. No TC truncation.
    assert_eq!(p.resources.len(), 4);
    let first = &p.resources[0];
    let second = &p.resources[1];
    assert_eq!(first.start, Some(EventId(1)));
    assert_eq!(first.stop, Some(EventId(0)));
    assert_eq!(second.start, Some(EventId(2)));
    assert_eq!(second.stop, first.stop);
    assert_eq!(second.overlaps_previous, first.start);
    assert_eq!(first.state.value(), Some(&ResourceState::ClosedCandidate));
    assert_eq!(
        p.resources[2].state.value(),
        Some(&ResourceState::StopWithoutStart)
    );
    assert_eq!(
        p.resources[3].state.value(),
        Some(&ResourceState::OpenAtDocumentEnd)
    );
    assert!(
        p.resources
            .iter()
            .all(|link| link.certainty == ConnectionCertainty::Candidate)
    );
    assert!(first.state.basis.assumptions.contains(&"HC-070"));
}

#[test]
fn context_persists_and_references_use_latest_preceding_supplied_definition() {
    let p = plan(concat!(
        "1,1,ExpectContextValue,contextVar=FAKE-C,0,before definition\n",
        "2,1,SetContextValue,key=FAKE-C,0,define\n",
        "3,1,ExpectContextValue,contextVar=FAKE-C,0,reference\n",
        "4,1,SetContextValue,key=FAKE-C,0,redefine\n",
        "5,1,ExpectContextValue,contextVar=FAKE-C,0,reference\n",
    ));
    // 文書 02 §3 L59~L60; HC-071, HC-109. Facts, not build results.
    assert_eq!(
        p.contexts[0].state.value(),
        Some(&ContextState::ReferenceWithoutDefinition)
    );
    assert_eq!(p.contexts[2].definition, Some(EventId(1)));
    assert_eq!(p.contexts[4].definition, Some(EventId(3)));
    assert!(p.contexts[2].state.basis.assumptions.contains(&"HC-071"));
}

#[test]
fn keys_never_fall_back_and_keep_ambiguity_and_notation_reasons() {
    for (params, reason) in [
        ("other=FAKE-X", Reason::MissingResourceKey("token".into())),
        (
            "token=FAKE-X;token=FAKE-Y",
            Reason::AmbiguousResourceKey("token".into()),
        ),
        (
            "Token=FAKE-X",
            Reason::DocumentInput(Uncertainty::ParamKeyCase),
        ),
        ("token=", Reason::EmptyResourceKey),
        (
            "token= FAKE-X",
            Reason::DocumentInput(Uncertainty::SurroundingWhitespace),
        ),
    ] {
        // HC-068/069, T015 acceptance 3; no other Params/name is a substitute key.
        let p = plan(&format!("1,1,FakeBegin,{params},0,fake\n"));
        assert!(
            has(&p.events[0].key, &reason),
            "{params}: {:?}",
            p.events[0].key
        );
        assert!(p.resources[0].state.value().is_none());
    }
    let mut command = fixture::supplied(
        "FakeBegin",
        CommandKind::Action,
        vec![CommandRole::ResourceStart],
        "token",
    );
    command.lifecycle.context_param = Knowledge::NotProvided;
    let p = calculate_relations(
        &Document::from_text(&format!(
            "{}1,1,FakeBegin,token=FAKE-X,0,fake\n",
            fixture::HEADER
        )),
        Some(&fixture::catalog(vec![command])),
    );
    assert!(has(&p.events[0].key, &Reason::ContextParamNotProvided));
}

#[test]
fn exact_values_are_case_sensitive_without_coercion_and_family_is_ignored() {
    let p = plan(concat!(
        "1,1,FakeBegin,token=FAKE-X,0,fake\n",
        "1,2,FakeEnd,token=fake-x,0,fake\n",
        "2,1,FakeBegin,token=0,0,fake\n",
        "2,2,FakeEnd,token=0,0,fake\n",
        "3,1,FakeBegin,token=false,0,fake\n",
        "3,2,FakeEnd,token=false,0,fake\n",
    ));
    // HC-195: exact decoded strings; no case folding or numeric conversion.
    assert_eq!(
        p.resources[0].state.value(),
        Some(&ResourceState::OpenAtDocumentEnd)
    );
    assert_eq!(
        p.resources[1].state.value(),
        Some(&ResourceState::StopWithoutStart)
    );
    assert_eq!(p.resources[2].key.value().unwrap(), "0");
    assert_eq!(p.resources[3].key.value().unwrap(), "false");
    let mut commands = fixture::snapshot().commands().to_vec();
    commands[0].lifecycle.family = Knowledge::known("FAKE-FAMILY-A".into());
    commands[1].lifecycle.family = Knowledge::known("FAKE-FAMILY-B".into());
    commands[0].lifecycle.role = Knowledge::known("not interpreted".into());
    let source = format!(
        "{}1,1,FakeBegin,token=FAKE-X,0,fake\n2,1,FakeEnd,token=FAKE-X,0,fake\n",
        fixture::HEADER
    );
    let document = Document::from_text(&source);
    assert_eq!(
        calculate_relations(&document, Some(&fixture::catalog(commands))),
        calculate_relations(&document, Some(&fixture::snapshot()))
    );
}

#[test]
fn roles_unknown_empty_other_missing_command_and_no_catalog_remain_visible() {
    let mut commands = fixture::snapshot().commands().to_vec();
    commands[0].roles = Knowledge::NotProvided;
    commands[1].roles = Knowledge::known(vec![]);
    commands[2].roles = Knowledge::known(vec![CommandRole::Other("미확정🧪".into())]);
    let source = format!(
        "{}1,1,FakeBegin,token=FAKE-X,0,fake\n1,2,FakeEnd,token=FAKE-X,0,fake\n1,3,SetContextValue,key=FAKE-C,0,fake\n1,4,NotInCatalog,,0,fake\n",
        fixture::HEADER
    );
    let document = Document::from_text(&source);
    let p = calculate_relations(&document, Some(&fixture::catalog(commands)));
    // I4, HC-190: neither a missing nor a known-empty role list proves absence.
    for (fact, reason) in p.unknown_roles.iter().zip([
        Reason::RolesNotProvided,
        Reason::EmptyRolesNotExhaustive,
        Reason::OtherRole("미확정🧪".into()),
        Reason::CommandMissing,
    ]) {
        assert!(has(fact, &reason));
    }
    assert_eq!(p.unknown_roles.len(), 4);
    let unavailable = calculate_relations(&document, None);
    assert_eq!(unavailable.unknown_roles.len(), document.rows().len());
    assert!(
        unavailable
            .unknown_roles
            .iter()
            .all(|fact| has(fact, &Reason::CatalogUnavailable))
    );
    let empty = calculate_relations(&document, Some(&fixture::catalog(vec![])));
    assert!(
        empty
            .unknown_roles
            .iter()
            .all(|fact| has(fact, &Reason::CommandMissing))
    );
}

#[test]
fn unplaced_rows_and_hidden_roles_taint_pairing_without_losing_endpoints() {
    let p = plan(concat!(
        "1,1,FakeBegin,token=FAKE-X,0,fake\n",
        "2,?,FakeEnd,token=FAKE-X,0,unplaced\n",
        "3,1,FakeEnd,token=FAKE-X,0,fake\n",
        "4,1,NotInCatalog,,0,unknown participation\n",
    ));
    // interfaces.md 4.6 + HC-069: known coordinates/key, unknown pairing/order.
    assert_eq!(p.gaps.len(), 1);
    assert_eq!(p.resources[0].stop, Some(EventId(2)));
    assert_eq!(p.resources[0].key.value().unwrap(), "FAKE-X");
    assert!(
        p.resources
            .iter()
            .all(|link| has(&link.state, &Reason::RelationOrderIncomplete))
    );
    assert!(
        p.resources
            .iter()
            .all(|link| has(&link.state, &Reason::RelationParticipationIncomplete))
    );
    assert!(p.events[1].position.value().is_none());
    assert_eq!(p.resources.len(), 2); // unplaced stop remains a separate unresolved result
}

#[test]
fn multiple_roles_survive_and_supplier_order_is_not_an_intra_row_execution_order() {
    for roles in [
        vec![CommandRole::ResourceStart, CommandRole::ContextReference],
        vec![CommandRole::ResourceStop, CommandRole::ResourceStart],
        vec![
            CommandRole::ContextReference,
            CommandRole::ContextDefinition,
        ],
        vec![CommandRole::ResourceStart, CommandRole::ResourceStart],
    ] {
        let command = fixture::supplied("FakeMulti", CommandKind::Action, roles.clone(), "key");
        let document = Document::from_text(&format!(
            "{}1,1,FakeMulti,key=FAKE-X,0,fake\n",
            fixture::HEADER
        ));
        let p = calculate_relations(&document, Some(&fixture::catalog(vec![command])));
        assert_eq!(
            p.events
                .iter()
                .map(|event| event.role.clone())
                .collect::<Vec<_>>(),
            roles
        );
        if roles[0] == CommandRole::ResourceStart && roles[1] == CommandRole::ContextReference {
            assert_eq!(p.resources.len(), 1);
            assert_eq!(p.contexts.len(), 1);
        } else {
            assert!(
                p.resources
                    .iter()
                    .all(|link| has(&link.state, &Reason::SameRowRoleOrder))
            );
            assert!(
                p.contexts
                    .iter()
                    .all(|link| has(&link.state, &Reason::SameRowRoleOrder))
            );
        }
    }
}

#[test]
fn long_overlap_runs_have_linear_edge_and_provenance_counts() {
    // T015 memory criterion: N starts + one stop, not N^2 candidate pairs.
    for count in [64, 128, 256] {
        let mut source = fixture::HEADER.to_owned();
        for index in 0..count {
            source.push_str(&format!("1,{},FakeBegin,token=FAKE-X,0,fake\n", index + 1));
        }
        source.push_str("2,1,FakeEnd,token=FAKE-X,0,fake\n");
        let p = calculate_relations(&Document::from_text(&source), Some(&fixture::snapshot()));
        assert_eq!(p.resources.len(), count);
        assert_eq!(
            p.resources
                .iter()
                .filter(|link| link.overlaps_previous.is_some())
                .count(),
            count - 1
        );
        assert!(p.resources.iter().all(|link| link.stop.is_some()));
        assert!(p.resources.iter().all(|link| link.state.rows.len() <= 3));
        assert!(p.resources.iter().all(|link| link.state.value().is_some()));
    }
}

#[test]
fn generated_small_documents_and_role_catalogs_are_total_deterministic_and_bounded() {
    // interfaces.md 4.6: total and deterministic even for damaged input. Small
    // cases are discarded each iteration; no growing edit history or sleeps.
    let mut seed = 0x7_015_u64;
    let mut next = |limit: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as usize) % limit
    };
    for case in 0..240 {
        let mut source = fixture::HEADER.to_owned();
        for _ in 0..next(13) {
            let tc = ["1", "2", "3", "?", "-"][next(5)];
            let sequence = ["1", "2", "3", "", "?"][next(5)];
            let name = [
                "FakeBegin",
                "FakeEnd",
                "SetContextValue",
                "ExpectContextValue",
                "NotInCatalog",
            ][next(5)];
            let params = [
                "token=FAKE-X;key=FAKE-X;contextVar=FAKE-X",
                "token=FAKE-Y;key=FAKE-Y;contextVar=FAKE-Y",
                "token=",
                "Token=FAKE-X",
                "token=FAKE-X;token=FAKE-Y",
                "bad",
                "\"unclosed",
            ][next(7)];
            let window = ["0", "10", "bad", ""][next(4)];
            source.push_str(&format!("{tc},{sequence},{name},{params},{window},fake\n"));
        }
        let mut commands = fixture::snapshot().commands().to_vec();
        for command in &mut commands {
            match next(5) {
                0 => command.roles = Knowledge::NotProvided,
                1 => command.roles = Knowledge::known(vec![]),
                2 => {
                    command.roles = Knowledge::known(vec![CommandRole::Other("FAKE-OTHER".into())])
                }
                3 => command.lifecycle.context_param = Knowledge::NotProvided,
                _ => {}
            }
        }
        let catalog = fixture::catalog(if case % 7 == 0 { vec![] } else { commands });
        let knowledge = if case % 11 == 0 { None } else { Some(&catalog) };
        let document = Document::from_text(&source);
        let first = calculate_relations(&document, knowledge);
        assert_eq!(first, calculate_relations(&document, knowledge));
        assert_eq!(document.source(), source);
        assert!(first.resources.len() + first.contexts.len() <= first.events.len());
        for link in &first.resources {
            assert!(link.state.rows.len() <= 3);
            assert!(link.start.is_some() || link.stop.is_some());
        }
        for event in &first.events {
            assert!(document.row(event.row).is_some());
        }
        let session = EditSession::new(document);
        let a = session.snapshot(knowledge);
        let b = session.snapshot(knowledge);
        let comparison = compare_edits(&a, &b);
        assert_eq!(comparison, compare_edits(&a, &b));
        assert_eq!(comparison.impacts.len(), 5);
        assert_eq!(comparison.source, TimeSource::StudioPlan);
        for impact in &comparison.impacts {
            if let Outcome::Undetermined(issues) = &impact.change.outcome {
                assert!(!issues.is_empty());
            }
        }
    }
}
