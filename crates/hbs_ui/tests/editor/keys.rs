//! The key tables (acceptance 4): every row of `EDITOR_KEYMAP` does what `perform` of its
//! action does; every row of `FIND_BAR_KEYMAP` acts in its field; no row of table 1 acts
//! while a find field has focus; keys outside the tables reach the application; the kit's
//! protection keeps table keys from application bindings. The copy and evidence tests of
//! plan G-3 are in `fixture::editor`.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, lines};
use crate::support::Recorder;
use gpui::{Focusable, TestAppContext};
use hbs_ui::{
    editor::{
        EDITOR_KEYMAP, EditorAction, EditorEvent, FIND_BAR_KEYMAP, FindField, FindMatches,
        FindRequest, FindStatus, ReplaceScope, Selection,
    },
    fixtures::text::HostCall,
};

/// What a key or an action left behind.
#[derive(Debug, PartialEq)]
struct Outcome {
    bytes: String,
    selection: Selection,
    requests: Vec<HostCall>,
    clipboard: Option<String>,
    status: FindStatus,
    text_focused: bool,
    events: Vec<EditorEvent>,
}

fn needs_bar(action: EditorAction) -> bool {
    matches!(
        action,
        EditorAction::FindNext
            | EditorAction::FindPrevious
            | EditorAction::ToggleFindCase
            | EditorAction::CloseFind
    )
}

/// An editor over three rows with "ef" selected in the middle row and "Z" on the clipboard.
/// For the four keys that act only while the bar is shown, the bar is open with two matches
/// and focus is back in the text.
fn prepared(action: EditorAction) -> (Editor, Recorder<EditorEvent>) {
    let mut editor = Editor::new(
        &mut TestAppContext::single(),
        lines(&["ab cd", "  ef gh", "ij kl"]),
        &[],
    );
    editor.harness.set_clipboard("Z");
    editor.select(Selection {
        anchor: 8,
        head: 10,
    });
    if needs_bar(action) {
        editor
            .harness
            .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
            .unwrap();
        let request = FindRequest {
            generation: 0,
            query: "ef".into(),
            case_sensitive: false,
        };
        let answered = editor.harness.update(|widget, _, cx| {
            widget.set_find_matches(
                &request,
                FindMatches {
                    ranges: vec![0..2, 8..10],
                    complete: true,
                },
                cx,
            )
        });
        assert_eq!(answered, Ok(true));
        let focus = editor.text_focus();
        editor.harness.focus(&focus);
    }
    let events = editor.events();
    (editor, events)
}

fn outcome(editor: &mut Editor, events: &Recorder<EditorEvent>) -> Outcome {
    editor.settle();
    let focus = editor.text_focus();
    Outcome {
        bytes: editor.bytes(),
        selection: editor.selection(),
        requests: editor.host.requests(),
        clipboard: editor.harness.clipboard(),
        status: editor.harness.read(|widget, _| widget.frame().find_status),
        text_focused: editor.harness.is_focused(&focus),
        events: events.take(),
    }
}

#[test]
fn every_row_of_the_editor_keymap_does_what_its_action_does() {
    for (key, action) in EDITOR_KEYMAP {
        let (mut by_key, key_events) = prepared(action);
        let before = outcome(&mut by_key, &key_events);
        let propagated = by_key.harness.key(key);
        let after_key = outcome(&mut by_key, &key_events);
        assert!(!propagated, "{key}: the widget takes the key");
        let (mut by_action, action_events) = prepared(action);
        by_action
            .harness
            .update(|widget, window, cx| widget.perform(action, window, cx))
            .unwrap_or_else(|error| panic!("{key}: perform({action:?}) returned {error:?}"));
        let after_action = outcome(&mut by_action, &action_events);
        assert_eq!(after_key, after_action, "{key} and perform({action:?})");
        assert_ne!(
            after_key, before,
            "{key}: the prepared state shows what {action:?} does"
        );
    }
}

