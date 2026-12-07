//! The changed-on-disk question and the words of failures (`hbstudio.md` 49.5, 49.14), by
//! tables written from 49.14.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use crate::support::korean::{
    app_folders_text, changed_on_disk_message, closed_save_failed_text, create_failed_text,
    create_refused_text, folder_failed_text, folder_refused_text, io_text, layout_rejected_text,
    menu_refused_text, open_error_text, open_failed_text, reload_failed_text, save_cause_text,
    save_error_text, ui_state_fault_text, ui_state_load_text, ui_state_save_failed_text,
    unknown_text,
};
use hbs_shell::{OneLine, ShellError};
use hbs_workspace::{
    CreateError, CreateFailure, FolderError, IoFailure, KnownFolder, OpenError, ProjectError,
    SaveError, SaveStep, UiStateFault, UiStateLoad, UiStateSaveFailure, UiStateTextError,
};
use hbstudio::changed_on_disk_prompt;

fn failure(message: &str, os_code: Option<i32>) -> IoFailure {
    IoFailure {
        kind: ErrorKind::NotFound,
        os_code,
        message: message.to_owned(),
    }
}

const FILE: &str = r"C:\hbs-fixture\전원 시험\boot.hbt";

/// Catches a question with other words, answers in another order, focus or `escape` on
/// another answer, or a message that loses the title.
#[test]
fn the_changed_on_disk_question_has_its_words_answers_and_cancel() {
    let spec = changed_on_disk_prompt("power cycle.hbt").unwrap();
    assert_eq!(spec.title(), "디스크의 파일이 바뀜");
    assert_eq!(
        spec.message(),
        "'power cycle.hbt' 파일이 다른 프로그램에서 바뀌었다."
    );
    assert_eq!(
        spec.detail(),
        Some(
            "다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있다. 덮어쓰면 디스크의 변경이 사라진다."
        )
    );
    let choices: Vec<&str> = spec
        .choices()
        .iter()
        .map(|choice| choice.as_ref())
        .collect();
    assert_eq!(choices, ["다시 읽기", "덮어쓰기", "취소"]);
    assert_eq!((spec.initial(), spec.cancel()), (2, 2));
    assert_eq!(
        changed_on_disk_message(""),
        "'' 파일이 다른 프로그램에서 바뀌었다."
    );
    assert!(changed_on_disk_prompt("").is_ok());
}

/// Catches a system cause that is dropped, padded, said without its raw marker (package UXR-L3),
/// or replaced by the code while there is a
/// message, a cause that is empty when the system gave no message, and (judgment J85, package
/// BB3-FIX-TAIL) a failure the system did not give said with the kind's spelling (`NotFound`)
/// or with its own English instead of `시스템의 글 없음`.
#[test]
fn io_text_is_the_message_else_the_code_else_no_system_text() {
    assert_eq!(
        io_text(&failure("  지정된 파일을 찾을 수 없습니다. \r\n", Some(2))),
        "운영체제 원문: 지정된 파일을 찾을 수 없습니다."
    );
    assert_eq!(io_text(&failure(" ", Some(2))), "시스템 오류 2");
    assert_eq!(io_text(&failure("", None)), "시스템의 글 없음");
    assert_eq!(
        io_text(&failure("entity not found", None)),
        "시스템의 글 없음"
    );
    assert_eq!(unknown_text(&7u8), "이 버전이 모르는 값 7");
}

/// Catches an open failure without its path, its size and limit (ER-6), or its cause.
#[test]
fn open_and_reload_failures_name_the_path_and_the_cause() {
    let path = Path::new(FILE);
    let table = [
        (OpenError::NotAbsolute, "절대 경로가 아님"),
        (
            OpenError::Io(failure("없음", Some(2))),
            "운영체제 원문: 없음",
        ),
        (
            OpenError::InvalidUtf8 {
                valid_up_to: 22,
                error_len: Some(1),
            },
            "UTF-8이 아님: 23바이트째",
        ),
        (
            OpenError::TooLarge {
                bytes: 3_000_000,
                limit: 2_097_152,
            },
            "한도를 넘음: 3000000바이트, 한도 2097152바이트",
        ),
    ];
    for (error, cause) in table {
        assert_eq!(open_error_text(&error), cause);
        assert_eq!(
            open_failed_text(path, &error),
            format!("열지 못함: {FILE}: {cause}")
        );
        assert_eq!(
            reload_failed_text(path, &error),
            format!("다시 읽지 못함: {FILE}: {cause}")
        );
    }
}

