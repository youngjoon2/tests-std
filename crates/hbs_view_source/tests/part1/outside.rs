//! Changes made elsewhere and the order of what the widget shows (`hbs_view_source.md` 3.2
//! item 5, 3.3; the case list of 8, "밖에서 온 변경").

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::{EditorAction, FindStatus, Selection};
use hbs_view_source::{SourceNotice, SourceViewError};
use hbs_workspace::{EditMerge, NavTarget};

use super::{held_by_service, keys, notices, open_focused, paint_now, record_view, shown};

fn patch(start: usize, end: usize, text: &str) -> Patch {
    Patch {
        range: ByteRange { start, end },
        text: text.to_owned(),
    }
}

/// `Documents::edit` from elsewhere reaches the widget as `Replaced` (`hbs_ui.md` 46.9): a
/// caret before the change stays, one after it moves by the change, one inside it goes to the
/// end of the new bytes. The frame records the service's revision and text.
#[gpui::test]
fn a_change_made_elsewhere_reaches_the_widget_and_keeps_the_caret(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-outside", b"abc\ndef\n");
    keys(&mut harness, "down right");
    assert_eq!(harness.frame().selection(), Selection::caret(5));
    let generation = harness.frame().generation();
    let steps: [(Patch, &[u8], usize); 3] = [
        // Before the caret: "XY" in front of `b`; the caret moves by two.
        (patch(1, 1, "XY"), b"aXYbc\ndef\n", 7),
        // After the caret: `f` becomes `g`; the caret stays.
        (patch(8, 9, "g"), b"aXYbc\ndeg\n", 7),
        // Around the caret: `de` becomes `QRS`; the caret goes to the end of `QRS`.
        (patch(6, 8, "QRS"), b"aXYbc\nQRSg\n", 9),
    ];
    for (index, (change, bytes, caret)) in steps.into_iter().enumerate() {
        let snapshot = harness.edit_outside(&[change]);
        harness.ui.draw();
        let frame = harness.frame();
        assert_eq!(frame.revision(), Some(snapshot.revision), "step {index}");
        assert_eq!(
            frame.text().map(|text| text.as_bytes()),
            Some(bytes),
            "step {index}"
        );
        assert_eq!(frame.selection(), Selection::caret(caret), "step {index}");
        assert_eq!(
            frame.generation(),
            generation + index as u64 + 1,
            "step {index}"
        );
    }
    assert_eq!(harness.save(), b"aXYbc\nQRSg\n");
    harness.finish();
}

/// A typed character is in the widget's source when the key returns: before the frame, and
/// before the background search that the change asked for has answered (R3).
#[gpui::test]
fn typed_text_is_in_the_widget_before_any_background_result(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-first", b"ab\n");
    // The find bar opens with the word at the caret; `tab` gives focus back to the text and
    // leaves the bar open, so every change asks for a search.
    keys(&mut harness, "ctrl-f tab");
    assert!(matches!(
        harness.frame().editor().find_status,
        FindStatus::Matches { total: 1, .. }
    ));
    harness.ui.press("x");
    assert_eq!(shown(&mut harness).as_deref(), Some(&b"xab\n"[..]));
    paint_now(&mut harness);
    assert_eq!(harness.frame().editor().find_status, FindStatus::Searching);
    harness.ui.draw();
    assert!(matches!(
        harness.frame().editor().find_status,
        FindStatus::Matches { total: 1, .. }
    ));
    assert_eq!(harness.save(), b"xab\n");
    harness.finish();
}

/// A change made elsewhere that is still on its way when a step of the view goes past it (an
/// undo that takes that very change back, in the same update) is not given to the widget
/// again: the widget keeps showing what the service holds.
#[gpui::test]
fn a_change_a_later_step_went_past_is_not_shown_again(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-passed", b"a\n");
    let generation = harness.frame().generation();
    let documents = harness.documents.clone();
    let view = harness.ui.part.clone();
    let id = harness.id;
    let base = harness.snapshot().revision;
    let undone = harness.ui.cx.update(|window, cx| {
        let outside = documents.update(cx, |documents, cx| {
            documents.edit(id, base, &[patch(1, 1, "b")], EditMerge::NewStep, cx)
        });
        assert!(outside.is_ok(), "the edit from outside: {outside:?}");
        view.update(cx, |view, cx| view.perform(EditorAction::Undo, window, cx))
    });
    assert_eq!(undone, Ok(()));
    harness.ui.draw();
    let service = held_by_service(&mut harness);
    assert_eq!(service, b"a\n");
    assert_eq!(shown(&mut harness), Some(service));
    let revision = harness.snapshot().revision;
    let frame = harness.frame();
    assert_eq!(frame.revision(), Some(revision));
    // The widget took one source, the undo's, and its caret is where the undo put it: at
    // the end of the changed range (`hbs_ui.md` 46.7), not at the start of a text given anew.
    assert_eq!(frame.generation(), generation + 1);
    assert_eq!(frame.selection(), Selection::caret(1));
    assert_eq!(harness.save(), b"a\n");
    harness.finish();
}

/// After `Closed` the view keeps its last text and refuses every edit; `perform` and `reveal`
/// answer `UnknownDocument` (3.3 item 5).
#[gpui::test]
fn after_the_document_closes_the_view_keeps_its_text_and_refuses_edits(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-closed", b"a\n");
    let recorder = record_view(&mut harness);
    let revision = harness.snapshot().revision;
    let id = harness.id;
    let closed = harness.documents(|documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    harness.ui.draw();
    let performed = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::SelectAll, window, cx));
    assert_eq!(performed, Err(SourceViewError::UnknownDocument));
    let revealed = harness
        .ui
        .update(|view, window, cx| view.reveal(&NavTarget::Start, window, cx));
    assert_eq!(revealed, Err(SourceViewError::UnknownDocument));
    harness.ui.type_text("x");
    // The service's reason goes with the refusal (FR-UXA-34): the document is closed.
    assert_eq!(
        notices(&recorder),
        [SourceNotice::EditRefused(
            hbs_workspace::EditFailure::UnknownDocument
        )]
    );
    assert_eq!(shown(&mut harness).as_deref(), Some(&b"a\n"[..]));
    assert_eq!(harness.frame().revision(), Some(revision));
    assert_eq!(harness.file_bytes(), b"a\n");
    harness.finish();
}
