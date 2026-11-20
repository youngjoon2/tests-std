//! The settings writes of contract 27 row a2 (`hbs_workspace.md` 27.20), part 1b of the
//! contract: package S2-G3b writes the bodies of `Settings::set` and `reset` and the cases of
//! 27.24 ("설정 쓰기") here, with `fixtures::set_cases()`.
//!
//! Until then this module holds the test that sees the stage stub (S2-CG decisions 9): both
//! calls answer `SettingsError::NotInThisStage`, and nothing changes or is written.

use std::fs;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::fixtures::SETTINGS_COMMENTS_UNKNOWN;
use hbs_workspace::{
    SETTINGS_FILE, SettingKey, SettingValue, Settings, SettingsError, SettingsEvent,
};

use crate::support::{Recorder, Scratch, app_folders};

/// The stage stub: after the first read, `set` and `reset` are refused with `NotInThisStage`;
/// the snapshot is the same `Arc`, no event comes and the file keeps its bytes.
#[gpui::test]
fn the_writes_are_stage_stubs(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-stub");
    let folders = app_folders(&scratch);
    let file = folders.roaming.join(SETTINGS_FILE);
    fs::write(&file, SETTINGS_COMMENTS_UNKNOWN).unwrap();
    let settings = cx.new(|cx| Settings::new(Ok(folders.clone()), cx));
    let events = Recorder::<SettingsEvent>::new(&settings, cx);
    cx.run_until_parked();
    assert_eq!(events.take().len(), 1, "the first read");
    let before = settings.read_with(cx, |settings, _| settings.snapshot());

    let set = settings.update(cx, |settings, cx| {
        settings.set(SettingKey::UiFontSize, SettingValue::Px(18), cx)
    });
    assert_eq!(set, Err(SettingsError::NotInThisStage));
    let reset = settings.update(cx, |settings, cx| settings.reset(SettingKey::ThemeMode, cx));
    assert_eq!(reset, Err(SettingsError::NotInThisStage));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<SettingsEvent>::new());
    let after = settings.read_with(cx, |settings, _| settings.snapshot());
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(fs::read(&file).unwrap(), SETTINGS_COMMENTS_UNKNOWN);
    scratch.finish();
}
