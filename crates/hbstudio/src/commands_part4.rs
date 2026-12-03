//! Assembly part 4 registrations (contract 49.33).
pub const PANEL_RUN: &str = "hbstudio.panel.run";
pub const PANEL_RESULTS: &str = "hbstudio.panel.results";
pub const RUN_SETTINGS_DIALOG: &str = "hbstudio.dialog.run_settings";
pub const COMMANDS_STAGE4: [(&str, hbs_ui::UiPhrase); 3] = [
    (
        hbs_shell::RUN_START,
        hbs_ui::UiPhrase::new("Run: Start run", "실행: 실행 시작"),
    ),
    (
        hbs_shell::RUN_STOP,
        hbs_ui::UiPhrase::new("Run: Stop", "실행: 정지"),
    ),
    (
        hbs_shell::RUN_RERUN,
        hbs_ui::UiPhrase::new("Run: Rerun last", "실행: 마지막 실행 다시"),
    ),
];

/// `프로젝트: 최근 폴더 열기`: a finder over the recent folders (FR-UXA-36, FR-GAP-16).
pub const COMMAND_OPEN_RECENT: &str = "hbstudio.project.open_recent";
/// The panels the palette shows (FR-UXA-56, FR-GAP-17).
pub const COMMAND_SHOW_EXPLORER: &str = "hbstudio.show.explorer";
pub const COMMAND_SHOW_OUTLINE: &str = "hbstudio.show.outline";
pub const COMMAND_SHOW_COMMAND: &str = "hbstudio.show.command";
pub const COMMAND_SHOW_BENCH: &str = "hbstudio.show.bench";
pub const COMMAND_SHOW_RUN: &str = "hbstudio.show.run";
pub const COMMAND_SHOW_RESULTS: &str = "hbstudio.show.results";
/// The status bar's other two choices (FR-UXA-56, FR-GAP-17).
pub const COMMAND_PICK_BENCH: &str = "hbstudio.workspace.pick_bench";
pub const COMMAND_PICK_TARGET: &str = "hbstudio.workspace.pick_target";
/// `편집기: 문서 정리`: the standard form of `hbs fmt` as one undo step (FR-GAP-11).
pub const COMMAND_FORMAT_DOCUMENT: &str = "hbstudio.editor.format_document";
/// `편집기: 이 줄 다시 변환`: the quick fix of a CSV draft's `unconverted` line on the caret's
/// line, converting it again with the packs' maps of the moment (ADR 0056 decision 9, package
/// CSVD-G; `SourceView::convert_line_again`).
pub const COMMAND_CONVERT_LINE_AGAIN: &str = "hbstudio.editor.convert_line_again";
/// `파일: 새 테스트`: a new test file that starts with the skeleton of one test (package
/// FX-AUTH, FR-UXA-58; `hbstudio.md` 49.11.2).
pub const COMMAND_NEW_TEST: &str = "hbstudio.file.new_test";
/// The bench panel's buttons (FR-GAP-17), in the panel's order.
pub const COMMAND_BENCH_SETUP: &str = "hbstudio.bench.setup";
pub const COMMAND_BENCH_DISCOVER: &str = "hbstudio.bench.discover";
pub const COMMAND_BENCH_PREFLIGHT: &str = "hbstudio.bench.preflight";
pub const COMMAND_BENCH_CONNECT: &str = "hbstudio.bench.connect";
pub const COMMAND_BENCH_ARM: &str = "hbstudio.bench.arm";
pub const COMMAND_BENCH_KEEP: &str = "hbstudio.bench.keep";
pub const COMMAND_BENCH_SAFE: &str = "hbstudio.bench.safe";
pub const COMMAND_BENCH_PERMIT: &str = "hbstudio.bench.permit";
pub const COMMAND_BENCH_CLOSE: &str = "hbstudio.bench.close";
/// The conversation's attachments and its close (FR-GAP-17).
pub const COMMAND_CONVERSATION_ATTACH: &str = "hbstudio.conversation.attach";
pub const COMMAND_CONVERSATION_CLOSE: &str = "hbstudio.conversation.close";
/// The results panel's buttons (FR-GAP-17, package FX-UI2d): the deletion of the selected record
/// and the record walk's [계속], Step Over, Step In, Step Out, [기록 끝으로] and [원본 줄].
pub const COMMAND_RESULTS_REMOVE: &str = "hbstudio.results.remove";
pub const COMMAND_RESULTS_CONTINUE: &str = "hbstudio.results.continue";
pub const COMMAND_RESULTS_STEP_OVER: &str = "hbstudio.results.step_over";
pub const COMMAND_RESULTS_STEP_IN: &str = "hbstudio.results.step_in";
pub const COMMAND_RESULTS_STEP_OUT: &str = "hbstudio.results.step_out";
pub const COMMAND_RESULTS_END: &str = "hbstudio.results.end";
pub const COMMAND_RESULTS_SOURCE_LINE: &str = "hbstudio.results.source_line";

