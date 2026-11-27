//! Each case of `fixtures::set_cases()` written by the service (27.20 items 2 and 4): the call
//! is taken, the snapshot shows the value with `Writing` at once, the write ends with `Yes`, the
//! file holds the case's bytes after, nothing else of the snapshot changed, and no temporary
//! file is left. Rule (a) also for a file that is missing.

use std::ffi::OsString;
use std::fs;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{SetChange, set_cases};
use hbs_workspace::{
    SETTING_KEYS, SETTINGS_FILE, SettingKey, SettingState, SettingValue, SettingsFile, Stored,
};

use super::{call, now, snapshots, started, text_of, write_settings};
use crate::support::{Scratch, app_folders, file_names};

/// The value a change shows.
fn shown(change: &SetChange) -> SettingState {
    match change {
        SetChange::Set(value) => SettingState::Set(value.clone()),
        SetChange::Reset => SettingState::Unset,
    }
}

#[gpui::test]
fn each_write_case_gives_its_bytes(cx: &mut TestAppContext) {
    for case in set_cases() {
        let scratch = Scratch::new("ws2b-write-case");
        let folders = app_folders(&scratch);
        let file = write_settings(&folders, case.before);
        let (settings, events) = started(&folders, cx);
        let before = now(&settings, cx);
        assert_eq!(before.file, SettingsFile::Read, "{}", case.name);
        let index = case.key.index();

        assert_eq!(
            call(&settings, case.key, &case.change, cx),
            Ok(()),
            "{}",
            case.name
        );
        let taken = snapshots(events.take());
        let [accepted] = taken.as_slice() else {
            panic!("{}: not one Changed at once: {taken:?}", case.name);
        };
        assert_eq!(accepted.values[index], shown(&case.change), "{}", case.name);
        assert_eq!(accepted.stored[index], Stored::Writing, "{}", case.name);
        for other in 0..SETTING_KEYS.len() {
            if other != index {
                assert_eq!(
                    accepted.values[other], before.values[other],
                    "{}",
                    case.name
                );
                assert_eq!(accepted.stored[other], Stored::Yes, "{}", case.name);
            }
        }

        cx.run_until_parked();
        let ended = now(&settings, cx);
        assert_eq!(ended.stored[index], Stored::Yes, "{}", case.name);
        assert_eq!(ended.values[index], shown(&case.change), "{}", case.name);
        assert!(!ended.changed_on_disk, "{}", case.name);
        assert_eq!(ended.unknown, before.unknown, "{}", case.name);
        assert_eq!(
            text_of(&file),
            String::from_utf8_lossy(case.after),
            "{}",
            case.name
        );
        assert_eq!(fs::read(&file).unwrap(), case.after, "{}", case.name);
        assert_eq!(
            file_names(&folders.roaming),
            [OsString::from(SETTINGS_FILE)],
            "{}: no temporary file",
            case.name
        );
        scratch.finish();
    }
}

/// Rule (a) for a file that is missing: the folder holds no settings file (`Missing`), and a
/// `set` writes `<key> = <value>` and LF.
#[gpui::test]
fn a_set_writes_a_missing_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-missing");
    let folders = app_folders(&scratch);
    let (settings, _events) = started(&folders, cx);
    assert_eq!(now(&settings, cx).file, SettingsFile::Missing);
    let set = SetChange::Set(SettingValue::Px(14));
    assert_eq!(call(&settings, SettingKey::UiFontSize, &set, cx), Ok(()));
    cx.run_until_parked();
    assert_eq!(
        now(&settings, cx).stored[SettingKey::UiFontSize.index()],
        Stored::Yes
    );
    assert_eq!(
        text_of(&folders.roaming.join(SETTINGS_FILE)),
        "ui_font_size = 14\n"
    );
    scratch.finish();
}
