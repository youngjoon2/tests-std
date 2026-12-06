//! The lines of the document and settings items, and the kinds' icons and tones
//! (`hbstudio.md` 49.7).

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use crate::support::korean::{document_status, more_text, settings_status};
use hbs_ui::{StatusTone, icons::Icon};
use hbs_workspace::{
    BrokenFile, FolderError, IoFailure, KnownFolder, SaveError, SettingFault, SettingKey,
    SettingState, SettingsFile, SettingsSnapshot, Stored, WriteRefusal,
    fixtures::{snapshot_lf, snapshot_not_read},
};
use hbstudio::{StatusKind, StatusLine};

fn line(kind: StatusKind, text: &str) -> StatusLine {
    StatusLine::new(kind, text, text.to_owned())
}

/// Catches a missing or extra line, a wrong order, `저장 중` shown without a running save,
/// a failed save shown without its cause, or lines for no active document.
#[test]
fn the_document_item_shows_unsaved_saving_and_a_failed_save_in_that_order() {
    assert_eq!(document_status(None), []);
    let clean = (*snapshot_lf("test 가\n")).clone();
    assert_eq!(document_status(Some(&clean)), []);
    let mut dirty = clean.clone();
    dirty.dirty = true;
    assert_eq!(
        document_status(Some(&dirty)),
        [line(StatusKind::Unsaved, "저장 안 됨")]
    );
    let mut saving = clean.clone();
    saving.saving = Some(clean.revision);
    assert_eq!(
        document_status(Some(&saving)),
        [line(StatusKind::Saving, "저장 중")]
    );
    let mut both = dirty.clone();
    both.saving = Some(clean.revision);
    assert_eq!(
        document_status(Some(&both)),
        [
            line(StatusKind::Unsaved, "저장 안 됨"),
            line(StatusKind::Saving, "저장 중")
        ]
    );
    let mut failed = dirty.clone();
    failed.save_error = Some(SaveError::Io {
        step: hbs_workspace::SaveStep::Replace,
        failure: IoFailure {
            kind: ErrorKind::PermissionDenied,
            os_code: Some(5),
            message: "액세스가 거부되었습니다.\r\n".to_owned(),
        },
        leftover: Some(hbs_workspace::Leftover {
            path: Arc::from(Path::new(r"C:\hbs-fixture\.hbs-save-1-1.tmp")),
            failure: IoFailure {
                kind: ErrorKind::Other,
                os_code: Some(32),
                message: String::new(),
            },
        }),
    });
    let text = "저장하지 못함: 파일을 바꾸지 못함: 운영체제 원문: 액세스가 거부되었습니다. · 남은 임시 파일 C:\\hbs-fixture\\.hbs-save-1-1.tmp: 시스템 오류 32";
    assert_eq!(
        document_status(Some(&failed)),
        [
            line(StatusKind::Unsaved, "저장 안 됨"),
            line(StatusKind::SaveFailed, text)
        ]
    );
}

fn read(snapshot: impl FnOnce(&mut SettingsSnapshot)) -> SettingsSnapshot {
    let mut read = snapshot_not_read();
    read.file = SettingsFile::Read;
    read.values = std::array::from_fn(|_| SettingState::Unset);
    snapshot(&mut read);
    read
}

fn invalid() -> SettingState {
    SettingState::Invalid {
        raw: Arc::from("\"Dark\""),
        fault: SettingFault::UnknownWord,
    }
}

