//! The locked key in its four cases of package KEY-G1 (ADR 0065 decision 1, ACC-7.20 (가) to
//! (라); `hbstudio.md` KEY-C 8): with every user key file of `fixtures/s12/keymap/` (the refused
//! ones too) and one that binds the chord prefix itself, `Ctrl+Shift+F12` runs the safety action
//! exactly once while a chord waits, while a text field composes, under a modal, and in the
//! settings window. Each case is its own test, so the case that breaks names itself.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{EntityInputHandler, TestAppContext};

use super::launch_with;
use crate::start::{open, open_project, shell};
use crate::support::{AppHarness, ScratchApp};

/// The user key files: every one of the fixture folder, and one made here that binds the prefix
/// `ctrl-k` of the default chords to the zoom (a command whose runs are counted by the font
/// size).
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
    files.push((
        "prefix-zoom (made here)".into(),
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-k\"\naction = \"shell.zoom.in\"\n".to_vec(),
    ));
    files
}

/// Counts the runs of the safety action from now on (the counter is the newest global handler:
/// it runs first and stops there, as the assembly's own does).
fn count_make_safe(h: &mut AppHarness) -> Rc<Cell<u32>> {
    let hits = Rc::new(Cell::new(0));
    let count = hits.clone();
    h.cx.update(|app| {
        app.on_action(move |_: &hbs_shell::MakeSafe, _| count.set(count.get() + 1));
    });
    hits
}

/// The UI font size the settings hold now (zoom counts).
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

/// Runs `case` for each key file on a new app, in its own scratch folders.
fn each_file(case: impl Fn(&str, &mut AppHarness, &ScratchApp)) {
    for (name, bytes) in key_files() {
        let cx = TestAppContext::single();
        let scratch = ScratchApp::new("key-g1-locked");
        scratch.write(&scratch.settings_file(), b"ui_font_size = 14\n");
        let mut h = launch_with(&cx, &scratch, Some(&bytes));
        case(&name, &mut h, &scratch);
        drop(h);
        scratch.finish();
    }
}

/// (가) A chord waits (`ctrl-k`, the prefix of the default chords): the locked key ends the wait
/// and runs the safety action once. When the file binds the prefix itself, the prefix's command
/// runs once first, then the safety action once (`hbs_keymap.md` 6); the zoom file shows it by
/// the font size, one step. Catches a pending chord that swallows or delays the locked key, a
/// locked key that runs twice, and a prefix's command run twice or not at all.
#[test]
fn the_locked_key_runs_once_while_a_chord_waits() {
    each_file(|name, h, _| {
        let hits = count_make_safe(h);
        let table = h.read(|a, _| a.registered_keys().table.clone());
        let chord = hbs_keymap::KeySequence::parse("ctrl-k").unwrap();
        let prefix_bound = table
            .bindings()
            .iter()
            .any(|b| b.keys == chord && b.context == hbs_keymap::KeyContext::Shell);
        let waits = table
            .bindings()
            .iter()
            .any(|b| b.keys.strokes().len() == 2 && b.keys.extends(&chord));
        let size = ui_size(h);
        let mut main = h.main_window();
        main.key("ctrl-k");
        // A bound prefix waits only gpui's second (its timeout); the case is the same.
        if waits && !prefix_bound {
            let pending = main.update(|w, _| w.pending_input_keystrokes().map(<[_]>::len));
            assert_eq!(pending, Some(1), "{name}: the chord waits");
        }
        main.key("ctrl-shift-f12");
        drop(main);
        h.settle();
        assert_eq!(hits.get(), 1, "{name}");
        let pending = h
            .main_window()
            .update(|w, _| w.pending_input_keystrokes().is_some());
        assert!(!pending, "{name}: the wait ended");
        if name.starts_with("prefix-zoom") {
            assert!(prefix_bound, "{name}");
            assert_eq!(
                ui_size(h),
                size.map(|px| px + 1),
                "{name}: the prefix ran once"
            );
        }
        if name == "prefix.keymap.toml" {
            // Its prefix runs `shell.problems.show`, which this install without packs cannot run
            // (no problems panel): only the safety action runs.
            assert!(prefix_bound, "{name}");
        }
    });
}

