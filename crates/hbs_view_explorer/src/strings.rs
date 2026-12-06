//! The fixed strings of the explorer and the notes of rows whose content is not known
//! (`hbs_view_explorer.md` 49.4; S2-CG plan 7.2 items 2 and 4, plan G-3).
//!
//! Every string a user sees is a constant here. The surface tests hold a hand-written copy of
//! each and check where it comes from (`ux.md` 2.1.3 and 3, or the string table of the
//! contract document for a starting value), so a wave package cannot change one silently.
//!
//! `hbs_workspace` gives its failure values no `Display` (`hbs_workspace.md` 27.2): the words
//! for them are this crate's, built by the three note functions below.

use gpui::SharedString;
use hbs_workspace::{EntryIssue, IoFailure, OpenError};

/// The panel title the assembly registers (plan 7.2).
pub const EXPLORER_TITLE: &str = "탐색";
/// The state line while no folder is open (`ux.md` 2.1.3).
pub const EXPLORER_NO_FOLDER: &str = "열린 폴더 없음";
/// The state line while a scan runs, and the note of a test file whose tests are not listed
/// yet (`ux.md` 3: "답이 아직 오지 않았다").
pub const EXPLORER_SCANNING: &str = "찾는 중";
/// The first row of a snapshot whose scan stopped at its entry bound (plan 7.2 item 2).
pub const EXPLORER_TRUNCATED: &str = "항목이 너무 많아 일부만 보임";
/// The placeholder of the tag filter field (`ux.md` 2.1.3).
pub const EXPLORER_FILTER_PLACEHOLDER: &str = "태그로 거르기";
/// The note of a test whose tags could not be read (`ux.md` 2.1.3 and 3).
pub const EXPLORER_TAGS_UNKNOWN: &str = "태그를 읽지 못함";
/// The note of a test row of a test file with unsaved edits (`ux.md` 2.1.3 and 3).
pub const EXPLORER_SAVED_BYTES: &str = "저장된 내용 기준";
/// The note of a test file with unsaved edits: the document word of `ux.md` 3.
pub const EXPLORER_UNSAVED: &str = "저장 안 됨";
/// The availability word of `ux.md` 3, written `쓸 수 없음(이유)`.
pub const EXPLORER_UNAVAILABLE: &str = "쓸 수 없음";
/// The reason of a folder that could not be listed and of a file that could not be read
/// (`ux.md` 2.1.3 "읽지 못한 폴더", 4.7 "파일을 읽지 못함"). The system's text follows it.
pub const EXPLORER_UNREADABLE: &str = "읽지 못함";
/// The reason of a folder at the depth bound, listed and not entered (`ux.md` 2.1.3 "깊이
/// 한도를 넘은 폴더"). The bound follows it.
pub const EXPLORER_TOO_DEEP: &str = "깊이 한도를 넘음";
/// The reason of a test file whose bytes are not UTF-8 (`ux.md` 4.7).
pub const EXPLORER_NOT_UTF8: &str = "UTF-8이 아님";
/// The reason of a test file over the document size bound (`ux.md` 4.7). Size and bound
/// follow it.
pub const EXPLORER_TOO_LARGE: &str = "한도를 넘음";
/// The reason of `OpenError::NotAbsolute` [출발점]. The index reads by absolute path, so the
/// explorer does not expect it; it is still shown, not hidden.
pub const EXPLORER_NOT_ABSOLUTE: &str = "절대 경로가 아님";
/// The fixed phrase of `ux.md` 3 for a value this version does not know; the value's spelling
/// follows it (FB-2).
pub const EXPLORER_UNKNOWN_VALUE: &str = "이 버전이 모르는 값";
/// The note of a link entry (`ux.md` 2.1.3: "링크는 링크라는 것을 아이콘과 문구로 보인다").
pub const EXPLORER_LINK: &str = "링크";
/// The kit tree's empty label: a scanned folder that lists nothing, or a filter that keeps
/// nothing [출발점].
pub const EXPLORER_NO_ROWS: &str = "보일 항목 없음";
/// Between two notes of one row [출발점] (as the shell writes two facts on one line).
pub const EXPLORER_NOTE_SEPARATOR: &str = " · ";

const LINE_TOO_LONG: &str = "줄이 너무 긺";

