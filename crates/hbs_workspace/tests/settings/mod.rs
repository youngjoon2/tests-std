//! Reading the settings (`hbs_workspace.md` 27.7), with the file written into the roaming
//! folder of `support::app_folders`: each text of `fixtures::settings_cases()` reads as its
//! snapshot; every `SettingsFile` state with its values (`NoFolder`, `NotRead`, `Missing`,
//! `Read`, `Broken`, `Unreadable`, `TooLarge`); the one question about each path; `reload`,
//! which reads again and merges the calls made while a read runs; no polling. The case list is
//! 27.10, "설정 읽기".

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_text::ByteRange;
use hbs_workspace::fixtures::{SETTINGS_COMMENTS_UNKNOWN, settings_cases, snapshot_not_read};
use hbs_workspace::{
    AppFolders, FolderError, IoFailure, KnownFolder, PathReason, PathUse, SETTING_KEYS,
    SETTINGS_FILE, SETTINGS_MAX_BYTES, SettingFault, SettingKey, SettingState, SettingValue,
    Settings, SettingsEvent, SettingsFile, SettingsSnapshot, Stored, ThemeModeSetting,
};

use crate::documents2::lock_file;
use crate::support::{Recorder, Scratch, app_folders};

mod approval;

/// A settings service over the app folders, with a recorder of its events. It starts its
/// first read at once.
fn start(
    folders: &AppFolders,
    cx: &mut TestAppContext,
) -> (Entity<Settings>, Recorder<SettingsEvent>) {
    let folders = folders.clone();
    let settings = cx.new(|cx| Settings::new(Ok(folders), cx));
    let events = Recorder::new(&settings, cx);
    (settings, events)
}

/// Writes the settings file of the app folders.
fn write_settings(folders: &AppFolders, bytes: &[u8]) -> PathBuf {
    let path = folders.roaming.join(SETTINGS_FILE);
    if let Err(error) = fs::write(&path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
    path
}

/// The snapshots of a list of `Changed` events.
fn changed(events: Vec<SettingsEvent>) -> Vec<Arc<SettingsSnapshot>> {
    events
        .into_iter()
        .map(|SettingsEvent::Changed(snapshot)| snapshot)
        .collect()
}

/// The snapshot of a file that cannot be used: every value `Unknown`, path keys
/// `Unavailable(SettingError)`, nothing stored differently, no unknown key.
fn unusable(file: SettingsFile) -> SettingsSnapshot {
    SettingsSnapshot {
        file,
        changed_on_disk: false,
        values: std::array::from_fn(|_| SettingState::Unknown),
        stored: std::array::from_fn(|_| Stored::Yes),
        paths: SETTING_KEYS.map(|(key, _, _)| {
            if key.is_path() {
                PathUse::Unavailable(PathReason::SettingError)
            } else {
                PathUse::NotAPathKey
            }
        }),
        unknown: Arc::from([]),
    }
}

/// Each text of `settings_cases()` reads as its snapshot: before the read ends the service
/// shows `snapshot_not_read()`, the first `Changed` is the case's snapshot (a broken file's
/// parser text is not empty; its range and text are not compared), and when a path key is set
/// one more `Changed` answers the paths and changes nothing else. Then nothing more comes.
#[gpui::test]
fn each_settings_case_reads_as_its_snapshot(cx: &mut TestAppContext) {
    for case in settings_cases() {
        let scratch = Scratch::new("ws2-settings-case");
        let folders = app_folders(&scratch);
        write_settings(&folders, case.text);
        let (settings, events) = start(&folders, cx);
        assert_eq!(
            *settings.read_with(cx, |settings, _| settings.snapshot()),
            snapshot_not_read(),
            "{}",
            case.name
        );
        assert_eq!(events.take(), Vec::<SettingsEvent>::new());
        cx.run_until_parked();

        let snapshots = changed(events.take());
        let first = &snapshots[0];
        match (&first.file, &case.expected.file) {
            (SettingsFile::Broken(broken), SettingsFile::Broken(_)) => {
                assert!(!broken.detail().is_empty(), "{}", case.name);
                // The parser's range and text are outside the comparison (27.7 item 6).
                let without = SettingsSnapshot {
                    file: case.expected.file.clone(),
                    ..(**first).clone()
                };
                assert_eq!(without, case.expected, "{}", case.name);
            }
            _ => assert_eq!(**first, case.expected, "{}", case.name),
        }
        let asked = case.expected.paths.contains(&PathUse::NotChecked);
        assert_eq!(snapshots.len(), if asked { 2 } else { 1 }, "{}", case.name);
        if asked {
            let answered = &snapshots[1];
            assert!(
                answered
                    .paths
                    .iter()
                    .all(|path| *path != PathUse::NotChecked),
                "{}",
                case.name
            );
            assert_eq!(
                SettingsSnapshot {
                    paths: case.expected.paths.clone(),
                    ..(**answered).clone()
                },
                case.expected,
                "{}",
                case.name
            );
        }
        let current = settings.read_with(cx, |settings, _| settings.snapshot());
        assert!(Arc::ptr_eq(&current, snapshots.last().unwrap()));
        cx.run_until_parked();
        assert_eq!(events.take(), Vec::<SettingsEvent>::new(), "no polling");
        scratch.finish();
    }
}

/// With the app folders unknown nothing is ever read: `NoFolder`, every value `Unknown`, path
/// keys unusable for a setting error; `reload` reads nothing and emits nothing.
#[gpui::test]
fn without_folders_nothing_is_read(cx: &mut TestAppContext) {
    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 2,
        message: "EXAMPLE".to_owned(),
    };
    let settings = cx.new(|cx| Settings::new(Err(error.clone()), cx));
    let events = Recorder::<SettingsEvent>::new(&settings, cx);
    let before = settings.read_with(cx, |settings, _| settings.snapshot());
    assert_eq!(*before, unusable(SettingsFile::NoFolder(error)));
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<SettingsEvent>::new());
    assert!(Arc::ptr_eq(
        &before,
        &settings.read_with(cx, |settings, _| settings.snapshot())
    ));
}