/// The commands packages FX-UI1b and FX-UI2d add (FR-UXA-56, FR-GAP-11, FR-GAP-16, FR-GAP-17):
/// the ways to what had no palette row. Each is listed disabled with its reason while it cannot
/// run. The last seven are FX-UI2d's: the results panel's buttons. Package FX-AUTH adds
/// `파일: 새 테스트` after `편집기: 문서 정리` (FR-UXA-58).
pub const COMMANDS_WAVE2: [(&str, hbs_ui::UiPhrase); 30] = [
    (
        COMMAND_OPEN_RECENT,
        hbs_ui::UiPhrase::new("Project: Open recent folder", "프로젝트: 최근 폴더 열기"),
    ),
    (
        COMMAND_SHOW_EXPLORER,
        hbs_ui::UiPhrase::new("Explorer: Show explorer", "탐색: 탐색 보기"),
    ),
    (
        COMMAND_SHOW_OUTLINE,
        hbs_ui::UiPhrase::new("Outline: Show outline", "개요: 개요 보기"),
    ),
    (
        COMMAND_SHOW_COMMAND,
        hbs_ui::UiPhrase::new("Command: Show command panel", "명령: 명령 패널 보기"),
    ),
    (
        COMMAND_SHOW_BENCH,
        hbs_ui::UiPhrase::new("Bench: Show bench panel", "벤치: 벤치 패널 보기"),
    ),
    (
        COMMAND_SHOW_RUN,
        hbs_ui::UiPhrase::new("Run: Show Run and debug", "실행: 실행·디버그 보기"),
    ),
    (
        COMMAND_SHOW_RESULTS,
        hbs_ui::UiPhrase::new("Results: Show results", "결과: 결과 보기"),
    ),
    (
        COMMAND_PICK_BENCH,
        hbs_ui::UiPhrase::new("Workspace: Choose bench file", "작업공간: 벤치 파일 고르기"),
    ),
    (
        COMMAND_PICK_TARGET,
        hbs_ui::UiPhrase::new("Workspace: Choose target", "작업공간: 대상 고르기"),
    ),
    (
        COMMAND_FORMAT_DOCUMENT,
        hbs_ui::UiPhrase::new("Editor: Format document", "편집기: 문서 정리"),
    ),
    (
        COMMAND_CONVERT_LINE_AGAIN,
        hbs_ui::UiPhrase::new("Editor: Convert this line again", "편집기: 이 줄 다시 변환"),
    ),
    (
        COMMAND_NEW_TEST,
        hbs_ui::UiPhrase::new("File: New test", "파일: 새 테스트"),
    ),
    (
        COMMAND_BENCH_SETUP,
        hbs_ui::UiPhrase::new("Bench: Bench setup", "벤치: 벤치 설정"),
    ),
    (
        COMMAND_BENCH_DISCOVER,
        hbs_ui::UiPhrase::new("Bench: Discover", "벤치: 탐색"),
    ),
    (
        COMMAND_BENCH_PREFLIGHT,
        hbs_ui::UiPhrase::new("Bench: Run preflight", "벤치: 사전 점검 시작"),
    ),
    (
        COMMAND_BENCH_CONNECT,
        hbs_ui::UiPhrase::new("Bench: Connect", "벤치: 연결"),
    ),
    (
        COMMAND_BENCH_ARM,
        hbs_ui::UiPhrase::new("Bench: Arm", "벤치: 무장"),
    ),
    (
        COMMAND_BENCH_KEEP,
        hbs_ui::UiPhrase::new("Bench: Keep armed", "벤치: 무장 유지"),
    ),
    (
        COMMAND_BENCH_SAFE,
        hbs_ui::UiPhrase::new("Bench: Make safe", "벤치: 안전 상태로"),
    ),
    (
        COMMAND_BENCH_PERMIT,
        hbs_ui::UiPhrase::new("Bench: Unattended permit", "벤치: 무인 실행 허가"),
    ),
    (
        COMMAND_BENCH_CLOSE,
        hbs_ui::UiPhrase::new("Bench: Close connection", "벤치: 연결 닫기"),
    ),
    (
        COMMAND_CONVERSATION_ATTACH,
        hbs_ui::UiPhrase::new("Conversation: Choose attachments", "대화: 첨부 고르기"),
    ),
    (
        COMMAND_CONVERSATION_CLOSE,
        hbs_ui::UiPhrase::new("Conversation: Close session", "대화: 세션 닫기"),
    ),
    (
        COMMAND_RESULTS_REMOVE,
        hbs_ui::UiPhrase::new("Results: Delete selected record", "결과: 선택한 기록 삭제"),
    ),
    (
        COMMAND_RESULTS_CONTINUE,
        hbs_ui::UiPhrase::new("Results: Continue the record walk", "결과: 기록 걷기 계속"),
    ),
    (
        COMMAND_RESULTS_STEP_OVER,
        hbs_ui::UiPhrase::new(
            "Results: Record walk Step Over",
            "결과: 기록 걷기 Step Over",
        ),
    ),
    (
        COMMAND_RESULTS_STEP_IN,
        hbs_ui::UiPhrase::new("Results: Record walk Step In", "결과: 기록 걷기 Step In"),
    ),
    (
        COMMAND_RESULTS_STEP_OUT,
        hbs_ui::UiPhrase::new("Results: Record walk Step Out", "결과: 기록 걷기 Step Out"),
    ),
    (
        COMMAND_RESULTS_END,
        hbs_ui::UiPhrase::new("Results: Go to end of record", "결과: 기록 끝으로"),
    ),
    (
        COMMAND_RESULTS_SOURCE_LINE,
        hbs_ui::UiPhrase::new(
            "Results: Source line of the record position",
            "결과: 기록 위치의 원본 줄",
        ),
    ),
];
