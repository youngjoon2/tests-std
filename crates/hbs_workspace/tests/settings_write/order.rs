//! The order of the writes and the reads, and what stays visible (27.20 items 3 to 5, 27.27):
//! two `set`s in a row are written in call order, the second patched over the bytes of the
//! first; a read called after a write reads its bytes, and a write called after a read shows
//! its value while the read is placed; a file changed on disk is not written, nor is anything
//! until a reload, nor after a read that found a file that cannot be used; a failed write
//! stays per key with its step and leftover while another key is written, until that key is
//! written; a path key's new path is asked about once.

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_workspace::fixtures::{SETTINGS_SYNTAX_ERROR, SetChange};
use hbs_workspace::{
    PathReason, PathUse, SaveStep, SettingKey, SettingState, SettingValue, Settings, SettingsEvent,
    SettingsFile, SettingsWriteFailure, Stored, ThemeModeSetting, WriteRefusal,
};

use super::{call, now, snapshots, started, text_of, write_settings};
use crate::documents2::lock_file;
use crate::support::{Scratch, app_folders, file_names, hold_target_open};

fn px(value: u32) -> SetChange {
    SetChange::Set(SettingValue::Px(value))
}

fn mode(mode: ThemeModeSetting) -> SetChange {
    SetChange::Set(SettingValue::Mode(mode))
}

fn ok(answer: Result<(), hbs_workspace::SettingsError>) {
    assert_eq!(answer, Ok(()));
}

const UI: SettingKey = SettingKey::UiFontSize;
const CONTENT: SettingKey = SettingKey::ContentFontSize;
const THEME: SettingKey = SettingKey::ThemeMode;

/// Two keys set in a row are written in call order, the second over the first's bytes; the same
/// key set twice stays `Writing` until its last write ends, and the file holds the last value.
#[gpui::test]
fn writes_in_a_row_are_written_in_call_order(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-row");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let (settings, events) = started(&folders, cx);
    ok(call(&settings, UI, &px(18), cx));
    ok(call(&settings, CONTENT, &px(13), cx));
    cx.run_until_parked();
    assert_eq!(
        text_of(&file),
        "ui_font_size = 18\ncontent_font_size = 13\n"
    );
    let ended = now(&settings, cx);
    assert_eq!(
        (&ended.stored[UI.index()], &ended.stored[CONTENT.index()]),
        (&Stored::Yes, &Stored::Yes)
    );
    events.take();

    ok(call(&settings, UI, &px(20), cx));
    ok(call(&settings, UI, &px(22), cx));
    cx.run_until_parked();
    let stored: Vec<Stored> = snapshots(events.take())
        .iter()
        .map(|snapshot| snapshot.stored[UI.index()].clone())
        .collect();
    assert_eq!(
        stored,
        [
            Stored::Writing,
            Stored::Writing,
            Stored::Writing,
            Stored::Yes
        ]
    );
    assert_eq!(
        now(&settings, cx).values[UI.index()],
        SettingState::Set(SettingValue::Px(22))
    );
    assert_eq!(
        text_of(&file),
        "ui_font_size = 22\ncontent_font_size = 13\n"
    );
    scratch.finish();
}

/// A reload called after a write reads the bytes the write wrote; a write called after a
/// reload is shown with `Writing` in the snapshot of that read, then written.
#[gpui::test]
fn writes_and_reads_run_in_call_order(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-read");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"theme_mode = \"light\"\n");
    let (settings, events) = started(&folders, cx);

    ok(call(&settings, THEME, &mode(ThemeModeSetting::Dark), cx));
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let taken = snapshots(events.take());
    assert_eq!(taken.len(), 3, "the call, the write, the read: {taken:?}");
    let read = &taken[2];
    assert_eq!(read.file, SettingsFile::Read);
    assert_eq!(read.stored[THEME.index()], Stored::Yes);
    assert_eq!(
        read.values[THEME.index()],
        SettingState::Set(SettingValue::Mode(ThemeModeSetting::Dark)),
        "the read found the written value"
    );
    assert_eq!(text_of(&file), "theme_mode = \"dark\"\n");

    settings.update(cx, |settings, cx| settings.reload(cx));
    ok(call(&settings, THEME, &mode(ThemeModeSetting::System), cx));
    cx.run_until_parked();
    let taken = snapshots(events.take());
    assert_eq!(taken.len(), 3, "the call, the read, the write: {taken:?}");
    let system = SettingState::Set(SettingValue::Mode(ThemeModeSetting::System));
    assert_eq!(taken[1].values[THEME.index()], system, "the read shows it");
    assert_eq!(taken[1].stored[THEME.index()], Stored::Writing);
    assert_eq!(taken[2].stored[THEME.index()], Stored::Yes);
    assert_eq!(text_of(&file), "theme_mode = \"system\"\n");
    scratch.finish();
}

