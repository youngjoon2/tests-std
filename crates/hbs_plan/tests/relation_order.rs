#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_catalog::{Catalog, CommandKind, CommandRole, Knowledge};
use hbs_doc::Document;
use hbs_plan::*;

fn calculate(body: &str, catalog: &Catalog) -> Relations {
    calculate_relations(
        &Document::from_text(&format!("{}{body}", fixture::HEADER)),
        Some(catalog),
    )
}

fn uncertain<T>(fact: &Fact<T>, slot: SlotKey) -> bool {
    matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| {
        issue.reason == Reason::RelationSlotOrderUnspecified(slot)
    }))
}

fn commands(start_kind: CommandKind, stop_kind: CommandKind) -> Catalog {
    fixture::catalog(vec![
        fixture::supplied(
            "FakeStart",
            start_kind,
            vec![CommandRole::ResourceStart],
            "key",
        ),
        fixture::supplied(
            "FakeStop",
            stop_kind,
            vec![CommandRole::ResourceStop],
            "key",
        ),
    ])
}

#[test]
fn earlier_start_does_not_choose_first_of_multiple_unordered_stops() {
    // T015 r2 F1; docs/interfaces/hbs_plan.md 10.2; HC-041/069.
    // Mutation `first_of_many_stops` must fail the None assertion below.
    let result = calculate(
        concat!(
            "1,1,FakeStart,key=FAKE-A,0,earlier\n",
            "1,2,FakeStop,key=FAKE-A,0,first physical stop\n",
            "1,3,FakeStart,key=FAKE-OTHER,0,interleaved\n",
            "1,2,FakeStop,key=FAKE-A,0,second physical stop\n",
        ),
        &commands(CommandKind::Action, CommandKind::Expect),
    );
    let link = result
        .resources
        .iter()
        .find(|link| link.start == Some(EventId(0)))
        .unwrap();
    assert_eq!(link.stop, None);
    assert!(uncertain(&link.state, SlotKey { tc: 1, sequence: 2 }));
    let group = &result.unordered_groups[0];
    assert_eq!(group.events, vec![EventId(1), EventId(3)]);
    assert_eq!(group.domain, RelationDomain::Resource);
}

#[test]
fn expect_reference_has_same_unresolved_order_on_either_side_of_definition() {
    // 文書 02 §3 L52~L53 gives the rows. 文書 03 §1 L9 / HC-041 only
    // orders Actions, so reversing the Expect must not create a missing definition.
    let catalog = fixture::snapshot();
    let original = calculate_relations(&Document::from_text(fixture::CONTEXT), Some(&catalog));
    let reversed = calculate(
        concat!(
            "1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,reference\n",
            "1,1,SetContextValue,key=counter;value=3,0,definition\n",
        ),
        &catalog,
    );
    for result in [&original, &reversed] {
        let reference = result
            .contexts
            .iter()
            .find(|link| link.reference.is_some())
            .unwrap();
        assert!(reference.definition.is_some()); // one possible endpoint, not proven before
        assert!(uncertain(&reference.state, SlotKey { tc: 1, sequence: 1 }));
        assert_eq!(result.unordered_groups.len(), 1);
        assert_eq!(result.unordered_groups[0].events.len(), 2);
        assert_eq!(result.unordered_groups[0].domain, RelationDomain::Context);
        assert!(
            result.unordered_groups[0]
                .order
                .basis
                .assumptions
                .contains(&"HC-041")
        );
    }
}

