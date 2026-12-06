//! The fixed strings of the settings view and the pure functions that word a state (S2-CG
//! plan G-3, 7.3; `ux.md` 3 and 11).
//!
//! Words that `ux.md` gives are taken as written; the others are this contract's starting
//! values ([ours]; `hbs_view_settings.md`, "글"), on the owner's screen checklist 1. Nobody
//! branches on these texts (ER-1): the frame records the kind of every line beside its text.

use gpui::SharedString;
use hbs_workspace::{
    Excerpt, FolderError, IoFailure, KnownFolder, PatchError, PathReason, PathUse, SaveStep,
    SettingFault, SettingKey, SettingsWriteFailure, THEME_MODE_WORDS, WriteRefusal,
};

use crate::frame::{ItemLine, ItemLineKind};
use crate::items::settings_item;

/// The button of every item that resets its setting (`ux.md` 11).
pub const SETTINGS_RESET: &str = "기본값으로";
/// The button of the banner of a settings file that exists and cannot be used (`ux.md` 11).
pub const SETTINGS_OPEN_FILE: &str = "설정 파일 열기";
/// The button of the changed-on-disk banner (`ux.md` 11).
pub const SETTINGS_RELOAD: &str = "다시 읽기";
/// The changed-on-disk banner (`ux.md` 11).
pub const SETTINGS_CHANGED_ON_DISK: &str = "디스크의 설정 파일이 바뀜";
/// The heading of the list of keys this version does not know (`ux.md` 11).
pub const SETTINGS_UNKNOWN_HEADING: &str = "이 버전이 모르는 설정";
/// The note of every path item (`ux.md` 11; `quality-rules.md` 2, column "적용").
pub const SETTINGS_NEXT_AGENT: &str = "다음에 띄우는 에이전트부터 적용";
/// The message while the file was not read yet and while a path was not checked yet
/// (`ux.md` 3 and 11). A message, never "none".
pub const SETTINGS_PENDING: &str = "찾는 중";
/// The word of an item whose write runs or waits (`ux.md` 3; S2-CG plan 7.3 item 3).
pub const SETTINGS_WRITING: &str = "저장 중";
/// The reason of every control while the file cannot be used: `쓸 수 없음(설정 파일 오류)`
/// (`ux.md` 11).
pub const SETTINGS_FILE_ERROR: &str = "설정 파일 오류";
/// The line of an invalid appearance value: the default is drawn (S2-CG plan 7.3 item 5).
pub const SETTINGS_DRAWN_WITH_DEFAULT: &str = "기본값으로 그리는 중";
/// The line of an invalid value of setting 11, in the place of `기본값으로 그리는 중`: the
/// setting is off (`ux.md` 11; contract 59 4.2).
pub const SETTINGS_TREATED_AS_OFF: &str = "꺼짐으로 다룸";
/// The line of setting 11 while it is on: the words of the conversation panel's line under its
/// head while setting 11 is on, for the same meaning (`ux.md` 3, the second table; package
/// AIC-TGL). Its English is `AI operations · Proceeding without approval (setting 11)`.
pub const SETTINGS_WITHOUT_APPROVAL: &str = "AI 조작 · 승인 없이 진행(설정 11)";
/// The search field's placeholder [ours].
pub const SETTINGS_SEARCH_PLACEHOLDER: &str = "설정 찾기";
/// The message when no item matches the query [ours, after the palette's
/// `일치하는 명령 없음`].
pub const SETTINGS_NO_MATCH: &str = "일치하는 설정 없음";
/// The minus button of a font size [ours: the kit has a `minus` icon and no `plus` icon, so
/// both are text buttons].
pub const SETTINGS_STEP_DOWN: &str = "−";
/// The plus button of a font size [ours].
pub const SETTINGS_STEP_UP: &str = "+";
/// The reason of the minus button at the smallest size, in `쓸 수 없음(이유)` [ours].
pub const SETTINGS_SIZE_SMALLEST: &str = "가장 작은 크기";
/// The reason of the plus button at the largest size, in `쓸 수 없음(이유)` [ours].
pub const SETTINGS_SIZE_LARGEST: &str = "가장 큰 크기";

