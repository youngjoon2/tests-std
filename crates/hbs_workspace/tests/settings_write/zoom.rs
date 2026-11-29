use super::{now, snapshots, started, write_settings};
use crate::support::{Scratch, app_folders};
use gpui::{Entity, TestAppContext};
use hbs_workspace::{
    FontZoom, SettingFault, SettingKey, SettingState, SettingValue, Settings, SettingsError,
    Stored, WriteRefusal,
};

const UI: SettingKey = SettingKey::UiFontSize;
const CONTENT: SettingKey = SettingKey::ContentFontSize;

fn apply(
    service: &Entity<Settings>,
    change: FontZoom,
    cx: &mut TestAppContext,
) -> Result<(), SettingsError> {
    service.update(cx, |settings, cx| settings.zoom(change, cx))
}

#[gpui::test]
fn zoom_writes_two_byte_ranges_together_and_restarts_from_disk(cx: &mut TestAppContext) {
    let scratch = Scratch::new("zoom-pair");
    let folders = app_folders(&scratch);
    let original = "# leading\r\nui_font_size = 17 # UI\r\nfuture = 'keep'\r\ncontent_font_size = 13\r\n[other]\r\nx = 8\r\n";
    let path = write_settings(&folders, original.as_bytes());
    let (settings, events) = started(&folders, cx);
    apply(&settings, FontZoom::In, cx).unwrap();
    apply(&settings, FontZoom::In, cx).unwrap();
    cx.run_until_parked();
    let events = snapshots(events.take());
    assert!(!events.is_empty());
    for snapshot in events {
        assert_eq!(
            snapshot.stored[UI.index()],
            snapshot.stored[CONTENT.index()]
        );
    }
    assert_eq!(
        std::fs::read(&path).unwrap(),
        original.replace("17", "19").replace("13", "15").as_bytes()
    );
    let (reopened, _) = started(&folders, cx);
    let state = now(&reopened, cx);
    assert_eq!(
        state.values[UI.index()],
        SettingState::Set(SettingValue::Px(19))
    );
    assert_eq!(
        state.values[CONTENT.index()],
        SettingState::Set(SettingValue::Px(15))
    );
    apply(&reopened, FontZoom::Out, cx).unwrap();
    cx.run_until_parked();
    assert_eq!(
        std::fs::read(&path).unwrap(),
        original.replace("17", "18").replace("13", "14").as_bytes()
    );
    apply(&reopened, FontZoom::Reset, cx).unwrap();
    cx.run_until_parked();
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"# leading\r\nfuture = 'keep'\r\n[other]\r\nx = 8\r\n"
    );
    let reset = now(&reopened, cx);
    assert_eq!(reset.values[UI.index()], SettingState::Unset);
    assert_eq!(reset.values[CONTENT.index()], SettingState::Unset);
}

#[gpui::test]
fn zoom_refuses_either_limit_and_guards_the_file_when_appearance_is_invalid(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("zoom-refused");
    let folders = app_folders(&scratch);
    for (bytes, direction, error) in [
        (
            "ui_font_size = 24\ncontent_font_size = 15",
            FontZoom::In,
            SettingsError::Invalid(SettingFault::OutOfRange { min: 12, max: 24 }),
        ),
        (
            "ui_font_size = 18\ncontent_font_size = 12",
            FontZoom::Out,
            SettingsError::Invalid(SettingFault::OutOfRange { min: 12, max: 24 }),
        ),
        (
            "theme_mode = 'other'\n",
            FontZoom::Reset,
            SettingsError::InvalidAppearance,
        ),
        (
            "language = true\n",
            FontZoom::In,
            SettingsError::InvalidAppearance,
        ),
        (
            "button_depth = true\n",
            FontZoom::Out,
            SettingsError::InvalidAppearance,
        ),
    ] {
        let path = write_settings(&folders, bytes.as_bytes());
        let (settings, events) = started(&folders, cx);
        assert_eq!(
            settings.read_with(cx, |s, _| s.zoom_available(direction)),
            Err(error.clone())
        );
        assert_eq!(apply(&settings, direction, cx), Err(error));
        cx.run_until_parked();
        assert!(events.take().is_empty());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
    }
}

#[gpui::test]
fn an_external_change_or_read_only_file_keeps_both_font_keys_intact(cx: &mut TestAppContext) {
    let scratch = Scratch::new("zoom-external");
    let folders = app_folders(&scratch);
    let path = write_settings(&folders, b"ui_font_size=13\n");
    let (settings, _) = started(&folders, cx);
    let external = b"ui_font_size=22\ncontent_font_size=18\n# external edit\n";
    std::fs::write(&path, external).unwrap();
    apply(&settings, FontZoom::In, cx).unwrap();
    cx.run_until_parked();
    let state = now(&settings, cx);
    for key in [UI, CONTENT] {
        assert_eq!(
            state.stored[key.index()],
            Stored::No(WriteRefusal::ChangedOnDisk)
        );
    }
    assert_eq!(
        apply(&settings, FontZoom::Reset, cx),
        Err(SettingsError::ChangedOnDisk)
    );
    let original = std::fs::metadata(&path).unwrap().permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    std::fs::set_permissions(&path, readonly).unwrap();
    settings.update(cx, |s, cx| s.reload(cx));
    cx.run_until_parked();
    let outcome = apply(&settings, FontZoom::Reset, cx);
    std::fs::set_permissions(&path, original).unwrap();
    assert_eq!(outcome, Err(SettingsError::ReadOnly));
    assert_eq!(std::fs::read(path).unwrap(), external);
}