#[test]
fn same_slot_redefinition_prevents_selecting_an_earlier_slot_as_latest() {
    let result = calculate(
        concat!(
            "1,1,SetContextValue,key=counter,0,previous\n",
            "1,2,ExpectContextValue,contextVar=counter,0,reference\n",
            "1,2,SetContextValue,key=counter,0,next\n",
            "1,3,ExpectContextValue,contextVar=counter,0,later reference\n",
        ),
        &fixture::snapshot(),
    );
    // HC-041 and 문書 02 §3 L59: prior and same-slot definitions are both
    // relevant, but after the slot its sole definition is the latest candidate.
    let reference = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(1)))
        .unwrap();
    assert_eq!(reference.definition, None);
    assert!(uncertain(&reference.state, SlotKey { tc: 1, sequence: 2 }));
    assert_eq!(
        result.unordered_groups[0].events,
        vec![EventId(1), EventId(2)]
    );
    let later = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(3)))
        .unwrap();
    assert_eq!(later.definition, Some(EventId(2)));
    assert_eq!(later.state.value(), Some(&ContextState::DefinedCandidate));
}

#[test]
fn unknown_classification_cannot_supply_file_order_for_known_roles() {
    let mut supplied = fixture::snapshot().commands().to_vec();
    supplied[3].kind = Knowledge::NotProvided;
    let result = calculate(
        concat!(
            "1,1,ExpectContextValue,contextVar=counter,0,unknown classification\n",
            "1,1,SetContextValue,key=counter,0,definition\n",
        ),
        &fixture::catalog(supplied),
    );
    assert!(result.unknown_roles.is_empty()); // participation is supplied
    let reference = result
        .contexts
        .iter()
        .find(|link| link.reference.is_some())
        .unwrap();
    assert!(uncertain(&reference.state, SlotKey { tc: 1, sequence: 1 }));
    assert_eq!(result.unordered_groups.len(), 1);
}

#[test]
fn known_action_and_wait_order_survives_unordered_references() {
    let catalog = fixture::catalog(vec![
        fixture::supplied(
            "FakeDefine",
            CommandKind::Action,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
        fixture::supplied(
            "FakeRead",
            CommandKind::Action,
            vec![CommandRole::ContextReference],
            "key",
        ),
        fixture::supplied(
            "FakeObserve",
            CommandKind::Expect,
            vec![CommandRole::ContextReference],
            "key",
        ),
        fixture::supplied(
            "FakeWait",
            CommandKind::Wait,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
    ]);
    let result = calculate(
        concat!(
            "1,1,FakeDefine,key=counter,0,first\n",
            "1,1,FakeRead,key=counter,0,action reference\n",
            "1,1,FakeObserve,key=counter,0,expect reference\n",
            "1,1,FakeWait,key=counter;waitTime=10,0,last action definition\n",
            "1,2,FakeRead,key=counter,0,later\n",
        ),
        &catalog,
    );
    // 文書 03 §1 L9, HC-041/153: Expect does not alter the Action chain.
    let action = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(1)))
        .unwrap();
    assert_eq!(action.definition, Some(EventId(0)));
    assert_eq!(action.state.value(), Some(&ContextState::DefinedCandidate));
    let expect = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(2)))
        .unwrap();
    assert_eq!(expect.definition, None);
    assert!(uncertain(&expect.state, SlotKey { tc: 1, sequence: 1 }));
    let later = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(4)))
        .unwrap();
    assert_eq!(later.definition, Some(EventId(3)));
    assert!(later.state.basis.assumptions.contains(&"HC-153"));
    assert!(later.state.basis.assumptions.contains(&"HC-041"));
}

#[test]
fn multiple_unordered_definitions_propagate_until_a_later_definition() {
    let catalog = fixture::catalog(vec![
        fixture::supplied(
            "FakeDefine",
            CommandKind::Expect,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
        fixture::supplied(
            "FakeRead",
            CommandKind::Action,
            vec![CommandRole::ContextReference],
            "key",
        ),
    ]);
    let result = calculate(
        concat!(
            "1,1,FakeDefine,key=counter,0,one\n",
            "1,1,FakeDefine,key=counter,0,two\n",
            "2,1,FakeRead,key=counter,0,unknown latest\n",
            "3,1,FakeDefine,key=counter,0,sole definition\n",
            "4,1,FakeRead,key=counter,0,known latest\n",
        ),
        &catalog,
    );
    let first = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(2)))
        .unwrap();
    assert_eq!(first.definition, None);
    assert!(uncertain(&first.state, SlotKey { tc: 1, sequence: 1 }));
    let last = result
        .contexts
        .iter()
        .find(|link| link.reference == Some(EventId(4)))
        .unwrap();
    assert_eq!(last.definition, Some(EventId(3)));
    assert_eq!(last.state.value(), Some(&ContextState::DefinedCandidate));
}

