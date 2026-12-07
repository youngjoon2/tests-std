//! The four commands of part 2 (`hbstudio.md` 49.21, 49.26 "명령"; S2-CG plan 7.4 item 10,
//! G-16): each is registered under its title after `COMMANDS`, `COMMANDS` and they are every
//! command the assembly registers, each is `쓸 수 없음(열린 문서 탭 없음)` without a document
//! tab, and an assembly without the analysis registers them too.

use gpui::{SharedString, TestAppContext};
use hbs_shell::{OneLine, SHELL_COMMANDS, ShellError, UNAVAILABLE_NO_DOCUMENT_TAB};
use hbs_ui::editor::EditorError;
use hbs_ui::picker::{Picker, PickerEvent};
use hbs_view_source::fixtures::scenario::{BOOT_PATH, COMPLETE_PATH};
use hbs_workspace::NavTarget;
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbstudio::fixtures::part1::expected_commands;
use hbstudio::fixtures::part2::expected_commands_part2;
use hbstudio::{COMMAND_EDITOR_NEXT_DIAGNOSTIC, COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC, NoticeLevel};

use super::{
    analysis, caret, caret_at, notices, open, palette_query, press, shell, start_scenario,
};
use crate::support::{AppHarness, ScratchApp};

/// What `run_command` answers for `id` in the main window.
fn run(h: &mut AppHarness, id: &str) -> Result<(), ShellError> {
    let shell = shell(h);
    h.main_window()
        .update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)))
}

