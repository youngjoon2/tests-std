//! What `set` and `reset` refuse (27.20 item 1, 4.4): at once, in the order `WrongKind`,
//! `Invalid`, `NotRead`, `FileNotUsable`, with nothing changed, no event and the file as it
//! was; and the write the range patch refuses (a key written as a table header), which writes
//! nothing and says why.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::fixtures::{SETTINGS_SYNTAX_ERROR, SetChange};
use hbs_workspace::{
    FolderError, KnownFolder, PatchError, SETTINGS_MAX_BYTES, SettingFault, SettingKey,
    SettingValue, Settings, SettingsError, SettingsEvent, SettingsFile, Stored, ThemeModeSetting,
    WriteRefusal,
};

use super::{call, now, started, text_of, write_settings};
use crate::documents2::lock_file;
use crate::support::{Recorder, Scratch, app_folders};

fn px(value: u32) -> SetChange {
    SetChange::Set(SettingValue::Px(value))
}

fn path(text: &str) -> SetChange {
    SetChange::Set(SettingValue::Path(Arc::from(text)))
}

fn mode() -> SetChange {
    SetChange::Set(SettingValue::Mode(ThemeModeSetting::Dark))
}

fn flag(on: bool) -> SetChange {
    SetChange::Set(SettingValue::Flag(on))
}

const OUT_OF_RANGE: SettingsError =
    SettingsError::Invalid(SettingFault::OutOfRange { min: 12, max: 24 });

/// Before the first read ends: `NotRead` for `set` and `reset`, but a value of the wrong kind
/// or out of range is refused first. After it: every kind that does not fit and every value
/// that is not one of its setting. Nothing changes, nothing is emitted, the file keeps its
/// bytes.
#[gpui::test]
fn refusals_come_in_their_order_and_change_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-refused");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"ui_font_size = 16\n");
    let settings = cx.new(|cx| Settings::new(Ok(folders.clone()), cx));
    let events = Recorder::<SettingsEvent>::new(&settings, cx);
    let not_read = now(&settings, cx);
    let before_read = [
        (SettingKey::UiFontSize, px(18), SettingsError::NotRead),
        (
            SettingKey::ThemeMode,
            SetChange::Reset,
            SettingsError::NotRead,
        ),
        (SettingKey::UiFontSize, px(99), OUT_OF_RANGE),
        (SettingKey::ClaudePath, px(99), SettingsError::WrongKind),
    ];
    for (key, change, expected) in before_read {
        assert_eq!(
            call(&settings, key, &change, cx),
            Err(expected),
            "{key:?} {change:?}"
        );
    }
    assert_eq!(events.take(), Vec::<SettingsEvent>::new());
    assert!(Arc::ptr_eq(&not_read, &now(&settings, cx)));
    cx.run_until_parked();
    assert_eq!(events.take().len(), 1, "the first read");

    let read = now(&settings, cx);
    let after_read = [
        (SettingKey::UiFontSize, mode(), SettingsError::WrongKind),
        (
            SettingKey::ContentFontSize,
            path(r"C:\hbs-fixture\a.exe"),
            SettingsError::WrongKind,
        ),
        (SettingKey::ThemeMode, px(16), SettingsError::WrongKind),
        (
            SettingKey::ThemeMode,
            path(r"C:\hbs-fixture\a.exe"),
            SettingsError::WrongKind,
        ),
        (SettingKey::ClaudePath, mode(), SettingsError::WrongKind),
        (SettingKey::CodexCliPath, px(12), SettingsError::WrongKind),
        // Setting 11 takes a flag only, and no other setting takes one (package AIC-S).
        (
            SettingKey::AgentOperationsWithoutApproval,
            px(1),
            SettingsError::WrongKind,
        ),
        (
            SettingKey::AgentOperationsWithoutApproval,
            path(r"C:\hbs-fixture\a.exe"),
            SettingsError::WrongKind,
        ),
        (SettingKey::UiFontSize, flag(true), SettingsError::WrongKind),
        (SettingKey::ThemeMode, flag(false), SettingsError::WrongKind),
        (SettingKey::ClaudePath, flag(true), SettingsError::WrongKind),
        (SettingKey::UiFontSize, px(11), OUT_OF_RANGE),
        (SettingKey::ContentFontSize, px(25), OUT_OF_RANGE),
        (
            SettingKey::ClaudePath,
            path("claude.exe"),
            SettingsError::Invalid(SettingFault::NotAbsolutePath),
        ),
        (
            SettingKey::CopilotPath,
            path(""),
            SettingsError::Invalid(SettingFault::NotAbsolutePath),
        ),
    ];
    for (key, change, expected) in after_read {
        assert_eq!(
            call(&settings, key, &change, cx),
            Err(expected),
            "{key:?} {change:?}"
        );
    }
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<SettingsEvent>::new());
    assert!(Arc::ptr_eq(&read, &now(&settings, cx)));
    assert_eq!(text_of(&file), "ui_font_size = 16\n");
    scratch.finish();
}

