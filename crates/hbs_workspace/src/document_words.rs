//! Shared presentation of document operation failures for workspace clients.

use crate::{IoFailure, Leftover, OpenError, SaveError, SaveStep};
use hbs_text::EditError;
use std::fmt::Debug;

/// The phrase of a value this version does not know (`ux.md` 3, FB-2).
pub const UNKNOWN_VALUE: &str = "이 버전이 모르는 값";

/// The cause a system failure shows (ER-2, judgment J85). A failure with the system's error
/// code shows the system's text without the white space around it, or `시스템 오류 {code}` when
/// that is empty: the same in both languages, shown as given, and nobody reads meaning from it.
/// A failure without a code is no system's (the standard library's or this app's own English
/// words): it has no system text, `시스템의 글 없음`, and neither those words nor the kind's
/// spelling stand in that place.
///
/// This is the system's text without its raw marker: the form the views of other packages still
/// show (`hbs_view_problems`, `hbs_view_run`, `hbs_view_settings`, and through the `…_in`
/// functions below also `hbs_view_bench` and `hbs_view_dut`; `hbs_cli`'s
/// `tests/language_sources/` lists them). A product text that holds the system's text uses
/// [`system_text_in`] (package UXR-L3).
pub fn io_text_in(lang: crate::Language, failure: &IoFailure) -> String {
    let Some(code) = failure.os_code else {
        return lang.label("No system text", "시스템의 글 없음").to_owned();
    };
    let message = failure.message.trim();
    if message.is_empty() {
        hbs_schema::human_format!(lang, "System error {code}", "시스템 오류 {code}")
    } else {
        message.to_owned()
    }
}

/// The cause a system failure shows inside a product text (`ux.md` 1 and 13.1, package UXR-L3):
/// the system's text after the operating system's raw marker, `운영체제 원문: {글}` / `OS raw
/// text: {text}`, since it is raw text in the language of the system and not of the window.
/// `시스템 오류 {code}` and `시스템의 글 없음` are the product's words and carry no marker
/// ([`io_text_in`]).
pub fn system_text_in(lang: crate::Language, failure: &IoFailure) -> String {
    let message = failure.message.trim();
    if failure.os_code.is_some() && !message.is_empty() {
        hbs_schema::language::RawSource::Os.marked_in(lang, message)
    } else {
        io_text_in(lang, failure)
    }
}

/// How a text says the system's text: [`system_text_in`] (marked) or [`io_text_in`] (the bare
/// form the views of other packages still show).
pub type SystemWords = fn(crate::Language, &IoFailure) -> String;

/// `이 버전이 모르는 값 {Debug}` for a variant this version does not know (FB-2).
pub fn unknown_text_in(lang: crate::Language, value: &impl Debug) -> String {
    hbs_schema::human_format!(
        lang,
        "Value unknown to this version {value:?}",
        "{UNKNOWN_VALUE} {value:?}"
    )
}

/// Why a file could not be opened or read again: `절대 경로가 아님`, the system's cause,
/// `UTF-8이 아님: {n}바이트째`, `한도를 넘음: {bytes}바이트, 한도 {limit}바이트` (ER-6),
/// `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트` (GD-21, ADR 0029), and for a reload
/// the buffer refused because it has no number left `버퍼에 남은 번호가 없음` (S2-CG decisions 21
/// item 5). Another refusal of the buffer, and a variant this version does not know, keep the
/// FB-2 form.
pub fn open_error_text_in(lang: crate::Language, error: &OpenError) -> String {
    open_error_text_with(lang, error, io_text_in)
}

/// [`open_error_text_in`] with the system's text said by `system`.
pub fn open_error_text_with(
    lang: crate::Language,
    error: &OpenError,
    system: SystemWords,
) -> String {
    match error {
        OpenError::NotAbsolute => lang
            .label("Path is not absolute", "절대 경로가 아님")
            .to_owned(),
        OpenError::Io(failure) => system(lang, failure),
        OpenError::InvalidUtf8 { valid_up_to, .. } => {
            hbs_schema::human_format!(
                lang,
                "Invalid UTF-8 at byte {}",
                "UTF-8이 아님: {}바이트째",
                valid_up_to + 1
            )
        }
        OpenError::TooLarge { bytes, limit } => {
            hbs_schema::human_format!(
                lang,
                "Limit exceeded: {bytes} bytes, limit {limit} bytes",
                "한도를 넘음: {bytes}바이트, 한도 {limit}바이트"
            )
        }
        OpenError::LineTooLong { line, bytes, limit } => {
            hbs_schema::human_format!(
                lang,
                "Line {line} is too long: {bytes} bytes, limit {limit} bytes",
                "줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트"
            )
        }
        OpenError::Buffer(EditError::Exhausted) => lang
            .label("No buffer revision numbers left", "버퍼에 남은 번호가 없음")
            .to_owned(),
        other => unknown_text_in(lang, other),
    }
}

