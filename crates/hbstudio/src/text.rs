//! The fixed strings of the changed-on-disk question and the words the assembly gives a
//! failure (`hbstudio.md` 49.5, 49.14; S2-CG plan 7.4).
//!
//! The workspace's failure values have no `Display` (`hbs_workspace.md` 27.2): the layer that
//! shows them words them, and for the assembly that is this module. Every function is pure. A
//! function only words a value: nobody branches on the text it makes (ER-1). A variant this
//! version does not know is worded with the fixed phrase `이 버전이 모르는 값` and the value's
//! spelling (FB-2).
//!
//! The public functions are the contract's (49.14). The `pub(crate)` ones build the notices
//! that add a second cause to them (ER-4, `hbs_workspace.md` 27.23: the UI state store's
//! second causes are shown with its answer; S2-CG decisions 25 item 3: the app folder's folder
//! and system text), and the few notices of the assembly's own refusals (`hbstudio.md` 49.19,
//! the readings of package S2-G7).

use std::fmt::Display;
use std::path::Path;

use gpui::SharedString;
use hbs_shell::ShellError;
use hbs_ui::modal::{ModalError, ModalSpec};
use hbs_workspace::document_words::{
    NOT_OPEN, SAVE_RUNNING, io_text_in, open_error_text_in, save_cause_text_in, step_cause_text_in,
    unknown_text_in,
};
pub use hbs_workspace::document_words::{
    UNKNOWN_VALUE, io_text, open_error_text, save_cause_text, unknown_text,
};
use hbs_workspace::{
    CreateError, CreateFailure, FolderError, IoFailure, KnownFolder, OpenError, ProjectError,
    ReloadError, SaveError, UiStateFault, UiStateLoad, UiStateSaveFailure, UiStateTextError,
    UiStateWriteFailure,
};

use crate::status::STATUS_SAVE_FAILED;

/// The title of the changed-on-disk question (plan 7.4, OD-13).
pub const CHANGED_ON_DISK_TITLE: &str = "디스크의 파일이 바뀌었습니다";
/// The detail line of the changed-on-disk question (plan 7.4, OD-13).
pub const CHANGED_ON_DISK_DETAIL: &str = "다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있습니다. 덮어쓰면 디스크의 변경이 사라집니다.";
/// The answers of the changed-on-disk question, in their order (plan 7.4), each
/// `[English, Korean]`.
pub const CHANGED_ON_DISK_CHOICES: [[&str; 2]; 3] = [
    ["Reload", "다시 읽기"],
    ["Overwrite", "덮어쓰기"],
    ["Cancel", "취소"],
];
/// The index of `다시 읽기`: `Documents::reload`.
pub const CHANGED_ON_DISK_RELOAD: usize = 0;
/// The index of `덮어쓰기`: `Documents::save_with(Overwrite { seen })`.
pub const CHANGED_ON_DISK_OVERWRITE: usize = 1;
/// The index of `취소`: the answer focused when the question opens and the one `escape`
/// chooses; it does nothing.
pub const CHANGED_ON_DISK_CANCEL: usize = 2;

/// The message of the changed-on-disk question for the tab title `title`:
/// `'{title}'이(가) 다른 프로그램에서 바뀌었습니다.` (plan 7.4).
pub fn changed_on_disk_message(title: &str) -> String {
    changed_on_disk_message_in(hbs_ui::UiLanguage::Korean, title)
}
/// [`changed_on_disk_message`] in `lang`: `Another program changed '{title}'.` in English.
pub fn changed_on_disk_message_in(lang: hbs_ui::UiLanguage, title: &str) -> String {
    hbs_ui::ui_format!(
        lang,
        "Another program changed '{title}'.",
        "'{title}'이(가) 다른 프로그램에서 바뀌었습니다."
    )
}