/// (나) A text field composes Hangul (the source editor): the locked key runs the safety action
/// once and the composition stays the person's. Catches the kit's protection taking the locked
/// key, whatever the user file says.
#[test]
fn the_locked_key_runs_once_while_a_field_composes() {
    each_file(|name, h, scratch| {
        open_project(h, scratch);
        let id = open(h, &scratch.project_path("README.md"));
        let hits = count_make_safe(h);
        let editor = h.read(|assembly, cx| {
            let tab = assembly.tab_of(id).unwrap();
            let view = assembly.source_view(&tab).unwrap();
            hbs_view_source::fixtures::widget::editor_of(view.read(cx))
        });
        let mut main = h.main_window();
        main.draw();
        main.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx);
            })
        });
        assert!(
            main.update(|_, cx| editor.read(cx).composition().is_some()),
            "{name}"
        );
        main.key("ctrl-shift-f12");
        assert_eq!(hits.get(), 1, "{name}");
        assert!(
            main.update(|_, cx| editor.read(cx).composition().is_some()),
            "{name}"
        );
    });
}

/// (다) A modal is shown (the About question): the locked key runs the safety action once. Catches
/// a modal that takes the locked key.
#[test]
fn the_locked_key_runs_once_under_a_modal() {
    each_file(|name, h, _| {
        let hits = count_make_safe(h);
        let shell = shell(h);
        let mut main = h.main_window();
        main.update(|window, cx| {
            shell.update(cx, |s, cx| {
                s.run_command("hbstudio.help.about", window, cx).unwrap()
            })
        });
        main.draw();
        assert!(
            main.update(|_, cx| shell.read(cx).overlay()).is_some(),
            "{name}"
        );
        main.key("ctrl-shift-f12");
        assert_eq!(hits.get(), 1, "{name}");
    });
}

/// (라) In the settings window (its search field focused): the locked key runs the safety action
/// once. Catches a settings window where the locked binding is not active.
#[test]
fn the_locked_key_runs_once_in_the_settings_window() {
    each_file(|name, h, _| {
        let shell = shell(h);
        let mut main = h.main_window();
        main.update(|window, cx| {
            shell.update(cx, |s, cx| {
                s.run_command(hbs_shell::SETTINGS_OPEN, window, cx).unwrap()
            })
        });
        drop(main);
        h.settle();
        let hits = count_make_safe(h);
        let mut settings = h.settings_window();
        settings.draw();
        settings.key("ctrl-f");
        settings.key("ctrl-shift-f12");
        assert_eq!(hits.get(), 1, "{name}");
    });
}

/// Review KEY-G1 F5 (`hbs_keymap.md` 16, 1; judgment J149 5): the table is replaced while a
/// chord's first key waits. The waiting prefix goes on in the new table: its `ctrl-k ctrl-x` runs
/// the zoom once. A second wait, a second replacement (back to the default table), and the
/// locked key runs the safety action exactly once and ends the wait. Catches a replacement that
/// leaves the wait on the table before, and a locked key lost or run twice after a replacement
/// during a wait.
#[test]
fn a_table_replaced_while_a_chord_waits_takes_the_prefix_and_keeps_the_locked_key() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g1-replace-waiting");
    scratch.write(&scratch.settings_file(), b"ui_font_size = 14\n");
    let mut h = launch_with(&cx, &scratch, None);
    let hits = count_make_safe(&mut h);
    let size = ui_size(&h);
    let pending = |h: &mut AppHarness| {
        h.main_window()
            .update(|w, _| w.pending_input_keystrokes().map(<[_]>::len))
    };
    h.main_window().key("ctrl-k");
    assert_eq!(pending(&mut h), Some(1), "the chord waits");
    let keys = hbstudio::key_catalog().unwrap();
    let user = hbs_workspace::keymap_from_bytes(
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-x\"\naction = \"shell.zoom.in\"\n",
    )
    .unwrap();
    let table = std::sync::Arc::new(hbs_keymap::effective(&keys.catalog, Some(&user)));
    h.update(|a, cx| a.apply_keys(table, cx)).unwrap();
    h.main_window().key("ctrl-x");
    h.settle();
    assert_eq!(
        ui_size(&h),
        size.map(|px| px + 1),
        "the new table's chord ran once"
    );
    assert_eq!(pending(&mut h), None);
    h.main_window().key("ctrl-k");
    assert_eq!(pending(&mut h), Some(1), "the chord waits again");
    h.update(|a, cx| a.apply_keys(super::default_table(), cx))
        .unwrap();
    h.main_window().key("ctrl-shift-f12");
    h.settle();
    assert_eq!(hits.get(), 1);
    assert_eq!(pending(&mut h), None, "the wait ended");
    assert!(h.cx.read(hbstudio::locked_key_check).is_ok());
    drop(h);
    scratch.finish();
}
