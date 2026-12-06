//! The fixed strings and the text functions (S2-CG plan G-3, 7.3): copy tests, evidence
//! tests against `ux.md` 3 and 11, and a table per function.

use super::{UX, UX_3, UX_11};
use crate::support::korean::{
    broken_text, fault_text, invalid_banner_text, invalid_text, no_folder_text, not_stored_text,
    path_reason_text, path_use_line, refusal_text, refused_text, too_large_text, unavailable,
    unreadable_text,
};
use crate::support::section;
use gpui::SharedString;
use hbs_view_settings::{
    FieldRefusal, ItemLine, ItemLineKind, SETTINGS_CHANGED_ON_DISK, SETTINGS_DRAWN_WITH_DEFAULT,
    SETTINGS_FILE_ERROR, SETTINGS_NEXT_AGENT, SETTINGS_NO_MATCH, SETTINGS_OPEN_FILE,
    SETTINGS_PENDING, SETTINGS_RELOAD, SETTINGS_RESET, SETTINGS_SEARCH_PLACEHOLDER,
    SETTINGS_SIZE_LARGEST, SETTINGS_SIZE_SMALLEST, SETTINGS_STEP_DOWN, SETTINGS_STEP_UP,
    SETTINGS_TREATED_AS_OFF, SETTINGS_UNKNOWN_HEADING, SETTINGS_WITHOUT_APPROVAL, SETTINGS_WRITING,
    field_failure_text, unknown_row_text,
};
use hbs_workspace::{
    FolderError, IoFailure, KnownFolder, PathReason, PathUse, SettingFault, SettingKey,
    WriteRefusal,
};
use std::io::ErrorKind;

/// A failure as the system reports it; the text is invented and only passed on.
fn failure(message: &str) -> IoFailure {
    IoFailure {
        kind: ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: message.to_owned(),
    }
}

#[test]
fn the_fixed_strings_equal_their_hand_written_copies() {
    let strings = [
        SETTINGS_RESET,
        SETTINGS_OPEN_FILE,
        SETTINGS_RELOAD,
        SETTINGS_CHANGED_ON_DISK,
        SETTINGS_UNKNOWN_HEADING,
        SETTINGS_NEXT_AGENT,
        SETTINGS_PENDING,
        SETTINGS_WRITING,
        SETTINGS_FILE_ERROR,
        SETTINGS_DRAWN_WITH_DEFAULT,
        SETTINGS_SEARCH_PLACEHOLDER,
        SETTINGS_NO_MATCH,
        SETTINGS_STEP_DOWN,
        SETTINGS_STEP_UP,
        SETTINGS_SIZE_SMALLEST,
        SETTINGS_SIZE_LARGEST,
        SETTINGS_TREATED_AS_OFF,
        SETTINGS_WITHOUT_APPROVAL,
    ];
    assert_eq!(
        strings,
        [
            "기본값으로",
            "설정 파일 열기",
            "다시 읽기",
            "디스크의 설정 파일이 바뀜",
            "이 버전이 모르는 설정",
            "다음에 띄우는 에이전트부터 적용",
            "찾는 중",
            "저장 중",
            "설정 파일 오류",
            "기본값으로 그리는 중",
            "설정 찾기",
            "일치하는 설정 없음",
            "−",
            "+",
            "가장 작은 크기",
            "가장 큰 크기",
            "꺼짐으로 다룸",
            "AI 조작 · 승인 없이 진행(설정 11)",
        ]
    );
}

