use super::*;
use crate::slots::*;
use hbs_plan::{ImpactChange, ImpactKind, ImpactNotice, Outcome, Reason, SlotKey};

#[path = "../../../fixtures/slot_edits.rs"]
mod fixture;
#[path = "../../../../hbs_plan/fixtures/relations.rs"]
mod knowledge;

const SLOT: SlotKey = SlotKey { tc: 1, sequence: 1 };

fn preview(
    cx: &TestAppContext,
    doc: &Entity<OpenDocument>,
    command: SlotCommand,
) -> (SlotPreviewId, Arc<SlotPreview>) {
    let base = snapshot(cx, doc).stamp;
    let id = cx.update(|cx| doc.update(cx, |doc, cx| doc.request_slot_preview(base, command, cx)));
    cx.run_until_parked();
    let result = cx.read(|cx| match &doc.read(cx).slot_preview().unwrap().status {
        SlotPreviewStatus::Ready(preview) => preview.clone(),
        state => panic!("expected prepared preview: {state:?}"),
    });
    (id, result)
}

fn accept(
    cx: &TestAppContext,
    doc: &Entity<OpenDocument>,
    id: &SlotPreviewId,
) -> Arc<OperationReceipt> {
    let operation = cx
        .update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(id, cx)))
        .unwrap();
    ready(cx, operation).unwrap()
}

fn numbers(tc: &str, sequence: &str) -> Numbers {
    Numbers {
        tc: tc.into(),
        sequence: sequence.into(),
    }
}

