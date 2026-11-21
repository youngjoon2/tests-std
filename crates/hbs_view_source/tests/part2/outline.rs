//! The outline panel (`hbs_view_source.md` 9.7, 9.11 "개요"): each state, the rows, the
//! caret's row, staleness, the selection moving to another document, and the outline made off
//! the foreground (package S2-RF-G, 9.16). The rows and their activation in the boot case are
//! also a step of the scenario (`scenario`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_text::ByteRange;
use hbs_view_source::fixtures::scenario::{
    BOOT_PATH, COMPLETE_INITIAL, COMPLETE_PATH, scenario_project_files,
};
use hbs_view_source::{
    OUTLINE_EMPTY, OUTLINE_NO_ANALYSIS, OUTLINE_NO_DOCUMENT, OutlineState, OutlineView,
    SourceServices,
};
use hbs_workspace::{DocumentAnalysis, DocumentId, Documents, NavTarget, Navigator};

use super::given::{caret_at, line_end, line_start, open_file, paint, publish};
use crate::support::{Harness, ScenarioHarness};

/// A reveal of the start of the second line of `bytes`: the caret leaves the first line, so
/// the view reports its line and the shared selection names the document.
fn second_line(bytes: &[u8]) -> NavTarget {
    let Some(end) = bytes.iter().position(|&byte| byte == b'\n') else {
        panic!("the text has one line");
    };
    NavTarget::Range {
        range: ByteRange {
            start: end + 1,
            end: end + 1,
        },
        revision: None,
    }
}

/// The bytes of the boot case's document.
fn boot() -> &'static [u8] {
    scenario_project_files()[0].bytes
}

/// The labels of the panel's rows.
fn labels(harness: &mut ScenarioHarness) -> Vec<String> {
    harness
        .outline_frame()
        .rows
        .iter()
        .map(|row| row.label.to_string())
        .collect()
}

/// Catches a panel without the analysis service that shows anything but that it has none.
#[gpui::test]
fn without_the_analysis_service_the_panel_says_so(cx: &mut TestAppContext) {
    let mut ui = Harness::new(cx, |appearance, window, cx| {
        let documents = cx.new(Documents::new);
        let navigator = cx.new(Navigator::new);
        let services = SourceServices::new(documents, navigator);
        cx.new(|cx| OutlineView::new(services, appearance, 0, window, cx))
    });
    let frame = ui.read(|panel, cx| panel.frame(cx));
    assert_eq!(frame.state, OutlineState::NoAnalysis);
    assert_eq!(frame.message.as_deref(), Some(OUTLINE_NO_ANALYSIS));
    assert!(frame.rows.is_empty());
    assert_eq!(frame.tree, None);
}

/// Catches a panel that shows rows or waits without a document: before any selection it is
/// `열린 문서 없음`.
#[gpui::test]
fn without_a_selection_the_panel_names_no_document(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-none");
    let frame = harness.outline_frame();
    assert_eq!(frame.state, OutlineState::NoDocument);
    assert_eq!(frame.document, None);
    assert_eq!(frame.message.as_deref(), Some(OUTLINE_NO_DOCUMENT));
    assert!(frame.rows.is_empty());
    harness.finish();
}

/// Catches a panel that shows an empty outline (or nothing) before the first analysis: the
/// selected document is `찾는 중` until its analysis comes, then its rows.
#[gpui::test]
fn the_panel_waits_for_the_analysis_and_then_shows_the_rows(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-pending");
    let outline = harness.outline();
    let states = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&states);
    let _observed = harness.ui.cx.update(|_, cx| {
        cx.observe(&outline, move |outline, cx| {
            let frame = outline.read(cx).frame(cx);
            sink.borrow_mut().push((frame.state, frame.message));
        })
    });
    let id = harness.open(BOOT_PATH, second_line(boot()));
    let states = states.take();
    let pending = states
        .iter()
        .position(|(state, _)| *state == OutlineState::Pending);
    let rows = states
        .iter()
        .position(|(state, _)| *state == OutlineState::Rows);
    assert!(
        matches!((pending, rows), (Some(pending), Some(rows)) if pending < rows),
        "{states:?}"
    );
    assert!(
        states
            .iter()
            .filter(|(state, _)| *state == OutlineState::Pending)
            .all(|(_, message)| message.as_deref() == Some("찾는 중"))
    );
    assert!(
        !states
            .iter()
            .any(|(state, _)| *state == OutlineState::Empty),
        "{states:?}"
    );
    let frame = harness.outline_frame();
    assert_eq!(frame.document, Some(id));
    assert_eq!(frame.state, OutlineState::Rows);
    assert_eq!(frame.message, None);
    assert!(!frame.stale);
    assert_eq!(
        labels(&mut harness),
        vec![
            "setup",
            "teardown",
            "Boot banner and current",
            "Start the target",
            "Marker in RAM"
        ]
    );
    harness.finish();
}

