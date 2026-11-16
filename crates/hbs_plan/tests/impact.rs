#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_catalog::{Evidence, Knowledge};
use hbs_doc::{Column, Document, Edit, LineEnding, RowPosition};
use hbs_plan::*;

const WINDOWS: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,key=FAKE-A,100,first\n",
    "1,1,FakeAction,key=FAKE-B,300,winner\n",
    "1,1,FakeExpect,key=FAKE-B,1000,expect\n",
);
fn impact(result: &EditImpacts, kind: ImpactKind) -> &EditImpact {
    result
        .impacts
        .iter()
        .find(|impact| impact.kind == kind)
        .unwrap()
}
fn edit(source: &str, row: usize, column: Column, value: &str) -> EditImpacts {
    let mut session = EditSession::new(Document::from_text(source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let id = session.editor().document().rows()[row].id;
    session
        .apply(&[Edit::SetCell {
            row: id,
            column,
            value: value.into(),
        }])
        .unwrap();
    compare_edits(&before, &session.snapshot(Some(&catalog)))
}
fn duration(facts: &SnapshotFacts, slot: usize) -> u64 {
    facts.plan.slots[slot]
        .observation
        .value()
        .unwrap()
        .duration
        .0
}
fn has<T>(fact: &Fact<T>, reason: &Reason) -> bool {
    matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.iter().any(|issue| &issue.reason == reason))
}

#[test]
fn doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner() {
    // 文書 03 §1 L19~L20: Action 100/300 + Expect 1000 => 300, never a sum.
    let result = edit(WINDOWS, 2, Column::WindowTime, "2000");
    let expect = impact(&result, ImpactKind::ExpectTime);
    assert_eq!(duration(&result.before, 0), 300);
    assert_eq!(duration(&result.after, 0), 300);
    assert_eq!(expect.change.value(), Some(&ImpactChange::Changed));
    assert!(
        expect
            .notices
            .contains(&ImpactNotice::ExpectTimeDoesNotExtendActionWindow)
    );
    assert!(expect.change.basis.assumptions.contains(&"HC-047"));
    assert!(Rule::EditExpectTime.reference().contains("L19"));
    assert_eq!(
        expect
            .before
            .iter()
            .filter(|r| matches!(r, ImpactFactRef::Slot(_)))
            .count(),
        1
    );
    let result = edit(WINDOWS, 1, Column::WindowTime, "400");
    let action = impact(&result, ImpactKind::ActionOrderOrTime);
    assert_eq!(
        (duration(&result.before, 0), duration(&result.after, 0)),
        (300, 400)
    );
    assert_eq!(
        result.after.plan.slots[0]
            .observation
            .value()
            .unwrap()
            .determined_by,
        vec![result.after.plan.rows[1].id]
    );
    assert_eq!(action.change.value(), Some(&ImpactChange::Changed));
    assert_eq!(
        result.before.plan.slots[0].action_order.value(),
        result.after.plan.slots[0].action_order.value()
    );
}

#[test]
fn expect_only_time_edit_recalculates_the_shared_maximum() {
    // 文書 03 §1 L15 (Expect-only), §6 L80.
    let source = format!(
        "{}1,1,FakeExpect,key=FAKE-C,1000,fake\n1,1,FakeExpect,key=FAKE-D,300,fake\n",
        fixture::HEADER
    );
    let result = edit(&source, 0, Column::WindowTime, "2000");
    assert_eq!(
        (duration(&result.before, 0), duration(&result.after, 0)),
        (1000, 2000)
    );
    assert_eq!(
        impact(&result, ImpactKind::ExpectTime).change.value(),
        Some(&ImpactChange::Changed)
    );
    assert!(impact(&result, ImpactKind::ExpectTime).notices.is_empty());
}

#[test]
fn expect_slot_move_reports_both_windows_and_unknown_reception_range() {
    // 文書 02 §1 L25 / HC-061 and 文書 03 §1 L14~L15.
    // Old slot stays at 300; the new Expect-only slot is 1000.
    let result = edit(WINDOWS, 2, Column::Sequence, "2");
    assert_eq!(duration(&result.before, 0), 300);
    assert_eq!(
        (duration(&result.after, 0), duration(&result.after, 1)),
        (300, 1000)
    );
    let moved = impact(&result, ImpactKind::ExpectPlacement);
    assert_eq!(
        moved.slots,
        vec![
            SlotKey { tc: 1, sequence: 1 },
            SlotKey { tc: 1, sequence: 2 }
        ]
    );
    assert!(moved.notices.contains(&ImpactNotice::EvidenceScopeChanges));
    assert!(moved.change.basis.assumptions.contains(&"HC-061"));
    assert!(has(&moved.change, &Reason::EvidenceRangeNotModeled));
    assert!(moved.before.contains(&ImpactFactRef::Slot(0)));
    assert!(moved.after.contains(&ImpactFactRef::Slot(0)));
    assert!(moved.after.contains(&ImpactFactRef::Slot(1)));
}

#[test]
fn expect_reordering_keeps_consumption_notice_without_guessing_channel_keys() {
    let source = format!(
        "{}1,1,FakeExpect,key=FAKE-C;channel=FAKE-A;id=FAKE-B,10,fake\n1,1,FakeExpect,key=FAKE-D;channel=FAKE-A;id=FAKE-B,20,fake\n",
        fixture::HEADER
    );
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let rows = session.editor().document().rows();
    let (first, second) = (rows[0].id, rows[1].id);
    session
        .apply(&[Edit::MoveRow {
            row: second,
            at: RowPosition::Before(first),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&catalog)));
    let moved = impact(&result, ImpactKind::ExpectPlacement);
    // 文書 03 §4 L61~L62 / HC-066; Params key names prove no channel identity.
    assert!(
        moved
            .notices
            .contains(&ImpactNotice::ObservationAndConsumptionChange)
    );
    assert!(!moved.notices.contains(&ImpactNotice::EvidenceScopeChanges));
    assert!(moved.change.basis.assumptions.contains(&"HC-066"));
    assert!(has(&moved.change, &Reason::ChannelIdentityNotProvided));
    assert_eq!(
        (duration(&result.before, 0), duration(&result.after, 0)),
        (20, 20)
    );
}

#[test]
fn action_reordering_exposes_before_and_after_action_sequence() {
    let mut session = EditSession::new(Document::from_text(WINDOWS));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let (first, second) = (
        before.facts().plan.rows[0].id,
        before.facts().plan.rows[1].id,
    );
    session
        .apply(&[Edit::MoveRow {
            row: second,
            at: RowPosition::Before(first),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&catalog)));
    // 文書 03 §1 L9; §6 L79: file-order Action sequence, same max 300.
    assert_eq!(
        result.before.plan.slots[0].action_order.value().unwrap(),
        &vec![first, second]
    );
    assert_eq!(
        result.after.plan.slots[0].action_order.value().unwrap(),
        &vec![second, first]
    );
    assert_eq!(
        impact(&result, ImpactKind::ActionOrderOrTime)
            .change
            .value(),
        Some(&ImpactChange::Changed)
    );
    assert_eq!(
        (duration(&result.before, 0), duration(&result.after, 0)),
        (300, 300)
    );
}

#[test]
fn doc02_wait_move_preserves_direct_wait_and_exposes_new_position() {
    let source = format!(
        "{}1,2,Wait,waitTime=100,0,100ms 직접 대기\n",
        fixture::HEADER
    );
    let result = edit(&source, 0, Column::Sequence, "4");
    // 文書 02 §3 L54, L58; 文書 03 §6 L82. No shared-window addition.
    let before = result.before.waits[0].value().unwrap();
    let after = result.after.waits[0].value().unwrap();
    assert_eq!(before.slot.sequence, 2);
    assert_eq!(after.slot.sequence, 4);
    assert_eq!(before.direct_wait.duration, PlannedMillis(100));
    assert_eq!(after.direct_wait.duration, PlannedMillis(100));
    let moved = impact(&result, ImpactKind::WaitPlacement);
    assert_eq!(moved.change.value(), Some(&ImpactChange::Changed));
    assert!(moved.before.contains(&ImpactFactRef::Wait(0)));
    assert!(moved.after.contains(&ImpactFactRef::Wait(0)));
}

#[test]
fn wait_move_inside_action_order_reports_positions_even_if_shared_cycle_is_unknown() {
    let source = format!(
        "{}1,1,FakeAction,key=FAKE-X,100,fake\n1,1,Wait,waitTime=100,0,fake\n",
        fixture::HEADER
    );
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let (action, wait) = (
        before.facts().plan.rows[0].id,
        before.facts().plan.rows[1].id,
    );
    session
        .apply(&[Edit::MoveRow {
            row: wait,
            at: RowPosition::Before(action),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&catalog)));
    assert_eq!(result.before.waits[0].value().unwrap().action_index, 1);
    assert_eq!(result.after.waits[0].value().unwrap().action_index, 0);
    assert_eq!(
        impact(&result, ImpactKind::WaitPlacement).change.value(),
        Some(&ImpactChange::Changed)
    );
}

#[test]
fn duplication_reports_new_overlap_and_changed_context_source_with_evidence() {
    let source = format!(
        "{}1,1,FakeBegin,token=FAKE-X,0,fake\n2,1,FakeEnd,token=FAKE-X,0,fake\n",
        fixture::HEADER
    );
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let before = session.snapshot(Some(&catalog));
    let (start, stop) = (
        before.facts().plan.rows[0].id,
        before.facts().plan.rows[1].id,
    );
    session
        .apply(&[Edit::DuplicateRow {
            row: start,
            at: RowPosition::Before(stop),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&catalog)));
    let relation = impact(&result, ImpactKind::PersistentRelations);
    // 文書 03 §6 L83, §5 L67~L69: compare resulting relations, not an edit label.
    assert_eq!(relation.change.value(), Some(&ImpactChange::Changed));
    assert!(
        result
            .after
            .relations
            .resources
            .iter()
            .any(|link| link.overlaps_previous.is_some())
    );
    assert!(relation.change.basis.catalog_evidence.iter().any(|evidence| matches!(evidence, Evidence::Unverified(ids) if ids.contracts().any(|id| id.as_str() == "HC-190"))));
    assert!(
        relation
            .change
            .basis
            .assumptions
            .contains(&CONTEXT_PARAM_KEY_ASSUMPTION)
    );
    let mut session = EditSession::new(Document::from_text(fixture::CONTEXT));
    let before = session.snapshot(Some(&catalog));
    let (definition, reference) = (
        before.facts().plan.rows[0].id,
        before.facts().plan.rows[1].id,
    );
    session
        .apply(&[Edit::DuplicateRow {
            row: definition,
            at: RowPosition::Before(reference),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let result = compare_edits(&before, &session.snapshot(Some(&catalog)));
    // HC-041 orders Actions only. Both same-slot definitions remain possible
    // for the Expect, so duplication must not select the file-last definition.
    assert!(has(
        &impact(&result, ImpactKind::PersistentRelations).change,
        &Reason::RelationSlotOrderUnspecified(SlotKey { tc: 1, sequence: 1 }),
    ));
    assert_eq!(result.before.relations.unordered_groups[0].events.len(), 2);
    assert_eq!(result.after.relations.unordered_groups[0].events.len(), 3);
    let link = result
        .after
        .relations
        .contexts
        .iter()
        .find(|link| link.reference.is_some())
        .unwrap();
    assert_eq!(link.definition, None);
}

#[test]
fn unknown_facts_do_not_become_no_effect_even_when_unchanged() {
    for source in [
        "broken\n",
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,?,FakeAction,key=FAKE-X,10,fake\n",
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeAction,key=FAKE-X,bad,fake\n",
    ] {
        let session = EditSession::new(Document::from_text(source));
        let before = session.snapshot(Some(&fixture::snapshot()));
        let result = compare_edits(&before, &before);
        assert!(
            impact(&result, ImpactKind::ActionOrderOrTime)
                .change
                .value()
                .is_none()
        );
    }
    let session = EditSession::new(Document::from_text(WINDOWS));
    let snapshot = session.snapshot(None);
    assert!(
        compare_edits(&snapshot, &snapshot)
            .impacts
            .iter()
            .all(|impact| impact.change.value().is_none())
    );
    let result = edit(WINDOWS, 1, Column::WindowTime, "bad");
    assert!(
        impact(&result, ImpactKind::ActionOrderOrTime)
            .change
            .value()
            .is_none()
    );
    assert!(result.after.plan.slots[0].observation.value().is_none());
}

#[test]
fn description_edits_and_undo_report_no_change_when_semantics_are_known() {
    // 文書 02 §1 L21: Description has no execution semantics.
    // A separate context key avoids an unordered same-slot definition/reference.
    let source = WINDOWS.replace("FakeExpect,key=FAKE-B", "FakeExpect,key=FAKE-C");
    let result = edit(&source, 0, Column::Description, "changed description");
    assert!(
        result
            .impacts
            .iter()
            .all(|impact| impact.change.value() == Some(&ImpactChange::NoChange))
    );
    let mut session = EditSession::new(Document::from_text(&source));
    let catalog = fixture::snapshot();
    let original = session.snapshot(Some(&catalog));
    let id = original.facts().plan.rows[1].id;
    session
        .apply(&[Edit::SetCell {
            row: id,
            column: Column::WindowTime,
            value: "400".into(),
        }])
        .unwrap();
    session.undo().unwrap();
    let undone = session.snapshot(Some(&catalog));
    assert!(
        compare_edits(&original, &undone)
            .impacts
            .iter()
            .all(|impact| impact.change.value() == Some(&ImpactChange::NoChange))
    );
    session.redo().unwrap();
    assert_eq!(
        impact(
            &compare_edits(&undone, &session.snapshot(Some(&catalog))),
            ImpactKind::ActionOrderOrTime
        )
        .change
        .value(),
        Some(&ImpactChange::Changed)
    );
    // Description edits do not erase existing uncertainty (T015 r2 F1).
    let unresolved = edit(WINDOWS, 0, Column::Description, "changed description");
    assert!(has(
        &impact(&unresolved, ImpactKind::PersistentRelations).change,
        &Reason::RelationSlotOrderUnspecified(SlotKey { tc: 1, sequence: 1 }),
    ));
}

#[test]
fn unrelated_editors_and_changed_catalog_content_never_produce_row_impacts() {
    // hbs_doc §6.4: RowId is local, not a cross-parse identity. Same bytes are insufficient.
    let a = EditSession::new(Document::from_text(WINDOWS));
    let b = EditSession::new(Document::from_text(WINDOWS));
    let catalog = fixture::snapshot();
    let before = a.snapshot(Some(&catalog));
    let result = compare_edits(&before, &b.snapshot(Some(&catalog)));
    assert!(has(&result.correspondence, &Reason::DifferentEditSessions));
    assert!(result.impacts.is_empty());
    let mut commands = catalog.commands().to_vec();
    commands[0].roles = Knowledge::NotProvided;
    let result = compare_edits(&before, &a.snapshot(Some(&fixture::catalog(commands))));
    assert!(has(&result.correspondence, &Reason::DifferentCatalogs));
    assert!(result.impacts.is_empty());
    assert!(
        compare_edits(&before, &a.snapshot(Some(&fixture::snapshot())))
            .correspondence
            .value()
            .is_some()
    );
}

#[test]
fn many_changed_rows_share_slot_facts_once_and_wait_unknowns_are_indirect() {
    let mut source = fixture::HEADER.to_owned();
    for _ in 0..128 {
        source.push_str("1,1,Wait,waitTime=10,0,fake\n");
    }
    source.push_str("1,1,NotInCatalog,,0,fake\n");
    let session = EditSession::new(Document::from_text(&source));
    let before = session.snapshot(Some(&fixture::snapshot()));
    let result = compare_edits(&before, &before);
    assert!(result.before.waits.iter().all(|fact| matches!(&fact.outcome, Outcome::Undetermined(issues) if issues.len() == 1 && matches!(issues[0].reason, Reason::SlotActionOrderIncomplete(_)))));
    for impact in &result.impacts {
        assert!(
            impact
                .before
                .iter()
                .filter(|reference| matches!(reference, ImpactFactRef::Slot(_)))
                .count()
                <= 1
        );
    }
}
