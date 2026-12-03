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

/// The hand projection of `test Sweep`: the step `Check` (line 5) in the `repeat 2` of line 2,
/// after its `wait 1 s` (line 3), and `after` (the line index of a wait) after the loop.
pub(super) fn sweep(lines: &[hbs_text::Line], after: usize) -> hbs_plan::Projection {
    use hbs_plan::{Count, ProjectedKind};
    let mut step = wait(&lines[4], 0);
    step.kind = ProjectedKind::Step {
        title: Some("Check".into()),
        slot: None,
        parts: vec![wait(&lines[5], 2_000_000_000)],
    };
    let mut repeated = wait(&lines[1], 0);
    repeated.kind = ProjectedKind::Repeat {
        count: Count::Known(2),
        parts: vec![wait(&lines[2], 1_000_000_000), step],
    };
    only(vec![repeated, wait(&lines[after], 3_000_000_000)])
}

/// The kinds of the diagnostics of the published script.
fn kinds(analysis: &hbs_workspace::DocumentAnalysis) -> Vec<&'static str> {
    match &analysis.script {
        Some(script) => script.diagnostics.iter().map(|d| d.kind.0).collect(),
        None => panic!("publish gives a script"),
    }
}

/// C6/C7: catches replacing the old line identities with the moved body's new identities.
///
/// D-6 (FR-FNA-12): a comment less deep than the step, between the loop and the step, stands
/// for a line that closed the loop, so the step under it is `orphan-indent` and does not move
/// (the next test). A move then changes the owner of a comment only next to a line that is not
/// typed, whose leading whitespace a comment can share (none in a document without errors).
/// Here a comment indented by two tabs (two units: it closes the `wait 1 s` and not the loop)
/// comes to stand over the tab line `\t\twait 3 s` (`tab-in-indent`, under the loop) when the
/// step leaves from between them.
#[gpui::test]
fn leaving_a_loop_reports_reparented_comment_and_reindented_old_lines(cx: &mut TestAppContext) {
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n    step Check\n      wait 2 s\n\t\twait 3 s\n  wait 4 s\n";
    let expected = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n\t\twait 3 s\n  wait 4 s\n  step Check\n    wait 2 s\n";
    let mut harness = open(cx, original.as_bytes());
    let before = harness.snapshot();
    let lines = before.text.lines();
    let analysis = publish(&mut harness, sweep(lines, 7));
    assert_eq!(kinds(&analysis), ["tab-in-indent"]);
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
    // Where the reported lines stand in the moved text (FR-ALL-20, FR-GAP-20 (2)): the comment
    // stayed on line 4; the step's two lines moved to lines 7 and 8. Before FX-UI1b only their
    // counts were shown.
    assert_eq!(frame.reparented_lines.as_ref(), &[4]);
    assert_eq!(frame.reindented_lines.as_ref(), &[7, 8]);
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 4줄")
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:info.svg:들여쓰기만 바뀜: 7줄, 8줄")
            .is_some()
    );
    // The analysis of the moved text keeps the report (FX-LANE): it belongs to that text, and
    // its lines stay reachable until the next edit (the undo below).
    harness.draw();
    let analyzed = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(analyzed.key.map(|key| key.revision), Some(moved.revision));
    assert_eq!(analyzed.reparented.as_ref(), &[lines[3].id]);
    assert_eq!(analyzed.reindented.as_ref(), &[lines[4].id, lines[5].id]);
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 4줄")
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:info.svg:들여쓰기만 바뀜: 7줄, 8줄")
            .is_some()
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
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 4줄")
            .is_none()
    );
    harness.finish();
}

/// D-6 (FR-FNA-12): the input this file moved before D-6, the comment at the loop's own
/// indentation between the loop and the step. The comment stands for a line that closed the
/// loop, so the step lost its parent: it is `orphan-indent`, joins no block, and the structural
/// editor refuses to move it (`BrokenContext`), though the cards (the hand projection of the
/// reading before D-6) still show it in the loop. Catches a move that follows the cards or the
/// reading before D-6: it would rewrite the document out of the loop and report the comment as
/// reparented.
#[gpui::test]
fn a_step_under_a_comment_less_deep_than_it_has_no_loop_to_leave(cx: &mut TestAppContext) {
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n  # remains\n    step Check\n      wait 2 s\n  wait 3 s\n";
    let refusal = "쓸 수 없음(구조 편집 · 주변 구조에 문제가 있음)";
    let mut harness = open(cx, original.as_bytes());
    let before = harness.snapshot();
    let lines = before.text.lines();
    let analysis = publish(&mut harness, sweep(lines, 6));
    assert_eq!(kinds(&analysis), ["orphan-indent"]);
    assert!(
        harness
            .update(|view, window, cx| view.move_card(lines[4].id, MoveDirection::Down, window, cx))
            .is_ok()
    );
    harness.draw();
    assert_eq!(harness.snapshot(), before);
    let frame = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.message.as_deref(), Some(refusal));
    assert!(frame.reparented.is_empty() && frame.reindented.is_empty());
    assert!(
        harness
            .cx
            .debug_bounds(
                "status:triangle-alert.svg:쓸 수 없음(구조 편집 · 주변 구조에 문제가 있음)"
            )
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:소속 바뀜: 4줄")
            .is_none()
    );
    let documents = harness.services.documents.clone();
    let id = harness.id;
    assert!(matches!(
        documents.update(&mut harness.cx, |documents, cx| documents.undo(id, cx)),
        Err(hbs_workspace::EditFailure::NothingToUndo)
    ));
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