/// A file that cannot be used refuses `set` and `reset` with `FileNotUsable` and keeps its
/// bytes: broken, held by another handle while it was read, over the size limit (written by
/// its length), and no folders at all.
#[gpui::test]
fn a_file_that_cannot_be_used_is_not_written(cx: &mut TestAppContext) {
    let oversized = vec![b'#'; SETTINGS_MAX_BYTES + 1];
    let cases: [(&str, &[u8], bool); 3] = [
        ("broken", SETTINGS_SYNTAX_ERROR, false),
        ("unreadable", b"ui_font_size = 16\n", true),
        ("too large", &oversized, false),
    ];
    for (name, bytes, lock) in cases {
        let scratch = Scratch::new("ws2b-write-unusable");
        let folders = app_folders(&scratch);
        let file = write_settings(&folders, bytes);
        let held = lock.then(|| lock_file(&file));
        let (settings, events) = started(&folders, cx);
        drop(held);
        let read = now(&settings, cx);
        assert!(
            matches!(
                read.file,
                SettingsFile::Broken(_)
                    | SettingsFile::Unreadable(_)
                    | SettingsFile::TooLarge { .. }
            ),
            "{name}: {:?}",
            read.file
        );
        for change in [px(18), SetChange::Reset] {
            assert_eq!(
                call(&settings, SettingKey::UiFontSize, &change, cx),
                Err(SettingsError::FileNotUsable),
                "{name}"
            );
        }
        cx.run_until_parked();
        assert_eq!(events.take(), Vec::<SettingsEvent>::new(), "{name}");
        assert!(Arc::ptr_eq(&read, &now(&settings, cx)), "{name}");
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "{name}");
        scratch.finish();
    }

    let no_folder = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: -1,
        message: "EXAMPLE".to_owned(),
    };
    let without = cx.new(|cx| Settings::new(Err(no_folder), cx));
    for change in [px(18), SetChange::Reset] {
        assert_eq!(
            call(&without, SettingKey::UiFontSize, &change, cx),
            Err(SettingsError::FileNotUsable)
        );
    }
}

/// A key written as a table header cannot be rewritten by a range patch: the call is taken, the
/// write refuses with `No(Patch(NotAScalar))` and writes nothing, for `set` and for `reset`.
#[gpui::test]
fn the_range_patch_refuses_a_table_header(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-write-patch");
    let folders = app_folders(&scratch);
    let file = write_settings(&folders, b"[theme_mode]\nx = 1\n");
    let (settings, _events) = started(&folders, cx);
    assert_eq!(now(&settings, cx).file, SettingsFile::Read);
    for change in [mode(), SetChange::Reset] {
        assert_eq!(call(&settings, SettingKey::ThemeMode, &change, cx), Ok(()));
        cx.run_until_parked();
        assert_eq!(
            now(&settings, cx).stored[SettingKey::ThemeMode.index()],
            Stored::No(WriteRefusal::Patch(PatchError::NotAScalar)),
            "{change:?}"
        );
        assert_eq!(
            settings.read_with(cx, |settings, _| settings
                .write_failure(SettingKey::ThemeMode)
                .cloned()),
            None
        );
        assert_eq!(text_of(&file), "[theme_mode]\nx = 1\n");
    }
    scratch.finish();
}