/// A file another program changed after the read is not written: `changed_on_disk`, the write
/// and the one waiting behind it `No(ChangedOnDisk)`, the shown values the chosen ones. A
/// later write writes nothing either until `reload`, which clears both and reads the file; then
/// writes are written again.
#[gpui::test]
fn a_file_changed_on_disk_is_not_written(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-changed");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let (settings, events) = started(&folders, cx);
    fs::write(&file, b"ui_font_size = 20\n").unwrap();

    ok(call(&settings, UI, &px(18), cx));
    ok(call(&settings, THEME, &mode(ThemeModeSetting::Dark), cx));
    cx.run_until_parked();
    let refused = Stored::No(WriteRefusal::ChangedOnDisk);
    let ended = now(&settings, cx);
    assert!(ended.changed_on_disk);
    assert_eq!(ended.stored[UI.index()], refused);
    assert_eq!(ended.stored[THEME.index()], refused);
    assert_eq!(
        ended.values[UI.index()],
        SettingState::Set(SettingValue::Px(18))
    );
    assert_eq!(text_of(&file), "ui_font_size = 20\n");

    ok(call(&settings, CONTENT, &px(13), cx));
    cx.run_until_parked();
    assert_eq!(now(&settings, cx).stored[CONTENT.index()], refused);
    assert_eq!(
        text_of(&file),
        "ui_font_size = 20\n",
        "nothing before a reload"
    );
    events.take();

    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let read = now(&settings, cx);
    assert!(!read.changed_on_disk);
    assert!(read.stored.iter().all(|stored| *stored == Stored::Yes));
    assert_eq!(
        read.values[UI.index()],
        SettingState::Set(SettingValue::Px(20))
    );
    assert_eq!(read.values[THEME.index()], SettingState::Unset);

    ok(call(&settings, UI, &px(18), cx));
    cx.run_until_parked();
    assert_eq!(now(&settings, cx).stored[UI.index()], Stored::Yes);
    assert_eq!(text_of(&file), "ui_font_size = 18\n");
    scratch.finish();
}

/// A write called while a reload runs waits for it; when the read finds that another program
/// broke the file, the read shows the waiting value with `Writing`, and the write is refused as
/// changed on disk without reading or writing anything. `changed_on_disk` stays false: the
/// snapshot is what the disk holds.
#[gpui::test]
fn a_write_after_a_read_of_a_broken_file_writes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-broken");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let (settings, events) = started(&folders, cx);
    fs::write(&file, SETTINGS_SYNTAX_ERROR).unwrap();
    settings.update(cx, |settings, cx| settings.reload(cx));
    ok(call(&settings, UI, &px(18), cx));
    cx.run_until_parked();
    let taken = snapshots(events.take());
    assert_eq!(taken.len(), 3, "the call, the read, the write: {taken:?}");
    let chosen = SettingState::Set(SettingValue::Px(18));
    assert!(matches!(taken[1].file, SettingsFile::Broken(_)));
    assert_eq!(taken[1].values[UI.index()], chosen);
    assert_eq!(taken[1].stored[UI.index()], Stored::Writing);
    let ended = &taken[2];
    assert_eq!(
        ended.stored[UI.index()],
        Stored::No(WriteRefusal::ChangedOnDisk)
    );
    assert_eq!(ended.values[UI.index()], chosen);
    assert!(!ended.changed_on_disk);
    assert_eq!(fs::read(&file).unwrap(), SETTINGS_SYNTAX_ERROR);
    scratch.finish();
}

/// What a subscriber saw at each `Changed`: the stored state of the font size and its failed
/// write, read while the event is handled.
type Seen = (Stored, Option<SettingsWriteFailure>);

fn watch(
    settings: &Entity<Settings>,
    cx: &mut TestAppContext,
) -> (Rc<RefCell<Vec<Seen>>>, gpui::Subscription) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let subscription = cx.update(|cx| {
        cx.subscribe(settings, move |settings, event: &SettingsEvent, cx| {
            let SettingsEvent::Changed(snapshot) = event;
            sink.borrow_mut().push((
                snapshot.stored[UI.index()].clone(),
                settings.read(cx).write_failure(UI).cloned(),
            ));
        })
    });
    (seen, subscription)
}

