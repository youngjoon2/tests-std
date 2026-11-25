//! The edit path (`hbs_view_source.md` 3.2, 3.6; the case list of 8, "편집의 길"): `perform`,
//! one history step for a typed run, a refusal of the service, nothing to undo.

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::{EditorAction, Selection};
use hbs_view_source::SourceNotice;
use hbs_workspace::fixtures::DOC_CRLF_BOM;
use hbs_workspace::{EditMerge, NavTarget};

use super::{held_by_service, keys, notices, open_focused, record_view, shown};
use crate::support::SourceHarness;

/// The old stage-stub test of row c1, rewritten for the bodies: `perform` and `reveal` act on
/// the widget, and the frame records the text and revision of the service.
#[gpui::test]
fn perform_and_reveal_act_on_the_widget_over_the_service_text(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-part1-perform", DOC_CRLF_BOM);
    let performed = harness
        .ui
        .update(|view, window, cx| view.perform(EditorAction::SelectAll, window, cx));
    assert_eq!(performed, Ok(()));
    // The whole text after the byte order mark, forward (`hbs_ui.md` 46.7).
    assert_eq!(
        harness.frame().selection(),
        Selection {
            anchor: 3,
            head: DOC_CRLF_BOM.len()
        }
    );
    let revealed = harness
        .ui
        .update(|view, window, cx| view.reveal(&NavTarget::Start, window, cx));
    assert_eq!(revealed, Ok(()));
    assert_eq!(harness.frame().selection(), Selection::caret(3));
    let revision = harness.snapshot().revision;
    assert_eq!(harness.frame().revision(), Some(revision));
    assert_eq!(shown(&mut harness).as_deref(), Some(DOC_CRLF_BOM));
    harness.finish();
}

#[gpui::test]
fn characters_typed_in_a_row_are_one_history_step(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-run", b"a\n");
    keys(&mut harness, "end");
    harness.ui.type_text("bcd");
    assert_eq!(held_by_service(&mut harness), b"abcd\n");
    keys(&mut harness, "ctrl-z");
    // One undo takes the whole run back and leaves nothing to undo.
    assert_eq!(held_by_service(&mut harness), b"a\n");
    assert!(!harness.snapshot().can_undo);
    assert_eq!(harness.save(), b"a\n");
    harness.finish();
}

/// A request made for a revision the service has left (an edit elsewhere came first in the
/// same update) is refused by the service: the widget keeps its text and selection and the
/// view reports `Rejected(Refused)`, without the service's reason.
#[gpui::test]
fn an_edit_the_service_refuses_is_a_notice_and_changes_nothing(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-refused", b"a\nb\n");
    let recorder = record_view(&mut harness);
    let documents = harness.documents.clone();
    let view = harness.ui.part.clone();
    let id = harness.id;
    let base = harness.snapshot().revision;
    let performed = harness.ui.cx.update(|window, cx| {
        let outside = documents.update(cx, |documents, cx| {
            let patch = Patch {
                range: ByteRange { start: 4, end: 4 },
                text: "c\n".to_owned(),
            };
            documents.edit(id, base, &[patch], EditMerge::NewStep, cx)
        });
        assert!(outside.is_ok(), "the edit from outside: {outside:?}");
        view.update(cx, |view, cx| {
            view.perform(EditorAction::InsertLineBreak, window, cx)
        })
    });
    assert_eq!(performed, Ok(()));
    harness.ui.draw();
    // The service's reason goes with the refusal (FR-UXA-34): the text changed meanwhile.
    assert!(
        matches!(
            notices(&recorder).as_slice(),
            [SourceNotice::EditRefused(
                hbs_workspace::EditFailure::StaleBase { .. }
            )]
        ),
        "{:?}",
        notices(&recorder)
    );
    // The line break did not go in; the change made elsewhere reached the widget after it.
    assert_eq!(harness.frame().selection(), Selection::caret(0));
    assert_eq!(shown(&mut harness).as_deref(), Some(&b"a\nb\nc\n"[..]));
    assert_eq!(harness.save(), b"a\nb\nc\n");
    harness.finish();
}

#[gpui::test]
fn undo_and_redo_with_nothing_to_step_to_change_nothing(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-nothing", b"a\n");
    let recorder = record_view(&mut harness);
    let before = harness.frame();
    keys(&mut harness, "ctrl-z ctrl-y ctrl-shift-z");
    let after = harness.frame();
    let notices = notices(&recorder);
    assert!(notices.is_empty(), "notices: {notices:?}");
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.generation(), before.generation());
    assert_eq!(after.selection(), before.selection());
    assert_eq!(harness.save(), b"a\n");
    harness.finish();
}
