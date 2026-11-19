#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../fixtures/relations.rs"]
mod fixture;

use hbs_doc::{Column, Document, Edit, Editor, LineEnding, RowId, RowPosition};
use hbs_plan::{EditImpacts, EditSession, ImpactChange, ImpactKind, PlannedMillis, compare_edits};

enum EditPath {
    Raw,
    Form,
    Diff,
}

fn set_window(row: RowId, value: &str) -> Edit {
    Edit::SetCell {
        row,
        column: Column::WindowTime,
        value: value.into(),
    }
}

fn assert_action_change(impacts: &EditImpacts, row: RowId) {
    // 문서 03 §1 L14, L19: with an Action, only its WindowTime sets this window.
    assert_eq!(
        impacts.before.plan.slots[0]
            .observation
            .value()
            .unwrap()
            .duration,
        PlannedMillis(300)
    );
    let after = impacts.after.plan.slots[0].observation.value().unwrap();
    assert_eq!(after.duration, PlannedMillis(500));
    assert_eq!(after.determined_by, vec![row]);
    let action = impacts
        .impacts
        .iter()
        .find(|impact| impact.kind == ImpactKind::ActionOrderOrTime)
        .unwrap();
    assert_eq!(action.change.value(), Some(&ImpactChange::Changed));
    assert!(action.rows.contains(&row));
    assert!(impacts.correspondence.value().is_some());
}

fn preview_preserves_user_history(path: EditPath) {
    // hbs_doc interface §6.1/§6.4: cloning the current Document retains its IDs;
    // reparsing and temporarily applying/undoing in the live Editor do not satisfy F2.
    let mut editor = Editor::new(Document::from_text(fixture::CONTEXT));
    let original = editor.snapshot();
    let action = editor.document().rows()[0].id;
    editor.apply(&[set_window(action, "300")]).unwrap();
    let earlier_user_edit = editor.snapshot();
    editor.apply(&[set_window(action, "400")]).unwrap();
    let later_user_edit = editor.snapshot();
    editor.undo().unwrap();
    assert!(editor.can_undo());
    assert!(editor.can_redo());
    let revision = editor.revision();
    let ids: Vec<_> = editor.document().rows().iter().map(|row| row.id).collect();

    let catalog = fixture::snapshot();
    let mut preview = EditSession::new(editor.document().clone());
    let before = preview.snapshot(Some(&catalog));
    assert_eq!(
        before
            .facts()
            .plan
            .rows
            .iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        ids
    );
    match path {
        EditPath::Raw => {
            let span = preview.editor().document().rows()[0]
                .cell(Column::WindowTime)
                .unwrap()
                .span();
            preview
                .apply(&[Edit::Replace {
                    span,
                    text: "500".into(),
                }])
                .unwrap();
        }
        EditPath::Form => {
            preview.apply(&[set_window(action, "500")]).unwrap();
        }
        EditPath::Diff => {
            // A diff target is independent, but applying it in the preview editor
            // follows hbs_doc's ID-preserving raw-edit policy (§8).
            let target = Document::from_text(&editor.document().source().replacen(
                ";value=3,300,",
                ";value=3,500,",
                1,
            ));
            let diff = editor.document().diff(&target);
            let selected: Vec<_> = (0..diff.changes().len()).collect();
            assert_eq!(selected.len(), 1);
            preview.apply_diff(&diff, &selected).unwrap();
        }
    }
    let after = preview.snapshot(Some(&catalog));
    assert_action_change(&compare_edits(&before, &after), action);

    // Session-owned apply_diff has the same one-step undo/redo contract as apply.
    preview.undo().unwrap();
    assert!(preview.editor().document().same_content(&earlier_user_edit));
    preview.redo().unwrap();
    assert_action_change(
        &compare_edits(&before, &preview.snapshot(Some(&catalog))),
        action,
    );

    assert!(editor.document().same_content(&earlier_user_edit));
    assert_eq!(editor.revision(), revision);
    assert!(editor.can_undo());
    assert!(editor.can_redo());
    assert_eq!(
        editor
            .document()
            .rows()
            .iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        ids
    );
    editor.redo().unwrap();
    assert!(editor.document().same_content(&later_user_edit));
    editor.undo().unwrap();
    assert!(editor.document().same_content(&earlier_user_edit));
    editor.undo().unwrap();
    assert!(editor.document().same_content(&original));
    assert!(!editor.can_undo());
}

#[test]
fn raw_replacement_preview_preserves_live_document_ids_and_undo_redo() {
    preview_preserves_user_history(EditPath::Raw);
}

#[test]
fn form_edit_preview_preserves_live_document_ids_and_undo_redo() {
    preview_preserves_user_history(EditPath::Form);
}

#[test]
fn selected_diff_preview_preserves_live_document_ids_and_undo_redo() {
    preview_preserves_user_history(EditPath::Diff);
}

#[test]
fn inserted_preview_ids_are_local_to_the_preview_not_future_live_edits() {
    // hbs_doc §6.4: deleted IDs are never reused by the live Editor. A cloned
    // Document carries current rows, not that Editor's historical ID allocator.
    let insert = Edit::InsertRow {
        at: RowPosition::End,
        values: ["1", "1", "FakeAction", "key=FAKE-X", "100", "fake"].map(str::to_owned),
        separator: LineEnding::Lf,
    };
    let mut editor = Editor::new(Document::from_text(fixture::HEADER));
    editor.apply(std::slice::from_ref(&insert)).unwrap();
    let deleted = editor.document().rows()[0].id;
    editor.apply(&[Edit::DeleteRow { row: deleted }]).unwrap();

    let catalog = fixture::snapshot();
    let mut preview = EditSession::new(editor.document().clone());
    let before = preview.snapshot(Some(&catalog));
    preview.apply(std::slice::from_ref(&insert)).unwrap();
    let proposed = preview.editor().document().rows()[0].id;
    let result = compare_edits(&before, &preview.snapshot(Some(&catalog)));
    assert!(result.correspondence.value().is_some());
    assert!(result.before.plan.rows.is_empty());
    assert_eq!(result.after.plan.rows[0].id, proposed);
    assert!(editor.document().rows().is_empty());

    editor.apply(&[insert]).unwrap();
    let applied = editor.document().rows()[0].id;
    assert_ne!(applied, deleted);
    assert_ne!(applied, proposed);
}
