//! Package KEY-G3 (contract change KEY-C; `hbs_ui.md` KEY-C 3, `hbstudio.md` KEY-C 2 and 8,
//! ACC-7.20, ACC-7.21): the keys of the editor, its find bar and its menu are the effective
//! table's. A key file's rows for editor actions are applied and act in the editor; an `unbind`
//! of an editor default takes the key away there; a deeper editor context outranks its ancestor
//! whatever the file's order; the locked key reaches the safety action from the text, the find
//! fields and a shown menu, and no row gives it to an editor action; the key editor changes the
//! editor's rows as any other.

mod fix1;
mod locked;

use gpui::{Focusable, TestAppContext};
use hbs_keymap::{BindingSource, RowOutcome};
use hbs_ui::editor::{EditorAction, FindStatus, MenuPurpose};
use hbs_view_settings::{KeyButton, KeyCommand, SettingsView};
use hbs_workspace::DocumentId;

use crate::key_g1::launch_with;
use crate::scenario::{caret_at, focus_view, frame, menu, text, view};
use crate::start::{open, open_project};
use crate::support::{AppHarness, ScratchApp};

/// The text every case edits: three matches of `ab` for the find bar.
const TEXT: &[u8] = b"ab ab ab\n";

/// The app started over `scratch` with `key_file`, the project open, the document
/// `notes/keys.md` (holding [`TEXT`]) open and its text focused.
pub(crate) fn launch_on_text(
    cx: &TestAppContext,
    scratch: &ScratchApp,
    key_file: Option<&[u8]>,
) -> (AppHarness, DocumentId) {
    let mut h = launch_with(cx, scratch, key_file);
    open_project(&mut h, scratch);
    let path = scratch.project_path("notes/keys.md");
    scratch.write(&path, TEXT);
    let id = open(&mut h, &path);
    focus_view(&mut h, id);
    (h, id)
}

/// The widget of the document `id`'s view.
pub(crate) fn widget(
    h: &AppHarness,
    id: DocumentId,
) -> gpui::Entity<hbs_ui::editor::DocumentEditor> {
    let view = view(h, id);
    h.cx.read(|cx| hbs_view_source::fixtures::widget::editor_of(view.read(cx)))
}

/// Runs `action` on the widget of `id` as its owner does, in the main window.
pub(crate) fn perform(h: &mut AppHarness, id: DocumentId, action: EditorAction) {
    let editor = widget(h, id);
    let mut main = h.main_window();
    main.update(|window, cx| editor.update(cx, |e, cx| e.perform(action, window, cx)))
        .unwrap();
    main.draw();
}

/// Moves focus to the find field `index` (0 the query, 1 the replacement) of `id`.
pub(crate) fn focus_field(h: &mut AppHarness, id: DocumentId, index: usize) {
    let editor = widget(h, id);
    let mut main = h.main_window();
    let handle = main.update(|_, cx| editor.read(cx).find_inputs()[index].focus_handle(cx));
    main.focus(&handle);
    assert!(main.is_focused(&handle));
}

/// The active match of the find bar of `id` and the number of matches, in a frame drawn now.
fn matches(h: &mut AppHarness, id: DocumentId) -> Option<(usize, usize)> {
    h.main_window().draw();
    match frame(h, id).editor().find_status {
        FindStatus::Matches { active, total, .. } => Some((active, total)),
        _ => None,
    }
}