/// An editor with the bar open on both rows, three matches (the second active), focus in
/// `field`.
fn bar(field: FindField) -> (Editor, Recorder<EditorEvent>) {
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab ab ab"]), &[]);
    editor.select(Selection::caret(3));
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenReplace, window, cx))
        .unwrap();
    let request = FindRequest {
        generation: 0,
        query: "ab".into(),
        case_sensitive: false,
    };
    let answered = editor.harness.update(|widget, _, cx| {
        widget.set_find_matches(
            &request,
            FindMatches {
                ranges: vec![0..2, 3..5, 6..8],
                complete: true,
            },
            cx,
        )
    });
    assert_eq!(answered, Ok(true));
    let index = match field {
        FindField::Query => 0,
        FindField::Replacement => 1,
    };
    let input = editor
        .harness
        .read(|widget, _| widget.find_inputs()[index].clone());
    let focus = editor.harness.read(|_, cx| input.read(cx).focus_handle(cx));
    editor.harness.focus(&focus);
    let events = editor.events();
    (editor, events)
}

fn focused_field(editor: &mut Editor) -> Option<usize> {
    let inputs = editor.harness.read(|widget, _| widget.find_inputs());
    (0..2).find(|&index| {
        let focus = editor
            .harness
            .read(|_, cx| inputs[index].read(cx).focus_handle(cx));
        editor.harness.is_focused(&focus)
    })
}

#[test]
fn every_row_of_the_find_bar_keymap_acts_in_its_field() {
    for (key, row_field, action) in FIND_BAR_KEYMAP {
        let fields = match row_field {
            Some(field) => vec![field],
            None => vec![FindField::Query, FindField::Replacement],
        };
        for field in fields {
            let at = format!("{key} in {field:?}");
            let (mut editor, events) = bar(field);
            let propagated = editor.harness.key(key);
            editor.settle();
            assert!(!propagated, "{at}: the bar takes the key");
            let status = editor.harness.read(|widget, _| widget.frame().find_status);
            let events = events.take();
            let text = editor.text_focus();
            match action {
                EditorAction::FindNext => {
                    assert_eq!(editor.selection(), Selection { anchor: 6, head: 8 }, "{at}");
                    assert!(
                        matches!(status, FindStatus::Matches { active: 2, .. }),
                        "{at}"
                    );
                }
                EditorAction::FindPrevious => {
                    assert_eq!(editor.selection(), Selection { anchor: 0, head: 2 }, "{at}");
                    assert!(
                        matches!(status, FindStatus::Matches { active: 0, .. }),
                        "{at}"
                    );
                }
                EditorAction::ReplaceActive | EditorAction::ReplaceAll => {
                    let scopes: Vec<_> = events
                        .iter()
                        .filter_map(|event| match event {
                            EditorEvent::ReplaceRequested(request) => Some(request.scope.clone()),
                            _ => None,
                        })
                        .collect();
                    let want = if action == EditorAction::ReplaceAll {
                        ReplaceScope::All
                    } else {
                        ReplaceScope::Active(3..5)
                    };
                    assert_eq!(scopes, [want], "{at}");
                }
                EditorAction::ToggleFindCase => {
                    assert!(
                        events.iter().any(|event| matches!(
                            event,
                            EditorEvent::FindRequested(request) if request.case_sensitive
                        )),
                        "{at}: {events:?}"
                    );
                    assert_eq!(status, FindStatus::Searching, "{at}");
                }
                EditorAction::OpenFind => {
                    assert_eq!(focused_field(&mut editor), Some(0), "{at}")
                }
                EditorAction::ToggleReplace => {
                    // The replacement row was shown: it hides and focus goes to the query.
                    assert_eq!(focused_field(&mut editor), Some(0), "{at}");
                    assert_eq!(editor.harness.bounds("editor-replace"), None, "{at}");
                }
                EditorAction::FocusText => {
                    assert!(editor.harness.is_focused(&text), "{at}");
                    assert!(
                        matches!(status, FindStatus::Matches { .. }),
                        "{at}: the bar stays"
                    );
                }
                EditorAction::CloseFind => {
                    assert!(editor.harness.is_focused(&text), "{at}");
                    assert_eq!(status, FindStatus::Hidden, "{at}");
                    assert!(events.contains(&EditorEvent::FindClosed), "{at}");
                }
                other => panic!("{at}: no expectation for {other:?}"),
            }
            assert!(
                editor.host.requests().is_empty(),
                "{at}: the text is not edited"
            );
        }
    }
}