/// The changed-on-disk question for the tab title `title`: the title, the message, the
/// detail, the three answers, focus and `escape` on `취소`. It is refused only for what
/// `ModalSpec::new` refuses: a title that is empty or only white space makes no message
/// that is empty, so the box is always built for a file name.
pub fn changed_on_disk_prompt(title: &str) -> Result<ModalSpec, ModalError> {
    ModalSpec::bilingual(
        ["File changed on disk".into(), CHANGED_ON_DISK_TITLE.into()],
        [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| changed_on_disk_message_in(lang, title).into()),
        Some([
            "After reloading, Undo can restore your edits until this document closes. \
             Overwriting discards the changes on disk."
                .into(),
            CHANGED_ON_DISK_DETAIL.into(),
        ]),
        CHANGED_ON_DISK_CHOICES
            .into_iter()
            .map(|[en, ko]| [SharedString::from(en), SharedString::from(ko)])
            .collect(),
        CHANGED_ON_DISK_CANCEL,
        CHANGED_ON_DISK_CANCEL,
    )
}

/// The notice of a file that did not open: `열지 못함: {path}: {원인}` (plan 7.4 item 2).
pub fn open_failed_text(path: &Path, error: &OpenError) -> String {
    open_failed_text_in(hbs_ui::UiLanguage::Korean, path, error)
}
pub fn open_failed_text_in(lang: hbs_ui::UiLanguage, path: &Path, error: &OpenError) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not open {}: {}",
        "열지 못함: {}: {}",
        path.display(),
        open_error_text_in(model_language(lang), error)
    )
}

/// The notice of a reload that failed: `다시 읽지 못함: {path}: {원인}`.
pub fn reload_failed_text(path: &Path, error: &OpenError) -> String {
    reload_failed_text_in(hbs_ui::UiLanguage::Korean, path, error)
}
pub fn reload_failed_text_in(lang: hbs_ui::UiLanguage, path: &Path, error: &OpenError) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not reload {}: {}",
        "다시 읽지 못함: {}: {}",
        path.display(),
        open_error_text_in(model_language(lang), error)
    )
}

/// The notice of a new document that was not made: `만들지 못함: {path}: {원인}` (plan 7.4
/// item 12). The causes: `그 자리에 파일이나 폴더가 있음`, `부모 폴더가 없음`,
/// `이미 열린 문서`, the system's cause.
pub fn create_failed_text(path: &Path, failure: &CreateFailure) -> String {
    create_failed_text_in(hbs_ui::UiLanguage::Korean, path, failure)
}
pub fn create_failed_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    failure: &CreateFailure,
) -> String {
    let cause =
        hbs_workspace::document_words::create_failed_cause_in(model_language(lang), failure);
    hbs_ui::ui_format!(
        lang,
        "Could not create {}: {cause}",
        "만들지 못함: {}: {cause}",
        path.display()
    )
}

/// The notice of a `Documents::create` call that was refused: `만들지 못함: {path}: {원인}`.
pub fn create_refused_text(path: &Path, error: &CreateError) -> String {
    create_refused_text_in(hbs_ui::UiLanguage::Korean, path, error)
}
pub fn create_refused_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    error: &CreateError,
) -> String {
    let cause = hbs_workspace::document_words::create_refused_cause_in(model_language(lang), error);
    hbs_ui::ui_format!(
        lang,
        "Could not create {}: {cause}",
        "만들지 못함: {}: {cause}",
        path.display()
    )
}

/// `저장하지 못함: {원인}`: the message of a failed save (`ux.md` 1).
pub fn save_error_text(error: &SaveError) -> String {
    save_error_text_in(hbs_ui::UiLanguage::Korean, error)
}
pub fn save_error_text_in(lang: hbs_ui::UiLanguage, error: &SaveError) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not save: {}",
        "{STATUS_SAVE_FAILED}: {}",
        save_cause_text_in(model_language(lang), error)
    )
}

/// `저장하지 못함: {path}: {원인}` [출발점]: the notice of a failed save of a document whose tab
/// was closed while it was written (`hbstudio.md` 49.5 item 7; package S2-RF-G). No document
/// item shows it, so it names the file, in the form of `열지 못함: {path}: {원인}`.
pub fn closed_save_failed_text(path: &Path, error: &SaveError) -> String {
    closed_save_failed_text_in(hbs_ui::UiLanguage::Korean, path, error)
}
pub fn closed_save_failed_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    error: &SaveError,
) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not save {}: {}",
        "{STATUS_SAVE_FAILED}: {}: {}",
        path.display(),
        save_cause_text_in(model_language(lang), error)
    )
}