/// AC 1 and 2: a key file's rows for an editor action (a deletion in `Editor`, the next match in
/// `FindQuery`, the menu's accept in `EditorMenu`) and its `unbind` of the deletion's default
/// `backspace` are applied, nothing is refused, and in the editor each new key does its action
/// while the removed key does nothing. Catches a file refused for its editor rows (the branch
/// before KEY-G3), a new key that does not reach the widget, the bar or the menu, and a removed
/// default that still edits.
#[gpui::test]
fn a_key_files_editor_rows_are_applied_and_act_in_the_editor(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-rows");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-alt-d\"\naction = \"editor.delete.backward\"\ncontext = \"Editor\"\n\n[[bind]]\nkey = \"ctrl-alt-n\"\naction = \"editor.find.next\"\ncontext = \"FindQuery\"\n\n[[bind]]\nkey = \"ctrl-alt-j\"\naction = \"editor.menu.accept\"\ncontext = \"EditorMenu\"\n\n[[unbind]]\nkey = \"backspace\"\naction = \"editor.delete.backward\"\ncontext = \"Editor\"\n";
    let (mut h, id) = launch_on_text(cx, &scratch, Some(file));
    assert_eq!(h.read(|a, _| a.key_refusal().cloned()), None);
    let table = h.read(|a, _| a.registered_keys().table.clone());
    assert!(
        table
            .rows()
            .iter()
            .all(|row| matches!(row, RowOutcome::Applied(_))),
        "{:?}",
        table.rows()
    );
    // The text: the removed key does nothing, the new one deletes.
    caret_at(&mut h, id, 2);
    focus_view(&mut h, id);
    h.main_window().key("backspace");
    h.settle();
    assert_eq!(
        text(&h, id).as_str(),
        "ab ab ab\n",
        "the removed key edits nothing"
    );
    h.main_window().key("ctrl-alt-d");
    h.settle();
    assert_eq!(text(&h, id).as_str(), "a ab ab\n");
    // The find bar: the new key steps to the next match from the query field.
    perform(&mut h, id, EditorAction::OpenFind);
    let editor = widget(&h, id);
    let mut main = h.main_window();
    main.update(|window, cx| {
        let query = editor.read(cx).find_inputs()[0].clone();
        // The whole field: opening the bar may have put the word at the caret in it.
        query.update(cx, |q, cx| {
            let all = q.value().encode_utf16().count();
            gpui::EntityInputHandler::replace_text_in_range(q, Some(0..all), "ab", window, cx)
        });
    });
    drop(main);
    h.settle();
    focus_field(&mut h, id, 0);
    let (before, total) =
        matches(&mut h, id).unwrap_or_else(|| panic!("{:?}", frame(&h, id).editor().find_status));
    assert_eq!(total, 2);
    h.main_window().key("ctrl-alt-n");
    h.settle();
    assert_eq!(matches(&mut h, id), Some(((before + 1) % total, total)));
    h.main_window().key("escape");
    h.settle();
    // The menu: the new key accepts its active item (select all, the first that can be chosen).
    caret_at(&mut h, id, 0);
    focus_view(&mut h, id);
    h.cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
    h.main_window().key("shift-f10");
    h.settle();
    assert_eq!(menu(&h, id).map(|m| m.purpose), Some(MenuPurpose::Context));
    h.main_window().key("ctrl-alt-j");
    h.settle();
    assert!(menu(&h, id).is_none(), "accepted");
    let all = text(&h, id).as_str().len();
    assert_eq!(frame(&h, id).selection().range(), 0..all);
    drop(h);
    scratch.finish();
}

/// `hbs_keymap.md` 4 and 10 (`shadowed`): `EditorMenu` is `menu` beside `HbsEditor` on one
/// element, and outranks `Editor` there whatever the key file's order. The file gives `ctrl-alt-j`
/// first to the menu's accept, then to the text's document end: with the menu shown the key
/// accepts (select all), without it the caret goes to the end. Catches a registration in the
/// file's order, where the later `Editor` row would win over the shown menu.
#[gpui::test]
fn the_menu_outranks_the_text_whatever_the_files_order(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-menu-first");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-alt-j\"\naction = \"editor.menu.accept\"\ncontext = \"EditorMenu\"\n\n[[bind]]\nkey = \"ctrl-alt-j\"\naction = \"editor.move.document_end\"\ncontext = \"Editor\"\n";
    let (mut h, id) = launch_on_text(cx, &scratch, Some(file));
    assert_eq!(h.read(|a, _| a.key_refusal().cloned()), None);
    let all = text(&h, id).as_str().len();
    caret_at(&mut h, id, 0);
    focus_view(&mut h, id);
    h.cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
    h.main_window().key("shift-f10");
    h.settle();
    assert!(menu(&h, id).is_some());
    h.main_window().key("ctrl-alt-j");
    h.settle();
    assert!(menu(&h, id).is_none());
    assert_eq!(
        frame(&h, id).selection().range(),
        0..all,
        "the menu accepted"
    );
    caret_at(&mut h, id, 0);
    focus_view(&mut h, id);
    h.main_window().key("ctrl-alt-j");
    h.settle();
    assert_eq!(
        frame(&h, id).selection().range(),
        all..all,
        "the text moved"
    );
    drop(h);
    scratch.finish();
}