/// A folder without the file is `Missing`: every value `Unset` and every path key
/// `Unavailable(Empty)`, with no question asked about any path.
#[gpui::test]
fn a_missing_file_leaves_every_setting_unset(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-missing");
    let (_settings, events) = start(&app_folders(&scratch), cx);
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        *snapshots[0],
        SettingsSnapshot {
            file: SettingsFile::Missing,
            changed_on_disk: false,
            values: std::array::from_fn(|_| SettingState::Unset),
            stored: std::array::from_fn(|_| Stored::Yes),
            paths: SETTING_KEYS.map(|(key, _, _)| {
                if key.is_path() {
                    PathUse::Unavailable(PathReason::Empty)
                } else {
                    PathUse::NotAPathKey
                }
            }),
            unknown: Arc::from([]),
        }
    );
    scratch.finish();
}

/// A file another handle holds locked is `Unreadable` with the system's cause; a file of
/// `SETTINGS_MAX_BYTES + 1` bytes is `TooLarge` and not parsed, one of exactly
/// `SETTINGS_MAX_BYTES` is read; bytes that are not UTF-8 are `Broken` with the place of the
/// first bad byte. In each file that cannot be used every value is `Unknown`, never `Unset`.
#[gpui::test]
fn a_file_that_cannot_be_used_leaves_every_value_unknown(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-unusable");
    let folders = app_folders(&scratch);
    let path = write_settings(&folders, SETTINGS_COMMENTS_UNKNOWN);
    let locked = lock_file(&path);
    let (settings, events) = start(&folders, cx);
    cx.run_until_parked();
    let snapshots = changed(events.take());
    let failure = match &snapshots[..] {
        [snapshot] => match &snapshot.file {
            SettingsFile::Unreadable(failure) => failure.clone(),
            other => panic!("not unreadable: {other:?}"),
        },
        other => panic!("not one read: {other:?}"),
    };
    assert!(matches!(
        failure,
        IoFailure {
            os_code: Some(_),
            ..
        }
    ));
    assert_eq!(*snapshots[0], unusable(SettingsFile::Unreadable(failure)));
    drop(locked);

    // The lengths are written down; the bytes are a comment of that length.
    let mut large = vec![b'#'; SETTINGS_MAX_BYTES + 1];
    *large.last_mut().unwrap() = b'\n';
    write_settings(&folders, &large);
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        *snapshots[0],
        unusable(SettingsFile::TooLarge {
            size: SETTINGS_MAX_BYTES as u64 + 1,
            limit: SETTINGS_MAX_BYTES as u64
        })
    );

    large.truncate(SETTINGS_MAX_BYTES - 1);
    large.push(b'\n');
    assert_eq!(large.len(), SETTINGS_MAX_BYTES);
    write_settings(&folders, &large);
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots[0].file, SettingsFile::Read);
    assert!(
        snapshots[0]
            .values
            .iter()
            .all(|value| *value == SettingState::Unset)
    );

    write_settings(&folders, b"theme_mode = \"\xC0\"\n");
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    let broken = match &snapshots[0].file {
        SettingsFile::Broken(broken) => broken.clone(),
        other => panic!("not broken: {other:?}"),
    };
    assert_eq!(broken.range(), Some(ByteRange { start: 14, end: 15 }));
    assert!(!broken.detail().is_empty());
    assert_eq!(*snapshots[0], unusable(SettingsFile::Broken(broken)));
    scratch.finish();
}

