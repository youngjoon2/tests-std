// These tests use only headless GPUI entities and its deterministic executor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::revision::{DocumentId, EditorId};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_doc::{Column, Edit, Editor, LineEnding, RowPosition};
use std::{cell::RefCell, rc::Rc};

const SOURCE: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n\
1,1,FakeEcho,,0,first\n\
2,1,FakeOnly,,0,middle\n\
1,1,FakeEcho,,0,second\n\
1,1,FakeOther,,0,third\n";

struct Fixture {
    cx: TestAppContext,
    selection: Entity<SelectionModel>,
    document_id: DocumentId,
    editor_id: EditorId,
    editor: Editor,
}

impl Fixture {
    fn new() -> Self {
        let cx = TestAppContext::single();
        let selection = cx.update(|cx| cx.new(|_| SelectionModel::new()));
        Self {
            cx,
            selection,
            document_id: DocumentId::new(),
            editor_id: EditorId::new(),
            editor: Editor::new(Document::from_text(SOURCE)),
        }
    }

    fn stamp(&self) -> RevisionStamp {
        RevisionStamp::new(
            self.document_id.clone(),
            self.editor_id.clone(),
            self.editor.revision(),
        )
    }

    fn select(&self, target: SelectionTarget) {
        self.cx.update(|cx| {
            self.selection.update(cx, |selection, cx| {
                selection.select(self.stamp(), self.editor.snapshot(), target, cx)
            });
        });
    }

    fn refresh(&self) {
        self.cx.update(|cx| {
            self.selection.update(cx, |selection, cx| {
                selection.refresh(self.stamp(), self.editor.snapshot(), cx)
            });
        });
    }

    fn selected(&self) -> SelectionSnapshot {
        self.cx.read(|cx| {
            self.selection
                .read(cx)
                .selection()
                .expect("selection")
                .clone()
        })
    }

    fn navigate(&self, tc: &str, sequence: &str, command: Option<&str>) {
        self.cx.update(|cx| {
            self.selection.update(cx, |selection, cx| {
                selection.navigate(
                    self.stamp(),
                    self.editor.snapshot(),
                    OwnedReference {
                        tc: tc.into(),
                        sequence: sequence.into(),
                        command: command.map(str::to_owned),
                    },
                    cx,
                )
            });
        });
    }

    fn navigation(&self) -> NavigationSnapshot {
        self.cx.read(|cx| {
            self.selection
                .read(cx)
                .navigation()
                .expect("navigation")
                .clone()
        })
    }
}