/// The notice of a folder that did not open: `폴더를 열지 못함: {path}: {원인}` (plan 7.4
/// item 9). The causes: `절대 경로가 아님`, `연 폴더 없음`.
pub fn folder_refused_text(path: &Path, error: &ProjectError) -> String {
    folder_refused_text_in(hbs_ui::UiLanguage::Korean, path, error)
}
pub fn folder_refused_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    error: &ProjectError,
) -> String {
    let cause = match error {
        ProjectError::NotAbsolute => lang
            .label("Path is not absolute", "절대 경로가 아님")
            .to_owned(),
        ProjectError::NoFolder => lang.label("No open folder", "연 폴더 없음").to_owned(),
        other => unknown_text_in(model_language(lang), other),
    };
    hbs_ui::ui_format!(
        lang,
        "Could not open folder {}: {cause}",
        "폴더를 열지 못함: {}: {cause}",
        path.display()
    )
}

/// The notice of a folder whose root could not be listed (`ProjectState::Failed`):
/// `폴더를 열지 못함: {path}: {원인}`.
pub fn folder_failed_text(path: &Path, failure: &IoFailure) -> String {
    folder_failed_text_in(hbs_ui::UiLanguage::Korean, path, failure)
}
pub fn folder_failed_text_in(lang: hbs_ui::UiLanguage, path: &Path, failure: &IoFailure) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not open folder {}: {}",
        "폴더를 열지 못함: {}: {}",
        path.display(),
        io_text_in(model_language(lang), failure)
    )
}

/// The words of app folders that are not known (plan 7.4 item 1):
/// `앱 폴더를 알 수 없음: 시스템 오류 {code}`, and on a system without the known-folder call
/// `앱 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음` (S2-CG decisions 22). The start
/// notice adds the folder asked for and the system's text (49.14).
pub fn app_folders_text(error: &FolderError) -> String {
    app_folders_text_in(hbs_ui::UiLanguage::Korean, error)
}
pub fn app_folders_text_in(lang: hbs_ui::UiLanguage, error: &FolderError) -> String {
    match error {
        FolderError::Unavailable { os_code, .. } => {
            hbs_ui::ui_format!(
                lang,
                "App folder unavailable: system error {os_code}",
                "앱 폴더를 알 수 없음: 시스템 오류 {os_code}"
            )
        }
        FolderError::NoCall => lang
            .label(
                "App folder unavailable: the system does not provide an app folder location",
                "앱 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음",
            )
            .to_owned(),
        other => hbs_ui::ui_format!(
            lang,
            "App folder unavailable: {}",
            "앱 폴더를 알 수 없음: {}",
            unknown_text_in(model_language(lang), other)
        ),
    }
}

/// Why a UI-state text was not taken: `너무 큼: {size}바이트, 한도 {limit}바이트`,
/// `모르는 판 {found}`, `{line}줄 {column}칸에서 읽지 못함`.
pub fn ui_state_fault_text(fault: &UiStateFault) -> String {
    ui_state_fault_text_in(hbs_ui::UiLanguage::Korean, fault)
}
pub fn ui_state_fault_text_in(lang: hbs_ui::UiLanguage, fault: &UiStateFault) -> String {
    match fault {
        UiStateFault::TooLarge { size, limit } => {
            hbs_ui::ui_format!(
                lang,
                "Too large: {size} bytes, limit {limit} bytes",
                "너무 큼: {size}바이트, 한도 {limit}바이트"
            )
        }
        UiStateFault::Version { found } => {
            hbs_ui::ui_format!(lang, "Unknown version {found}", "모르는 판 {found}")
        }
        UiStateFault::Malformed { line, column } => hbs_ui::ui_format!(
            lang,
            "Could not read line {line}, column {column}",
            "{line}줄 {column}칸에서 읽지 못함"
        ),
    }
}