/// Why a save did not write (`ux.md` 1, 4.7): `디스크의 파일이 바뀜`, `저장이 이미 도는 중`,
/// `열려 있지 않은 문서`, or the step and the system's cause; a temporary file the failed save
/// could not remove is named after ` · `: `남은 임시 파일 {path}: {원인}`.
pub fn save_cause_text_in(lang: crate::Language, error: &SaveError) -> String {
    save_cause_text_with_paths(lang, error, &|path| path.display().to_string())
}

/// [`save_cause_text_in`] with the system's text after its raw marker ([`system_text_in`]).
pub fn save_cause_system_text_in(lang: crate::Language, error: &SaveError) -> String {
    save_cause_text_with(
        lang,
        error,
        &|path| path.display().to_string(),
        system_text_in,
    )
}

/// [`save_cause_text_in`] with the temporary file a failed save left named as `show` names it:
/// an AI operation's words name a place in the open project by its path from the project's
/// root and any other by its role (contract 59, 7).
pub fn save_cause_text_with_paths(
    lang: crate::Language,
    error: &SaveError,
    show: &dyn Fn(&std::path::Path) -> String,
) -> String {
    save_cause_text_with(lang, error, show, io_text_in)
}

/// [`save_cause_text_with_paths`] with the system's text said by `system`.
pub fn save_cause_text_with(
    lang: crate::Language,
    error: &SaveError,
    show: &dyn Fn(&std::path::Path) -> String,
    system: SystemWords,
) -> String {
    match error {
        SaveError::ReadOnlyCsv => lang
            .label("CSV source is read-only", "CSV 원문은 읽기 전용")
            .into(),
        SaveError::SafetyLocked => lang
            .label(
                "Safety fields are read-only",
                crate::display_words::SAFETY_READ_ONLY,
            )
            .into(),
        SaveError::TooLarge { bytes, limit } => open_error_text_with(
            lang,
            &OpenError::TooLarge {
                bytes: *bytes,
                limit: *limit,
            },
            system,
        ),
        SaveError::LineTooLong { line, bytes, limit } => open_error_text_with(
            lang,
            &OpenError::LineTooLong {
                line: *line,
                bytes: *bytes,
                limit: *limit,
            },
            system,
        ),
        SaveError::UnknownDocument => lang.label("Document is not open", NOT_OPEN).to_owned(),
        SaveError::InProgress => lang
            .label("A save is already running", SAVE_RUNNING)
            .to_owned(),
        SaveError::ChangedOnDisk { .. } => lang
            .label("File changed on disk", "디스크의 파일이 바뀜")
            .to_owned(),
        SaveError::Io {
            step,
            failure,
            leftover,
            ..
        } => step_cause_text_with(lang, *step, failure, leftover.as_ref(), show, system),
    }
}

/// The cause `열려 있지 않은 문서` (`ux.md` 1, "저장하지 못함").
pub const NOT_OPEN: &str = "열려 있지 않은 문서";
/// The cause `저장이 이미 도는 중` (`ux.md` 1, "저장하지 못함").
pub const SAVE_RUNNING: &str = "저장이 이미 도는 중";

/// The failed step and the system's cause, and a temporary file left behind after ` · `
/// (`ux.md` 1, "저장하지 못함"; the form of `SaveError::Io`).
pub fn step_cause_text_in(
    lang: crate::Language,
    step: SaveStep,
    failure: &IoFailure,
    leftover: Option<&Leftover>,
) -> String {
    step_cause_text_with_paths(lang, step, failure, leftover, &|path| {
        path.display().to_string()
    })
}

