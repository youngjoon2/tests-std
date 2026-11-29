//! The settings writes of contract 27 row a2 (`hbs_workspace.md` 27.20), part 1b of the
//! contract (package S2-G3b), on settings files in the roaming folder of
//! `support::app_folders`: the bytes of each case of `fixtures::set_cases()` (`cases`); the
//! order of writes and reads, a file changed on disk, a failed write that stays per key with
//! its second cause (`order`); the refusals at once and the refusal of the range patch
//! (`refusals`). The case list is 27.24, "설정 쓰기".

mod cases;
mod order;
mod refusals;
mod zoom;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_workspace::fixtures::SetChange;
use hbs_workspace::{
    AppFolders, SETTINGS_FILE, SettingKey, Settings, SettingsError, SettingsEvent, SettingsSnapshot,
};

use crate::support::Recorder;

/// Writes the settings file of the app folders and returns its path.
pub fn write_settings(folders: &AppFolders, bytes: &[u8]) -> PathBuf {
    let path = folders.roaming.join(SETTINGS_FILE);
    if let Err(error) = fs::write(&path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
    path
}

/// A settings service over `folders` with a recorder of its events, after its first read
/// ended; the events of that read are taken.
pub fn started(
    folders: &AppFolders,
    cx: &mut TestAppContext,
) -> (Entity<Settings>, Recorder<SettingsEvent>) {
    let folders = folders.clone();
    let settings = cx.new(|cx| Settings::new(Ok(folders), cx));
    let events = Recorder::new(&settings, cx);
    cx.run_until_parked();
    assert!(!events.take().is_empty(), "the first read");
    (settings, events)
}

/// The snapshots of a list of `Changed` events.
pub fn snapshots(events: Vec<SettingsEvent>) -> Vec<Arc<SettingsSnapshot>> {
    events
        .into_iter()
        .map(|SettingsEvent::Changed(snapshot)| snapshot)
        .collect()
}

/// The current snapshot.
pub fn now(settings: &Entity<Settings>, cx: &mut TestAppContext) -> Arc<SettingsSnapshot> {
    settings.read_with(cx, |settings, _| settings.snapshot())
}

/// `set` or `reset` of `key`.
pub fn call(
    settings: &Entity<Settings>,
    key: SettingKey,
    change: &SetChange,
    cx: &mut TestAppContext,
) -> Result<(), SettingsError> {
    settings.update(cx, |settings, cx| match change {
        SetChange::Set(value) => settings.set(key, value.clone(), cx),
        SetChange::Reset => settings.reset(key, cx),
    })
}

/// The bytes of the file at `path` as text, for a readable comparison.
pub fn text_of(path: &Path) -> String {
    match fs::read(path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => panic!("{} is not UTF-8: {error}", path.display()),
        },
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}
