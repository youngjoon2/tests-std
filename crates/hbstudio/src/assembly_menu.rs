//! The title bar's menus. Every command row dispatches through the palette's registration.
use super::{Assembly, assist, author, commands, direct, stage5, test_file};
use gpui::{Context, WeakEntity, Window};
use hbs_shell::{CommandContext, RegistrationError, Registry};
use hbs_ui::{UiPhrase, editor::EditorAction};
use std::rc::Rc;

pub(super) const BENCH_PAGE: &str = "hbstudio.bench.page";
pub(super) const LEDGER_READ: &str = "hbstudio.bench.read_ledger";
pub(super) const OPEN_FILE: &str = "hbstudio.file.open";
pub(super) const UNDO: &str = "hbstudio.editor.undo";
pub(super) const REDO: &str = "hbstudio.editor.redo";
pub(super) const CUT: &str = "hbstudio.editor.cut";
pub(super) const COPY: &str = "hbstudio.editor.copy";
pub(super) const PASTE: &str = "hbstudio.editor.paste";
pub(super) const PALETTE: &str = "hbstudio.show.palette";
pub(super) const SIM: &str = "hbstudio.run.simulation_setup";
pub(super) const BENCH: &str = "hbstudio.run.bench_setup";
pub(super) const KEYS: &str = "hbstudio.help.shortcuts";
pub(super) const ABOUT: &str = "hbstudio.help.about";
/// `보기: 알림 목록` (package UXR-FLOW): the notice list.
pub(super) const NOTICES: &str = "hbstudio.view.notices";
/// `도움말: 설명서` (package UXR-FLOW): the manual of the app folder, as a document.
pub(super) const MANUAL: &str = "hbstudio.help.manual";
pub(super) const LEFT: &str = "hbstudio.area.left";
pub(super) const RIGHT: &str = "hbstudio.area.right";
pub(super) const BOTTOM: &str = "hbstudio.area.bottom";
pub(super) const AUX: &str = "hbstudio.area.auxiliary";
pub(super) const CENTER: &str = "hbstudio.area.center";
pub type MenuSection = (UiPhrase, &'static [(UiPhrase, MenuTarget)]);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuTarget {
    Command(&'static str),
    Recent,
    Exports,
}
pub const MENU: [MenuSection; 7] = [
    (
        UiPhrase::new("File", "파일"),
        &[
            (
                UiPhrase::new("New project…", "새 프로젝트…"),
                MenuTarget::Command(commands::newprj::COMMAND_NEW_PROJECT),
            ),
            (
                UiPhrase::new("New test", "새 테스트"),
                MenuTarget::Command(crate::commands_part4::COMMAND_NEW_TEST),
            ),
            (
                UiPhrase::new("New document…", "새 문서…"),
                MenuTarget::Command(crate::COMMAND_NEW_DOCUMENT),
            ),
            (
                UiPhrase::new("Open folder…", "폴더 열기…"),
                MenuTarget::Command(crate::COMMAND_OPEN_FOLDER),
            ),
            (
                UiPhrase::new("Open file…", "파일 열기…"),
                MenuTarget::Command(OPEN_FILE),
            ),
            (
                UiPhrase::new("Recent folders", "최근 폴더"),
                MenuTarget::Recent,
            ),
            (
                UiPhrase::new("Save", "저장"),
                MenuTarget::Command(hbs_shell::COMMAND_TAB_SAVE),
            ),
            (
                UiPhrase::new("Import test file…", "테스트 파일 가져오기…"),
                MenuTarget::Command(test_file::IMPORT),
            ),
            (
                UiPhrase::new("Export test file…", "테스트 파일 내보내기…"),
                MenuTarget::Command(test_file::EXPORT),
            ),
            (
                UiPhrase::new("Settings", "설정"),
                MenuTarget::Command(hbs_shell::SETTINGS_OPEN),
            ),
            (
                UiPhrase::new("Open settings file", "설정 파일 열기"),
                MenuTarget::Command(crate::COMMAND_OPEN_SETTINGS_FILE),
            ),
            (
                UiPhrase::new("Close tab", "탭 닫기"),
                MenuTarget::Command(hbs_shell::COMMAND_TAB_CLOSE),
            ),
            (
                UiPhrase::new("Quit", "종료"),
                MenuTarget::Command(crate::COMMAND_CLOSE_WINDOW),
            ),
        ],
    ),
    (
        UiPhrase::new("Edit", "편집"),
        &[
            (UiPhrase::new("Undo", "되돌리기"), MenuTarget::Command(UNDO)),
            (
                UiPhrase::new("Redo", "다시 하기"),
                MenuTarget::Command(REDO),
            ),
            (UiPhrase::new("Cut", "잘라내기"), MenuTarget::Command(CUT)),
            (UiPhrase::new("Copy", "복사"), MenuTarget::Command(COPY)),
            (
                UiPhrase::new("Paste", "붙여넣기"),
                MenuTarget::Command(PASTE),
            ),
            (
                UiPhrase::new("Find", "찾기"),
                MenuTarget::Command(crate::COMMAND_EDITOR_FIND),
            ),
            (
                UiPhrase::new("Replace", "바꾸기"),
                MenuTarget::Command(crate::COMMAND_EDITOR_REPLACE),
            ),
            (
                UiPhrase::new("Show completions", "완성 보이기"),
                MenuTarget::Command(crate::COMMAND_EDITOR_COMPLETIONS),
            ),
            (
                UiPhrase::new("Quick fix", "빠른 수정"),
                MenuTarget::Command(crate::COMMAND_EDITOR_QUICK_FIX),
            ),
            (
                UiPhrase::new("Format document", "문서 정리"),
                MenuTarget::Command(crate::COMMAND_FORMAT_DOCUMENT),
            ),
            (
                UiPhrase::new("Edit structure…", "구조 편집…"),
                MenuTarget::Command(author::COMMAND),
            ),
        ],
    ),
    (
        UiPhrase::new("View", "보기"),
        &[
            (
                UiPhrase::new("Command palette", "명령 팔레트"),
                MenuTarget::Command(PALETTE),
            ),
            (
                UiPhrase::new("Find file", "파일 찾기"),
                MenuTarget::Command(hbs_shell::FILE_FINDER),
            ),
            (
                // The palette's `View: Source text`: the tab's own source, `.hbt` or TOML (J102).
                UiPhrase::new("Source text", "원문"),
                MenuTarget::Command(crate::COMMAND_VIEW_SOURCE),
            ),
            (
                UiPhrase::new("CSV", "CSV"),
                MenuTarget::Command(test_file::SHOW_CSV),
            ),
            (
                UiPhrase::new("Steps", "단계"),
                MenuTarget::Command(crate::COMMAND_VIEW_STEPS),
            ),
            (
                UiPhrase::new("Diagram", "다이어그램"),
                MenuTarget::Command(crate::COMMAND_VIEW_DIAGRAM),
            ),
            (
                UiPhrase::new("Project", "프로젝트"),
                MenuTarget::Command(crate::COMMAND_SHOW_EXPLORER),
            ),
            (
                UiPhrase::new("Outline", "개요"),
                MenuTarget::Command(crate::COMMAND_SHOW_OUTLINE),
            ),
            (
                UiPhrase::new("Bench", "벤치"),
                MenuTarget::Command(crate::COMMAND_SHOW_BENCH),
            ),
            (
                UiPhrase::new("Command", "명령"),
                MenuTarget::Command(crate::COMMAND_SHOW_COMMAND),
            ),
            (
                UiPhrase::new("Problems", "문제"),
                MenuTarget::Command(hbs_shell::PROBLEMS_SHOW),
            ),
            (
                UiPhrase::new("Run and debug", "실행·디버그"),
                MenuTarget::Command(crate::COMMAND_SHOW_RUN),
            ),
            (
                UiPhrase::new("Results", "결과"),
                MenuTarget::Command(crate::COMMAND_SHOW_RESULTS),
            ),
            (
                UiPhrase::new("Monitor", "모니터"),
                MenuTarget::Command(stage5::MONITOR),
            ),
            (
                UiPhrase::new("Conversation", "대화"),
                MenuTarget::Command(assist::CONVERSATION),
            ),
            (
                UiPhrase::new("Next diagnostic", "다음 진단"),
                MenuTarget::Command(crate::COMMAND_EDITOR_NEXT_DIAGNOSTIC),
            ),
            (
                UiPhrase::new("Previous diagnostic", "이전 진단"),
                MenuTarget::Command(crate::COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC),
            ),
            (
                UiPhrase::new("Zoom In", "확대"),
                MenuTarget::Command(hbs_shell::ZOOM_IN),
            ),
            (
                UiPhrase::new("Zoom Out", "축소"),
                MenuTarget::Command(hbs_shell::ZOOM_OUT),
            ),
            (
                UiPhrase::new("Reset Zoom", "원래 크기"),
                MenuTarget::Command(hbs_shell::RESET_ZOOM),
            ),
        ],
    ),
    (
        UiPhrase::new("Run", "실행"),
        &[
            (
                UiPhrase::new("Run without debugging", "디버그 없이 실행"),
                MenuTarget::Command(direct::RUN_WITHOUT_DEBUGGING),
            ),
            (
                UiPhrase::new("Run test at cursor", "커서의 테스트 실행"),
                MenuTarget::Command(direct::RUN_TEST_AT_CURSOR),
            ),
            (
                UiPhrase::new("Start run…", "실행 시작…"),
                MenuTarget::Command(hbs_shell::RUN_START),
            ),
            (
                UiPhrase::new("Start simulation run…", "시뮬레이션 실행 시작…"),
                MenuTarget::Command(SIM),
            ),
            (
                UiPhrase::new("Start bench run…", "벤치 실행 시작…"),
                MenuTarget::Command(BENCH),
            ),
            (
                UiPhrase::new("Rerun last", "마지막 실행 다시"),
                MenuTarget::Command(hbs_shell::RUN_RERUN),
            ),
            (
                UiPhrase::new("Rerun failed tests", "실패한 것만 다시 실행"),
                MenuTarget::Command(super::rerun_failed::RERUN_FAILED),
            ),
            (
                UiPhrase::new("Stop", "정지"),
                MenuTarget::Command(hbs_shell::RUN_STOP),
            ),
            (
                UiPhrase::new("Show results", "결과 보기"),
                MenuTarget::Command(crate::COMMAND_SHOW_RESULTS),
            ),
            (
                UiPhrase::new("Next failure", "다음 실패"),
                MenuTarget::Command(commands::wave3::COMMAND_RESULTS_NEXT_FAILURE),
            ),
            (
                UiPhrase::new("Previous failure", "이전 실패"),
                MenuTarget::Command(commands::wave3::COMMAND_RESULTS_PREVIOUS_FAILURE),
            ),
            (
                UiPhrase::new("Export record", "기록 내보내기"),
                MenuTarget::Exports,
            ),
        ],
    ),
    (
        UiPhrase::new("Debug", "디버그"),
        &[
            (
                UiPhrase::new("Start debugging", "디버그 시작"),
                MenuTarget::Command(direct::DEBUG_START),
            ),
            (
                UiPhrase::new("Debug test at cursor", "커서의 테스트 디버그"),
                MenuTarget::Command(direct::DEBUG_TEST_AT_CURSOR),
            ),
            (
                UiPhrase::new("Plan replay", "계획 재생"),
                MenuTarget::Command(direct::PLAN_REPLAY),
            ),
            (
                UiPhrase::new("Continue", "계속"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[0].1),
            ),
            (
                UiPhrase::new("Pause", "일시 정지"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[1].1),
            ),
            (
                UiPhrase::new("Step Over", "Step Over"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[3].1),
            ),
            (
                UiPhrase::new("Step In", "Step In"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[4].1),
            ),
            (
                UiPhrase::new("Step Out", "Step Out"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[5].1),
            ),
            (
                UiPhrase::new("Toggle breakpoint", "중단점 켜고 끄기"),
                MenuTarget::Command(hbs_shell::DEBUG_COMMANDS[2].1),
            ),
            (
                UiPhrase::new("Breakpoint list", "중단점 목록"),
                MenuTarget::Command(commands::brk::COMMAND_BREAKPOINTS_SHOW),
            ),
        ],
    ),
    (
        UiPhrase::new("Bench", "벤치"),
        &[
            (
                UiPhrase::new("Bench setup…", "벤치 설정…"),
                MenuTarget::Command(crate::COMMAND_BENCH_SETUP),
            ),
            (
                UiPhrase::new("Add device…", "장비 더하기…"),
                MenuTarget::Command(super::w3h::ADD_DEVICE),
            ),
            (
                UiPhrase::new("Choose bench file…", "벤치 파일 고르기…"),
                MenuTarget::Command(crate::COMMAND_PICK_BENCH),
            ),
            (
                UiPhrase::new("Bench page", "벤치 쪽"),
                MenuTarget::Command(BENCH_PAGE),
            ),
            (
                UiPhrase::new("Choose DUT profile…", "DUT 프로필 고르기…"),
                MenuTarget::Command(crate::COMMAND_PICK_DUT),
            ),
            (
                UiPhrase::new("Discover", "탐색"),
                MenuTarget::Command(crate::COMMAND_BENCH_DISCOVER),
            ),
            (
                UiPhrase::new("Run preflight", "사전 점검 시작"),
                MenuTarget::Command(crate::COMMAND_BENCH_PREFLIGHT),
            ),
            (
                UiPhrase::new("Connect", "연결"),
                MenuTarget::Command(crate::COMMAND_BENCH_CONNECT),
            ),
            (
                UiPhrase::new("Close connection", "연결 닫기"),
                MenuTarget::Command(crate::COMMAND_BENCH_CLOSE),
            ),
            (
                UiPhrase::new("Arm…", "무장…"),
                MenuTarget::Command(crate::COMMAND_BENCH_ARM),
            ),
            (
                UiPhrase::new("Make safe", "안전 상태로"),
                MenuTarget::Command(crate::COMMAND_BENCH_SAFE),
            ),
            (
                UiPhrase::new("Open monitor", "모니터 열기"),
                MenuTarget::Command(stage5::MONITOR),
            ),
            (
                UiPhrase::new("Pack manager", "팩 관리자"),
                MenuTarget::Command(stage5::PACKS),
            ),
            (
                UiPhrase::new("Keep armed", "무장 유지"),
                MenuTarget::Command(crate::COMMAND_BENCH_KEEP),
            ),
            (
                UiPhrase::new("Unattended permit", "무인 실행 허가"),
                MenuTarget::Command(crate::COMMAND_BENCH_PERMIT),
            ),
            (
                UiPhrase::new("Unattended permits", "무인 실행 허가 목록"),
                MenuTarget::Command(super::w3i::PERMITS),
            ),
            (
                UiPhrase::new("Reread energization ledger", "통전 기록부 다시 읽기"),
                MenuTarget::Command(LEDGER_READ),
            ),
        ],
    ),
    (
        UiPhrase::new("Help", "도움말"),
        &[
            (
                UiPhrase::new("Manual", "설명서"),
                MenuTarget::Command(MANUAL),
            ),
            (
                UiPhrase::new("Keyboard shortcuts", "키 목록"),
                MenuTarget::Command(KEYS),
            ),
            (
                UiPhrase::new("About hbstudio", "hbstudio 정보"),
                MenuTarget::Command(ABOUT),
            ),
        ],
    ),
];
pub(super) const RUN_SETUPS: [(&str, UiPhrase); 2] = [
    (
        SIM,
        UiPhrase::new("Run: Start simulation run", "실행: 시뮬레이션 실행 시작"),
    ),
    (
        BENCH,
        UiPhrase::new("Run: Start bench run", "실행: 벤치 실행 시작"),
    ),
];

pub fn added_commands() -> impl Iterator<Item = (&'static str, UiPhrase)> {
    [
        (hbs_shell::ZOOM_IN, UiPhrase::new("Zoom In", "확대")),
        (hbs_shell::ZOOM_OUT, UiPhrase::new("Zoom Out", "축소")),
        (
            hbs_shell::RESET_ZOOM,
            UiPhrase::new("Reset Zoom", "원래 크기"),
        ),
        (
            BENCH_PAGE,
            UiPhrase::new("Bench: Bench page", "벤치: 벤치 쪽"),
        ),
        (
            LEDGER_READ,
            UiPhrase::new(
                "Bench: Reread energization ledger",
                "벤치: 통전 기록부 다시 읽기",
            ),
        ),
        (
            OPEN_FILE,
            UiPhrase::new("File: Open file", "파일: 파일 열기"),
        ),
        (test_file::SHOW_CSV, UiPhrase::new("View: CSV", "보기: CSV")),
        (UNDO, UiPhrase::new("Edit: Undo", "편집: 되돌리기")),
        (REDO, UiPhrase::new("Edit: Redo", "편집: 다시 하기")),
        (CUT, UiPhrase::new("Edit: Cut", "편집: 잘라내기")),
        (COPY, UiPhrase::new("Edit: Copy", "편집: 복사")),
        (PASTE, UiPhrase::new("Edit: Paste", "편집: 붙여넣기")),
        (
            PALETTE,
            UiPhrase::new("View: Command palette", "보기: 명령 팔레트"),
        ),
        (NOTICES, UiPhrase::new("View: Notices", "보기: 알림 목록")),
        (MANUAL, UiPhrase::new("Help: Manual", "도움말: 설명서")),
        (
            KEYS,
            UiPhrase::new("Help: Keyboard shortcuts", "도움말: 키 목록"),
        ),
        (
            ABOUT,
            UiPhrase::new("Help: About hbstudio", "도움말: hbstudio 정보"),
        ),
        (
            LEFT,
            UiPhrase::new("View: Toggle left area", "보기: 왼쪽 영역 열고 닫기"),
        ),
        (
            RIGHT,
            UiPhrase::new("View: Toggle right area", "보기: 오른쪽 영역 열고 닫기"),
        ),
        (
            BOTTOM,
            UiPhrase::new("View: Toggle bottom area", "보기: 아래 영역 열고 닫기"),
        ),
        (
            AUX,
            UiPhrase::new("View: Toggle auxiliary area", "보기: 보조 영역 열고 닫기"),
        ),
        (
            CENTER,
            UiPhrase::new("View: Toggle center area", "보기: 가운데 영역 열고 닫기"),
        ),
    ]
    .into_iter()
}

pub(super) fn edit(id: &str) -> Option<(&'static str, EditorAction)> {
    [
        (UNDO, EditorAction::Undo),
        (REDO, EditorAction::Redo),
        (CUT, EditorAction::Cut),
        (COPY, EditorAction::Copy),
        (PASTE, EditorAction::Paste),
    ]
    .into_iter()
    .find(|(key, _)| *key == id)
}

const EXPORTS: [(UiPhrase, &str); 3] = [
    (
        UiPhrase::new("CSV", "CSV"),
        commands::wave3::COMMAND_RESULTS_EXPORT_CSV,
    ),
    (
        UiPhrase::new("JUnit XML", "JUnit XML"),
        commands::wave3::COMMAND_RESULTS_EXPORT_JUNIT,
    ),
    (
        UiPhrase::new("Line CSV", "줄 단위 CSV"),
        stage5::RESULTS_EXPORT_LINES,
    ),
];

/// The final item of each section in the confirmed menus.
fn ends_section(target: MenuTarget) -> bool {
    match target {
        MenuTarget::Recent => true,
        MenuTarget::Exports => false,
        MenuTarget::Command(id) => {
            matches!(
                id,
                crate::COMMAND_NEW_DOCUMENT
                    | test_file::EXPORT
                    | crate::COMMAND_OPEN_SETTINGS_FILE
                    | REDO
                    | PASTE
                    | crate::COMMAND_EDITOR_REPLACE
                    | hbs_shell::FILE_FINDER
                    | crate::COMMAND_VIEW_DIAGRAM
                    | crate::COMMAND_SHOW_COMMAND
                    | assist::CONVERSATION
                    | crate::COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC
                    | hbs_shell::RUN_STOP
                    | crate::COMMAND_PICK_DUT
                    | crate::COMMAND_BENCH_ARM
                    | direct::PLAN_REPLAY
            ) || id == hbs_shell::DEBUG_COMMANDS[5].1
        }
    }
}

pub(super) fn register(
    registry: &mut Registry,
    assembly: &WeakEntity<Assembly>,
    parts: &Rc<super::register::WindowParts>,
) -> Result<(), RegistrationError> {
    let add = |registry: &mut Registry, label: UiPhrase, id: &'static str| {
        let root = assembly.clone();
        registry.add_command_menu(label.english, label.korean, id, move |w, cx| {
            let _ = root.update(cx, |a, cx| {
                a.run_menu(label.english, label.korean, id, w, cx)
            });
        })
    };
    for (title, items) in MENU {
        registry.begin_menu_group(title);
        for &(label, target) in items {
            match target {
                MenuTarget::Command(id) => add(registry, label, id)?,
                MenuTarget::Exports => registry.add_submenu(label, |registry| {
                    for (label, id) in EXPORTS {
                        add(registry, label, id)?;
                    }
                    Ok(())
                })?,
                MenuTarget::Recent => {
                    let parts = parts.clone();
                    let root = assembly.clone();
                    registry.add_choice_menu(
                        label,
                        crate::COMMAND_OPEN_RECENT,
                        move || parts.recent_paths.borrow().clone(),
                        move |i, _, cx| {
                            let _ = root.update(cx, |a, cx| a.open_recent(i, cx));
                        },
                    );
                }
            }
            if ends_section(target) {
                registry.end_menu_section();
            }
        }
    }
    Ok(())
}

