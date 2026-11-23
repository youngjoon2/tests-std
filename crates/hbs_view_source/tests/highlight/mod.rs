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

#[gpui::test]
fn an_indented_line_is_revealed_at_its_first_byte_without_selection_feedback(
    cx: &mut TestAppContext,
) {
    let mut h = SourceHarness::open(
        cx,
        "stage3-selection",
        b"test First\n  wait 2 s\n  wait 3 s\n",
    );
    let snap = h.snapshot();
    let line = &snap.text.lines()[1];
    let events = h.ui.record::<Navigator, NavigatorEvent>(&h.navigator);
    let by = h.select_from_other_view(line.id);
    h.ui.draw();
    assert_eq!(h.frame().followed_line(), Some(line.id));
    assert_eq!(h.frame().selection().head, line.content.start);
    let seen = events.take();
    assert_eq!(seen.len(), 1);
    assert!(matches!(&seen[0],NavigatorEvent::SelectionChanged(s) if s.by==by && s.line==line.id));
    let target = h.widget();
    h.ui.mark(&target, None, "조", None);
    let before = h.frame().selection();
    h.select_from_other_view(snap.text.lines()[2].id);
    h.ui.draw();
    assert_eq!(h.frame().selection(), before);
    assert_eq!(h.frame().followed_line(), Some(line.id));
    assert_eq!(
        h.ui.cx
            .update(|_, cx| target.read(cx).composition().map(str::to_owned)),
        Some("조".to_owned())
    );
    h.ui.unmark(&target);
    h.ui.focus_part();
    h.ui.keys("down");
    h.ui.draw();
    assert_eq!(h.frame().followed_line(), Some(line.id));
    h.finish();
}