/// Catches an outline without entries shown as rows or as waiting: a test file without a
/// test, step or block is `개요 없음`.
#[gpui::test]
fn an_outline_without_entries_is_empty(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-empty");
    let bytes = b"uses supply main\nuses relay ign\n";
    let id = open_file(&mut harness, "tests/empty.hbt", bytes, second_line(bytes));
    let frame = harness.outline_frame();
    assert_eq!(frame.document, Some(id));
    assert_eq!(frame.state, OutlineState::Empty);
    assert_eq!(frame.message.as_deref(), Some(OUTLINE_EMPTY));
    assert!(frame.rows.is_empty());
    harness.finish();
}

/// Catches an outline that keeps saying it is current after the text changed, or that drops
/// its rows: a typed character makes it `낡음` at once, with the same rows.
#[gpui::test]
fn typing_makes_the_outline_stale_and_keeps_its_rows(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-stale");
    harness.open(BOOT_PATH, second_line(boot()));
    let before = harness.outline_frame();
    assert!(!before.stale);
    harness.focus_view();
    let Some(text) = harness.frame().text().cloned() else {
        panic!("no text");
    };
    caret_at(&mut harness, line_end(&text, 1));
    harness.ui.press("space");
    let after = harness.outline_frame();
    assert!(after.stale);
    assert_eq!(after.state, OutlineState::Rows);
    assert_eq!(after.message, None);
    assert_eq!(after.rows, before.rows);
    harness.finish();
}

/// Catches a caret row found by another rule than "the last entry that starts at or before
/// the caret", or one not looked up by line in another revision: the lines above the first
/// entry mark nothing, a step's body marks the step, the last test's body the last test, the
/// setup's body the setup; after an edit, a caret on an entry's line marks that entry and one
/// on another line nothing.
#[gpui::test]
fn the_caret_row_follows_the_caret(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-caret");
    harness.open(BOOT_PATH, second_line(boot()));
    let Some(text) = harness.frame().text().cloned() else {
        panic!("no text");
    };
    let row_at = |harness: &mut ScenarioHarness, line: usize| {
        caret_at(harness, line_start(&text, line) + 2);
        harness.ui.draw();
        harness.outline_frame().caret_row
    };
    assert_eq!(row_at(&mut harness, 3), None);
    assert_eq!(row_at(&mut harness, 22), Some(3));
    assert_eq!(row_at(&mut harness, 30), Some(4));
    assert_eq!(row_at(&mut harness, 8), Some(0));
    // The caret's row is the tree's selected row.
    let frame = harness.outline_frame();
    let Some(tree) = frame.tree else {
        panic!("the tree was not drawn");
    };
    let selected: Vec<usize> = tree
        .rows
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.index)
        .collect();
    assert_eq!(selected, vec![0]);
    // Another revision: the selection names a line, which is the line of an entry or not.
    harness.focus_view();
    caret_at(&mut harness, line_end(&text, 1));
    harness.ui.press("space");
    caret_at(&mut harness, line_start(&text, 12) + 1);
    assert_eq!(harness.outline_frame().caret_row, Some(1));
    caret_at(&mut harness, line_start(&text, 13) + 1);
    assert_eq!(harness.outline_frame().caret_row, None);
    harness.finish();
}

/// Catches a panel that follows the tab or keeps the first document: when the shared
/// selection moves to another document, the panel shows that document's outline.
#[gpui::test]
fn the_panel_follows_the_selection_to_another_document(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-follow");
    let first = harness.open(BOOT_PATH, second_line(boot()));
    assert_eq!(harness.outline_frame().document, Some(first));
    assert_eq!(labels(&mut harness).len(), 5);
    let complete = harness.open(COMPLETE_PATH, second_line(COMPLETE_INITIAL.as_bytes()));
    assert_ne!(complete, first);
    let frame = harness.outline_frame();
    assert_eq!(frame.document, Some(complete));
    assert_eq!(frame.state, OutlineState::Rows);
    assert_eq!(labels(&mut harness), vec!["Roles"]);
    harness.finish();
}

