//! The cases package S2-G2 could not write (S2-CG decisions 15; `hbs_view_source.md` 3.3
//! item 3, 3.7 item 7, 8 and 9.11 "넘어온 사례"): the two branches of a reload, a composition
//! started over a selection of several lines, and a reveal while composing.

use std::fs;

use gpui::{EntityInputHandler, TestAppContext};
use hbs_text::ByteRange;
use hbs_ui::InputError;
use hbs_ui::editor::{EditorError, Selection};
use hbs_view_source::{SourceView, SourceViewError, SourceViewEvent};
use hbs_workspace::{DocumentEvent, Documents, NavTarget};

use crate::support::SourceHarness;

/// Writes `bytes` over the document's file and reloads it; runs the pending work until the
/// reload ended with `Reloaded`.
fn reload(harness: &mut SourceHarness, bytes: &[u8]) {
    if let Err(error) = fs::write(&harness.path, bytes) {
        panic!("writing {} failed: {error}", harness.path.display());
    }
    let documents = harness.documents.clone();
    let recorder = harness.ui.record::<Documents, DocumentEvent>(&documents);
    let id = harness.id;
    let started = harness.documents(|documents, cx| documents.reload(id, cx));
    assert!(started.is_ok(), "{started:?}");
    harness.ui.draw();
    assert!(
        recorder
            .take()
            .iter()
            .any(|event| matches!(event, DocumentEvent::Reloaded { id: i } if *i == id)),
        "the reload did not end"
    );
}

/// Puts the caret (or a forward selection) of the view at `range`.
fn select(harness: &mut SourceHarness, start: usize, end: usize) {
    let target = NavTarget::Range {
        range: ByteRange { start, end },
        revision: None,
    };
    let answer = harness
        .ui
        .update(|view, window, cx| view.reveal(&target, window, cx));
    assert_eq!(answer, Ok(()));
}

/// Catches a reload that throws the caret away though the text around it stayed (a reload
/// always taken as another text): a reload that changes one line is a `Replaced` change, and
/// the caret before it stays where it was.
#[gpui::test]
fn a_reload_of_part_of_the_text_keeps_the_caret(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-carried-reload-part", b"a\nb\nc\n");
    select(&mut harness, 1, 1);
    let generation = harness.frame().generation();
    reload(&mut harness, b"a\nB\nc\n");
    let frame = harness.frame();
    assert_eq!(frame.text().map(|text| text.as_str()), Some("a\nB\nc\n"));
    assert_eq!(frame.revision(), Some(harness.snapshot().revision));
    assert_eq!(frame.generation(), generation + 1);
    assert_eq!(frame.selection(), Selection::caret(1));
    harness.finish();
}

/// Catches a reload of a wholly other text taken as an edit of the old one: the caret goes to
/// the start of the new text.
#[gpui::test]
fn a_reload_of_another_text_puts_the_caret_at_the_start(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-carried-reload-all", b"abc");
    select(&mut harness, 3, 3);
    reload(&mut harness, b"xyz");
    let frame = harness.frame();
    assert_eq!(frame.text().map(|text| text.as_str()), Some("xyz"));
    assert_eq!(frame.revision(), Some(harness.snapshot().revision));
    assert_eq!(frame.selection(), Selection::caret(0));
    harness.finish();
}

/// Catches a view that takes the host's first request of one update for a change made
/// elsewhere (a revision compared with `==`, not by its order): a composition over a
/// selection of two lines deletes the selection and commits in one update, two host
/// requests; the view shows the service's text, the caret after the committed text, one
/// undo step, and the saved bytes.
#[gpui::test]
fn a_composition_over_lines_is_followed_and_one_step(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-carried-compose-lines", b"ab\ncd\n");
    let view = harness.ui.part.clone();
    let recorder = harness.ui.record::<SourceView, SourceViewEvent>(&view);
    harness.ui.focus_part();
    select(&mut harness, 1, 4);
    let widget = harness.widget();
    harness.ui.cx.update(|window, cx| {
        widget.update(cx, |widget, cx| {
            widget.replace_and_mark_text_in_range(None, "ㄱ", None, window, cx);
            widget.replace_text_in_range(None, "가", window, cx);
        })
    });
    harness.ui.draw();
    let frame = harness.frame();
    assert_eq!(harness.snapshot().text.as_str(), "a가d\n");
    assert_eq!(frame.text().map(|text| text.as_str()), Some("a가d\n"));
    assert_eq!(frame.revision(), Some(harness.snapshot().revision));
    assert_eq!(frame.selection(), Selection::caret("a가".len()));
    assert_eq!(recorder.take(), Vec::new());
    harness.ui.keys("ctrl-z");
    assert_eq!(harness.snapshot().text.as_str(), "ab\ncd\n");
    harness.ui.keys("ctrl-y");
    assert_eq!(harness.save(), "a가d\n".as_bytes());
    harness.finish();
}

/// Catches a view that commits a composition on its own to reveal, or that moves the caret
/// under it: while composing, `reveal` is `Err(Editor(Input(Composing)))` and the selection
/// stays.
#[gpui::test]
fn a_reveal_while_composing_is_refused(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-p2-carried-compose-reveal", b"ab\ncd\n");
    harness.ui.focus_part();
    select(&mut harness, 2, 2);
    let widget = harness.widget();
    harness.ui.mark(&widget, None, "ㄱ", None);
    let before = harness.frame().selection();
    let answer = harness
        .ui
        .update(|view, window, cx| view.reveal(&NavTarget::Start, window, cx));
    assert_eq!(
        answer,
        Err(SourceViewError::Editor(EditorError::Input(
            InputError::Composing
        )))
    );
    assert_eq!(harness.frame().selection(), before);
    assert_eq!(harness.snapshot().text.as_str(), "ab\ncd\n");
    harness.finish();
}