/// Catches a word of setting 11 that is not the one of `ux.md`: `꺼짐으로 다룸` is the line
/// of an invalid value in `ux.md` 11, and the line while setting 11 is on is the phrase of
/// `ux.md` 3's second table that the conversation panel shows under its head, in both languages
/// (one meaning, one word; package AIC-TGL), and `ux.md` 11 puts it beside the item. The English
/// is the copy the window's English test draws.
#[test]
fn the_words_of_setting_11_are_those_of_ux_3_and_11() {
    let screen = section(UX, UX_11);
    assert!(screen.contains(&format!("`{SETTINGS_TREATED_AS_OFF}` / `Treated as off`")));
    let english = "AI operations · Proceeding without approval (setting 11)";
    assert!(screen.contains(&format!("`{SETTINGS_WITHOUT_APPROVAL}` / `{english}`")));
    let words = section(UX, UX_3);
    let row = words
        .lines()
        .find(|line| line.starts_with(&format!("| {SETTINGS_WITHOUT_APPROVAL} |")))
        .unwrap_or_else(|| panic!("ux.md 3 has no row {SETTINGS_WITHOUT_APPROVAL}"));
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    assert_eq!(cells[1..3], [SETTINGS_WITHOUT_APPROVAL, english], "{row}");
    assert!(
        cells[3].contains("설정 창"),
        "the row names the settings window: {row}"
    );
}

#[test]
fn the_words_ux_11_gives_are_written_as_it_writes_them() {
    let screen = section(UX, UX_11);
    for (word, written) in [
        (
            SETTINGS_CHANGED_ON_DISK,
            format!("`{SETTINGS_CHANGED_ON_DISK}`"),
        ),
        (SETTINGS_RELOAD, format!("단추 `{SETTINGS_RELOAD}`")),
        (SETTINGS_OPEN_FILE, format!("단추 `{SETTINGS_OPEN_FILE}`")),
        (
            SETTINGS_UNKNOWN_HEADING,
            format!("`{SETTINGS_UNKNOWN_HEADING}`"),
        ),
        (SETTINGS_NEXT_AGENT, format!("메모 `{SETTINGS_NEXT_AGENT}`")),
        (SETTINGS_RESET, format!("\"{SETTINGS_RESET}\" 버튼")),
        (SETTINGS_PENDING, format!("`{SETTINGS_PENDING}`")),
        (
            SETTINGS_FILE_ERROR,
            format!("`{}`", unavailable(SETTINGS_FILE_ERROR)),
        ),
    ] {
        assert!(
            screen.contains(&written),
            "{word}: ux.md 11 has no {written}"
        );
    }
    // The path reasons ux.md 11 names, and the message of a key that was not stored.
    assert!(screen.contains(&format!(
        "\"{}\"",
        unavailable(&path_reason_text(&PathReason::SettingError))
    )));
    assert!(screen.contains(&format!(
        "\"{}\"이 아니라",
        path_reason_text(&PathReason::Empty)
    )));
    assert!(screen.contains("메시지 `저장하지 못함: {원인}`"));
    assert!(not_stored_text(&WriteRefusal::ChangedOnDisk).starts_with("저장하지 못함: "));
    assert!(screen.contains("설정 폴더를 알 수 없음"));
    assert!(
        no_folder_text(&FolderError::Unavailable {
            folder: KnownFolder::RoamingAppData,
            os_code: 3,
            message: "EXAMPLE".to_owned(),
        })
        .starts_with("설정 폴더를 알 수 없음: ")
    );
}

#[test]
fn the_state_words_and_phrases_are_those_of_ux_3() {
    let words = section(UX, UX_3);
    // `저장 중` is a word of the axis 문서; `찾는 중` is one of its listed messages.
    assert!(words.contains(&format!("| 문서 | 저장 안 됨 / {SETTINGS_WRITING} |")));
    assert!(words.contains(&format!("  - `{SETTINGS_PENDING}`: 답이 아직 오지 않았다")));
    assert!(words.contains("| 가용성 | 쓸 수 없음(이유) |"));
    assert_eq!(unavailable("이유"), "쓸 수 없음(이유)");
    assert!(words.contains("| 이 버전이 모르는 값 |"));
    assert!(refused_text(&FieldRefusal::Other("WrongKind".into())).contains("이 버전이 모르는 값"));
}

