//! The explorer's behaviour (`hbs_view_explorer.md` 49.3 to 49.8), written by package S2-G5
//! from the case list of 49.12. Package S2-G5 removed the stage stub, so no test here sees it
//! (S2-CG decisions 9).
//!
//! - `rows`: `visible_rows` over the invented project of contract 27 under three expansion
//!   sets and the filters, over hand-built snapshots (truncation, folder issues, a link, a test
//!   file not indexed yet) and over files the index cannot read or whose tags are not known.
//! - `notes`: the note of each `OpenError` a test can build, line length included.
//! - `states`: the frame record for each project state, through the setter and through the
//!   project's events.
//! - `unsaved`: a test file with unsaved edits and its test rows.
//! - `activate`: keys and pointer on a recording navigator, and a late event.
//! - `filter`: the filter field typed into, a refused paste, a toggle while filtering.
//! - `cost`: 50 000 entries without the disk: one build per change, none per frame, a late
//!   build dropped, the previous source released, the tree asks only around what it paints.
//! - `selection`: the selection kept across an expansion, a filter and the same generation,
//!   and gone after a rescan.
//!
//! The expected rows are written by hand from 49.3 to 49.5 and the fixtures of contract 27.

mod activate;
mod cost;
mod filter;
mod notes;
mod rows;
mod selection;
mod states;
mod unsaved;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, point, px};
use hbs_ui::icons::Icon;
use hbs_ui::metrics::UiMetrics;
use hbs_ui::tree::TreeRowFrame;
use hbs_view_explorer::{ExplorerRow, ExplorerRowKind};
use hbs_workspace::{ProjectSnapshot, ProjectState};

use crate::support::{ExplorerHarness, Scratch, write_project};

/// One expected row.
pub fn row(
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

/// A folder row of entry `entry`: the open or closed folder icon, no note.
pub fn folder(entry: u32, depth: u16, label: &str, expanded: bool) -> ExplorerRow {
    let icon = if expanded {
        Icon::FolderOpen
    } else {
        Icon::Folder
    };
    row(
        Some(entry),
        None,
        depth,
        label,
        ExplorerRowKind::Folder { expanded },
        None,
        Some(icon),
    )
}

/// A file row of entry `entry` with the file icon.
pub fn file(
    entry: u32,
    depth: u16,
    label: &str,
    expanded: Option<bool>,
    note: Option<&str>,
) -> ExplorerRow {
    row(
        Some(entry),
        None,
        depth,
        label,
        ExplorerRowKind::File { expanded },
        note,
        Some(Icon::File),
    )
}

/// A test row: test `test` of the file at entry `entry`, without an icon.
pub fn test_row(entry: u32, test: u32, depth: u16, label: &str, note: Option<&str>) -> ExplorerRow {
    row(
        Some(entry),
        Some(test),
        depth,
        label,
        ExplorerRowKind::Test,
        note,
        Some(Icon::Test),
    )
}

/// Writes `fixtures::PROJECT_FILES` into a new scratch folder and opens it in a new harness.
/// Returns the harness, the folder (to finish at the end of the test) and the snapshot the
/// scan placed. The numbering of its entries is checked here, so a test can write them by
/// hand: 0 `drafts`, 1 `tests`, 2 `tests\전원 시험`, 3 `tests\전원 시험\power cycle.hbt`,
/// 4 `tests\boot.hbt`, 5 `README.md`.
pub fn project(
    prefix: &str,
    cx: &mut gpui::TestAppContext,
) -> (ExplorerHarness, Scratch, Arc<ProjectSnapshot>) {
    let scratch = Scratch::new(prefix);
    write_project(&scratch);
    let mut h = ExplorerHarness::new(cx);
    h.open_folder(scratch.root()).unwrap();
    let snapshot = ready(&mut h);
    assert_entries(
        &snapshot,
        &[
            "drafts",
            "tests",
            r"tests\전원 시험",
            r"tests\전원 시험\power cycle.hbt",
            r"tests\boot.hbt",
            "README.md",
        ],
    );
    (h, scratch, snapshot)
}

/// The snapshot of the harness's project, which must be `Ready`.
pub fn ready(h: &mut ExplorerHarness) -> Arc<ProjectSnapshot> {
    let project = h.project.clone();
    let state = h.cx.update(|_, cx| project.read(cx).state());
    match &*state {
        ProjectState::Ready(snapshot) => Arc::clone(snapshot),
        other => panic!("the project is not ready: {other:?}"),
    }
}

/// Checks that the entries of `snapshot` are at `paths`, in order.
pub fn assert_entries(snapshot: &ProjectSnapshot, paths: &[&str]) {
    let got: Vec<PathBuf> = snapshot
        .entries()
        .iter()
        .map(|entry| entry.path.to_path_buf())
        .collect();
    let want: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    assert_eq!(got, want);
}

/// The absolute path of the entry at the relative `path` of `snapshot`.
pub fn absolute(snapshot: &ProjectSnapshot, path: &str) -> Arc<Path> {
    Arc::from(snapshot.root().join(path))
}

/// The labels of rows, for a short message when a list differs.
pub fn labels(rows: &[ExplorerRow]) -> Vec<&str> {
    rows.iter().map(|row| row.label.as_ref()).collect()
}

/// The painted row `index` of the explorer's tree in its last frame.
pub fn painted(h: &mut ExplorerHarness, index: usize) -> TreeRowFrame {
    let frame = h.frame();
    let tree = frame.tree.expect("the explorer drew its tree");
    tree.rows
        .into_iter()
        .find(|row| row.index == index)
        .unwrap_or_else(|| panic!("row {index} is not painted"))
}

/// The index of the selected row in the tree's last frame.
pub fn selected(h: &mut ExplorerHarness) -> Option<usize> {
    let frame = h.frame();
    let tree = frame.tree.expect("the explorer drew its tree");
    let selected: Vec<usize> = tree
        .rows
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.index)
        .collect();
    assert!(selected.len() <= 1, "one selection: {selected:?}");
    selected.first().copied()
}

/// The centre of the chevron of the painted row `index` (the kit's row: its padding, one rem
/// per depth, then a place of one icon; the harness's appearance has the default sizes).
pub fn chevron(h: &mut ExplorerHarness, index: usize) -> Point<Pixels> {
    let metrics = UiMetrics::default();
    let row = painted(h, index);
    point(
        row.bounds.left()
            + px(metrics.padding()
                + metrics.rem_pixels(f32::from(row.depth + 1))
                + metrics.icon_size() / 2.),
        row.bounds.center().y,
    )
}

/// One left click at `position`, then a frame.
pub fn click(h: &mut ExplorerHarness, position: Point<Pixels>) {
    h.cx.simulate_click(position, Modifiers::none());
    h.draw();
}

/// Two left clicks at `position`, the second with click count 2 as the platform reports a
/// double click, each followed by a frame.
pub fn double_click(h: &mut ExplorerHarness, position: Point<Pixels>) {
    click(h, position);
    h.cx.simulate_event(MouseDownEvent {
        position,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    h.cx.simulate_event(MouseUpEvent {
        position,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
    });
    h.draw();
}
