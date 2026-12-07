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

/// The confirmed group, Korean label and independently specified action of each menu row.
pub type ExpectedMenuGroup = (&'static str, &'static [(&'static str, crate::MenuTarget)]);
pub fn expected_menu() -> [ExpectedMenuGroup; 7] {
    use crate::MenuTarget::{Command, Exports, Recent};
    [
        (
            "파일",
            &[
                ("새 프로젝트…", Command("hbstudio.project.new_project")),
                ("새 테스트", Command("hbstudio.file.new_test")),
                ("새 문서…", Command("hbstudio.file.new_document")),
                ("폴더 열기…", Command("hbstudio.project.open_folder")),
                ("파일 열기…", Command("hbstudio.file.open")),
                ("최근 폴더", Recent),
                ("저장", Command("shell.tab.save")),
                ("테스트 파일 가져오기…", Command("hbstudio.test.import")),
                ("테스트 파일 내보내기…", Command("hbstudio.test.export")),
                ("설정", Command("shell.settings.open")),
                ("설정 파일 열기", Command("hbstudio.settings.open_file")),
                ("탭 닫기", Command("shell.tab.close")),
                ("종료", Command("hbstudio.window.close")),
            ],
        ),
        (
            "편집",
            &[
                ("되돌리기", Command("hbstudio.editor.undo")),
                ("다시 하기", Command("hbstudio.editor.redo")),
                ("잘라내기", Command("hbstudio.editor.cut")),
                ("복사", Command("hbstudio.editor.copy")),
                ("붙여넣기", Command("hbstudio.editor.paste")),
                ("찾기", Command("hbstudio.editor.find")),
                ("바꾸기", Command("hbstudio.editor.replace")),
                ("완성 보이기", Command("hbstudio.editor.show_completions")),
                ("빠른 수정", Command("hbstudio.editor.quick_fix")),
                ("문서 정리", Command("hbstudio.editor.format_document")),
                ("구조 편집…", Command("hbstudio.scenario.author")),
            ],
        ),
        (
            "보기",
            &[
                ("명령 팔레트", Command("hbstudio.show.palette")),
                ("파일 찾기", Command("shell.finder.file")),
                ("원문", Command("hbstudio.editor.view_source")),
                ("CSV", Command("hbstudio.view.csv")),
                ("단계", Command("hbstudio.editor.view_steps")),
                ("다이어그램", Command("hbstudio.editor.view_diagram")),
                ("프로젝트", Command("hbstudio.show.explorer")),
                ("개요", Command("hbstudio.show.outline")),
                ("벤치", Command("hbstudio.show.bench")),
                ("명령", Command("hbstudio.show.command")),
                ("문제", Command("shell.problems.show")),
                ("실행·디버그", Command("hbstudio.show.run")),
                ("결과", Command("hbstudio.show.results")),
                ("모니터", Command("hbstudio.panel.monitor")),
                ("대화", Command("hbstudio.panel.conversation")),
                ("다음 진단", Command("hbstudio.editor.next_diagnostic")),
                ("이전 진단", Command("hbstudio.editor.previous_diagnostic")),
                ("확대", Command("shell.zoom.in")),
                ("축소", Command("shell.zoom.out")),
                ("원래 크기", Command("shell.zoom.reset")),
            ],
        ),
        (
            "실행",
            &[
                (
                    "디버그 없이 실행",
                    Command("hbstudio.run.start_without_debugging"),
                ),
                ("커서의 테스트 실행", Command("hbstudio.run.test_at_cursor")),
                ("실행 시작…", Command("shell.run.start")),
                (
                    "시뮬레이션 실행 시작…",
                    Command("hbstudio.run.simulation_setup"),
                ),
                ("벤치 실행 시작…", Command("hbstudio.run.bench_setup")),
                ("마지막 실행 다시", Command("shell.run.rerun")),
                (
                    "실패한 것만 다시 실행",
                    Command("hbstudio.run.rerun_failed"),
                ),
                ("정지", Command("shell.run.stop")),
                ("결과 보기", Command("hbstudio.show.results")),
                ("다음 실패", Command("hbstudio.results.next_failure")),
                ("이전 실패", Command("hbstudio.results.previous_failure")),
                ("기록 내보내기", Exports),
            ],
        ),
        (
            "디버그",
            &[
                ("디버그 시작", Command("hbstudio.debug.start")),
                (
                    "커서의 테스트 디버그",
                    Command("hbstudio.debug.test_at_cursor"),
                ),
                ("계획 재생", Command("hbstudio.debug.plan_replay")),
                ("계속", Command("shell.debug.continue")),
                ("일시 정지", Command("shell.debug.pause")),
                ("Step Over", Command("shell.debug.over")),
                ("Step In", Command("shell.debug.in")),
                ("Step Out", Command("shell.debug.out")),
                ("중단점 켜고 끄기", Command("shell.debug.breakpoint")),
                ("중단점 목록", Command("hbstudio.breakpoints.show")),
            ],
        ),
        (
            "벤치",
            &[
                ("벤치 설정…", Command("hbstudio.bench.setup")),
                // Package UXR-W3H (`ux.md` 2.3): the wizard's add branch.
                ("장비 더하기…", Command("hbstudio.bench.add_device")),
                (
                    "벤치 파일 고르기…",
                    Command("hbstudio.workspace.pick_bench"),
                ),
                ("벤치 쪽", Command("hbstudio.bench.page")),
                ("DUT 프로필 고르기…", Command("hbstudio.workspace.pick_dut")),
                ("탐색", Command("hbstudio.bench.discover")),
                ("사전 점검 시작", Command("hbstudio.bench.preflight")),
                ("연결", Command("hbstudio.bench.connect")),
                ("연결 닫기", Command("hbstudio.bench.close")),
                ("무장…", Command("hbstudio.bench.arm")),
                ("안전 상태로", Command("hbstudio.bench.safe")),
                ("모니터 열기", Command("hbstudio.panel.monitor")),
                ("팩 관리자", Command("hbstudio.panel.packs")),
                ("무장 유지", Command("hbstudio.bench.keep")),
                ("무인 실행 허가", Command("hbstudio.bench.permit")),
                // Package UXR-W3I (`ux.md` 2.3): this PC's unattended permits.
                ("무인 실행 허가 목록", Command("hbstudio.bench.permits")),
                (
                    "통전 기록부 다시 읽기",
                    Command("hbstudio.bench.read_ledger"),
                ),
            ],
        ),
        (
            "도움말",
            &[
                ("설명서", Command("hbstudio.help.manual")),
                ("키 목록", Command("hbstudio.help.shortcuts")),
                ("hbstudio 정보", Command("hbstudio.help.about")),
            ],
        ),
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
        title: "디스크의 파일이 바뀜",
        detail: "다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있다. 덮어쓰면 디스크의 변경이 사라진다.",
        choices: ["다시 읽기", "덮어쓰기", "취소"],
        reload: 0,
        overwrite: 1,
        initial: 2,
        cancel: 2,
        messages: vec![
            ("boot.hbt", "'boot.hbt' 파일이 다른 프로그램에서 바뀌었다."),
            (
                "power cycle.hbt",
                "'power cycle.hbt' 파일이 다른 프로그램에서 바뀌었다.",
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

/// The initial Tests tree of the project of contract 27, after its two scripts are indexed.
pub fn expected_explorer_after_open(lang: hbs_ui::UiLanguage) -> Vec<ExplorerRow> {
    use hbs_view_explorer::Section;
    let section = |section, title, count| ExplorerRow {
        entry: None,
        test: None,
        depth: 0,
        label: SharedString::new_static(title),
        kind: ExplorerRowKind::Section {
            section,
            expanded: true,
        },
        detail_style: hbs_ui::tree::TreeDetailStyle::Count,
        note: Some(SharedString::new_static(count)),
        icon: Some(Icon::Info),
    };
    let file = |entry, parts: &[&str]| ExplorerRow {
        entry: Some(entry),
        test: None,
        depth: 1,
        label: parts.join("/").into(),
        kind: ExplorerRowKind::File {
            expanded: Some(false),
        },
        detail_style: hbs_ui::tree::TreeDetailStyle::Count,
        note: Some("1".into()),
        icon: Some(Icon::File),
    };
    vec![
        section(
            Section::Tests,
            lang.label("Test scripts", "테스트 스크립트"),
            "2",
        ),
        file(3, &["tests", "전원 시험", "power cycle.hbt"]),
        file(4, &["tests", "boot.hbt"]),
        section(Section::Commands, lang.label("Commands", "명령"), "0"),
        section(
            Section::Profiles,
            lang.label("DUT profiles", "DUT 프로필"),
            "0",
        ),
        section(Section::Suites, lang.label("Run suites", "실행 묶음"), "0"),
    ]
}