/// Catches a panel that keeps the rows of a closed document or waits for its analysis: when
/// the document the shared selection names is closed, the panel names no document.
#[gpui::test]
fn a_closed_document_leaves_the_panel_without_a_document(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-closed");
    let id = harness.open(BOOT_PATH, second_line(boot()));
    assert_eq!(harness.outline_frame().state, OutlineState::Rows);
    let documents = harness.services.documents.clone();
    let closed = harness
        .ui
        .cx
        .update(|_, cx| documents.update(cx, |documents, cx| documents.close(id, cx)));
    assert!(closed.is_ok(), "{closed:?}");
    harness.ui.draw();
    let frame = harness.outline_frame();
    assert_eq!(frame.state, OutlineState::NoDocument);
    assert_eq!(frame.message.as_deref(), Some(OUTLINE_NO_DOCUMENT));
    assert!(frame.rows.is_empty());
    assert_eq!(frame.tree, None);
    harness.finish();
}

/// The analysis the service published of `id`, with only the first `entries` entries of its
/// outline: a hand-built analysis of the same revision, so its text layer is current.
fn with_entries(
    harness: &mut ScenarioHarness,
    id: DocumentId,
    entries: usize,
) -> Arc<DocumentAnalysis> {
    let analysis = harness.services.analysis.clone();
    let Some(published) = harness.ui.cx.update(|_, cx| analysis.read(cx).snapshot(id)) else {
        panic!("no analysis of the document was published");
    };
    let mut fewer = (*published).clone();
    fewer.outline = published.outline[..entries].to_vec().into();
    Arc::new(fewer)
}

/// Catches an outline made on the foreground when its analysis comes (the stage-wide review's
/// ui-3, package S2-RF-G; 9.7 item 4), or a previous outline freed on the foreground: an
/// analysis with a shorter outline, published for the followed document, changes nothing before
/// the executor runs (the record's rows and the tree's painted rows are the earlier ones, not
/// `낡음`). Run one task at a time, the step that gives the tree the new rows leaves the
/// earlier rows held by a release that has not run yet; once everything ran, nothing but this
/// test holds them.
#[gpui::test]
fn a_new_outline_is_made_off_the_foreground_and_the_one_it_replaces_is_released(
    cx: &mut TestAppContext,
) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-background");
    let id = harness.open(BOOT_PATH, second_line(boot()));
    harness.ui.draw();
    let before = harness.outline_frame();
    assert_eq!(before.rows.len(), 5);
    let painted =
        |frame: &hbs_view_source::OutlineFrame| frame.tree.as_ref().map(|tree| tree.rows.len());
    assert_eq!(painted(&before), Some(5));
    let fewer = with_entries(&mut harness, id, 2);
    publish(&mut harness, id, &fewer);
    paint(&mut harness);
    let waiting = harness.outline_frame();
    assert_eq!(waiting.state, OutlineState::Rows);
    assert!(!waiting.stale);
    assert!(Arc::ptr_eq(&waiting.rows, &before.rows));
    assert_eq!(painted(&waiting), Some(5));
    drop(waiting);
    // One task at a time until the panel holds the new rows.
    let mut steps = 0;
    while Arc::ptr_eq(&harness.outline_frame().rows, &before.rows) {
        assert!(
            harness.ui.cx.executor().tick(),
            "nothing runs and the rows did not change"
        );
        steps += 1;
        assert!(steps < 10_000, "the rows did not change");
    }
    assert_eq!(
        Arc::strong_count(&before.rows),
        2,
        "this test and the release that has not run yet"
    );
    harness.ui.draw();
    let after = harness.outline_frame();
    assert_eq!(labels(&mut harness), vec!["setup", "teardown"]);
    assert_eq!(painted(&after), Some(2));
    assert_eq!(
        Arc::strong_count(&before.rows),
        1,
        "the earlier rows are held by this test only"
    );
    harness.finish();
}

/// Catches a build that ends after a later one started and is shown anyway (`hbs_ui.md` 46.18:
/// a source of an earlier generation that ends later is dropped): two analyses published
/// before the executor runs show only the second one's rows, never the first one's.
#[gpui::test]
fn of_two_outlines_published_before_the_executor_runs_only_the_last_is_shown(
    cx: &mut TestAppContext,
) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-outline-two");
    let id = harness.open(BOOT_PATH, second_line(boot()));
    harness.ui.draw();
    let first = with_entries(&mut harness, id, 2);
    let second = with_entries(&mut harness, id, 3);
    let outline = harness.outline();
    let shown = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&shown);
    let _observed = harness.ui.cx.update(|_, cx| {
        cx.observe(&outline, move |outline, cx| {
            sink.borrow_mut()
                .push(outline.read(cx).frame(cx).rows.len());
        })
    });
    publish(&mut harness, id, &first);
    publish(&mut harness, id, &second);
    harness.ui.draw();
    let shown = shown.take();
    assert!(!shown.contains(&2), "{shown:?}");
    assert_eq!(shown.last(), Some(&3), "{shown:?}");
    assert_eq!(
        labels(&mut harness),
        vec!["setup", "teardown", "Boot banner and current"]
    );
    harness.finish();
}
