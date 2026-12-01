//! The editor's menu and the language actions (contract 28, kit share; S2-CG plan 1.2
//! "decorations and menu frames"; package S2-G1): the key table of a shown menu with the active
//! item and the events, the same keys without a menu, composition that blocks the menu keys,
//! the place at the window's edges, `left_out`, the refusals of `set_menu` and a late
//! generation, a note, the help beside the list, the virtual list, the typed triggers, the
//! triggers of a committed composition (package S2-G1b) and `ShowCompletions`, every change
//! that closes the menu, typed text that keeps a completion menu and closes a quick-fix menu,
//! presses on items, and the diagnostic actions. The cases are the list of `hbs_ui.md` 28.14.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::{
    editor::{Editor, lines},
    support::WINDOW,
};
use gpui::{Bounds, Modifiers, Pixels, TestAppContext, px};
use hbs_ui::{
    editor::{
        Decorations, EditKind, EditorAction, EditorError, EditorEvent, EditorMenu, EditorMenuFrame,
        MENU_ITEMS_MAX, Mark, MarkStyle, MenuItem, MenuPurpose, Selection, SourceChange, TextEdit,
    },
    fixtures::text::{HostCall, split_lines},
};
use std::rc::Rc;

fn item(label: &str) -> MenuItem {
    MenuItem {
        label: label.to_owned().into(),
        detail: None,
        help: None,
        note: None,
    }
}

fn items(count: usize) -> Vec<MenuItem> {
    (0..count).map(|n| item(&format!("항목 {n}"))).collect()
}

fn menu(purpose: MenuPurpose, anchor: usize, items: Vec<MenuItem>, left_out: usize) -> EditorMenu {
    EditorMenu {
        purpose,
        anchor,
        items: items.into(),
        left_out,
    }
}

fn generation(editor: &mut Editor) -> u64 {
    editor.harness.read(|widget, _| widget.generation())
}

/// Shows `menu` for the current generation and draws.
fn show(editor: &mut Editor, menu: EditorMenu) -> Result<bool, EditorError> {
    let generation = generation(editor);
    let answer = editor
        .harness
        .update(|widget, window, cx| widget.set_menu(generation, Some(menu), window, cx));
    editor.settle();
    answer
}

fn completion(editor: &mut Editor, anchor: usize, count: usize) {
    assert_eq!(
        show(
            editor,
            menu(MenuPurpose::Completion, anchor, items(count), 0)
        ),
        Ok(true)
    );
}

fn menu_frame(editor: &mut Editor) -> Option<EditorMenuFrame> {
    editor.harness.read(|widget, _| widget.frame().menu.clone())
}

fn active(editor: &mut Editor) -> Option<usize> {
    menu_frame(editor).and_then(|menu| menu.active)
}

fn is_shown(editor: &mut Editor) -> bool {
    editor.harness.read(|widget, _| widget.menu().is_some())
}

fn caret(editor: &mut Editor, offset: usize) -> Bounds<Pixels> {
    editor
        .harness
        .read(|widget, _| widget.caret_bounds(offset))
        .unwrap()
}

fn near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() <= px(1.)
}

fn inside_window(bounds: Bounds<Pixels>) -> bool {
    bounds.left() >= px(0.)
        && bounds.top() >= px(0.)
        && bounds.right() <= WINDOW.width
        && bounds.bottom() <= WINDOW.height
}

fn edit_kinds(editor: &Editor) -> Vec<EditKind> {
    editor
        .host
        .requests()
        .into_iter()
        .filter_map(|call| match call {
            HostCall::Edit { request, .. } => Some(request.kind),
            HostCall::History { .. } => None,
        })
        .collect()
}

/// `main.` LF `second row` LF `third`, the caret at the end of `main.`.
fn editor(cx: &mut TestAppContext) -> Editor {
    let mut editor = Editor::new(cx, lines(&["main.", "second row", "third"]), &[]);
    editor.select(Selection::caret(5));
    editor
}

/// BB3-UI F1 (`ux.md` 4, J57): a menu with more items than its eight rows shows the kit's
/// vertical bar over the list, sized by its items; a menu that fits and a closed menu show none.
/// Catches the menu list that scrolled without a bar before.
#[gpui::test]
fn a_menu_longer_than_its_rows_shows_the_kit_bar(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let bar = |editor: &mut Editor| {
        editor
            .harness
            .read(|widget, _| widget.menu_scrollbar_frame())
    };
    completion(&mut editor, 5, 8);
    assert!(bar(&mut editor).is_none(), "eight items fit");
    completion(&mut editor, 5, 30);
    let frame = bar(&mut editor).expect("thirty items scroll with a bar");
    let list = menu_frame(&mut editor).expect("a drawn menu").bounds;
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.top() >= list.top() && frame.track.bottom() <= list.bottom(),
        "{frame:?} outside {list:?}"
    );
    assert!(!editor.harness.key("escape"));
    editor.settle();
    assert!(!is_shown(&mut editor));
    assert!(bar(&mut editor).is_none(), "a closed menu");
}