/// Catches a create failure or refusal without its path or with the wrong cause. The cause
/// `이미 열린 문서` is not built here: its `DocumentId` has no public constructor.
#[test]
fn create_failures_name_the_path_and_the_cause() {
    let path = Path::new(FILE);
    let table = [
        (CreateFailure::Exists, "그 자리에 파일이나 폴더가 있음"),
        (CreateFailure::ParentMissing, "부모 폴더가 없음"),
        (
            CreateFailure::Io(failure("거부", Some(5))),
            "운영체제 원문: 거부",
        ),
    ];
    for (failure, cause) in table {
        assert_eq!(
            create_failed_text(path, &failure),
            format!("만들지 못함: {FILE}: {cause}")
        );
    }
    assert_eq!(
        create_refused_text(Path::new("a.hbt"), &CreateError::NotAbsolute),
        "만들지 못함: a.hbt: 절대 경로가 아님"
    );
}

/// Catches a save cause that loses the step, the system's cause or the leftover file, or a
/// refused call worded as a write that failed.
#[test]
fn save_causes_name_the_step_the_cause_and_a_leftover() {
    let table = [
        (SaveError::UnknownDocument, "열려 있지 않은 문서"),
        (SaveError::InProgress, "저장이 이미 도는 중"),
        (
            SaveError::Io {
                step: SaveStep::Compare,
                failure: failure("잠김", Some(33)),
                leftover: None,
            },
            "파일을 견주지 못함: 운영체제 원문: 잠김",
        ),
        (
            // A failure the system did not give (judgment J85): no system text.
            SaveError::Io {
                step: SaveStep::Compare,
                failure: failure("invalid input parameter", None),
                leftover: None,
            },
            "파일을 견주지 못함: 시스템의 글 없음",
        ),
        (
            SaveError::Io {
                step: SaveStep::WriteTemporary,
                failure: failure("", Some(112)),
                leftover: None,
            },
            "임시 파일을 쓰지 못함: 시스템 오류 112",
        ),
        (
            SaveError::Io {
                step: SaveStep::Replace,
                failure: failure("거부", Some(5)),
                leftover: Some(hbs_workspace::Leftover {
                    path: Arc::from(Path::new(r"C:\hbs-fixture\.hbs-save-7-2.tmp")),
                    failure: failure("사용 중", Some(32)),
                }),
            },
            r"파일을 바꾸지 못함: 운영체제 원문: 거부 · 남은 임시 파일 C:\hbs-fixture\.hbs-save-7-2.tmp: 운영체제 원문: 사용 중",
        ),
    ];
    for (error, cause) in table {
        assert_eq!(save_cause_text(&error), cause);
        assert_eq!(save_error_text(&error), format!("저장하지 못함: {cause}"));
        // Package S2-RF-G: the save of a document whose tab was closed names the file.
        assert_eq!(
            closed_save_failed_text(Path::new(FILE), &error),
            format!(r"저장하지 못함: C:\hbs-fixture\전원 시험\boot.hbt: {cause}")
        );
    }
    let changed = hbs_workspace::DiskVersion::of(b"x");
    assert_eq!(
        save_cause_text(&SaveError::ChangedOnDisk { disk: changed }),
        "디스크의 파일이 바뀜"
    );
}

/// Catches a folder notice without its path or with the wrong cause.
#[test]
fn folder_failures_name_the_path_and_the_cause() {
    let root = Path::new(r"C:\hbs-fixture\프로젝트 폴더");
    assert_eq!(
        folder_refused_text(Path::new("상대"), &ProjectError::NotAbsolute),
        "폴더를 열지 못함: 상대: 절대 경로가 아님"
    );
    assert_eq!(
        folder_refused_text(root, &ProjectError::NoFolder),
        r"폴더를 열지 못함: C:\hbs-fixture\프로젝트 폴더: 연 폴더 없음"
    );
    assert_eq!(
        folder_failed_text(root, &failure("없음", Some(3))),
        r"폴더를 열지 못함: C:\hbs-fixture\프로젝트 폴더: 운영체제 원문: 없음"
    );
    assert_eq!(
        app_folders_text(&FolderError::Unavailable {
            folder: KnownFolder::RoamingAppData,
            os_code: 2,
            message: "EXAMPLE".to_owned(),
        }),
        "앱 폴더를 알 수 없음: 시스템 오류 2"
    );
}

