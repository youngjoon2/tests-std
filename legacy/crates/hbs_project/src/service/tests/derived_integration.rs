// Full service wiring: real document publications feed derived and shared-selection entities.
use super::*;
use crate::selection::{Presence, SelectionTarget};
use hbs_catalog::{Command, CommandKind, Evidence, Knowledge, Versions};
use hbs_plan::calculate_analysis;

#[test]
fn published_edits_and_catalog_updates_recalculate_the_unmodified_public_analysis() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let derived = cx.read(|cx| doc.read(cx).derived().clone());
    let initial = snapshot(&cx, &doc);
    // Decisions 6 and 7: an absent catalog remains the public calculator's None input.
    cx.read(|cx| {
        let model = derived.read(cx);
        assert_eq!(model.last_freshness(), Some(Freshness::Current));
        assert_eq!(model.last_applied().unwrap().stamp, initial.stamp);
        assert_eq!(
            *model.last_applied().unwrap().analysis,
            calculate_analysis(&initial.document, None)
        );
    });

    let row = initial.document.rows()[0].id;
    let receipt = apply(
        &cx,
        &doc,
        DocumentCommand::Edit {
            base: Some(initial.stamp.clone()),
            edits: vec![Edit::SetCell {
                row,
                column: Column::WindowTime,
                value: "25".into(),
            }],
        },
    );
    assert!(matches!(receipt.result, OperationResult::Edited(Ok(_))));
    let edited = snapshot(&cx, &doc);
    assert_ne!(initial.stamp, edited.stamp);
    cx.read(|cx| {
        let model = derived.read(cx);
        assert!(!model.is_updating());
        assert_eq!(model.last_applied().unwrap().stamp, edited.stamp);
        assert_eq!(
            *model.last_applied().unwrap().analysis,
            calculate_analysis(&edited.document, None)
        );
    });

    let old_generation = cx.read(|cx| derived.read(cx).catalog_generation().clone());
    let mut command = Command::new("Fake", Evidence::Confirmed);
    command.kind = Knowledge::known(CommandKind::Action);
    let catalog = Arc::new(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    ));
    cx.update(|cx| {
        project.update(cx, |project, cx| {
            project.set_catalog(Some(catalog.clone()), cx)
        });
    });
    cx.run_until_parked();
    // The catalog changes independently of the document revision (decision 7).
    assert_eq!(snapshot(&cx, &doc).stamp, edited.stamp);
    cx.read(|cx| {
        let model = derived.read(cx);
        assert_ne!(*model.catalog_generation(), old_generation);
        assert_eq!(model.last_freshness(), Some(Freshness::Current));
        assert_eq!(model.last_applied().unwrap().stamp, edited.stamp);
        assert_eq!(
            *model.last_applied().unwrap().analysis,
            calculate_analysis(&edited.document, Some(&catalog))
        );
    });
}

#[test]
fn document_publication_refreshes_selected_row_after_edit_delete_undo_and_reload() {
    let tree = Tree::new(crate::fixtures::PLAIN_TC);
    let cx = TestAppContext::single();
    let project = project(&cx, &tree);
    let doc = open(&cx, &project, tree.path());
    let initial = snapshot(&cx, &doc);
    let row = initial.document.rows()[0].id;
    let selection = cx.read(|cx| project.read(cx).selection().clone());
    cx.update(|cx| {
        selection.update(cx, |selection, cx| {
            selection.select(
                initial.stamp.clone(),
                initial.document.clone(),
                SelectionTarget::Row(row),
                cx,
            );
        });
    });
    apply(&cx, &doc, prepend("# inserted before selected row\n"));
    let moved = snapshot(&cx, &doc);
    cx.read(|cx| {
        let selected = selection.read(cx).selection().unwrap();
        // Decision 9: the document publication updates shared selection without view wiring.
        assert_eq!(selected.stamp, moved.stamp);
        assert_eq!(selected.target, SelectionTarget::Row(row));
        assert_eq!(selected.presence, Presence::Present);
        assert_eq!(selected.origin, initial.stamp);
    });
    apply(
        &cx,
        &doc,
        DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::DeleteRow { row }],
        },
    );
    let deleted = snapshot(&cx, &doc);
    cx.read(|cx| {
        let selected = selection.read(cx).selection().unwrap();
        assert_eq!(selected.stamp, deleted.stamp);
        assert_eq!(selected.target, SelectionTarget::Row(row));
        assert_eq!(selected.presence, Presence::Missing);
    });
    apply(&cx, &doc, DocumentCommand::Undo);
    cx.read(|cx| {
        assert_eq!(
            selection.read(cx).selection().unwrap().presence,
            Presence::Present
        );
    });
    apply(&cx, &doc, DocumentCommand::Reload);
    let reloaded = snapshot(&cx, &doc);
    assert!(reloaded.document.row(row).is_some());
    assert_ne!(reloaded.stamp.editor_id(), initial.stamp.editor_id());
    cx.read(|cx| {
        let selected = selection.read(cx).selection().unwrap();
        // Decisions 5,8,9: an identical numeric RowId in a new Editor is not the old row.
        assert_eq!(selected.stamp, reloaded.stamp);
        assert_eq!(selected.target, SelectionTarget::Row(row));
        assert_eq!(selected.presence, Presence::Missing);
        assert_eq!(selected.origin, initial.stamp);
    });
}