// ---- keys (28.6, table 1) ----

#[gpui::test]
fn the_menu_keys_move_the_active_item_wrap_at_the_ends_and_accept_reports_the_choice(
    cx: &mut TestAppContext,
) {
    let mut editor = editor(cx);
    let events = editor.events();
    completion(&mut editor, 5, 3);
    let given = generation(&mut editor);
    assert_eq!(active(&mut editor), Some(0), "the first item starts active");
    for (key, wanted) in [
        ("down", 1),
        ("down", 2),
        ("down", 0),
        ("up", 2),
        ("pageup", 0),
        ("pagedown", 2),
        ("up", 1),
    ] {
        assert!(!editor.harness.key(key), "{key} is taken");
        assert_eq!(active(&mut editor), Some(wanted), "after {key}");
    }
    assert!(events.take().is_empty(), "moving in the menu sends nothing");
    assert!(!editor.harness.key("enter"));
    assert_eq!(
        events.take(),
        [EditorEvent::MenuAccepted {
            generation: given,
            purpose: MenuPurpose::Completion,
            index: 1,
        }]
    );
    assert!(!is_shown(&mut editor));
    assert_eq!(menu_frame(&mut editor), None);
    // The text did not change: the owner makes the edit.
    assert!(editor.host.requests().is_empty());
    assert_eq!(editor.selection(), Selection::caret(5));
}

#[gpui::test]
fn tab_accepts_escape_dismisses_and_a_quick_fix_menu_reports_its_purpose(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let events = editor.events();
    completion(&mut editor, 5, 3);
    let given = generation(&mut editor);
    editor.harness.key("down");
    assert!(!editor.harness.key("tab"));
    assert_eq!(
        events.take(),
        [EditorEvent::MenuAccepted {
            generation: given,
            purpose: MenuPurpose::Completion,
            index: 1,
        }]
    );
    completion(&mut editor, 5, 3);
    assert!(!editor.harness.key("escape"));
    assert_eq!(events.take(), [EditorEvent::MenuDismissed]);
    assert!(!is_shown(&mut editor));
    assert!(editor.host.requests().is_empty());
    show(&mut editor, menu(MenuPurpose::QuickFix, 5, items(2), 0)).unwrap();
    editor.harness.key("enter");
    assert_eq!(
        events.take(),
        [EditorEvent::MenuAccepted {
            generation: given,
            purpose: MenuPurpose::QuickFix,
            index: 0,
        }]
    );
}

#[gpui::test]
fn without_a_menu_the_same_keys_act_as_the_editor_table_says(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    assert!(!editor.harness.key("down"));
    assert_eq!(editor.selection(), Selection::caret(11));
    assert!(!editor.harness.key("up"));
    assert_eq!(editor.selection(), Selection::caret(5));
    assert!(!editor.harness.key("pagedown"));
    assert_eq!(editor.selection(), Selection::caret(22));
    assert!(!editor.harness.key("pageup"));
    assert_eq!(editor.selection(), Selection::caret(5));
    editor.select(Selection::caret(5));
    assert!(!editor.harness.key("enter"));
    assert!(!editor.harness.key("tab"));
    assert_eq!(edit_kinds(&editor), [EditKind::LineBreak, EditKind::Typing]);
    assert_eq!(editor.bytes(), "main.\n    \nsecond row\nthird");
    // `escape` closes the find bar only; without a bar and a menu it is not the editor's.
    assert!(editor.harness.key("escape"));
}

#[gpui::test]
fn while_composing_the_menu_keys_do_nothing_and_the_commit_keeps_the_menu(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    completion(&mut editor, 5, 3);
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "ㅎ", Some(1..1));
    editor.harness.draw();
    let events = editor.events();
    for key in ["down", "enter", "escape", "pagedown"] {
        editor.harness.key(key);
    }
    assert!(is_shown(&mut editor));
    assert_eq!(active(&mut editor), Some(0));
    assert!(events.take().is_empty());
    editor.harness.unmark(&part);
    editor.settle();
    // The commit is typed text: the menu stays and its place follows.
    assert!(is_shown(&mut editor));
    let taken = events.take();
    assert!(taken.contains(&EditorEvent::SelectionChanged(Selection::caret(8))));
    assert!(!taken.contains(&EditorEvent::MenuDismissed), "{taken:?}");
    let list = menu_frame(&mut editor).unwrap().bounds;
    assert!(near(list.left(), caret(&mut editor, 8).left()), "{list:?}");
}

// ---- the place (28.6, 28.13) ----

#[gpui::test]
fn the_menu_lies_below_its_anchor_row_inside_the_window(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    completion(&mut editor, 5, 20);
    let list = menu_frame(&mut editor).unwrap().bounds;
    let anchor = caret(&mut editor, 5);
    assert!(
        near(list.top(), anchor.bottom()),
        "{list:?} under {anchor:?}"
    );
    assert!(near(list.left(), anchor.left()), "{list:?} at {anchor:?}");
    assert!(inside_window(list), "{list:?}");
    assert_eq!(editor.harness.bounds("editor-menu"), Some(list));
}

