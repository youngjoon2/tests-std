//! Part 2 of the source view (package S2-G9; `hbs_view_source.md` 9 and its case list in
//! 9.11).
//!
//! Until package S2-G9 this folder holds the tests that see the stage stubs left after
//! package S2-G2 and the stub of the outline panel (S2-CG decisions 9 and 13: a test that sees
//! a stub lives in the test folder of the package that removes it). Package S2-G9 replaces
//! them with the tests of the bodies.

use gpui::TestAppContext;
use hbs_ui::editor::EditorAction;
use hbs_view_source::fixtures::scenario::BOOT_PATH;
use hbs_view_source::{OutlineState, SourceNotice, SourceView, SourceViewError, SourceViewEvent};
use hbs_workspace::{NavTarget, TestKey};

use crate::support::{ScenarioHarness, SourceHarness};

#[gpui::test]
fn show_completions_is_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-stub-complete", b"uses supply main\n");
    let answer = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::ShowCompletions, window, cx));
    assert_eq!(answer, Err(SourceViewError::NotInThisStage));
    harness.finish();
}

#[gpui::test]
fn the_completion_key_gives_the_stage_stub_notice(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-stub-key", b"uses supply main\n");
    harness.ui.focus_part();
    let view = harness.ui.part.clone();
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    harness.ui.keys("ctrl-space");
    assert_eq!(
        recorder.take(),
        vec![SourceViewEvent::Notice(SourceNotice::NotInThisStage)]
    );
    harness.finish();
}

#[gpui::test]
fn revealing_a_test_shows_the_start_and_the_stage_stub_notice(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-stub-test", b"uses supply main\ntest A\n");
    let view = harness.ui.part.clone();
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    let target = NavTarget::Test(TestKey::Title("A".into()));
    let answer = harness
        .ui
        .update(|view, window, cx| view.reveal(&target, window, cx));
    harness.ui.draw();
    assert_eq!(answer, Ok(()));
    assert_eq!(harness.frame().selection().head, 0);
    assert_eq!(
        recorder.take(),
        vec![SourceViewEvent::Notice(SourceNotice::NotInThisStage)]
    );
    harness.finish();
}

#[gpui::test]
fn the_outline_panel_is_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-stub-outline");
    harness.open(BOOT_PATH, NavTarget::Start);
    let frame = harness.outline_frame();
    assert_eq!(frame.state, OutlineState::NotInThisStage);
    assert_eq!(frame.document, None);
    assert!(frame.rows.is_empty());
    harness.finish();
}
