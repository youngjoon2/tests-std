#![allow(clippy::unwrap_used, clippy::expect_used)]
// Shared fake supplier fixture also contains context examples used by other suites.
#[allow(dead_code)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_doc::{Column, Document, Edit, LineEnding, RowPosition};
use hbs_plan::*;

const ROWS: &str = concat!(
    "1,1,FakeAction,key=FAKE-A,100,first\n",
    "1,1,FakeAction,key=FAKE-B,300,second\n",
    "1,1,FakeExpect,key=FAKE-B,1000,expect\n",
    "1,2,Wait,waitTime=100,0,wait\n",
);

#[derive(Clone, Copy, Debug)]
enum Case {
    ActionOrder,
    ActionTime,
    ExpectTime,
    ExpectMove,
    WaitMove,
}

impl Case {
    fn kind(self) -> ImpactKind {
        match self {
            Self::ActionOrder | Self::ActionTime => ImpactKind::ActionOrderOrTime,
            Self::ExpectTime => ImpactKind::ExpectTime,
            Self::ExpectMove => ImpactKind::ExpectPlacement,
            Self::WaitMove => ImpactKind::WaitPlacement,
        }
    }

    fn origin(self) -> u64 {
        if matches!(self, Self::WaitMove) { 2 } else { 1 }
    }
}

fn compare(case: Case, extra: &str) -> EditImpacts {
    let source = format!("{}{ROWS}{extra}", fixture::HEADER);
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let rows = session.editor().document().rows();
    let edit = match case {
        Case::ActionOrder => Edit::MoveRow {
            row: rows[1].id,
            at: RowPosition::Before(rows[0].id),
            separator: LineEnding::Lf,
        },
        Case::ActionTime | Case::ExpectTime | Case::ExpectMove | Case::WaitMove => {
            let (row, column, value) = match case {
                Case::ActionTime => (1, Column::WindowTime, "400"),
                Case::ExpectTime => (2, Column::WindowTime, "2000"),
                Case::ExpectMove => (2, Column::Sequence, "3"),
                Case::WaitMove => (3, Column::Sequence, "3"),
                Case::ActionOrder => unreachable!(),
            };
            Edit::SetCell {
                row: rows[row].id,
                column,
                value: value.into(),
            }
        }
    };
    session.apply(&[edit]).unwrap();
    compare_edits(&before, &session.snapshot(Some(&catalog)))
}

fn impact(result: &EditImpacts, kind: ImpactKind) -> &EditImpact {
    result
        .impacts
        .iter()
        .find(|impact| impact.kind == kind)
        .unwrap()
}

fn issues(impact: &EditImpact) -> &[Issue] {
    match &impact.change.outcome {
        Outcome::Determined(_) => &[],
        Outcome::Undetermined(issues) => issues,
    }
}

fn assert_local_values(result: &EditImpacts, case: Case) {
    let local = impact(result, case.kind());
    if matches!(case, Case::ExpectMove) {
        // 文書 02 §1 L25 / HC-061: the slot facts are known; the actual
        // reception range is still outside T015, independently of missing rows.
        assert_eq!(issues(local).len(), 1);
        assert_eq!(issues(local)[0].reason, Reason::EvidenceRangeNotModeled);
    } else {
        assert_eq!(
            local.change.value(),
            Some(&ImpactChange::Changed),
            "{case:?}"
        );
    }
    for (facts, references) in [
        (&result.before, &local.before),
        (&result.after, &local.after),
    ] {
        for reference in references {
            match reference {
                ImpactFactRef::Slot(index) if !matches!(case, Case::WaitMove) => {
                    assert!(facts.plan.slots[*index].action_order.value().is_some());
                    assert!(facts.plan.slots[*index].observation.value().is_some());
                }
                ImpactFactRef::Wait(index) => assert!(facts.waits[*index].value().is_some()),
                _ => {}
            }
        }
    }
    assert!(
        local
            .before
            .iter()
            .any(|r| matches!(r, ImpactFactRef::Slot(_)))
    );
    assert!(
        local
            .after
            .iter()
            .any(|r| matches!(r, ImpactFactRef::Slot(_)))
    );
}

#[test]
fn unrelated_missing_command_does_not_poison_any_slot_local_edit() {
    // T015 r2 manager decision 3; 文書 03 §6 L79~L82. A different TC's
    // classification cannot change this slot's order, window, or Wait position.
    for case in [
        Case::ActionOrder,
        Case::ActionTime,
        Case::ExpectTime,
        Case::ExpectMove,
        Case::WaitMove,
    ] {
        let result = compare(case, "99,1,NotInCatalog,,0,unrelated\n");
        assert_local_values(&result, case);
        let missing = result.before.plan.rows[4].id;
        assert!(!impact(&result, case.kind()).rows.contains(&missing));
        // Persistent relations keep their document-wide uncertainty (HC-069/190).
        assert!(
            issues(impact(&result, ImpactKind::PersistentRelations))
                .iter()
                .any(|issue| issue.row == Some(missing) && issue.reason == Reason::CommandMissing)
        );
    }
}

#[test]
fn same_slot_missing_command_blocks_local_edits_once_per_cause() {
    // T015 r2 decision 3: the same unknown row is read through row, order,
    // observation, and both snapshots, but contributes only one cause.
    for case in [
        Case::ActionOrder,
        Case::ActionTime,
        Case::ExpectTime,
        Case::ExpectMove,
        Case::WaitMove,
    ] {
        let extra = format!("1,{},NotInCatalog,,0,related\n", case.origin());
        let result = compare(case, &extra);
        let local = impact(&result, case.kind());
        let missing = result.before.plan.rows[4].id;
        assert!(local.change.value().is_none(), "{case:?}");
        assert_eq!(
            issues(local)
                .iter()
                .filter(|issue| {
                    issue.row == Some(missing) && issue.reason == Reason::CommandMissing
                })
                .count(),
            1,
            "{case:?}"
        );
        for item in &result.impacts {
            for (index, issue) in issues(item).iter().enumerate() {
                assert!(!issues(item)[..index].contains(issue));
            }
        }
    }
}

