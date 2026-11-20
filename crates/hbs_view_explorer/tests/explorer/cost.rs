//! The cost (`hbs_view_explorer.md` 49.6, case list "비용"): a snapshot of 50 000 entries made
//! with `ProjectSnapshot::new` (no disk). One build per change and none per frame; two changes
//! before the executor parks drop the late build and show the last filter's rows; the previous
//! source is released; the tree's record makes only the rows around what it paints.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::{ProjectState, ScanLimits, ScanState};

use crate::support::{ExplorerHarness, wide_snapshot};

/// The most rows one frame of the harness's window makes: the rows that fit in its height and
/// the list's measuring row, with room to spare. Far below the rows of the source.
const FRAME_ROWS: usize = 64;

#[gpui::test]
fn fifty_thousand_entries_build_once_per_change_and_never_per_frame(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    // 100 folders of 499 files each: the 50 000 entries of the product bound.
    let wide = wide_snapshot(100, 499, 1, ScanState::Complete);
    assert_eq!(wide.entries().len(), ScanLimits::PRODUCT.entries);

    // The build starts with the change and runs off the foreground: before the executor
    // parks, the tree still has no rows.
    h.set_state(ProjectState::Ready(Arc::clone(&wide)));
    let frame = h.frame();
    assert_eq!((frame.builds, frame.dropped), (1, 0));
    assert!(frame.rows.is_empty());
    h.draw();
    let frame = h.frame();
    assert_eq!(frame.rows.len(), 100, "the folders, collapsed");
    assert_eq!(frame.generation, Some(1));
    // Frames build nothing.
    for _ in 0..3 {
        h.draw();
    }
    assert_eq!(h.frame().builds, 1);

    // A filter keeps every test file not indexed yet: 50 000 rows, one build. (The frames
    // are read for their counts only: a frame holds the rows it records.)
    h.set_filter("smoke");
    h.draw();
    assert_eq!(h.frame().rows.len(), 50_000);
    assert_eq!((h.frame().builds, h.frame().dropped), (2, 0));
    for _ in 0..3 {
        h.draw();
    }
    assert_eq!(h.frame().builds, 2);
    let tree = h.frame().tree.unwrap();
    assert!(tree.constructed <= FRAME_ROWS, "{}", tree.constructed);
    assert!(tree.rows.iter().all(|row| row.index < FRAME_ROWS));
    // At the end of the rows the tree paints only around the end.
    let focus = h.tree_focus();
    h.focus(&focus);
    assert!(!h.key("end"));
    let tree = h.frame().tree.unwrap();
    assert!(tree.constructed <= FRAME_ROWS, "{}", tree.constructed);
    assert!(
        tree.rows
            .iter()
            .any(|row| row.index == 49_999 && row.selected)
    );
    assert!(
        tree.rows
            .iter()
            .filter(|row| row.index != 0)
            .all(|row| row.index >= 50_000 - FRAME_ROWS),
        "{:?}",
        tree.rows.iter().map(|row| row.index).collect::<Vec<_>>()
    );
    assert_eq!(h.frame().builds, 2, "keys build nothing");

    // Two changes before the executor parks: two builds; the first one finds the filter
    // changed and is dropped, and the rows are those of the last filter.
    let previous = Arc::clone(&h.frame().rows);
    assert_eq!(
        Arc::strong_count(&previous),
        2,
        "this test and the shown source"
    );
    h.set_filter("power");
    h.set_filter("");
    assert_eq!(h.frame().builds, 4);
    h.draw();
    assert_eq!((h.frame().builds, h.frame().dropped), (4, 1));
    assert_eq!(h.frame().filter.as_ref(), "");
    assert_eq!(h.frame().rows.len(), 100);
    // The source it replaced is released: nothing but this test holds its rows.
    assert_eq!(Arc::strong_count(&previous), 1);
}

#[gpui::test]
fn a_build_for_a_snapshot_no_longer_shown_is_dropped(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let first = wide_snapshot(10, 9, 1, ScanState::Complete);
    let second = wide_snapshot(20, 9, 2, ScanState::Complete);
    h.set_state(ProjectState::Ready(first));
    h.set_state(ProjectState::Ready(Arc::clone(&second)));
    h.draw();
    let frame = h.frame();
    assert_eq!((frame.builds, frame.dropped), (2, 1));
    assert_eq!(frame.generation, Some(2));
    assert_eq!(frame.rows.len(), 20);
    // A build that ends after the state lost its snapshot is dropped too.
    h.set_filter("smoke");
    h.set_state(ProjectState::NoFolder);
    h.draw();
    let frame = h.frame();
    assert_eq!((frame.builds, frame.dropped), (3, 2));
    assert!(frame.rows.is_empty());
    assert_eq!(frame.generation, None);
}