/// The notice of a UI-state load, `None` for `Missing` and `Loaded` (`hbs_workspace.md` 27.8
/// item 7). A rejected file names where it was kept, or that it stays in place and nothing is
/// written in this run.
pub fn ui_state_load_text(load: &UiStateLoad) -> Option<String> {
    ui_state_load_text_in(hbs_ui::UiLanguage::Korean, load)
}
pub fn ui_state_load_text_in(lang: hbs_ui::UiLanguage, load: &UiStateLoad) -> Option<String> {
    match load {
        UiStateLoad::Missing | UiStateLoad::Loaded(_) => None,
        UiStateLoad::NoFolder(error) => Some(hbs_ui::ui_format!(
            lang,
            "Could not read window state: {}",
            "화면 상태를 읽지 못함: {}",
            app_folders_text_in(lang, error)
        )),
        UiStateLoad::Unreadable(failure) => Some(hbs_ui::ui_format!(
            lang,
            "Could not read window state: {}",
            "화면 상태를 읽지 못함: {}",
            io_text_in(model_language(lang), failure)
        )),
        UiStateLoad::Rejected {
            kept_as: Some(kept_as),
            reason,
        } => Some(hbs_ui::ui_format!(
            lang,
            "Window state file rejected: {}. Moved to {}",
            "화면 상태 파일을 쓰지 않음: {}: {}(으)로 옮김",
            ui_state_fault_text_in(lang, reason),
            kept_as.display()
        )),
        UiStateLoad::Rejected {
            kept_as: None,
            reason,
        } => Some(hbs_ui::ui_format!(
            lang,
            "Window state file rejected: {}. Could not move it, so window state will not be saved this time",
            "화면 상태 파일을 쓰지 않음: {}: 옮기지 못해 이번에는 화면 상태를 저장하지 않음",
            ui_state_fault_text_in(lang, reason)
        )),
    }
}

/// The notice of a UI-state write that failed (plan 7.4 item 6):
/// `화면 상태를 저장하지 못함: {원인}`.
pub fn ui_state_save_failed_text(failure: &UiStateSaveFailure) -> String {
    ui_state_save_failed_text_in(hbs_ui::UiLanguage::Korean, failure)
}
pub fn ui_state_save_failed_text_in(
    lang: hbs_ui::UiLanguage,
    failure: &UiStateSaveFailure,
) -> String {
    let cause = match failure {
        UiStateSaveFailure::Io(failure) => io_text_in(model_language(lang), failure),
        UiStateSaveFailure::Text(UiStateTextError::PathNotUnicode(path)) => {
            hbs_ui::ui_format!(
                lang,
                "Path is not Unicode: {}",
                "유니코드가 아닌 경로 {}",
                path.display()
            )
        }
    };
    hbs_ui::ui_format!(
        lang,
        "Could not save window state: {cause}",
        "화면 상태를 저장하지 못함: {cause}"
    )
}

/// The notice of a layout text the shell did not take (plan 7.4 item 1, `hbs_shell.md`
/// 48.11): `창 배치를 되살리지 못함: {원인}`, the cause being the shell's text.
pub fn layout_rejected_text(cause: &str) -> String {
    layout_rejected_text_in(hbs_ui::UiLanguage::Korean, cause)
}
pub fn layout_rejected_text_in(lang: hbs_ui::UiLanguage, cause: &str) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not restore window layout: {cause}",
        "창 배치를 되살리지 못함: {cause}"
    )
}

/// The notice of a menu entry whose command did not run: `{label}: 쓸 수 없음({이유})` for a
/// command that cannot run now, else `{label}: {the shell's text}`.
pub fn menu_refused_text(label: &str, error: &ShellError) -> String {
    menu_refused_text_in(hbs_ui::UiLanguage::Korean, label, error)
}
pub fn menu_refused_text_in(lang: hbs_ui::UiLanguage, label: &str, error: &ShellError) -> String {
    match error {
        ShellError::Unavailable { reason, .. } => {
            hbs_ui::ui_format!(
                lang,
                "{label}: Unavailable ({})",
                "{label}: 쓸 수 없음({})",
                reason.text_in(lang)
            )
        }
        other => format!("{label}: {}", other.text_in(lang)),
    }
}

