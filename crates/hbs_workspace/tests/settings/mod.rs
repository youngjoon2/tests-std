//! Reading the settings (`hbs_workspace.md` 27.7). Package S2-G3 writes the behaviour tests
//! here: every `SettingsFile` state with its values, and `fixtures::settings_cases()` written
//! into the roaming folder of `support::app_folders` and read.
//!
//! Until then this module holds the test that sees the stage stub (S2-CG decisions 9):
//! `reload` reads nothing, so the snapshot stays the one before the first read.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::fixtures::{SETTINGS_ALL_KEYS, snapshot_not_read};
use hbs_workspace::{SETTINGS_FILE, Settings, SettingsEvent};

use crate::support::{Recorder, Scratch, app_folders};

#[gpui::test]
fn reload_reads_nothing_in_the_skeleton(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-settings-stub");
    let folders = app_folders(&scratch);
    scratch.write(&["roaming", SETTINGS_FILE], SETTINGS_ALL_KEYS);
    let settings = cx.new(|cx| Settings::new(Ok(folders), cx));
    let events = Recorder::<SettingsEvent>::new(&settings, cx);
    let before = settings.read_with(cx, |settings, _| settings.snapshot());

    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();

    assert_eq!(events.take(), Vec::<SettingsEvent>::new());
    let after = settings.read_with(cx, |settings, _| settings.snapshot());
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(*after, snapshot_not_read());
    scratch.finish();
}
