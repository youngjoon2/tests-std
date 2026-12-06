//! The fixed strings (`hbs_view_explorer.md` 49.4): each equals its hand-written copy here,
//! each is a row of the contract's string table with that text, and each that names `ux.md`
//! as its source is in that section (S2-CG plan G-3). Then the three note functions.

use std::io::ErrorKind;

use super::{DOC, UX};
use crate::support::{code_spans, section, spec_table};
use hbs_view_explorer::{
    EXPLORER_FILTER_PLACEHOLDER, EXPLORER_LINK, EXPLORER_NO_FOLDER, EXPLORER_NO_ROWS,
    EXPLORER_NOT_ABSOLUTE, EXPLORER_NOT_UTF8, EXPLORER_NOTE_SEPARATOR, EXPLORER_SAVED_BYTES,
    EXPLORER_SCANNING, EXPLORER_TAGS_UNKNOWN, EXPLORER_TITLE, EXPLORER_TOO_DEEP,
    EXPLORER_TOO_LARGE, EXPLORER_TRUNCATED, EXPLORER_UNAVAILABLE, EXPLORER_UNKNOWN_VALUE,
    EXPLORER_UNREADABLE, EXPLORER_UNSAVED, failure_note, issue_note, open_error_note,
};
use hbs_workspace::{EntryIssue, IoFailure, OpenError};

/// Where a string comes from, as the contract's table says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// A section of `ux.md` holds the text.
    Ux,
    /// The plan gives the text; `ux.md` gives only its meaning.
    Plan,
    /// The contract set it ([출발점]).
    Ours,
}