/// Catches a part-2 command that is not registered, is registered under another title, or is
/// registered for another id; and a registered command that is in neither table (the palette's
/// list has exactly the two tables and the shell's own four).
#[gpui::test]
fn the_part2_commands_and_part1_are_every_registered_command(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-commands");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    // Two document tabs: the shell's `previous tab`, the palette's last row, can run.
    open(&mut h, &scratch, COMPLETE_PATH, NavTarget::Start);
    open(&mut h, &scratch, BOOT_PATH, NavTarget::Start);
    for (id, title) in expected_commands_part2() {
        let picker = palette_query(&mut h, title);
        let events = h.record::<Picker, PickerEvent>(&picker);
        press(&mut h, "enter");
        let confirmed: Vec<SharedString> = events
            .take()
            .into_iter()
            .filter_map(|event| match event {
                PickerEvent::Confirmed { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(confirmed, [SharedString::from(id)], "{title}");
        let mut main = h.main_window();
        main.draw();
        main.key("escape");
    }
    // The empty query lists every command, the registered ones in their order and then the
    // shell's four: the active row stops at the last one.
    let picker = palette_query(&mut h, "");
    let mut main = h.main_window();
    let total = expected_commands().len()
        + expected_commands_part2().len()
        + hbstudio::fixtures::part3::expected_commands_stage3().len()
        + hbstudio::fixtures::part4::expected_commands_stage4().len()
        + 2 // Pack manager and monitor. All debug commands stay listed when unavailable.
        + include_str!("../../../../fixtures/s5/ui/debug.keys").lines().skip(1).count()
        + include_str!("../../../../fixtures/s6/scenario/commands.tsv").lines().skip(1).count()
        + 1 // The structural editor is available from all three editing views.
        + 3 // Switch test format, import test file and export test file (ADR 0038).
        + hbstudio::COMMANDS_WAVE2.len() // The ways FX-UI1b and FX-UI2d added (FR-GAP-17).
        // The results flow's seven of FX-RES (the assembly's own table, `src/commands_wave3.rs`,
        // which `lib.rs` does not export).
        + 7
        // The results panel's line export of FX-MEAS2 (`assembly_stage5.rs`'s list, not exported
        // either).
        + 1
        // The breakpoint list's four of FX-BRK (`src/commands_brk.rs`, not exported either).
        + 4
        // The project check of FX-PRJ (`src/commands_prj.rs`, not exported either).
        + 1
        // The new project of FX-NEWPRJ (`assembly_commands.rs`'s `newprj`, not exported either).
        + 1
        + 22 // UIX menu commands, including View CSV, three zoom actions and two Bench commands.
        + 2 // UXR-FLOW: `보기: 알림 목록` and `도움말: 설명서`.
        // UXR-RUN: `디버그: 디버그 시작`, `실행: 디버그 없이 실행` and `디버그: 계획 재생`.
        + 3
        // UXR-TEST: `실행: 커서의 테스트 실행`, `디버그: 커서의 테스트 디버그` and `실행: 실패한 것만
        // 다시 실행`.
        + 3
        // UXR-NAV: the eight of group C (`hbs_keymap.md` 12.5).
        + 8
        // UXR-WORK: the shell's workbench commands the assembly registers, and its own two
        // (`탭: 닫은 탭 다시 열기`, `파일: 디스크에서 다시 읽기`; `assembly_work.rs`, not exported).
        + hbs_shell::WORKBENCH_COMMANDS.len()
        + 2
        // UXR-FIN2: the shell's tab switcher both ways and the close of the other tabs.
        + hbs_shell::TAB_COMMANDS.len()
        // UXR-W3K: `결과: 여기서 기록 걷기` (`assembly_walk.rs`, not exported).
        + 1
        // UXR-W3M: `중단점: 고른 중단점 켜고 끄기` (`src/commands_brk.rs`, not exported).
        + 1
        // UXR-W3N: `검토: 원문 줄로 가기`, `대화: 기다리는 카드로 가기`, `대화: 닫은 대화 열기`
        // (`assembly_w3n.rs`, not exported).
        + 3
        // UXR-W3H: `벤치: 장비 더하기…` (`assembly_w3h.rs`, not exported).
        + 1
        // UXR-W3I: `벤치: 무인 실행 허가 목록` (`assembly_w3i.rs`, not exported).
        + 1
        // UXR-W3O: `팩: 고른 팩의 적합성 시험` (`assembly_w3o.rs`, not exported).
        + 1
        + hbstudio::KEYMAP_COMMANDS.len() // The key commands of KEY-G1 (`hbstudio.md` KEY-C 4).
        + SHELL_COMMANDS.len();
    assert_eq!(main.update(|_, cx| picker.read(cx).items().len()), total);
    for _ in 0..total + 3 {
        main.key("down");
    }
    let last = main.update(|_, cx| picker.read(cx).active_index());
    assert_eq!(last, Some(total - 1), "the palette's rows");
    main.key("escape");
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a part-2 command that runs, or is refused without its reason, while no document
/// tab is active (`ux.md` 4.8).
#[gpui::test]
fn the_part2_commands_need_a_document_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-no-tab");
    let mut h = start_scenario(cx, &scratch, None);
    h.main_window().draw();
    for (id, _) in expected_commands_part2() {
        assert_eq!(
            run(&mut h, id),
            Err(ShellError::Unavailable {
                id: SharedString::from(id.to_owned()),
                reason: OneLine::new(UNAVAILABLE_NO_DOCUMENT_TAB).unwrap(),
            }),
            "{id}"
        );
    }
    assert_eq!(notices(&h), Vec::new());
    drop(h);
    scratch.finish();
}

/// Catches an assembly without pack places that leaves the part-2 commands out, or whose
/// `편집기: 완성 보이기` says nothing: the view's notice is a warning in the log (49.21).
#[gpui::test]
fn without_the_analysis_the_completion_command_says_why(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-no-analysis");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    h.settle();
    open(&mut h, &scratch, BOOT_PATH, NavTarget::Start);
    h.main_window().draw();
    // Each runs: the view answers the completion request with its notice, the widget
    // refuses a quick fix with no mark under the caret, and the diagnostic keys find no mark.
    for (id, _) in expected_commands_part2() {
        assert_eq!(run(&mut h, id), Ok(()), "{id}");
        h.main_window().draw();
    }
    assert_eq!(
        notices(&h),
        vec![
            (
                NoticeLevel::Warning,
                "완성: 쓸 수 없음(분석이 이어지지 않음)".to_owned()
            ),
            (
                NoticeLevel::Warning,
                format!(
                    "편집기: 빠른 수정: {}",
                    EditorError::NoFixUnderCaret.message_in(hbs_ui::UiLanguage::Korean)
                )
            ),
        ]
    );
    drop(h);
    scratch.finish();
}

/// Catches a diagnostic command that runs the other direction or nothing: over a text with
/// marks at more than one place, `편집기: 다음 진단` goes forward from the caret and
/// `편집기: 이전 진단` back, both wrapping at the ends (`hbs_ui.md` 28.7). The marks are those of
/// every finding of the published analysis, whatever its layer: the source view draws a mark
/// for each (`hbs_view_source.md` 9.4 item 2), and the keys move over the marks.
#[gpui::test]
fn the_diagnostic_commands_go_to_the_next_and_the_previous_mark(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-diagnostics");
    let mut h = start_scenario(cx, &scratch, None);
    let relative = "tests/analysis.hbt";
    scratch.write(&scratch.project_path(relative), ANALYSIS_TEXT.as_bytes());
    let id = open(&mut h, &scratch, relative, NavTarget::Start);
    h.main_window().draw();
    let Some(published) = analysis(&h, id) else {
        panic!("nothing published");
    };
    let mut starts: Vec<usize> = published
        .findings
        .iter()
        .map(|finding| finding.diagnostic.range.start)
        .collect();
    starts.sort_unstable();
    starts.dedup();
    let [first, .., last] = starts.as_slice() else {
        panic!("fewer than two marks: {:?}", published.findings);
    };
    let (first, last) = (*first, *last);
    caret_at(&mut h, id, 0);
    assert_eq!(run(&mut h, COMMAND_EDITOR_NEXT_DIAGNOSTIC), Ok(()));
    assert_eq!(caret(&h, id), first, "next from the start");
    assert_eq!(run(&mut h, COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC), Ok(()));
    assert_eq!(caret(&h, id), last, "previous from the first mark wraps");
    assert_eq!(run(&mut h, COMMAND_EDITOR_NEXT_DIAGNOSTIC), Ok(()));
    assert_eq!(caret(&h, id), first, "next from the last mark wraps");
    assert_eq!(notices(&h), Vec::new());
    drop(h);
    scratch.finish();
}