/// `쓸 수 없음(reason)`, the fixed phrase of `ux.md` 3 for whatever cannot be used now.
pub fn unavailable_in(lang: hbs_ui::UiLanguage, reason: &str) -> String {
    hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
}

/// The notice of a field of the window that did not take an edit or could not draw its text
/// [ours]: `{field}: {kit}`, the field's name (the item's name, or
/// [`SETTINGS_SEARCH_PLACEHOLDER`] for the search field) and the kit's text as given
/// (`hbs_view_settings.md` 49.16; package S2-RF-G).
pub fn field_failure_text(field: &str, kit: &str) -> String {
    format!("{field}: {kit}")
}

/// Why a value is not a value of its setting [ours], one text for each [`SettingFault`]:
/// `값의 종류가 맞지 않음`, `{min}~{max} 밖`, `en, ko 가운데 하나가 아님`
/// (`UnknownLanguage`), `{words} 가운데 하나가 아님` with the words of
/// `ButtonDepthSetting::ALL` (`UnknownDepth`), `system, light, dark 가운데 하나가 아님`
/// (the words of `THEME_MODE_WORDS`, `UnknownWord`), `절대 경로가 아님`.
pub fn fault_text_in(lang: hbs_ui::UiLanguage, fault: &SettingFault) -> String {
    match fault {
        SettingFault::WrongType => lang
            .label("Wrong value type", "값의 종류가 맞지 않음")
            .to_owned(),
        SettingFault::OutOfRange { min, max } => {
            hbs_ui::ui_format!(lang, "Outside {min}–{max}", "{min}~{max} 밖")
        }
        SettingFault::UnknownLanguage => lang
            .label("Expected en or ko", "en, ko 가운데 하나가 아님")
            .into(),
        SettingFault::UnknownDepth => {
            let words = hbs_workspace::ButtonDepthSetting::ALL
                .map(|depth| depth.word())
                .join(", ");
            hbs_ui::ui_format!(
                lang,
                "Expected one of {words}",
                "{words} 가운데 하나가 아님"
            )
        }
        SettingFault::UnknownWord => {
            let words: Vec<&str> = THEME_MODE_WORDS.iter().map(|(_, word)| *word).collect();
            hbs_ui::ui_format!(
                lang,
                "Expected one of {}",
                "{} 가운데 하나가 아님",
                words.join(", ")
            )
        }
        SettingFault::NotAbsolutePath => lang
            .label("Path is not absolute", "절대 경로가 아님")
            .to_owned(),
    }
}

/// The line of a value the file holds and the setting does not take [ours]:
/// `잘못된 값 {raw}: {reason}`. `raw` is the value as written in the file, quotes included.
pub fn invalid_text_in(lang: hbs_ui::UiLanguage, raw: &str, fault: &SettingFault) -> String {
    hbs_ui::ui_format!(
        lang,
        "Invalid value {raw}: {}",
        "잘못된 값 {raw}: {}",
        fault_text_in(lang, fault)
    )
}

/// Why the view or the workspace did not take a value the user typed or chose. The typed text
/// stays in the field and nothing is written (S2-CG plan 7.3 item 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldRefusal {
    /// The text is not a value of the setting: the view finds `WrongType` itself (a size field
    /// that holds no whole number, a mode that is not one of the three words); the workspace
    /// answers the others.
    Invalid(SettingFault),
    /// The workspace answered that the file cannot be used.
    FileNotUsable,
    /// An answer the view has no row for, with its spelling (FB-2).
    Other(SharedString),
}

