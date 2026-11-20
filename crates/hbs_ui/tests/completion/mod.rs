//! The editor's menu (contract 28, kit share; S2-CG plan 1.2 "decorations and menu frames";
//! package S2-G1): the menu anchored at a caret place inside the window, its key table,
//! composition that blocks the menu keys, `left_out`, too many items, a note, the events that
//! ask for items and report the choice, and the diagnostic keys. The cases are the list of
//! `hbs_ui.md`, section 28.
//!
//! Until S2-G1 writes this module, it holds the tests of the stage stubs of S2-CGa row 1
//! (plan G-1): `set_menu` and the four language actions refuse with `NotInThisStage`, and
//! their keys report it with `Rejected`. S2-G1 replaces them with the tests above.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::editor::{Editor, lines};
use gpui::TestAppContext;
use hbs_ui::editor::{
    EditorError, EditorEvent, EditorMenu, LANGUAGE_KEYMAP, MenuItem, MenuPurpose, Selection,
};

#[gpui::test]
fn set_menu_is_the_stage_stub(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["main."]), &[]);
    let generation = editor.harness.read(|widget, _| widget.generation());
    let menu = EditorMenu {
        purpose: MenuPurpose::Completion,
        anchor: 5,
        items: vec![MenuItem {
            label: "견본".into(),
            detail: None,
            help: None,
            note: None,
        }]
        .into(),
        left_out: 0,
    };
    let result = editor
        .harness
        .update(|widget, window, cx| widget.set_menu(generation, Some(menu), window, cx));
    assert_eq!(result, Err(EditorError::NotInThisStage));
    assert!(editor.harness.read(|widget, _| widget.menu().is_none()));
    editor.settle();
    assert_eq!(
        editor.harness.read(|widget, _| widget.frame().menu.clone()),
        None
    );
}

#[gpui::test]
fn the_four_language_actions_are_stage_stubs(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab", "cd"]), &[]);
    editor.select(Selection::caret(1));
    for (_, action) in LANGUAGE_KEYMAP {
        let result = editor
            .harness
            .update(|widget, window, cx| widget.perform(action, window, cx));
        assert_eq!(result, Err(EditorError::NotInThisStage), "{action:?}");
    }
    assert_eq!(editor.selection(), Selection::caret(1));
    assert!(editor.host.requests().is_empty());
}

#[gpui::test]
fn the_language_keys_report_the_stage_stub(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    let events = editor.events();
    for (key, _) in LANGUAGE_KEYMAP {
        assert!(!editor.harness.key(key), "`{key}` is taken by the editor");
    }
    let rejected: Vec<EditorEvent> = events.take();
    assert_eq!(
        rejected,
        vec![EditorEvent::Rejected(EditorError::NotInThisStage); LANGUAGE_KEYMAP.len()]
    );
}
