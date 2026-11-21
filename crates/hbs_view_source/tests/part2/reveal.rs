//! Going to a test (`hbs_view_source.md` 9.8 item 1, 9.11 "테스트로 가기"): a reveal that
//! waits for a current analysis, its line once it comes, a test missing from a current
//! analysis, a newer reveal replacing a waiting one, and a view without the analysis service.
//! The reveal before the first analysis is also the first step of the boot scenario.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_view_source::fixtures::scenario::BOOT_PATH;
use hbs_view_source::{SourceNotice, SourceView, SourceViewEvent};
use hbs_workspace::{DocumentId, EditMerge, NavTarget, TestKey};

use super::given::{caret_at, line_start, reveal};
use crate::support::{ScenarioHarness, SourceHarness};

fn test(title: &str) -> NavTarget {
    NavTarget::Test(TestKey::Title(Arc::from(title)))
}

/// Appends a line break to the document from outside the view: a new revision whose analysis
/// is not published yet (no pending work runs).
fn change(harness: &mut ScenarioHarness, id: DocumentId) {
    let snapshot = harness.snapshot(id);
    let end = snapshot.text.as_bytes().len();
    let documents = harness.services.documents.clone();
    let patch = Patch {
        range: ByteRange { start: end, end },
        text: "\n".to_owned(),
    };
    let edited = harness.ui.cx.update(|_, cx| {
        documents.update(cx, |documents, cx| {
            documents.edit(id, snapshot.revision, &[patch], EditMerge::NewStep, cx)
        })
    });
    assert!(edited.is_ok());
}

/// The byte offset of the start of the 1-based line `number` of the view's text.
fn start_of(harness: &mut ScenarioHarness, number: usize) -> usize {
    match harness.frame().text() {
        Some(text) => line_start(text, number),
        None => panic!("no text"),
    }
}

/// Catches a test reveal resolved against a stale analysis, or reported gone before a
/// current one came: while the text layer is stale the reveal waits, moves nothing and
/// reports nothing; the next analysis puts the caret on the test's line.
#[gpui::test]
fn a_test_reveal_waits_for_the_next_current_analysis(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-reveal-wait");
    let id = harness.open(BOOT_PATH, NavTarget::Start);
    harness.notices();
    change(&mut harness, id);
    let caret = harness.frame().selection();
    let target = test("Boot banner and current");
    assert_eq!(reveal(&mut harness, &target), Ok(()));
    let frame = harness.frame();
    let NavTarget::Test(key) = &target else {
        unreachable!("a test target");
    };
    assert_eq!(frame.pending_reveal(), Some(key));
    assert_eq!(frame.selection(), caret);
    assert_eq!(harness.notices(), Vec::new());
    harness.ui.draw();
    let frame = harness.frame();
    assert_eq!(frame.pending_reveal(), None);
    assert_eq!(frame.selection().head, start_of(&mut harness, 17));
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}

/// Catches a missing test that moves the caret or is not reported: against a current
/// analysis, a test the file does not have is `TargetGone`, and the caret stays.
#[gpui::test]
fn a_test_missing_from_a_current_analysis_is_gone(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-reveal-gone");
    harness.open(BOOT_PATH, NavTarget::Start);
    let at = start_of(&mut harness, 3) + 2;
    caret_at(&mut harness, at);
    harness.notices();
    assert_eq!(reveal(&mut harness, &test("No such test")), Ok(()));
    let frame = harness.frame();
    assert_eq!(frame.selection().head, at);
    assert_eq!(frame.pending_reveal(), None);
    assert_eq!(harness.notices(), vec![SourceNotice::TargetGone]);
    harness.finish();
}

/// Catches a waiting reveal that a newer one does not replace: a second test replaces the
/// first, and a reveal of the start drops the waiting one, which the next analysis then does
/// not resolve.
#[gpui::test]
fn a_new_reveal_replaces_the_waiting_one(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-reveal-replace");
    let id = harness.open(BOOT_PATH, NavTarget::Start);
    change(&mut harness, id);
    assert_eq!(reveal(&mut harness, &test("Marker in RAM")), Ok(()));
    assert_eq!(
        reveal(&mut harness, &test("Boot banner and current")),
        Ok(())
    );
    harness.ui.draw();
    assert_eq!(harness.frame().selection().head, start_of(&mut harness, 17));
    change(&mut harness, id);
    assert_eq!(reveal(&mut harness, &test("Marker in RAM")), Ok(()));
    assert_eq!(reveal(&mut harness, &NavTarget::Start), Ok(()));
    assert_eq!(harness.frame().pending_reveal(), None);
    harness.ui.draw();
    assert_eq!(harness.frame().selection().head, 0);
    assert_eq!(harness.notices(), Vec::new());
    harness.finish();
}

/// Catches a view without the analysis service that waits for an analysis that never comes:
/// a test reveal puts the caret at the start and reports `TargetGone`.
#[gpui::test]
fn without_the_analysis_service_a_test_is_the_start_and_gone(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-reveal-none", b"uses supply main\ntest A\n");
    let view = harness.ui.part.clone();
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    let range = NavTarget::Range {
        range: ByteRange { start: 20, end: 20 },
        revision: None,
    };
    let moved = harness
        .ui
        .update(|view, window, cx| view.reveal(&range, window, cx));
    assert_eq!(moved, Ok(()));
    let answer = harness
        .ui
        .update(|view, window, cx| view.reveal(&test("A"), window, cx));
    assert_eq!(answer, Ok(()));
    harness.ui.draw();
    let frame = harness.frame();
    assert_eq!(frame.selection().head, 0);
    assert_eq!(frame.pending_reveal(), None);
    assert_eq!(
        recorder.take(),
        vec![SourceViewEvent::Notice(SourceNotice::TargetGone)]
    );
    harness.finish();
}
