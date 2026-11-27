//! Setting 11, the approval of AI operations (`quality-rules.md` 2 row 11; contract 59 4.2;
//! `hbs_workspace.md` 「AI 조작의 승인」; package AIC-S): the file's `true` is on, `false` and no
//! key are off; any other value is invalid with its raw text and `WrongType` and is off; a
//! file that cannot be used, a file not read yet and unknown folders are off. On is never
//! guessed: `SettingsSnapshot::agent_operations_without_approval` is `true` for the value
//! `true` only.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::fixtures::snapshot_not_read;
use hbs_workspace::{
    FolderError, KnownFolder, SETTINGS_MAX_BYTES, SettingFault, SettingKey, SettingState,
    SettingValue, Settings, SettingsFile, SettingsSnapshot,
};

use super::{changed, start, write_settings};
use crate::documents2::lock_file;
use crate::support::{Scratch, app_folders};

const KEY: SettingKey = SettingKey::AgentOperationsWithoutApproval;

fn invalid(raw: &str) -> SettingState {
    SettingState::Invalid {
        raw: Arc::from(raw),
        fault: SettingFault::WrongType,
    }
}

/// The snapshot the first read of `bytes` gives.
fn read(bytes: &[u8], cx: &mut TestAppContext) -> Arc<SettingsSnapshot> {
    let scratch = Scratch::new("ws-aic-s-read");
    let folders = app_folders(&scratch);
    write_settings(&folders, bytes);
    let (_settings, events) = start(&folders, cx);
    cx.run_until_parked();
    let snapshots = changed(events.take());
    scratch.finish();
    match snapshots.first() {
        Some(first) => Arc::clone(first),
        None => panic!("no read of {:?}", String::from_utf8_lossy(bytes)),
    }
}

/// Catches a reader that takes a text or an integer for the flag (`"true"` read as on), one
/// that drops an invalid value instead of keeping its raw text, and a meaning that turns
/// anything but `true` on: each text reads as its state, and only `true` is on.
#[gpui::test]
fn only_the_boolean_true_turns_setting_11_on(cx: &mut TestAppContext) {
    let cases: [(&str, &[u8], SettingState, bool); 7] = [
        (
            "true",
            b"agent_operations_without_approval = true\n",
            SettingState::Set(SettingValue::Flag(true)),
            true,
        ),
        (
            "false",
            b"agent_operations_without_approval = false\n",
            SettingState::Set(SettingValue::Flag(false)),
            false,
        ),
        (
            "no key",
            b"theme_mode = \"dark\"\n",
            SettingState::Unset,
            false,
        ),
        (
            "the text \"true\"",
            b"agent_operations_without_approval = \"true\"\n",
            invalid("\"true\""),
            false,
        ),
        (
            "an integer",
            b"agent_operations_without_approval = 1\n",
            invalid("1"),
            false,
        ),
        (
            "a table",
            b"[agent_operations_without_approval]\nx = true\n",
            invalid("[agent_operations_without_approval]"),
            false,
        ),
        (
            "an array of true",
            b"agent_operations_without_approval = [true]\n",
            invalid("[true]"),
            false,
        ),
    ];
    for (name, bytes, state, on) in cases {
        let snapshot = read(bytes, cx);
        assert_eq!(snapshot.file, SettingsFile::Read, "{name}");
        assert_eq!(snapshot.values[KEY.index()], state, "{name}");
        assert_eq!(snapshot.agent_operations_without_approval(), on, "{name}");
    }
}

/// Catches a meaning that reads `true` out of a file that cannot be used: a broken file whose
/// only key says `true` (twice), the same file held by another handle, a file over the size
/// limit; and catches on before the first read ends or without folders. Every one is off and
/// its value is not known.
#[gpui::test]
fn a_file_that_cannot_be_used_leaves_setting_11_off(cx: &mut TestAppContext) {
    let twice =
        b"agent_operations_without_approval = true\nagent_operations_without_approval = true\n";
    let broken = read(twice, cx);
    assert!(
        matches!(broken.file, SettingsFile::Broken(_)),
        "{:?}",
        broken.file
    );
    assert_eq!(broken.values[KEY.index()], SettingState::Unknown);
    assert!(!broken.agent_operations_without_approval());

    let scratch = Scratch::new("ws-aic-s-unusable");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"agent_operations_without_approval = true\n");
    let held = lock_file(&file);
    let (settings, events) = start(&folders, cx);
    let before = settings.read_with(cx, |settings, _| settings.snapshot());
    assert_eq!(*before, snapshot_not_read());
    assert!(!before.agent_operations_without_approval(), "not read yet");
    cx.run_until_parked();
    drop(held);
    let unreadable = changed(events.take());
    assert!(
        matches!(unreadable[0].file, SettingsFile::Unreadable(_)),
        "{:?}",
        unreadable[0].file
    );
    assert!(!unreadable[0].agent_operations_without_approval());

    let mut large = b"agent_operations_without_approval = true\n".to_vec();
    large.resize(SETTINGS_MAX_BYTES + 1, b'#');
    write_settings(&folders, &large);
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let too_large = changed(events.take());
    assert!(
        matches!(too_large[0].file, SettingsFile::TooLarge { .. }),
        "{:?}",
        too_large[0].file
    );
    assert!(!too_large[0].agent_operations_without_approval());

    // The same bytes, readable now: on, so the file is what was off.
    write_settings(&folders, b"agent_operations_without_approval = true\n");
    settings.update(cx, |settings, cx| settings.reload(cx));
    cx.run_until_parked();
    let readable = changed(events.take());
    assert!(readable[0].agent_operations_without_approval());
    scratch.finish();

    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 2,
        message: "EXAMPLE".to_owned(),
    };
    let without = cx.new(|cx| Settings::new(Err(error), cx));
    let snapshot = without.read_with(cx, |settings, _| settings.snapshot());
    assert!(matches!(snapshot.file, SettingsFile::NoFolder(_)));
    assert!(!snapshot.agent_operations_without_approval());
}

/// Catches a meaning that is not the shown value: from a `set` on the snapshot shows the
/// chosen value at once (27.20 item 2), so on and off follow the toggle's write, and a
/// `reset` is off again.
#[gpui::test]
fn setting_11_follows_its_writes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-aic-s-write");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"theme_mode = \"dark\"\n");
    let (settings, _events) = start(&folders, cx);
    cx.run_until_parked();
    let now = |cx: &mut TestAppContext| settings.read_with(cx, |settings, _| settings.snapshot());
    assert!(!now(cx).agent_operations_without_approval());
    let set = |on: bool, cx: &mut TestAppContext| {
        settings.update(cx, |settings, cx| {
            settings.set(KEY, SettingValue::Flag(on), cx)
        })
    };
    assert_eq!(set(true, cx), Ok(()));
    assert!(now(cx).agent_operations_without_approval(), "at once");
    cx.run_until_parked();
    assert_eq!(
        std::fs::read(&file).ok().as_deref(),
        Some(&b"theme_mode = \"dark\"\nagent_operations_without_approval = true\n"[..])
    );
    assert_eq!(set(false, cx), Ok(()));
    assert!(!now(cx).agent_operations_without_approval());
    assert_eq!(set(true, cx), Ok(()));
    cx.run_until_parked();
    assert_eq!(
        settings.update(cx, |settings, cx| settings.reset(KEY, cx)),
        Ok(())
    );
    assert!(!now(cx).agent_operations_without_approval());
    cx.run_until_parked();
    assert_eq!(
        std::fs::read(&file).ok().as_deref(),
        Some(&b"theme_mode = \"dark\"\n"[..])
    );
    scratch.finish();
}
