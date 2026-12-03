//! Fix round 1 of package KEY-G3 (judgment J168): what is registered is what the table says
//! runs. A binding another one beats never runs, also when the winner goes on (F1); a chord
//! whose first key is another binding's whole key waits for its second key in every order of
//! registration and depth, and the short one runs after gpui's 1 s (F2, `hbs_keymap.md` 10
//! `prefix`); the context menu shows the registered keys (F3).

use std::time::Duration;

use gpui::TestAppContext;
use hbs_keymap::{ConflictKind, KeySequence};
use hbs_ui::editor::FindStatus;

use super::{launch_on_text, widget};
use crate::key_g1::{app_bindings, launch_with, strokes};
use crate::scenario::{caret_at, focus_view, frame, text};
use crate::support::{AppHarness, ScratchApp};

/// Past gpui's wait for a chord's second key (`PENDING_INPUT_TIMEOUT`, 1 s).
const PAST_THE_WAIT: Duration = Duration::from_millis(1_100);

/// The UI font size the settings hold now (the zoom counts).
fn ui_size(h: &AppHarness) -> Option<u32> {
    h.read(|a, cx| {
        match &a.models().settings().read(cx).snapshot().values
            [hbs_workspace::SettingKey::UiFontSize.index()]
        {
            hbs_workspace::SettingState::Set(hbs_workspace::SettingValue::Px(px)) => Some(*px),
            _ => None,
        }
    })
}

/// How many keys wait in the main window.
fn waiting(h: &mut AppHarness) -> Option<usize> {
    h.main_window()
        .update(|w, _| w.pending_input_keystrokes().map(<[_]>::len))
}

/// Lets gpui's wait for a second key run out, and the work it starts end.
fn past_the_wait(h: &mut AppHarness) {
    h.cx.executor().advance_clock(PAST_THE_WAIT);
    h.settle();
}

/// F1: a key file gives `ctrl-z` to `editor.find.next` in `Editor`, so the default undo's
/// `ctrl-z` is beaten (`overridden`). The beaten binding is not registered, and with the find bar
/// hidden (the winner goes on) `ctrl-z` in the text undoes nothing. Catches a beaten binding
/// that runs when the binding that beats it goes on.
#[gpui::test]
fn a_beaten_editor_binding_does_not_run_when_the_winner_goes_on(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-fix1-beaten");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-z\"\naction = \"editor.find.next\"\ncontext = \"Editor\"\n";
    let (mut h, id) = launch_on_text(cx, &scratch, Some(file));
    let table = h.read(|a, _| a.registered_keys().table.clone());
    let undo = KeySequence::parse("ctrl-z").unwrap();
    let beaten = table.conflicts().iter().any(|c| {
        let loser = &table.bindings()[c.second];
        c.kind == ConflictKind::Overridden
            && loser.keys == undo
            && loser.action.as_str() == "editor.undo"
    });
    assert!(beaten, "{:?}", table.conflicts());
    let registered = h.cx.read(app_bindings);
    let editor = (
        strokes("ctrl-z"),
        "editor editor.undo".to_owned(),
        "HbsEditor".to_owned(),
    );
    assert!(
        !registered.contains(&editor),
        "the beaten undo is not registered"
    );
    caret_at(&mut h, id, 2);
    focus_view(&mut h, id);
    h.main_window().key("backspace");
    h.settle();
    assert_eq!(text(&h, id).as_str(), "a ab ab\n");
    h.main_window().key("ctrl-z");
    h.settle();
    assert_eq!(
        text(&h, id).as_str(),
        "a ab ab\n",
        "the beaten undo did not run"
    );
    drop(h);
    scratch.finish();
}

/// F2, one context: a key file binds `ctrl-k` in `Shell` (after the default chord
/// `ctrl-k ctrl-s` in the table). `ctrl-k` waits; `ctrl-s` runs the chord (the key editor's
/// window opens) and not the short key; `ctrl-k` alone runs the short key once after the wait.
/// Catches a later short binding that runs at once and leaves the chord unreachable.
#[gpui::test]
fn a_later_key_on_a_chords_prefix_waits_for_the_chord(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-fix1-same");
    scratch.write(&scratch.settings_file(), b"ui_font_size = 14\n");
    let file =
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-k\"\naction = \"shell.zoom.in\"\ncontext = \"Shell\"\n";
    let mut h = launch_with(cx, &scratch, Some(file));
    let size = ui_size(&h);
    h.main_window().key("ctrl-k");
    assert_eq!(waiting(&mut h), Some(1), "the chord waits");
    h.main_window().key("ctrl-s");
    h.settle();
    assert!(
        h.read(|a, _| a.settings_window()).is_some(),
        "the chord ran"
    );
    assert_eq!(ui_size(&h), size, "the short key did not run");
    h.main_window().key("ctrl-k");
    assert_eq!(waiting(&mut h), Some(1));
    past_the_wait(&mut h);
    assert_eq!(waiting(&mut h), None);
    assert_eq!(ui_size(&h), size.map(|px| px + 1), "the short key ran once");
    drop(h);
    scratch.finish();
}