#[test]
fn expect_resource_roles_never_create_ordered_same_slot_pairs_or_orphans() {
    for (first, second) in [("FakeStop", "FakeStart"), ("FakeStart", "FakeStop")] {
        for (start, stop) in [
            (CommandKind::Action, CommandKind::Expect),
            (CommandKind::Expect, CommandKind::Action),
        ] {
            let result = calculate(
                &format!("1,1,{first},key=FAKE-X,0,first\n1,1,{second},key=FAKE-X,0,second\n"),
                &commands(start, stop),
            );
            assert_eq!(result.resources.len(), 2);
            assert!(result.resources.iter().all(|link| {
                uncertain(&link.state, SlotKey { tc: 1, sequence: 1 })
                    && !(link.start.is_some() && link.stop.is_some())
                    && link.overlaps_previous.is_none()
            }));
            assert_eq!(result.unordered_groups[0].events.len(), 2);
            assert_eq!(result.unordered_groups[0].domain, RelationDomain::Resource);
        }
    }
}

#[test]
fn ambiguous_resource_group_does_not_choose_a_last_start_or_skip_prior_stops() {
    let catalog = commands(CommandKind::Action, CommandKind::Expect);
    let result = calculate(
        concat!(
            "1,1,FakeStart,key=FAKE-X,0,incoming\n",
            "1,2,FakeStop,key=FAKE-X,0,ambiguous stop\n",
            "1,2,FakeStart,key=FAKE-X,0,possibly active\n",
            "1,2,FakeStart,key=FAKE-X,0,possibly active\n",
            "1,3,FakeStart,key=FAKE-X,0,next start\n",
            "1,4,FakeStop,key=FAKE-X,0,later stop\n",
        ),
        &catalog,
    );
    let incoming = result
        .resources
        .iter()
        .find(|link| link.start == Some(EventId(0)))
        .unwrap();
    assert_eq!(incoming.stop, Some(EventId(1))); // never incorrectly linked to later stop
    let later = result
        .resources
        .iter()
        .find(|link| link.start == Some(EventId(4)))
        .unwrap();
    assert_eq!(later.overlaps_previous, None); // no arbitrary last start from the group
    assert_eq!(later.stop, Some(EventId(5)));
    assert!(uncertain(&later.state, SlotKey { tc: 1, sequence: 2 }));
}

#[test]
fn repeated_ambiguous_resource_slots_keep_linear_shared_provenance() {
    let catalog = commands(CommandKind::Expect, CommandKind::Expect);
    for count in [64, 128, 256] {
        let mut body = String::new();
        for index in 1..=count {
            body.push_str(&format!(
                "1,{index},FakeStart,key=FAKE-X,0,start\n1,{index},FakeStop,key=FAKE-X,0,stop\n"
            ));
        }
        let result = calculate(&body, &catalog);
        assert_eq!(result.unordered_groups.len(), count);
        assert_eq!(result.resources.len(), 2 * count);
        assert_eq!(
            result
                .unordered_groups
                .iter()
                .map(|group| group.events.len())
                .sum::<usize>(),
            2 * count
        );
        for link in &result.resources {
            let Outcome::Undetermined(issues) = &link.state.outcome else {
                panic!("ambiguous resource link became determined");
            };
            assert_eq!(
                issues
                    .iter()
                    .filter(|issue| matches!(issue.reason, Reason::RelationSlotOrderUnspecified(_)))
                    .count(),
                1
            );
            assert!(link.state.rows.len() <= 3);
        }
    }
}