pub(super) fn region_of(id: &str) -> Option<hbs_shell::Region> {
    use hbs_shell::Region;
    Some(match id {
        LEFT => Region::Left,
        RIGHT => Region::Right,
        BOTTOM => Region::Bottom,
        AUX => Region::Auxiliary,
        CENTER => Region::Center,
        _ => return None,
    })
}

pub(super) fn zoom_change(id: &str) -> Option<hbs_workspace::FontZoom> {
    use hbs_workspace::FontZoom;
    Some(match id {
        hbs_shell::ZOOM_IN => FontZoom::In,
        hbs_shell::ZOOM_OUT => FontZoom::Out,
        hbs_shell::RESET_ZOOM => FontZoom::Reset,
        _ => return None,
    })
}

pub(super) fn zoom_reason(error: &hbs_workspace::SettingsError) -> UiPhrase {
    use hbs_workspace::SettingsError as E;
    match error {
        E::ZoomReadPending | E::NotRead => {
            UiPhrase::new("settings are being read", "설정을 읽는 중")
        }
        E::ReadOnly => UiPhrase::new("the settings file is read-only", "설정 파일이 읽기 전용임"),
        E::ChangedOnDisk => UiPhrase::new(
            "settings changed on disk. Reload settings",
            "디스크의 설정이 바뀜. 설정 다시 읽기 필요",
        ),
        E::InvalidAppearance => UiPhrase::new(
            "correct the invalid appearance setting",
            "잘못된 모양 설정 수정 필요",
        ),
        E::WriteFailed => UiPhrase::new(
            "the settings file could not be written",
            "설정 파일 쓰기 실패",
        ),
        E::Invalid(hbs_workspace::SettingFault::OutOfRange { .. }) => UiPhrase::new(
            "both font sizes must be between 12 and 24 px",
            "두 글꼴 크기는 12~24px 범위여야 함",
        ),
        _ => UiPhrase::new("cannot use the settings file", "설정 파일을 사용할 수 없음"),
    }
}