/// The line of a refused value [ours]: `받지 않는 값: {reason}`. The reason is
/// [`fault_text_in`], [`SETTINGS_FILE_ERROR`], or `이 버전이 모르는 값 {spelling}` (`ux.md` 3).
pub fn refused_text_in(lang: hbs_ui::UiLanguage, refusal: &FieldRefusal) -> String {
    let reason = match refusal {
        FieldRefusal::Invalid(fault) => fault_text_in(lang, fault),
        FieldRefusal::FileNotUsable => lang
            .label("Settings file error", SETTINGS_FILE_ERROR)
            .to_owned(),
        FieldRefusal::Other(spelling) => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {spelling}",
            "이 버전이 모르는 값 {spelling}"
        ),
    };
    hbs_ui::ui_format!(lang, "Value rejected: {reason}", "받지 않는 값: {reason}")
}

/// The reason of a path that cannot be used: `비었음` and `설정 오류` (`ux.md` 11), `파일 없음`,
/// `파일이 아님`, `확인하지 못함: {system's text}` [ours].
pub fn path_reason_text_in(lang: hbs_ui::UiLanguage, reason: &PathReason) -> String {
    match reason {
        PathReason::Empty => lang.label("empty", EMPTY_REASON).to_owned(),
        PathReason::Missing => lang.label("file missing", "파일 없음").to_owned(),
        PathReason::NotAFile => lang.label("not a file", "파일이 아님").to_owned(),
        PathReason::Io(failure) => hbs_ui::ui_format!(
            lang,
            "could not verify: {}",
            "확인하지 못함: {}",
            system_text_in(lang, failure)
        ),
        PathReason::SettingError => lang.label("settings error", "설정 오류").to_owned(),
    }
}

/// The line a path's use adds to its item: `찾는 중` while it was not checked,
/// `쓸 수 없음(이유)` when it cannot be used, nothing when it can or the key is no path.
pub fn path_use_line_in(lang: hbs_ui::UiLanguage, path: &PathUse) -> Option<ItemLine> {
    match path {
        PathUse::NotAPathKey | PathUse::Usable => None,
        PathUse::NotChecked => Some(ItemLine::new(
            ItemLineKind::PathChecking,
            lang.label("Searching", SETTINGS_PENDING),
        )),
        PathUse::Unavailable(reason) => Some(ItemLine::new(
            ItemLineKind::PathUnavailable,
            unavailable_in(lang, &path_reason_text_in(lang, reason)),
        )),
    }
}

/// The cause of a write that did not store its key: the system's text, or
/// `디스크의 설정 파일이 바뀜` [ours]; a key written in a construct the range patch does not
/// rewrite (`PatchError::NotAScalar`, `NotATable`) is `여기서는 고칠 수 없음` (`hbs_files.md` 21:
/// "부르는 쪽은 '여기서는 고칠 수 없음'을 보인다"); a cause this version has no row for (the
/// other patch refusals too, which the settings write never meets) is
/// `이 버전이 모르는 값 {spelling}` (FB-2).
pub fn refusal_text_in(lang: hbs_ui::UiLanguage, refusal: &WriteRefusal) -> String {
    match refusal {
        WriteRefusal::Io(failure) => system_text_in(lang, failure),
        WriteRefusal::ChangedOnDisk => lang
            .label("Settings file changed on disk", "디스크의 설정 파일이 바뀜")
            .to_owned(),
        WriteRefusal::Patch(PatchError::NotAScalar | PatchError::NotATable) => lang
            .label("Cannot be edited here", NOT_EDITABLE_HERE)
            .to_owned(),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}

/// The message of a key that was not stored: `저장하지 못함: {원인}` (`ux.md` 11).
pub fn not_stored_text_in(lang: hbs_ui::UiLanguage, refusal: &WriteRefusal) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not save: {}",
        "저장하지 못함: {}",
        refusal_text_in(lang, refusal)
    )
}

/// The words of `hbs_files.md` 21 for an edit the range patch cannot make in place.
const NOT_EDITABLE_HERE: &str = "여기서는 고칠 수 없음";

/// The reason of `기본값으로` on a setting that is already empty, in `쓸 수 없음(이유)`
/// (`ux.md` 11: "값이 이미 비었으면 `쓸 수 없음(비었음)`으로 꺼진다"), and of an empty path.
pub(crate) const EMPTY_REASON: &str = "비었음";

