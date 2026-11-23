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
    harness.ui.draw();
    assert_eq!(harness.frame().followed_line(), Some(line));
    assert_eq!(
        harness.frame().selection().head,
        snapshot.text.lines()[1].content.start
    );
    assert!(!harness.ui.part_focused());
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

#[gpui::test]
fn own_tag_other_document_and_a_vanished_line_leave_the_editor_in_place(cx: &mut TestAppContext) {
    use hbs_text::{ByteRange, Patch};
    use hbs_workspace::SelectionSnapshot;
    let mut h = SourceHarness::open(
        cx,
        "follow-rejections",
        b"test First\n  wait 1 s\n  wait 2 s\n  wait 3 s\n",
    );
    let snap = h.snapshot();
    let other_path = h.path.with_file_name("neighbor.hbt");
    std::fs::write(&other_path, b"test Neighbor\n").unwrap_or_else(|e| panic!("{e}"));
    h.documents(|d, cx| d.open(&other_path, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.ui.park();
    let doc = h.id;
    let neighbor = h
        .documents(|d, _| d.ids().into_iter().find(|id| *id != doc))
        .unwrap_or_else(|| panic!("neighbor"));
    h.ui.focus_part();
    h.ui.keys("down");
    h.ui.draw();
    let nav = h.navigator.clone();
    let own = h.ui.cx.update(|_, cx| {
        nav.read(cx)
            .selection()
            .unwrap_or_else(|| panic!("source selection"))
            .by
    });
    let target = snap.text.lines()[1].id;
    let outside = h.select_from_other_view(target);
    h.ui.draw();
    assert_eq!(h.frame().followed_line(), Some(target));
    let gone = snap.text.lines()[3].id;
    let current = h.edit_outside(&[Patch {
        range: ByteRange {
            start: snap.text.lines()[2].content.end,
            end: snap.text.as_bytes().len(),
        },
        text: String::new(),
    }]);
    h.ui.draw();
    assert!(current.text.line(gone).is_none());
    let before = h.frame().selection();
    for (document, by, line) in [
        (doc, own, snap.text.lines()[0].id),
        (neighbor, outside, snap.text.lines()[0].id),
        (doc, outside, gone),
    ] {
        h.ui.cx.update(|_, cx| {
            nav.update(cx, |n, cx| {
                n.select(
                    SelectionSnapshot {
                        document,
                        by,
                        line,
                        revision: snap.revision,
                        range: None,
                    },
                    cx,
                )
            })
        });
        h.ui.draw();
        assert_eq!(h.frame().followed_line(), Some(target));
        assert_eq!(h.frame().selection(), before);
    }
    // A retained line follows its current position, even with an obsolete byte range.
    let third = current.text.lines()[2].id;
    h.ui.cx.update(|_, cx| {
        nav.update(cx, |n, cx| {
            n.select(
                SelectionSnapshot {
                    document: doc,
                    by: outside,
                    line: third,
                    revision: snap.revision,
                    range: Some(ByteRange { start: 0, end: 0 }),
                },
                cx,
            )
        })
    });
    h.ui.draw();
    assert_eq!(h.frame().followed_line(), Some(third));
    assert_eq!(
        h.frame().selection().head,
        current.text.lines()[2].content.start
    );
    h.finish();
}