/// The hand-written copy: constant name, its value, its text written again, its source.
fn copies() -> [(&'static str, &'static str, &'static str, Source); 18] {
    [
        ("EXPLORER_TITLE", EXPLORER_TITLE, "탐색", Source::Ux),
        (
            "EXPLORER_NO_FOLDER",
            EXPLORER_NO_FOLDER,
            "열린 폴더 없음",
            Source::Ux,
        ),
        (
            "EXPLORER_SCANNING",
            EXPLORER_SCANNING,
            "찾는 중",
            Source::Ux,
        ),
        (
            "EXPLORER_TRUNCATED",
            EXPLORER_TRUNCATED,
            "항목이 너무 많아 일부만 보임",
            Source::Plan,
        ),
        (
            "EXPLORER_FILTER_PLACEHOLDER",
            EXPLORER_FILTER_PLACEHOLDER,
            "태그로 거르기",
            Source::Ux,
        ),
        (
            "EXPLORER_TAGS_UNKNOWN",
            EXPLORER_TAGS_UNKNOWN,
            "태그를 읽지 못함",
            Source::Ux,
        ),
        (
            "EXPLORER_SAVED_BYTES",
            EXPLORER_SAVED_BYTES,
            "저장된 내용 기준",
            Source::Ux,
        ),
        (
            "EXPLORER_UNSAVED",
            EXPLORER_UNSAVED,
            "저장 안 됨",
            Source::Ux,
        ),
        (
            "EXPLORER_UNAVAILABLE",
            EXPLORER_UNAVAILABLE,
            "쓸 수 없음",
            Source::Ux,
        ),
        (
            "EXPLORER_UNREADABLE",
            EXPLORER_UNREADABLE,
            "읽지 못함",
            Source::Ux,
        ),
        (
            "EXPLORER_TOO_DEEP",
            EXPLORER_TOO_DEEP,
            "깊이 한도를 넘음",
            Source::Ours,
        ),
        (
            "EXPLORER_NOT_UTF8",
            EXPLORER_NOT_UTF8,
            "UTF-8이 아님",
            Source::Ux,
        ),
        (
            "EXPLORER_TOO_LARGE",
            EXPLORER_TOO_LARGE,
            "한도를 넘음",
            Source::Ux,
        ),
        (
            "EXPLORER_NOT_ABSOLUTE",
            EXPLORER_NOT_ABSOLUTE,
            "절대 경로가 아님",
            Source::Ours,
        ),
        (
            "EXPLORER_UNKNOWN_VALUE",
            EXPLORER_UNKNOWN_VALUE,
            "이 버전이 모르는 값",
            Source::Ux,
        ),
        ("EXPLORER_LINK", EXPLORER_LINK, "링크", Source::Ours),
        (
            "EXPLORER_NO_ROWS",
            EXPLORER_NO_ROWS,
            "보일 항목 없음",
            Source::Ours,
        ),
        (
            "EXPLORER_NOTE_SEPARATOR",
            EXPLORER_NOTE_SEPARATOR,
            " · ",
            Source::Ours,
        ),
    ]
}

#[test]
fn every_string_equals_its_hand_written_copy() {
    for (name, value, copy, _) in copies() {
        assert_eq!(value, copy, "{name}");
    }
}

#[test]
fn every_string_is_one_line_and_not_blank() {
    // The field refuses a placeholder with a line break; the kit tree shows a blank label as
    // a fault; a note is one line of a row.
    for (name, value, _, _) in copies() {
        assert!(!value.trim().is_empty(), "{name}");
        assert!(!value.contains(['\r', '\n']), "{name}");
    }
}

#[test]
fn the_string_table_of_the_contract_has_each_string_once_with_its_source() {
    let (header, rows) = spec_table(DOC, "### 49.4.1 문구의 표");
    assert_eq!(header, ["상수", "글", "쓰는 곳", "근거"]);
    assert_eq!(rows.len(), copies().len());
    for (name, _, copy, source) in copies() {
        let found: Vec<_> = rows
            .iter()
            .filter(|row| code_spans(&row[0]) == [name])
            .collect();
        assert_eq!(found.len(), 1, "{name}: one row of 49.4.1");
        let row = found[0];
        assert_eq!(code_spans(&row[1]), [copy], "{name}");
        let evidence = &row[3];
        match source {
            Source::Ux => {
                assert!(evidence.contains("`ux.md`"), "{name}: {evidence}");
                assert!(!evidence.contains("[출발점]"), "{name}: {evidence}");
            }
            Source::Plan => {
                assert!(evidence.starts_with("계획 7.2"), "{name}: {evidence}");
            }
            Source::Ours => assert!(evidence.starts_with("[출발점]"), "{name}: {evidence}"),
        }
    }
}

#[test]
fn the_strings_from_ux_2_1_3_are_written_there() {
    let explorer = section(UX, &format!("#### 2.1.3 {EXPLORER_TITLE} (2단계)"));
    for text in [
        EXPLORER_NO_FOLDER,
        EXPLORER_SCANNING,
        EXPLORER_FILTER_PLACEHOLDER,
        EXPLORER_TAGS_UNKNOWN,
        EXPLORER_SAVED_BYTES,
        EXPLORER_UNSAVED,
    ] {
        assert!(explorer.contains(&format!("`{text}`")), "{text}");
    }
    assert!(explorer.contains(&format!("`{EXPLORER_UNAVAILABLE}(이유)`")));
    assert!(explorer.contains(&format!("{} 폴더", "읽지 못한")));
    // Section 2.1 maps the project tree screen to the explorer crate.
    let (_, rows) = spec_table(UX, "### 2.1 대응표 [요구]");
    let row = rows
        .iter()
        .find(|row| row.iter().any(|cell| cell == "`hbs_view_explorer`"))
        .unwrap();
    assert_eq!(row[0], "프로젝트 트리");
}

#[test]
fn the_strings_from_ux_3_and_4_7_are_written_there() {
    let words = section(UX, "## 3. 상태 낱말");
    assert!(words.contains(&format!("| 가용성 | {EXPLORER_UNAVAILABLE}(이유) |")));
    assert!(words.contains(&format!("| 문서 | {EXPLORER_UNSAVED} / 저장 중 |")));
    assert!(words.contains(&format!("| {EXPLORER_UNKNOWN_VALUE} |")));
    for message in [
        EXPLORER_SCANNING,
        EXPLORER_SAVED_BYTES,
        EXPLORER_TAGS_UNKNOWN,
    ] {
        assert!(words.contains(&format!("- `{message}`: ")), "{message}");
    }
    let open = section(UX, "### 4.7 문서를 여는 한도와 저장 [요구]");
    assert!(open.contains(&format!(
        "파일을 {EXPLORER_UNREADABLE}, {EXPLORER_NOT_UTF8}, {EXPLORER_TOO_LARGE}."
    )));
}

fn failure(message: &str) -> IoFailure {
    IoFailure {
        kind: ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: message.to_owned(),
    }
}

#[test]
fn failure_note_names_the_reason_and_the_system_text() {
    assert_eq!(
        failure_note(
            hbs_ui::UiLanguage::Korean,
            &failure("Access is denied. (os error 5)")
        )
        .as_ref(),
        "쓸 수 없음(읽지 못함: 운영체제 원문: Access is denied. (os error 5))"
    );
    // Spaces around the system's text are not shown; without a text only the reason stays.
    // The system's text stands after the OS raw marker of each language (package UXR-L3).
    assert_eq!(
        failure_note(hbs_ui::UiLanguage::English, &failure("denied")).as_ref(),
        "Unavailable(Could not read: OS raw text: denied)"
    );
    assert_eq!(
        failure_note(hbs_ui::UiLanguage::Korean, &failure("  잠긴 파일  ")).as_ref(),
        "쓸 수 없음(읽지 못함: 운영체제 원문: 잠긴 파일)"
    );
    assert_eq!(
        failure_note(hbs_ui::UiLanguage::Korean, &failure("")).as_ref(),
        "쓸 수 없음(읽지 못함)"
    );
    assert_eq!(
        failure_note(hbs_ui::UiLanguage::Korean, &failure(" \t ")).as_ref(),
        "쓸 수 없음(읽지 못함)"
    );
}

#[test]
fn issue_note_gives_each_entry_issue_its_words() {
    assert_eq!(
        issue_note(
            hbs_ui::UiLanguage::Korean,
            &EntryIssue::Unreadable(failure("denied"))
        )
        .as_ref(),
        "쓸 수 없음(읽지 못함: 운영체제 원문: denied)"
    );
    assert_eq!(
        issue_note(
            hbs_ui::UiLanguage::Korean,
            &EntryIssue::TooDeep { limit: 64 }
        )
        .as_ref(),
        "쓸 수 없음(깊이 한도를 넘음: 64)"
    );
    assert_eq!(
        issue_note(
            hbs_ui::UiLanguage::Korean,
            &EntryIssue::TooDeep { limit: 0 }
        )
        .as_ref(),
        "쓸 수 없음(깊이 한도를 넘음: 0)"
    );
}

#[test]
fn open_error_note_gives_each_open_error_its_words() {
    assert_eq!(
        open_error_note(hbs_ui::UiLanguage::Korean, &OpenError::Io(failure("gone"))).as_ref(),
        "쓸 수 없음(읽지 못함: 운영체제 원문: gone)"
    );
    assert_eq!(
        open_error_note(
            hbs_ui::UiLanguage::Korean,
            &OpenError::InvalidUtf8 {
                valid_up_to: 3,
                error_len: Some(1)
            }
        )
        .as_ref(),
        "쓸 수 없음(UTF-8이 아님)"
    );
    assert_eq!(
        open_error_note(
            hbs_ui::UiLanguage::Korean,
            &OpenError::TooLarge {
                bytes: 2_097_153,
                limit: 2_097_152
            }
        )
        .as_ref(),
        "쓸 수 없음(한도를 넘음: 2097153바이트, 한도 2097152바이트)"
    );
    assert_eq!(
        open_error_note(hbs_ui::UiLanguage::Korean, &OpenError::NotAbsolute).as_ref(),
        "쓸 수 없음(절대 경로가 아님)"
    );
}