#[gpui::test]
fn the_menu_goes_above_its_anchor_row_near_the_bottom_of_the_window(cx: &mut TestAppContext) {
    let rows: Vec<String> = (0..60).map(|n| format!("row {n:02}")).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut editor = Editor::new(cx, lines(&rows), &[]);
    // Row 24 of 600 / 22.5 rows: near the bottom after the reveal.
    let anchor = 24 * 7 + 3;
    editor.select(Selection::caret(anchor));
    completion(&mut editor, anchor, 20);
    let list = menu_frame(&mut editor).unwrap().bounds;
    let place = caret(&mut editor, anchor);
    assert!(
        place.bottom() + list.size.height > WINDOW.height,
        "the case needs a caret near the bottom: {place:?}"
    );
    assert!(near(list.bottom(), place.top()), "{list:?} above {place:?}");
    assert!(inside_window(list), "{list:?}");
}

#[gpui::test]
fn the_menu_at_the_right_edge_is_pushed_into_the_window_and_its_help_goes_left(
    cx: &mut TestAppContext,
) {
    let long = "x".repeat(85);
    let mut editor = Editor::new(cx, lines(&[long.as_str()]), &[]);
    editor.select(Selection::caret(85));
    let mut helped = items(3);
    helped[0].help = Some("도움말".into());
    show(&mut editor, menu(MenuPurpose::Completion, 85, helped, 0)).unwrap();
    let shown = menu_frame(&mut editor).unwrap();
    let list = shown.bounds;
    let place = caret(&mut editor, 85);
    assert!(inside_window(list), "{list:?}");
    assert!(near(list.top(), place.bottom()), "{list:?} under {place:?}");
    let help = shown.help.unwrap();
    assert!(inside_window(help), "{help:?}");
    assert!(help.right() <= list.left(), "{help:?} left of {list:?}");
}

// ---- the list (28.6) ----