/// A value's raw text is the bytes of its range in the file: a header table written for a
/// value key is the header, and a byte order mark and CRLF line ends are read as TOML reads
/// them.
#[gpui::test]
fn an_invalid_value_keeps_its_raw_text(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-raw");
    let folders = app_folders(&scratch);
    write_settings(
        &folders,
        "\u{feff}ui_font_size = 30\r\ncontent_font_size = 0x10\r\n[theme_mode]\r\nx = 1\r\n"
            .as_bytes(),
    );
    let (_settings, events) = start(&folders, cx);
    cx.run_until_parked();
    let snapshots = changed(events.take());
    let values = &snapshots[0].values;
    assert_eq!(snapshots[0].file, SettingsFile::Read);
    assert_eq!(
        values[SettingKey::UiFontSize.index()],
        SettingState::Invalid {
            raw: Arc::from("30"),
            fault: SettingFault::OutOfRange { min: 12, max: 24 }
        }
    );
    assert_eq!(
        values[SettingKey::ContentFontSize.index()],
        SettingState::Set(SettingValue::Px(16))
    );
    assert_eq!(
        values[SettingKey::ThemeMode.index()],
        SettingState::Invalid {
            raw: Arc::from("[theme_mode]"),
            fault: SettingFault::WrongType
        }
    );
    scratch.finish();
}