/// [`step_cause_text_in`] with the temporary file named as `show` names it.
pub fn step_cause_text_with_paths(
    lang: crate::Language,
    step: SaveStep,
    failure: &IoFailure,
    leftover: Option<&Leftover>,
    show: &dyn Fn(&std::path::Path) -> String,
) -> String {
    step_cause_text_with(lang, step, failure, leftover, show, io_text_in)
}

/// [`step_cause_text_with_paths`] with the system's text said by `system`.
pub fn step_cause_text_with(
    lang: crate::Language,
    step: SaveStep,
    failure: &IoFailure,
    leftover: Option<&Leftover>,
    show: &dyn Fn(&std::path::Path) -> String,
    system: SystemWords,
) -> String {
    let step = match step {
        SaveStep::Compare => lang.label("Could not compare file", "파일을 견주지 못함"),
        SaveStep::WriteTemporary => {
            lang.label("Could not write temporary file", "임시 파일을 쓰지 못함")
        }
        SaveStep::Replace => lang.label("Could not replace file", "파일을 바꾸지 못함"),
    };
    let mut text = format!("{step}: {}", system(lang, failure));
    if let Some(leftover) = leftover {
        text.push_str(&hbs_schema::human_format!(
            lang,
            " · Remaining temporary file {}: {}",
            " · 남은 임시 파일 {}: {}",
            show(&leftover.path),
            system(lang, &leftover.failure)
        ));
    }
    text
}

pub fn create_failed_cause_in(lang: crate::Language, failure: &crate::CreateFailure) -> String {
    create_failed_cause_with(lang, failure, io_text_in)
}

/// [`create_failed_cause_in`] with the system's text said by `system`.
pub fn create_failed_cause_with(
    lang: crate::Language,
    failure: &crate::CreateFailure,
    system: SystemWords,
) -> String {
    use crate::CreateFailure;
    match failure {
        CreateFailure::Exists => lang
            .label(
                "A file or folder already exists at that path",
                "그 자리에 파일이나 폴더가 있음",
            )
            .to_owned(),
        CreateFailure::ParentMissing => lang
            .label("Parent folder does not exist", "부모 폴더가 없음")
            .to_owned(),
        CreateFailure::AlreadyOpen(_) => lang
            .label("Document already open", "이미 열린 문서")
            .to_owned(),
        CreateFailure::Io(failure) => system(lang, failure),
    }
}

pub fn create_refused_cause_in(lang: crate::Language, error: &crate::CreateError) -> String {
    use crate::CreateError;
    match error {
        CreateError::NotAbsolute => lang
            .label("Path is not absolute", "절대 경로가 아님")
            .to_owned(),
    }
}

/// Presentation of structural authoring before a current source is available.
pub fn analysis_error_in(lang: crate::Language, e: &crate::AnalysisError) -> String {
    use crate::AnalysisError::*;
    use hbs_schema::language::{Phrase, StatusWord, unavailable};
    match e {
        AnalysisPending => lang.text(Phrase::new("Searching", "찾는 중")).into(),
        UnknownDocument => unavailable(
            lang,
            lang.text(Phrase::new("Document closed", "문서가 닫힘")),
        ),
        StaleBase { base, current } => {
            format!("{} · {base} → {current}", StatusWord::Stale.text(lang))
        }
        Unavailable(reason) => unavailable(lang, &crate::layer_reason_text_in(reason, lang)),
    }
}
pub fn edit_failure_in(lang: crate::Language, error: &crate::EditFailure) -> String {
    let cause = crate::edit_failure_text_in(error, lang);
    match error {
        crate::EditFailure::StaleBase { base, current } => format!("{cause} · {base} → {current}"),
        crate::EditFailure::Text(EditError::InvalidRange(r)) => {
            format!("{cause} · {}..{}", r.start, r.end)
        }
        crate::EditFailure::Text(EditError::Overlap { first, second }) => format!(
            "{cause} · {}..{} / {}..{}",
            first.start, first.end, second.start, second.end
        ),
        crate::EditFailure::Text(EditError::InvalidLines { lines, by }) => {
            format!("{cause} · {}..{} ({by})", lines.start, lines.end)
        }
        _ => cause.into(),
    }
}
/// Why a settings view's undo, redo and save cannot act now, in this order; `None` for one
/// that can (FR-UXA-18): the safety rule first, as it wins (design 10), then the document's
/// own state. The words are the reasons of `쓸 수 없음(이유)`.
pub fn form_reasons_in(
    lang: crate::Language,
    writable: bool,
    doc: Option<&crate::DocumentSnapshot>,
) -> [Option<&'static str>; 3] {
    let Some(doc) = doc else {
        return [Some(lang.label("document closed", "문서가 닫힘")); 3];
    };
    if !writable {
        return [Some(lang.label("safety fields are read-only", "안전 항목 읽기 전용")); 3];
    }
    [
        (!doc.can_undo).then(|| lang.label("nothing to undo", "되돌릴 편집 없음")),
        (!doc.can_redo).then(|| lang.label("nothing to redo", "다시 할 편집 없음")),
        if doc.saving.is_some() {
            Some(lang.label("saving", "저장 중"))
        } else if !doc.dirty {
            Some(lang.label("no change to save", "저장할 변경 없음"))
        } else {
            None
        },
    ]
}

