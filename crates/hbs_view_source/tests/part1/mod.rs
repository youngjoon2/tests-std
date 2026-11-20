//! Part 1 of the source view (package S2-G2; `hbs_view_source.md` 3 and the case list of 8).
//!
//! Contract row c1: the tests that see the stage stubs of part 1. They live here, in the
//! folder of the package that removes the stubs (S2-CG decisions 9); package S2-G2 replaces
//! them with the tests of the case list.

use gpui::TestAppContext;
use hbs_ui::editor::EditorAction;
use hbs_view_source::SourceViewError;
use hbs_workspace::NavTarget;
use hbs_workspace::fixtures::DOC_LF;

use crate::support::SourceHarness;

#[gpui::test]
fn the_skeleton_answers_perform_and_reveal_with_the_stage_stub(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-part1-stub", DOC_LF);
    let performed = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::SelectAll, window, cx));
    assert_eq!(performed, Err(SourceViewError::NotInThisStage));
    let revealed = harness
        .ui
        .update(|view, window, cx| view.reveal(&NavTarget::Start, window, cx));
    assert_eq!(revealed, Err(SourceViewError::NotInThisStage));
    assert_eq!(
        SourceViewError::NotInThisStage.to_string(),
        "이 단계에 없음"
    );
    assert_eq!(harness.frame().revision(), None);
    harness.finish();
}
