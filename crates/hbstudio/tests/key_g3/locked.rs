//! AC 3 of package KEY-G3 (ADR 0065 decision 1, ACC-7.20): the locked key `Ctrl+Shift+F12` runs
//! the safety action exactly once from the editor's text, from either find field and while the
//! editor's menu is shown, also while a chord's first key waits there and while a find field
//! composes; with every user key file of `fixtures/s12/keymap/` and one made here that tries to
//! give the locked key to an editor action in each editor context. No row of that file is
//! applied. Each state is its own test, so the state that breaks names itself.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{EntityInputHandler, TestAppContext};
use hbs_keymap::{RowOutcome, RowReason};
use hbs_ui::editor::{EditorAction, EditorMenu, MenuItem, MenuPurpose};
use hbs_workspace::DocumentId;

use super::{focus_field, launch_on_text, perform, widget};
use crate::scenario::{caret_at, focus_view, menu};
use crate::support::{AppHarness, ScratchApp};

/// A key file that gives the locked key to an editor action in each of the editor's contexts,
/// and as the second key of a chord in the text.
const EDITOR_LOCKED: &[u8] = b"version = 1\n\n[[bind]]\nkey = \"ctrl-shift-f12\"\naction = \"editor.select_all\"\ncontext = \"Editor\"\n\n[[bind]]\nkey = \"ctrl-shift-f12\"\naction = \"editor.menu.accept\"\ncontext = \"EditorMenu\"\n\n[[bind]]\nkey = \"ctrl-shift-f12\"\naction = \"editor.find.close\"\ncontext = \"FindBar\"\n\n[[bind]]\nkey = \"ctrl-shift-f12\"\naction = \"editor.find.next\"\ncontext = \"FindQuery\"\n\n[[bind]]\nkey = \"ctrl-shift-f12\"\naction = \"editor.find.replace\"\ncontext = \"FindReplacement\"\n\n[[bind]]\nkey = \"ctrl-k ctrl-shift-f12\"\naction = \"editor.undo\"\ncontext = \"Editor\"\n\n[[bind]]\nkey = \"Shift-Ctrl-F12\"\naction = \"editor.move.left\"\n";

/// The user key files: every one of the fixture folder and [`EDITOR_LOCKED`].
fn key_files() -> Vec<(String, Vec<u8>)> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s12/keymap");
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with(".keymap.toml"))
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        16,
        "the sixteen key files of hbs_keymap.md 13.2"
    );
    files.push(("editor-locked (made here)".into(), EDITOR_LOCKED.to_vec()));
    files
}

/// Counts the runs of the safety action from now on (the newest global handler runs first and
/// stops there, as the assembly's own does).
fn count_make_safe(h: &mut AppHarness) -> Rc<Cell<u32>> {
    let hits = Rc::new(Cell::new(0));
    let count = hits.clone();
    h.cx.update(|app| {
        app.on_action(move |_: &hbs_shell::MakeSafe, _| count.set(count.get() + 1));
    });
    hits
}

/// Runs `case` for each key file on a new app with the text of the editor focused.
fn each_file(case: impl Fn(&str, &mut AppHarness, DocumentId, &Rc<Cell<u32>>)) {
    for (name, bytes) in key_files() {
        let cx = TestAppContext::single();
        let scratch = ScratchApp::new("key-g3-locked");
        let (mut h, id) = launch_on_text(&cx, &scratch, Some(&bytes));
        let hits = count_make_safe(&mut h);
        case(&name, &mut h, id, &hits);
        drop(h);
        scratch.finish();
    }
}

/// Presses the locked key in the main window, alone and after `ctrl-k` (a chord's first key:
/// the editor's `ctrl-k ctrl-c` and the shell's chords), and checks each runs the safety action
/// once and leaves no wait. `before` is the count before. The chord waits in every file, also
/// one that binds `ctrl-k` itself (`prefix.keymap.toml`): every chord is registered after every
/// one-key binding (fix round 1, F2).
fn press_locked(name: &str, state: &str, h: &mut AppHarness, hits: &Rc<Cell<u32>>, before: u32) {
    h.main_window().key("ctrl-shift-f12");
    h.settle();
    assert_eq!(hits.get(), before + 1, "{name}: {state}");
    h.main_window().key("ctrl-k");
    let waiting = h
        .main_window()
        .update(|w, _| w.pending_input_keystrokes().map(<[_]>::len));
    assert_eq!(waiting, Some(1), "{name}: {state}: the chord waits");
    h.main_window().key("ctrl-shift-f12");
    h.settle();
    assert_eq!(hits.get(), before + 2, "{name}: {state}, after ctrl-k");
    let waiting = h
        .main_window()
        .update(|w, _| w.pending_input_keystrokes().is_some());
    assert!(!waiting, "{name}: {state}: the wait ended");
}