/// `저장하지 못함: {원인}` of a key whose write failed in a file operation, with the second
/// cause the settings service keeps for it (`Settings::write_failure`, ER-4; S2-CG decisions 21
/// item 4), in the form `ux.md` 1 gives a failed save: the failed step (`파일을 견주지 못함`,
/// `임시 파일을 쓰지 못함`, `파일을 바꾸지 못함`) and the system's text after a colon, and for a
/// temporary file that could not be removed ` · 남은 임시 파일 {path}: {system's text}`.
pub(crate) fn write_failure_text_in(
    lang: hbs_ui::UiLanguage,
    failure: &SettingsWriteFailure,
) -> String {
    let step = match failure.step {
        SaveStep::Compare => lang.label("Could not compare the file", "파일을 견주지 못함"),
        SaveStep::WriteTemporary => lang.label(
            "Could not write the temporary file",
            "임시 파일을 쓰지 못함",
        ),
        SaveStep::Replace => lang.label("Could not replace the file", "파일을 바꾸지 못함"),
    };
    let mut text = hbs_ui::ui_format!(
        lang,
        "Could not save: {step}: {}",
        "저장하지 못함: {step}: {}",
        system_text_in(lang, &failure.failure)
    );
    if let Some(leftover) = &failure.leftover {
        text.push_str(&hbs_ui::ui_format!(
            lang,
            " · Remaining temporary file {}: {}",
            " · 남은 임시 파일 {}: {}",
            leftover.path.display(),
            system_text_in(lang, &leftover.failure)
        ));
    }
    text
}

/// The banner of a broken file: `설정 파일 오류`, and with the line and column of the fault
/// (one-based, from the excerpt rule of contract 23 that `hbs_workspace` row a2 adds)
/// `설정 파일 오류: {line}줄 {column}칸` [ours].
pub fn broken_text_in(lang: hbs_ui::UiLanguage, position: Option<(u32, u32)>) -> String {
    match position {
        None => lang
            .label("Settings file error", SETTINGS_FILE_ERROR)
            .to_owned(),
        Some((line, column)) => hbs_ui::ui_format!(
            lang,
            "Settings file error: line {line}, column {column}",
            "{SETTINGS_FILE_ERROR}: {line}줄 {column}칸"
        ),
    }
}

/// The banner of a file that exists and could not be read [ours]:
/// `설정 파일을 읽지 못함: {system's text}`. The cause is `hbs_workspace`'s `system_text_in`
/// (judgment J85, package UXR-FIN): the system's text after the operating system's raw marker
/// when the system gave the error, `시스템의 글 없음` when it did not (the standard library's or
/// the app's English is no system's text).
pub fn unreadable_text_in(lang: hbs_ui::UiLanguage, failure: &IoFailure) -> String {
    hbs_ui::ui_format!(
        lang,
        "Could not read settings file: {}",
        "설정 파일을 읽지 못함: {}",
        system_text_in(lang, failure)
    )
}

/// The system's text of a failed file operation inside a text of this view: after the
/// operating system's raw marker, or `시스템 오류 {code}` / `시스템의 글 없음`
/// (`hbs_workspace::document_words::system_text_in`, judgment J85, package UXR-FIN).
pub(crate) fn system_text_in(lang: hbs_ui::UiLanguage, failure: &IoFailure) -> String {
    let model = match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    };
    hbs_workspace::document_words::system_text_in(model, failure)
}

/// The banner of a file over the size limit [ours]:
/// `설정 파일이 너무 큼: {size}바이트, 한도 {limit}바이트`.
pub fn too_large_text_in(lang: hbs_ui::UiLanguage, size: u64, limit: u64) -> String {
    hbs_ui::ui_format!(
        lang,
        "Settings file is too large: {size} bytes, limit {limit} bytes",
        "설정 파일이 너무 큼: {size}바이트, 한도 {limit}바이트"
    )
}