#[test]
fn selected_row_follows_insert_move_delete_and_cannot_rebind_after_reload() {
    let mut fixture = Fixture::new();
    let selected = fixture.editor.document().rows()[1].id;
    fixture.select(SelectionTarget::Row(selected));
    let origin = fixture.stamp();
    // T061 decision 9 / acceptance 13: insertion and moving preserve this RowId.
    fixture
        .editor
        .apply(&[Edit::InsertRow {
            at: RowPosition::Before(selected),
            values: ["3", "1", "FakeInserted", "", "0", "new"].map(str::to_owned),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    fixture.refresh();
    assert_eq!(fixture.selected().target, SelectionTarget::Row(selected));
    assert_eq!(fixture.selected().presence, Presence::Present);
    assert_eq!(fixture.selected().stamp, fixture.stamp());
    fixture
        .editor
        .apply(&[Edit::MoveRow {
            row: selected,
            at: RowPosition::End,
            separator: LineEnding::Lf,
        }])
        .unwrap();
    fixture.refresh();
    assert_eq!(fixture.selected().presence, Presence::Present);
    assert_eq!(fixture.selected().origin, origin);
    assert_eq!(
        fixture.editor.document().rows().last().unwrap().id,
        selected
    );
    fixture
        .editor
        .apply(&[Edit::DeleteRow { row: selected }])
        .unwrap();
    fixture.refresh();
    assert_eq!(fixture.selected().target, SelectionTarget::Row(selected));
    assert_eq!(fixture.selected().presence, Presence::Missing);

    // Decision 8: a fresh Editor must not reuse a previous editor's row selection.
    fixture.editor = Editor::new(Document::from_text(SOURCE));
    fixture.editor_id = EditorId::new();
    assert!(fixture.editor.document().row(selected).is_some());
    fixture.refresh();
    assert_eq!(fixture.selected().presence, Presence::Missing);
    assert_eq!(fixture.selected().origin, origin);
    assert_eq!(fixture.selected().stamp, fixture.stamp());
}

#[test]
fn notifications_expose_the_document_and_revision_already_selected() {
    let mut fixture = Fixture::new();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let sink = changes.clone();
    let _subscription = fixture.cx.update(|cx| {
        cx.observe(&fixture.selection, move |selection, cx| {
            sink.borrow_mut()
                .push(selection.read(cx).selection().cloned());
        })
    });
    let row = fixture.editor.document().rows()[0].id;
    fixture.select(SelectionTarget::Row(row));
    fixture.cx.run_until_parked();
    fixture
        .editor
        .apply(&[Edit::SetCell {
            row,
            column: Column::Description,
            value: "changed".into(),
        }])
        .unwrap();
    fixture.refresh();
    fixture.cx.run_until_parked();
    // Decision 10 / acceptance 15: data is ready before observe is delivered.
    let changes = changes.borrow();
    assert!(changes.len() >= 2);
    let last = changes.last().unwrap().as_ref().unwrap();
    assert_eq!(last.stamp, fixture.stamp());
    assert_eq!(last.target, SelectionTarget::Row(row));
    assert_eq!(last.presence, Presence::Present);
}

#[test]
fn lookup_preserves_four_outcomes_and_never_selects_ambiguous_candidates() {
    let fixture = Fixture::new();
    let rows = fixture.editor.document().rows();
    fixture.navigate("2", "1", Some("FakeOnly"));
    assert!(fixture.navigation().pending);
    fixture.cx.run_until_parked();
    let exact = fixture.navigation();
    // Decision 9 / hbs_doc interface 9.1: only one matching command is exact.
    assert_eq!(
        exact.result.as_deref(),
        Some(&Ok(RowLookup::Exact {
            slot: SlotKey { tc: 2, sequence: 1 },
            row: rows[1].id,
        }))
    );
    assert_eq!(fixture.selected().target, SelectionTarget::Row(rows[1].id));
    let before_ambiguous = fixture.selected();
    fixture.navigate("1", "1", Some("FakeEcho"));
    fixture.cx.run_until_parked();
    assert_eq!(
        fixture.navigation().result.as_deref(),
        Some(&Ok(RowLookup::Ambiguous {
            slot: SlotKey { tc: 1, sequence: 1 },
            candidates: vec![rows[0].id, rows[2].id],
        }))
    );
    assert_eq!(fixture.selected(), before_ambiguous);
    fixture.navigate("1", "1", None);
    fixture.cx.run_until_parked();
    assert_eq!(
        fixture.navigation().result.as_deref(),
        Some(&Ok(RowLookup::SlotOnly {
            slot: SlotKey { tc: 1, sequence: 1 },
            rows: vec![rows[0].id, rows[2].id, rows[3].id],
        }))
    );
    assert_eq!(
        fixture.selected().target,
        SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 })
    );
    let before_absent = fixture.selected();
    fixture.navigate("9", "1", Some("FakeOnly"));
    fixture.cx.run_until_parked();
    assert_eq!(
        fixture.navigation().result.as_deref(),
        Some(&Ok(RowLookup::NotFound))
    );
    assert_eq!(fixture.selected(), before_absent);
}

#[test]
fn lookup_uncertainty_is_retained_and_does_not_move_selection() {
    let fixture = Fixture::new();
    fixture.select(SelectionTarget::Row(fixture.editor.document().rows()[0].id));
    let before = fixture.selected();
    fixture.navigate("01", "1", Some("FakeEcho"));
    fixture.cx.run_until_parked();
    // hbs_doc interface 9.3 / FB-1: an invalid reference is not NotFound.
    assert!(matches!(
        fixture.navigation().result.as_deref(),
        Some(Err(LookupError::UnresolvedReference { problems })) if !problems.is_empty()
    ));
    assert_eq!(fixture.selected(), before);
    let broken = Arc::new(Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n\
1,1,FakeEcho,,0,ok\n\
1,1, FakeEcho,,0,uncertain\n",
    ));
    fixture.cx.update(|cx| {
        fixture.selection.update(cx, |selection, cx| {
            selection.navigate(
                fixture.stamp(),
                broken,
                OwnedReference {
                    tc: "1".into(),
                    sequence: "1".into(),
                    command: Some("FakeEcho".into()),
                },
                cx,
            );
        });
    });
    fixture.cx.run_until_parked();
    assert!(matches!(
        fixture.navigation().result.as_deref(),
        Some(Err(LookupError::Incomplete { unresolved, .. })) if unresolved.len() == 1
    ));
    assert_eq!(fixture.selected(), before);
}