/// The editor's text has focus. Catches an editor binding or the editor's protection that takes
/// the locked key, and a chord of the editor that swallows it.
#[test]
fn the_locked_key_runs_once_from_the_editors_text() {
    each_file(|name, h, id, hits| {
        caret_at(h, id, 2);
        focus_view(h, id);
        press_locked(name, "text", h, hits, 0);
        assert_eq!(
            crate::scenario::text(h, id).as_str(),
            "ab ab ab\n",
            "{name}: no editor action ran"
        );
    });
}

/// The find bar's query field, then its replacement field, has focus; then the query field
/// composes. Catches a find binding, the field's edit-key protection or the composing protection
/// that takes the locked key.
#[test]
fn the_locked_key_runs_once_from_the_find_fields() {
    each_file(|name, h, id, hits| {
        perform(h, id, EditorAction::OpenReplace);
        focus_field(h, id, 0);
        press_locked(name, "query", h, hits, 0);
        focus_field(h, id, 1);
        press_locked(name, "replacement", h, hits, 2);
        focus_field(h, id, 0);
        let editor = widget(h, id);
        let query = h.cx.read(|cx| editor.read(cx).find_inputs()[0].clone());
        let mut main = h.main_window();
        main.update(|window, cx| {
            query.update(cx, |q, cx| {
                q.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx)
            })
        });
        main.draw();
        main.key("ctrl-shift-f12");
        drop(main);
        assert_eq!(hits.get(), 5, "{name}: composing query");
        assert_eq!(
            h.cx.read(|cx| query.read(cx).composition().map(str::to_owned)),
            Some("한".to_owned()),
            "{name}: the composition stays"
        );
    });
}

/// The editor's menu is shown: the completion menu (the owner's `set_menu`), then the context
/// menu (`show_context_menu`), each in the `menu` context. The locked key runs the safety action
/// once alone and once after `ctrl-k` waits, and the menu stays. Catches a menu binding that
/// takes the locked key, and a chord's wait over a menu that swallows it.
#[test]
fn the_locked_key_runs_once_while_the_editors_menu_is_shown() {
    each_file(|name, h, id, hits| {
        let editor = widget(h, id);
        let mut main = h.main_window();
        main.update(|window, cx| {
            editor.update(cx, |e, cx| {
                let menu = EditorMenu {
                    purpose: MenuPurpose::Completion,
                    anchor: e.selection().head,
                    items: vec![MenuItem {
                        label: "항목".into(),
                        detail: None,
                        help: None,
                        note: None,
                    }]
                    .into(),
                    left_out: 0,
                };
                let generation = e.generation();
                assert_eq!(e.set_menu(generation, Some(menu), window, cx), Ok(true));
            })
        });
        main.draw();
        drop(main);
        assert_eq!(
            menu(h, id).map(|m| m.purpose),
            Some(MenuPurpose::Completion),
            "{name}"
        );
        press_locked(name, "completion menu", h, hits, 0);
        assert!(menu(h, id).is_some(), "{name}: the completion menu stays");
        let mut main = h.main_window();
        main.update(|_, cx| {
            editor.update(cx, |e, cx| {
                let items = e.clipboard_items(cx);
                let (generation, at) = (e.generation(), e.selection().head);
                e.show_context_menu(generation, at, items, cx).unwrap()
            })
        });
        main.draw();
        drop(main);
        assert_eq!(
            menu(h, id).map(|m| m.purpose),
            Some(MenuPurpose::Context),
            "{name}"
        );
        press_locked(name, "context menu", h, hits, 2);
        assert!(menu(h, id).is_some(), "{name}: the context menu stays");
    });
}

/// No row of [`EDITOR_LOCKED`] is applied, each for `locked-key`: the registered table is the
/// default one and the apply function's check holds. Catches a row that gives the locked key to
/// an editor action in a deeper context than the locked binding's.
#[gpui::test]
fn no_row_gives_the_locked_key_to_an_editor_action(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-locked-rows");
    let (h, _) = launch_on_text(cx, &scratch, Some(EDITOR_LOCKED));
    let table = h.read(|a, _| a.registered_keys().table.clone());
    assert_eq!(table.rows().len(), 7);
    for row in table.rows() {
        assert!(
            matches!(
                row,
                RowOutcome::NotApplied {
                    reason: RowReason::LockedKey,
                    ..
                }
            ),
            "{row:?}"
        );
    }
    assert_eq!(table.bindings(), crate::key_g1::default_table().bindings());
    assert!(h.cx.read(hbstudio::locked_key_check).is_ok());
    drop(h);
    scratch.finish();
}
