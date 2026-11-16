// Contract assertions require successful operations on fixed inputs.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
use hbs_doc::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn all(diff: &DocumentDiff) -> Vec<usize> {
    (0..diff.changes().len()).collect()
}

#[test]
fn separate_insert_delete_modify_and_keep_equal_lines_out() {
    // interfaces.md 4.1 diff guarantee; DOC-7 / document 02 §5 L82.
    let base = Document::from_text("# keep\n# old\n# middle\n# remove\n# tail\n");
    let target = Document::from_text("# added\n# keep\n# new\n# middle\n# tail\n");
    let diff = base.diff(&target);
    assert_eq!(
        diff.changes().iter().map(|c| c.kind).collect::<Vec<_>>(),
        [ChangeKind::Insert, ChangeKind::Modify, ChangeKind::Delete]
    );
    assert_eq!(diff.changes()[0].base.physical_lines, 1..1);
    assert_eq!(diff.changes()[0].target.physical_lines, 1..2);
    assert_eq!(diff.changes()[1].base.physical_lines, 2..3);
    assert_eq!(diff.changes()[1].target.physical_lines, 3..4);
    assert_eq!(diff.base_text(1), Some("# old\n"));
    assert_eq!(diff.target_text(1), Some("# new\n"));
    assert_eq!(diff.base_text(3), None);
    let mut editor = Editor::new(base);
    assert!(!editor.apply_diff(&diff, &[]).unwrap().changed);
    assert!(!editor.can_undo());
    editor.apply_diff(&diff, &[2, 0]).unwrap();
    assert_eq!(
        editor.document().source(),
        "# added\n# keep\n# old\n# middle\n# tail\n"
    );
    editor.undo().unwrap();
    editor.apply_diff(&diff, &all(&diff)).unwrap();
    assert!(editor.document().same_content(&target));
}

#[test]
fn byte_only_differences_bom_and_eof_are_visible_and_independent() {
    // I1; document 02 §5 L82: no line-ending, whitespace, quoting or BOM normalization.
    for (a, b) in [
        ("x\n", "x\r\n"),
        ("x\n", "x \n"),
        ("x\n", "\"x\"\n"),
        ("x", "x\n"),
        ("\r", "\n"),
        ("", "\u{feff}"),
        ("\u{feff}", ""),
    ] {
        let mut editor = Editor::new(Document::from_text(a));
        let diff = editor.document().diff(&Document::from_text(b));
        assert_eq!(diff.changes().len(), 1, "{a:?} -> {b:?}");
        editor.apply_diff(&diff, &[0]).unwrap();
        assert_eq!(editor.document().source(), b);
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), a);
    }
    let base = Document::from_text("# old\n");
    let diff = base.diff(&Document::from_text("\u{feff}# new\n"));
    assert_eq!(diff.changes().len(), 2);
    assert_eq!(diff.changes()[0].part, ChangePart::Bom);
    assert_eq!(diff.changes()[0].target.physical_lines, 1..1);
    assert!(diff.changes()[0].target.lines.is_empty());
    let mut editor = Editor::new(base);
    editor.apply_diff(&diff, &[1]).unwrap();
    assert_eq!(editor.document().source(), "# new\n");
    editor.undo().unwrap();
    editor.apply_diff(&diff, &[0]).unwrap();
    assert_eq!(editor.document().source(), "\u{feff}# old\n");
    editor.undo().unwrap();
    editor.apply_diff(&diff, &[1, 0]).unwrap();
    assert_eq!(editor.document().source(), "\u{feff}# new\n");
}

#[test]
fn duplicate_ties_and_moves_have_deterministic_raw_line_policy() {
    // Document 02 §5 L84 / HC-028: equal text does not establish a unique row identity.
    let diff = Document::from_text("A\nA\n").diff(&Document::from_text("A\n"));
    assert_eq!(diff.changes().len(), 1);
    assert_eq!(diff.changes()[0].base.physical_lines, 2..3); // greedy prefix wins
    let diff = Document::from_text("A\nB\n").diff(&Document::from_text("B\nA\n"));
    assert_eq!(diff.changes().len(), 2);
    assert_eq!(diff.changes()[0].kind, ChangeKind::Delete);
    assert_eq!(diff.changes()[0].base.physical_lines, 1..2); // smallest target split
    assert_eq!(diff.changes()[1].kind, ChangeKind::Insert); // no special move category
    assert_eq!(diff.changes()[1].target.physical_lines, 2..3);
    let diff = Document::from_text("A\nB\nB\nZ\n").diff(&Document::from_text("X\nB\nZ\n"));
    assert_eq!(diff.changes().len(), 1);
    assert_eq!(diff.changes()[0].base.physical_lines, 1..3); // greedy suffix preserves last B
}

