//! The document editor: frame records, `editor_cases()`, the one input core, the key tables
//! (S1-CG plan 1.3; package S1-G1a).
//!
//! At contract time this module holds one test per function the skeleton answers with the
//! stage stub (plan 4.3). Package S1-G1a replaces them with the tests of plan 1.3.

use crate::support::Harness;
use gpui::{EntityInputHandler, Focusable, TestAppContext, prelude::*};
use hbs_ui::{
    editor::{
        DocumentEditor, EditKind, EditorAction, EditorError, EditorEvent, EditorFrame,
        EditorOptions, FindMatches, FindRequest, LineBreak, Motion, Selection, SourceChange,
    },
    fixtures::text::{PlainText, RecordingHost},
};
use std::rc::Rc;

fn stub(cx: &mut TestAppContext) -> (Harness<DocumentEditor>, Rc<RecordingHost>) {
    let host = Rc::new(RecordingHost::new(PlainText::new(
        false,
        &[("ab", "\n"), ("cd", "")],
    )));
    let shown = host.clone();
    let mut harness = Harness::new(cx, &[], move |appearance, window, cx| {
        let options = EditorOptions::new(4, Some("#".into()), LineBreak::Lf).unwrap();
        let source = shown.source();
        cx.new(|cx| DocumentEditor::new(appearance, options, source, shown, 1, window, cx))
    });
    let focus = harness.read(|editor, cx| editor.focus_handle(cx));
    harness.focus(&focus);
    (harness, host)
}

fn assert_unchanged(harness: &mut Harness<DocumentEditor>, host: &RecordingHost) {
    harness.read(|editor, _| {
        assert_eq!(editor.generation(), 0);
        assert_eq!(editor.selection(), Selection::caret(0));
        assert_eq!(editor.composition(), None);
        assert_eq!(editor.frame(), &EditorFrame::default());
    });
    assert!(host.requests().is_empty());
}

#[gpui::test]
fn set_source_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let next = Rc::new(PlainText::new(false, &[("x", "")]));
    let result = harness
        .update(|editor, window, cx| editor.set_source(next, SourceChange::Reset, window, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_eq!(EditorError::NotInThisStage.to_string(), "이 단계에 없음");
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn set_selection_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let result =
        harness.update(|editor, window, cx| editor.set_selection(Selection::caret(1), window, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn reveal_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let result = harness.update(|editor, window, cx| editor.reveal(0..1, window, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn perform_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    for action in [
        EditorAction::Move(Motion::Right),
        EditorAction::DeleteForward,
        EditorAction::Undo,
    ] {
        let result = harness.update(|editor, window, cx| editor.perform(action, window, cx));
        assert_eq!(result, Err(EditorError::NotInThisStage), "{action:?}");
    }
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn edit_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let result = harness.update(|editor, window, cx| {
        editor.edit(0, Vec::new(), EditKind::Program, None, window, cx)
    });
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn commit_composition_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let result = harness.update(|editor, window, cx| editor.commit_composition(window, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn set_find_matches_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let request = FindRequest {
        generation: 0,
        query: "ab".into(),
        case_sensitive: false,
    };
    let matches = FindMatches {
        ranges: std::iter::once(0..2).collect(),
        complete: true,
    };
    let result = harness.update(|editor, _, cx| editor.set_find_matches(&request, matches, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn the_input_handler_rejects_text_with_the_stage_stub(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    let editor = harness.part.clone();
    let events = harness.record::<DocumentEditor, EditorEvent>(&editor);
    harness.commit(&editor, None, "x");
    harness.mark(&editor, None, "ㅎ", Some(1..1));
    harness.unmark(&editor);
    harness.draw();
    assert_eq!(
        events.take(),
        [
            EditorEvent::Rejected(EditorError::NotInThisStage),
            EditorEvent::Rejected(EditorError::NotInThisStage),
        ]
    );
    let answers = harness.update(|editor, window, cx| {
        let mut adjusted = None;
        (
            editor.text_for_range(0..1, &mut adjusted, window, cx),
            editor.selected_text_range(false, window, cx),
            editor.marked_text_range(window, cx),
            editor.character_index_for_point(gpui::point(gpui::px(1.), gpui::px(1.)), window, cx),
        )
    });
    assert_eq!(answers.0, None);
    assert!(answers.1.is_none());
    assert_eq!(answers.2, None);
    assert_eq!(answers.3, None);
    assert_unchanged(&mut harness, &host);
}

#[gpui::test]
fn the_skeleton_draws_without_recording_a_frame(cx: &mut TestAppContext) {
    let (mut harness, host) = stub(cx);
    harness.fonts(24, 24);
    harness.key("right");
    assert_unchanged(&mut harness, &host);
}