#[gpui::test]
fn left_out_items_show_a_last_line_that_cannot_be_chosen(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let events = editor.events();
    show(&mut editor, menu(MenuPurpose::Completion, 5, items(3), 7)).unwrap();
    let shown = menu_frame(&mut editor).unwrap();
    assert_eq!(shown.left_out, 7);
    assert_eq!(
        shown.rows.iter().map(|row| row.index).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let line = editor.harness.bounds("editor-menu-left-out").unwrap();
    assert!(line.top() >= shown.rows[2].bounds.bottom() - px(1.));
    assert!(line.bottom() <= shown.bounds.bottom() + px(1.));
    // The last item is the last that can be active, and a press on the line does nothing.
    editor.harness.key("pagedown");
    assert_eq!(active(&mut editor), Some(2));
    editor.harness.key("down");
    assert_eq!(active(&mut editor), Some(0));
    editor.harness.click(line.center(), Modifiers::none());
    assert_eq!(active(&mut editor), Some(0));
    assert!(is_shown(&mut editor));
    assert_eq!(editor.selection(), Selection::caret(5));
    assert!(events.take().is_empty());
    // Without left-out items there is no such line.
    completion(&mut editor, 5, 3);
    assert!(editor.harness.bounds("editor-menu-left-out").is_none());
}

#[gpui::test]
fn the_list_is_virtual_and_keeps_the_active_item_in_view(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    completion(&mut editor, 5, MENU_ITEMS_MAX);
    let shown = menu_frame(&mut editor).unwrap();
    assert!(shown.rows.len() <= 10, "{}", shown.rows.len());
    assert_eq!(shown.rows[0].index, 0);
    editor.harness.key("pagedown");
    editor.settle();
    let shown = menu_frame(&mut editor).unwrap();
    assert_eq!(shown.active, Some(MENU_ITEMS_MAX - 1));
    assert!(shown.rows.len() <= 10, "{}", shown.rows.len());
    let last = shown
        .rows
        .iter()
        .find(|row| row.index == MENU_ITEMS_MAX - 1)
        .unwrap();
    assert!(last.bounds.bottom() <= shown.bounds.bottom() + px(1.));
    let active = editor.harness.bounds("editor-menu-active").unwrap();
    assert!(near(active.top(), last.bounds.top()));
}

#[gpui::test]
fn a_note_is_drawn_in_its_row_with_the_warning_icon(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let mut noted = items(3);
    noted[1].note = Some("허용 안 됨".into());
    noted[2].detail = Some("세부".into());
    show(&mut editor, menu(MenuPurpose::Completion, 5, noted, 0)).unwrap();
    let shown = menu_frame(&mut editor).unwrap();
    assert_eq!(
        shown
            .rows
            .iter()
            .map(|row| (row.index, row.note))
            .collect::<Vec<_>>(),
        [(0, false), (1, true), (2, false)]
    );
    let note = editor.harness.bounds("editor-menu-note-1").unwrap();
    let row = shown.rows[1].bounds;
    assert!(
        note.top() >= row.top() && note.bottom() <= row.bottom(),
        "{note:?} in {row:?}"
    );
    assert!(note.right() <= row.right() && note.size.width > px(0.));
    assert!(editor.harness.bounds("editor-menu-note-0").is_none());
}

#[gpui::test]
fn the_help_of_the_active_item_is_beside_the_list_and_nothing_is_without_help(
    cx: &mut TestAppContext,
) {
    let mut editor = editor(cx);
    let mut helped = items(3);
    helped[0].help = Some("첫 항목의 도움말".into());
    show(&mut editor, menu(MenuPurpose::Completion, 5, helped, 0)).unwrap();
    let shown = menu_frame(&mut editor).unwrap();
    let help = shown.help.unwrap();
    assert!(
        help.left() >= shown.bounds.right(),
        "{help:?} right of {:?}",
        shown.bounds
    );
    assert!(near(help.top(), shown.bounds.top()));
    assert!(editor.harness.bounds("editor-menu-help").is_some());
    editor.harness.key("down");
    assert_eq!(menu_frame(&mut editor).unwrap().help, None);
    assert!(editor.harness.bounds("editor-menu-help").is_none());
}

// ---- set_menu (28.6, 28.8) ----

#[gpui::test]
fn set_menu_checks_the_generation_then_the_items_then_the_anchor(cx: &mut TestAppContext) {
    // `가` LF `cd` CRLF `ef`: 1 and 2 are inside `가`, 7 is between CR and LF.
    let mut editor = Editor::new(cx, split_lines("가\ncd\r\nef"), &[]);
    let events = editor.events();
    let now = generation(&mut editor);
    let late = now + 1;
    // A late call is not checked at all.
    for given in [
        menu(MenuPurpose::Completion, 1, Vec::new(), 0),
        menu(MenuPurpose::Completion, 0, items(MENU_ITEMS_MAX + 1), 0),
    ] {
        let answer = editor
            .harness
            .update(|widget, window, cx| widget.set_menu(late, Some(given), window, cx));
        assert_eq!(answer, Ok(false));
    }
    assert!(!is_shown(&mut editor));
    let set = |editor: &mut Editor, given: EditorMenu| {
        editor
            .harness
            .update(|widget, window, cx| widget.set_menu(now, Some(given), window, cx))
    };
    assert_eq!(
        set(
            &mut editor,
            menu(MenuPurpose::Completion, 99, items(MENU_ITEMS_MAX + 1), 0)
        ),
        Err(EditorError::TooManyItems)
    );
    assert_eq!(
        set(
            &mut editor,
            menu(MenuPurpose::Completion, 99, Vec::new(), 0)
        ),
        Err(EditorError::EmptyMenu)
    );
    for anchor in [1, 2, 7, 99] {
        assert_eq!(
            set(
                &mut editor,
                menu(MenuPurpose::Completion, anchor, items(1), 0)
            ),
            Err(EditorError::MenuAnchor),
            "anchor {anchor}"
        );
    }
    assert!(!is_shown(&mut editor));
    let full = menu(MenuPurpose::QuickFix, 6, items(MENU_ITEMS_MAX), 3);
    assert_eq!(set(&mut editor, full.clone()), Ok(true));
    assert_eq!(
        editor.harness.read(|widget, _| widget.menu().cloned()),
        Some(full.clone())
    );
    // A refused call leaves the menu shown as it was.
    assert_eq!(
        set(&mut editor, menu(MenuPurpose::Completion, 1, items(1), 0)),
        Err(EditorError::MenuAnchor)
    );
    assert_eq!(
        editor.harness.read(|widget, _| widget.menu().cloned()),
        Some(full)
    );
    // `None` closes the menu without an event; a late `None` changes nothing.
    completion(&mut editor, 3, 2);
    let answer = editor
        .harness
        .update(|widget, window, cx| widget.set_menu(late, None, window, cx));
    assert_eq!(answer, Ok(false));
    assert!(is_shown(&mut editor));
    let answer = editor
        .harness
        .update(|widget, window, cx| widget.set_menu(now, None, window, cx));
    assert_eq!(answer, Ok(true));
    assert!(!is_shown(&mut editor));
    editor.settle();
    assert_eq!(menu_frame(&mut editor), None);
    assert!(events.take().is_empty());
}

// ---- when the widget asks (28.6, OD-8) ----

#[gpui::test]
fn typed_trigger_characters_ask_for_completions_and_other_text_does_not(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, split_lines(""), &[]);
    let part = editor.harness.part.clone();
    for (typed, asks) in [
        ("a", true),
        ("가", true),
        ("_", true),
        (".", true),
        ("=", true),
        ("$", true),
        ("7", true),
        (" ", false),
        ("-", false),
        ("(", false),
        ("ab", false),
    ] {
        let events = editor.events();
        editor.harness.commit(&part, None, typed);
        let caret = editor.selection().head;
        let now = generation(&mut editor);
        let asked: Vec<EditorEvent> = events
            .take()
            .into_iter()
            .filter(|event| matches!(event, EditorEvent::CompletionRequested { .. }))
            .collect();
        let wanted = if asks {
            vec![EditorEvent::CompletionRequested {
                generation: now,
                offset: caret,
                typed: true,
            }]
        } else {
            Vec::new()
        };
        assert_eq!(asked, wanted, "{typed:?}");
    }
    // A composing string does not ask.
    let events = editor.events();
    editor.harness.mark(&part, None, "ㄱ", Some(1..1));
    editor.harness.mark(&part, None, "가", Some(1..1));
    assert!(events.take().is_empty());
    editor.harness.unmark(&part);
    let _ = events.take();
    // A tab's spaces and the owner's typed text do not ask.
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::Tab, window, cx))
        .unwrap();
    let now = generation(&mut editor);
    let end = editor.bytes().len();
    editor
        .harness
        .update(|widget, window, cx| {
            widget.edit(
                now,
                vec![TextEdit {
                    range: end..end,
                    text: "x".into(),
                }],
                EditKind::Typing,
                None,
                window,
                cx,
            )
        })
        .unwrap();
    assert!(
        !events
            .take()
            .iter()
            .any(|event| matches!(event, EditorEvent::CompletionRequested { .. }))
    );
}