#[test]
fn ctrl_h_in_the_query_shows_a_hidden_replacement_row_and_focuses_it() {
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab"]), &[]);
    editor.harness.key("ctrl-f");
    assert_eq!(focused_field(&mut editor), Some(0));
    assert_eq!(editor.harness.bounds("editor-replace"), None);
    editor.harness.key("ctrl-h");
    assert_eq!(focused_field(&mut editor), Some(1));
    assert!(editor.harness.bounds("editor-replace").is_some());
    // `ctrl-h` from the text with the bar shown goes to the replacement field (46.11).
    let focus = editor.text_focus();
    editor.harness.focus(&focus);
    editor.harness.key("ctrl-h");
    assert_eq!(focused_field(&mut editor), Some(1));
}

#[test]
fn no_row_of_the_editor_keymap_acts_while_a_find_field_has_focus() {
    let bar_keys: Vec<&str> = FIND_BAR_KEYMAP.iter().map(|(key, _, _)| *key).collect();
    for (key, _) in EDITOR_KEYMAP {
        if bar_keys.contains(&key) {
            continue;
        }
        let (mut editor, _) = bar(FindField::Query);
        let before = (editor.selection(), editor.bytes());
        editor.harness.key(key);
        editor.settle();
        assert_eq!((editor.selection(), editor.bytes()), before, "{key}");
        assert!(
            editor.host.requests().is_empty(),
            "{key}: no request, no history step"
        );
        assert_eq!(focused_field(&mut editor), Some(0), "{key}");
    }
}

/// Package KEY-G3: `ctrl-k` is no key outside the tables since the editor's default chord
/// `ctrl-k ctrl-c` (`hbs_keymap.md` 12.4) is registered with the editor's keys; `ctrl-j` stands
/// in its place.
#[test]
fn keys_outside_the_tables_reach_the_application_and_table_keys_do_not() {
    let mut editor = Editor::new(
        &mut TestAppContext::single(),
        lines(&["ab"]),
        &["f5", "ctrl-j", "ctrl-z", "f3", "ctrl-shift-k"],
    );
    for key in ["f5", "ctrl-j", "ctrl-shift-k"] {
        let before = editor.harness.outer_actions();
        editor.harness.key(key);
        assert_eq!(
            editor.harness.outer_actions(),
            before + 1,
            "{key} reaches the application"
        );
    }
    let before = editor.harness.outer_actions();
    // A table key: the widget takes it.
    assert!(!editor.harness.key("ctrl-z"));
    // `f3` without the bar: the widget does not take it, and the kit's protection keeps the
    // application binding from it while the text has focus.
    assert!(editor.harness.key("f3"));
    assert_eq!(editor.harness.outer_actions(), before);
    // While composing, no application key acts (the kit's composing context).
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "ㅎ", Some(1..1));
    editor.harness.draw();
    editor.harness.key("f5");
    assert_eq!(editor.harness.outer_actions(), before);
    assert_eq!(
        editor
            .harness
            .read(|widget, _| widget.composition().map(str::to_owned)),
        Some("ㅎ".to_owned())
    );
}

#[test]
fn tab_indents_and_keeps_focus_in_the_text() {
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab", "cd"]), &[]);
    let focus = editor.text_focus();
    editor.harness.key("tab");
    assert!(editor.harness.is_focused(&focus));
    assert_eq!(editor.bytes(), "    ab\ncd");
    editor.harness.key("shift-tab");
    assert!(editor.harness.is_focused(&focus));
    assert_eq!(editor.bytes(), "ab\ncd");
}