#[test]
fn a_fault_is_worded_by_its_kind() {
    assert_eq!(
        fault_text(&SettingFault::WrongType),
        "값의 종류가 맞지 않음"
    );
    assert_eq!(
        fault_text(&SettingFault::OutOfRange { min: 12, max: 24 }),
        "12~24 밖"
    );
    assert_eq!(
        fault_text(&SettingFault::UnknownWord),
        "system, light, dark 가운데 하나가 아님"
    );
    assert_eq!(
        fault_text(&SettingFault::NotAbsolutePath),
        "절대 경로가 아님"
    );
    assert_eq!(
        invalid_text("\"sepia\"", &SettingFault::UnknownWord),
        "잘못된 값 \"sepia\": system, light, dark 가운데 하나가 아님"
    );
    assert_eq!(
        invalid_text("40", &SettingFault::OutOfRange { min: 12, max: 24 }),
        "잘못된 값 40: 12~24 밖"
    );
}

#[test]
fn a_refused_value_is_worded_with_its_reason() {
    assert_eq!(
        refused_text(&FieldRefusal::Invalid(SettingFault::WrongType)),
        "받지 않는 값: 값의 종류가 맞지 않음"
    );
    assert_eq!(
        refused_text(&FieldRefusal::Invalid(SettingFault::NotAbsolutePath)),
        "받지 않는 값: 절대 경로가 아님"
    );
    assert_eq!(
        refused_text(&FieldRefusal::FileNotUsable),
        "받지 않는 값: 설정 파일 오류"
    );
    assert_eq!(
        refused_text(&FieldRefusal::Other(SharedString::from("WrongKind"))),
        "받지 않는 값: 이 버전이 모르는 값 WrongKind"
    );
}

#[test]
fn a_path_use_gives_its_line_and_a_usable_path_none() {
    assert_eq!(path_reason_text(&PathReason::Empty), "비었음");
    assert_eq!(path_reason_text(&PathReason::Missing), "파일 없음");
    assert_eq!(path_reason_text(&PathReason::NotAFile), "파일이 아님");
    assert_eq!(
        path_reason_text(&PathReason::Io(failure("액세스가 거부되었습니다."))),
        "확인하지 못함: 운영체제 원문: 액세스가 거부되었습니다."
    );
    assert_eq!(path_reason_text(&PathReason::SettingError), "설정 오류");
    assert_eq!(path_use_line(&PathUse::NotAPathKey), None);
    assert_eq!(path_use_line(&PathUse::Usable), None);
    assert_eq!(
        path_use_line(&PathUse::NotChecked),
        Some(ItemLine::new(ItemLineKind::PathChecking, "찾는 중"))
    );
    assert_eq!(
        path_use_line(&PathUse::Unavailable(PathReason::Missing)),
        Some(ItemLine::new(
            ItemLineKind::PathUnavailable,
            "쓸 수 없음(파일 없음)"
        ))
    );
    assert_eq!(
        path_use_line(&PathUse::Unavailable(PathReason::SettingError)),
        Some(ItemLine::new(
            ItemLineKind::PathUnavailable,
            "쓸 수 없음(설정 오류)"
        ))
    );
}

#[test]
fn a_write_that_did_not_store_its_key_names_the_cause() {
    let io = WriteRefusal::Io(failure("다른 프로세스가 파일을 사용 중입니다."));
    assert_eq!(
        refusal_text(&io),
        "운영체제 원문: 다른 프로세스가 파일을 사용 중입니다."
    );
    assert_eq!(
        not_stored_text(&io),
        "저장하지 못함: 운영체제 원문: 다른 프로세스가 파일을 사용 중입니다."
    );
    assert_eq!(
        not_stored_text(&WriteRefusal::ChangedOnDisk),
        "저장하지 못함: 디스크의 설정 파일이 바뀜"
    );
}

