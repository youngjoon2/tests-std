//! The caret's line in the shared selection (`hbs_view_source.md` 9.8 item 2, 9.11 "캐럿의
//! 줄") and line moves that keep their ids (9.8 item 3, OD-9 (a)). Neither needs the analysis
//! service.

use gpui::{AppContext, TestAppContext};
use hbs_text::ByteRange;
use hbs_view_source::{SourceServices, SourceView};
use hbs_workspace::{NavTarget, Navigator, NavigatorEvent, SelectionSnapshot};

use super::given::line_id;
use crate::support::SourceHarness;

/// The selections the navigator reported since the last call.
fn selections(
    recorder: &crate::support::Recorder<NavigatorEvent>,
) -> Vec<std::sync::Arc<SelectionSnapshot>> {
    recorder
        .take()
        .into_iter()
        .filter_map(|event| match event {
            NavigatorEvent::SelectionChanged(selection) => Some(selection),
            NavigatorEvent::Requested(_) => None,
        })
        .collect()
}

/// Catches a view that reports every caret move, or none, or with another view's tag: moves
/// within a line report nothing, a move to another line reports that line with the caret,
/// the held revision and the view's own tag; a second view reports with a tag of its own.
#[gpui::test]
fn the_caret_line_is_reported_only_when_it_changes(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-caret-line", b"ab\ncd\n");
    let navigator = harness.navigator.clone();
    let recorder = harness.ui.record::<Navigator, NavigatorEvent>(&navigator);
    harness.ui.focus_part();
    harness.ui.keys("right");
    assert_eq!(selections(&recorder), Vec::new(), "a move within line 1");
    harness.ui.keys("down");
    let Some(text) = harness.frame().text().cloned() else {
        panic!("no text");
    };
    let revision = harness.frame().revision();
    let reported = selections(&recorder);
    assert_eq!(reported.len(), 1, "a move to line 2");
    assert_eq!(reported[0].document, harness.id);
    assert_eq!(reported[0].line, line_id(&text, 2));
    assert_eq!(reported[0].range, Some(ByteRange { start: 4, end: 4 }));
    assert_eq!(Some(reported[0].revision), revision);
    let tag = reported[0].by;
    harness.ui.keys("right");
    assert_eq!(selections(&recorder), Vec::new(), "a move within line 2");
    harness.ui.keys("up");
    let reported = selections(&recorder);
    assert_eq!(reported.len(), 1, "a move back to line 1");
    assert_eq!(reported[0].line, line_id(&text, 1));
    assert_eq!(reported[0].by, tag);
    // A tag handed out after the view's is not the view's.
    let fresh = harness
        .ui
        .cx
        .update(|_, cx| navigator.update(cx, |navigator, _| navigator.new_tag()));
    assert_ne!(fresh, tag);
    // A second view of the same document reports with a tag of its own.
    let services = SourceServices::new(harness.documents.clone(), navigator.clone());
    let id = harness.id;
    let appearance = harness.ui.appearance.clone();
    let second = harness
        .ui
        .cx
        .update(|window, cx| cx.new(|cx| SourceView::new(services, id, appearance, 3, window, cx)));
    let target = NavTarget::Line(line_id(&text, 2));
    let moved = harness
        .ui
        .cx
        .update(|window, cx| second.update(cx, |view, cx| view.reveal(&target, window, cx)));
    assert_eq!(moved, Ok(()));
    let reported = selections(&recorder);
    assert_eq!(reported.len(), 1, "the second view's move");
    assert_ne!(reported[0].by, tag);
    assert_ne!(reported[0].by, fresh);
    harness.finish();
}

/// Catches a line move applied as a replacement text (the moved line gets a new id): after
/// `alt-down` and `alt-up` every line keeps its id, and the bytes are the moved lines.
#[gpui::test]
fn a_moved_line_keeps_its_id(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-caret-move", b"a\nb\nc\n");
    let ids = |harness: &mut SourceHarness| -> Vec<hbs_text::LineId> {
        match harness.frame().text() {
            Some(text) => text.lines().iter().map(|line| line.id).collect(),
            None => panic!("no text"),
        }
    };
    let before = ids(&mut harness);
    harness.ui.focus_part();
    harness.ui.keys("alt-down");
    assert_eq!(harness.snapshot().text.as_str(), "b\na\nc\n");
    assert_eq!(ids(&mut harness), vec![before[1], before[0], before[2]]);
    harness.ui.keys("down");
    harness.ui.keys("alt-up");
    assert_eq!(harness.snapshot().text.as_str(), "b\nc\na\n");
    assert_eq!(ids(&mut harness), vec![before[1], before[2], before[0]]);
    assert_eq!(harness.save(), b"b\nc\na\n");
    harness.finish();
}
