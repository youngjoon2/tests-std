//! The row source over one finished batch (`hbs_view_explorer.md` 49.6): the rows the kit
//! gets, the ids and their table, the parent table, and a kit tree that paints the source.

use std::rc::Rc;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_ui::icons::Icon;
use hbs_ui::tree::{TreeError, TreeRow, TreeSource};
use hbs_view_explorer::{EXPLORER_TRUNCATED, ExplorerRow, ExplorerRowKind, ExplorerSource};

use crate::support::TreeHarness;

fn row(
    entry: Option<u32>,
    test: Option<u32>,
    depth: u16,
    label: &str,
    kind: ExplorerRowKind,
    note: Option<&str>,
    icon: Option<Icon>,
) -> ExplorerRow {
    ExplorerRow {
        entry,
        test,
        depth,
        label: label.to_owned().into(),
        kind,
        detail_style: hbs_ui::tree::TreeDetailStyle::Note,
        note: note.map(|note| note.to_owned().into()),
        icon,
    }
}

/// Rows written by hand in the shape of the invented project of contract 27, with every kind:
/// a truncation row, two folders open, a test file open on its test, a leaf test file, a link
/// and a file at the root.
fn rows() -> Arc<[ExplorerRow]> {
    use ExplorerRowKind::*;
    Arc::from(vec![
        row(
            None,
            None,
            0,
            EXPLORER_TRUNCATED,
            Issue,
            None,
            Some(Icon::Warning),
        ),
        row(
            Some(0),
            None,
            0,
            "drafts",
            Folder { expanded: false },
            None,
            Some(Icon::Folder),
        ),
        row(
            Some(1),
            None,
            0,
            "tests",
            Folder { expanded: true },
            None,
            Some(Icon::FolderOpen),
        ),
        row(
            Some(2),
            None,
            1,
            "전원 시험",
            Folder { expanded: true },
            None,
            Some(Icon::FolderOpen),
        ),
        row(
            Some(3),
            None,
            2,
            "power cycle.hbt",
            File {
                expanded: Some(true),
            },
            Some("저장 안 됨"),
            Some(Icon::File),
        ),
        row(
            Some(3),
            Some(0),
            3,
            "전원 껐다 켜기",
            Test,
            Some("smoke power"),
            None,
        ),
        row(
            Some(4),
            None,
            1,
            "boot.hbt",
            File { expanded: None },
            None,
            Some(Icon::File),
        ),
        row(
            Some(5),
            None,
            0,
            "모음",
            Link,
            Some("링크"),
            Some(Icon::Link),
        ),
        row(
            Some(6),
            None,
            0,
            "README.md",
            File { expanded: None },
            None,
            Some(Icon::File),
        ),
    ])
}

#[test]
fn each_row_reaches_the_kit_with_its_fields_and_its_expansion() {
    let source = ExplorerSource::new(Some(1), rows());
    assert_eq!(source.len(), 9);
    assert!(!source.is_empty());
    let expanded: Vec<Option<bool>> = (0..9).map(|i| source.row(i).unwrap().expanded).collect();
    assert_eq!(
        expanded,
        [
            None,
            Some(false),
            Some(true),
            Some(true),
            Some(true),
            None,
            None,
            None,
            None
        ]
    );
    for (index, explorer) in rows().iter().enumerate() {
        let TreeRow {
            id: _,
            depth,
            label,
            detail,
            icon,
            expanded: _,
        } = source.row(index).unwrap();
        assert_eq!(depth, explorer.depth, "{index}");
        assert_eq!(label, explorer.label, "{index}");
        assert_eq!(detail, explorer.note, "{index}");
        assert_eq!(icon, explorer.icon, "{index}");
    }
    assert_eq!(source.row(9), None, "past the end");
}

#[test]
fn ids_are_unique_found_by_position_and_never_a_path_text() {
    let rows = rows();
    let source = ExplorerSource::new(Some(1), Arc::clone(&rows));
    let ids: Vec<_> = (0..rows.len()).map(|i| source.row(i).unwrap().id).collect();
    for (index, id) in ids.iter().enumerate() {
        assert_eq!(source.position(id), Some(index), "{id}");
        assert_eq!(source.explorer_row(id), Some(&rows[index]), "{id}");
        assert_eq!(ids.iter().filter(|other| *other == id).count(), 1, "{id}");
        for explorer in rows.iter() {
            assert!(!id.contains(explorer.label.as_ref()), "{id} holds a name");
        }
    }
    assert_eq!(source.position("tests"), None);
    assert_eq!(source.position(""), None);
    assert_eq!(source.explorer_row("README.md"), None);
}