#[test]
fn every_slot_command_preserves_local_bytes_ids_and_one_history_step() {
    use fixture::*;
    let source = source();
    let tree = Tree::new(source.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let original = snapshot(&cx, &doc);
    let ids = original
        .document
        .rows()
        .iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    let first = ids[0];
    let last = ids[3];
    let cases = vec![
        (SlotCommand::SetRow { row: first, field: RowField::Command, value: "FakeNew".into() },
            source.replacen("FakeAction", "FakeNew", 1), vec![], 0),
        (SlotCommand::SetRow { row: first, field: RowField::WindowTime, value: "400".into() },
            source.replacen(",100,first", ",400,first", 1), vec![], 0),
        (SlotCommand::SetRow { row: first, field: RowField::Description, value: "한글, new".into() },
            source.replacen(",first\r\n", ",\"한글, new\"\r\n", 1), vec![], 0),
        (SlotCommand::Param { row: first, command: ParamCommand::SetValue { index: 0, value: "x;y=z".into() } },
            source.replacen("key=FAKE-A", "\"key=\"\"x;y=z\"\"\"", 1), vec![], 0),
        (SlotCommand::Param { row: first, command: ParamCommand::Rename { index: 0, key: "renamed".into() } },
            source.replacen("key=FAKE-A", "renamed=FAKE-A", 1), vec![], 0),
        (SlotCommand::Param { row: first, command: ParamCommand::Insert { index: 1, key: "enabled".into(), value: "false".into() } },
            source.replacen("key=FAKE-A", "key=FAKE-A;enabled=false", 1), vec![], 0),
        (SlotCommand::Param { row: first, command: ParamCommand::Remove { index: 0 } },
            source.replacen("key=FAKE-A", "", 1), vec![], 0),
        (SlotCommand::SetWindow { slot: SLOT, value: "500".into() },
            source.replacen(",100,first", ",500,first", 1).replacen(",1000,last", ",500,last", 1), vec![], 0),
        (SlotCommand::InsertRow { slot: SLOT, at: SlotPosition::End, row: NewRow { command: "FakeNew".into(), ..NewRow::default() }, newline: None },
            [HEADER, FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST, "1,1,FakeNew,,,\n", TAIL].concat(), vec![], 1),
        (SlotCommand::InsertRow { slot: SLOT, at: SlotPosition::Before(first), row: NewRow::default(), newline: None },
            [HEADER, "1,1,,,,\r\n", FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat(), vec![], 1),
        (SlotCommand::DeleteRow { row: first },
            [HEADER, BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat(), vec![first], 0),
        (SlotCommand::DuplicateRow { row: first, newline: None },
            [HEADER, FIRST, FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat(), vec![], 1),
        (SlotCommand::MoveRow { slot: SLOT, row: last, at: SlotPosition::Before(first), newline: None },
            [HEADER, LAST, FIRST, BETWEEN, OTHER, SECOND_SLOT, TAIL].concat(), vec![], 0),
        (SlotCommand::MoveRow { slot: SLOT, row: first, at: SlotPosition::End, newline: None },
            [HEADER, BETWEEN, OTHER, SECOND_SLOT, LAST, FIRST, TAIL].concat(), vec![], 0),
        (SlotCommand::Renumber { target: NumberTarget::Row(first), numbers: NumberChange { tc: Some("01".into()), sequence: Some(String::new()) } },
            source.replacen("1,1,FakeAction", "01,,FakeAction", 1), vec![], 0),
        (SlotCommand::Renumber { target: NumberTarget::Slot(SLOT), numbers: NumberChange { tc: None, sequence: Some("8".into()) } },
            source.replace("1,1,", "1,8,"), vec![], 0),
        (SlotCommand::Renumber { target: NumberTarget::TestCase(1), numbers: NumberChange { tc: Some("9".into()), sequence: None } },
            source.replace("1,1,", "9,1,").replace("1,2,", "9,2,"), vec![], 0),
        (SlotCommand::DuplicateSlot { slot: SLOT, numbers: numbers("4", "7"), newline: None },
            [HEADER, FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST,
                "4,7,FakeAction,key=FAKE-A,100,first\n4,7,FakeExpect,key=FAKE-A,1000,last\n", TAIL].concat(), vec![], 2),
        (SlotCommand::DeleteSlot { slot: SLOT },
            [HEADER, BETWEEN, OTHER, SECOND_SLOT, TAIL].concat(), vec![first, last], 0),
        (SlotCommand::DuplicateTestCase { tc: 1, new_tc: "4".into(), newline: None },
            [HEADER, FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST,
                "4,1,FakeAction,key=FAKE-A,100,first\n4,2,FakeAction,key=FAKE-C,300,second slot\n4,1,FakeExpect,key=FAKE-A,1000,last\n", TAIL].concat(), vec![], 3),
        (SlotCommand::DeleteTestCase { tc: 1 },
            [HEADER, BETWEEN, OTHER, TAIL].concat(), vec![first, ids[2], last], 0),
        (SlotCommand::NewSlot { numbers: numbers("1", "5"), at: DocumentPosition::After(first), newline: Some(Newline::Lf) },
            [HEADER, FIRST, "1,5,,,,\r\n", BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat(), vec![], 1),
        (SlotCommand::NewTestCase { numbers: numbers("", "01"), at: DocumentPosition::Before(first), newline: None },
            [HEADER, ",01,,,,\r\n", FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat(), vec![], 1),
    ];
    for (command, expected, removed, added) in cases {
        let before = snapshot(&cx, &doc);
        let label = format!("{command:?}");
        let (id, preview) = preview(&cx, &doc, command);
        // T075 decisions 1,3,4 / DOC-1 / document 02 §5 L82:
        // the hand-written whole expected byte string fixes BOTH changed and untouched ranges.
        assert_eq!(snapshot(&cx, &doc).stamp, before.stamp, "{label}");
        assert_eq!(
            snapshot(&cx, &doc).document.as_bytes(),
            source.as_bytes(),
            "{label}"
        );
        assert!(preview.changed(), "{label}");
        assert_eq!(preview.inserted().len(), added, "{label}");
        assert_eq!(
            preview
                .removed()
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            removed,
            "{label}"
        );
        assert_eq!(preview.impacts().impacts.len(), 5, "{label}");
        let receipt = accept(&cx, &doc, &id);
        assert!(
            matches!(
                receipt.result,
                OperationResult::Edited(Ok(EditOutcome { changed: true, .. }))
            ),
            "{label}"
        );
        let applied = snapshot(&cx, &doc);
        assert_eq!(applied.document.as_bytes(), expected.as_bytes(), "{label}");
        for &old in &ids {
            assert_eq!(
                applied.document.row(old).is_some(),
                !removed.contains(&old),
                "{label}"
            );
        }
        let new_ids = applied
            .document
            .rows()
            .iter()
            .filter(|row| !ids.contains(&row.id))
            .map(|row| row.id)
            .collect::<Vec<_>>();
        assert_eq!(new_ids.len(), added, "{label}");
        assert_eq!(
            new_ids
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            added
        );
        if let Some(moved) = preview.moved().first() {
            assert_eq!(
                applied.document.row(moved.row).unwrap().line,
                moved.after_line
            );
        }
        apply(&cx, &doc, DocumentCommand::Undo);
        let undone = snapshot(&cx, &doc);
        assert_eq!(undone.document.as_bytes(), source.as_bytes(), "{label}");
        assert_eq!(
            undone
                .document
                .rows()
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            ids,
            "{label}"
        );
        assert!(!undone.can_undo, "{label}");
    }
}

const WINDOWS: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,key=FAKE-A,100,first\n",
    "1,1,FakeAction,key=FAKE-B,300,winner\n",
    "1,1,FakeExpect,key=FAKE-B,1000,expect\n"
);

#[test]
fn reordering_and_renumbering_the_same_action_have_different_previews() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    let doc = open(&cx, &project, tree.path());
    let rows = snapshot(&cx, &doc).document;
    let first = rows.rows()[0].id;
    let second = rows.rows()[1].id;
    let (_, moved) = preview(
        &cx,
        &doc,
        SlotCommand::MoveRow {
            slot: SLOT,
            row: first,
            at: SlotPosition::End,
            newline: None,
        },
    );
    let (_, numbered) = preview(
        &cx,
        &doc,
        SlotCommand::Renumber {
            target: NumberTarget::Row(first),
            numbers: NumberChange {
                tc: None,
                sequence: Some("2".into()),
            },
        },
    );
    // SLOT-2 / document 03 §1 L9 and §6 L79: file order vs slot membership.
    assert!(moved.cells().is_empty());
    assert_eq!(moved.moved()[0].row, first);
    assert_eq!(moved.impacts().after.plan.slots.len(), 1);
    assert_eq!(
        moved.impacts().after.plan.slots[0]
            .action_order
            .value()
            .unwrap(),
        &vec![second, first]
    );
    assert!(numbered.moved().is_empty());
    assert_eq!(numbered.cells().len(), 1);
    assert_eq!(
        (numbered.cells()[0].row, numbered.cells()[0].column),
        (first, Column::Sequence)
    );
    assert_eq!(numbered.impacts().after.plan.slots.len(), 2);
    assert_eq!(
        numbered.impacts().after.plan.slots[0]
            .action_order
            .value()
            .unwrap(),
        &vec![second]
    );
    assert_eq!(
        numbered.impacts().after.plan.slots[1]
            .action_order
            .value()
            .unwrap(),
        &vec![first]
    );
}

#[test]
fn duplication_at_unterminated_eof_preserves_original_spelling_and_undo() {
    let source = "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,Fake,\"key=\"\"a;b=c\"\"\",100,\"quoted\"";
    let tree = Tree::new(source.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let before = snapshot(&cx, &doc);
    let row = before.document.rows()[0].id;
    let (id, p) = preview(
        &cx,
        &doc,
        SlotCommand::DuplicateRow {
            row,
            newline: Some(Newline::Lf),
        },
    );
    assert_eq!(
        p.inserted()[0].source,
        "1,1,Fake,\"key=\"\"a;b=c\"\"\",100,\"quoted\""
    );
    accept(&cx, &doc, &id);
    // Interface 1 §6.2 / T075 r2 B1: After EOF adds only the missing boundary;
    // DuplicateRow retains the source row's missing final newline and quotes.
    assert_eq!(
        snapshot(&cx, &doc).document.source(),
        format!("{source}\n1,1,Fake,\"key=\"\"a;b=c\"\"\",100,\"quoted\"")
    );
    apply(&cx, &doc, DocumentCommand::Undo);
    assert_eq!(snapshot(&cx, &doc).document.source(), source);
    assert_eq!(snapshot(&cx, &doc).document.rows()[0].id, row);
    assert!(!snapshot(&cx, &doc).can_undo);
}

#[test]
fn window_preview_lists_exact_cells_and_noop_keeps_revision_and_redo() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let ids = snapshot(&cx, &doc)
        .document
        .rows()
        .iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    let (id, p) = preview(
        &cx,
        &doc,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "500".into(),
        },
    );
    // Document 03 §1 L19~22: three explicit changes, never just the former winning Action.
    assert_eq!(
        p.cells()
            .iter()
            .map(|c| (c.row, c.column, c.before.as_str(), c.after.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (ids[0], Column::WindowTime, "100", "500"),
            (ids[1], Column::WindowTime, "300", "500"),
            (ids[2], Column::WindowTime, "1000", "500")
        ]
    );
    accept(&cx, &doc, &id);
    let current = snapshot(&cx, &doc);
    let (id, p) = preview(
        &cx,
        &doc,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "500".into(),
        },
    );
    assert!(!p.changed());
    assert!(p.cells().is_empty());
    accept(&cx, &doc, &id);
    assert_eq!(snapshot(&cx, &doc).stamp, current.stamp);
    apply(&cx, &doc, DocumentCommand::Undo);
    let (_, p) = preview(
        &cx,
        &doc,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "300".into(),
        },
    );
    assert_eq!(
        p.cells().iter().map(|c| c.row).collect::<Vec<_>>(),
        vec![ids[0], ids[2]]
    );
    let unchanged = snapshot(&cx, &doc);
    let (id, p) = preview(
        &cx,
        &doc,
        SlotCommand::SetRow {
            row: ids[0],
            field: RowField::WindowTime,
            value: "100".into(),
        },
    );
    assert!(!p.changed());
    accept(&cx, &doc, &id);
    assert_eq!(snapshot(&cx, &doc).stamp, unchanged.stamp);
    assert!(snapshot(&cx, &doc).can_redo);
}

#[test]
fn newline_neighbors_explicit_choice_and_missing_choice_are_observable() {
    // T075 decision 5 / interface 1 §6.2: previous physical line, next line, explicit choice.
    for (source, explicit, expected) in [
        (
            "TC#,Sequence,Command,Params,WindowTime,Description",
            Some(Newline::CrLf),
            Some("TC#,Sequence,Command,Params,WindowTime,Description\r\n7,8,,,,\r\n"),
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description",
            Some(Newline::Lf),
            Some("TC#,Sequence,Command,Params,WindowTime,Description\n7,8,,,,\n"),
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description",
            None,
            None,
        ),
        (
            "TC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,Fake,,,eof",
            None,
            None,
        ),
    ] {
        let tree = Tree::new(source.as_bytes());
        let cx = TestAppContext::single();
        let project = project(&cx, &tree);
        let doc = open(&cx, &project, tree.path());
        let before = snapshot(&cx, &doc);
        let id = cx.update(|cx| {
            doc.update(cx, |doc, cx| {
                doc.request_slot_preview(
                    before.stamp.clone(),
                    SlotCommand::NewSlot {
                        numbers: numbers("7", "8"),
                        at: DocumentPosition::End,
                        newline: explicit,
                    },
                    cx,
                )
            })
        });
        cx.run_until_parked();
        if let Some(expected) = expected {
            accept(&cx, &doc, &id);
            assert_eq!(snapshot(&cx, &doc).document.source(), expected);
            apply(&cx, &doc, DocumentCommand::Undo);
        } else {
            cx.read(|cx| {
                assert!(matches!(
                    doc.read(cx).slot_preview().unwrap().status,
                    SlotPreviewStatus::Failed(SlotError::NewlineRequired)
                ))
            });
        }
        assert_eq!(snapshot(&cx, &doc).document.source(), source);
        assert!(!snapshot(&cx, &doc).can_undo);
    }
}

#[test]
fn five_impact_kinds_keep_plan_facts_and_uncertainty_without_promotion() {
    let waits = format!(
        "{}1,1,FakeAction,key=FAKE-A,100,fake\n1,1,Wait,waitTime=100,0,fake\n",
        knowledge::HEADER
    );
    let persistent = format!(
        "{}1,1,FakeBegin,token=FAKE-X,0,fake\n2,1,FakeEnd,token=FAKE-X,0,fake\n",
        knowledge::HEADER
    );
    for (source, kind) in [
        (WINDOWS, ImpactKind::ActionOrderOrTime),
        (WINDOWS, ImpactKind::ExpectTime),
        (WINDOWS, ImpactKind::ExpectPlacement),
        (waits.as_str(), ImpactKind::WaitPlacement),
        (persistent.as_str(), ImpactKind::PersistentRelations),
    ] {
        let tree = Tree::new(source.as_bytes());
        let cx = TestAppContext::single();
        let project = project(&cx, &tree);
        cx.update(|cx| {
            project.update(cx, |p, cx| {
                p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
            })
        });
        let doc = open(&cx, &project, tree.path());
        let document = snapshot(&cx, &doc).document;
        let ids = document.rows().iter().map(|row| row.id).collect::<Vec<_>>();
        let command = match kind {
            ImpactKind::ActionOrderOrTime => SlotCommand::MoveRow {
                slot: SLOT,
                row: ids[1],
                at: SlotPosition::Before(ids[0]),
                newline: None,
            },
            ImpactKind::ExpectTime => SlotCommand::SetRow {
                row: ids[2],
                field: RowField::WindowTime,
                value: "2000".into(),
            },
            ImpactKind::ExpectPlacement => SlotCommand::Renumber {
                target: NumberTarget::Row(ids[2]),
                numbers: NumberChange {
                    tc: None,
                    sequence: Some("2".into()),
                },
            },
            ImpactKind::WaitPlacement => SlotCommand::MoveRow {
                slot: SLOT,
                row: ids[1],
                at: SlotPosition::Before(ids[0]),
                newline: None,
            },
            ImpactKind::PersistentRelations => SlotCommand::DuplicateSlot {
                slot: SLOT,
                numbers: numbers("1", "1"),
                newline: None,
            },
        };
        let (_, p) = preview(&cx, &doc, command);
        let impacts = p.impacts();
        assert_eq!(impacts.impacts.len(), 5);
        let impact = impacts
            .impacts
            .iter()
            .find(|impact| impact.kind == kind)
            .unwrap();
        // Document 03 §6 L79~83 / interface 6 §11 / T075 r2 decision B2.
        if kind == ImpactKind::ExpectPlacement {
            let Outcome::Undetermined(issues) = &impact.change.outcome else {
                panic!("range must remain undetermined");
            };
            assert_eq!(
                issues.iter().map(|issue| &issue.reason).collect::<Vec<_>>(),
                vec![&Reason::EvidenceRangeNotModeled]
            );
            // Interface 6 §11 also returns rows supporting both shared slot facts:
            // the moved Expect, then the two Actions in the original slot.
            assert_eq!(impact.rows, vec![ids[2], ids[0], ids[1]]);
            assert_eq!(impact.slots, vec![SLOT, SlotKey { tc: 1, sequence: 2 }]);
            assert!(impact.notices.contains(&ImpactNotice::EvidenceScopeChanges));
            assert_eq!(
                p.cells().iter().map(|cell| cell.column).collect::<Vec<_>>(),
                vec![Column::Sequence]
            );
        } else {
            assert_eq!(
                impact.change.outcome,
                Outcome::Determined(ImpactChange::Changed),
                "{kind:?}"
            );
            assert!(impact.slots.contains(&SLOT));
        }
        match kind {
            ImpactKind::ActionOrderOrTime => {
                assert_eq!(
                    impacts.before.plan.slots[0].action_order.value().unwrap(),
                    &vec![ids[0], ids[1]]
                );
                assert_eq!(
                    impacts.after.plan.slots[0].action_order.value().unwrap(),
                    &vec![ids[1], ids[0]]
                );
                assert!(p.cells().is_empty());
                assert_eq!(p.moved()[0].row, ids[1]);
            }
            ImpactKind::ExpectTime => {
                // Document 03 §1 L19~20: Expect does not extend the 300ms Action maximum.
                assert_eq!(
                    impacts.before.plan.slots[0]
                        .observation
                        .value()
                        .unwrap()
                        .duration
                        .0,
                    300
                );
                assert_eq!(
                    impacts.after.plan.slots[0]
                        .observation
                        .value()
                        .unwrap()
                        .duration
                        .0,
                    300
                );
                assert!(
                    impact
                        .notices
                        .contains(&ImpactNotice::ExpectTimeDoesNotExtendActionWindow)
                );
                assert_eq!(impact.rows, vec![ids[2], ids[0], ids[1]]);
            }
            ImpactKind::ExpectPlacement => {}
            ImpactKind::WaitPlacement => {
                assert_eq!(impact.rows, vec![ids[1], ids[0]]);
                assert_eq!(impacts.before.waits[0].value().unwrap().action_index, 1);
                assert_eq!(impacts.after.waits[0].value().unwrap().action_index, 0);
                assert_eq!(
                    impacts.after.waits[0]
                        .value()
                        .unwrap()
                        .direct_wait
                        .duration
                        .0,
                    100
                );
            }
            ImpactKind::PersistentRelations => {
                assert_eq!(p.inserted().len(), 1);
                assert!(impact.rows.contains(&ids[0]));
                assert!(
                    impacts
                        .after
                        .relations
                        .resources
                        .iter()
                        .any(|link| link.overlaps_previous.is_some())
                );
            }
        }
    }
}

#[test]
fn absent_knowledge_keeps_cells_but_preserves_unavailable_reason() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let command = SlotCommand::SetWindow {
        slot: SLOT,
        value: "400".into(),
    };
    let (_, unavailable) = preview(&cx, &doc, command.clone());
    assert_eq!(unavailable.cells().len(), 3);
    let impact = &unavailable.impacts().impacts[0];
    assert!(
        matches!(&impact.change.outcome, Outcome::Undetermined(issues)
        if issues.iter().any(|issue| issue.reason == Reason::CatalogUnavailable))
    );
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    let (_, supplied) = preview(&cx, &doc, command);
    assert_eq!(unavailable.cells(), supplied.cells());
    assert_eq!(
        supplied.impacts().before.plan.slots[0]
            .observation
            .value()
            .unwrap()
            .duration
            .0,
        300
    );
    assert_eq!(
        supplied.impacts().after.plan.slots[0]
            .observation
            .value()
            .unwrap()
            .duration
            .0,
        400
    );
}

#[test]
fn context_duplication_keeps_undetermined_definition_candidates() {
    let tree = Tree::new(knowledge::CONTEXT.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    let doc = open(&cx, &project, tree.path());
    let row = snapshot(&cx, &doc).document.rows()[0].id;
    let (_, p) = preview(&cx, &doc, SlotCommand::DuplicateRow { row, newline: None });
    // Document 02 §3 L52~53 / interface 6 §11: same-slot definition/Expect order
    // remains uncertain; duplication must not promote it to a confirmed relation.
    let impact = p
        .impacts()
        .impacts
        .iter()
        .find(|impact| impact.kind == ImpactKind::PersistentRelations)
        .unwrap();
    assert!(
        matches!(&impact.change.outcome, Outcome::Undetermined(issues)
        if issues.iter().any(|issue| issue.reason == Reason::RelationSlotOrderUnspecified(SLOT)))
    );
    assert_eq!(
        p.impacts().before.relations.unordered_groups[0]
            .events
            .len(),
        2
    );
    assert_eq!(
        p.impacts().after.relations.unordered_groups[0].events.len(),
        3
    );
}

#[test]
fn queued_edit_rejects_preview_at_worker_stamp_check_without_touching_history() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let (id, _) = preview(
        &cx,
        &doc,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "400".into(),
        },
    );
    let (release, pause) = oneshot::channel();
    let paused = send(&cx, &doc, DocumentCommand::Pause(pause));
    let edit = send(&cx, &doc, prepend("# newer\n"));
    // The foreground still has the old stamp: the queue must enforce stale rejection too.
    let accepted = cx
        .update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
        .unwrap();
    release.send(()).unwrap();
    ready(&cx, paused).unwrap();
    ready(&cx, edit).unwrap();
    let receipt = ready(&cx, accepted).unwrap();
    assert!(matches!(
        receipt.result,
        OperationResult::Edited(Err(ServiceError::Stale { .. }))
    ));
    assert_eq!(
        snapshot(&cx, &doc).document.source(),
        format!("# newer\n{WINDOWS}")
    );
    apply(&cx, &doc, DocumentCommand::Undo);
    assert_eq!(snapshot(&cx, &doc).document.source(), WINDOWS);
    assert!(!snapshot(&cx, &doc).can_undo);
    let error = cx
        .update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
        .err()
        .unwrap();
    assert_eq!(error, SlotError::Stale);
}

