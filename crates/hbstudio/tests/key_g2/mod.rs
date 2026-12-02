//! Package KEY-G2 (contract change KEY-C; `hbstudio.md` KEY-C 7 and 8, `hbs_view_settings.md`
//! KEY-C 2, ACC-7.20 (마)): the key editor in the app. The recording window is in the settings
//! window's dialog layer and the locked key runs the safety action once through it; a recorded key
//! is written by the key file's model and registered; [모두 기본값으로] asks first; a file changed
//! on disk is not written; the ways that open the key editor; the run panel's buttons show the
//! registered keys (judgment J153).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Entity, TestAppContext};
use hbs_view_settings::{KeyBannerKind, KeyButton, KeyCommand, KeyEditorFrame, SettingsView};

use crate::key_g1::launch_with;
use crate::start::shell;
use crate::support::{AppHarness, ScratchApp};

/// The user key files: every one of the fixture folder (`hbs_keymap.md` 13.2), the refused ones
/// too.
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
    assert_eq!(files.len(), 16);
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

/// Runs `id` as the palette does, in the main window, and lets the work it asked for end.
fn run(h: &mut AppHarness, id: &str) {
    let shell = shell(h);
    let mut main = h.main_window();
    main.update(|window, cx| shell.update(cx, |s, cx| s.run_command(id, window, cx).unwrap()));
    drop(main);
    h.settle();
}

/// The key editor of the open settings window: opened with `키: 키 편집기 열기`, drawn.
fn key_editor(h: &mut AppHarness) -> Entity<SettingsView> {
    run(h, hbstudio::KEYMAP_OPEN);
    let view = h.read(|a, _| a.settings_view().expect("the settings window"));
    h.settings_window().draw();
    view
}

fn frame(h: &mut AppHarness, view: &Entity<SettingsView>) -> KeyEditorFrame {
    h.settings_window().draw();
    h.cx.read(|cx| view.read(cx).frame(cx))
        .keys
        .expect("the key editor is drawn")
}

/// Selects the first row of `action` with `written` keys (`""`: none).
fn select(h: &mut AppHarness, view: &Entity<SettingsView>, action: &str, written: &str) {
    let label = if written.is_empty() {
        String::new()
    } else {
        hbs_ui::key_label(written)
    };
    let at = frame(h, view)
        .shown_rows()
        .iter()
        .position(|row| row.id == action && row.keys == label)
        .unwrap_or_else(|| panic!("no row {action} {written}"));
    let mut settings = h.settings_window();
    settings.update(|window, cx| view.update(cx, |v, cx| v.select_key_row(at, window, cx)));
    settings.draw();
}