/// F2, the short key deeper: a key file binds the chord `ctrl-f ctrl-x` in `Shell`, whose first
/// key is the editor's `ctrl-f` (find). In the text `ctrl-f` waits; `ctrl-x` runs the chord (the
/// zoom) and neither the find nor the cut; `ctrl-f` alone opens the find bar after the wait.
/// Catches a deeper short binding that runs at once and leaves the chord unreachable in the
/// editor.
#[gpui::test]
fn a_shell_chord_on_an_editor_keys_prefix_waits_in_the_editor(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-fix1-deeper");
    scratch.write(&scratch.settings_file(), b"ui_font_size = 14\n");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-f ctrl-x\"\naction = \"shell.zoom.in\"\ncontext = \"Shell\"\n";
    let (mut h, id) = launch_on_text(cx, &scratch, Some(file));
    let size = ui_size(&h);
    let hidden = |h: &mut AppHarness| {
        h.main_window().draw();
        frame(h, id).editor().find_status == FindStatus::Hidden
    };
    h.main_window().key("ctrl-f");
    assert_eq!(waiting(&mut h), Some(1), "the chord waits in the text");
    h.main_window().key("ctrl-x");
    h.settle();
    assert_eq!(ui_size(&h), size.map(|px| px + 1), "the chord ran");
    assert!(hidden(&mut h), "the find did not run");
    assert_eq!(text(&h, id).as_str(), "ab ab ab\n", "the cut did not run");
    focus_view(&mut h, id);
    h.main_window().key("ctrl-f");
    assert_eq!(waiting(&mut h), Some(1));
    past_the_wait(&mut h);
    assert!(!hidden(&mut h), "the find ran after the wait");
    assert_eq!(ui_size(&h), size.map(|px| px + 1));
    drop(h);
    scratch.finish();
}

/// F2, the chord deeper: a key file binds `ctrl-k` in `Shell` and the chord `ctrl-k ctrl-d` to
/// the deletion in `Editor`. In the text `ctrl-k` waits; `ctrl-d` deletes and the zoom does not
/// run; `ctrl-k` alone runs the zoom once after the wait. Catches a shallower short binding that
/// cuts the editor's chord off.
#[gpui::test]
fn an_editor_chord_on_a_shell_keys_prefix_waits_in_the_editor(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-fix1-shallower");
    scratch.write(&scratch.settings_file(), b"ui_font_size = 14\n");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k\"\naction = \"shell.zoom.in\"\ncontext = \"Shell\"\n\n[[bind]]\nkey = \"ctrl-k ctrl-d\"\naction = \"editor.delete.backward\"\ncontext = \"Editor\"\n";
    let (mut h, id) = launch_on_text(cx, &scratch, Some(file));
    let size = ui_size(&h);
    caret_at(&mut h, id, 2);
    focus_view(&mut h, id);
    h.main_window().key("ctrl-k");
    assert_eq!(waiting(&mut h), Some(1), "the chord waits");
    h.main_window().key("ctrl-d");
    h.settle();
    assert_eq!(text(&h, id).as_str(), "a ab ab\n", "the chord ran");
    assert_eq!(ui_size(&h), size, "the short key did not run");
    focus_view(&mut h, id);
    h.main_window().key("ctrl-k");
    assert_eq!(waiting(&mut h), Some(1));
    past_the_wait(&mut h);
    assert_eq!(ui_size(&h), size.map(|px| px + 1), "the short key ran once");
    assert_eq!(text(&h, id).as_str(), "a ab ab\n");
    drop(h);
    scratch.finish();
}

/// F3: the context menu's clipboard items show the registered keys: with no key file the
/// defaults' (`Ctrl+X`, `Ctrl+C`, `Ctrl+V`, `Ctrl+A`); after a key file gives cut a user key and
/// takes copy's `ctrl-c` away, cut shows the user key and copy its other default
/// (`Ctrl+Insert`). Catches items that show the kit's tables or a table before the last
/// registration.
#[gpui::test]
fn the_context_menu_shows_the_registered_keys(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g3-fix1-shown");
    let (mut h, id) = launch_on_text(cx, &scratch, None);
    let details = |h: &mut AppHarness| -> Vec<Option<String>> {
        let editor = widget(h, id);
        h.cx.read(|cx| {
            editor
                .read(cx)
                .clipboard_items(cx)
                .into_iter()
                .map(|item| item.detail.map(|d| d.to_string()))
                .collect()
        })
    };
    let label = |keys: &str| Some(hbs_ui::key_label(keys));
    assert_eq!(
        details(&mut h),
        [
            label("ctrl-x"),
            label("ctrl-c"),
            label("ctrl-v"),
            label("ctrl-a")
        ]
    );
    scratch.write(
        &scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE),
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-alt-x\"\naction = \"editor.cut\"\ncontext = \"Editor\"\n\n[[unbind]]\nkey = \"ctrl-c\"\naction = \"editor.copy\"\ncontext = \"Editor\"\n",
    );
    h.update(|a, cx| a.models().keymap().update(cx, |k, cx| k.reload(cx)));
    h.settle();
    assert_eq!(h.read(|a, _| a.key_refusal().cloned()), None);
    assert_eq!(
        details(&mut h),
        [
            label("ctrl-alt-x"),
            label("ctrl-insert"),
            label("ctrl-v"),
            label("ctrl-a")
        ]
    );
    drop(h);
    scratch.finish();
}