#[test]
fn stale_lookup_result_is_kept_without_replacing_selection() {
    let mut fixture = Fixture::new();
    let selected = fixture.editor.document().rows()[0].id;
    fixture.select(SelectionTarget::Row(selected));
    fixture.navigate("2", "1", Some("FakeOnly"));
    let requested = fixture.stamp();
    // No executor progress yet: the edit is published before lookup completion.
    fixture
        .editor
        .apply(&[Edit::SetCell {
            row: selected,
            column: Column::Description,
            value: "new revision".into(),
        }])
        .unwrap();
    fixture.refresh();
    fixture.cx.run_until_parked();
    let navigation = fixture.navigation();
    // Decision 8 / acceptance 11: old results remain available with their stamp.
    assert_eq!(navigation.stamp, requested);
    assert_eq!(navigation.current_stamp, fixture.stamp());
    assert_eq!(navigation.freshness(), Freshness::Stale);
    assert!(!navigation.pending);
    assert!(matches!(
        navigation.result.as_deref(),
        Some(Ok(RowLookup::Exact { .. }))
    ));
    assert_eq!(fixture.selected().target, SelectionTarget::Row(selected));
}

#[test]
fn newer_selection_and_newer_lookup_win_over_pending_navigation() {
    let fixture = Fixture::new();
    let row = fixture.editor.document().rows()[3].id;
    fixture.navigate("2", "1", Some("FakeOnly"));
    fixture.select(SelectionTarget::Row(row));
    fixture.cx.run_until_parked();
    assert_eq!(fixture.selected().target, SelectionTarget::Row(row));
    assert!(!fixture.navigation().pending);

    fixture.navigate("2", "1", Some("FakeOnly"));
    fixture.navigate("9", "1", None);
    fixture.cx.run_until_parked();
    assert_eq!(fixture.navigation().reference.tc, "9");
    assert_eq!(
        fixture.navigation().result.as_deref(),
        Some(&Ok(RowLookup::NotFound))
    );
    assert_eq!(fixture.selected().target, SelectionTarget::Row(row));

    fixture.navigate("2", "1", Some("FakeOnly"));
    fixture.cx.update(|cx| {
        fixture
            .selection
            .update(cx, |selection, cx| selection.clear(cx));
    });
    fixture.cx.run_until_parked();
    assert!(
        fixture
            .cx
            .read(|cx| fixture.selection.read(cx).selection().is_none())
    );
}

#[test]
fn structural_selection_checks_run_in_background_and_ignore_other_documents() {
    let fixture = Fixture::new();
    fixture.select(SelectionTarget::TestCase(2));
    assert_eq!(fixture.selected().presence, Presence::Checking);
    fixture.cx.run_until_parked();
    assert_eq!(fixture.selected().presence, Presence::Present);
    let before = fixture.selected();
    fixture.cx.update(|cx| {
        fixture.selection.update(cx, |selection, cx| {
            selection.refresh(
                RevisionStamp::new(
                    DocumentId::new(),
                    EditorId::new(),
                    fixture.editor.revision(),
                ),
                Arc::new(Document::from_text("")),
                cx,
            );
        });
    });
    fixture.cx.run_until_parked();
    assert_eq!(fixture.selected(), before);
    fixture.select(SelectionTarget::Slot(SlotKey { tc: 9, sequence: 1 }));
    fixture.cx.run_until_parked();
    assert_eq!(fixture.selected().presence, Presence::Missing);
    fixture.select(SelectionTarget::TestCase(9));
    fixture.select(SelectionTarget::Row(fixture.editor.document().rows()[0].id));
    fixture.cx.run_until_parked();
    assert_eq!(fixture.selected().presence, Presence::Present);
    assert!(matches!(fixture.selected().target, SelectionTarget::Row(_)));
}