#[test]
fn latest_request_wins_and_catalog_generation_invalidates_without_retargeting() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let catalog = Arc::new(knowledge::snapshot());
    cx.update(|cx| project.update(cx, |p, cx| p.set_catalog(Some(catalog.clone()), cx)));
    let doc = open(&cx, &project, tree.path());
    let base = snapshot(&cx, &doc).stamp;
    let (release, pause) = oneshot::channel();
    cx.update(|cx| doc.update(cx, |doc, _| doc.slots.pause_next = Some(pause)));
    let first = cx.update(|cx| {
        doc.update(cx, |doc, cx| {
            doc.request_slot_preview(
                base.clone(),
                SlotCommand::SetWindow {
                    slot: SLOT,
                    value: "400".into(),
                },
                cx,
            )
        })
    });
    cx.run_until_parked();
    let mut latest = first.clone();
    for value in ["500", "600"] {
        latest = cx.update(|cx| {
            doc.update(cx, |doc, cx| {
                doc.request_slot_preview(
                    base.clone(),
                    SlotCommand::SetWindow {
                        slot: SLOT,
                        value: value.into(),
                    },
                    cx,
                )
            })
        });
    }
    cx.run_until_parked();
    cx.read(|cx| {
        assert!(matches!(
            doc.read(cx).slot_preview().unwrap().status,
            SlotPreviewStatus::Calculating
        ))
    });
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&latest, cx)))
            .err(),
        Some(SlotError::NotReady)
    );
    // T075 decision 3 / acceptance 7: inspect the interval after the replaced
    // calculation completes, while the latest request is still calculating.
    // Both requests use the same stamp and catalog, so freshness cannot mask
    // an older result incorrectly published under the latest request's ID.
    let (release_latest, pause_latest) = oneshot::channel();
    cx.update(|cx| doc.update(cx, |doc, _| doc.slots.pause_next = Some(pause_latest)));
    release.send(()).unwrap();
    cx.run_until_parked();
    cx.read(|cx| {
        let doc = doc.read(cx);
        assert!(
            doc.slots.pause_next.is_none(),
            "the replaced calculation must finish and start the latest calculation"
        );
        let state = doc.slot_preview().unwrap();
        assert_eq!(state.id, latest);
        assert_eq!(state.stamp, base);
        assert_eq!(doc.slot_preview_freshness(cx), Some(Freshness::Current));
        assert!(
            matches!(state.status, SlotPreviewStatus::Calculating),
            "the replaced result must not become the latest preview"
        );
    });
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&latest, cx)))
            .err(),
        Some(SlotError::NotReady)
    );
    cx.run_until_parked();
    let unchanged = snapshot(&cx, &doc);
    assert_eq!(unchanged.stamp, base);
    assert_eq!(unchanged.document.source(), WINDOWS);
    assert!(!unchanged.can_undo);
    assert!(!unchanged.can_redo);

    release_latest.send(()).unwrap();
    cx.run_until_parked();
    cx.read(|cx| {
        let state = doc.read(cx).slot_preview().unwrap();
        assert_eq!(state.id, latest);
        let SlotPreviewStatus::Ready(preview) = &state.status else {
            panic!("latest must complete");
        };
        assert!(preview.cells().iter().all(|cell| cell.after == "600"));
        assert_eq!(
            doc.read(cx).slot_preview_freshness(cx),
            Some(Freshness::Current)
        );
    });
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&first, cx)))
            .err(),
        Some(SlotError::Superseded)
    );
    cx.update(|cx| project.update(cx, |p, cx| p.set_catalog(Some(catalog), cx)));
    cx.read(|cx| {
        assert_eq!(
            doc.read(cx).slot_preview_freshness(cx),
            Some(Freshness::Current)
        )
    });
    // Same catalog contents in a new Arc is a new generation (interface 2 §10.4).
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    cx.read(|cx| {
        assert_eq!(
            doc.read(cx).slot_preview_freshness(cx),
            Some(Freshness::Stale)
        )
    });
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&latest, cx)))
            .err(),
        Some(SlotError::Stale)
    );
    assert_eq!(snapshot(&cx, &doc).stamp, base);
    assert!(!snapshot(&cx, &doc).can_undo);
}

