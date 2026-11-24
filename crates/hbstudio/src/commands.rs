//! The palette commands and the app menu of part 1 (`hbstudio.md` 49.11; S2-CG plan 7.4
//! items 10 to 12, OD-26).
//!
//! Written by contract row c1: the tables and the reasons. The assembly registers them and
//! does what they name (`assembly_register.rs`, `assembly_commands.rs`; package S2-G7, 49.17).

use hbs_shell::{COMMAND_TAB_SAVE, FILE_FINDER, SETTINGS_OPEN};

/// `프로젝트: 폴더 열기`: the system path dialog, then `Assembly::open_folder`.
pub const COMMAND_OPEN_FOLDER: &str = "hbstudio.project.open_folder";
/// `프로젝트: 새로 고침`: `Project::rescan`.
pub const COMMAND_RESCAN: &str = "hbstudio.project.rescan";
/// `파일: 새 문서`: the system path dialog for a new path, then `Documents::create`.
pub const COMMAND_NEW_DOCUMENT: &str = "hbstudio.file.new_document";
/// `설정: 설정 파일 열기`: `settings.toml` of the roaming folder as a document of the main
/// window.
pub const COMMAND_OPEN_SETTINGS_FILE: &str = "hbstudio.settings.open_file";
/// `편집기: 찾기`: the find bar of the active tab's view.
pub const COMMAND_EDITOR_FIND: &str = "hbstudio.editor.find";
/// `편집기: 바꾸기`: the replace bar of the active tab's view.
pub const COMMAND_EDITOR_REPLACE: &str = "hbstudio.editor.replace";
/// `창: 닫기`: `Shell::request_close_window`.
pub const COMMAND_CLOSE_WINDOW: &str = "hbstudio.window.close";

/// The commands of part 1 as (id, title), in the order the assembly registers them and the
/// palette lists them (plan 7.4 item 10). Two ids are the shell's: `FILE_FINDER` is what
/// `Ctrl+P` runs and `SETTINGS_OPEN` what `Ctrl+,` runs (`hbs_shell.md` 48.5, 48.10).
pub const COMMANDS: [(&str, &str); 9] = [
    (COMMAND_OPEN_FOLDER, "프로젝트: 폴더 열기"),
    (COMMAND_RESCAN, "프로젝트: 새로 고침"),
    (FILE_FINDER, "파일: 파일 찾기"),
    (COMMAND_NEW_DOCUMENT, "파일: 새 문서"),
    (SETTINGS_OPEN, "설정: 설정 열기"),
    (COMMAND_OPEN_SETTINGS_FILE, "설정: 설정 파일 열기"),
    (COMMAND_EDITOR_FIND, "편집기: 찾기"),
    (COMMAND_EDITOR_REPLACE, "편집기: 바꾸기"),
    (COMMAND_CLOSE_WINDOW, "창: 닫기"),
];

pub(crate) const MENU_ENGLISH: [&str; 5] =
    ["Open folder", "New document", "Save", "Settings", "Quit"];

/// The app menu as (label, the id of the command it runs), in its order (plan 7.4 item 11,
/// OD-26; `ux.md` 1). An entry runs its command as the palette would (`Shell::run_command`),
/// so it is available exactly when that command is; `저장` runs the shell's own
/// `COMMAND_TAB_SAVE`, and `종료` runs `창: 닫기`, whose flow quits the app when the main
/// window closes (49.6).
pub const MENU: [(&str, &str); 5] = [
    ("폴더 열기", COMMAND_OPEN_FOLDER),
    ("새 문서", COMMAND_NEW_DOCUMENT),
    ("저장", COMMAND_TAB_SAVE),
    ("설정", SETTINGS_OPEN),
    ("종료", COMMAND_CLOSE_WINDOW),
];

/// The reason of `파일: 파일 찾기` and `프로젝트: 새로 고침` while no folder is open:
/// `쓸 수 없음(열린 폴더 없음)` (`ux.md` 2.1.2).
pub const UNAVAILABLE_NO_FOLDER: &str = "열린 폴더 없음";
/// The reason of `설정: 설정 파일 열기` while the settings folder is not known (`ux.md` 11).
pub const UNAVAILABLE_NO_SETTINGS_FOLDER: &str = "설정 폴더를 알 수 없음";
/// The reason of `설정: 설정 파일 열기` when the folder holds no settings file [출발점].
pub const UNAVAILABLE_NO_SETTINGS_FILE: &str = "설정 파일 없음";
/// The reason of `설정: 설정 파일 열기` before the settings file was read (`ux.md` 3).
pub const UNAVAILABLE_PENDING: &str = "찾는 중";