fn press(h: &mut AppHarness, view: &Entity<SettingsView>, button: KeyButton) {
    let mut settings = h.settings_window();
    settings.update(|window, cx| view.update(cx, |v, cx| v.press_key_button(button, window, cx)));
    settings.draw();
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

/// ACC-7.20 (마), ADR 0065 결정 1 (`hbstudio.md` KEY-C 8): over every user key file of the
/// fixture folder, while the recording window is up in the settings window (its field focused,
/// and then its [받기]), `Ctrl+Shift+F12` runs the safety action exactly once each time and is not
/// recorded: the field says `잠긴 키`, nothing is written, and the window stays. A file whose
/// keys cannot be edited (broken, refused) opens no recording window, and the locked key still runs
/// there (the case (라)). Catches a recording that swallows the locked key, records it, or lets it
/// run twice.
#[test]
fn the_locked_key_runs_once_while_a_key_is_recorded() {
    let mut recorded = 0;
    for (name, bytes) in key_files() {
        let cx = TestAppContext::single();
        let scratch = ScratchApp::new("key-g2-locked");
        scratch.write(
            &scratch.settings_file(),
            b"ui_font_size = 14\nlanguage = 'ko'\n",
        );
        let mut h = launch_with(&cx, &scratch, Some(&bytes));
        let view = key_editor(&mut h);
        let hits = count_make_safe(&mut h);
        select(&mut h, &view, "hbstudio.keymap.reload", "");
        press(&mut h, &view, KeyButton::Row(KeyCommand::Add));
        let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
        let opened = frame(&mut h, &view).recorder.is_some();
        if opened {
            recorded += 1;
            let mut settings = h.settings_window();
            let stack = settings.update(|window, _| window.context_stack());
            assert!(
                stack.iter().any(|c| c.contains("HbsSettings")),
                "{name}: {stack:?}"
            );
            settings.key("ctrl-k");
            settings.key("ctrl-shift-f12");
            drop(settings);
            h.settle();
            assert_eq!(hits.get(), 1, "{name}");
            let recorder = frame(&mut h, &view).recorder.expect("still recording");
            assert_eq!(recorder.shown, "잠긴 키", "{name}");
            assert_eq!(recorder.refused.as_deref(), Some("잠긴 키"), "{name}");
            let mut settings = h.settings_window();
            settings.key("tab");
            settings.key("ctrl-shift-f12");
            settings.key("enter");
            drop(settings);
            h.settle();
            assert_eq!(hits.get(), 2, "{name}: on [받기] too");
            assert!(
                frame(&mut h, &view).recorder.is_some(),
                "{name}: not accepted"
            );
            h.settings_window().key("escape");
            h.settle();
            assert!(frame(&mut h, &view).recorder.is_none(), "{name}");
            assert!(
                h.read(|a, _| a.settings_window()).is_some(),
                "{name}: the window stays"
            );
        } else {
            let editor = frame(&mut h, &view);
            assert!(
                editor.banners.iter().any(|b| matches!(
                    b.kind,
                    KeyBannerKind::FileNotUsable | KeyBannerKind::NotApplied
                )),
                "{name}: {:?}",
                editor.banners
            );
            h.settings_window().key("ctrl-shift-f12");
            h.settle();
            assert_eq!(hits.get(), 1, "{name}");
        }
        assert_eq!(
            std::fs::read(&file).unwrap(),
            bytes,
            "{name}: nothing written"
        );
        drop(h);
        scratch.finish();
    }
    assert!(
        recorded >= 10,
        "the recording window opened over {recorded} files"
    );
}

/// `ux.md` 11 「녹화」 (받으면 그 행을 파일에 쓰고, 다시 읽은 유효 표를 적용하고, 목록을 그 표로
/// 다시 그린다): a key recorded for the zoom is written as one row (the bytes by hand), registered,
/// listed as the user's, and runs the zoom once from the main window. Catches a recording that
/// writes elsewhere, a written key not applied, and a list left on the table before.
#[test]
fn a_recorded_key_is_written_registered_and_runs() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-record");
    scratch.write(
        &scratch.settings_file(),
        b"ui_font_size = 14\nlanguage = 'ko'\n",
    );
    let mut h = launch_with(&cx, &scratch, None);
    let view = key_editor(&mut h);
    select(&mut h, &view, "shell.zoom.in", "ctrl-=");
    press(&mut h, &view, KeyButton::Row(KeyCommand::Add));
    let mut settings = h.settings_window();
    settings.key("ctrl-k");
    settings.key("ctrl-z");
    settings.key("enter");
    drop(settings);
    h.settle();
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-z\"\naction = \"shell.zoom.in\"\ncontext = \"Shell\"\n"
    );
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert!(registered.bindings().iter().any(|b| {
        b.keys.canonical() == "ctrl-k ctrl-z" && b.source == hbs_keymap::BindingSource::User
    }));
    let rows = frame(&mut h, &view).shown_rows();
    assert!(
        rows.iter().any(|r| r.id == "shell.zoom.in"
            && r.keys == "Ctrl+K Ctrl+Z"
            && r.source.as_deref() == Some("사용자")),
        "{rows:?}"
    );
    let size = ui_size(&h);
    let mut main = h.main_window();
    main.key("ctrl-k");
    main.key("ctrl-z");
    drop(main);
    h.settle();
    assert_eq!(
        ui_size(&h),
        size.map(|px| px + 1),
        "the key runs the zoom once"
    );
    drop(h);
    scratch.finish();
}

/// `hbstudio.md` KEY-C 7 ([모두 기본값으로]는 셸의 물음(기본 답 취소)을 거친다): the question's
/// `escape` writes nothing and keeps the window; its first answer removes every row (the bytes by
/// hand: `version` and the blank line stay, `hbs_files.md` 42.1 (6)) and the default table is
/// registered. Catches a reset without the question and a reset that rewrites the file.
#[test]
fn reset_all_asks_and_then_removes_every_row() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-reset-all");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let chord = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    let mut h = launch_with(&cx, &scratch, Some(chord));
    let view = key_editor(&mut h);
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    press(&mut h, &view, KeyButton::ResetAll);
    assert!(frame(&mut h, &view).question);
    h.settings_window().key("escape");
    h.settle();
    assert!(!frame(&mut h, &view).question);
    assert!(h.read(|a, _| a.settings_window()).is_some());
    assert_eq!(std::fs::read(&file).unwrap(), chord.to_vec());
    press(&mut h, &view, KeyButton::ResetAll);
    let mut settings = h.settings_window();
    settings.key("tab");
    settings.key("enter");
    drop(settings);
    h.settle();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "version = 1\n\n");
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert_eq!(*registered, *crate::key_g1::default_table());
    drop(h);
    scratch.finish();
}