impl Assembly {
    pub(super) fn apply_zoom(&mut self, change: hbs_workspace::FontZoom, cx: &mut Context<Self>) {
        if let Err(error) = self.models.settings.update(cx, |s, cx| s.zoom(change, cx)) {
            let reason = zoom_reason(&error);
            self.translated_notice(
                crate::NoticeLevel::Warning,
                move |lang| reason.text(lang).to_owned(),
                cx,
            );
        }
    }

    pub(super) fn menu_command(
        &mut self,
        id: &str,
        ctx: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(change) = zoom_change(id) {
            self.apply_zoom(change, cx);
            return true;
        }
        if let Some((id, edit)) = edit(id) {
            self.editor_action(ctx, id, edit, window, cx);
            return true;
        }
        if let Some(region) = region_of(id) {
            if let Some(shell) = self.shell.clone() {
                shell.update(cx, |s, cx| {
                    let open = s.state().regions[region.index()].open;
                    s.set_open(region, !open, window, cx);
                });
            }
            return true;
        }
        match id {
            OPEN_FILE => {
                if !self.before_path(super::bench::PathPurpose::OpenFile, cx) {
                    self.system_open_file(cx)
                }
            }
            PALETTE => {
                if let Some(shell) = self.shell.clone()
                    && let Err(e) = shell.update(cx, |s, cx| s.toggle_palette(window, cx))
                {
                    self.error_notice(crate::NoticeLevel::Warning, &e, cx);
                }
            }
            SIM | BENCH => {
                self.open_run_settings(ctx.active_tab.as_ref(), window, cx);
                if let Some((view, _)) = &self.runtime.dialog {
                    let target = if id == SIM {
                        hbs_workspace::Target::Simulation
                    } else {
                        hbs_workspace::Target::Bench
                    };
                    if let Err(e) = view.update(cx, |v, cx| v.select_target(target, cx)) {
                        self.error_notice(crate::NoticeLevel::Warning, &e, cx);
                    }
                }
            }
            LEDGER_READ => self.refresh_bench_ledger(cx),
            ABOUT | KEYS => self.show_help(id, window, cx),
            NOTICES => self.open_notice_list(cx),
            MANUAL => {
                if let Ok(path) = self.models.manual.clone() {
                    self.open_document(&path, hbs_workspace::NavTarget::Start, cx);
                }
            }
            _ => return false,
        }
        true
    }
}
