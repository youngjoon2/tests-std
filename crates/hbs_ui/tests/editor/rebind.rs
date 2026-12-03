//! Package KEY-G3 (`hbs_ui.md` KEY-C 3 and 5): the keys of the editor, its find bar and its menu
//! are the registered bindings of their actions, not the kit's tables. A key the registration
//! gives an editor action runs it; a default key it leaves out does nothing in the editor; the
//! find bar's and the menu's keys run in their contexts; no editor key runs while the text
//! composes. The registration here is the one the assembly's apply function makes: the editor's
//! default rows with some left out and others added, through `replace_key_bindings`.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use super::{Editor, lines};
use gpui::{Focusable, KeyBinding, TestAppContext};
use hbs_ui::{
    editor::{
        EDITOR_KEY_CONTEXTS, EditKind, EditorAction, EditorEvent, EditorMenu, FindMatches,
        FindRequest, FindStatus, MenuItem, MenuPurpose, Selection, editor_default_rows,
        editor_key_binding,
    },
    fixtures::text::HostCall,
    replace_key_bindings,
};

/// The gpui predicate of a context name of `hbs_keymap.md` 4, as the kit names it.
fn predicate(context: &str) -> &'static str {
    EDITOR_KEY_CONTEXTS
        .iter()
        .find(|(name, _)| *name == context)
        .map(|(_, predicate)| *predicate)
        .unwrap()
}

/// Registers the editor's default rows but `removed` (`(keys, id)`), then `added`
/// (`(keys, id, context name)`), as the app's bindings with the kit's protection.
fn rebind(editor: &mut Editor, removed: &[(&str, &str)], added: &[(&str, &str, &str)]) {
    editor.harness.cx.update(|_, cx| {
        let mut bindings: Vec<KeyBinding> = editor_default_rows()
            .into_iter()
            .filter(|row| !removed.contains(&(row.keys, row.id)))
            .map(|row| editor_key_binding(row.id, row.keys, predicate(row.context), cx).unwrap())
            .collect();
        for (keys, id, context) in added {
            bindings.push(editor_key_binding(id, keys, predicate(context), cx).unwrap());
        }
        replace_key_bindings(cx, bindings, &[]).unwrap();
    });
    editor.harness.draw();
}

/// A key file's key for an editor action runs it, and a default key the registration leaves out
/// (`backspace` of `editor.delete.backward`) does nothing in the text and goes on; the action's
/// other default key (`shift-backspace`) still runs it. Catches a widget that still reads its own
/// table (the removed key would delete), a new key that does not reach the widget, and a removal
/// that takes every key of the action.
#[gpui::test]
fn a_new_key_runs_its_editor_action_and_a_removed_default_does_not(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab cd"]), &[]);
    editor.select(Selection::caret(5));
    rebind(
        &mut editor,
        &[("backspace", "editor.delete.backward")],
        &[("ctrl-alt-d", "editor.delete.backward", "Editor")],
    );
    assert!(editor.harness.key("backspace"), "the removed key goes on");
    editor.settle();
    assert_eq!(editor.bytes(), "ab cd");
    assert!(editor.host.requests().is_empty());
    assert!(
        !editor.harness.key("ctrl-alt-d"),
        "the widget takes the new key"
    );
    editor.settle();
    assert_eq!(editor.bytes(), "ab c");
    editor.harness.key("shift-backspace");
    editor.settle();
    assert_eq!(editor.bytes(), "ab ");
    let kinds: Vec<EditKind> = editor
        .host
        .requests()
        .into_iter()
        .filter_map(|call| match call {
            HostCall::Edit { request, .. } => Some(request.kind),
            HostCall::History { .. } => None,
        })
        .collect();
    assert_eq!(kinds, [EditKind::Delete, EditKind::Delete]);
}