#[test]
fn unplaced_rows_only_block_slots_matching_their_known_identity_component() {
    // T015 r2 decision 3 / interfaces.md 4.6: no guessed TC or Sequence.
    // A known mismatching component is enough to exclude a candidate slot.
    for extra in [
        "99,?,NotInCatalog,,0,other test case\n",
        "?,99,NotInCatalog,,0,other sequence\n",
    ] {
        for case in [
            Case::ActionTime,
            Case::ExpectTime,
            Case::ExpectMove,
            Case::WaitMove,
        ] {
            let result = compare(case, extra);
            assert_local_values(&result, case);
            assert_eq!(result.before.plan.order.gaps.len(), 1);
            assert!(
                !impact(&result, case.kind())
                    .rows
                    .contains(&result.before.plan.rows[4].id)
            );
        }
    }
    for extra in [
        "1,?,NotInCatalog,,0,matching test case\n",
        "?,1,NotInCatalog,,0,matching sequence\n",
        "?,?,NotInCatalog,,0,unknown both\n",
    ] {
        let result = compare(Case::ActionTime, extra);
        let local = impact(&result, ImpactKind::ActionOrderOrTime);
        assert!(local.change.value().is_none());
        assert!(local.rows.contains(&result.before.plan.rows[4].id));
        assert!(result.before.plan.slots[0].observation.value().is_none());
    }
}

#[test]
fn replacing_an_id_with_identical_source_still_limits_the_edit_scope() {
    // hbs_doc §6.4: equal bytes do not imply the same row identity. A local
    // delete/insert transaction must not expose unrelated slot uncertainty.
    let source = format!("{}{ROWS}99,1,NotInCatalog,,0,unrelated\n", fixture::HEADER);
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let first = before.facts().plan.rows[0].id;
    let second = before.facts().plan.rows[1].id;
    session
        .apply(&[
            Edit::DeleteRow { row: first },
            Edit::InsertRow {
                at: RowPosition::Before(second),
                values: ["1", "1", "FakeAction", "key=FAKE-A", "100", "first"].map(str::to_owned),
                separator: LineEnding::Lf,
            },
        ])
        .unwrap();
    let after = session.snapshot(Some(&catalog));
    assert_eq!(
        before.facts().plan.inputs.document_source,
        after.facts().plan.inputs.document_source
    );
    assert_ne!(first, after.facts().plan.rows[0].id);
    let result = compare_edits(&before, &after);
    let local = impact(&result, ImpactKind::ActionOrderOrTime);
    assert_eq!(local.change.value(), Some(&ImpactChange::Changed));
    assert_eq!(local.slots, vec![SlotKey { tc: 1, sequence: 1 }]);
}

#[test]
fn many_wait_positions_share_the_original_slot_order_cause() {
    let source = format!(
        "{}1,1,Wait,waitTime=100,0,first\n1,1,Wait,waitTime=200,0,second\n1,1,NotInCatalog,,0,missing\n",
        fixture::HEADER,
    );
    let session = EditSession::new(Document::from_text(&source));
    let snapshot = session.snapshot(Some(&fixture::snapshot()));
    let result = compare_edits(&snapshot, &snapshot);
    let wait = impact(&result, ImpactKind::WaitPlacement);
    // The per-Wait snapshot indirection remains available, but its common source
    // is reported once by the aggregate impact (T015 r2 manager decision 3).
    assert_eq!(issues(wait).len(), 1);
    assert_eq!(issues(wait)[0].reason, Reason::CommandMissing);
    assert_eq!(
        wait.before
            .iter()
            .filter(|r| matches!(r, ImpactFactRef::Wait(_)))
            .count(),
        2
    );
}

#[test]
fn unordered_definition_groups_remain_visible_in_persistent_impacts() {
    let mut commands = fixture::snapshot().commands().to_vec();
    commands.push(fixture::supplied(
        "FakeExpectDefinition",
        hbs_catalog::CommandKind::Expect,
        vec![hbs_catalog::CommandRole::ContextDefinition],
        "key",
    ));
    let catalog = fixture::catalog(commands);
    let source = format!(
        "{}1,1,FakeAction,key=FAKE-A,10,action\n1,1,FakeExpectDefinition,key=FAKE-A,10,expect\n",
        fixture::HEADER,
    );
    let session = EditSession::new(Document::from_text(&source));
    let snapshot = session.snapshot(Some(&catalog));
    let result = compare_edits(&snapshot, &snapshot);
    let relation = impact(&result, ImpactKind::PersistentRelations);
    // 文書 03 §1 L9 orders Actions only. Even when each supplied definition
    // exists, their within-slot order is unknown and must survive aggregation.
    assert!(
        relation
            .before
            .contains(&ImpactFactRef::RelationOrderGroup(0))
    );
    assert!(
        relation
            .after
            .contains(&ImpactFactRef::RelationOrderGroup(0))
    );
    assert!(issues(relation).iter().any(|issue| matches!(
        issue.reason,
        Reason::RelationSlotOrderUnspecified(SlotKey { tc: 1, sequence: 1 })
    )));
}