#[cfg(test)]
mod shown_paths {
    use super::*;
    use std::path::Path;

    /// Review FU3 A-F1: the words of a failed save and of a test file's failed conversion name
    /// each location (the temporary file left, the file read) as the caller's `show` names it,
    /// in both languages, and keep the system's text. Catches a branch that writes the path
    /// itself: an AI operation's reason would carry an absolute path.
    #[test]
    fn a_failed_save_and_a_file_error_name_their_files_by_the_callers_words() {
        let outside = Path::new(r"C:\EXAMPLE\outside\.hbs-save-1-1.tmp");
        let failure = |message: &str| IoFailure {
            kind: std::io::ErrorKind::PermissionDenied,
            os_code: Some(5),
            message: message.into(),
        };
        let save = SaveError::Io {
            step: SaveStep::Replace,
            failure: failure("EXAMPLE denied"),
            leftover: Some(Leftover {
                path: outside.into(),
                failure: failure("EXAMPLE left"),
            }),
        };
        let read = crate::scenario_file::FileError::Read(hbs_files::InputError::Read {
            path: Path::new(r"\\?\C:\EXAMPLE\outside\linked.csv").into(),
            detail: "EXAMPLE read".into(),
        });
        let write = crate::scenario_file::FileError::Write(save.clone());
        for lang in crate::Language::ALL {
            let show = |_: &Path| "SHOWN".to_owned();
            for (shown, system) in [
                (
                    save_cause_text_with_paths(lang, &save, &show),
                    "EXAMPLE left",
                ),
                (read.message_with_paths(lang, &show), "EXAMPLE read"),
                (write.message_with_paths(lang, &show), "EXAMPLE left"),
            ] {
                assert!(shown.contains("SHOWN") && shown.contains(system), "{shown}");
                assert!(!shown.contains("outside"), "{shown}");
            }
        }
    }
}

#[cfg(test)]
mod system_text {
    use super::*;
    use crate::Language::{English, Korean};

    /// Judgment J85 (package BB3-FIX-TAIL N2): a failure the system gave shows the system's
    /// text, trimmed, the same in both languages (`시스템 오류 {code}` when it gave none); a
    /// failure without the system's code (the standard library's own error, this app's
    /// English) shows `시스템의 글 없음` / `No system text`. Catches the kind's `Debug` spelling
    /// (`NotFound`) or the standard library's English (`entity not found`) said where the
    /// system's text belongs, the fixed word in one language only, and a system's text dropped.
    #[test]
    fn a_cause_is_the_systems_text_or_no_system_text() {
        let from = |error: std::io::Error| IoFailure {
            kind: error.kind(),
            os_code: error.raw_os_error(),
            message: error.to_string(),
        };
        let system = std::io::Error::from_raw_os_error(2);
        let text = system.to_string();
        let failure = from(system);
        assert_eq!(
            [English, Korean].map(|lang| io_text_in(lang, &failure)),
            [text.clone(), text]
        );
        let padded = IoFailure {
            message: "  EXAMPLE system text \r\n".into(),
            ..failure.clone()
        };
        assert_eq!(io_text_in(Korean, &padded), "EXAMPLE system text");
        let empty = IoFailure {
            message: " ".into(),
            ..failure
        };
        assert_eq!(
            [English, Korean].map(|lang| io_text_in(lang, &empty)),
            ["System error 2", "시스템 오류 2"]
        );
        let rust = std::io::Error::from(std::io::ErrorKind::NotFound);
        let rust_text = rust.to_string();
        let app = std::io::Error::other("EXAMPLE words of the app");
        for failure in [from(rust), from(app)] {
            let said = [English, Korean].map(|lang| io_text_in(lang, &failure));
            assert_eq!(said, ["No system text", "시스템의 글 없음"]);
            for text in said {
                assert!(
                    !text.contains("NotFound") && !text.contains(&rust_text),
                    "{text}"
                );
            }
        }
        let blank = IoFailure {
            kind: std::io::ErrorKind::NotFound,
            os_code: None,
            message: String::new(),
        };
        assert_eq!(io_text_in(English, &blank), "No system text");
    }