#[test]
fn ids_follow_the_generation_and_stay_for_the_same_generation() {
    let first = ExplorerSource::new(Some(1), rows());
    let again = ExplorerSource::new(Some(1), rows());
    let next = ExplorerSource::new(Some(2), rows());
    let none = ExplorerSource::new(None, rows());
    for index in 0..rows().len() {
        let id = first.row(index).unwrap().id;
        // Another batch of the same generation (a new expansion, filter or unsaved set) keeps
        // the id, so the kit keeps the selection.
        assert_eq!(again.row(index).unwrap().id, id);
        // A rescan's generation gives other ids.
        assert_eq!(next.position(&id), None, "{id}");
        assert_eq!(none.position(&id), None, "{id}");
    }
    // A row keeps its id when rows before it come and go: the id is the entry, not the place.
    let shorter: Arc<[ExplorerRow]> = Arc::from(rows()[2..].to_vec());
    let shorter = ExplorerSource::new(Some(1), shorter);
    let readme = first.row(8).unwrap().id;
    assert_eq!(shorter.position(&readme), Some(6));
}

#[test]
fn each_parent_is_the_nearest_earlier_row_one_level_less_deep() {
    let source = ExplorerSource::new(Some(1), rows());
    let parents: Vec<Option<usize>> = (0..9).map(|i| source.parent(i)).collect();
    assert_eq!(
        parents,
        [
            None,
            None,
            None,
            Some(2),
            Some(3),
            Some(4),
            Some(2),
            None,
            None
        ]
    );
    assert_eq!(source.parent(9), None, "past the end");
}

#[test]
fn the_source_keeps_its_rows_and_generation_and_clones_as_one_handle() {
    let rows = rows();
    let source = ExplorerSource::new(Some(4), Arc::clone(&rows));
    assert_eq!(source.generation(), Some(4));
    assert!(Arc::ptr_eq(source.rows(), &rows));
    let clone = source.clone();
    assert!(Arc::ptr_eq(clone.rows(), source.rows()));
    let empty = ExplorerSource::new(None, Arc::from([]));
    assert!(empty.is_empty());
    assert_eq!(empty.row(0), None);
    assert_eq!(empty.generation(), None);
    // Built on the background executor and handed to the foreground.
    fn send_and_sync<T: Send + Sync>() {}
    send_and_sync::<ExplorerSource>();
}

#[gpui::test]
fn a_kit_tree_paints_the_source_without_a_faulty_row(cx: &mut TestAppContext) {
    let mut h = TreeHarness::new(cx);
    h.set_source(Rc::new(ExplorerSource::new(Some(1), rows())));
    let frame = h.frame();
    assert!(!frame.empty);
    assert_eq!(frame.rows.len(), 9, "the window shows every row");
    for painted in &frame.rows {
        assert_eq!(painted.fault, None, "row {}", painted.index);
    }
}

#[gpui::test]
fn a_row_twice_in_a_batch_is_shown_faulty_and_the_id_names_the_first(cx: &mut TestAppContext) {
    let mut rows = rows().to_vec();
    rows.push(rows[8].clone());
    let source = ExplorerSource::new(Some(1), Arc::from(rows));
    let id = source.row(9).unwrap().id;
    assert_eq!(id, source.row(8).unwrap().id);
    assert_eq!(source.position(&id), Some(8));
    let mut h = TreeHarness::new(cx);
    h.set_source(Rc::new(source));
    let faults: Vec<_> = h
        .frame()
        .rows
        .iter()
        .map(|painted| (painted.index, painted.fault))
        .filter(|(_, fault)| fault.is_some())
        .collect();
    assert_eq!(faults, [(9, Some(TreeError::DuplicateId { index: 9 }))]);
}

#[test]
fn arbitrary_file_notes_do_not_choose_their_own_style() {
    use hbs_ui::tree::TreeDetailStyle;
    let file = |i, note, icon| {
        row(
            Some(i),
            None,
            0,
            "fixture",
            ExplorerRowKind::File { expanded: None },
            Some(note),
            Some(icon),
        )
    };
    let notes = vec![file(0, "42", Icon::File), file(1, "Selected", Icon::Device)];
    let source = ExplorerSource::new(None, notes.into());
    assert_eq!(source.row_style(0).detail, TreeDetailStyle::Note);
    assert_eq!(source.row_style(1).detail, TreeDetailStyle::Note);
}