/// `쓸 수 없음(이유)` with a reason and, when there is one, its detail after `: `.
fn unavailable(lang: hbs_ui::UiLanguage, reason: &str, detail: Option<&str>) -> SharedString {
    match detail {
        Some(detail) => format!(
            "{}({reason}: {detail})",
            lang.label("Unavailable", EXPLORER_UNAVAILABLE)
        )
        .into(),
        None => format!(
            "{}({reason})",
            lang.label("Unavailable", EXPLORER_UNAVAILABLE)
        )
        .into(),
    }
}

/// The note of a root or a file that could not be read: `쓸 수 없음(읽지 못함: 운영체제 원문:
/// <the system's text>)` (the system's text after its raw marker, `ux.md` 13.1, package UXR-L3;
/// `시스템의 글 없음` for a failure no system gave, judgment J85), or `쓸 수 없음(읽지 못함)`
/// when the failure has no text. The text is shown, never read for meaning (`hbs_workspace.md`
/// 2).
pub fn failure_note(lang: hbs_ui::UiLanguage, failure: &IoFailure) -> SharedString {
    let model = match lang {
        hbs_ui::UiLanguage::English => hbs_workspace::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_workspace::Language::Korean,
    };
    let text = (!failure.message.trim().is_empty())
        .then(|| hbs_workspace::document_words::system_text_in(model, failure));
    unavailable(
        lang,
        lang.label("Could not read", EXPLORER_UNREADABLE),
        text.as_deref(),
    )
}

/// The note of a folder entry with an issue: `쓸 수 없음(읽지 못함: …)` as `failure_note`,
/// or `쓸 수 없음(깊이 한도를 넘음: <bound>)`.
pub fn issue_note(lang: hbs_ui::UiLanguage, issue: &EntryIssue) -> SharedString {
    match issue {
        EntryIssue::Unreadable(failure) => failure_note(lang, failure),
        EntryIssue::TooDeep { limit } => unavailable(
            lang,
            lang.label("Depth limit exceeded", EXPLORER_TOO_DEEP),
            Some(&limit.to_string()),
        ),
    }
}

/// The note of a test file whose saved bytes could not be read into the test index:
/// `쓸 수 없음(읽지 못함: …)`, `쓸 수 없음(UTF-8이 아님)`,
/// `쓸 수 없음(한도를 넘음: <size>바이트, 한도 <bound>바이트)`,
/// `쓸 수 없음(줄이 너무 긺: <line>줄 <length>바이트, 한도 <bound>바이트)`,
/// `쓸 수 없음(절대 경로가 아님)`, and for a value this version does not know
/// `쓸 수 없음(이 버전이 모르는 값 <its Debug text>)` (FB-2, the one form of `ux.md` 3).
pub fn open_error_note(lang: hbs_ui::UiLanguage, error: &OpenError) -> SharedString {
    match error {
        OpenError::Io(failure) => failure_note(lang, failure),
        OpenError::InvalidUtf8 { .. } => {
            unavailable(lang, lang.label("Invalid UTF-8", EXPLORER_NOT_UTF8), None)
        }
        OpenError::TooLarge { bytes, limit } => unavailable(
            lang,
            lang.label("Limit exceeded", EXPLORER_TOO_LARGE),
            Some(&hbs_ui::ui_format!(
                lang,
                "{bytes} bytes, limit {limit} bytes",
                "{bytes}바이트, 한도 {limit}바이트"
            )),
        ),
        OpenError::LineTooLong { line, bytes, limit } => unavailable(
            lang,
            lang.label("Line is too long", LINE_TOO_LONG),
            Some(&hbs_ui::ui_format!(
                lang,
                "Line {line}: {bytes} bytes, limit {limit} bytes",
                "{line}줄 {bytes}바이트, 한도 {limit}바이트"
            )),
        ),
        OpenError::NotAbsolute => unavailable(
            lang,
            lang.label("Path is not absolute", EXPLORER_NOT_ABSOLUTE),
            None,
        ),
        // `OpenError::Buffer` is here too: this crate cannot name `hbs_text::EditError`, so it
        // cannot tell `Exhausted` from the other refusals (49.14 reading 2).
        other => format!(
            "{}({} {other:?})",
            lang.label("Unavailable", EXPLORER_UNAVAILABLE),
            lang.label("Value unknown to this version", EXPLORER_UNKNOWN_VALUE)
        )
        .into(),
    }
}