/// Catches a UI-state outcome that is not a notice, a notice for `Missing` or `Loaded`, or a
/// rejected file whose place or reason is not named.
#[test]
fn ui_state_outcomes_are_notices_but_missing_and_loaded() {
    assert_eq!(ui_state_load_text(&UiStateLoad::Missing), None);
    assert_eq!(
        ui_state_load_text(&UiStateLoad::Loaded(Box::new(hbs_workspace::UiState {
            conversation_choices: Default::default(),
            layout: None,
            layout_rejected: None,
            recent_folders: Vec::new(),
            session: None,
            expansions: Vec::new(),
            columns: Default::default(),
            breakpoints: Vec::new(),
        }))),
        None
    );
    assert_eq!(
        ui_state_fault_text(&UiStateFault::TooLarge {
            size: 2_000_000,
            limit: 1_048_576
        }),
        "너무 큼: 2000000바이트, 한도 1048576바이트"
    );
    assert_eq!(
        ui_state_fault_text(&UiStateFault::Version {
            found: Arc::from("2")
        }),
        "모르는 판 2"
    );
    let malformed = UiStateFault::Malformed {
        line: 1,
        column: 40,
    };
    assert_eq!(ui_state_fault_text(&malformed), "1줄 40칸에서 읽지 못함");
    let kept = Arc::from(Path::new(r"C:\hbs-fixture\local\ui-state.rejected-1.json"));
    assert_eq!(
        ui_state_load_text(&UiStateLoad::Rejected {
            kept_as: Some(kept),
            reason: malformed.clone()
        })
        .as_deref(),
        Some(
            r"화면 상태 파일을 쓰지 않음: 1줄 40칸에서 읽지 못함: 옮긴 자리 C:\hbs-fixture\local\ui-state.rejected-1.json"
        )
    );
    assert_eq!(
        ui_state_load_text(&UiStateLoad::Rejected {
            kept_as: None,
            reason: malformed
        })
        .as_deref(),
        Some(
            "화면 상태 파일을 쓰지 않음: 1줄 40칸에서 읽지 못함: 옮기지 못해 이번에는 화면 상태를 저장하지 않음"
        )
    );
    assert_eq!(
        ui_state_load_text(&UiStateLoad::Unreadable(failure("잠김", Some(33)))).as_deref(),
        Some("화면 상태를 읽지 못함: 운영체제 원문: 잠김")
    );
    assert_eq!(
        ui_state_load_text(&UiStateLoad::NoFolder(FolderError::Unavailable {
            folder: KnownFolder::LocalAppData,
            os_code: 2,
            message: "EXAMPLE".to_owned(),
        }))
        .as_deref(),
        Some("화면 상태를 읽지 못함: 앱 폴더를 알 수 없음: 시스템 오류 2")
    );
    assert_eq!(
        ui_state_save_failed_text(&UiStateSaveFailure::Io(failure(
            "디스크가 꽉 참",
            Some(112)
        ))),
        "화면 상태를 저장하지 못함: 운영체제 원문: 디스크가 꽉 참"
    );
    assert_eq!(
        ui_state_save_failed_text(&UiStateSaveFailure::Text(UiStateTextError::PathNotUnicode(
            Arc::from(Path::new(r"C:\hbs-fixture\a"))
        ))),
        r"화면 상태를 저장하지 못함: 유니코드가 아닌 경로 C:\hbs-fixture\a"
    );
}

/// Catches a layout notice without the shell's cause, and a menu notice that shows the
/// command's id instead of the entry's label and the reason.
#[test]
fn layout_and_menu_notices_carry_the_cause() {
    assert_eq!(
        layout_rejected_text("모르는 배치 글의 판: 2"),
        "창 배치를 되살리지 못함: 모르는 배치 글의 판: 2"
    );
    let unavailable = ShellError::Unavailable {
        id: "shell.tab.save".into(),
        reason: OneLine::new("열린 문서 탭 없음").unwrap(),
    };
    assert_eq!(
        menu_refused_text("저장", &unavailable),
        "저장: 쓸 수 없음(열린 문서 탭 없음)"
    );
    assert_eq!(
        menu_refused_text("저장", &ShellError::OverlayOpen),
        "저장: 다른 겹침 층이 떠 있음"
    );
}
