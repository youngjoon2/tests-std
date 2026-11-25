//! Notices and the errors of `perform` (`hbs_view_source.md` 3.5, 3.6, 3.1 item 2; the case
//! list of 8, "알림과 `perform`").

use gpui::{AppContext, TestAppContext};
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::{EditorAction, EditorError};
use hbs_view_source::{SourceNotice, SourceServices, SourceView, SourceViewError};
use hbs_workspace::{EditMerge, NavTarget};

use super::{keys, notices, open_focused, record_view};

/// The widget's refusals reach the view's listener as notices, in the order they came: a key
/// that copies a selection with U+0000 (`ClipboardNul`), then an edit the service refused
/// (`Refused`).
#[gpui::test]
fn the_widget_refusals_are_notices_in_their_order(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-order", "a\u{0}b\n".as_bytes());
    let recorder = record_view(&mut harness);
    keys(&mut harness, "ctrl-a ctrl-c");
    let documents = harness.documents.clone();
    let view = harness.ui.part.clone();
    let id = harness.id;
    let base = harness.snapshot().revision;
    harness.ui.cx.update(|window, cx| {
        let outside = documents.update(cx, |documents, cx| {
            let patch = Patch {
                range: ByteRange { start: 4, end: 4 },
                text: "c".to_owned(),
            };
            documents.edit(id, base, &[patch], EditMerge::NewStep, cx)
        });
        assert!(outside.is_ok(), "the edit from outside: {outside:?}");
        let performed = view.update(cx, |view, cx| {
            view.perform(EditorAction::DeleteForward, window, cx)
        });
        assert_eq!(performed, Ok(()));
    });
    harness.ui.draw();
    // The service's refusal carries its reason (FR-UXA-34).
    assert!(
        matches!(
            notices(&recorder).as_slice(),
            [
                SourceNotice::Rejected(EditorError::ClipboardNul),
                SourceNotice::EditRefused(hbs_workspace::EditFailure::StaleBase { .. }),
            ]
        ),
        "{:?}",
        notices(&recorder)
    );
    assert_eq!(harness.ui.clipboard(), None);
    assert_eq!(harness.save(), "a\u{0}b\nc".as_bytes());
    harness.finish();
}

/// What the widget refuses to a call comes back from `perform` as `Editor(e)` and is not also
/// a notice (`hbs_ui.md` 46.3).
#[gpui::test]
fn perform_returns_what_the_widget_refuses(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-error", "a\u{0}b\n".as_bytes());
    let recorder = record_view(&mut harness);
    let selected = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::SelectAll, window, cx));
    assert_eq!(selected, Ok(()));
    let copied = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::Copy, window, cx));
    assert_eq!(
        copied,
        Err(SourceViewError::Editor(EditorError::ClipboardNul))
    );
    harness.ui.draw();
    let notices = notices(&recorder);
    assert!(notices.is_empty(), "notices: {notices:?}");
    assert_eq!(harness.ui.clipboard(), None);
    harness.finish();
}

/// A view built for a document the service does not hold (closed before the view was made)
/// shows no text, and `perform` and `reveal` answer `UnknownDocument` (3.1 item 2).
#[gpui::test]
fn a_view_of_a_document_the_service_does_not_hold(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-unknown", b"a\n");
    let id = harness.id;
    let closed = harness.documents(|documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    let services = SourceServices::new(harness.documents.clone(), harness.navigator.clone());
    let appearance = harness.ui.appearance.clone();
    let view = harness
        .ui
        .cx
        .update(|window, cx| cx.new(|cx| SourceView::new(services, id, appearance, 1, window, cx)));
    let frame = harness.ui.cx.update(|_, cx| view.read(cx).frame(cx));
    assert_eq!(frame.document(), id);
    assert_eq!(frame.revision(), None);
    assert_eq!(frame.text(), None);
    let (performed, revealed) = harness.ui.cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            (
                view.perform(EditorAction::SelectAll, window, cx),
                view.reveal(&NavTarget::Start, window, cx),
            )
        })
    });
    assert_eq!(performed, Err(SourceViewError::UnknownDocument));
    assert_eq!(revealed, Err(SourceViewError::UnknownDocument));
    harness.finish();
}
