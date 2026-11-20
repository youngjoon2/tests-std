//! Find answers the case table leaves to this package (`hbs_ui.md` 46.23, "사례로 적지 않은
//! 것"): `TooManyMatches`, a late answer, an answer after the bar closed, and the bar's
//! buttons with the reason of a button that cannot act.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, lines};
use gpui::{Modifiers, TestAppContext};
use hbs_ui::{
    editor::{
        EditorAction, EditorError, EditorEvent, FIND_MATCHES_MAX, FindMatches, FindRequest,
        FindStatus, Selection, SourceChange,
    },
    fixtures::text::PlainText,
};
use std::{ops::Range, rc::Rc};

fn request(generation: u64, query: &str) -> FindRequest {
    FindRequest {
        generation,
        query: query.to_owned().into(),
        case_sensitive: false,
    }
}

fn answer(
    editor: &mut Editor,
    request: &FindRequest,
    ranges: Vec<Range<usize>>,
    complete: bool,
) -> Result<bool, EditorError> {
    editor.harness.update(|widget, _, cx| {
        widget.set_find_matches(request, FindMatches { ranges, complete }, cx)
    })
}

fn status(editor: &mut Editor) -> FindStatus {
    editor.harness.draw();
    editor.harness.read(|widget, _| widget.frame().find_status)
}

fn open(text: &str) -> Editor {
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&[text]), &[]);
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
        .unwrap();
    editor.harness.draw();
    editor
}

#[test]
fn more_ranges_than_the_limit_are_refused_and_the_first_ones_are_taken_incomplete() {
    let text = "a".repeat(FIND_MATCHES_MAX + 1);
    let mut editor = open(&text);
    let asked = request(0, &text);
    let too_many: Vec<_> = (0..=FIND_MATCHES_MAX).map(|at| at..at + 1).collect();
    assert_eq!(
        answer(&mut editor, &asked, too_many, true),
        Err(EditorError::TooManyMatches)
    );
    assert_eq!(status(&mut editor), FindStatus::Searching);
    let first: Vec<_> = (0..FIND_MATCHES_MAX).map(|at| at..at + 1).collect();
    assert_eq!(answer(&mut editor, &asked, first, false), Ok(true));
    assert_eq!(
        status(&mut editor),
        FindStatus::Matches {
            active: 0,
            total: FIND_MATCHES_MAX,
            complete: false
        }
    );
    assert!(
        editor
            .harness
            .read(|widget, _| widget.frame().matches.len())
            <= 2_000,
        "only the painted matches are in the frame"
    );
}

#[test]
fn a_late_answer_and_an_answer_after_the_bar_closed_are_ignored_unchecked() {
    let mut editor = open("ab ab");
    let old = request(0, "ab");
    let source = Rc::new(PlainText::new(false, &[("xab ab", "")]));
    editor
        .harness
        .update(|widget, window, cx| {
            widget.set_source(
                source,
                SourceChange::Replaced {
                    old: 0..0,
                    new: 0..1,
                },
                window,
                cx,
            )
        })
        .unwrap();
    // A range that would be refused if checked (written as a struct: the reversed range is
    // the point); the answer is late, so it is not checked.
    let reversed = std::iter::once(Range { start: 3, end: 1 }).collect();
    assert_eq!(answer(&mut editor, &old, reversed, true), Ok(false));
    assert_eq!(status(&mut editor), FindStatus::Searching);
    let current = request(1, "ab");
    assert_eq!(
        answer(&mut editor, &current, vec![1..3, 4..6], true),
        Ok(true)
    );
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::CloseFind, window, cx))
        .unwrap();
    let one = std::iter::once(1..3).collect();
    assert_eq!(answer(&mut editor, &current, one, true), Ok(false));
    assert_eq!(status(&mut editor), FindStatus::Hidden);
}

#[test]
fn the_bar_buttons_act_by_pointer_and_a_replace_button_shows_why_it_cannot_act() {
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab ab ab"]), &[]);
    editor.select(Selection::caret(0));
    let events = editor.events();
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenReplace, window, cx))
        .unwrap();
    editor.harness.draw();
    assert!(editor.harness.bounds("editor-replace-reason").is_some());
    assert!(editor.harness.bounds("editor-find-status").is_some());
    let asked = request(0, "ab");
    assert_eq!(
        answer(&mut editor, &asked, vec![0..2, 3..5, 6..8], true),
        Ok(true)
    );
    editor.harness.draw();
    assert_eq!(editor.harness.bounds("editor-replace-reason"), None);
    for (button, active) in [
        ("editor-find-next", 1),
        ("editor-find-next", 2),
        ("editor-find-previous", 1),
    ] {
        let bounds = editor.harness.bounds(button).unwrap();
        editor.harness.click(bounds.center(), Modifiers::none());
        assert!(
            matches!(status(&mut editor), FindStatus::Matches { active: got, .. } if got == active),
            "{button}"
        );
    }
    let replace = editor.harness.bounds("editor-replace").unwrap();
    editor.harness.click(replace.center(), Modifiers::none());
    let all = editor.harness.bounds("editor-replace-all").unwrap();
    editor.harness.click(all.center(), Modifiers::none());
    let case = editor.harness.bounds("editor-find-case").unwrap();
    editor.harness.click(case.center(), Modifiers::none());
    let close = editor.harness.bounds("editor-find-close").unwrap();
    editor.harness.click(close.center(), Modifiers::none());
    assert_eq!(status(&mut editor), FindStatus::Hidden);
    let events = events.take();
    let replaces = events
        .iter()
        .filter(|event| matches!(event, EditorEvent::ReplaceRequested(_)))
        .count();
    assert_eq!(replaces, 2);
    assert!(events.iter().any(|event| matches!(
        event,
        EditorEvent::FindRequested(request) if request.case_sensitive
    )));
    assert!(events.contains(&EditorEvent::FindClosed));
    assert!(editor.host.requests().is_empty());
}

#[test]
fn an_empty_query_shows_neither_a_count_nor_a_status_word() {
    let mut editor = open("  ");
    assert_eq!(status(&mut editor), FindStatus::EmptyQuery);
    assert_eq!(editor.harness.bounds("editor-find-status"), None);
}