/// The find bar's keys are bindings of its fields' contexts: a new key of `editor.find.next` in
/// `FindQuery` steps to the next match from the query field, and the removed `enter` of the
/// query field steps no more (the field's own key then takes it). Catches a bar that still reads
/// its own table, and a binding of the bar's contexts that the field's edit-key protection hides.
#[gpui::test]
fn a_new_find_key_acts_in_its_field_and_a_removed_one_does_not(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab ab ab"]), &[]);
    editor.select(Selection::caret(3));
    rebind(
        &mut editor,
        &[("enter", "editor.find.next")],
        &[("ctrl-alt-n", "editor.find.next", "FindQuery")],
    );
    editor
        .harness
        .update(|widget, window, cx| widget.perform(EditorAction::OpenFind, window, cx))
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
    let input = editor
        .harness
        .read(|widget, _| widget.find_inputs()[0].clone());
    let focus = editor.harness.read(|_, cx| input.read(cx).focus_handle(cx));
    editor.harness.focus(&focus);
    let active = |editor: &mut Editor| match editor.harness.read(|w, _| w.frame().find_status) {
        FindStatus::Matches { active, .. } => Some(active),
        _ => None,
    };
    assert_eq!(active(&mut editor), Some(1));
    editor.harness.key("enter");
    editor.settle();
    assert_eq!(
        active(&mut editor),
        Some(1),
        "the removed key steps no more"
    );
    assert!(
        !editor.harness.key("ctrl-alt-n"),
        "the bar takes the new key"
    );
    editor.settle();
    assert_eq!(active(&mut editor), Some(2));
    assert_eq!(editor.selection(), Selection { anchor: 6, head: 8 });
}

/// The menu's keys are bindings of `EditorMenu`: a new key of `editor.menu.accept` accepts the
/// active item, and with the menu's `enter` removed the text's `enter` (a new line) runs instead.
/// Catches a menu that still reads its own table, and a menu binding active without a menu.
#[gpui::test]
fn a_new_menu_key_accepts_and_a_removed_one_leaves_the_key_to_the_text(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    editor.select(Selection::caret(2));
    rebind(
        &mut editor,
        &[("enter", "editor.menu.accept")],
        &[("ctrl-alt-j", "editor.menu.accept", "EditorMenu")],
    );
    let show = |editor: &mut Editor| {
        let generation = editor.harness.read(|widget, _| widget.generation());
        let anchor = editor.selection().head;
        let menu = EditorMenu {
            purpose: MenuPurpose::Completion,
            anchor,
            items: vec![MenuItem {
                label: "항목".into(),
                detail: None,
                help: None,
                note: None,
            }]
            .into(),
            left_out: 0,
        };
        let shown = editor
            .harness
            .update(|widget, window, cx| widget.set_menu(generation, Some(menu), window, cx));
        assert_eq!(shown, Ok(true));
        editor.settle();
    };
    // Without a menu the new key does nothing and goes on.
    let events = editor.events();
    assert!(editor.harness.key("ctrl-alt-j"));
    editor.settle();
    assert!(events.take().is_empty());
    show(&mut editor);
    editor.harness.key("enter");
    editor.settle();
    assert_eq!(editor.bytes(), "ab\n", "the text's enter ran");
    let taken = events.take();
    assert!(
        !taken
            .iter()
            .any(|e| matches!(e, EditorEvent::MenuAccepted { .. })),
        "{taken:?}"
    );
    show(&mut editor);
    assert!(!editor.harness.key("ctrl-alt-j"));
    editor.settle();
    let taken = events.take();
    assert!(
        taken
            .iter()
            .any(|e| matches!(e, EditorEvent::MenuAccepted { index: 0, .. })),
        "{taken:?}"
    );
}

/// While the text composes, a key file's key for an editor action does not run it (the kit's
/// composing protection covers every registered key) and the composition stays. Catches a new
/// editor key that acts on a composing text.
#[gpui::test]
fn no_editor_key_acts_while_the_text_composes(cx: &mut TestAppContext) {
    let mut editor = Editor::new(cx, lines(&["ab"]), &[]);
    editor.select(Selection::caret(2));
    rebind(
        &mut editor,
        &[],
        &[("ctrl-alt-d", "editor.delete.backward", "Editor")],
    );
    let part = editor.harness.part.clone();
    editor.harness.mark(&part, None, "ㅎ", Some(1..1));
    editor.harness.draw();
    editor.harness.key("ctrl-alt-d");
    editor.settle();
    assert_eq!(editor.bytes(), "ab");
    assert!(editor.host.requests().is_empty());
    assert_eq!(
        editor
            .harness
            .read(|widget, _| widget.composition().map(str::to_owned)),
        Some("ㅎ".to_owned())
    );
}
