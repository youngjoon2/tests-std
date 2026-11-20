//! The hand-written copy of the part-1 tables and strings of the assembly, and the first rows
//! of the explorer after the project of contract 27 opens (S2-CG plan 7.4, 8.1, G-3; written
//! by contract row c1).
//!
//! Written by hand from `ux.md` 1, 2.1.1, 2.1.2, 2.1.3, 3, 4.7 and 11, `hbs_shell.md` 48.5,
//! 48.10 and the plan, not copied from the product constants. A wave package can change the
//! product constants but not these copies, so a silent change of a table or a text fails the
//! copy test; the evidence tests read the documents.
//!
//! The stage-stub text is not here: a stub leaves with the package that writes its body
//! (S2-CG decisions 9).

use gpui::SharedString;
use hbs_ui::icons::Icon;
use hbs_view_explorer::{ExplorerRow, ExplorerRowKind};

/// The commands of part 1 as (id, title), in their order (plan 7.4 item 10).
pub fn expected_commands() -> Vec<(&'static str, &'static str)> {
    vec![
        ("hbstudio.project.open_folder", "프로젝트: 폴더 열기"),
        ("hbstudio.project.rescan", "프로젝트: 새로 고침"),
        ("shell.finder.file", "파일: 파일 찾기"),
        ("hbstudio.file.new_document", "파일: 새 문서"),
        ("shell.settings.open", "설정: 설정 열기"),
        ("hbstudio.settings.open_file", "설정: 설정 파일 열기"),
        ("hbstudio.editor.find", "편집기: 찾기"),
        ("hbstudio.editor.replace", "편집기: 바꾸기"),
        ("hbstudio.window.close", "창: 닫기"),
    ]
}

/// The app menu as (label, the id of the command it runs), in its order (plan 7.4 item 11,
/// OD-26; `ux.md` 1).
pub fn expected_menu() -> Vec<(&'static str, &'static str)> {
    vec![
        ("폴더 열기", "hbstudio.project.open_folder"),
        ("새 문서", "hbstudio.file.new_document"),
        ("저장", "shell.tab.save"),
        ("설정", "shell.settings.open"),
        ("종료", "hbstudio.window.close"),
    ]
}

/// The ids of the three status items, in the order they are registered (plan 7.4 item 7;
/// `ux.md` 1: document, settings, message).
pub fn expected_status_items() -> [&'static str; 3] {
    [
        "hbstudio.status.document",
        "hbstudio.status.settings",
        "hbstudio.status.message",
    ]
}

/// The changed-on-disk question as plain parts (plan 7.4, OD-13; `ux.md` 4.7). `initial` is
/// the index of the answer focused when it opens and `cancel` the one `escape` chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedOnDisk {
    pub title: &'static str,
    pub detail: &'static str,
    pub choices: [&'static str; 3],
    pub reload: usize,
    pub overwrite: usize,
    pub initial: usize,
    pub cancel: usize,
    /// Tab titles and the message for each.
    pub messages: Vec<(&'static str, &'static str)>,
}

/// The changed-on-disk question. The titles are invented.
pub fn expected_changed_on_disk() -> ChangedOnDisk {
    ChangedOnDisk {
        title: "디스크의 파일이 바뀌었습니다",
        detail: "다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있습니다. 덮어쓰면 디스크의 변경이 사라집니다.",
        choices: ["다시 읽기", "덮어쓰기", "취소"],
        reload: 0,
        overwrite: 1,
        initial: 2,
        cancel: 2,
        messages: vec![
            (
                "boot.hbt",
                "'boot.hbt'이(가) 다른 프로그램에서 바뀌었습니다.",
            ),
            (
                "power cycle.hbt",
                "'power cycle.hbt'이(가) 다른 프로그램에서 바뀌었습니다.",
            ),
        ],
    }
}

/// The fixed words of the status items and the reasons of a command that cannot run now
/// (`hbstudio.md` 49.7, 49.11, 49.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusWords {
    /// `STATUS_UNSAVED` (`ux.md` 3).
    pub unsaved: &'static str,
    /// `STATUS_SAVING` (`ux.md` 3).
    pub saving: &'static str,
    /// `STATUS_SAVE_FAILED` (`ux.md` 1).
    pub save_failed: &'static str,
    /// `STATUS_SETTINGS_FILE_ERROR` (`ux.md` 11).
    pub settings_file_error: &'static str,
    /// `STATUS_SETTINGS_INVALID` (plan 7.4 item 7).
    pub settings_invalid: &'static str,
    /// `STATUS_SETTINGS_CHANGED_ON_DISK` [출발점].
    pub settings_changed_on_disk: &'static str,
    /// `STATUS_SETTINGS_NOT_STORED` (plan 7.4 item 7).
    pub settings_not_stored: &'static str,
    /// `UNAVAILABLE_NO_FOLDER` (`ux.md` 2.1.2).
    pub no_folder: &'static str,
    /// `UNAVAILABLE_NO_SETTINGS_FOLDER` (`ux.md` 11).
    pub no_settings_folder: &'static str,
    /// `UNAVAILABLE_NO_SETTINGS_FILE` [출발점].
    pub no_settings_file: &'static str,
    /// `UNAVAILABLE_PENDING` (`ux.md` 3).
    pub pending: &'static str,
    /// `UNKNOWN_VALUE` (`ux.md` 3).
    pub unknown_value: &'static str,
    /// `NOTICES_MAX` [출발점].
    pub notices_max: usize,
}

/// The fixed words.
pub fn expected_status_words() -> StatusWords {
    StatusWords {
        unsaved: "저장 안 됨",
        saving: "저장 중",
        save_failed: "저장하지 못함",
        settings_file_error: "설정 파일 오류",
        settings_invalid: "잘못된 설정",
        settings_changed_on_disk: "디스크의 설정 파일이 바뀜",
        settings_not_stored: "설정이 저장되지 않음",
        no_folder: "열린 폴더 없음",
        no_settings_folder: "설정 폴더를 알 수 없음",
        no_settings_file: "설정 파일 없음",
        pending: "찾는 중",
        unknown_value: "이 버전이 모르는 값",
        notices_max: 100,
    }
}

/// The rows of the explorer after `open_folder` over the project of contract 27 (its
/// `PROJECT_FILES` and `PROJECT_EMPTY_FOLDERS` written to a scratch folder) and the end of
/// the scan, with nothing expanded and no filter: the entries at depth 0 in the contract order
/// of `hbs_workspace.md` 27.4 (folders, then files; `.hbstudio` and `target` are not listed),
/// with the rules and icons of `hbs_view_explorer.md` 49.3 and 49.4.3. Entry numbers are those
/// of the whole scan: `drafts` 0, `tests` 1, `tests/전원 시험` 2, its test file 3,
/// `tests/boot.hbt` 4, `README.md` 5. None of these rows reads the test index, so the rows do
/// not depend on any file of the N lane.
pub fn expected_explorer_after_open() -> Vec<ExplorerRow> {
    let row = |entry: u32, label: &str, kind: ExplorerRowKind, icon: Icon| ExplorerRow {
        entry: Some(entry),
        test: None,
        depth: 0,
        label: SharedString::from(label.to_owned()),
        kind,
        note: None,
        icon: Some(icon),
    };
    vec![
        row(
            0,
            "drafts",
            ExplorerRowKind::Folder { expanded: false },
            Icon::Folder,
        ),
        row(
            1,
            "tests",
            ExplorerRowKind::Folder { expanded: false },
            Icon::Folder,
        ),
        row(
            5,
            "README.md",
            ExplorerRowKind::File { expanded: None },
            Icon::File,
        ),
    ]
}