    /// Package UXR-L3 (`ux.md` 1 and 13.1): inside a product text the system's text stands
    /// after the operating system's raw marker of each language; the product's own words
    /// (`시스템 오류 {code}`, `시스템의 글 없음`) carry none; a composed cause takes the marked
    /// form through its `…_with` function and the bare one through its old name. Catches: the
    /// system's text with no marker, the marker in one language for both, a marker before the
    /// product's own words, a leftover file's text left bare.
    #[test]
    fn the_systems_text_is_marked_inside_a_product_text() {
        let failure = |message: &str, code: Option<i32>| IoFailure {
            kind: std::io::ErrorKind::PermissionDenied,
            os_code: code,
            message: message.into(),
        };
        let denied = failure(" EXAMPLE denied ", Some(5));
        assert_eq!(
            [English, Korean].map(|lang| system_text_in(lang, &denied)),
            [
                "OS raw text: EXAMPLE denied",
                "운영체제 원문: EXAMPLE denied"
            ]
        );
        assert_eq!(
            [English, Korean].map(|lang| system_text_in(lang, &failure("", Some(5)))),
            ["System error 5", "시스템 오류 5"]
        );
        assert_eq!(
            [English, Korean].map(|lang| system_text_in(lang, &failure("words", None))),
            ["No system text", "시스템의 글 없음"]
        );
        let save = SaveError::Io {
            step: SaveStep::Replace,
            failure: denied.clone(),
            leftover: Some(Leftover {
                path: std::path::Path::new(r"C:\EXAMPLE\.hbs-save-1-1.tmp").into(),
                failure: failure("EXAMPLE left", Some(32)),
            }),
        };
        assert_eq!(
            save_cause_system_text_in(Korean, &save),
            r"파일을 바꾸지 못함: 운영체제 원문: EXAMPLE denied · 남은 임시 파일 C:\EXAMPLE\.hbs-save-1-1.tmp: 운영체제 원문: EXAMPLE left"
        );
        assert_eq!(
            save_cause_text_in(Korean, &save),
            r"파일을 바꾸지 못함: EXAMPLE denied · 남은 임시 파일 C:\EXAMPLE\.hbs-save-1-1.tmp: EXAMPLE left"
        );
        assert_eq!(
            open_error_text_with(English, &OpenError::Io(denied.clone()), system_text_in),
            "OS raw text: EXAMPLE denied"
        );
        assert_eq!(
            create_failed_cause_with(Korean, &crate::CreateFailure::Io(denied), system_text_in),
            "운영체제 원문: EXAMPLE denied"
        );
    }
}

#[cfg(test)]
mod edit_words {
    use super::*;
    #[test]
    fn a_refused_review_edit_retains_the_two_source_ranges_in_each_language() {
        let cause = crate::EditFailure::Text(EditError::Overlap {
            first: hbs_text::ByteRange { start: 2, end: 6 },
            second: hbs_text::ByteRange { start: 4, end: 7 },
        });
        assert_eq!(
            edit_failure_in(crate::Language::English, &cause),
            "Source text edits overlap · 2..6 / 4..7"
        );
        assert_eq!(
            edit_failure_in(crate::Language::Korean, &cause),
            "원문 변경 범위가 겹침 · 2..6 / 4..7"
        );
    }
}