#[test]
fn changing_document_and_catalog_during_calculation_keeps_result_stale() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let base = snapshot(&cx, &doc).stamp;
    let (release, pause) = oneshot::channel();
    cx.update(|cx| doc.update(cx, |doc, _| doc.slots.pause_next = Some(pause)));
    let id = cx.update(|cx| {
        doc.update(cx, |doc, cx| {
            doc.request_slot_preview(
                base.clone(),
                SlotCommand::SetWindow {
                    slot: SLOT,
                    value: "400".into(),
                },
                cx,
            )
        })
    });
    cx.run_until_parked();
    apply(&cx, &doc, prepend("# newer\n"));
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    release.send(()).unwrap();
    cx.run_until_parked();
    cx.read(|cx| {
        assert_eq!(doc.read(cx).slot_preview().unwrap().stamp, base);
        assert_eq!(
            doc.read(cx).slot_preview_freshness(cx),
            Some(Freshness::Stale)
        );
    });
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
            .err(),
        Some(SlotError::Stale)
    );
    let stale_id = cx.update(|cx| {
        doc.update(cx, |doc, cx| {
            doc.request_slot_preview(base, SlotCommand::DeleteTestCase { tc: 1 }, cx)
        })
    });
    cx.run_until_parked();
    cx.read(|cx| {
        assert_eq!(doc.read(cx).slot_preview().unwrap().id, stale_id);
        assert!(matches!(
            doc.read(cx).slot_preview().unwrap().status,
            SlotPreviewStatus::Failed(SlotError::Stale)
        ));
    });
}