/// `ux.md` 11 (디스크에서 바뀐 파일에는 쓰지 않고 배너에 `다시 읽기`): a key file changed elsewhere
/// after the editor read it is not written by [키 없애기]; the editor says so with `다시 읽기`, and
/// after the read the removal is written. Catches a write over bytes the app did not read.
#[test]
fn a_key_file_changed_on_disk_is_not_written() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-disk");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let chord = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    let mut h = launch_with(&cx, &scratch, Some(chord));
    let view = key_editor(&mut h);
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    let theirs = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n# theirs\n";
    std::fs::write(&file, theirs).unwrap();
    select(&mut h, &view, "shell.run.start", "ctrl-k ctrl-r");
    press(&mut h, &view, KeyButton::Row(KeyCommand::Remove));
    h.settle();
    assert_eq!(std::fs::read(&file).unwrap(), theirs.to_vec());
    let editor = frame(&mut h, &view);
    let banner = editor
        .banners
        .iter()
        .find(|b| b.kind == KeyBannerKind::ChangedOnDisk)
        .expect("the banner");
    assert_eq!(banner.text, "디스크의 키 파일이 바뀜");
    assert_eq!(
        editor
            .button(KeyButton::Row(KeyCommand::Remove))
            .and_then(|b| b.disabled.clone())
            .as_deref(),
        Some("쓸 수 없음(디스크의 키 파일이 바뀜)")
    );
    run(&mut h, hbstudio::KEYMAP_RELOAD);
    select(&mut h, &view, "shell.run.start", "ctrl-k ctrl-r");
    press(&mut h, &view, KeyButton::Row(KeyCommand::Remove));
    h.settle();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "version = 1\n\n# theirs\n"
    );
    drop(h);
    scratch.finish();
}

/// `ux.md` 11 (여는 길): `Ctrl+K Ctrl+S` in the main window opens the settings window with its
/// category 키보드 chosen, and with the window open the palette's `키: 키 편집기 열기` chooses it
/// again from another category. Catches a way that opens the window on another category.
#[test]
fn the_ways_in_open_the_key_editor() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-open");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch_with(&cx, &scratch, None);
    let mut main = h.main_window();
    main.key("ctrl-k");
    main.key("ctrl-s");
    drop(main);
    h.settle();
    let view = h.read(|a, _| a.settings_view().expect("the settings window"));
    let chosen = |h: &mut AppHarness| -> Vec<bool> {
        h.settings_window().draw();
        h.cx.read(|cx| view.read(cx).frame(cx))
            .categories
            .iter()
            .map(|c| c.chosen)
            .collect()
    };
    assert_eq!(chosen(&mut h), [false, false, true]);
    // Another category, chosen from the search field with `Tab` and `Enter`.
    let mut settings = h.settings_window();
    settings.key("ctrl-f");
    settings.key("tab");
    settings.key("enter");
    drop(settings);
    assert_eq!(chosen(&mut h), [true, false, false]);
    run(&mut h, hbstudio::KEYMAP_OPEN);
    assert_eq!(chosen(&mut h), [false, false, true]);
    drop(h);
    scratch.finish();
}