/// A write the system refuses: the target held by another handle fails the replace step, after
/// the temporary file was made and removed; a file nobody may open fails the compare step. The
/// key is `No(Io(failure))` and `write_failure` gives the step, that failure and no leftover,
/// also while the subscriber handles the event; the file and the folder are as they were. A
/// write of another key succeeds and leaves the refusal; a write of the same key clears it.
#[gpui::test]
fn a_failed_write_stays_per_key_with_its_step(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-failed");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let (settings, _events) = started(&folders, cx);
    let (seen, _subscription) = watch(&settings, cx);

    for (step, holding) in [(SaveStep::Replace, true), (SaveStep::Compare, false)] {
        seen.take();
        let held = holding.then(|| hold_target_open(&file));
        let locked = (!holding).then(|| lock_file(&file));
        ok(call(&settings, UI, &px(18), cx));
        cx.run_until_parked();
        drop((held, locked));
        let ended = now(&settings, cx);
        let Stored::No(WriteRefusal::Io(failure)) = &ended.stored[UI.index()] else {
            panic!("{step:?}: not refused: {:?}", ended.stored[UI.index()]);
        };
        let full = SettingsWriteFailure {
            step,
            failure: failure.clone(),
            leftover: None,
        };
        assert_eq!(
            settings.read_with(cx, |settings, _| settings.write_failure(UI).cloned()),
            Some(full.clone()),
            "{step:?}"
        );
        assert_eq!(
            seen.take().last(),
            Some(&(ended.stored[UI.index()].clone(), Some(full))),
            "{step:?}: seen while handled"
        );
        assert_eq!(
            ended.values[UI.index()],
            SettingState::Set(SettingValue::Px(18))
        );
        assert_eq!(text_of(&file), "ui_font_size = 16\n", "{step:?}");
        assert_eq!(
            file_names(&folders.roaming).len(),
            1,
            "{step:?}: no temporary file"
        );
    }

    ok(call(&settings, THEME, &mode(ThemeModeSetting::Dark), cx));
    cx.run_until_parked();
    let other = now(&settings, cx);
    assert_eq!(other.stored[THEME.index()], Stored::Yes);
    assert!(matches!(
        other.stored[UI.index()],
        Stored::No(WriteRefusal::Io(_))
    ));
    assert!(settings.read_with(cx, |settings, _| settings.write_failure(UI).is_some()));
    assert_eq!(text_of(&file), "ui_font_size = 16\ntheme_mode = \"dark\"\n");

    ok(call(&settings, UI, &px(18), cx));
    cx.run_until_parked();
    assert_eq!(now(&settings, cx).stored[UI.index()], Stored::Yes);
    assert_eq!(
        settings.read_with(cx, |settings, _| settings.write_failure(UI).cloned()),
        None
    );
    assert_eq!(text_of(&file), "ui_font_size = 18\ntheme_mode = \"dark\"\n");
    scratch.finish();
}

/// A path key's new path is asked about once when the call is taken (`NotChecked`, then the
/// answer); a reset of it is `Empty` without a question. The file read again gives the path
/// back as written.
#[gpui::test]
fn a_set_path_is_asked_about_once(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-path");
    let folders = app_folders(&scratch);
    let agent = scratch.write(&["에이전트 폴더", "claude.exe"], b"");
    let Some(agent_text) = agent.to_str() else {
        panic!("the scratch path is not Unicode");
    };
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let (settings, events) = started(&folders, cx);
    let key = SettingKey::ClaudePath;
    let set = SetChange::Set(SettingValue::Path(Arc::from(agent_text)));
    ok(call(&settings, key, &set, cx));
    let accepted = snapshots(events.take());
    assert_eq!(accepted.len(), 1);
    assert_eq!(accepted[0].paths[key.index()], PathUse::NotChecked);
    cx.run_until_parked();
    let ended = now(&settings, cx);
    assert_eq!(ended.paths[key.index()], PathUse::Usable);
    assert_eq!(ended.stored[key.index()], Stored::Yes);
    events.take();
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<SettingsEvent>::new(), "one question");

    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    assert_eq!(
        now(&settings, cx).values[key.index()],
        SettingState::Set(SettingValue::Path(Arc::from(agent_text)))
    );
    events.take();

    ok(call(&settings, key, &SetChange::Reset, cx));
    let reset = snapshots(events.take());
    assert_eq!(
        reset[0].paths[key.index()],
        PathUse::Unavailable(PathReason::Empty)
    );
    cx.run_until_parked();
    assert_eq!(snapshots(events.take()).len(), 1, "the write, no question");
    assert_eq!(text_of(&file), "ui_font_size = 16\n");
    scratch.finish();
}