/// AC 4 (`hbs_keymap.md` 12.1 and 8.1): in the key editor the editor's rows are `기본`, not
/// `고정`, and their commands are on; [키 바꾸기] records a key for `editor.delete.backward` that
/// replaces `backspace` in the file and in the editor, [기본값으로] takes the rows away again. A
/// component key (`up`) cannot be recorded for an editor action, and the confirmation's `escape`
/// of the review stays `고정`. Catches editor rows left fixed, a recording of an editor key that
/// is refused or not registered, and a component key given to the editor.
#[gpui::test]
fn the_key_editor_changes_the_editors_rows(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-key-editor");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let (mut h, id) = launch_on_text(cx, &scratch, None);
    let view = key_editor(&mut h);
    let rows = key_frame(&mut h, &view).shown_rows();
    let editor_rows: Vec<_> = rows
        .iter()
        .filter(|row| row.id.starts_with("editor."))
        .collect();
    assert_eq!(
        editor_rows.len(),
        82,
        "every default of the editor's tables"
    );
    assert!(
        editor_rows
            .iter()
            .all(|row| row.source.as_deref() == Some("기본")),
        "{editor_rows:?}"
    );
    let fixed: Vec<_> = rows
        .iter()
        .filter(|row| row.source.as_deref() == Some("고정"))
        .map(|row| row.id.to_string())
        .collect();
    assert_eq!(fixed, ["review.cancel_confirmation"]);
    select_row(&mut h, &view, "editor.delete.backward", "backspace");
    let editor = key_frame(&mut h, &view);
    for command in [KeyCommand::Change, KeyCommand::Add, KeyCommand::Remove] {
        let button = editor.button(KeyButton::Row(command)).expect("the button");
        assert_eq!(button.disabled, None, "{command:?}");
    }
    // A component key is no key of a recording.
    press_button(&mut h, &view, KeyButton::Row(KeyCommand::Change));
    h.settings_window().key("up");
    h.settle();
    let recorder = key_frame(&mut h, &view).recorder.expect("recording");
    assert_eq!(recorder.refused.as_deref(), Some("부품의 키"));
    h.settings_window().key("escape");
    h.settle();
    // [키 바꾸기] with `ctrl-alt-d`.
    select_row(&mut h, &view, "editor.delete.backward", "backspace");
    press_button(&mut h, &view, KeyButton::Row(KeyCommand::Change));
    let mut settings = h.settings_window();
    settings.key("ctrl-alt-d");
    settings.key("enter");
    drop(settings);
    h.settle();
    let table = h.read(|a, _| a.registered_keys().table.clone());
    let delete: Vec<(String, BindingSource)> = table
        .bindings()
        .iter()
        .filter(|b| b.action.as_str() == "editor.delete.backward")
        .map(|b| (b.keys.canonical(), b.source))
        .collect();
    assert_eq!(
        delete,
        [
            ("shift-backspace".to_owned(), BindingSource::Default),
            ("ctrl-alt-d".to_owned(), BindingSource::User)
        ]
    );
    caret_at(&mut h, id, 2);
    focus_view(&mut h, id);
    h.main_window().key("backspace");
    h.settle();
    assert_eq!(text(&h, id).as_str(), "ab ab ab\n");
    h.main_window().key("ctrl-alt-d");
    h.settle();
    assert_eq!(text(&h, id).as_str(), "a ab ab\n");
    // [기본값으로]: the default table again.
    select_row(&mut h, &view, "editor.delete.backward", "ctrl-alt-d");
    press_button(&mut h, &view, KeyButton::Row(KeyCommand::Reset));
    h.settle();
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert_eq!(*registered, *crate::key_g1::default_table());
    drop(h);
    scratch.finish();
}

/// The key editor of the open settings window: opened with `키: 키 편집기 열기`, drawn.
fn key_editor(h: &mut AppHarness) -> gpui::Entity<SettingsView> {
    let shell = crate::start::shell(h);
    let mut main = h.main_window();
    main.update(|window, cx| {
        shell.update(cx, |s, cx| {
            s.run_command(hbstudio::KEYMAP_OPEN, window, cx).unwrap()
        })
    });
    drop(main);
    h.settle();
    let view = h.read(|a, _| a.settings_view().expect("the settings window"));
    h.settings_window().draw();
    view
}

fn key_frame(
    h: &mut AppHarness,
    view: &gpui::Entity<SettingsView>,
) -> hbs_view_settings::KeyEditorFrame {
    h.settings_window().draw();
    h.cx.read(|cx| view.read(cx).frame(cx))
        .keys
        .expect("the key editor is drawn")
}

/// Selects the first row of `action` with `written` keys.
fn select_row(h: &mut AppHarness, view: &gpui::Entity<SettingsView>, action: &str, written: &str) {
    let label = hbs_ui::key_label(written);
    let at = key_frame(h, view)
        .shown_rows()
        .iter()
        .position(|row| row.id == action && row.keys == label)
        .unwrap_or_else(|| panic!("no row {action} {written}"));
    let mut settings = h.settings_window();
    settings.update(|window, cx| view.update(cx, |v, cx| v.select_key_row(at, window, cx)));
    settings.draw();
}

fn press_button(h: &mut AppHarness, view: &gpui::Entity<SettingsView>, button: KeyButton) {
    let mut settings = h.settings_window();
    settings.update(|window, cx| view.update(cx, |v, cx| v.press_key_button(button, window, cx)));
    settings.draw();
}