/// One question per read about each set path (`std::fs::metadata`): a file is `Usable`, a
/// path with nothing there `Missing`, a folder `NotAFile`, a name the system refuses `Io`; an
/// unset path key is `Empty` without a question. The answers come as one more `Changed`, and
/// nothing is asked again until the next read.
#[gpui::test]
fn each_set_path_is_asked_about_once_per_read(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-paths");
    let folders = app_folders(&scratch);
    let agent = scratch.write(&["에이전트", "claude.exe"], b"");
    let folder = scratch.root().join("에이전트");
    let missing = folder.join("없음.exe");
    let refused = folder.join("이름|틀림.exe");
    let line = |key: &str, path: &Path| {
        let text = path.to_str().unwrap();
        assert!(!text.contains('\''));
        format!("{key} = '{text}'\n")
    };
    let text = [
        line("claude_path", &agent),
        line("codex_node_path", &missing),
        line("codex_entry_path", &folder),
        line("copilot_path", &refused),
    ]
    .concat();
    write_settings(&folders, text.as_bytes());
    let (settings, events) = start(&folders, cx);
    cx.run_until_parked();

    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 2);
    let checked = |index: usize| snapshots[index].paths.clone();
    assert_eq!(
        checked(0)[..4],
        [
            PathUse::NotChecked,
            PathUse::NotChecked,
            PathUse::NotChecked,
            PathUse::NotChecked
        ]
    );
    let answered = checked(1);
    assert_eq!(answered[SettingKey::ClaudePath.index()], PathUse::Usable);
    assert_eq!(
        answered[SettingKey::CodexNodePath.index()],
        PathUse::Unavailable(PathReason::Missing)
    );
    assert_eq!(
        answered[SettingKey::CodexEntryPath.index()],
        PathUse::Unavailable(PathReason::NotAFile)
    );
    assert!(matches!(
        &answered[SettingKey::CopilotPath.index()],
        PathUse::Unavailable(PathReason::Io(IoFailure {
            os_code: Some(_),
            ..
        }))
    ));
    assert_eq!(
        answered[SettingKey::CodexCliPath.index()],
        PathUse::Unavailable(PathReason::Empty)
    );
    assert_eq!(
        snapshots[1].values[SettingKey::ClaudePath.index()],
        SettingState::Set(SettingValue::Path(Arc::from(agent.to_str().unwrap())))
    );
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<SettingsEvent>::new(), "no polling");

    // The file is gone: the next read asks again.
    fs::remove_file(&agent).unwrap();
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 2);
    assert_eq!(
        snapshots[1].paths[SettingKey::ClaudePath.index()],
        PathUse::Unavailable(PathReason::Missing)
    );
    scratch.finish();
}

/// `reload` reads the file again and the read's end emits `Changed` with what the file holds
/// now; calls made while a read runs merge into one more read after it.
#[gpui::test]
fn reload_reads_again_and_merges_the_calls_made_while_reading(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-reload");
    let folders = app_folders(&scratch);
    write_settings(&folders, b"theme_mode = \"light\"\n");
    let (settings, events) = start(&folders, cx);
    settings.update(cx, |settings, cx| settings.reload(cx));
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 2, "the first read and one more");
    for snapshot in &snapshots {
        assert_eq!(
            snapshot.values[SettingKey::ThemeMode.index()],
            SettingState::Set(SettingValue::Mode(ThemeModeSetting::Light))
        );
    }

    write_settings(&folders, b"theme_mode = \"dark\"\nui_font_size = 20\n");
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let snapshots = changed(events.take());
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].values[SettingKey::ThemeMode.index()],
        SettingState::Set(SettingValue::Mode(ThemeModeSetting::Dark))
    );
    assert_eq!(
        snapshots[0].values[SettingKey::UiFontSize.index()],
        SettingState::Set(SettingValue::Px(20))
    );
    scratch.finish();
}

/// The path answers of a read are not placed once a newer read has started (G-10): a reload
/// asked when the first read is placed leaves three `Changed`, the first read, the second read
/// and the second read's answers, and the last one is current.
#[gpui::test]
fn the_path_answers_of_an_older_read_are_not_placed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-late");
    let folders = app_folders(&scratch);
    let agent = scratch.write(&["claude.exe"], b"");
    let text = format!("claude_path = '{}'\n", agent.to_str().unwrap());
    write_settings(&folders, text.as_bytes());
    let (settings, events) = start(&folders, cx);
    let first = std::rc::Rc::new(std::cell::Cell::new(true));
    let _reload_once = cx.update(|cx| {
        let first = std::rc::Rc::clone(&first);
        cx.subscribe(&settings, move |settings, _: &SettingsEvent, cx| {
            if first.replace(false) {
                settings.update(cx, |settings, cx| settings.reload(cx));
            }
        })
    });
    cx.run_until_parked();

    let snapshots = changed(events.take());
    let uses: Vec<&PathUse> = snapshots
        .iter()
        .map(|snapshot| &snapshot.paths[SettingKey::ClaudePath.index()])
        .collect();
    assert_eq!(
        uses,
        [&PathUse::NotChecked, &PathUse::NotChecked, &PathUse::Usable]
    );
    assert!(Arc::ptr_eq(
        &settings.read_with(cx, |settings, _| settings.snapshot()),
        &snapshots[2]
    ));
    scratch.finish();
}
