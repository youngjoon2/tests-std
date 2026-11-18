//! T112 UI commands use the real model; expected bytes are hand-derived from
//! hbs_project interface §14.1 and hbs_doc §6.2, never from preview output.
use super::editing::{
    apply_with_key, choose_item, ready, row_id, set_command, set_key, set_value, source,
    undo_with_key,
};
use super::*;
use crate::panel::editing::PreviewPhase;

const HEAD: &str = "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n";
const FIRST: &str = "1,1,A,k=one,100,\"first\"\r\n";
const GAP: &str = "# gap\n\r\n";
const OTHER: &str = "2,1,E,,20,other\n";
const SECOND: &str = "1,2,W,,0,second\r\n";
const LAST: &str = "1,1,A,,300,last\n";
const TAIL: &str = "# tail\n3,1,A,,0,eof";

fn original() -> String {
    [HEAD, FIRST, GAP, OTHER, SECOND, LAST, TAIL].concat()
}

fn select_row(
    view: &Entity<SlotPanel>,
    document: &Entity<OpenDocument>,
    index: usize,
    cx: &mut VisualTestContext,
) {
    choose_item(
        view,
        SelectionTarget::Row(row_id(document, index, cx)),
        SlotRowKind::Row,
        None,
        cx,
    );
}

fn confirm(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

fn set_description(view: &Entity<SlotPanel>, value: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |panel, window, cx| {
        panel
            .edit
            .structure_description
            .update(cx, |input, cx| input.set_value(value, window, cx).unwrap());
    });
    cx.run_until_parked();
}

fn assert_preview_text(view: &Entity<SlotPanel>, expected: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.read_with(cx, |panel, _| panel
            .editing_frame()
            .preview_rows
            .iter()
            .any(|(_, text)| text.contains(expected))),
        "missing preview text: {expected:?}"
    );
}