#[test]
fn inserted_preview_ids_are_not_used_as_live_edit_coordinates_and_accept_is_once() {
    let tree = Tree::new(WINDOWS.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let first = snapshot(&cx, &doc).document.rows()[0].id;
    let (id, _) = preview(
        &cx,
        &doc,
        SlotCommand::DuplicateRow {
            row: first,
            newline: None,
        },
    );
    accept(&cx, &doc, &id);
    apply(&cx, &doc, DocumentCommand::Undo); // live ID allocator advances; preview allocator will restart.
    let (id, p) = preview(
        &cx,
        &doc,
        SlotCommand::DuplicateSlot {
            slot: SLOT,
            numbers: numbers("2", "3"),
            newline: None,
        },
    );
    let preview_ids = p.inserted().iter().map(|row| row.id).collect::<Vec<_>>();
    let op = cx
        .update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
        .unwrap();
    assert_eq!(
        cx.update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
            .err(),
        Some(SlotError::AlreadySubmitted)
    );
    ready(&cx, op).unwrap();
    let live = snapshot(&cx, &doc);
    let live_ids = live.document.rows()[3..]
        .iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    assert_ne!(preview_ids, live_ids);
    assert_eq!(
        live.document.source(),
        format!(
            "{WINDOWS}2,3,FakeAction,key=FAKE-A,100,first\n2,3,FakeAction,key=FAKE-B,300,winner\n2,3,FakeExpect,key=FAKE-B,1000,expect\n"
        )
    );
    apply(&cx, &doc, DocumentCommand::Undo);
    assert_eq!(snapshot(&cx, &doc).document.source(), WINDOWS);
    assert!(!snapshot(&cx, &doc).can_undo);
}

#[test]
fn ten_thousand_row_preview_measurement_without_timing_assertion() {
    use std::fmt::Write;
    let mut source = String::from(knowledge::HEADER);
    for index in 1..=10_000 {
        writeln!(source, "{index},1,FakeAction,key=FAKE,100,fake").unwrap();
    }
    let tree = Tree::new(source.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    cx.update(|cx| {
        project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new(knowledge::snapshot())), cx)
        })
    });
    let doc = open(&cx, &project, tree.path());
    let start = std::time::Instant::now();
    let (_, p) = preview(
        &cx,
        &doc,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "400".into(),
        },
    );
    let elapsed = start.elapsed();
    assert_eq!(p.cells().len(), 1);
    assert_eq!(p.impacts().before.plan.rows.len(), 10_000);
    assert_eq!(snapshot(&cx, &doc).document.source(), source);
    println!(
        "T075 preview rows=10000 changed_rows=1 profile=debug elapsed_us={}",
        elapsed.as_micros()
    );
}