/// Judgment J153 (`hbs_keymap.md` 9.3: 키를 보이는 모든 자리는 등록된 표): the run panel's [정지]
/// and [마지막 실행 다시] show the keys the registered table runs: the defaults, and with a key file
/// that removes the stop key and gives rerun a user key, none and the user's. Catches a key
/// written into the panel as a constant.
#[test]
fn the_run_panel_buttons_show_the_registered_keys() {
    for (file, want) in [
        (None, [Some("Shift+F5"), Some("Ctrl+Shift+F5")]),
        (
            Some(&b"version = 1\n\n[[unbind]]\nkey = \"shift-f5\"\naction = \"shell.run.stop\"\n\n[[bind]]\nkey = \"ctrl-alt-r\"\naction = \"shell.run.rerun\"\n"[..]),
            [None, Some("Ctrl+Alt+R")],
        ),
    ] {
        let cx = TestAppContext::single();
        let scratch = ScratchApp::new("key-g2-run-keys");
        // The run panel is the analysis's: an engine is installed (no run starts).
        let inputs = crate::support::engine::install(&scratch);
        if let Some(bytes) = file {
            scratch.write(&scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE), bytes);
        }
        cx.executor().allow_parking();
        let mut h = AppHarness::start(&cx, inputs).unwrap();
        h.settle();
        let shown = h
            .read(|a, cx| a.run_panel().map(|p| p.read(cx).shown_keys().clone()))
            .expect("the run panel");
        assert_eq!(shown, want.map(|key| key.map(gpui::SharedString::from)));
        drop(h);
        scratch.finish();
    }
}

/// Judgment J159 F1 (ACC-7.20, ADR 0065 결정 1): in the app, in each other state in which the
/// settings window takes keystrokes itself or shows a dialog, `Ctrl+Shift+F12` runs the safety
/// action exactly once: the search field taking keys for [키로 찾기] (the key is not searched), the
/// question of [모두 기본값으로], and [취소] of the recording window. Catches a state of the key
/// editor that stops, delays or searches the locked key.
#[test]
fn the_locked_key_runs_once_in_every_state_of_the_key_editor() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-locked-states");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let chord = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    let mut h = launch_with(&cx, &scratch, Some(chord));
    let view = key_editor(&mut h);
    let hits = count_make_safe(&mut h);
    press(&mut h, &view, KeyButton::SearchByKeys);
    let mut settings = h.settings_window();
    settings.key("ctrl-k");
    settings.key("ctrl-shift-f12");
    drop(settings);
    h.settle();
    assert_eq!(hits.get(), 1, "search by keys");
    assert_eq!(frame(&mut h, &view).by_keys.as_deref(), Some("Ctrl+K"));
    press(&mut h, &view, KeyButton::SearchByKeys);
    press(&mut h, &view, KeyButton::ResetAll);
    assert!(frame(&mut h, &view).question);
    h.settings_window().key("ctrl-shift-f12");
    h.settle();
    assert_eq!(hits.get(), 2, "the question");
    h.settings_window().key("escape");
    select(&mut h, &view, "hbstudio.keymap.reload", "");
    press(&mut h, &view, KeyButton::Row(KeyCommand::Add));
    let mut settings = h.settings_window();
    settings.key("tab");
    settings.key("tab");
    settings.key("ctrl-shift-f12");
    drop(settings);
    h.settle();
    assert_eq!(hits.get(), 3, "[취소] of the recording");
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    assert_eq!(std::fs::read(&file).unwrap(), chord.to_vec());
    drop(h);
    scratch.finish();
}

/// Judgment J159 F2 in the app: a recording of a user row stays open while the key file changes
/// on disk; once the file is read again with another action's row at that place, the recording
/// closes and says why, and its keys are written nowhere. Catches the review's path: [받기] after a
/// read changes the key of another action's row.
#[test]
fn a_recording_of_a_row_the_read_changed_writes_nothing() {
    let cx = TestAppContext::single();
    let scratch = ScratchApp::new("key-g2-reread");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let chord = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    let mut h = launch_with(&cx, &scratch, Some(chord));
    let view = key_editor(&mut h);
    select(&mut h, &view, "shell.run.start", "ctrl-k ctrl-r");
    press(&mut h, &view, KeyButton::Row(KeyCommand::Change));
    assert!(frame(&mut h, &view).recorder.is_some());
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    let theirs =
        b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.problems.show\"\n";
    std::fs::write(&file, theirs).unwrap();
    run(&mut h, hbstudio::KEYMAP_RELOAD);
    let editor = frame(&mut h, &view);
    assert!(editor.recorder.is_none(), "the recording closed");
    assert!(
        editor
            .banners
            .iter()
            .any(|b| b.text == "저장하지 못함: 행이 바뀌어 다시 고르기"),
        "{:?}",
        editor.banners
    );
    let mut settings = h.settings_window();
    settings.key("ctrl-k");
    settings.key("ctrl-m");
    settings.key("enter");
    drop(settings);
    h.settle();
    assert_eq!(std::fs::read(&file).unwrap(), theirs.to_vec());
    drop(h);
    scratch.finish();
}