/// Catches a settings item shown while nothing is wrong (also before the first read), a
/// problem missed, the wrong order of problems, a wrong count, or a tooltip that does not name
/// them all.
#[test]
fn the_settings_item_names_the_first_problem_and_counts_the_others() {
    assert_eq!(settings_status(&snapshot_not_read()), None);
    assert_eq!(settings_status(&read(|_| {})), None);
    assert_eq!(
        settings_status(&read(|s| s.file = SettingsFile::Missing)),
        None
    );
    let no_folder = read(|s| {
        s.file = SettingsFile::NoFolder(FolderError::Unavailable {
            folder: KnownFolder::RoamingAppData,
            os_code: 3,
            message: "EXAMPLE".to_owned(),
        })
    });
    assert_eq!(
        settings_status(&no_folder),
        Some(line(
            StatusKind::SettingsUnavailable,
            "쓸 수 없음(설정 폴더를 알 수 없음: 시스템 오류 3)"
        ))
    );
    for file in [
        SettingsFile::Broken(BrokenFile::new(None, "expected `=`")),
        SettingsFile::Unreadable(IoFailure {
            kind: ErrorKind::PermissionDenied,
            os_code: Some(5),
            message: "거부".to_owned(),
        }),
        SettingsFile::TooLarge {
            size: 2_000_000,
            limit: 1_048_576,
        },
    ] {
        let snapshot = read(|s| s.file = file.clone());
        assert_eq!(
            settings_status(&snapshot),
            Some(line(StatusKind::SettingsFileError, "설정 파일 오류")),
            "{file:?}"
        );
    }
    let one_invalid = read(|s| s.values[SettingKey::UiFontSize.index()] = invalid());
    assert_eq!(
        settings_status(&one_invalid),
        Some(line(
            StatusKind::SettingsInvalid,
            "잘못된 설정: UI 글꼴 크기"
        ))
    );
    let all = read(|s| {
        s.values[SettingKey::CopilotPath.index()] = invalid();
        s.values[SettingKey::ThemeMode.index()] = invalid();
        s.changed_on_disk = true;
        s.stored[SettingKey::ClaudePath.index()] = Stored::No(WriteRefusal::ChangedOnDisk);
    });
    assert_eq!(
        settings_status(&all),
        Some(StatusLine::new(
            StatusKind::SettingsInvalid,
            "잘못된 설정: 테마 외 3건",
            "잘못된 설정: 테마 · 잘못된 설정: Copilot의 실행 파일 경로 · 디스크의 설정 파일이 바뀜 · 설정이 저장되지 않음: Claude의 실행 파일 경로"
        ))
    );
    let changed = read(|s| s.changed_on_disk = true);
    assert_eq!(
        settings_status(&changed),
        Some(line(
            StatusKind::SettingsChangedOnDisk,
            "디스크의 설정 파일이 바뀜"
        ))
    );
    let not_stored = read(|s| {
        s.stored[SettingKey::ContentFontSize.index()] = Stored::No(WriteRefusal::ChangedOnDisk)
    });
    assert_eq!(
        settings_status(&not_stored),
        Some(line(
            StatusKind::SettingsNotStored,
            "설정이 저장되지 않음: 내용 글꼴 크기"
        ))
    );
    let writing = read(|s| s.stored[SettingKey::ContentFontSize.index()] = Stored::Writing);
    assert_eq!(settings_status(&writing), None);
}

/// Catches a wrong count text or a count for none.
#[test]
fn more_text_counts_the_others() {
    assert_eq!(more_text(0), "");
    assert_eq!(more_text(1), " 외 1건");
    assert_eq!(more_text(12), " 외 12건");
}

/// Catches a line with a line break in it, or a tooltip that loses the full text.
#[test]
fn a_status_line_is_one_line_and_its_tooltip_the_full_text() {
    let line = StatusLine::new(StatusKind::NoticeError, "가\r\n\r\n나\n다\r", "전체");
    assert_eq!(line.text.as_ref(), "가 나 다 ");
    assert_eq!(line.tooltip.as_ref(), "전체");
    assert_eq!(line.icon(), Icon::Error);
}

/// Catches a kind drawn with another icon or tone than `hbstudio.md` 49.7 gives (a hand copy
/// of that table).
#[test]
fn each_kind_has_its_icon_and_tone() {
    let table = [
        (StatusKind::Unsaved, Icon::File, "Info"),
        (StatusKind::Saving, Icon::Refresh, "Info"),
        (StatusKind::SaveFailed, Icon::Error, "Error"),
        (StatusKind::SettingsUnavailable, Icon::Error, "Error"),
        (StatusKind::SettingsFileError, Icon::Error, "Error"),
        (StatusKind::SettingsInvalid, Icon::Warning, "Warning"),
        (StatusKind::SettingsChangedOnDisk, Icon::Warning, "Warning"),
        (StatusKind::SettingsNotStored, Icon::Error, "Error"),
        (StatusKind::NoticeError, Icon::Error, "Error"),
        (StatusKind::NoticeWarning, Icon::Warning, "Warning"),
    ];
    for (kind, icon, tone) in table {
        assert_eq!(kind.icon(), icon, "{kind:?}");
        let tone_name = match kind.tone() {
            StatusTone::Error => "Error",
            StatusTone::Warning => "Warning",
            StatusTone::Success => "Success",
            StatusTone::Info => "Info",
            StatusTone::Hint => "Hint",
            StatusTone::Neutral => "Neutral",
        };
        assert_eq!(tone_name, tone, "{kind:?}");
    }
}