#[gpui::test]
fn row_structure_keys_preview_exact_bytes_and_one_undo(cx: &mut TestAppContext) {
    let original = original();
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    // BOM, both newline forms, comments, blank line and an unterminated EOF
    // are literal fixture properties, not the editor's normalization choices.
    assert!(original.starts_with('\u{feff}'));
    assert!(original.contains("\r\n") && original.contains("# gap\n\r\n"));
    assert!(!original.ends_with('\n'));
    for (key, expected, inserted, removed, moved) in [
        (
            "alt-i",
            [
                HEAD,
                "1,1,FakeNew,k=v,25,new\r\n",
                FIRST,
                GAP,
                OTHER,
                SECOND,
                LAST,
                TAIL,
            ]
            .concat(),
            1,
            0,
            0,
        ),
        (
            "alt-shift-i",
            [
                HEAD,
                FIRST,
                GAP,
                OTHER,
                SECOND,
                LAST,
                "1,1,FakeNew,k=v,25,new\n",
                TAIL,
            ]
            .concat(),
            1,
            0,
            0,
        ),
        (
            "alt-delete",
            [HEAD, GAP, OTHER, SECOND, LAST, TAIL].concat(),
            0,
            1,
            0,
        ),
        (
            "alt-d",
            [HEAD, FIRST, FIRST, GAP, OTHER, SECOND, LAST, TAIL].concat(),
            1,
            0,
            0,
        ),
        (
            "alt-m",
            [HEAD, GAP, OTHER, SECOND, LAST, FIRST, TAIL].concat(),
            0,
            0,
            1,
        ),
    ] {
        select_row(&view, &document, 0, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        if key == "alt-i" || key == "alt-shift-i" {
            set_command(&view, "FakeNew", cx);
            set_key(&view, "k=v", cx);
            set_value(&view, "25", cx);
            set_description(&view, "new", cx);
            confirm(cx);
        } else if key == "alt-m" {
            // Move's default destination is the same slot's End, not document End.
            cx.simulate_keystrokes("ctrl-shift-enter");
            cx.run_until_parked();
        }
        let preview = ready(&document, &view, cx);
        assert_eq!(
            (
                preview.inserted().len(),
                preview.removed().len(),
                preview.moved().len()
            ),
            (inserted, removed, moved),
            "{key}"
        );
        assert_eq!(source(&document, cx), original);
        if let Some(row) = preview.inserted().first().or(preview.removed().first()) {
            assert_preview_text(&view, &row.source, cx);
        }
        if let Some(movement) = preview.moved().first() {
            assert_eq!(movement.row, row_id(&document, 0, cx));
            assert_ne!(movement.before_line, movement.after_line);
            assert_preview_text(&view, "옮", cx);
        }
        apply_with_key(&view, cx);
        assert_eq!(source(&document, cx), expected, "{key}");
        assert_eq!(
            fs::read_to_string(tree.root.join("fake.csv")).unwrap(),
            original
        );
        undo_with_key(&document, &original, cx);
    }
    // Pick another row explicitly, without modifying the source row's numbers.
    select_row(&view, &document, 3, cx);
    cx.simulate_keystrokes("alt-m");
    cx.run_until_parked();
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("alt-b ctrl-shift-enter");
    cx.run_until_parked();
    assert_eq!(ready(&document, &view, cx).moved().len(), 1);
    apply_with_key(&view, cx);
    assert_eq!(
        source(&document, cx),
        [HEAD, LAST, FIRST, GAP, OTHER, SECOND, TAIL].concat()
    );
    undo_with_key(&document, &original, cx);
}

#[gpui::test]
fn group_structure_includes_separated_rows_and_preserves_comments(cx: &mut TestAppContext) {
    let original = original();
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let slot = SlotKey { tc: 1, sequence: 1 };
    for (target, kind, key, count, expected) in [
        (
            SelectionTarget::Slot(slot),
            SlotRowKind::Slot,
            "alt-d",
            2,
            [
                HEAD,
                FIRST,
                GAP,
                OTHER,
                SECOND,
                LAST,
                "9,7,A,k=one,100,first\n9,7,A,,300,last\n",
                TAIL,
            ]
            .concat(),
        ),
        (
            SelectionTarget::TestCase(1),
            SlotRowKind::TestCase,
            "alt-d",
            3,
            [
                HEAD,
                FIRST,
                GAP,
                OTHER,
                SECOND,
                LAST,
                "9,1,A,k=one,100,first\n9,2,W,,0,second\n9,1,A,,300,last\n",
                TAIL,
            ]
            .concat(),
        ),
        (
            SelectionTarget::Slot(slot),
            SlotRowKind::Slot,
            "alt-delete",
            2,
            [HEAD, GAP, OTHER, SECOND, TAIL].concat(),
        ),
        (
            SelectionTarget::TestCase(1),
            SlotRowKind::TestCase,
            "alt-delete",
            3,
            [HEAD, GAP, OTHER, TAIL].concat(),
        ),
    ] {
        choose_item(&view, target, kind, None, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        if key == "alt-d" {
            view.read_with(cx, |panel, cx| {
                assert_eq!(panel.edit.key.read(cx).value(), "");
                assert_eq!(panel.edit.value.read(cx).value(), "");
                assert_eq!(panel.uncommitted_documents(), vec![document.clone()]);
            });
            set_key(&view, "9", cx);
            if kind == SlotRowKind::Slot {
                set_value(&view, "7", cx);
            }
            confirm(cx);
        }
        let preview = ready(&document, &view, cx);
        let rows = if key == "alt-d" {
            preview.inserted()
        } else {
            preview.removed()
        };
        assert_eq!(rows.len(), count);
        for (index, row) in rows.iter().enumerate() {
            view.update(cx, |panel, cx| {
                panel
                    .edit
                    .list
                    .update(cx, |list, cx| list.select(index, cx).unwrap())
            });
            cx.run_until_parked();
            assert_preview_text(&view, &row.source, cx);
        }
        assert_eq!(source(&document, cx), original);
        apply_with_key(&view, cx);
        assert_eq!(source(&document, cx), expected);
        undo_with_key(&document, &original, cx);
    }
}

#[gpui::test]
fn new_slot_and_case_use_explicit_document_positions_and_blank_cells(cx: &mut TestAppContext) {
    let original = original();
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    // r2 decision: these commands accept only numbers and position. Their four
    // other cells stay empty; there is no hidden follow-up edit or fake command.
    for (key, position, expected) in [
        (
            "alt-n",
            "alt-b",
            [HEAD, "9,7,,,,\r\n", FIRST, GAP, OTHER, SECOND, LAST, TAIL].concat(),
        ),
        (
            "alt-shift-n",
            "alt-a",
            [HEAD, FIRST, "9,7,,,,\r\n", GAP, OTHER, SECOND, LAST, TAIL].concat(),
        ),
    ] {
        select_row(&view, &document, 0, cx);
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        view.read_with(cx, |panel, cx| {
            assert_eq!(panel.edit.key.read(cx).value(), "");
            assert_eq!(panel.edit.value.read(cx).value(), "");
        });
        set_key(&view, "9", cx);
        set_value(&view, "7", cx);
        // Position is the selected physical row, never a guessed group boundary.
        select_row(&view, &document, 0, cx);
        cx.simulate_keystrokes(position);
        cx.simulate_keystrokes("ctrl-shift-enter");
        cx.run_until_parked();
        let preview = ready(&document, &view, cx);
        assert_eq!(preview.inserted().len(), 1);
        assert_eq!(preview.inserted()[0].source, "9,7,,,,\r\n");
        apply_with_key(&view, cx);
        assert_eq!(source(&document, cx), expected);
        assert!(view.read_with(cx, |panel, _| {
            panel
                .visible()
                .unwrap()
                .rows
                .iter()
                .any(|row| row.slot == Some(hbs_plan::SlotKey { tc: 9, sequence: 7 }))
        }));
        undo_with_key(&document, &original, cx);
    }
}

#[gpui::test]
fn renumber_none_empty_and_unreadable_numbers_remain_distinct(cx: &mut TestAppContext) {
    let original = format!("{HEADER}1,1,A,,100,first\n1,1,E,,200,last\n1,2,W,,0,second\n");
    let tree = Tree::new(&original);
    let (_, document, workspace) = opened(&tree, cx);
    let (view, cx) = panel(workspace, cx);
    let row = row_id(&document, 0, cx);
    for (target, kind, count) in [
        (SelectionTarget::Row(row), SlotRowKind::Row, 1),
        (
            SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
            SlotRowKind::Slot,
            2,
        ),
        (SelectionTarget::TestCase(1), SlotRowKind::TestCase, 3),
    ] {
        // Untoggled empty controls mean None; changing their local text without
        // opting in still preserves both columns and creates no history step.
        choose_item(&view, target, kind, None, cx);
        cx.simulate_keystrokes("alt-r");
        cx.run_until_parked();
        set_key(&view, "999", cx);
        set_value(&view, "888", cx);
        confirm(cx);
        assert!(!ready(&document, &view, cx).changed());
        apply_with_key(&view, cx);
        assert_eq!(source(&document, cx), original);
        assert!(!document.read_with(cx, |doc, _| doc.snapshot().can_undo));

        for (toggle, column) in [("alt-1", Column::Tc), ("alt-2", Column::Sequence)] {
            choose_item(&view, target, kind, None, cx);
            cx.simulate_keystrokes("alt-r");
            cx.run_until_parked();
            cx.simulate_keystrokes(toggle);
            confirm(cx);
            let preview = ready(&document, &view, cx);
            assert_eq!(preview.cells().len(), count);
            assert!(
                preview
                    .cells()
                    .iter()
                    .all(|cell| cell.column == column && cell.after_value.as_deref() == Ok(""))
            );
            apply_with_key(&view, cx);
            assert!(view.read_with(cx, |panel, _| {
                panel
                    .visible()
                    .unwrap()
                    .rows
                    .iter()
                    .any(|row| row.kind == SlotRowKind::Unplaced)
            }));
            undo_with_key(&document, &original, cx);
        }
    }
    select_row(&view, &document, 0, cx);
    cx.simulate_keystrokes("alt-r alt-1");
    cx.run_until_parked();
    set_key(&view, "01", cx);
    confirm(cx);
    assert_eq!(
        ready(&document, &view, cx).cells()[0]
            .after_value
            .as_deref(),
        Ok("01")
    );
    apply_with_key(&view, cx);
    assert!(source(&document, cx).contains("\n01,1,A,,100,first\n"));
    assert!(view.read_with(cx, |panel, _| {
        panel
            .visible()
            .unwrap()
            .rows
            .iter()
            .any(|row| row.kind == SlotRowKind::Unplaced)
    }));
    undo_with_key(&document, &original, cx);
}

#[path = "structure_lifecycle_tests.rs"]
mod lifecycle;