#[test]
fn adjacent_changes_are_one_indivisible_hunk_with_both_slots() {
    // HC-149; interfaces.md 4.1: slot membership does not require physical adjacency.
    let base = Document::from_text(&format!(
        "{HEADER}1,1,A,,0,old\n2,3,B,,0,old\n# keep\n1,1,C,,0,old\n"
    ));
    let target = Document::from_text(&format!(
        "{HEADER}9,8,A,,0,new\n2,3,B,,0,new\n# keep\n1,1,C,,0,new\n"
    ));
    let diff = base.diff(&target);
    assert_eq!(diff.changes().len(), 2);
    assert_eq!(diff.changes()[0].base.physical_lines, 2..4);
    assert_eq!(
        diff.changes()[0].base.lines[0].slot,
        Some(SlotKey { tc: 1, sequence: 1 })
    );
    assert_eq!(
        diff.changes()[0].target.lines[0].slot,
        Some(SlotKey { tc: 9, sequence: 8 })
    );
    assert_eq!(
        diff.changes()[0].base.lines[1].slot,
        Some(SlotKey { tc: 2, sequence: 3 })
    );
    assert_eq!(
        diff.changes()[1].base.lines[0].slot,
        diff.changes()[0].base.lines[0].slot
    );
}

#[test]
fn non_slot_and_unresolved_lines_remain_diffable() {
    // I1, T006 raw Replace; HC-146/149: no invented slots for malformed/unresolved data.
    let base = Document::from_text(&format!(
        "{HEADER}# old\n\n,1,A,,0,old\n1,1,A,\"open\n1,1,B,,0,tail\n"
    ));
    let target = Document::from_text(
        "Unknown,header\n# new\n\r\n-,1,A,,0,new\n1,1,A,\"different\n1,1,B,,0,changed\n",
    );
    let diff = base.diff(&target);
    for change in diff.changes() {
        assert!(
            change
                .base
                .lines
                .iter()
                .chain(&change.target.lines)
                .all(|line| line.slot.is_none())
        );
    }
    let mut editor = Editor::new(base);
    editor.apply_diff(&diff, &all(&diff)).unwrap();
    assert!(editor.document().same_content(&target));
    support::assert_reparsed(editor.document());
}

#[test]
fn selected_changes_publish_once_preserve_ids_and_share_form_history() {
    // AI-4; overview §7.2; hbs_doc §6.4: first replaced row keeps ID; others get fresh IDs.
    let source =
        format!("{HEADER}1,1,A,,0,old\n1,1,B,,0,old\n1,2,C,,0,keep\n1,3,D,,0,old\n1,4,E,,0,keep\n");
    let target = source.replace("old", "new");
    let mut editor = Editor::new(Document::from_text(&source));
    let old = editor.snapshot();
    let ids: Vec<_> = old.rows().iter().map(|r| r.id).collect();
    let diff = old.diff(&Document::from_text(&target));
    editor.apply_diff(&diff, &[0]).unwrap();
    let after = editor.snapshot();
    assert_eq!(after.rows()[0].id, ids[0]);
    assert!(!ids.contains(&after.rows()[1].id));
    assert_eq!(after.rows()[2].id, ids[2]);
    assert_eq!(after.rows()[3].id, ids[3]); // unselected change
    assert_eq!(after.rows()[4].id, ids[4]);
    assert!(after.source().contains("1,3,D,,0,old\n"));
    support::assert_reparsed(&after);
    let revision = editor.revision();
    editor.undo().unwrap();
    assert!(editor.revision() > revision);
    assert_eq!(editor.document().source(), source);
    assert!(!editor.can_undo());
    assert_eq!(
        editor
            .document()
            .rows()
            .iter()
            .map(|r| r.id)
            .collect::<Vec<_>>(),
        ids
    );
    editor.redo().unwrap();
    assert_eq!(format!("{:?}", editor.document()), format!("{after:?}"));
    editor
        .apply(&[Edit::SetCell {
            row: ids[2],
            column: Column::Description,
            value: "form".into(),
        }])
        .unwrap();
    editor.undo().unwrap();
    assert!(editor.document().same_content(&after));
    editor.undo().unwrap();
    assert!(editor.document().same_content(&old));
}

