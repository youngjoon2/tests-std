use super::{only, open, publish, wait};
use gpui::TestAppContext;
use hbs_view_steps::MoveDirection;
use hbs_workspace::DocumentEvent;
use std::cell::RefCell;
use std::rc::Rc;

/// C5: catches whole-document rewriting, lost BOM/CRLF/comments, double edits and split undo.
#[gpui::test]
fn both_directions_preserve_bytes_save_and_one_undo(cx: &mut TestAppContext) {
    let original = "\u{feff}test 한글\r\n  wait 1 s # first\r\n  wait 2 s # second\r\n";
    let swapped = "\u{feff}test 한글\r\n  wait 2 s # second\r\n  wait 1 s # first\r\n";
    for (line_index, direction) in [(1, MoveDirection::Down), (2, MoveDirection::Up)] {
        let mut harness = open(cx, original.as_bytes());
        let before = harness.snapshot();
        publish(
            &mut harness,
            only(vec![
                wait(&before.text.lines()[1], 1_000_000_000),
                wait(&before.text.lines()[2], 2_000_000_000),
            ]),
        );
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        let documents = harness.services.documents.clone();
        let subscription = harness.cx.update(|_, cx| {
            cx.subscribe(&documents, move |_, event: &DocumentEvent, _| {
                if let DocumentEvent::Changed { snapshot, .. } = event {
                    sink.borrow_mut().push(snapshot.clone());
                }
            })
        });
        assert!(
            harness
                .update(|view, window, cx| view.move_card(
                    before.text.lines()[line_index].id,
                    direction,
                    window,
                    cx
                ))
                .is_ok()
        );
        harness.draw();
        assert_eq!(harness.snapshot().text.as_bytes(), swapped.as_bytes());
        assert_eq!(events.borrow().len(), 1);
        let id = harness.id;
        assert!(
            harness
                .cx
                .update(|_, cx| documents.update(cx, |documents, cx| documents.save(id, cx)))
                .is_ok()
        );
        harness.draw();
        assert_eq!(std::fs::read(&harness.path).unwrap(), swapped.as_bytes());
        assert!(
            harness
                .cx
                .update(|_, cx| documents.update(cx, |documents, cx| documents.undo(id, cx)))
                .is_ok()
        );
        assert_eq!(harness.snapshot().text.as_bytes(), original.as_bytes());
        drop(subscription);
        harness.finish();
    }
}

/// C6/C7: catches replacing the old line identities with the moved body's new identities.
#[gpui::test]
fn leaving_a_loop_reports_reparented_comment_and_reindented_old_lines(cx: &mut TestAppContext) {
    use hbs_plan::{Count, ProjectedKind};
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n  # remains\n    step Check\n      wait 2 s\n  wait 3 s\n";
    let expected = "test Sweep\n  repeat 2\n    wait 1 s\n  # remains\n  wait 3 s\n  step Check\n    wait 2 s\n";
    let mut harness = open(cx, original.as_bytes());
    let before = harness.snapshot();
    let lines = before.text.lines();
    let mut step = wait(&lines[4], 0);
    step.kind = ProjectedKind::Step {
        title: Some("Check".into()),
        parts: vec![wait(&lines[5], 2_000_000_000)],
    };
    let mut repeated = wait(&lines[1], 0);
    repeated.kind = ProjectedKind::Repeat {
        count: Count::Known(2),
        parts: vec![wait(&lines[2], 1_000_000_000), step],
    };
    publish(
        &mut harness,
        only(vec![repeated, wait(&lines[6], 3_000_000_000)]),
    );
    assert!(
        harness
            .update(|view, window, cx| view.move_card(lines[4].id, MoveDirection::Down, window, cx))
            .is_ok()
    );
    // Paint the edit before its resulting analysis replaces the cards and clears the notice.
    while harness.snapshot().revision == before.revision {
        assert!(
            harness.cx.dispatcher.tick(false),
            "card move never edited the document"
        );
    }
    harness.cx.update(|window, cx| window.draw(cx).clear(cx));
    let moved = harness.snapshot();
    assert_eq!(moved.text.as_bytes(), expected.as_bytes());
    let frame = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.reparented.as_ref(), &[lines[3].id]);
    assert_eq!(frame.reindented.as_ref(), &[lines[4].id, lines[5].id]);
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 1줄")
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:info.svg:들여쓰기만 바뀜: 2줄")
            .is_some()
    );
    harness.draw();
    let analyzed = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(analyzed.key.map(|key| key.revision), Some(moved.revision));
    assert!(analyzed.reparented.is_empty() && analyzed.reindented.is_empty());
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 1줄")
            .is_none()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:info.svg:들여쓰기만 바뀜: 2줄")
            .is_none()
    );
    let documents = harness.services.documents.clone();
    let id = harness.id;
    assert!(
        documents
            .update(&mut harness.cx, |documents, cx| documents.save(id, cx))
            .is_ok()
    );
    harness.draw();
    assert_eq!(std::fs::read(&harness.path).unwrap(), expected.as_bytes());
    assert!(
        documents
            .update(&mut harness.cx, |documents, cx| documents.undo(id, cx))
            .is_ok()
    );
    assert_eq!(harness.snapshot().text.as_bytes(), original.as_bytes());
    harness.draw();
    let frame = harness.frame(|v, cx| v.frame(cx));
    assert!(frame.reparented.is_empty() && frame.reindented.is_empty());
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 1줄")
            .is_none()
    );
    harness.finish();
}

#[gpui::test]
fn keyboard_card_selection_and_move_button_apply_one_reversible_edit(cx: &mut TestAppContext) {
    use gpui::Focusable;
    let mut h = open(cx, b"test Keys\n  wait 1 s\n  wait 2 s\n");
    let before = h.snapshot();
    publish(
        &mut h,
        only(vec![
            wait(&before.text.lines()[1], 1_000_000_000),
            wait(&before.text.lines()[2], 2_000_000_000),
        ]),
    );
    h.update(|v, w, cx| w.focus(&v.focus_handle(cx), cx));
    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let received = opened.clone();
    let _subscription = h.cx.update(|_, cx| {
        cx.subscribe(&h.view, move |_, event: &hbs_view_steps::AuthorCard, _| {
            received.borrow_mut().push(event.0)
        })
    });
    h.cx.simulate_keystrokes("home down tab enter");
    assert_eq!(&*opened.borrow(), &[Some(before.text.lines()[2].id)]);
    assert_eq!(h.snapshot().text.as_bytes(), before.text.as_bytes());
    h.cx.simulate_keystrokes("tab enter");
    h.draw();
    assert_eq!(
        h.snapshot().text.as_bytes(),
        b"test Keys\n  wait 2 s\n  wait 1 s\n"
    );
    let doc = h.services.documents.clone();
    let id = h.id;
    doc.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
    assert_eq!(h.snapshot().text.as_bytes(), before.text.as_bytes());
    h.finish();
}