#[test]
fn boundary_errors_and_invalid_targets_leave_source_and_history_untouched() {
    let source =
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,ok\n1,1,\"open\ncontinued";
    let tree = Tree::new(source.as_bytes());
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let before = snapshot(&cx, &doc);
    let broken = before.document.rows()[1].id;
    let first = before.document.rows()[0].id;
    let commands = [
        (
            SlotCommand::DeleteRow { row: broken },
            SlotError::Edit(EditError::UnresolvedRowBoundary {
                row: broken,
                reason: hbs_doc::Uncertainty::QuotedLineBreak,
            }),
        ),
        (
            SlotCommand::DeleteSlot {
                slot: SlotKey {
                    tc: 99,
                    sequence: 1,
                },
            },
            SlotError::MissingSlot(SlotKey {
                tc: 99,
                sequence: 1,
            }),
        ),
        (
            SlotCommand::DeleteTestCase { tc: 99 },
            SlotError::MissingTestCase(99),
        ),
        (
            SlotCommand::MoveRow {
                slot: SLOT,
                row: broken,
                at: SlotPosition::Before(first),
                newline: None,
            },
            SlotError::RowOutsideSlot {
                row: broken,
                slot: SLOT,
            },
        ),
    ];
    for (command, expected) in commands {
        let id = cx.update(|cx| {
            doc.update(cx, |doc, cx| {
                doc.request_slot_preview(before.stamp.clone(), command, cx)
            })
        });
        cx.run_until_parked();
        cx.read(|cx| match &doc.read(cx).slot_preview().unwrap().status {
            SlotPreviewStatus::Failed(error) => assert_eq!(error, &expected),
            other => panic!("expected visible refusal, got {other:?}"),
        });
        let error = cx
            .update(|cx| doc.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)))
            .err()
            .unwrap();
        assert_eq!(error, expected);
        assert_eq!(snapshot(&cx, &doc).stamp, before.stamp);
        assert_eq!(snapshot(&cx, &doc).document.source(), source);
        assert!(!snapshot(&cx, &doc).can_undo);
    }
}