/// The banner when the app folders are not known: `설정 폴더를 알 수 없음` (`ux.md` 11) with
/// `시스템 오류 {code}` [ours], or on a system without the known-folder call
/// `이 시스템에서 앱 폴더를 물을 수 없음` (S2-CG decisions 22); a cause this version has no row
/// for is `이 버전이 모르는 값 {spelling}` (FB-2). The folder asked for and the system's text
/// that `Unavailable` also carries are the banner's second line (`folder_detail_text`).
pub fn no_folder_text_in(lang: hbs_ui::UiLanguage, error: &FolderError) -> String {
    match error {
        FolderError::Unavailable { os_code, .. } => {
            hbs_ui::ui_format!(
                lang,
                "Settings folder unavailable: system error {os_code}",
                "설정 폴더를 알 수 없음: 시스템 오류 {os_code}"
            )
        }
        FolderError::NoCall => lang
            .label(
                "Settings folder unavailable: the system does not provide an app folder location",
                "설정 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음",
            )
            .to_owned(),
        other => hbs_ui::ui_format!(
            lang,
            "Settings folder unavailable: value unknown to this version {other:?}",
            "설정 폴더를 알 수 없음: 이 버전이 모르는 값 {other:?}"
        ),
    }
}

/// The same folder fault as a clause in the status bar's availability line.
/// Each folder banner above starts with the fixed English word "Settings".
pub fn no_folder_reason_in(lang: hbs_ui::UiLanguage, error: &FolderError) -> String {
    let mut text = no_folder_text_in(lang, error);
    if lang == hbs_ui::UiLanguage::English
        && let Some(first) = text.get_mut(..1)
    {
        first.make_ascii_lowercase();
    }
    text
}

/// The second line of the banner of app folders that are not known: the folder the failed
/// call asked for, by the name `quality-rules.md` 2 gives it (`Roaming AppData`,
/// `Local AppData`), and the system's text for the code (S2-CG decisions 22) [ours]:
/// `{folder}: {system's text}`. `None` for the other causes, which carry neither.
pub(crate) fn folder_detail_text(error: &FolderError) -> Option<String> {
    match error {
        FolderError::Unavailable {
            folder, message, ..
        } => {
            let folder = match folder {
                KnownFolder::RoamingAppData => "Roaming AppData",
                KnownFolder::LocalAppData => "Local AppData",
            };
            Some(format!("{folder}: {message}"))
        }
        _ => None,
    }
}

/// The text of the excerpt of a broken file under its banner: the excerpt's line as contract
/// 23 cut it, with `…` where it cut units off the start or the end of the line (the mark of the
/// excerpt line of `hbs_cli.md` 8.2) [ours]. `hbs_workspace.md` 27.21 item 6: a cut excerpt
/// shows that it was cut.
pub(crate) fn excerpt_text(excerpt: &Excerpt) -> String {
    let head = if excerpt.cut_head { "…" } else { "" };
    let tail = if excerpt.cut_tail { "…" } else { "" };
    format!("{head}{}{tail}", excerpt.text)
}

/// The banner of the invalid values of a file [ours, after the assembly's status item
/// `잘못된 설정: {키}`]: `잘못된 설정: {label}, {label}`, the labels of the items of `keys` in
/// the order given.
pub fn invalid_banner_text_in(lang: hbs_ui::UiLanguage, keys: &[SettingKey]) -> String {
    let labels: Vec<&str> = keys
        .iter()
        .map(|key| settings_item(*key).label_in(lang))
        .collect();
    hbs_ui::ui_format!(
        lang,
        "Invalid settings: {}",
        "잘못된 설정: {}",
        labels.join(", ")
    )
}

/// A row of the list `이 버전이 모르는 설정` [ours]: `{key} = {raw}`, the key and the value as
/// written in the file.
pub fn unknown_row_text(key: &str, raw: &str) -> String {
    format!("{key} = {raw}")
}