/// Judgment J85 (package BB3-FIX-TAIL N5): a settings file that could not be read says the
/// system's text when the system gave the error, after the operating system's raw marker of each
/// language (package UXR-FIN), and `시스템의 글 없음` / `No system text` when no system did (the
/// standard library's or the app's English, an error without the system's code). Catches that
/// English (`entity not found`) said where the system's text belongs, the fixed word in one
/// language only, and the system's text without its marker.
#[test]
fn an_unreadable_file_says_the_systems_text_or_no_system_text() {
    use hbs_ui::UiLanguage::{English, Korean};
    use hbs_view_settings::unreadable_text_in;
    let system = std::io::Error::from_raw_os_error(5).to_string();
    let given = IoFailure {
        kind: ErrorKind::PermissionDenied,
        os_code: Some(5),
        message: system.clone(),
    };
    assert_eq!(
        [English, Korean].map(|lang| unreadable_text_in(lang, &given)),
        [
            format!(
                "Could not read settings file: OS raw text: {}",
                system.trim()
            ),
            format!("설정 파일을 읽지 못함: 운영체제 원문: {}", system.trim()),
        ]
    );
    let rust = std::io::Error::from(ErrorKind::NotFound).to_string();
    let none = IoFailure {
        kind: ErrorKind::NotFound,
        os_code: None,
        message: rust.clone(),
    };
    let said = [English, Korean].map(|lang| unreadable_text_in(lang, &none));
    assert_eq!(
        said,
        [
            "Could not read settings file: No system text",
            "설정 파일을 읽지 못함: 시스템의 글 없음",
        ]
    );
    for text in said {
        assert!(!text.contains(&rust), "{text}");
    }
}

#[test]
fn a_file_that_cannot_be_used_is_worded_by_its_state() {
    assert_eq!(broken_text(None), "설정 파일 오류");
    assert_eq!(broken_text(Some((3, 14))), "설정 파일 오류: 3줄 14칸");
    assert_eq!(
        unreadable_text(&failure("액세스가 거부되었습니다.")),
        "설정 파일을 읽지 못함: 운영체제 원문: 액세스가 거부되었습니다."
    );
    assert_eq!(
        too_large_text(1_048_577, 1_048_576),
        "설정 파일이 너무 큼: 1048577바이트, 한도 1048576바이트"
    );
    assert_eq!(
        no_folder_text(&FolderError::Unavailable {
            folder: KnownFolder::RoamingAppData,
            os_code: -2147024894,
            message: "EXAMPLE".to_owned(),
        }),
        "설정 폴더를 알 수 없음: 시스템 오류 -2147024894"
    );
}

#[test]
fn the_invalid_values_banner_names_the_items_and_an_unknown_row_its_key_and_value() {
    assert_eq!(
        invalid_banner_text(&[SettingKey::ThemeMode]),
        "잘못된 설정: 테마"
    );
    assert_eq!(
        invalid_banner_text(&[SettingKey::UiFontSize, SettingKey::ContentFontSize]),
        "잘못된 설정: UI 글꼴 크기, 내용 글꼴 크기"
    );
    assert_eq!(
        unknown_row_text("buffer_font_size", "14"),
        "buffer_font_size = 14"
    );
}

#[test]
fn a_failure_in_a_field_names_the_field_and_passes_on_the_kits_text() {
    // Package S2-RF-G (49.16): the item's name or the search field's placeholder, then the kit's
    // text as given.
    assert_eq!(
        field_failure_text("Claude의 실행 파일 경로", "줄바꿈은 넣을 수 없음"),
        "Claude의 실행 파일 경로: 줄바꿈은 넣을 수 없음"
    );
    assert_eq!(
        field_failure_text(SETTINGS_SEARCH_PLACEHOLDER, "EXAMPLE 글꼴 오류"),
        "설정 찾기: EXAMPLE 글꼴 오류"
    );
}