/// How one composition of
/// `a_committed_composition_asks_like_typed_text_and_its_composing_steps_do_not` ends.
enum End {
    /// `replace_text_in_range(None, text)`: the input method's result.
    Commit(&'static str),
    /// `unmark_text`: the input method ends the composition and keeps its text.
    Unmark,
    /// The result `text`, which the host refuses.
    Refused(&'static str),
}

/// One composition over `ab` LF `cd`: where it starts, its composing steps, how it ends, the
/// requests it makes, the bytes and the caret after, and whether the end asks.
struct Composed {
    name: &'static str,
    start: Selection,
    steps: &'static [&'static str],
    end: End,
    kinds: &'static [EditKind],
    bytes: &'static str,
    caret: usize,
    asks: bool,
}

#[test]
fn a_committed_composition_asks_like_typed_text_and_its_composing_steps_do_not() {
    use EditKind::{Composition, Delete};
    let cases = [
        Composed {
            name: "a scalar of the trigger set, the input method's result",
            start: Selection::caret(1),
            steps: &["ㄱ", "가", "각"],
            end: End::Commit("각"),
            kinds: &[Composition],
            bytes: "a각b\ncd",
            caret: 4,
            asks: true,
        },
        Composed {
            name: "a scalar of the trigger set, kept by unmark",
            start: Selection::caret(2),
            steps: &["ㄴ"],
            end: End::Unmark,
            kinds: &[Composition],
            bytes: "abㄴ\ncd",
            caret: 5,
            asks: true,
        },
        Composed {
            name: "a scalar outside the trigger set",
            start: Selection::caret(1),
            steps: &["。"],
            end: End::Commit("。"),
            kinds: &[Composition],
            bytes: "a。b\ncd",
            caret: 4,
            asks: false,
        },
        Composed {
            name: "two scalars",
            start: Selection::caret(1),
            steps: &["한", "한ㄱ", "한그", "한글"],
            end: End::Commit("한글"),
            kinds: &[Composition],
            bytes: "a한글b\ncd",
            caret: 7,
            asks: false,
        },
        Composed {
            name: "over selected text in one row",
            start: Selection { anchor: 3, head: 5 },
            steps: &["ㅎ", "하"],
            end: End::Commit("하"),
            kinds: &[Composition],
            bytes: "ab\n하",
            caret: 6,
            asks: true,
        },
        Composed {
            name: "over a selection across rows, deleted first",
            start: Selection { anchor: 1, head: 4 },
            steps: &["ㅎ", "한"],
            end: End::Commit("한"),
            kinds: &[Delete, Composition],
            bytes: "a한d",
            caret: 4,
            asks: true,
        },
        Composed {
            name: "an empty end over selected text",
            start: Selection { anchor: 0, head: 2 },
            steps: &["ㅎ"],
            end: End::Commit(""),
            kinds: &[Delete],
            bytes: "\ncd",
            caret: 0,
            asks: false,
        },
        Composed {
            name: "a commit the host refuses",
            start: Selection::caret(1),
            steps: &["ㄱ", "가"],
            end: End::Refused("가"),
            kinds: &[Composition],
            bytes: "ab\ncd",
            caret: 1,
            asks: false,
        },
    ];
    let asked = |events: Vec<EditorEvent>| -> Vec<EditorEvent> {
        events
            .into_iter()
            .filter(|event| matches!(event, EditorEvent::CompletionRequested { .. }))
            .collect()
    };
    for case in cases {
        let name = case.name;
        let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab", "cd"]), &[]);
        editor.select(case.start);
        let part = editor.harness.part.clone();
        let events = editor.events();
        for step in case.steps {
            editor.harness.mark(&part, None, step, Some(1..1));
            editor.harness.draw();
        }
        assert!(
            asked(events.take()).is_empty(),
            "{name}: a composing step asks"
        );
        match case.end {
            End::Commit(text) => editor.harness.commit(&part, None, text),
            End::Unmark => editor.harness.unmark(&part),
            End::Refused(text) => {
                editor.host.refuse_next();
                editor.harness.commit(&part, None, text);
            }
        }
        editor.settle();
        assert_eq!(edit_kinds(&editor), case.kinds, "{name}");
        assert_eq!(editor.bytes(), case.bytes, "{name}");
        assert_eq!(editor.selection(), Selection::caret(case.caret), "{name}");
        let wanted = if case.asks {
            vec![EditorEvent::CompletionRequested {
                generation: generation(&mut editor),
                offset: case.caret,
                typed: true,
            }]
        } else {
            Vec::new()
        };
        assert_eq!(asked(events.take()), wanted, "{name}");
        assert_eq!(
            editor
                .harness
                .read(|widget, _| widget.composition().map(str::to_owned)),
            None,
            "{name}: the composition ended"
        );
    }
    // The owner's edit of the kind `Composition` that puts in a trigger scalar does not ask.
    let mut editor = Editor::new(&mut TestAppContext::single(), lines(&["ab", "cd"]), &[]);
    let events = editor.events();
    let now = generation(&mut editor);
    let applied = editor.harness.update(|widget, window, cx| {
        widget.edit(
            now,
            vec![TextEdit {
                range: 1..1,
                text: "가".into(),
            }],
            Composition,
            None,
            window,
            cx,
        )
    });
    assert_eq!(applied, Ok(true));
    assert_eq!(editor.bytes(), "a가b\ncd");
    assert!(asked(events.take()).is_empty(), "the owner's composition");
}

#[gpui::test]
fn show_completions_asks_at_the_caret_with_typed_false(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let events = editor.events();
    let now = generation(&mut editor);
    assert!(!editor.harness.key("ctrl-space"));
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::ShowCompletions, window, cx))
        .unwrap();
    let asked = EditorEvent::CompletionRequested {
        generation: now,
        offset: 5,
        typed: false,
    };
    assert_eq!(events.take(), [asked.clone(), asked]);
    // With a menu shown the language keys still act.
    completion(&mut editor, 5, 2);
    editor.harness.key("ctrl-space");
    assert!(
        events
            .take()
            .iter()
            .any(|event| matches!(event, EditorEvent::CompletionRequested { typed: false, .. }))
    );
}