#[test]
fn rejected_selection_or_changed_base_does_not_touch_history() {
    // T012 criterion 9; I3: no relocation/three-way merge, even for an empty selection.
    let mut editor = Editor::new(Document::from_text("# old\n"));
    let diff = editor.document().diff(&Document::from_text("# new\n"));
    editor.apply_diff(&diff, &[0]).unwrap();
    editor.undo().unwrap();
    for (selection, error) in [
        (vec![0, 0], DiffApplyError::DuplicateChange(0)),
        (vec![0, 99], DiffApplyError::UnknownChange(99)),
    ] {
        let snapshot = editor.snapshot();
        let revision = editor.revision();
        assert_eq!(editor.apply_diff(&diff, &selection), Err(error));
        assert!(std::sync::Arc::ptr_eq(&snapshot, &editor.snapshot()));
        assert_eq!(editor.revision(), revision);
        assert!(editor.can_redo());
        assert!(!editor.can_undo());
    }
    assert!(!editor.apply_diff(&diff, &[]).unwrap().changed);
    assert!(editor.can_redo());
    editor.redo().unwrap();
    let snapshot = editor.snapshot();
    let revision = editor.revision();
    for selected in [vec![], vec![0]] {
        assert_eq!(
            editor.apply_diff(&diff, &selected),
            Err(DiffApplyError::BaseMismatch)
        );
        assert!(std::sync::Arc::ptr_eq(&snapshot, &editor.snapshot()));
        assert_eq!(editor.revision(), revision);
        assert!(editor.can_undo());
        assert!(!editor.can_redo());
    }
    // Content guard intentionally permits independently read byte-identical base documents.
    let mut independent = Editor::new(Document::from_text(diff.base_source()));
    independent.apply_diff(&diff, &[0]).unwrap();
    assert_eq!(independent.document().source(), diff.target_source());
}

#[test]
fn shared_fixtures_roundtrip_diff_and_one_undo() {
    // interfaces.md 4.1, TS-3: all existing malformed/BOM/alias fixtures remain usable.
    for fixture in fixtures::ALL {
        let mut editor = Editor::new(Document::parse(fixture.bytes).unwrap());
        let before = editor.snapshot();
        let target = Document::from_text(&format!("# fake addition\n{}", before.source()));
        let diff = before.diff(&target);
        editor.apply_diff(&diff, &all(&diff)).unwrap();
        assert!(editor.document().same_content(&target));
        support::assert_reparsed(editor.document());
        editor.undo().unwrap();
        assert_eq!(format!("{:?}", editor.document()), format!("{before:?}"));
    }
}

#[test]
fn shared_proposal_fixture_has_two_independent_changes_and_ambiguous_lookup() {
    // T012 criteria 3/5/12; HC-028/149: a view can select a hunk and show both slot memberships.
    let base = Document::parse(fixtures::DIFF_BASE.bytes).unwrap();
    let target = Document::parse(fixtures::DIFF_TARGET.bytes).unwrap();
    assert!(!base.source().contains('\r'));
    assert!(!target.source().contains('\r'));
    assert!(base.source().ends_with('\n'));
    assert!(target.source().ends_with('\n'));
    let diff = base.diff(&target);
    assert_eq!(diff.changes().len(), 2);
    assert_eq!(
        diff.changes()[1].base.lines[0].slot,
        Some(SlotKey { tc: 1, sequence: 1 })
    );
    assert_eq!(
        diff.changes()[1].target.lines[0].slot,
        Some(SlotKey { tc: 3, sequence: 2 })
    );
    assert_eq!(
        base.lookup(ExternalReference {
            tc: "1",
            sequence: "1",
            command: Some("FakeEcho")
        }),
        Ok(RowLookup::Ambiguous {
            slot: SlotKey { tc: 1, sequence: 1 },
            candidates: vec![base.rows()[0].id, base.rows()[2].id]
        })
    );
    let mut editor = Editor::new(base);
    editor.apply_diff(&diff, &[1, 0]).unwrap();
    assert!(editor.document().same_content(&target));
}