/// The start notice of app folders that are not known (49.3 item 3): `app_folders_text`, and
/// for a failed call the settings window's second line after ` · ` (S2-CG decisions 25 item 3,
/// the second-cause form of `ux.md` 1): `{폴더}: {시스템의 글}`, the folder by the name
/// `quality-rules.md` 2 gives it (`Roaming AppData`, `Local AppData`) and the system's text
/// without the white space around it. With no system text the folder stands alone.
pub(crate) fn app_folders_notice_in(lang: hbs_ui::UiLanguage, error: &FolderError) -> String {
    let mut text = app_folders_text_in(lang, error);
    if let FolderError::Unavailable {
        folder, message, ..
    } = error
    {
        let folder = match folder {
            KnownFolder::RoamingAppData => "Roaming AppData",
            KnownFolder::LocalAppData => "Local AppData",
        };
        let message = message.trim();
        if message.is_empty() {
            text.push_str(&format!(" · {folder}"));
        } else {
            text.push_str(&format!(" · {folder}: {message}"));
        }
    }
    text
}

/// The notice of a UI-state load with the store's second cause (`hbs_workspace.md` 27.22,
/// 27.23): a rejected file that could not be moved aside adds what the system answered,
/// ` · {원인}`. `None` exactly when `ui_state_load_text` is `None`.
pub(crate) fn ui_state_load_notice_in(
    lang: hbs_ui::UiLanguage,
    load: &UiStateLoad,
    kept_aside: Option<&IoFailure>,
) -> Option<String> {
    let mut text = ui_state_load_text_in(lang, load)?;
    if let (UiStateLoad::Rejected { kept_as: None, .. }, Some(failure)) = (load, kept_aside) {
        text.push_str(&format!(" · {}", io_text_in(model_language(lang), failure)));
    }
    Some(text)
}

/// The notice of a failed UI-state write with the store's second cause (27.22, 27.23): for a
/// failed file operation whose full record the store keeps, the failed step and a temporary
/// file left behind in the form of a failed save (`ux.md` 1): `화면 상태를 저장하지 못함:
/// {걸음}: {원인}`, and ` · 남은 임시 파일 {경로}: {원인}`. Otherwise `ui_state_save_failed_text`.
pub(crate) fn ui_state_save_failed_notice_in(
    lang: hbs_ui::UiLanguage,
    failure: &UiStateSaveFailure,
    write: Option<&UiStateWriteFailure>,
) -> String {
    match (failure, write) {
        (UiStateSaveFailure::Io(_), Some(write)) => hbs_ui::ui_format!(
            lang,
            "Could not save window state: {}",
            "화면 상태를 저장하지 못함: {}",
            step_cause_text_in(
                model_language(lang),
                write.step,
                &write.failure,
                write.leftover.as_ref()
            )
        ),
        _ => ui_state_save_failed_text_in(lang, failure),
    }
}

/// The notice of a `Documents::reload` call refused at once: `다시 읽지 못함: {path}: {원인}`
/// with the save words of `ux.md` 1 for its two causes (`열려 있지 않은 문서`,
/// `저장이 이미 도는 중`).
pub(crate) fn reload_refused_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    error: &ReloadError,
) -> String {
    let cause = match error {
        ReloadError::UnknownDocument => lang.label("Document is not open", NOT_OPEN).to_owned(),
        ReloadError::Saving => lang
            .label("A save is already running", SAVE_RUNNING)
            .to_owned(),
        other => unknown_text_in(model_language(lang), other),
    };
    hbs_ui::ui_format!(
        lang,
        "Could not reload {}: {cause}",
        "다시 읽지 못함: {}: {cause}",
        path.display()
    )
}

/// The notice of a document whose tab the shell refused: `열지 못함: {path}: {the shell's
/// text}`, in the form of `open_failed_text`.
pub(crate) fn tab_refused_text_in(
    lang: hbs_ui::UiLanguage,
    path: &Path,
    error: &hbs_shell::TabError,
) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not open {}: {}",
        "열지 못함: {}: {}",
        path.display(),
        error.text_in(lang)
    )
}

/// The notice of a command whose work failed after it ran: `{title}: {원인}`, in the form of
/// `menu_refused_text` (a system path window that failed, a view that refused a request).
pub(crate) fn command_failed_text(title: &str, cause: &impl Display) -> String {
    format!("{title}: {cause}")
}

pub(super) fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    lang.select(
        hbs_workspace::Language::English,
        hbs_workspace::Language::Korean,
    )
}