// ---- closing (28.6) ----

/// One change of `every_change_that_is_not_typed_text_closes_the_menu_with_dismissed`.
type Change = Box<dyn FnOnce(&mut Editor)>;

/// Shows a completion menu at the caret, runs `change` and returns the events it caused.
fn closes_with(editor: &mut Editor, change: impl FnOnce(&mut Editor)) -> (bool, Vec<EditorEvent>) {
    let at = editor.selection().head;
    completion(editor, at, 3);
    let events = editor.events();
    change(editor);
    editor.settle();
    let taken = events.take();
    (is_shown(editor), taken)
}

#[gpui::test]
fn every_change_that_is_not_typed_text_closes_the_menu_with_dismissed(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    let text = editor.bytes();
    let now = generation(&mut editor);
    let decorations = Decorations::new(
        &text,
        Vec::new(),
        vec![Mark {
            range: 6..12,
            style: MarkStyle::Error,
            label: "문제".into(),
            message: "견본".into(),
            has_fix: false,
        }],
        false,
    )
    .unwrap();
    editor
        .harness
        .update(|widget, _, cx| widget.set_decorations(now, decorations, cx))
        .unwrap();
    editor.harness.set_clipboard("붙임");
    let changes: Vec<(&str, Change)> = vec![
        (
            "a move",
            Box::new(|e: &mut Editor| _ = e.harness.key("left")),
        ),
        (
            "select all",
            Box::new(|e: &mut Editor| _ = e.harness.key("ctrl-a")),
        ),
        (
            "a press in the text",
            Box::new(|e: &mut Editor| {
                let at = e.point_of(14);
                e.harness.click(at, Modifiers::none());
            }),
        ),
        (
            "a press at the caret's own place",
            Box::new(|e: &mut Editor| {
                let head = e.selection().head;
                let at = e.point_of(head);
                e.harness.click(at, Modifiers::none());
            }),
        ),
        (
            "set_selection",
            Box::new(|e: &mut Editor| e.select(Selection::caret(1))),
        ),
        (
            "next diagnostic",
            Box::new(|e: &mut Editor| _ = e.harness.key("f8")),
        ),
        (
            "a deletion",
            Box::new(|e: &mut Editor| _ = e.harness.key("backspace")),
        ),
        (
            "a paste",
            Box::new(|e: &mut Editor| _ = e.harness.key("ctrl-v")),
        ),
        (
            "a line break",
            Box::new(|e: &mut Editor| {
                e.harness
                    .update(|w, window, cx| w.perform(EditorAction::InsertLineBreak, window, cx))
                    .unwrap()
            }),
        ),
        (
            "the owner's edit",
            Box::new(|e: &mut Editor| {
                let now = e.harness.read(|w, _| w.generation());
                e.harness
                    .update(|w, window, cx| {
                        w.edit(
                            now,
                            vec![TextEdit {
                                range: 0..0,
                                text: "x".into(),
                            }],
                            EditKind::Program,
                            None,
                            window,
                            cx,
                        )
                    })
                    .unwrap();
            }),
        ),
        (
            "an undo",
            Box::new(|e: &mut Editor| _ = e.harness.key("ctrl-z")),
        ),
        (
            "a replaced source",
            Box::new(|e: &mut Editor| {
                let text = e.bytes();
                let source = Rc::new(split_lines(&format!("{text}!")));
                let end = text.len();
                e.harness
                    .update(|w, window, cx| {
                        w.set_source(
                            source,
                            SourceChange::Replaced {
                                old: end..end,
                                new: end..end + 1,
                            },
                            window,
                            cx,
                        )
                    })
                    .unwrap();
            }),
        ),
        (
            "focus elsewhere",
            Box::new(|e: &mut Editor| {
                let root = e.harness.root_focus();
                e.harness.focus(&root);
                let text = e.text_focus();
                e.harness.focus(&text);
            }),
        ),
        (
            "a reset source",
            Box::new(|e: &mut Editor| {
                let source = Rc::new(lines(&["main.", "second row", "third"]));
                e.harness
                    .update(|w, window, cx| w.set_source(source, SourceChange::Reset, window, cx))
                    .unwrap();
            }),
        ),
    ];
    for (name, change) in changes {
        let (shown, events) = closes_with(&mut editor, change);
        assert!(!shown, "{name}: the menu is closed");
        assert_eq!(
            events
                .iter()
                .filter(|event| **event == EditorEvent::MenuDismissed)
                .count(),
            1,
            "{name}: {events:?}"
        );
    }
}

