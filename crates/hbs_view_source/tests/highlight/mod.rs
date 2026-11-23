//! Windowless means for following another view's selection (contract 28, section 12).
use crate::support::SourceHarness;
use gpui::TestAppContext;
use hbs_workspace::{Navigator, NavigatorEvent};

#[gpui::test]
fn the_second_view_selects_a_real_line_of_the_current_document(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "highlight-other-view", b"test A\n  wait 1s\n");
    assert_eq!(harness.frame().followed_line(), None);
    let snapshot = harness.snapshot();
    let line = snapshot.text.lines()[1].id;
    let events = harness
        .ui
        .record::<Navigator, NavigatorEvent>(&harness.navigator);
    let by = harness.select_from_other_view(line);
    harness.ui.park();
    let seen = events.take();
    assert!(seen.iter().any(
        |event| matches!(event, NavigatorEvent::SelectionChanged(selection)
        if selection.document == harness.id && selection.line == line && selection.by == by
        && selection.revision == snapshot.revision && selection.range.is_none())
    ));
    harness.finish();
}