#[gpui::test]
fn typed_text_keeps_a_completion_menu_at_its_moved_place_and_closes_a_quick_fix_menu(
    cx: &mut TestAppContext,
) {
    let mut editor = editor(cx);
    let part = editor.harness.part.clone();
    completion(&mut editor, 5, 3);
    let given = generation(&mut editor);
    let before = menu_frame(&mut editor).unwrap().bounds;
    let events = editor.events();
    editor.harness.commit(&part, None, "x");
    editor.settle();
    assert!(is_shown(&mut editor));
    assert!(
        !events.take().contains(&EditorEvent::MenuDismissed),
        "typed text keeps the menu"
    );
    // The menu is drawn at its moved place; `menu()` is as the owner gave it.
    let after = menu_frame(&mut editor).unwrap().bounds;
    assert!(
        near(after.left(), caret(&mut editor, 6).left()),
        "{after:?}"
    );
    assert!(after.left() > before.left());
    assert_eq!(
        editor
            .harness
            .read(|widget, _| widget.menu().map(|menu| menu.anchor)),
        Some(5)
    );
    // Accepting the list made for the text before: its generation, which `edit` refuses now.
    editor.harness.key("enter");
    let accepted = events.take();
    assert_eq!(
        accepted,
        [EditorEvent::MenuAccepted {
            generation: given,
            purpose: MenuPurpose::Completion,
            index: 0,
        }]
    );
    let refused = editor.harness.update(|widget, window, cx| {
        widget.edit(
            given,
            vec![TextEdit {
                range: 0..0,
                text: "y".into(),
            }],
            EditKind::Program,
            None,
            window,
            cx,
        )
    });
    assert_eq!(refused, Err(EditorError::Stale));
    // Typed text over the anchor's place closes the menu.
    editor.select(Selection { anchor: 2, head: 4 });
    completion(&mut editor, 3, 3);
    editor.harness.commit(&part, None, "z");
    assert!(!is_shown(&mut editor));
    assert!(events.take().contains(&EditorEvent::MenuDismissed));
    // A quick-fix menu closes on typed text.
    let head = editor.selection().head;
    show(&mut editor, menu(MenuPurpose::QuickFix, head, items(2), 0)).unwrap();
    editor.harness.commit(&part, None, "q");
    assert!(!is_shown(&mut editor));
    assert!(events.take().contains(&EditorEvent::MenuDismissed));
}

// ---- the pointer (28.6) ----

#[gpui::test]
fn a_press_on_an_item_makes_it_active_and_a_double_press_accepts_it(cx: &mut TestAppContext) {
    let mut editor = editor(cx);
    completion(&mut editor, 5, 3);
    let given = generation(&mut editor);
    let events = editor.events();
    let focus = editor.text_focus();
    let rows = menu_frame(&mut editor).unwrap().rows;
    // The second row lies over the text of row 1, where a press would move the caret.
    editor
        .harness
        .click(rows[2].bounds.center(), Modifiers::none());
    assert_eq!(active(&mut editor), Some(2));
    assert_eq!(editor.selection(), Selection::caret(5));
    assert!(editor.harness.is_focused(&focus));
    assert!(events.take().is_empty());
    editor.harness.double_click(rows[1].bounds.center());
    assert_eq!(
        events.take(),
        [EditorEvent::MenuAccepted {
            generation: given,
            purpose: MenuPurpose::Completion,
            index: 1,
        }]
    );
    assert!(!is_shown(&mut editor));
    assert_eq!(editor.selection(), Selection::caret(5));
    assert!(editor.harness.is_focused(&focus));
}

// ---- the diagnostic actions (28.7) ----

/// `aaaa bbbb cccc dddd` with marks at 5, 10 (two, the same start) and 15.
fn diagnostics(cx: &mut TestAppContext, fixes: [bool; 4]) -> Editor {
    let mut editor = Editor::new(cx, lines(&["aaaa bbbb cccc dddd"]), &[]);
    let text = editor.bytes();
    let marks = [5..9, 10..14, 10..12, 15..19]
        .into_iter()
        .zip(fixes)
        .map(|(range, has_fix)| Mark {
            range,
            style: MarkStyle::Warning,
            label: "경고".into(),
            message: "견본".into(),
            has_fix,
        })
        .collect();
    let decorations = Decorations::new(&text, Vec::new(), marks, false).unwrap();
    let now = generation(&mut editor);
    editor
        .harness
        .update(|widget, _, cx| widget.set_decorations(now, decorations, cx))
        .unwrap();
    editor.select(Selection::caret(0));
    editor
}

#[gpui::test]
fn next_and_previous_diagnostic_go_to_mark_starts_and_wrap(cx: &mut TestAppContext) {
    let mut editor = diagnostics(cx, [false; 4]);
    for (key, wanted) in [
        ("f8", 5),
        ("f8", 10),
        ("f8", 15),
        ("f8", 5),
        ("shift-f8", 15),
        ("shift-f8", 10),
        ("shift-f8", 5),
        ("shift-f8", 15),
    ] {
        assert!(!editor.harness.key(key));
        assert_eq!(editor.selection(), Selection::caret(wanted), "after {key}");
    }
    // A selection collapses at the mark's start.
    editor.select(Selection { anchor: 0, head: 3 });
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::NextDiagnostic, window, cx))
        .unwrap();
    assert_eq!(editor.selection(), Selection::caret(5));
}

#[gpui::test]
fn without_marks_the_diagnostic_actions_do_nothing(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["aaaa bbbb"]), &[]);
    editor.select(Selection::caret(2));
    let events = editor.events();
    for _ in 0..2 {
        for action in [
            EditorAction::NextDiagnostic,
            EditorAction::PreviousDiagnostic,
        ] {
            let answer = editor
                .harness
                .update(|widget, window, cx| widget.perform(action, window, cx));
            assert_eq!(answer, Ok(()));
        }
        assert_eq!(editor.selection(), Selection::caret(2));
        assert!(events.take().is_empty());
        // Decorations without a mark are the same.
        let text = editor.bytes();
        let now = generation(&mut editor);
        let empty = Decorations::new(&text, Vec::new(), Vec::new(), false).unwrap();
        editor
            .harness
            .update(|widget, _, cx| widget.set_decorations(now, empty, cx))
            .unwrap();
    }
}

#[gpui::test]
fn show_quick_fixes_asks_for_the_first_mark_with_a_fix_under_the_caret_or_refuses(
    cx: &mut TestAppContext,
) {
    // Under the caret at 11: marks 1 (10..14) and 2 (10..12); only 2 has a fix.
    let mut editor = diagnostics(cx, [true, false, true, true]);
    editor.select(Selection::caret(11));
    let events = editor.events();
    let now = generation(&mut editor);
    assert!(!editor.harness.key("ctrl-."));
    assert_eq!(
        events.take(),
        [EditorEvent::QuickFixRequested {
            generation: now,
            mark: 2
        }]
    );
    // Nothing fixable under the caret: the key reports, `perform` returns the refusal.
    editor.select(Selection::caret(13));
    let _ = events.take();
    assert!(!editor.harness.key("ctrl-."));
    assert_eq!(
        events.take(),
        [EditorEvent::Rejected(EditorError::NoFixUnderCaret)]
    );
    let answer = editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::ShowQuickFixes, window, cx));
    assert_eq!(answer, Err(EditorError::NoFixUnderCaret));
    assert!(events.take().is_empty());
    // No decorations (a new text drops them): the same refusal at any place.
    let source = Rc::new(lines(&["aaaa bbbb cccc dddd"]));
    editor
        .harness
        .update(|widget, window, cx| widget.set_source(source, SourceChange::Reset, window, cx))
        .unwrap();
    editor.select(Selection::caret(11));
    let answer = editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::ShowQuickFixes, window, cx));
    assert_eq!(answer, Err(EditorError::NoFixUnderCaret));
}
