# 접점 49: 조립 (`hbstudio`)

계약 49(첫 실행 가능한 앱)의 세 크레이트 가운데 조립과 실행 파일의 설명 문서다. 나머지 둘은 `hbs_view_explorer.md`와 `hbs_view_settings.md`에 있다. 구현과 시험은 `crates/hbstudio/`에 있다.

- 크레이트: `hbstudio`. 실행 파일 계층이고 창을 연다(`tools/policy/layers.json`: `layer: exe`, `gpui: all`, 의존은 `@pure_data`, `@model`, `@ui`). `[lib]`(시험이 돌리는 조립)과 `[[bin]] hbstudio`(그것을 띄우는 실행 파일)가 있다. 일반 의존은 `gpui`, `gpui_platform`과 `hbs_*` 스물다섯이다: 모델 넷(`hbs_workspace`, `hbs_assist`, `hbs_station`, `hbs_runs`), 키트와 셸(`hbs_ui`, `hbs_shell`), 뷰 열여섯(`hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_view_run`, `hbs_view_results`, `hbs_view_bench`, `hbs_view_packs`, `hbs_view_monitor`, `hbs_view_dut`, `hbs_view_welcome`, `hbs_view_conversation`, `hbs_view_review`), 순수 크레이트 셋(`hbs_text`, `hbs_schema`, `hbs_plan`). 시험에서만 `gpui`의 `test-support`, 열두 크레이트의 `fixtures`(`hbs_workspace`, `hbs_shell`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbs_view_packs`), `hbs_testkit`을 쓴다. 자기 `fixtures` 기능이 있다(49.16). 예제 `studio_measure`(`examples/studio_measure/main.rs`)가 있다. 외부 크레이트는 `gpui`와 `gpui_platform`, 그리고 Windows 대상 의존 둘(`windows`의 `Win32_Foundation`과 `Win32_Graphics_Dwm`, `raw-window-handle`. 창의 바깥 모서리, 「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」)이다.
- 하는 일: 만드는 차례, 등록(패널, 상태 표시줄 항목, 명령, 메뉴), 모델의 사건을 셸의 호출이나 뷰의 메서드로 옮기는 구독, 상태 표시줄 항목 셋. 탭과 문서를 잇고, 저장과 닫기와 창 닫기의 차례를 지키고, 알림을 보이고, 세션을 되살린다.
- 하지 않는 일: 규칙을 두지 않는다(계획 G-9). 무엇이 저장 안 됨인지(작업공간), 찾기의 순위(셸), 누르면 무엇이 열리는지(탐색), 어느 파일이 찾기에 드는지(작업공간)는 그 주인의 것이고 거기서 시험한다. 예외는 하나다: 메시지 항목의 알림 기록(`NoticeLog`, 49.8). 파일의 내용을 직접 읽거나 쓰지 않는다(작업공간과 `hbs_runs`가 한다). 프로세스를 띄우지 않는다. 명령줄과 환경 변수를 읽지 않는다(ST-4). 예외로 AI 조작과 그 새 파일 제안은 경로에 무엇이 있는지를 파일 시스템에 직접 묻는다. 내용은 읽지 않는다(「AI 조작의 조립」, 계약 59의 4.4절).
  - `std::fs::symlink_metadata`: 덮어쓰지 않기 위해, 대상 자리에 무엇이 있으면 거절한다. 새 파일 제안의 분석(`assembly_assist_review.rs`의 `assess_new`, 배경 실행기)이다. 그 물음이 "없음" 밖의 오류로 끝나면 대상 자리를 알 수 없어 분석은 없다(`ReviewRefusal::NoAnalysis`): 그 까닭은 AI 조작의 경로 검사와 같은 글 `경로를 확인하지 못함 {대상}: {까닭}`이고(`operate::not_checked`, `ux.md` 3의 「새 파일 제안의 검토」), `{까닭}`은 운영체제의 글, 시스템이 준 오류가 아니면 `시스템의 글 없음`이다. Rust `ErrorKind`의 철자(`PermissionDenied` 같은 것)를 싣지 않는다(판정 J85, 꾸러미 BB3-FIX-TAIL. 앞 판은 `경로를 확인하지 못함 · {대상} · {ErrorKind의 Debug}`였다). `new_test`, `import_test`, `export_test`, `export_record`는 배경 실행기의 경로 검사가 확인한 대상의 존재 여부(`HeldPath::existing`)를 쓴다: 앞쪽 실행기에서 파일 시스템을 부르지 않는다(꾸러미 BB3-FIX-OP, 리뷰 BB3-UI F11). `open_folder`의 `폴더 없음`도 경로 검사가 본 것(`Checked::folders`)이다.
  - `Path::is_dir`: `open_folder`의 폴더가 있는지 본다(`argument_state`, `assembly_operate.rs`).
  - `hbs_workspace::HeldPath::is_file`: 실행할 파일이 있는지 본다(`run_file_state`가 부르는 `Checked::require_run_file`, `assembly_operate_paths.rs`). 이름으로 다시 묻지 않고, 경로 검사가 연 핸들이 열 때 일반 파일이었는지를 본다. 바로잡음(꾸러미 FU3-UI): 꾸러미 BB2-FIX-FN(main `9965fd4b`) 뒤로 이 판정은 `Path::is_file`이 아니었다.
  - `std::fs::canonicalize`: 조작이 준 경로를 OS가 푼 최종 경로로 견준다(4.4절, `assembly_operate_paths.rs`, 배경 실행기).
- 상태: 꾸러미 S2-CGc1(계약 49의 행 c1)이 1부의 표면, 표, 문구와 문구 함수, 상태 줄의 함수, 알림 기록, fixture, 시험 틀, 확인할 것 1과 3을 썼다. 꾸러미 S2-G7이 1부의 본문을 쓰고 단계 표지를 지웠다(49.17). 1부의 표면은 모두 동작한다. S2-G7이 정한 읽기는 49.19 끝에 있다. 2부(개요 패널, 편집기 명령 넷, 레지스트리와 분석)는 행 c2(S2-CGc2)가 표면을 썼고(49.20~49.28) 꾸러미 S2-G10이 본문을 썼다. S2-G10이 더한 접근자 하나와 정한 읽기는 49.29에 있다. 이 크레이트에는 단계 표지가 없다.
- 표기. **[출발점]**은 계획이 "[ours]"로 적은 값이거나 이 계약이 정한 값이다: 설계, `ux.md`, 참고서가 정하지 않았다. Zed의 사실이 아니고 소유자 화면 확인표 1차에 오른다(`ux.md` 12절). "계획"은 꾸러미 S2-CG의 `plan.md`이고 "결정"은 그 `decisions.md`다. "참고서 §N"은 `zed-reference.md`의 절이다.

## 49.1 근거와 구현의 자리

| 이 문서의 내용 | 온 곳 |
|---|---|
| 조립의 의무 열다섯(시작, 탭, 저장 안 됨, 저장, 닫기, 창 닫기와 끝내는 차례, 상태 항목, 모양, 세션, 명령, 메뉴, 경로 창, 제목, 파일 찾기 목록, 둘째 창) | 계획 7.4절(이 문서가 그 계약의 글이다), `hbs_shell.md` 46.10, 48.6, 48.14 |
| 상태 표시줄 항목 셋, 그 자리, 앱 메뉴 | `ux.md` 1절, 계획 OD-24, OD-26 |
| 창을 닫을 때, 새 문서와 경로 창, 열린 탭의 저장과 복원 | `ux.md` 2.1.1절, 계획 OD-12, OD-18, OD-19, OD-20, OD-21 |
| 파일 찾기의 명령과 그 이유 | `ux.md` 2.1.2절, `hbs_shell.md` 48.5 |
| 디스크에서 바뀐 파일의 물음 | `ux.md` 4.7절, 계획 7.4, OD-13 |
| 상태 낱말, 메시지, `쓸 수 없음(이유)`, `이 버전이 모르는 값` | `ux.md` 3절, `quality-rules.md` FB-2, FB-5, ER-1, ER-2, ER-4, ER-6 |
| 설정 창, 설정 파일의 두 쓰는 쪽 | `ux.md` 11절, 계획 OD-17, OD-38, `hbs_view_settings.md` |
| 작업공간의 서비스와 그 실패 값(`Display`가 없다) | `hbs_workspace.md` 27.2~27.9절 |
| 탐색, 원문 뷰, 설정 창의 표면과 호출자의 의무 | `hbs_view_explorer.md` 49.10, `hbs_view_source.md` 5절, `hbs_view_settings.md` 49.10 |
| fixture와 시험 틀, 단계 표지를 보는 시험의 자리 | 계획 8절, G-15, G-16, 결정 9절 |
| 확인할 것 1과 3 | 계획 9절 |

| 무엇 | 소스(`crates/hbstudio/src/`) | 시험(`tests/hbstudio.rs`의 모듈) |
|---|---|---|
| 들어오는 것 | `inputs.rs` | `surface/inputs.rs` |
| 조립, 모델, 사건, 시작의 오류 | `assembly.rs`와 그 자식 모듈 열일곱(`#[path]`로 들인다). S2-G7이 둔 여섯: `assembly_register.rs`(창까지 쥐는 등록), `assembly_window.rs`(주 창, 세션, 설정 창, 모양), `assembly_tabs.rs`(문서와 탭, 저장, 디스크에서 바뀐 파일), `assembly_quit.rs`(창 닫기와 끝내는 차례), `assembly_finder.rs`(파일 찾기의 목록), `assembly_commands.rs`(명령과 메뉴가 하는 일). 뒤에 더한 열하나: `assembly_assist.rs`(대화와 검토, 그 자식 `assembly_assist_review.rs`), `assembly_author.rs`(구조 편집), `assembly_bench.rs`(벤치), `assembly_live_line.rs`(멈춘 위치와 계획 재생의 자리), `assembly_nav_line.rs`(기록에서 원문 줄로), `assembly_operate.rs`(AI 조작, 그 자식 `assembly_operate_act.rs`, `assembly_operate_check.rs`, `assembly_operate_look.rs`, `assembly_operate_paths.rs`, `assembly_operate_run.rs`), `assembly_run.rs`(실행 쪽, 49.33), `assembly_selection.rs`(DUT·벤치·대상의 고름), `assembly_stage5.rs`(5단계의 명령과 패널), `assembly_test_file.rs`(테스트 파일의 명령), `assembly_welcome.rs`(환영 쪽). `assembly_commands.rs`는 자식으로 `commands_wave3.rs`, `commands_brk.rs`, `commands_prj.rs`, `assembly_problems.rs`를 들인다. 파일마다 하는 일은 [코드 지도](../architecture/code-map/app.md#hbstudio)에 있다 | `start`, `finder`(S2-G7), `scenario`(S2-G10), 그 밖은 49.16 |
| 명령, 메뉴, 이유 | `commands.rs` | `fixture`, `start/commands.rs` |
| 2부의 명령 넷(행 c2) | `commands_part2.rs` | `fixture/part2.rs`, `scenario`(S2-G10) |
| 3부의 명령, 하위 보기와 패널의 id(49.31) | `commands_part3.rs` | `fixture/part3.rs`, `stage3` |
| 4부의 실행 명령, 패널과 대화 상자의 id(49.33), 물결 2의 명령(`COMMANDS_WAVE2`, 「꾸러미 FX-UI1b (물결 2)」의 4, 49.11.1) | `commands_part4.rs` | `fixture/part4.rs`, `fx_ui1b/palette.rs`, `fx_ui2d/palette.rs`, 등록한 명령의 수는 `scenario/commands.rs` |
| 상태 항목의 id, 낱말, 줄 | `status.rs` | `surface/status.rs`, `fixture` |
| 상태 항목의 `Render` 엔티티 | `items.rs`(S2-G7) | `start/status.rs` |
| 알림 기록 | `notices.rs` | `surface/notices.rs` |
| 물음의 문구, 실패의 낱말 | `text.rs` | `surface/text.rs`, `fixture` |
| 실행 파일 | `main.rs` | 없음(빌드만 한다, 49.15) |
| 창을 여는 한 곳과 창의 바깥 모서리(ADR 0049) | `app_window.rs` | `win_corner`과 `app_window.rs`의 단위 시험(「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」) |
| fixture | `fixtures/part1.rs`, `fixtures/part2.rs`(행 c2), `fixtures/part3.rs`(49.31의 손 사본, 거절되는 빠른 수정의 이음), `fixtures/part4.rs`(49.33과 설계 14장 예제의 손 사본), `fixtures/english.rs`(1~4부 명령 제목, 메뉴, 물음의 답의 영어, S7-LANG2) | `fixture`. `part3`은 `stage3`, `scenario`도, `part4`는 `run`, `scenario`, `fx_brk`, `fx_live`, `fx_replay`, `fx_simmon`, `fx_ui3`도 읽는다 |
| 시험 틀 | | `support`(그 시험은 `support/tests.rs`) |

## 49.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `AppFolders`, `FolderError`, `Documents`, `Project`, `ProjectError`, `WorkspaceContext`, `Navigator`, `NavTarget`, `Settings`, `UiStateStore`, `DocumentId`, `DocumentSnapshot`, `SettingsSnapshot`과 실패 값들은 `hbs_workspace`의 것이다. `Shell`, `TabId`, `RegistrationError`, `ShellError`는 `hbs_shell`, `Icon`, `StatusTone`, `ModalSpec`, `ModalError`는 `hbs_ui`의 것이다. 뒤에 더한 접근자의 타입은 이렇다: `Station`, `EnginePlace`는 `hbs_station`, `Runs`는 `hbs_runs`, `Assist`는 `hbs_assist`, `StepsView`는 `hbs_view_steps`, `DiagramView`는 `hbs_view_diagram`, `CommandView`와 `AuthorDialog`는 `hbs_view_command`, `ProblemsView`는 `hbs_view_problems`, `RunPanel`과 `RunSettingsView`는 `hbs_view_run`, `ResultsView`는 `hbs_view_results`, `BenchPanel`은 `hbs_view_bench`, `WelcomeView`는 `hbs_view_welcome`, `MonitorPanel`은 `hbs_view_monitor`, `PacksPanel`은 `hbs_view_packs`, `ConversationPanel`은 `hbs_view_conversation`, `ReviewPanel`은 `hbs_view_review`의 것이다.

```rust
// 들어오는 것(inputs.rs)
pub struct AppInputs { /* 비공개 */ }
impl AppInputs {
    pub fn new(folders: Result<AppFolders, FolderError>) -> AppInputs;
    pub fn folders(&self) -> &Result<AppFolders, FolderError>;
    // 행 c2: pub fn with_pack_places(self, places: PackPlaceInputs) -> AppInputs;  pub fn pack_places(&self) -> Option<&PackPlaceInputs>;  (49.20)
    // 4부: pub fn with_engine(self, place: EnginePlace) -> Self;  pub fn engine(&self) -> Option<&EnginePlace>;  (49.33)
    // 6단계: pub fn conversation_places(&self) -> Result<ConversationPlaces, ConversationPlaceError>;  (「6단계 조립 (계약 49)」, 「AI 조작의 조립」)
}
pub struct ConversationPlaces { pub knowledge_executable: PathBuf, pub operate_executable: PathBuf, pub conversations: PathBuf }
pub enum ConversationPlaceError { UnknownInstallation, AppFolders(FolderError), RelativeLocalFolder(PathBuf) }
pub use hbs_station::EnginePlace;

// 조립(assembly.rs)
pub enum StartError { Fonts(hbs_ui::FontInstallError), Keymap(SharedString), Registration(RegistrationError), Window(SharedString) }   // 글은 message_in(언어)(S7-LANG4)
impl StartError { pub fn message_in(&self, lang: UiLanguage) -> String; }   // 실행 파일은 설정을 읽기 전이므로 영어로 쓴다(S7-LANG2)
pub enum AssemblyEvent { WindowFailed(StartError), Quit }
pub struct Models { /* 비공개 */ }                                // Clone
impl Models {
    pub fn documents(&self) -> &Entity<Documents>;  pub fn project(&self) -> &Entity<Project>;
    pub fn context(&self) -> &Entity<WorkspaceContext>;  pub fn navigator(&self) -> &Entity<Navigator>;
    pub fn settings(&self) -> &Entity<Settings>;  pub fn ui_state(&self) -> &Entity<UiStateStore>;
    // 행 c2: registries(), analysis() -> Option<&Entity<…>>  (49.20)
    // 4부: pub fn station(&self) -> Option<&Entity<Station>>;  pub fn runs(&self) -> Option<&Entity<Runs>>;  (49.33. 지금은 늘 Some)
    // 6단계: pub fn assist(&self) -> &Entity<Assist>;
}
pub struct Assembly { /* 비공개 */ }                              // EventEmitter<AssemblyEvent>
impl Assembly {
    pub fn start(inputs: AppInputs, cx: &mut App) -> Result<Entity<Assembly>, StartError>;
    pub fn models(&self) -> &Models;
    pub fn shell(&self) -> Option<Entity<Shell>>;
    pub fn main_window(&self) -> Option<AnyWindowHandle>;
    pub fn explorer(&self) -> Option<Entity<ExplorerView>>;
    // S2-G10: pub fn outline(&self) -> Option<Entity<OutlineView>>;  (49.29의 읽기 1)
    pub fn settings_window(&self) -> Option<AnyWindowHandle>;
    pub fn settings_view(&self) -> Option<Entity<SettingsView>>;
    pub fn tab_of(&self, id: DocumentId) -> Option<TabId>;
    pub fn source_view(&self, tab: &TabId) -> Option<Entity<SourceView>>;
    pub fn status(&self) -> StatusFrame;
    pub fn notices(&self) -> &NoticeLog;
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError>;
    pub fn open_document(&mut self, path: &Path, target: NavTarget, cx: &mut Context<Self>);
    // 그 뒤의 접근자. 패널은 주 창의 공장이 만든 뒤에 Some이다(WindowParts, assembly_register.rs).
    // 3부(49.31): pub fn steps_view(&self, tab: &TabId) -> Option<Entity<StepsView>>;  pub fn diagram_view(&self, tab: &TabId) -> Option<Entity<DiagramView>>;
    //     pub fn command_view(&self) -> Option<Entity<CommandView>>;  pub fn problems_view(&self) -> Option<Entity<ProblemsView>>;
    // 4부(49.33): pub fn run_panel(&self) -> Option<Entity<RunPanel>>;  pub fn results_view(&self) -> Option<Entity<ResultsView>>;
    //     pub fn run_settings(&self) -> Option<Entity<RunSettingsView>>;   // 열린 실행 설정 대화 상자
    //     pub fn bench_panel(&self) -> Option<Entity<BenchPanel>>;  pub fn welcome_view(&self) -> Option<Entity<WelcomeView>>;   // 4단계
    // 5단계: pub fn monitor_panel(&self) -> Option<Entity<MonitorPanel>>;  pub fn packs_panel(&self) -> Option<Entity<PacksPanel>>;
    // 6단계: pub fn conversation_panel(&self) -> Option<Entity<ConversationPanel>>;  pub fn review_panel(&self) -> Option<Entity<ReviewPanel>>;
    //     pub fn author_dialog(&self) -> Option<Entity<AuthorDialog>>;   // 열린 구조 편집 대화 상자
}

// 명령과 메뉴(commands.rs). id는 49.11의 표
pub const COMMAND_OPEN_FOLDER, COMMAND_RESCAN, COMMAND_NEW_DOCUMENT, COMMAND_OPEN_SETTINGS_FILE,
    COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE, COMMAND_CLOSE_WINDOW: &str;
pub const COMMANDS: [(&str /* id */, UiPhrase /* 두 언어의 제목 */); 9];
pub const MENU: [(UiPhrase /* 두 언어의 이름 */, &str /* 돌리는 명령의 id */); 5];
pub const UNAVAILABLE_NO_FOLDER, UNAVAILABLE_NO_SETTINGS_FOLDER, UNAVAILABLE_NO_SETTINGS_FILE, UNAVAILABLE_PENDING: &str;
// 행 c2(commands_part2.rs): COMMAND_EDITOR_COMPLETIONS, COMMAND_EDITOR_QUICK_FIX, COMMAND_EDITOR_NEXT_DIAGNOSTIC,
//     COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC: &str;  COMMANDS_PART2: [(&str, UiPhrase); 4]  (49.21)
// 3부(commands_part3.rs, 49.31): COMMAND_VIEW_SOURCE, COMMAND_VIEW_STEPS, COMMAND_VIEW_DIAGRAM, COMMAND_PICK_DUT,
//     SUBVIEW_SOURCE, SUBVIEW_STEPS, SUBVIEW_DIAGRAM, PANEL_COMMAND, PANEL_PROBLEMS: &str;  COMMANDS_STAGE3: [(&str, UiPhrase); 5]
// 4부(commands_part4.rs, 49.33): PANEL_RUN, PANEL_RESULTS, RUN_SETTINGS_DIALOG: &str;  COMMANDS_STAGE4: [(&str, UiPhrase); 3]
// 물결 2(commands_part4.rs, 「꾸러미 FX-UI1b (물결 2)」의 4, 49.11.1): COMMAND_OPEN_RECENT, COMMAND_SHOW_EXPLORER, COMMAND_SHOW_OUTLINE,
//     COMMAND_SHOW_COMMAND, COMMAND_SHOW_BENCH, COMMAND_SHOW_RUN, COMMAND_SHOW_RESULTS, COMMAND_PICK_BENCH, COMMAND_PICK_TARGET,
//     COMMAND_FORMAT_DOCUMENT, COMMAND_CONVERT_LINE_AGAIN, COMMAND_BENCH_SETUP, COMMAND_BENCH_DISCOVER, COMMAND_BENCH_PREFLIGHT, COMMAND_BENCH_CONNECT,
//     COMMAND_BENCH_ARM, COMMAND_BENCH_KEEP, COMMAND_BENCH_SAFE, COMMAND_BENCH_PERMIT, COMMAND_BENCH_CLOSE,
//     COMMAND_CONVERSATION_ATTACH, COMMAND_CONVERSATION_CLOSE: &str;  COMMANDS_WAVE2: [(&str, UiPhrase); 30]
// 그 밖의 명령 표(COMMANDS_WAVE3, COMMANDS_BRK, COMMANDS_PRJ, COMMANDS_NEWPRJ, assembly_stage5.rs의 commands(),
//     assembly_register.rs의 INTERACTION_COMMANDS)는 조립 안의 것이고 내보내지 않는다.

// 상태 항목(status.rs)
pub const STATUS_DOCUMENT: &str = "hbstudio.status.document";  pub const STATUS_SETTINGS: &str = "hbstudio.status.settings";
pub const STATUS_MESSAGE: &str = "hbstudio.status.message";    pub const STATUS_ITEMS: [&str; 3];
pub const STATUS_UNSAVED, STATUS_SAVING, STATUS_SAVE_FAILED, STATUS_SETTINGS_FILE_ERROR, STATUS_SETTINGS_INVALID,
    STATUS_SETTINGS_CHANGED_ON_DISK, STATUS_SETTINGS_NOT_STORED: &str;
pub enum StatusKind { Unsaved, Saving, SaveFailed, SettingsUnavailable, SettingsFileError, SettingsInvalid,
    SettingsChangedOnDisk, SettingsNotStored, NoticeError, NoticeWarning }        // + Copy, Hash; const fn icon(self) -> Icon; const fn tone(self) -> StatusTone
pub struct StatusLine { pub kind: StatusKind, pub text: SharedString, pub tooltip: SharedString }
impl StatusLine { pub fn new(kind: StatusKind, text: &str, tooltip: impl Into<SharedString>) -> StatusLine; pub const fn icon(&self) -> Icon; }
pub struct StatusFrame { pub document: Vec<StatusLine>, pub settings: Option<StatusLine>, pub message: Option<StatusLine> }   // + Default
pub fn document_status_in(lang: UiLanguage, snapshot: Option<&DocumentSnapshot>) -> Vec<StatusLine>;
pub fn settings_status_in(lang: UiLanguage, snapshot: &SettingsSnapshot) -> Option<StatusLine>;
pub fn more_text_in(lang: UiLanguage, more: usize) -> String;

// 알림(notices.rs)
pub const NOTICES_MAX: usize = 100;                                // [출발점]
pub enum NoticeLevel { Error, Warning }                            // + Copy, Hash; const fn kind(self) -> StatusKind
pub struct Notice { pub level: NoticeLevel, pub text: SharedString, /* 비공개: translations */ }   // 크레이트 밖에서는 Notice::new(level, text)로만 짓는다
// translations는 조립이 두 언어로 지은 알림의 [영어, 한국어]다. 설정의 화면 언어가 바뀌면 기록이 text를 그 언어로 바꾼다(NoticeLog의 크레이트 안 set_language). Notice::new의 알림은 None이다.
pub struct NoticeLog { /* 비공개 */ }                              // + Default
impl NoticeLog {
    pub fn new() -> NoticeLog;  pub fn push(&mut self, notice: Notice);
    pub fn len(&self) -> usize;  pub fn is_empty(&self) -> bool;  pub fn unseen(&self) -> usize;  pub fn dropped(&self) -> u64;
    pub fn notices(&self) -> impl Iterator<Item = (&Notice, bool)>;
    pub fn shown(&self) -> Option<&Notice>;  pub fn mark_shown_seen(&mut self) -> bool;  pub fn line_in(&self, lang: UiLanguage) -> Option<StatusLine>;
}

// 물음과 실패의 낱말(text.rs). 글은 49.14
pub const CHANGED_ON_DISK_TITLE, CHANGED_ON_DISK_DETAIL: &str;  pub const CHANGED_ON_DISK_CHOICES: [[&str; 2]; 3];  // [영어, 한국어]
pub fn changed_on_disk_message_in(lang: UiLanguage, title: &str) -> String;
pub const CHANGED_ON_DISK_RELOAD: usize = 0;  pub const CHANGED_ON_DISK_OVERWRITE: usize = 1;  pub const CHANGED_ON_DISK_CANCEL: usize = 2;
pub const UNKNOWN_VALUE: &str;
pub fn changed_on_disk_prompt(title: &str) -> Result<ModalSpec, ModalError>;
pub fn system_text_in(lang: Language, failure: &IoFailure) -> String;  pub fn unknown_text_in(lang: Language, value: &impl Debug) -> String;   // Language: hbs_workspace의 다시 내보내기. UXR-L3: io_text_in 대신 표지 붙은 system_text_in
pub fn open_error_text_in(lang: Language, error: &OpenError) -> String;
pub fn open_failed_text_in(lang: UiLanguage, path: &Path, error: &OpenError) -> String;  pub fn reload_failed_text_in(lang: UiLanguage, path: &Path, error: &OpenError) -> String;
pub fn create_failed_text_in(lang: UiLanguage, path: &Path, failure: &CreateFailure) -> String;  pub fn create_refused_text_in(lang: UiLanguage, path: &Path, error: &CreateError) -> String;
pub fn save_cause_text_in(lang: Language, error: &SaveError) -> String;  pub fn save_error_text_in(lang: UiLanguage, error: &SaveError) -> String;
pub fn closed_save_failed_text_in(lang: UiLanguage, path: &Path, error: &SaveError) -> String;   // S2-RF-G(49.5의 7, 49.30)
pub fn folder_refused_text_in(lang: UiLanguage, path: &Path, error: &ProjectError) -> String;  pub fn folder_failed_text_in(lang: UiLanguage, path: &Path, failure: &IoFailure) -> String;
pub fn app_folders_text_in(lang: UiLanguage, error: &FolderError) -> String;
pub fn ui_state_fault_text_in(lang: UiLanguage, fault: &UiStateFault) -> String;  pub fn ui_state_load_text_in(lang: UiLanguage, load: &UiStateLoad) -> Option<String>;
pub fn ui_state_save_failed_text_in(lang: UiLanguage, failure: &UiStateSaveFailure) -> String;
pub fn layout_rejected_text_in(lang: UiLanguage, cause: &str) -> String;  pub fn menu_refused_text_in(lang: UiLanguage, label: &str, error: &ShellError) -> String;
```

- **넓힘의 자리**(계획 G-14). `AppInputs`와 `Models`는 비공개 필드와 생성자, 접근자를 갖는다. 행 c2가 `with_pack_places`, `pack_places`, `registries()`, `analysis()`를 더해도 쓰는 쪽의 코드가 깨지지 않았다. `Assembly`의 상태는 비공개이고 접근자로만 읽는다.
- 계획 7.4의 스케치와 다른 곳은 49.19의 1~9다.
- 문구 함수는 보이는 글만 만든다. 아무도 그 글로 갈래를 나누지 않는다(ER-1): 상태 줄은 글 옆에 `StatusKind`를, 알림은 `NoticeLevel`을 둔다.

탐색기 패널을 만들 때 `assembly_register.rs`가 작업공간의 `WorkspaceContext`를 `ExplorerView::bind_context`에 넘긴다. 기본 Tests 보기의 DUT 표시가 현재 선택을 읽고 이후 선택 변경을 따른다. 문서 형식 띠는 같은 탭의 `.hbt`, `CSV`, `Steps`, `Diagram`을 키트의 나뉜 고르기로 표시한다.

## 49.3 시작의 차례 (계획 7.4의 1)

1. **`start`.** 차례대로: 키 묶음 여섯. 셸의 `install_keymap`과 `install_debug_keymap`, 변경 검토의 `hbs_view_review::install_keymap`, 대화의 `hbs_view_conversation::install_keymap`, 설정 창의 `hbs_view_settings::install_keymap`, 키트의 `install_text_input_keymap_passing(cx, &hbs_shell::DEDICATED_KEYS)`(앞의 다섯 뒤, 마지막. 키트 T058, `hbs_view_settings.md` 49.10, 전용 키는 「작성 화면의 고침」의 1). 모델 엔티티: 작업공간의 여섯(`Documents`, `Project`(`ScanLimits::PRODUCT`), `WorkspaceContext`, `Navigator`, `Settings`(`AppInputs`의 폴더), `UiStateStore`(같은 폴더)). 행 c2부터 입력에 팩 자리가 있으면 그 뒤에 `Registries`와 `Analysis`(49.20). 그 뒤에 `Assist`, `Station`(입력의 엔진 자리, `AppInputs::engine`, 49.33), `Runs`. 등록(패널 `프로젝트`(`Project`, `hbstudio.panel.explorer`)을 왼쪽에, 행 c2부터 `개요`를 왼쪽에. 상태 항목 셋을 `STATUS_ITEMS`의 차례로. `COMMANDS`의 명령. `MENU`)은 창까지 `Registry`로 쥔다. 패널의 공장이 모델을 쥐므로 모델이 등록보다 먼저다(계획 7.4의 1은 등록을 먼저 적었다, 49.19의 읽기 7). 그리고 `UiStateStore::load`(배경 실행기). 끝으로 앱 전체의 `hbs_shell::MakeSafe` 동작 처리기를 단다(두 창의 안전 키, `hbs_shell.md`의 「4단계 안전 제어」). `start`가 `Err`를 돌려주는 것은 이 동기 부분의 실패뿐이다: 키트가 보호를 거절함(`Keymap`), 셸이 고정 표의 등록을 거절함(`Registration`). 둘 다 이 크레이트의 결함이고 시험이 잡는다.
2. **창.** `UiStateEvent::Loaded`가 오면: 배치 글의 `layout_from_text`, `PreparedLayout::for_app`, 주 창(`window_options`), 쥔 등록으로 `Shell::new`, 그다음 세션 복원(49.10). 창은 작고 한도가 있는 읽기 하나(`UI_STATE_MAX_BYTES`)만 기다린다: 훑기, 레지스트리, 설정 파일, 문서를 기다리지 않고 프로세스를 띄우지 않는다(PF-5, R4).
3. **시작의 문제는 창에 보인다.** 콘솔이 없기 때문이다(실행 파일은 `windows_subsystem = "windows"`). 앱 폴더를 모름(`AppInputs`가 `Err`), 읽지 못했거나 거절한 UI 상태 파일, 셸이 거절한 배치 글은 각각 기본 배치의 창을 열고 알림 하나가 된다(49.14의 `app_folders_text`, `ui_state_load_text`, `layout_rejected_text`). 앱 폴더를 모르면 설정 항목도 `쓸 수 없음(설정 폴더를 알 수 없음: …)`을 보인다(49.7). 어느 것도 프로세스를 끝내지 않는다.
4. **조용한 실패는 하나다.** 주 창이 열리지 않으면(`App::open_window`의 `Err`) 보일 곳이 없다. 조립은 `AssemblyEvent::WindowFailed(StartError::Window(gpui의 글))`을 내고 앱을 끝낸다. 실행 파일은 그 사건을 받아 0이 아닌 코드로 끝난다. 이것이 이 앱의 유일한 조용한 실패다.
5. **실행 파일**(`main.rs`)은 몇 줄이다: `gpui_platform::application()`, 실행 중인 사용자의 앱 폴더로 `AppInputs::new`(그 폴더는 `hbs_workspace::app_places`의 `folders`다. `hbs_files`의 한 함수를 넘겨준 것이다, 계획 OD-43, 행 a2), `Assembly::start`, `WindowFailed`의 구독. `start`의 `Err`와 `WindowFailed`는 0이 아닌 끝 코드다.
   - `app_places`는 실행 파일의 경로를 받는다. 그 경로를 얻지 못하면(`std::env::current_exe`의 `Err`) 실행 파일은 `실행 파일의 경로를 알 수 없음: {오류의 글}`을 쓰고 0이 아닌 코드로 끝난다. 다른 길로 폴더를 찾지 않는다(`hbs_cli.md` 2.1의 2와 같다) [출발점, S2-G7].
   - 보일 창이 없는 이 글 셋(경로를 모름, `start`의 `Err`, `WindowFailed`의 `StartError`)은 표준 오류에 쓴다. 콘솔이 없는 실행 파일(`windows_subsystem = "windows"`)에서는 버려진다. 그래서 이 셋은 끝 코드로만 알 수 있다 [S2-G7].

## 49.4 탭, 저장 안 됨, 제목 (계획 7.4의 2, 3, 13)

1. **탭의 지도.** `DocumentId`마다 탭 하나와 그 `SourceView` 하나다. `TabId`는 문서 id로 짓는다(철자는 계약이 아니다). 저장하지 않는다: 세션은 `DocumentSnapshot::path`를 저장한다. 조립은 경로를 견주지 않는다: 같은 파일을 다른 철자나 대소문자로 열어도 문서 서비스가 같은 id를 준다(`hbs_workspace.md` 3.2).
2. **열기.** `NavigatorEvent::Requested { path, target }` → `Documents::open(path)`. `Opened { id }`가 오면: 지도에 그 id의 탭이 있으면 `activate_tab` 뒤 그 뷰의 `reveal(target)`, 없으면 `SourceView`를 만들고 `open_tab`(제목은 파일 이름, 툴팁은 전체 경로) 뒤 `reveal`. `open_document`는 같은 일을 `Navigator`를 거치지 않고 한다.
3. **열지 못함.** `OpenFailed { path, error }`는 알림 `open_failed_text`이고 탭을 열지 않는다(ER-2, ER-6: `TooLarge`는 크기와 한도를 든다). `open`이 곧바로 `Err`이면 같은 알림이다.
4. **테스트 대상.** 1부에서 `Test(key)`는 처음 자리를 드러내고 뷰의 알림(원문 뷰의 단계 표지)이 알림으로 보인다. S2-G9부터 뷰가 그것을 푼다(`hbs_view_source.md` 3절).
5. **저장 안 됨.** 탭이 있는 문서의 `Changed`, `Saved`, `SaveFailed`마다 `set_tab_dirty(id, snapshot.dirty)`. 셸은 스스로 정하지 않는다(`hbs_shell.md` 46.10).
6. **제목.** `Shell::set_title(폴더 이름, 활성 파일 이름)`. 폴더가 없으면 첫째가, 활성 문서 탭이 없으면 둘째가 `None`이다.
7. **뷰의 사건.** `SourceViewEvent::Notice(n)`, `ExplorerEvent`, `ShellNotice`는 알림이다(49.8). 글은 그 값의 `Display`나 실은 글이고 조립은 갈래를 짜 맞추지 않는다.

### 기록에서 원문 줄로 이동 (판정 62)

결과 뷰는 `Navigator::request_line`에 기록 경로, 기록한 원문 스냅샷, 1부터 센 줄 번호를 넘긴다. 조립은 `NavLineEvent::Requested`의 번호와 `Documents::open`이 준 `OpenRequest`를 잇는다. `DocumentEvent::Opened`가 준 문서 id로 현재 스냅샷을 구하므로 같은 파일의 다른 경로 표기도 기존 문서와 탭으로 이어진다.

배경 실행기의 `hbs_text::compare_lines`에서 기록의 줄이 `Same` 또는 `Moved`인 경우 현재 판과 탐색 순서를 다시 확인한다. 해당 원문 탭을 열거나 활성화하고 원문 하위 보기의 캐럿을 맞춘 뒤 `NavLineEvent::Answered`로 그 탐색 번호와 문서 id, 현재 줄 id를 돌려준다. 더 최근 요청이 차지한 탭과 캐럿은 옛 답으로 옮기지 않는다. 열기 실패는 문서 서비스의 경로와 원인을 보존한다. 사라진 줄, 기록 범위를 벗어난 줄, 비교 한도, 비교 도중의 문서 수정이나 닫힘, 원문 표시 실패도 그 번호에 실패 원인을 돌려준다. 실패 원인은 두 언어의 짝(`LocalizedText`)이다(UXR-L2, 검토 I9). 결과 뷰는 자기가 요청한 번호의 답을 받는다.

## 49.5 저장과 디스크에서 바뀐 파일 (계획 7.4의 4, OD-13)

1. `TabEvent::SaveRequested { id, then_close }` → 그 문서의 `Documents::save`.
2. `Saved`: 걸린 닫기가 있으면 `report_saved`. `then_close`이면 `request_close_tab`을 다시 부른다(`hbs_shell.md` 46.10).
3. **그 밖은 모두 먼저 실패다.** `SaveFailed`(어떤 갈래든, `ChangedOnDisk`도)와 `save`가 곧바로 돌려준 `Err`(`InProgress`, `UnknownDocument`)는 먼저 `report_save_failed`다. `SaveFailed`의 원인은 그 문서의 스냅샷(`save_error`)에 남아 문서 항목이 보인다(49.7). 곧바로 돌려준 `Err`는 스냅샷을 바꾸지 않으므로 알림이다(`save_error_text`).
4. **그 뒤에만** `ChangedOnDisk { disk }`이면 `Shell::open_prompt(id, changed_on_disk_prompt(탭 제목))`. 답(`PromptEvent::Answered`):
   - `다시 읽기`(`CHANGED_ON_DISK_RELOAD`): `Documents::reload`. 실패(`ReloadFailed`)는 알림 `reload_failed_text`다.
   - `덮어쓰기`(`CHANGED_ON_DISK_OVERWRITE`): `save_with(id, Overwrite { seen: disk })`. 다시 `ChangedOnDisk`가 오면 새 판으로 다시 묻는다.
   - `취소`(`CHANGED_ON_DISK_CANCEL`, 처음 포커스와 `escape`): 아무것도 하지 않는다. 문서는 `저장 안 됨`으로 남는다.
5. 걸린 닫기는 3에서 이미 끝났으므로 어느 답도 창을 닫지 않는다. `다시 읽기` 뒤에도 문서는 이력과 함께 열려 있어 물음의 글이 한 약속(닫기 전까지 되돌리기로 되찾음)이 선다. 다른 층이 떠 있어 물음이 `OverlayOpen`이면 알림 `save_error_text`가 남고 다음 저장에서 다시 묻는다 [출발점].
6. 설정 파일을 문서로 열어 저장하면(`Saved`의 경로가 `settings.toml`) `Settings::reload`를 부른다(OD-38). 견줌은 문서 서비스가 정한 경로로 한다: 조립은 `설정: 설정 파일 열기`로 연 문서의 id를 기억하고 그 id의 `Saved`를 본다.
7. **쓰는 중에 닫힌 탭의 실패한 저장**(꾸러미 S2-RF-G, 49.30의 2). 저장이 도는 동안 탭을 닫으면 그 문서는 저장이 끝난 뒤 닫힌다(49.19의 읽기 8). 그 저장이 `SaveFailed`이면 원인을 보일 탭도 문서 항목도 없으므로, 문서를 닫기 전에 알림 `closed_save_failed_text(경로, error)`(`Error`)를 낸다. 물음(4)은 열지 않는다: 물을 탭이 없다.

## 49.6 닫기, 창 닫기, 끝내는 차례 (계획 7.4의 5, 6)

1. **탭 닫기.** `TabEvent::Closed { id }` → 지도에서 빼고 뷰를 놓은 뒤 `Documents::close`. 쓰는 중이어도 그렇다(`hbs_shell.md` 46.10). 문서 하나에 탭 하나이므로 탭을 닫아도 다른 탭이 보이는 글을 버리지 않는다.
2. **창 닫기.** `WindowEvent::CloseConfirmed`이면:
   1. `Documents::writes_running()`이 0이 되고 설정 쓰기가 `Writing`이 아니게 될 때까지 그 결과 사건으로 기다린다. `저장 안 함` 뒤에도 그렇다: 앞서 시작한 저장을 끊지 않는다.
   2. 그사이 탭이 저장 안 됨이 되었으면 멈춘다: 창이 남는다.
   3. `UiStateStore::save(UiState { 배치 글, layout_rejected, 최근 폴더, 세션 })`와 그 답을 기다린다.
   4. `Saved`나 `SaveRefused`(시작에서 이미 보였다): 2의 검사를 한 번 더 한다. 쓰는 동안 탭이 저장 안 됨이 되었으면 멈춘다: 창과 편집이 남고, 다음 닫기가 그 편집을 묻는다(FR-ALL-03). 쓰는 동안 시작된 저장이 있으면 1로 돌아가 그 끝을 기다린 뒤 상태를 다시 쓴다. 아니면 문서를 닫고, 설정 창과 주 창을 닫고, `AssemblyEvent::Quit`을 낸 뒤 `App::quit`. `SaveFailed`: 창이 남고 알림 `ui_state_save_failed_text`. 그다음 확정된 닫기는 다시 쓰지 않고 끝낸다(알림이 상태를 저장하지 못했다고 이미 말했다).
3. 기다림은 쓰기 자신의 사건으로 끝난다. 타이머도 sleep도 없다.
4. 설정 창은 주 창과 함께 닫힌다. 설정 창만 닫는 것(`SettingsViewEvent::CloseRequested`, 창의 닫기 단추)은 창 하나를 닫을 뿐이고 앱을 끝내지 않는다.

## 49.7 상태 표시줄 항목 (계획 7.4의 7, OD-24)

항목 셋은 `hbstudio`의 `Render` 엔티티이고 키트의 `StatusLabel`과 `TruncatedLabel`만으로 그린다(계획 G-9). 셸은 왼쪽 패널 아이콘·진단 수와 문서의 줄·열 사이에 세 항목을 `STATUS_ITEMS` 순서로 둔다(`ux.md` 1 [출발점]). 줄의 글은 한 줄이고(CR과 LF가 빈칸 하나가 된다) 전체 글은 툴팁에 있다. 줄은 바뀔 때(모델의 사건, 활성 탭의 바뀜, 알림) 준비하고 render 안에서 짓지 않는다(PF-1). `Assembly::status`가 세 항목이 지금 쥔 것이다.

1. **`STATUS_DOCUMENT`**(`document_status`). 활성 문서 탭의 스냅샷으로: `dirty`이면 `저장 안 됨`, `saving`이 `Some`이면 `저장 중`, 둘이면 둘 다 그 차례로, `save_error`가 `Some`이면 그 뒤에 `저장하지 못함: {원인}`(남은 임시 파일이 있으면 그것도, `save_error_text`). 활성 문서 탭이 없거나 어느 것도 아니면 비었다. 이 항목이 탭 띠의 이름 붙은 예외의 받침이다(`ux.md` 3, ADR 0025 B7).
2. **`STATUS_SETTINGS`**(`settings_status`). 문제가 있는 동안 보인다. 문제의 차례: 쓸 수 없는 파일(폴더를 모름 → `쓸 수 없음(설정 폴더를 알 수 없음: 시스템 오류 {code})`, 깨짐·읽지 못함·너무 큼 → `설정 파일 오류`), `Invalid`인 값마다(`SETTINGS_ITEMS`의 차례) `잘못된 설정: {이름}`, `changed_on_disk`이면 `디스크의 설정 파일이 바뀜`, `Stored::No`인 값마다(같은 차례) `설정이 저장되지 않음: {이름}`. 줄은 첫 문제와 ` 외 {n}건`이고 툴팁은 모든 문제를 ` · `로 잇는다. `이름`은 설정 창의 항목 이름(`hbs_view_settings::SETTINGS_ITEMS`)이다. 아직 읽지 않은 파일(`NotRead`), `Missing`, 쓰는 중(`Writing`)은 문제가 아니다. 스냅샷 말고는 아무것도 이 항목을 지우지 않는다(`ux.md` 11). 활성으로 하면 설정 창을 연다.
3. **`STATUS_MESSAGE`**(`NoticeLog::line`). 49.8.
4. **아이콘과 색조** [출발점](키트의 아이콘 스물에서, OD-24).

   | 종류 | 아이콘 | 색조 |
   |---|---|---|
   | `Unsaved` | `File` | `Info` |
   | `Saving` | `Refresh` | `Info` |
   | `SaveFailed`, `SettingsUnavailable`, `SettingsFileError`, `SettingsNotStored`, `NoticeError` | `Error` | `Error` |
   | `SettingsInvalid`, `SettingsChangedOnDisk`, `NoticeWarning` | `Warning` | `Warning` |

## 49.8 알림 기록 (계획 7.4의 7, G-9, OD-44)

알림은 상태가 아니지만 보여야 하는 것이다: 셸의 알림(`ShellNotice`), 원문 뷰의 알림, 탐색의 사건, 설정 창의 칸의 사건(`FieldRejected`, `RenderFailed`, 꾸러미 S2-RF-G), 열기·다시 읽기·새 문서의 실패, 탭이 닫힌 뒤 실패한 저장(49.5의 7), UI 상태의 결과, 메뉴가 돌리지 못한 명령, 시작의 문제(`ux.md` 1, 2.3의 "notice"). 모두 `NoticeLog` 하나에 든다. 수준은 내는 쪽의 뜻으로 조립이 정한다: 실패는 `Error`, 사용자가 고칠 수 있는 거절(칸이 받지 않은 입력, 지금 쓸 수 없는 명령)은 `Warning`.

1. 기록은 오래된 것부터 `NOTICES_MAX`개까지 알림과 그것을 보았는지를 쥔다.
2. 항목은 아직 보지 않은 가장 새 알림을 보인다(`shown`). 보지 않은 것이 더 있으면 ` 외 {n}건`, 기록이 버린 것이 있으면 ` · 버린 알림 {d}건`이 붙는다. 툴팁은 그 알림의 전체 글이다.
3. 항목을 활성으로 하면 알림 목록이 열리고(꾸러미 UXR-FLOW, 아래 「꾸러미 UXR-FLOW」) 기록의 모든 알림이 본 것이 된다(`mark_all_seen`). 보지 않은 것이 없으면 항목은 비었다. 목록은 팔레트 명령 `보기: 알림 목록`으로도 열린다. `mark_shown_seen`(보인 알림 하나만 본 것으로)은 기록의 함수로 남는다.
4. 기록이 차면 새 알림이 가장 오래된 알림을 (보았든 아니든) 밀어내고 버린 수가 오른다.
5. 그래서 세션 복원에서 실패한 파일 셋은 알림 셋이고, 알림은 기록에만 남지 않는다(ER-4).

## 49.9 모양 (계획 7.4의 8)

`SettingsEvent::Changed`마다 모든 창의 `UiAppearance`에 `set_mode`와 `set_fonts`. `Unset`, `Unknown`, `Invalid`인 값은 `quality-rules.md` 2장의 기본값(`THEME_MODE_DEFAULT`, `UI_FONT_DEFAULT`, `CONTENT_FONT_DEFAULT`)으로 그린다. 그 사실은 설정 창과 설정 항목이 보인다. 두 크레이트가 한 사실을 갖는 곳은 시험이 견준다: 작업공간의 `FONT_PX_MIN`, `FONT_PX_MAX`, 기본값 둘은 키트 `FontSize`의 범위와 기본값과 같다(`surface/facts.rs`). `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX`는 앞의 이름이 들어오는 행 b(S2-CGb3) 뒤에 같은 시험에 더한다.

## 49.10 세션 복원 (계획 7.4의 9, OD-19)

창이 열린 뒤 UI 상태에 세션이 있으면: `open_folder(folder)`, 그다음 열린 문서를 차례대로(`SESSION_TABS_MAX`개까지) 열고 저장된 활성 문서를 활성으로 한다. 실패한 폴더나 파일은 각각 경로와 원인을 든 알림 하나이고 빠진다(`folder_refused_text`, `folder_failed_text`, `open_failed_text`). 저장 안 된 글은 되살리지 않는다(그런 글은 저장되지 않았다). 세션이 없으면 폴더가 없고 탐색은 `열린 폴더 없음`, 가운데는 `패널 없음`이다(환영 쪽은 4단계).

- 최근 폴더는 `open_folder`가 성공할 때마다 맨 앞에 들고, 한 폴더는 한 번, `RECENT_FOLDERS_MAX`개까지다(`hbs_workspace.md` 27.9의 의무).
- 셸이 거절한 배치 글(`LayoutTextError`나 `RejectedState`)은 바꾸지 않고 `layout_rejected`에 넣어 저장마다 다시 쓴다(`hbs_workspace.md` 27.8의 8, `hbs_shell.md` 48.11의 5).

### 49.10.1 프로젝트 폴더마다의 마지막 선택 (꾸러미 FX-AUTH, 판정 97, FR-UXA-50, FR-GAP-21)

- **시작.** UI 상태를 읽으면 세션의 `choices`를 작업공간 문맥의 기억에 넣는다(`set_remembered`, `hbs_workspace.md` 27.8.1). 그 뒤 세션의 폴더를 연다(49.10).
- **폴더가 바뀔 때.** 프로젝트의 `Changed`마다 그 뿌리로 `open_project`를 부른다. 다른 폴더이고 기억에 파일이 있으면 배경 실행기에서 `check`를 하고 `finish_restore`가 되살린다. 되살리지 않은 파일마다 경고 알림 하나다: `{DUT profile|Bench file} not restored: {경로} · {이유}` / `{DUT 프로필|벤치 파일} 되살리지 않음: {경로} · {이유}`. 이유는 `No file` / `파일 없음`, `Not a file` / `파일이 아님`, 또는 시스템의 원인이다. 그 선택은 `선택 안 됨`으로 남는다. 창이 열리기 전에 연 폴더도 창이 열릴 때 한 번 묻는다.
- **기억하기.** 작업공간 문맥의 `Changed`마다 그때 연 폴더(있으면)의 마지막 선택으로 그 값(DUT, 벤치, 대상)을 기억한다(`remember`). 폴더를 바꿀 때 「작성 화면의 고침」 3번(다른 폴더의 선택, FR-UXA-3)이 내는 바뀜은 새 폴더의 것으로 기억되고, 앞 폴더의 기억은 그 전에 남은 그대로다. 끝낼 때의 UI 상태는 그 기억 전체를 세션에 쓴다(49.6의 2.3).
- **보이기.** 같은 `Changed`마다 셸에 `set_context_restored`로 되살린 선택을 알린다. 상태 표시줄의 그 단추는 ` · 되살림`을 붙인다(`hbs_shell.md` 「선택 단추의 되살림」). 사용자가 고르면 그 선택의 표시가 사라진다.
- 시험은 `fx_auth::remembered`(두 언어: 되살림과 그 표시, 사라진 파일과 그 알림, 프로젝트마다의 선택과 끝낼 때 쓴 UI 상태)다.

## 49.11 명령, 메뉴, 경로 창 (계획 7.4의 10, 11, 12, OD-20, OD-26)

**명령**(`COMMANDS`, 이 차례로 등록). 있는 기능의 명령만 둔다. 지금 돌 수 없는 명령은 빼지 않고 `쓸 수 없음(이유)`로 꺼 둔다(`ux.md` 2.1.2).

| id | 제목 | 하는 일 | 쓸 수 없을 때 |
|---|---|---|---|
| `COMMAND_OPEN_FOLDER` (`hbstudio.project.open_folder`) | `프로젝트: 폴더 열기` | 시스템의 경로 창(`prompt_for_paths`, 폴더 하나, 확인 단추의 글 `폴더 선택` / `Select folder`) 뒤 `open_folder` | 없다 |
| `COMMAND_RESCAN` (`hbstudio.project.rescan`) | `프로젝트: 새로 고침` | `Project::rescan` | 연 폴더가 없음: `열린 폴더 없음` |
| `FILE_FINDER` (`shell.finder.file`, 셸의 id) | `파일: 파일 찾기` | 49.12의 목록으로 `open_finder` | 연 폴더가 없음: `열린 폴더 없음`(`ux.md` 2.1.2) |
| `COMMAND_NEW_DOCUMENT` (`hbstudio.file.new_document`) | `파일: 새 문서` | 시스템의 새 경로 창(`prompt_for_new_path`) 뒤 `Documents::create`. `Created`에 탭을 연다 | 없다 |
| `SETTINGS_OPEN` (`shell.settings.open`, 셸의 id) | `설정: 설정 열기` | 설정 창을 연다. 열려 있으면 그 창을 활성으로 한다 | 없다 |
| `COMMAND_OPEN_SETTINGS_FILE` (`hbstudio.settings.open_file`) | `설정: 설정 파일 열기` | 로밍 폴더의 `settings.toml`을 주 창에 문서로 연다(49.5의 6) | 폴더를 모름: `설정 폴더를 알 수 없음`. 아직 읽지 않음: `찾는 중`. 파일이 없음: `설정 파일 없음` [출발점] |
| `COMMAND_EDITOR_FIND` (`hbstudio.editor.find`) | `편집기: 찾기` | 활성 탭 뷰의 `perform(EditorAction::OpenFind)` | 활성 문서 탭이 없음: `열린 문서 탭 없음`(셸의 `UNAVAILABLE_NO_DOCUMENT_TAB`) |
| `COMMAND_EDITOR_REPLACE` (`hbstudio.editor.replace`) | `편집기: 바꾸기` | 활성 탭 뷰의 `perform(EditorAction::OpenReplace)` | 같다 |
| `COMMAND_CLOSE_WINDOW` (`hbstudio.window.close`) | `창: 닫기` | `Shell::request_close_window`(49.6) | 없다 |

- 편집기 명령의 `run`은 `CommandContext::active_tab`으로 탭의 지도에서 뷰를 찾는다(GD-26). 뷰의 `Err`는 알림이다.
- 2부의 명령 넷(`COMMANDS_PART2`)은 49.21이다(행 c2가 자기 파일에 두었다).
- `파일: 새 문서`의 `CreateFailed`와 곧바로 돌려준 `Err`는 알림이다(`create_failed_text`, `create_refused_text`). 새 문서는 경로를 먼저 고른다. 이름 없는 문서와 다른 이름으로 저장이 없다(OD-12).

**제목 표시줄의 메뉴.** `assembly_menu.rs`의 `MENU`는 File, Edit, View, Run, Debug, Bench, Help 순서다. 각 행은 명령 ID로 등록의 키와 가용성을 읽고 팔레트와 같은 명령을 실행한다. 오른쪽 칸에는 실행 가능한 명령의 키나 꺼진 명령의 이유가 보인다. 최근 폴더 항목은 작업공간의 실제 목록, 결과 내보내기 항목은 내보내기 명령으로 펼친다. Help는 `assembly_menu_help.rs`에서 앱 안의 키 목록과 제품 정보를 연다. File의 Settings와 `Ctrl+,`는 같은 설정 창을 연다.

**경로 창**(OD-20). 폴더와 새 문서의 경로는 gpui의 시스템 경로 창으로 고른다. 시험은 그 창을 거치지 않고 그 뒤의 함수(`open_folder`, `Documents::create`)를 부른다. 경로 창은 소유자 화면 확인표에 오른다. 고르지 않고 닫으면 아무 일도 없다. 경로 창의 실패는 알림이다.

### 49.11.1 꾸러미 FX-UI2d: 결과 패널의 단추를 팔레트에서 (판정 96 9절, FR-GAP-17, FX-UI1b 요청 1)

`COMMANDS_WAVE2`는 28개다. FX-UI1b의 21개 뒤에 결과 패널의 단추 일곱이 온다. 뒤에 바뀜: 29개다. 꾸러미 FX-AUTH가 `편집기: 문서 정리` 뒤에 `파일: 새 테스트`(`hbstudio.file.new_test`)를 더했다(49.11.2, main `0f3cc0b`). 결과 패널의 단추 일곱은 여전히 끝에 온다. 뒤에 바뀜: 30개다. 꾸러미 CSVD-G가 `편집기: 문서 정리` 뒤에 `편집기: 이 줄 다시 변환`(`hbstudio.editor.convert_line_again`)을 더했다(아래 「꾸러미 CSVD-G」).

| id | 제목 | 하는 일 |
|---|---|---|
| `hbstudio.results.remove` | `결과: 선택한 기록 삭제` / `Results: Delete selected record` | [선택한 기록 삭제]: 삭제 확인(49.13의 겹침)을 연다 |
| `hbstudio.results.continue` | `결과: 기록 걷기 계속` / `Results: Continue the record walk` | 기록 걷기의 [계속] |
| `hbstudio.results.step_over` | `결과: 기록 걷기 Step Over` / `Results: Record walk Step Over` | Step Over |
| `hbstudio.results.step_in` | `결과: 기록 걷기 Step In` / `Results: Record walk Step In` | Step In |
| `hbstudio.results.step_out` | `결과: 기록 걷기 Step Out` / `Results: Record walk Step Out` | Step Out |
| `hbstudio.results.end` | `결과: 기록 끝으로` / `Results: Go to end of record` | [기록 끝으로] |
| `hbstudio.results.source_line` | `결과: 기록 위치의 원본 줄` / `Results: Source line of the record position` | [원본 줄] |

- 하는 일은 결과 보기의 `perform(RecordAction)`이다(계약 58의 FX-UI2d 절). 단추를 누른 것과 같다. 거절은 `<명령 제목>: 쓸 수 없음(<이유>)` 알림이다.
- 가용성은 `action_reason(RecordAction)`이다: 단추가 꺼진 모양으로 보이는 그 이유다(`고른 기록 없음`, `삭제 확인 중`, `고른 기록 위치 없음`, `기록 위치를 찾는 중`, `기록 끝`, `고른 기록 위치에 원본 줄 없음`).
- 결과 패널에 포커스가 있을 때 디버그 명령(`디버그: 계속` 같은 것)이 기록을 걷는 일(5단계)은 그대로다.
- 시험: `tests/fx_ui2d/palette.rs`. 등록한 명령의 수는 `scenario::commands`가 센다.

#### 49.11.1.1 꾸러미 FX-RES: 결과 흐름의 명령과 [결과 보기] (판정 97, FR-UXB-33·34·35, FR-GAP-10 (1))

FX-RES의 명령 일곱은 조립 자신의 표 `COMMANDS_WAVE3`(`src/commands_wave3.rs`)다. `lib.rs`가 이 꾸러미의 범위 밖이라 그 표는 `assembly_commands.rs`가 `#[path]`로 읽고 내보내지 않는다. 등록 차례는 `COMMANDS_WAVE2` 다음이다. 하는 일과 가용성은 49.11.1과 같이 결과 보기의 `perform`과 `action_reason`이다(계약 58의 FX-RES 절).

| id | 제목 | 하는 일 |
|---|---|---|
| `hbstudio.results.start` | `결과: 기록 처음으로` / `Results: Go to start of record` | 기록 걷기의 [처음으로] |
| `hbstudio.results.step_back` | `결과: 기록 걷기 한 걸음 뒤로` / `Results: Record walk Step Back` | [한 걸음 뒤로] |
| `hbstudio.results.failures_only` | `결과: 실패만 보기 켜고 끄기` / `Results: Show failures only or all rows` | [실패만 보기]를 켜고 끈다 |
| `hbstudio.results.previous_failure` | `결과: 이전 실패` / `Results: Previous failure row` | [이전 실패] |
| `hbstudio.results.next_failure` | `결과: 다음 실패` / `Results: Next failure row` | [다음 실패] |
| `hbstudio.results.export_junit` | `결과: 선택한 기록을 JUnit XML로 내보내기` / `Results: Export selected record as JUnit XML` | [내보내기] → [JUnit XML로 내보내기] |
| `hbstudio.results.export_csv` | `결과: 선택한 기록을 CSV로 내보내기` / `Results: Export selected record as CSV` | [내보내기] → [CSV로 내보내기] |

- `결과: 선택한 기록 삭제`(49.11.1)는 이력에 표시한 기록이 있으면 그 기록들을 지운다(계약 58의 FX-RES 절).
- 거절 알림의 제목은 등록한 모든 표에서 찾는다(`command_titles`).
- **내보내기의 경로 창(OD-7.1을 넓힘).** 결과 보기가 스스로 시스템 경로 창을 연다. 조립은 `ResultsView::set_path_guard`로 벤치 연결 여부(`Station`의 `bench.connection`)를 준다. 연결된 동안 결과 보기는 창을 열기 전에 49.13의 경로 창 경고와 같은 물음을 자기 물음(`RemovalPrompt`)으로 연다. 물음의 답은 지금처럼 결과 보기의 `removal_answer`로 간다.
- **[결과 보기].** 실행 패널의 `ShowResults` 사건(계약 58)에 조립은 결과 패널을 포커스와 함께 앞으로 낸다(`assembly_run.rs`). 끝난 실행의 기록은 지금처럼 끝남 사건에 결과 보기에 실려 있다.
- 시험: `tests/fx_res/mod.rs`(명령 일곱의 이유, 다음 실패, 실패만 보기, CSV 내보내기의 바이트, 영어 제목, [결과 보기]). 등록한 명령의 수는 `scenario::commands`가 센다(`+ 7`). 한 언어 장치의 `SYSTEM_TEXT`에 결과 보기의 경로 창 오류(gpui의 글) 셋을 더했다.

#### 49.11.1.2 꾸러미 FX-MEAS2: 줄 단위 CSV로 내보내기 (판정 99의 GEN-R-17 화면 몫, 판정 97의 진입점)

| id | 제목 | 하는 일 |
|---|---|---|
| `hbstudio.results.export_lines` | `결과: 선택한 기록을 줄 단위 CSV로 내보내기` / `Results: Export selected record as line CSV` | 결과 보기의 [내보내기] → [줄 단위 CSV로 내보내기](`RecordAction::ExportLines`, 계약 58의 FX-MEAS2 절) |

- **자리.** FX-RES의 표 `COMMANDS_WAVE3`는 `assembly_commands.rs`의 비공개 모듈이라 다른 조립 파일에서 닿지 않는다. 그래서 이 명령은 5단계 명령의 목록(`assembly_stage5.rs`의 `commands()`)의 맨 앞에 있고, 그 파일이 가용성(`availability`)과 수행(`stage5_command`)을 맡는다. 등록 차례는 `command_titles`에서 FX-RES의 일곱 바로 다음이다.
- 가용성과 하는 일은 FX-RES의 내보내기와 같다: 결과 보기의 `action_reason`(결과 보기가 없으면 `고른 기록 없음`)과 `perform`이다. 거절은 `결과: 선택한 기록을 줄 단위 CSV로 내보내기: 쓸 수 없음(<이유>)` 경고 알림이다.
- 쓰는 바이트는 같은 기록의 `hbs export --format csv-lines`와 같다(`hbs_runs::RunResults::export`, `hbs_record::export_report`).
- 시험: `tests/fx_meas/mod.rs`(기록 없이 꺼진 이유, 판 3 `rails` 기록을 연 뒤 켜짐, 경로 창의 폴더, 고른 파일의 바이트가 손 기준 `LINES_RAILS`, 영어 제목과 이유). 등록한 명령의 수는 `scenario::commands`가 센다(FX-RES의 `+ 7` 다음의 `+ 1`).

### 49.11.2 `파일: 새 테스트` (꾸러미 FX-AUTH, 판정 97, FR-UXA-58)

- `COMMANDS_WAVE2`에 `hbstudio.file.new_test`(`File: New test` / `파일: 새 테스트`)를 `편집기: 문서 정리` 뒤에 더했다. 늘 쓸 수 있다. `파일: 새 문서`와 같은 경로 창(이름 `new.hbt`, 확장자 없는 이름에 `.hbt`)을 열고, 테스트 파일이면 `Documents::create_with(경로, new_test_skeleton(창의 언어))`로 만든다(`hbs_workspace.md` 27.3.1). 다른 확장자의 이름은 빈 문서다.
- 벤치가 연결된 동안에는 경로 창을 열지 않고 경고 알림 `File: New test: Unavailable (bench connected; File: New document asks first)` / `파일: 새 테스트: 쓸 수 없음(벤치 연결 중. 파일: 새 문서는 먼저 물음)`을 낸다. 시스템 경로 창이 안전 상태로 키를 잡기 때문이다(`ux.md` 2.2). `파일: 새 문서`는 그때 먼저 묻는다(경로 창의 물음).
- `파일: 새 문서`는 전처럼 빈 문서다. 그 명령이 골격으로 시작하려면 빈 새 문서를 박아 둔 범위 밖의 시험(`stage6::author`의 두 시험)이 함께 바뀌어야 한다(FX-AUTH 보고의 요청).
- 시험은 `fx_auth::skeleton`(두 언어)이다.

### 49.11.3 꾸러미 FX-BRK: 중단점 목록 (판정 96, FR-GAP-23, FR-UXB-30)

FX-BRK의 명령 넷은 조립 자신의 표 `COMMANDS_BRK`(`src/commands_brk.rs`)다. FX-RES의 표처럼 `assembly_commands.rs`가 `#[path]`로 읽고 내보내지 않는다. 등록 차례는 5단계의 명령 다음이다. 하는 일은 `assembly_run.rs`의 `breakpoint_command`다.

| id | 제목 | 하는 일 |
|---|---|---|
| `hbstudio.breakpoints.show` | `중단점: 목록 보기` / `Breakpoints: Show list` | 실행 패널을 포커스와 함께 앞으로 내고 포커스를 목록에 둔다 |
| `hbstudio.breakpoints.go_to` | `중단점: 고른 중단점의 줄로 가기` / `Breakpoints: Go to line of selected breakpoint` | 목록의 `perform(GoTo)` |
| `hbstudio.breakpoints.remove` | `중단점: 고른 중단점 지우기` / `Breakpoints: Remove selected breakpoint` | `perform(Remove)` |
| `hbstudio.breakpoints.remove_all` | `중단점: 모두 지우기` / `Breakpoints: Remove all breakpoints` | `perform(RemoveAll)`: 셸의 물음을 연다 |

- 거절은 `<명령 제목>: 쓸 수 없음(<이유>)` 알림이다. 이유는 목록의 것이다(계약 58의 FX-BRK 절). 실행 패널이 없으면(분석 없음) `쓸 수 없음(실행 패널 없음)`이다.
- **가용성.** 팔레트의 가용성 검사(`assembly_register.rs`)는 이 꾸러미의 범위 밖이라 네 명령은 늘 켜진 모양이다. 쓸 수 없을 때는 돌린 뒤의 알림이 이유를 말한다. FX-BRK 보고의 요청이다. (꾸러미 FX-UI3가 고쳤다: 아래 「FX-UI3 · 팔레트의 가용성」.)
- **FX-UI3 · 팔레트의 가용성(판정 96의 FX-GEN-W2 요청 1, FX-BRK 요청 2; `ux.md` 2.1.2).** `assembly_register.rs`의 `availability`가 세 동작 명령에 목록의 `BreakpointList::reason`을 묻는다: 이유가 있으면 그 이유(`중단점 없음`, `고른 중단점 없음`, 위치 잃은 중단점의 줄로 가기, `중단점 모두 지우기 확인 중`)로 끈다. `중단점: 목록 보기`는 실행 패널이 있으면 켜진다. 실행 패널이 없으면(분석 없음) 넷 모두 `팩 자리를 받지 않음`으로 끈다(`보기: 실행·디버그`와 같은 이유). 시험: `tests/fx_ui3/palette.rs`의 `the_breakpoint_commands_are_off_with_the_lists_reason`(중단점 없음, 하나 있고 고르지 않음, 고름: 팔레트의 이유가 그때마다 목록의 이유), 바꾼 `tests/fx_brk/mod.rs`(중단점이 없을 때의 모두 지우기는 알림 대신 팔레트의 꺼진 이유).
- **사건.** `register_run_events`가 목록의 사건을 받는다.
  - `GoTo { document, line }`: `try_show_document(문서, Line(줄), 원문)` 뒤 그 원문 보기에 포커스를 준다. 사람의 이동이므로 실행 위치의 열기(`live_line`)와 기록 줄 이동을 끝낸다(`open_document`처럼).
  - `BreakpointPrompt`: 셸의 `open_prompt`로 물음을 연다. 첫 물음 때 셸의 `PromptEvent`를 구독해 답을 `answer_remove_all`로 돌려준다(다른 물음의 답은 목록이 `false`로 넘긴다). 물음을 열지 못하면 `취소`로 답하고 알림 `쓸 수 없음(중단점 모두 지우기 확인 창을 열 수 없음)`을 낸다.
  - 거절의 알림은 실행 패널의 `RunPanelEvent::Notice`로 온다(49.33).
- 시험: `tests/fx_brk/`(두 테스트 파일과 그룹 파일, gutter와 같은 상태, 키와 팔레트, 셸의 물음, 실제 엔진의 디버그 실행). 등록한 명령의 수는 `scenario::commands`가 센다(`+ 4`).
- **FX-SIMMON · 목록에서 지운 중단점의 시험(FX-BRK 보고의 흔들림).** 앞의 시험 하나가 엔진의 답 전의 줄(`중단점 확인 대기`)과 답 뒤의 줄을 한 실제 엔진 실행에서 보았다. 목록의 줄은 배경 실행기에서 지어지고 엔진의 답이 빠르면 답 뒤의 줄이 답 전의 줄을 덮어 답 전의 줄을 볼 수 없었다(동작은 맞고 시험이 시간에 기댔다). 둘로 나눴다. 동작은 그대로다.
  - `a_breakpoint_removed_in_the_list_is_gone_from_the_run`(실제 엔진): 목록에서 지운 중단점이 실행의 중단점에서 빠지고 실행이 거기서 서지 않는다. 기다림은 문서 서비스의 `LiveLineChanged` 사건이다.
  - `a_breakpoint_removed_in_the_list_awaits_the_engines_answer`(재생 상대 `tests/fx_simmon/brk-replace.peer`): 상대가 `replace-breakpoints`의 답을 시험의 신호(`! event before`) 뒤로 미룬다. 신호 전에 앱의 일이 다 끝난 상태에서 줄이 `중단점 확인 대기`이고 gutter가 대기이며, 신호 뒤 새 토큰의 같은 멈춘 자리에서 줄과 gutter가 실행의 것으로 돌아온다.

## 49.12 파일 찾기의 목록 (계획 7.4의 14)

조립은 `ProjectSnapshot`의 세대마다 `Arc<[FinderItem]>` 하나를 배경 실행기에서 `ProjectSnapshot::files()`로 짓는다: id는 그 항목의 상대 경로(`ProjectEntry::path`, 세대 안에서 겹치지 않는다), `label`은 `name`, `detail`은 `folder`(빈 글이면 `None`). 어느 파일이 드는지는 정하지 않는다(`hbs_workspace.md` 27.4의 11). `Ctrl+P`(`FILE_FINDER`)가 그 목록을 준다. 훑는 동안(`Scanning`)은 `pending: true`이고 스냅샷이 오면 `set_finder_items`를 부른다(`FinderNotShown`이면 목록을 버린다). `Truncated`는 `incomplete`로 준다(글은 탐색의 `EXPLORER_TRUNCATED`). 고른 항목(`FinderEvent::Confirmed`)은 뿌리에 그 상대 경로를 이은 경로로 `Navigator::go_to(Start)`이고, 열린 파일이면 그 탭이 활성이 된다(49.4의 2).

## 49.13 둘째 창과 안전 키 (계획 7.4의 15, OD-17)

설정 화면은 둘째 창이다(OD-17 (a). 확인할 것 3이 그렇다고 답했다, 49.18). 조립이 연다: 그 창의 `UiAppearance`로 `SettingsView`를 짓고 뷰의 handle에 포커스를 준다. `SettingsViewEvent::CloseRequested`에 그 창을 닫고, `OpenFileRequested`에 `설정: 설정 파일 열기`와 같은 일을 한다(`hbs_view_settings.md` 49.10). `FieldRejected(글)`은 `Warning`, `RenderFailed(글)`은 `Error` 알림이고 글은 뷰가 준 두 언어 가운데 창의 언어의 것이다(`hbs_view_settings.md` 49.16, 꾸러미 S2-RF-G, S7-LANG2).

설정 창의 글 칸은 주 창의 뿌리 바인딩이 닿지 않는 곳이다. 2단계에는 `ux.md` 2.2의 키가 없다. **4단계의 계약은 "안전 상태로" 키가 모든 창과 시스템 대화상자에서 동작하게 하거나 설정의 자리를 바꿔야 한다.** 시스템 경로 창(49.11)도 같은 기록이다(`ux.md` 2.1.1 "새 문서와 경로 창").

## 49.14 문구

고정 문구(계획 G-3: 상수와 fixture의 사본, 근거 시험). "온 곳"이 `ux.md`나 계획인 것은 그 글자 그대로다.

| 상수 | 글 | 쓰는 곳 | 온 곳 |
|---|---|---|---|
| `STATUS_UNSAVED` | `저장 안 됨` | 문서 항목 | `ux.md` 3(문서 축) |
| `STATUS_SAVING` | `저장 중` | 문서 항목 | `ux.md` 3(문서 축) |
| `STATUS_SAVE_FAILED` | `저장하지 못함` | 문서 항목의 `저장하지 못함: {원인}` | `ux.md` 1 |
| `STATUS_SETTINGS_FILE_ERROR` | `설정 파일 오류` | 설정 항목 | `ux.md` 11, 계획 7.4의 7 |
| `STATUS_SETTINGS_INVALID` | `잘못된 설정` | 설정 항목의 `잘못된 설정: {이름}` | 계획 7.4의 7 |
| `STATUS_SETTINGS_CHANGED_ON_DISK` | `디스크의 설정 파일이 바뀜` | 설정 항목 | [출발점]: 설정 창의 같은 거절의 글(`hbs_view_settings.md` 49.4의 `refusal_text`) |
| `STATUS_SETTINGS_NOT_STORED` | `설정이 저장되지 않음` | 설정 항목의 `설정이 저장되지 않음: {이름}` | 계획 7.4의 7. `: {이름}`은 [출발점] |
| `UNAVAILABLE_NO_FOLDER` | `열린 폴더 없음` | `쓸 수 없음(열린 폴더 없음)` | `ux.md` 2.1.2 |
| `UNAVAILABLE_NO_SETTINGS_FOLDER` | `설정 폴더를 알 수 없음` | `설정: 설정 파일 열기`의 이유 | `ux.md` 11 |
| `UNAVAILABLE_NO_SETTINGS_FILE` | `설정 파일 없음` | `설정: 설정 파일 열기`의 이유 | [출발점] |
| `UNAVAILABLE_PENDING` | `찾는 중` | `설정: 설정 파일 열기`의 이유 | `ux.md` 3 |
| `UNKNOWN_VALUE` | `이 버전이 모르는 값` | 이 판이 모르는 갈래의 원인 | `ux.md` 3, FB-2 |
| `CHANGED_ON_DISK_TITLE` | `디스크의 파일이 바뀜` | 물음의 제목 | `ux.md` 4.7, 계획 7.4 |
| `CHANGED_ON_DISK_DETAIL` | `다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있다. 덮어쓰면 디스크의 변경이 사라진다.` | 물음의 덧붙임 | `ux.md` 4.7, 계획 7.4 |
| `CHANGED_ON_DISK_CHOICES` | `다시 읽기` / `덮어쓰기` / `취소` | 물음의 답. 처음 포커스와 `escape`는 `취소` | `ux.md` 4.7, 계획 7.4 |
| `NOTICES_MAX` | `100` | 알림 기록의 상한 | 계획 7.4 [출발점] |
| `FINDER_PLACEHOLDER`(비공개, S2-G7) | `파일 찾기` | 파일 찾기의 검색 칸의 자리 문구 | [출발점]: 명령 제목 `파일: 파일 찾기`의 뒤쪽. 설정 창의 `설정 찾기`와 같은 꼴 |
| `FINDER_EMPTY`(비공개, S2-G7) | `일치하는 파일 없음` | 파일 찾기에서 맞는 것이 없을 때 | [출발점]: 팔레트의 `일치하는 명령 없음`, 설정 창의 `일치하는 설정 없음`과 같은 꼴 |

- 물음의 글은 `changed_on_disk_message(제목)`: `'{title}' 파일이 다른 프로그램에서 바뀌었다.`(`ux.md` 4.7).
- 명령의 제목과 메뉴의 이름은 49.11의 표다. 근거는 `ux.md` 1, 2.1.1~2.1.3, `hbs_shell.md` 48.10, 48.18, `hbs_view_source.md` 3.6이다.
- 이 글은 메시지이고 `저장 안 됨`, `저장 중`, `쓸 수 없음`만 상태 라벨이다(`ux.md` 3).

**문구 함수**(모두 [출발점]의 글이다. 따옴표 안의 낱말만 `ux.md`의 것이다. `{원인}`은 아래의 원인 글이다).

| 함수 | 글 |
|---|---|
| `io_text_in(lang, f)` | 운영체제의 오류 코드가 있으면 시스템의 글에서 앞뒤 공백을 지운 것이고, 비었으면 `시스템 오류 {code}`다. 코드가 없으면 시스템이 준 오류가 아니라서 `시스템의 글 없음`이다: 표준 라이브러리나 앱이 지은 영어 글과 `ErrorKind`의 철자를 싣지 않는다(판정 J85, 꾸러미 BB3-FIX-TAIL. 앞 판은 코드가 없어도 그 글을 실었고, 글도 비면 `ErrorKind`의 철자였다). 뜻을 읽지 않는다(ER-2) |
| `unknown_text_in(lang, v)` | `이 버전이 모르는 값 {v의 Debug}`(FB-2) |
| `open_error_text_in` | `NotAbsolute` → `절대 경로가 아님`, `Io(f)` → `io_text_in(lang, f)`, `InvalidUtf8 { valid_up_to }` → `UTF-8이 아님: {valid_up_to + 1}바이트째`, `TooLarge { bytes, limit }` → `한도를 넘음: {bytes}바이트, 한도 {limit}바이트`(ER-6), `LineTooLong { line, bytes, limit }` → `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`(GD-21, 결정 21절의 5, S2-G7), `Buffer(EditError::Exhausted)` → `버퍼에 남은 번호가 없음`(다시 읽기에만 온다, 같은 결정, S2-G7), 그 밖의 `Buffer`와 모르는 갈래 → `unknown_text_in`(FB-2) |
| `open_failed_text_in(lang, p, e)` | `열지 못함: {p}: {open_error_text_in(lang, e)}` |
| `reload_failed_text_in(lang, p, e)` | `다시 읽지 못함: {p}: {open_error_text_in(lang, e)}` |
| `create_failed_text_in(lang, p, f)` | `만들지 못함: {p}: {원인}`. `Exists` → `그 자리에 파일이나 폴더가 있음`, `ParentMissing` → `부모 폴더가 없음`, `AlreadyOpen` → `이미 열린 문서`, `Io(f)` → `io_text_in(lang, f)` |
| `create_refused_text_in(lang, p, e)` | `만들지 못함: {p}: 절대 경로가 아님` |
| `save_cause_text_in` | `UnknownDocument` → `열려 있지 않은 문서`, `InProgress` → `저장이 이미 도는 중`, `ChangedOnDisk` → `디스크의 파일이 바뀜`, `Io { step, failure, leftover }` → 걸음(`Compare` → `파일을 견주지 못함`, `WriteTemporary` → `임시 파일을 쓰지 못함`, `Replace` → `파일을 바꾸지 못함`)`: {io_text_in}`, 남은 임시 파일이 있으면 ` · 남은 임시 파일 {경로}: {io_text_in}`(`ux.md` 1, 4.7) |
| `save_error_text_in` | `저장하지 못함: {save_cause_text_in}` |
| `closed_save_failed_text_in(lang, p, e)` | `저장하지 못함: {p}: {save_cause_text_in(lang, e)}`. 쓰는 중에 닫힌 탭의 실패한 저장의 알림이다(49.5의 7, 꾸러미 S2-RF-G). 문서 항목이 보일 수 없으므로 `열지 못함: {p}: {원인}`의 꼴로 파일을 든다 [출발점] |
| `folder_refused_text_in(lang, p, e)` | `폴더를 열지 못함: {p}: {원인}`. `NotAbsolute` → `절대 경로가 아님`, `NoFolder` → `연 폴더 없음` |
| `folder_failed_text_in(lang, p, f)` | `폴더를 열지 못함: {p}: {io_text_in(lang, f)}`(뿌리를 나열하지 못함) |
| `app_folders_text_in` | `Unavailable` → `앱 폴더를 알 수 없음: 시스템 오류 {code}`, `NoCall` → `앱 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음`(결정 22절, S2-G7) |
| 시작의 앱 폴더 알림(비공개 `app_folders_notice`, S2-G7) | `app_folders_text_in` 뒤에 `ux.md` 1의 둘째 원인의 꼴로 ` · {폴더}: {시스템의 글}`(`Unavailable`만. 폴더는 `Roaming AppData`, `Local AppData`. 시스템의 글이 비었으면 ` · {폴더}`). 설정 창의 배너의 둘째 줄과 같은 내용이다(결정 25절의 3) |
| UI 상태의 둘째 원인(비공개, S2-G7) | 옮기지 못한 파일(`Rejected { kept_as: None }`)의 알림은 `ui_state_load_text_in` 뒤에 ` · {io_text_in(lang, kept_aside_failure)}`. 실패한 쓰기(`SaveFailed(Io)`)의 알림은 `write_failure`가 있으면 `화면 상태를 저장하지 못함: {걸음}: {io_text_in}`와 남은 임시 파일의 ` · 남은 임시 파일 {경로}: {io_text_in}`(`save_cause_text_in`의 `Io`와 같은 꼴), 없으면 `ui_state_save_failed_text_in`(`hbs_workspace.md` 27.22, 27.23의 호출자의 의무) |
| 조립이 거절을 받은 때(비공개, S2-G7) | 곧바로 거절된 다시 읽기 → `다시 읽지 못함: {경로}: {원인}`(원인은 `저장이 이미 도는 중`, `열려 있지 않은 문서`). 셸이 탭을 거절함 → `열지 못함: {경로}: {셸의 글}`. 명령이 돈 뒤의 실패(경로 창의 실패, 뷰의 거절, 창 닫기의 거절, 연 폴더가 없는 새로 고침) → `{명령 제목}: {원인}`(`menu_refused_text_in`의 꼴) |
| `ui_state_fault_text_in` | `TooLarge` → `너무 큼: {size}바이트, 한도 {limit}바이트`, `Version` → `모르는 판 {found}`, `Malformed` → `{line}줄 {column}칸에서 읽지 못함` |
| `ui_state_load_text_in` | `Missing`, `Loaded` → 없음. `NoFolder(e)` → `화면 상태를 읽지 못함: {app_folders_text_in(lang, e)}`, `Unreadable(f)` → `화면 상태를 읽지 못함: {io_text_in(lang, f)}`, `Rejected { kept_as: Some(p) }` → `화면 상태 파일을 쓰지 않음: {까닭}: 옮긴 자리 {p}`, `kept_as: None` → `화면 상태 파일을 쓰지 않음: {까닭}: 옮기지 못해 이번에는 화면 상태를 저장하지 않음` |
| `ui_state_save_failed_text_in` | `화면 상태를 저장하지 못함: {원인}`(계획 7.4의 6). `Io(f)` → `io_text_in(lang, f)`, `PathNotUnicode(p)` → `유니코드가 아닌 경로 {p}` |
| `layout_rejected_text_in(lang, c)` | `창 배치를 되살리지 못함: {c}`. `c`는 셸의 글(같은 언어의 `LayoutTextError::text_in`, 또는 `StateError`의 `Display`) |
| `menu_refused_text_in(lang, l, e)` | `Unavailable { reason }` → `{l}: 쓸 수 없음({reason})`, 그 밖 → `{l}: {e.text_in(lang)}` |
| `more_text_in(lang, n)` | 0이면 빈 글, 아니면 ` 외 {n}건`(`ux.md` 1: "더 있으면 그 수") |
| `StartError::message_in(lang)` | `Fonts(f)` → 키트가 같은 언어로 설명한 글꼴 등록 실패와 네이티브 글꼴 시스템의 응답, `Keymap(t)` → `키를 등록하지 못함: {t}`, `Registration(e)` → `등록하지 못함: {e}`(셸의 글), `Window(t)` → `창을 열지 못함: {t}`(gpui의 글). 보일 창이 없을 때의 글이라 실행 파일이 표준 오류에 쓴다(49.3의 5). 설정 창이 열리지 않을 때의 알림도 `Window(t)`의 글이다(S2-G7) |
| 실행 파일의 경로를 모름(`main.rs`의 비공개 상수, S2-G7) | `실행 파일의 경로를 알 수 없음: {오류의 글}`(49.3의 5) [출발점] |

## 49.15 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 창은 UI 상태 읽기 하나만 기다리고 열린다. 시작의 문제는 창 안의 알림이고, 조용한 실패는 창이 열리지 않는 것 하나다(49.3).
- 조립이 여는 창(주 창, 설정 창)은 모두 `app_window::open` 한 곳을 지나고, 거기서 Windows 11의 바깥 모서리를 둥글게 하지 않는 DWM 속성을 받는다. 그 결과는 창을 여는 데 상관이 없다(「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」).
- 문서 하나에 탭 하나다. 경로로 탭을 정하지 않는다.
- 실패한 저장은 언제나 먼저 셸에 알린다. 그래서 디스크에서 바뀐 파일의 물음은 창을 닫지 않는다(49.5).
- 저장 안 된 글은 재시작을 넘어 남지 않고, 묻지 않고 버려지지 않는다(셸의 `저장 안 함`이나 탭의 `discard_tab`만 버린다).
- 앱은 쓰는 중인 저장과 설정 쓰기, 그리고 UI 상태 쓰기의 답 뒤에만 끝난다. 기다림은 사건으로 끝난다(49.6).
- 알림은 기록에만 남지 않는다. 상태 항목의 낱말은 `ux.md` 3의 것이고 아이콘이 붙는다(49.7, 49.8).
- 없는 것은 없다고 보인다: 읽기 전의 설정은 문제가 아니고 값도 아니다, 훑는 동안의 찾기는 `찾는 중`이다(셸), 이 판이 모르는 갈래는 `이 버전이 모르는 값`과 그 철자다.
- 명령줄과 환경 변수를 읽지 않고, 프로세스를 띄우지 않고, PATH를 찾지 않는다. 그것은 `layers.json`의 금지와 실행 파일의 몇 줄이 지킨다. 시험하지 않는다.

**호출자의 의무.**

- 실행 파일: `AppInputs::new`에 실행 중인 사용자의 앱 폴더를 준다(지어낸 폴더나 지어낸 오류를 주지 않는다). `start`의 `Err`와 `WindowFailed`에 0이 아닌 코드로 끝난다. `Assembly`의 엔티티를 앱이 끝날 때까지 쥔다.
- 시험: 앱 폴더에 스크래치 폴더를 준다(`hbs_workspace.md` 27.9: `AppFolders`의 경로를 기록이나 fixture에 넣지 않는다). 한 앱에서 `start`를 두 번 부르지 않는다: 키 바인딩이 두 번 든다. 다시 시작은 둘째 앱이다(49.16의 시험 틀).
- 앞으로 조립을 넓히는 계약: 뷰는 탭의 지도로만 닿는다, 규칙은 모델·셸·뷰에 둔다, 새 상태 낱말은 `ux.md` 3에 먼저 든다.

**가정하면 안 되는 것**(조립을 넓히는 뒤 단계를 위해).

- 뷰에 탭의 지도 밖으로 닿을 수 있다(`source_view`는 탭으로만 찾는다).
- 조립이 규칙을 갖는다(알림 기록 말고).
- `hbstudio.exe`가 명령줄이나 환경 변수를 읽는다(ST-4): 둘 다 없다.
- 경로가 탭을 정한다. `TabId`의 철자에 뜻이 있다. `TabId`나 `DocumentId`가 저장된다.
- `start`가 돌아왔을 때 창이 열려 있다(`main_window`는 UI 상태가 답한 뒤에 `Some`이다).
- `AssemblyEvent::Quit` 전에 앱이 끝났다, 또는 `Quit` 뒤에 아무 사건도 없다(앱이 끝나는 중의 사건은 남은 entity에 올 수 있다).
- 상태 항목의 글로 상태를 알 수 있다(`StatusKind`를 본다). 시험 플랫폼의 그림이 Windows의 실제 창과 같다.
- 단계 표지(49.17)가 무엇을 답한다.

## 49.16 fixture, 시험 대상, 사례 목록

**fixture**(`src/fixtures/part1.rs`, 행 c1이 썼고 물결 꾸러미는 고치지 않는다. 행 c2는 자기 파일 `fixtures/part2.rs`에 `expected_commands_part2()`를 두었다, 49.26). 뒤에 더한 `fixtures/part3.rs`, `part4.rs`, `english.rs`는 49.1의 표에 있다.

| 값 | 담은 것 | 읽는 쪽 |
|---|---|---|
| `expected_commands()` | `COMMANDS`의 아홉 줄(id, 제목), 그 차례 | S2-G7, S2-G10 |
| `expected_menu()` | `MENU`의 다섯 줄(이름, 명령 id) | S2-G7 |
| `expected_status_items()` | 상태 항목 셋의 id, 등록 차례 | S2-G7 |
| `expected_changed_on_disk()` | 물음의 제목, 덧붙임, 답 셋, 답의 번호(다시 읽기, 덮어쓰기, 처음, 취소), 지어낸 제목 둘과 그 글(`ChangedOnDisk`) | S2-G7 |
| `expected_status_words()` | 49.14의 낱말, 이유, `NOTICES_MAX`(`StatusWords`) | S2-G7 |
| `expected_explorer_after_open(lang)` | `PROJECT_FILES`의 스캔이 끝나면 Tests에서 세 구역이 모두 펼쳐진다. 지정한 언어의 구역 머리와 개수, 프로젝트 상대 경로로 표시된 두 스크립트 파일과 각 파일의 테스트 수를 검사한다 | UIX |

**시험 대상**(`tests/hbstudio.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `support` | 창 없는 시험 틀(행 c2가 넓힌 것은 49.26): `ScratchApp`(스크래치 앱 폴더 둘과 프로젝트 폴더, `write_project`, `project_path`, 설정과 UI 상태 파일의 자리, 읽기와 쓰기, 이름 목록, `finish`), `AppHarness`(시험 앱에서 `Assembly::start`, `settle`, 읽기와 갱신, 상태, 두 창의 운전자, 기록기), `WindowDriver`(창 하나의 그리기, 키 하나, 입력기로 가는 키들, 포커스, `simulate_close`), `record`와 `Recorder`, 문서의 절과 표를 읽는 `section`, `spec_table`, `code_spans`. 다시 시작은 둘째 앱이다: 시험은 `cx_a`와 `cx_b`를 받고 같은 `ScratchApp` 위에 둘째 `AppHarness`를 연다. 그 시험은 `support/tests.rs`(`start`는 단계 표지라 보지 않는다) | 행 c1. 물결 꾸러미는 고치지 않는다 |
| `fixture` | 사본 시험(명령, 메뉴, 상태 항목, 물음, 낱말), 근거 시험(명령의 제목마다 그 문서의 코드 조각, `ux.md` 1의 메뉴 목록과 항목의 차례, `ux.md` 4.7의 물음 표, `ux.md` 1·2.1.2·3·11의 낱말, 49.14의 표), 탐색의 행이 계약 27의 `snapshot_small()`의 깊이 0 항목과 같음 | 행 c1 |
| `surface` | 동작하는 것(49.17): `AppInputs`, `StartError`의 글과 `AssemblyEvent`, 알림 기록의 걸음 표와 찬 기록, 문서·설정 항목의 줄과 종류의 아이콘·색조, 문구 함수마다의 표, 두 크레이트의 한 사실(49.9), 확인할 것 3의 탐침(49.18) | 행 c1 |
| `start`, `finder` | 행 c1: 빈 모듈. S2-G7: 아래 사례 목록과 단계 표지를 보는 시험 | S2-G7 |
| `scenario` | 행 c1: 빈 모듈. S2-G10: 2부의 이은 시나리오(계획 1.2 물결 3) | S2-G10 |

**뒤에 더한 시험 모듈.** `tests/hbstudio.rs`의 모듈은 마흔넷이다(폴더 하나가 `mod.rs`를 가진 모듈 하나다. `tests/measurements/`는 모듈이 아니고 예제 `studio_measure`가 `#[path]`로 읽는다). 위 표의 여섯 밖의 서른여덟은 아래다. 보는 것은 각 `mod.rs`의 머리 주석에서 줄였다. 뒤에 바뀜(FU-RUN2, main `9b3e1bb`): 모듈은 마흔여섯이고 위 표 밖은 마흔이다. 꾸러미 FU-GB의 `fu_gb`(main `af19d08`, 이 표에 빠져 있었다)와 FU-RUN2의 `fu_run2`를 더했다. 뒤에 바뀜(main `b5cd2fa`, 꾸러미 CLEAN-1이 셌다): 모듈은 마흔여덟이고 위 표 밖은 마흔둘이다. 화면 다듬기 UIX의 `uix`와 꾸러미 KEY-G1의 `key_g1`이 이 표에 빠져 있어 더했다.

| 모듈 | 보는 것 | 이 문서의 절 |
|---|---|---|
| `stage3` | 3부의 조립 시나리오 | 49.31 |
| `run` | 엔진 입력과 이은 3단계 실행 | 49.33 |
| `stage4` | DUT 프로필 폼의 저장된 값 대조와 벤치 권한의 다시 확인, 이미 있는 자리를 거절하는 환영 예제, 두 창의 안전 키와 연결된 창 닫기, 상태 표시줄의 고르기와 배선 바꿈 | 「4단계 창 조립 계약」, 49.22 |
| `stage6` | 패널의 사건에서 대본 ACP 프로세스까지 | 「6단계 조립」 |
| `lang` | S7-LANG2의 표가 적은 화면 글을 두 언어로 | 「7단계 · 두 언어의 화면 글」 |
| `test_formats` | 형식 보기 전환과 가져오기·내보내기의 같은 변환 | 없음 |
| `ui_corner` | 주 창의 각진 상자(ADR 0046)와, 설정 창에서 둥근 것이 설정 11 토글의 스위치(바탕과 손잡이)뿐이고 그 반경이 ADR 0050의 값임 | 없음 |
| `win_corner` | 제품 코드가 여는 창이 모두 바깥 모서리를 각지게 하는 한 곳을 지남(ADR 0049) | 「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」 |
| `bb_fg` | 검토 BB-X의 G 몫. `ledger`: 통전 기록부 읽기의 차례(BB-X-4) | 「연결 없이 안전 상태로」 |
| `aic_a` | AI 조작이 제안한 새 파일이 변경 검토를 지남 | 「AI 조작의 조립」 |
| `aic_f` | 조작이 주는 사실이 화면의 값과 같음 | 「AI 조작의 조립」 |
| `aic_p` | AI 조작이 사람의 길로 감(실제 조작 서버 `hbs_control_mcp.exe`) | 「AI 조작의 조립」 |
| `aic_stale` | 새 파일 제안의 행이 분석이 읽는 입력의 바뀜으로 `낡음` | 「AI 조작의 조립」 |
| `fx_ai` | 오른쪽 대화와 가운데 검토, step 범위와 열지 않은 파일의 첨부 | 「대화와 검토의 자리, step 범위와 열지 않은 파일의 첨부」 |
| `fx_ai2` | 앞 턴의 사본 위에서 일하는 다음 요청 | 「앞 턴의 사본 위에서 일하는 다음 요청」 |
| `fx_ask2` | 사람의 줄의 물음과 답(실제 `hbs.exe`, `hbs-sim.exe`) | 「사람의 물음과 답」 |
| `fx_auth` | 문맥 메뉴, 키워드 줄의 값 폼, `파일: 새 테스트`의 골격, 폴더마다의 마지막 선택 | 49.10.1, 49.11.2 |
| `fx_brk` | 중단점 목록 | 49.11.3 |
| `fx_lane` | 단계 카드의 창 레인, 다이어그램의 축, 이동의 `소속 바뀜` 줄 | 없음 |
| `fx_live` | 멈춘 자리의 들여다보기(실제 엔진의 디버그 실행) | 「멈춘 자리의 들여다보기」 |
| `fx_meas` | 줄 단위 CSV 내보내기의 팔레트 명령 | 49.11.1.2 |
| `fx_mon` | 모니터의 고르기와 효과 등급 | 없음 |
| `fx_newprj` | 환영 쪽과 팔레트의 `새 프로젝트` | 49.22.1 |
| `fx_prj` | `문제: 프로젝트 검사` | 49.31.2 |
| `fx_replay` | 계획 재생 | 「계획 재생」 |
| `fx_res` | 결과 흐름의 명령과 [결과 보기] | 49.11.1.1 |
| `fx_safe` | 앞 세션이 남긴 통전 채널과 연결 없이 안전 상태로 | 「연결 없이 안전 상태로」 |
| `fx_simmon` | 시뮬레이션 실행의 모니터 | 「시뮬레이션 실행의 모니터」 |
| `fx_start` | 실행 설정의 파일, 태그, DUT 프로필, 이미지 파일이 실제 엔진에 닿음 | 49.33.2 |
| `fx_ui1` | 작성 화면의 결함(FX-UI1) | 「작성 화면의 고침」 |
| `fx_ui1b` | 작성 화면의 나머지 | 「꾸러미 FX-UI1b (물결 2)」 |
| `fx_ui2` | 실행·결과·벤치·AI 화면의 이음(재시작을 지난 수락 기록, 다시 실행의 확인, 거절된 안전 상태로 같은 것) | 49.33.1, 「안전 상태로와 남은 통전의 알림, 허가의 테스트 묶음」 |
| `fx_ui2b` | 도는 회차가 실행 바이트의 계획에서 반복의 합을 보임 | 49.33.1 |
| `fx_ui2c` | 거절된 팩·벤치 요청이 창의 언어로 호스트의 이유를 보임 | 없음 |
| `fx_ui2d` | 결과 패널 단추의 팔레트와 멈춘 실행의 결과 | 49.11.1 |
| `fx_ui2e` | 단계 보기의 [n줄로 가기]와 기록 판정 낱말의 한 표 | 49.31.1 |
| `fx_ui3` | 화면의 나머지(가운데 탭의 검토, 팔레트의 가용성, 사전 점검의 거절 낱말, 모니터의 가드 등급) | 49.11.3, 49.31.2, 「FX-UI3 · 검토의 자리」 |
| `fx_wiz` | 벤치 패널의 [탐색], 벤치 쪽의 탐색·신원 확인·연결, 고른 뒤 이어지는 누름 | 「꾸러미 FX-UI1b (물결 2)」의 4 |
| `fu_gb` | 조립의 명령을 셸의 키에 묶음 | 「꾸러미 FU-GB: 시작한 쪽의 글, 셸 키에 묶은 명령, 시험 도움의 폴더」 |
| `fu_run2` | 실행 패널이 모니터의 레지스트리를 받아 벤치 값의 검증 수준을 보임 | 「멈춘 자리의 들여다보기」 |
| `uix` | 장면 도구(예제 `uix_scenes`)와 나눠 쓰는 관찰을 창 없는 플랫폼에서: 멈춤과 모니터가 같은 실행, 확대한 모니터 띠, 결과 장면의 기록 고르기, 검토 장면 | 「패널과 문서 도구의 조립 (ADR 0054)」 |
| `key_g1` | 카탈로그와 키 표의 손 사본, 적용 함수와 그 거절, 시작에서 읽는 키 파일, 잠긴 키의 네 경우, 벤치 다시 실행의 확인 | 「계약 변경 KEY-C: 카탈로그, 적용 함수, 키 정책 표, 키 목록 (ADR 0064, 0065)」 |

**사례 목록**(S2-G7이 `tests/start/`와 `tests/finder/`에 시험으로 쓴다, 계획 G-15, 1.2 물결 2). 프로젝트는 `ScratchApp::write_project`로 쓰고 앱 폴더는 스크래치다. 기다림은 `settle`(`run_until_parked`)이고 sleep이 없다.

- **시작.** 훑는 동안(`Scanning`) 셸의 틀이 그려지고 탐색은 `찾는 중`이지 `열린 폴더 없음`이 아니다(PF-5). UI 상태를 읽기 전에는 창이 없고(`main_window`가 `None`), 읽은 뒤에 있다. 앱 폴더를 모르는 `AppInputs`(`Err`)도 창을 열고 알림 하나와 설정 항목 `쓸 수 없음(…)`을 보인다. 거절된 UI 상태 파일과 셸이 거절한 배치 글은 기본 배치와 알림 하나이고, 거절된 배치 글은 다음 끝내기 뒤에도 파일에 있다(`layout_rejected`).
- **폴더와 문서.** `open_folder` 뒤 탐색의 행이 `expected_explorer_after_open(lang)`이다. 기본 Tests에서 테스트가 있는 파일 행의 `enter`는 그 아래 테스트를 펼친다. 테스트 선언이 없는 `tests/notes.hbt`는 파일 행의 `enter`로 탭이 열린다(`Shell::tabs()`). 원문 뷰의 기록이 첫 줄을 보인다. 같은 파일을 다른 철자로 청하면 그 탭이 활성이 되고 둘째 탭이 열리지 않는다. 열지 못한 파일은 알림이고 탭이 없다.
- **저장.** 입력이 탭의 저장 안 됨을 켜고 문서 항목이 `저장 안 됨`이다. `ctrl-s`가 `저장 중`, 그다음 둘 다 아님. 파일 바이트가 기대와 같다. 실패한 저장은 `저장 안 됨`을 남기고 원인을 보인다. 곧바로 돌려준 `Err`(`InProgress`)는 알림이다.
- **디스크에서 바뀐 파일.** 물음과 그 글(fixture), 답마다의 결과: `다시 읽기`(글이 디스크의 것, 되돌리기로 앞 글), `덮어쓰기`(파일이 문서의 바이트), 그 사이에 또 바뀌면 다시 물음, `취소`(그대로 `저장 안 됨`).
- **창 닫기.** 저장 안 된 탭이 있으면 한 번 묻고 답마다의 결과. 특히: 저장이 거절되는 탭 하나(`ChangedOnDisk`, 또는 `Err(InProgress)`)와 함께 `모두 저장`이면 물음이 뜨기 전에 걸린 닫기가 끝나고, `다시 읽기`도 `취소`도 창을 닫지 않고 편집을 잃지 않는다. 앱은 UI 상태 쓰기가 답한 뒤에만 끝난다: 쓰기의 결과 사건 전에 `AssemblyEvent::Quit`이 없다(`run_until_parked`만으로는 보이지 않는 차례다). UI 상태를 쓰지 못하면 창이 남고 알림, 다음 닫기는 다시 쓰지 않고 끝난다. 쓰는 중인 저장은 `저장 안 함` 뒤에도 끝까지 기다린다.
- **다시 시작.** 같은 앱 폴더로 둘째 앱을 열면 폴더, 탭, 배치가 되살아나고 저장 안 된 글은 없다. 사라진 파일과 폴더는 알림 하나씩이다.
- **상태 항목.** 문서 항목의 조합(저장 안 됨, 저장 중, 둘 다, 저장하지 못함), 설정 항목의 문제마다와 그 차례·수, 메시지 항목의 활성(본 것이 되고 다음이 보임). 알림 기록의 규칙 자체는 `surface/notices.rs`가 본다.
- **명령과 메뉴.** `COMMANDS`의 줄마다 그 제목으로 등록되었다(그것만 등록되었다고 보지 않는다, 계획 G-16). 연 폴더가 없으면 `파일: 파일 찾기`와 `프로젝트: 새로 고침`이 `쓸 수 없음(열린 폴더 없음)`, 활성 문서 탭이 없으면 편집기 명령이 `쓸 수 없음(열린 문서 탭 없음)`. 메뉴 항목이 그 명령을 돌리고, 돌지 못하면 알림.
- **파일 찾기**(`finder`). `ctrl-p`가 찾기를 연다. 입력기로 친 글이 셸의 규칙으로 거르고 순위를 매긴다. `enter`가 파일을 탭에 열고 그 뷰에 포커스를 준다. 이미 연 파일의 둘째 `ctrl-p`는 그 탭을 활성으로 한다. `escape`가 포커스를 돌린다. 훑는 동안 `찾는 중`. `FINDER_RESULTS_MAX`보다 많으면 `더 있음`의 줄. 폴더가 없으면 그 명령이 꺼져 있고 이유가 보인다.
- **설정 창.** `ctrl-,`(셸)가 둘째 창을 연다. 그 창의 `escape`가 그 창만 닫는다. 주 창을 닫으면 설정 창도 닫힌다. `설정 파일 열기`가 주 창에 `settings.toml`을 열고, 그 문서의 저장 뒤 설정을 다시 읽는다.
- **모양.** 설정의 바뀜이 두 창의 모양에 들고, `Unset`, `Unknown`, `Invalid`는 기본값으로 그린다.

## 49.17 이 단계의 자리와 S2-G7, S2-G10의 몫

행 c1의 자리는 계획 G-1의 단계 표지 `StartError::NotInThisStage`(글 `이 단계에 없음`)였다. 꾸러미 S2-G7이 본문을 쓰고 그 갈래를 지웠다. 그 갈래를 보던 시험은 없었다(행 c1은 `start`를 부르지 않았다. 결정 9절). S2-G7의 `tests/start/`와 `tests/finder/`가 새 동작을 본다. 아래 표는 두 몫의 기록이다.

| 표면 | 행 c1의 본문 | S2-G7 |
|---|---|---|
| `AppInputs` | 동작한다 | - |
| 명령, 메뉴, 이유, 상태 항목의 id와 낱말, 물음의 문구, 문구 함수 | 동작한다 | 등록과 쓰임. `open_error_text`의 두 원인과 `app_folders_text`의 `NoCall`(49.14) |
| `StatusKind`, `StatusLine`, `StatusFrame`, `document_status`, `settings_status`, `more_text` | 동작한다 | 항목 셋의 `Render` 엔티티(`items.rs`) |
| `NoticeLevel`, `Notice`, `NoticeLog` | 동작한다 | 알림을 넣고 항목이 그린다 |
| `StartError`, `AssemblyEvent`, `Models`와 접근자 | 값과 접근자가 동작한다 | `StartError::NotInThisStage`를 지웠다 |
| `Assembly::start` | 표지: `Err(StartError::NotInThisStage)`. 아무것도 설치하지도, 짓지도, 읽지도 않았다 | 49.3~49.13 |
| `Assembly`의 접근자 | 쥔 것을 준다(`Assembly`가 아직 없었다) | 채운다 |
| `open_folder` | 프로젝트에 묻는다 | 최근 폴더, 세션, 제목 |
| `open_document` | 표지: 아무것도 하지 않았다 | 49.4 |
| `main.rs` | 표지: 0이 아닌 코드로 곧바로 끝났다 | 49.3의 5 |

- S2-G7이 고친 것은 `src/*.rs`, `tests/start/**`, `tests/finder/**`, 그리고 지시가 범위에 더한 이 문서와 `ux.md`다(결정 17절: 없앤 골격과 정한 읽기를 이 문서에 적는다). `src/fixtures/**`, `tests/hbstudio.rs`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`는 고치지 않았다.
- S2-G7이 시험하지 않은 것: 잘린 훑기의 파일 찾기(`incomplete`의 줄. 훑기의 상한이 `ScanLimits::PRODUCT`의 50 000개라 시험이 그만큼 쓰지 않는다. 줄의 꼴은 셸의 시험이 본다), 테마 모드가 창에 드는 것(시험 플랫폼에서 키트의 모양 엔티티를 공개 표면으로 읽을 길이 없다. 글꼴 크기는 본다. S2-RF-G가 그린 테마의 기록과 시험을 더했다, 49.30의 4), 제목 표시줄의 글(셸의 기록에 없다), 실행 파일(빌드만 한다). 셋째까지는 소유자 화면 확인표에 오른다.
- S2-G7은 세 뷰의 본문(S2-G2, S2-G5, S2-G6)과 셸의 본문(S2-G4)과 작업공간 1b(S2-G3b) 뒤에 시작한다(계획 3.2). S2-G10은 행 c2(S2-CGc2)와 S2-G9 뒤다. S2-G7 → S2-G10의 쌍에서 S2-G7의 시험은 `COMMANDS`와 패널 `탐색`이 등록된 전부라고 보지 않고, `Test` 대상에 대해 "문서가 열린다" 밖을 보지 않는다(계획 G-16, 10.2).

## 49.18 확인할 것 1과 3 (계획 9절의 탐침)

**확인할 것 1: `gpui_platform`이 `layer: exe, gpui: all` 크레이트의 일반 의존으로 gate의 `layers` 단계를 지나는가. 답: 그렇다.** 근거는 이 꾸러미의 핵심 gate다: 행 1이 `crates/hbstudio/Cargo.toml`의 `[dependencies]`에 `gpui_platform.workspace = true`를 넣었고(뿌리의 `gpui_platform`은 `gpui`와 같은 고정 커밋의 git 의존), 그 커밋과 이 행의 커밋에서 `layers` 단계가 통과했다(보고서의 gate 출력). `layers.json`은 `hbstudio`만 `gpui: all`이고 셋째 쪽(`zed.direct`)이 `gpui_platform`을 Zed의 직접 의존으로 받는다. 정책을 고치지 않았다. 행 c1의 `main.rs`는 `gpui_platform`을 부르지 않았다(단계 표지, 49.17). S2-G7의 `main.rs`가 `gpui_platform::application()`을 부른다. 의존은 이미 선언되어 있어 매니페스트를 고치지 않았다.

**확인할 것 3: `TestAppContext`에서 둘째 창을 열고 다룰 수 있는가. 답: 그렇다. 그래서 OD-17은 (a)다: 설정 화면은 둘째 창이다.** 시험은 `surface/probe.rs`의 `probe_check_3_a_second_window_opens_and_is_driven_beside_the_main_window`다.

- 주 창은 조립이 여는 것처럼 연다: 셸, 설정 창, 키트의 키를 그 차례로 설치하고, `PreparedLayout::prepare`의 `window_options`로 `App::open_window`, 그 안에 빈 등록의 `Shell`.
- 둘째 창은 명령의 실행처럼 앱의 갱신에서 `App::open_window(WindowOptions)`로 연다. 제 `UiAppearance`와 키트 `TextInput`을 뿌리로 둔다(설정 창의 뿌리는 S2-G6까지 단계 표지라 쓰지 않았다). 창이 둘이고 id가 다르다.
- 둘째 창의 `VisualTestContext`로: 창을 활성으로 하고, 그리고, 칸에 포커스를 주고, 입력기로 친 `abc`가 그 칸의 값이고 사건 셋이 온다. 둘째 창에서 친 `ctrl-shift-p`(셸의 키)는 주 창의 셸에 닿지 않는다(층 없음).
- 주 창도 그대로 다룬다: 활성으로 하고 `ctrl-shift-p`가 팔레트를 열고, 거기서 친 글은 둘째 창의 칸에 가지 않고, `escape`가 닫는다. 한 앱이므로 한 창의 엔티티를 다른 창의 문맥에서 읽는다.
- 앱이 둘째 창을 닫는다(`Window::remove_window`): 창이 하나가 되고 그것이 주 창이며 셸이 그대로다.
- 실제 Windows의 두 창(활성 전환, 작업 표시줄, 시스템 닫기)은 소유자 화면 확인표에 오른다.

## 49.19 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 c1이 정했다).

1. **`start`는 `Result<Entity<Assembly>, StartError>`이고 `Assembly`는 엔티티다**(계획: `Result<Assembly, StartError>`, `open_folder(&self, …, cx: &mut App)`). 조립은 바뀌는 상태(탭의 지도, 알림 기록, UI 상태가 답한 뒤에야 생기는 창)를 쥐고 사건을 낸다. gpui에서 그 둘은 엔티티의 일이다(AGENTS 11, 계획 G-10). 그래서 `open_folder`와 `open_document`는 `&mut self`와 `Context<Self>`를 받고, 접근자는 `cx` 없이 쥔 것을 준다.
2. **`StartError`에 `Keymap`과 `Registration`을 더했고 `Window`는 사건으로 온다**(`AssemblyEvent::WindowFailed`). 창은 UI 상태가 답한 뒤에 열리므로(계획 7.4의 1) `start`가 돌아올 때 창의 실패를 알 수 없다. `start`의 동기 부분이 실패할 수 있는 것은 키트의 보호와 셸의 등록이다(둘 다 `Result`이고 `unwrap`하지 않는다).
3. **`AssemblyEvent::Quit`을 더했다.** 시험 플랫폼의 `App::quit`은 아무것도 하지 않아서, "UI 상태 쓰기의 답 전에는 끝나지 않는다"(계획 7.4의 6, 8.2)를 시험이 볼 길이 사건뿐이다.
4. **`MENU`는 `[(&str, &str); 5]`(이름, 명령 id)다**(계획: `[&str; M]`). 메뉴는 팔레트의 명령을 id로 돌리므로 쓸 수 있음과 동작이 팔레트와 같다. `저장`은 셸의 `COMMAND_TAB_SAVE`, `종료`는 `창: 닫기`다.
5. **명령 id 일곱**(`hbstudio.` 접두어)과 이유의 낱말 넷, 설정 파일 열기가 꺼지는 때(폴더를 모름, 아직 읽지 않음, 파일 없음)를 정했다. 계획은 제목만 적었다.
6. **상태 항목의 값과 함수**(`StatusKind`, `StatusLine`, `StatusFrame`, `document_status`, `settings_status`)와 문구 함수를 행 c1에서 본문까지 썼다. 계획은 글자와 규칙만 적었다. 작업공간의 실패 값에 `Display`가 없어 보이는 글을 이 계약이 정해야 했고(계획 2.3의 "notice", `hbs_workspace.md` 27.2), 그 글을 물결 꾸러미가 지어내지 않게 하려고 함수로 고정하고 표로 시험했다.
7. **`NoticeLog`의 본문과 그 표 시험을 행 c1이 썼다**(계획: 표 시험은 S2-G7). 순수한 값이고 규칙이 계획 7.4의 7에 다 있어, 행 c1의 `surface`에 두면 물결 꾸러미가 고칠 수 없는 자리에서 규칙이 고정된다. S2-G7은 알림을 넣고 그리는 쪽을 시험한다.
8. **설정 항목의 넷째 문제의 낱말**: 계획은 문제 넷에 낱말 셋(`설정 파일 오류`, `잘못된 설정: {키}`, `설정이 저장되지 않음`)을 적었다. `changed_on_disk`에는 설정 창의 같은 거절의 글 `디스크의 설정 파일이 바뀜`을 썼고, `{키}`는 설정 창의 항목 이름이다(설정 창의 `잘못된 설정: …` 배너와 같다). `설정이 저장되지 않음`에도 `: {이름}`을 붙였다. 폴더를 모르는 파일은 계획 7.4의 1대로 `쓸 수 없음(이유)`다.
9. **곧바로 돌려준 저장의 `Err`는 알림이다**(계획 7.4의 4: "the cause in the status item"). 그 `Err`는 문서의 스냅샷을 바꾸지 않으므로 문서 항목에 들 자리가 없다. 상태 표시줄의 메시지 항목에 든다.

**읽기**(주도 세션이 받아들이거나 고친다).

1. 물음이 `OverlayOpen`으로 뜨지 못하면 알림이 남고 다음 저장에서 다시 묻는다(49.5의 5).
2. 설정 창만 닫는 것은 앱을 끝내지 않는다(49.6의 4).
3. 이미 열린 설정 창의 `설정: 설정 열기`는 그 창을 활성으로 한다(49.11).
4. `파일: 새 문서`와 `프로젝트: 폴더 열기`는 늘 쓸 수 있다(경로 창이 고른다).
5. 경로 창을 고르지 않고 닫으면 아무 일도 없다.
6. 파일 찾기의 `detail`이 빈 글(뿌리의 파일)이면 `None`이다(셸의 `FinderItem::detail`은 `Option<OneLine>`이다).
7. 시작에서 모델 엔티티가 등록보다 먼저다(49.3의 1). 창이 열리기 전에 하는 일은 계획의 것과 같다.

**주도 세션에 묻는 것.**

1. **[출발점]의 글을 `ux.md`에 적을지**(문서 꾸러미): 49.14의 문구 함수 전부(열기, 다시 읽기, 새 문서, 저장, 폴더, 앱 폴더, UI 상태, 배치, 메뉴의 글), `외 {n}건`과 `버린 알림 {d}건`의 꼴, 설정 항목의 넷째 낱말과 `: {이름}`, `설정 파일 없음`, 상태 항목의 아이콘과 색조(49.7의 4), `NOTICES_MAX`의 값.
2. **`ux.md` 1의 상태 항목 문장**: "메시지" 항목에 "메뉴가 돌리지 못한 명령"과 "곧바로 거절된 저장"을 더할지(49.8, 49.19의 9).
3. **소유자 화면 확인표 1차**에: 상태 항목 셋의 모양과 툴팁, 알림의 활성, 디스크에서 바뀐 파일의 물음, 설정 창(둘째 창)의 열기와 닫기와 활성 전환, 경로 창, 세션 복원, 창이 뜨기까지.
4. **`COMPLETION_ITEMS_MAX`의 사실 시험**(계획 7.4의 8)은 그 이름이 들어오는 행 b 뒤라 이 행에 없다. 행 c2가 `surface/facts.rs`에 더했다(49.24).

**S2-G7의 읽기**(꾸러미 S2-G7이 본문을 쓰며 정한 것. 그 지시: 없앤 골격과 정한 읽기를 이 문서에 적는다. 주도 세션이 받아들이거나 고친다. [출발점]인 것은 소유자 화면 확인표 1차에 오른다).

1. **패널 `탐색`의 id**는 `hbstudio.panel.explorer`다 [출발점]. 계약이 정하지 않았다. 셸이 배치 상태의 왼쪽 영역의 활성 패널로 저장한다. 보이는 낱말이 아니다.
2. **파일 찾기의 자리 문구와 맞는 것이 없을 때의 글**은 `파일 찾기`와 `일치하는 파일 없음`이다 [출발점](49.14의 표). 계약, `ux.md`, 참고서가 정하지 않았고 `FinderSpec`이 둘을 요구한다. 팔레트와 설정 창의 꼴을 따랐다.
3. **뿌리를 나열하지 못한 폴더**(`ProjectState::Failed`). `파일: 파일 찾기`는 `쓸 수 없음(읽지 못함)`이다(탐색의 `EXPLORER_UNREADABLE`. 시스템의 글은 탐색의 행과 알림이 보인다). 찾기가 떠 있는 동안 다시 훑기가 실패하면 목록 없이 `incomplete`로 같은 낱말을 준다: "맞는 것 없음"으로 보이지 않으려는 것이다. `프로젝트: 새로 고침`은 그 폴더를 다시 훑을 수 있다. 실패한 훑기마다 알림 `folder_failed_text`다(세션의 폴더만이 아니다).
4. **알림 하나.** 앱 폴더를 모르면 UI 상태의 답(`NoFolder`)은 따로 알림을 만들지 않는다: 시작의 앱 폴더 알림이 같은 원인을 말한다(49.16 "알림 하나").
5. **둘째 원인**(ER-4)은 49.14의 꼴로 같은 알림에 든다: 앱 폴더의 폴더와 시스템의 글(결정 25절의 3), UI 상태 저장소의 `kept_aside_failure`와 `write_failure`(`hbs_workspace.md` 27.23의 호출자의 의무). `app_folders_text`, `ui_state_load_text`, `ui_state_save_failed_text`의 글은 그대로다(그 표 시험이 `surface`에 있다). 앱 폴더의 둘째 원인을 공개 글 함수로 두지 않았다(결정 25절의 3).
6. **화면이 없는 배치.** `PreparedLayout::for_app`이 `NoUsableDisplay`이면 창을 열 수 없다: `WindowFailed(StartError::Window(셸의 글))`이고 앱이 끝난다(49.3의 4와 같은 길).
7. **상태 항목.** 줄마다 키트의 `StatusLabel`(아이콘, 색조, 글)이고 줄의 폭은 키트의 툴팁 최대 폭에서 잘린다. 줄 위의 툴팁은 키트의 `Tooltip`으로 그 줄의 전체 글이다 [출발점]. 항목은 줄이 있을 때 누르기와, 포커스가 있을 때 `enter`와 `space`(키트 단추의 키)로 활성이 된다. 문서 항목의 활성은 아무것도 하지 않는다(계약이 정하지 않았다). 시험은 항목의 `debug_selector`(`hbstudio-status-document`, `-settings`, `-message`)로 자리를 찾아 누른다.
8. **쓰는 중에 닫힌 탭.** `Documents::close`는 저장이 도는 문서를 거절한다(`CloseError::Saving`). 조립은 탭을 먼저 지우고, 그 저장이 끝나면(`Saved`든 `SaveFailed`든) 문서를 닫는다. 그사이 같은 문서를 다시 열면 닫지 않는다. `SaveFailed`이면 닫기 전에 그 실패가 알림이다(49.5의 7, 꾸러미 S2-RF-G).
9. **창보다 먼저 열린 문서**(`open_document`가 UI 상태의 답 전에 불림)는 창이 열린 뒤 탭이 된다.
10. **세션의 문서는 하나씩** 연다: 앞 문서의 답(`Opened`나 `OpenFailed`) 뒤에 다음을 연다. 배경의 읽기가 끝나는 차례와 상관없이 탭이 세션의 차례이도록 하려는 것이다. 활성 문서는 세션이 저장한 경로로 그 세션의 문서 가운데에서 찾는다(조립이 서로 다른 철자를 견주는 일은 없다).
11. **`layout_rejected`.** 이번 시작에서 셸이 거절한 글이 있으면 그 글이고, 없으면 불러온 파일의 `layout_rejected`를 그대로 다시 쓴다. 두 시작이 잇달아 거절하면 앞 글은 뒤 글로 바뀐다(칸이 하나다).
12. **기다리는 동안의 편집**(49.6의 2.2). 닫기가 확정될 때 열린 문서의 판을 기억하고, 기다림이 끝났을 때 저장 안 됨이면서 그 판과 다른 문서가 있으면 멈춘다. `저장 안 함` 뒤의 저장 안 된 탭(판이 그대로)은 멈추게 하지 않는다.
13. **끝낼 때 닫는 문서**는 남은 문서 전부다(쓰기가 모두 끝난 뒤라 닫기가 거절되지 않는다). 그 뒤 설정 창, 주 창을 지우고 `Quit`, `App::quit`이다. 실제 Windows에서는 마지막 창이 닫힐 때 gpui도 앱을 끝낸다.
14. **새 문서의 경로 창**은 연 폴더에서 열린다. 폴더가 없으면 빈 경로를 주어 시스템이 처음 자리를 고른다.
15. **설정 창의 창 옵션**은 gpui의 기본이다(자리, 크기, 제목 없음) [출발점]. 계약이 정하지 않았다. 열지 못하면 알림 `창을 열지 못함: {gpui의 글}`이다.
16. **`설정 파일 열기`의 두 길.** 명령은 쓸 수 있을 때만 돈다(49.11의 표). 설정 창의 단추(`OpenFileRequested`)는 쓸 수 없는 파일의 배너에만 있으므로 폴더를 알면 곧바로 연다. 폴더를 모르면 알림 `설정: 설정 파일 열기: 쓸 수 없음(설정 폴더를 알 수 없음)`이다.
17. **알림의 수준**(49.8): 원문 뷰의 `Rejected`, 탐색의 `FilterRejected`, 셸의 `QueryRejected`, 설정 창의 `FieldRejected`(꾸러미 S2-RF-G), 메뉴의 `Unavailable`, 새로 고침과 창 닫기와 파일 찾기의 거절은 `Warning`이고 그 밖은 `Error`다.
18. **실행 파일의 글**은 표준 오류에 쓴다(49.3의 5).

## 계약 49 행 c2 추가: 조립 2부의 표면

이 절은 행 c2(꾸러미 S2-CGc2)의 몫이다. 계약 27 행 b의 레지스트리 공급과 분석(`hbs_workspace.md` 27.29~27.37), 원문 뷰 2부의 표면(`hbs_view_source.md` 9절) 위에 선다. 본문은 꾸러미 S2-G10이 썼다(49.27, 49.29). 1부의 표면과 동작은 바뀌지 않는다(계획 G-14): 팩 자리가 없는 입력의 조립은 1부의 조립이다.

- **근거.** 계획 7.4절(1의 "from part 2 `개요` left", 2, 7, 8, 10의 `COMMANDS_PART2`, 스케치의 "row c2"), 8.1절, 8.2절, 10.2절의 S2-G10 행, cut-11, cut-25, 결정 13절("To S2-CGc2"), 26절, 27절, `ux.md` 1절, 4.8절.
- **상태.** 행 c2가 표면(`AppInputs::with_pack_places`, `pack_places`, `Models::registries`, `Models::analysis`, `COMMANDS_PART2`와 그 id 넷), 팩 자리가 있을 때 두 서비스를 짓는 일, fixture(`fixtures/part2.rs`), 시험 틀의 넓힘, 두 크레이트의 한 사실의 시험을 썼다. 등록과 연결은 S2-G10이 썼다(49.27, 49.29).

### 49.20 들어오는 것과 모델 (행 c2)

```rust
impl AppInputs {
    pub fn with_pack_places(self, places: PackPlaceInputs) -> AppInputs;   // 두 번 부르면 뒤의 것
    pub fn pack_places(&self) -> Option<&PackPlaceInputs>;                  // 준 그대로. 없으면 None
}
impl Models {
    pub fn registries(&self) -> Option<&Entity<Registries>>;               // 팩 자리가 있을 때만 Some
    pub fn analysis(&self) -> Option<&Entity<Analysis>>;                   // registries()와 함께 Some
}
```

1. **두 서비스.** `start`는 입력에 팩 자리가 있으면 1부의 모델 여섯 뒤에 `Registries::new(자리, Project, Documents)`와 `Analysis::new(Documents, Project, Registries, WorkspaceContext)`를 짓는다(49.3의 1. 서비스가 따르는 것보다 뒤다). 없으면 짓지 않고 두 접근자가 `None`이다: 지어낸 자리로 레지스트리를 짓지 않는다(AGENTS 2.7). 창은 그 둘을 기다리지 않는다: 여전히 UI 상태 읽기 하나만 기다린다(49.3의 2, PF-5).
2. **실행 파일의 의무**(S2-G10이 썼다). `main`은 `app_places(실행 파일)`의 `product_packs`로 `PackPlaceInputs::new`를 지어 `with_pack_places`로 준다. 사용자 팩 자리는 2단계에 읽지 않는다(`hbs_workspace.md` 27.30의 2). 시험은 스크래치의 제품 자리를 준다(지시: 실제 사용자 폴더와 사용자 팩 자리를 쓰지 않는다).
3. **팩 자리가 없는 조립.** 1부의 시험이 그렇다. 원문 뷰는 분석 서비스 없이 짓고(언어 도움이 없는 1부의 뷰, `hbs_view_source.md` 9.2), 개요 패널을 등록하지 않는다(49.22). 그 둘은 조립의 짓는 차례의 일이고 규칙이 아니다(G-9).

4. 3단계에 팩 자리를 주지 않은 조립도 3부 명령을 등록한다. 부르면 `쓸 수 없음(<실제 까닭>)`을 보인다. 팩 자리를 받지 않았거나 더 구체적인 원인이 있으면 그것을 쓴다.
5. 이 조립에는 원문만 있다. 분석이 필요한 단계·다이어그램 보기와 명령·문제 패널을 만들지 않는다(판정 54).

### 49.21 2부의 명령 (계획 7.4의 10)

`COMMANDS_PART2`(`commands_part2.rs`, 자기 파일). S2-G10이 `COMMANDS` 뒤에 이 차례로 등록한다.

| id | 제목 | 하는 일 | 쓸 수 없을 때 |
|---|---|---|---|
| `COMMAND_EDITOR_COMPLETIONS` (`hbstudio.editor.show_completions`) | `편집기: 완성 보이기` | 활성 탭 뷰의 `perform(EditorAction::ShowCompletions)` | 활성 문서 탭이 없음: `열린 문서 탭 없음`(셸의 `UNAVAILABLE_NO_DOCUMENT_TAB`) |
| `COMMAND_EDITOR_QUICK_FIX` (`hbstudio.editor.quick_fix`) | `편집기: 빠른 수정` | `perform(EditorAction::ShowQuickFixes)` | 같다 |
| `COMMAND_EDITOR_NEXT_DIAGNOSTIC` (`hbstudio.editor.next_diagnostic`) | `편집기: 다음 진단` | `perform(EditorAction::NextDiagnostic)` | 같다 |
| `COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC` (`hbstudio.editor.previous_diagnostic`) | `편집기: 이전 진단` | `perform(EditorAction::PreviousDiagnostic)` | 같다 |

- 제목은 `ux.md` 4.8의 "팔레트의 명령"이다. 키(`ctrl-space`, `ctrl-.`, `f8`, `shift-f8`)는 키트의 `LANGUAGE_KEYMAP`이고(`hbs_ui.md` 28.6) 조립은 키를 묶지 않는다.
- 편집기 명령은 1부의 것과 같이 `CommandContext::active_tab`으로 탭의 지도에서 뷰를 찾는다(49.11). 뷰의 `Err`(`ShowQuickFixes`의 `Editor(NoFixUnderCaret)` 같은 것)는 알림이다. 2부에서는 명령이 돈 뒤 포커스가 셸이 돌려준 곳이다. 3부의 명시적 완성은 원문 하위 보기를 활성화하고 편집기에 포커스를 먼저 준다(49.31의 4). 뷰는 명시적 완성 요청을 포커스와 상관없이 묻고, 그 목록은 답이 올 때 편집기에 포커스가 있을 때만 메뉴가 된다(`hbs_view_source.md` 9.5의 1과 2, S2-RF-G가 고쳤다. 49.30의 5).
- 분석 서비스가 없는 조립(49.20의 3)에서도 등록한다: `편집기: 완성 보이기`는 뷰의 알림 `완성: 쓸 수 없음(분석이 이어지지 않음)`이 된다. 명령을 빼지 않는다(`ux.md` 2.1.2).

### 49.22 개요 패널 (계획 7.4의 1, OD-7)

1. **등록.** 모델에 분석이 있으면 S2-G10이 패널 `개요`(`hbs_view_source::OUTLINE_TITLE`)를 왼쪽 영역에 `탐색` 다음으로 등록한다. id는 `hbstudio.panel.outline`이다 [출발점](탐색의 `hbstudio.panel.explorer`와 같은 꼴, 49.19의 S2-G7의 읽기 1). 셸이 배치 상태에 그 id를 저장한다. 공장은 `OutlineView::new(원문 뷰와 같은 SourceServices, 그 창의 UiAppearance, 탭 순서, …)`다.
2. **사건.** `OutlineEvent::Refused(글)`은 알림 `Warning`이다. 패널의 활성은 `Navigator::go_to`이고 조립은 1부의 `Requested`처럼 처리한다(49.4의 2): 문서를 열거나 그 탭을 활성으로 하고 `reveal(Line(id))`.
3. 패널은 공유 선택을 따른다. 원문 뷰가 캐럿의 줄을 선택으로 알린다(`hbs_view_source.md` 9.8의 2). 조립은 선택을 짓지 않는다.

### 49.23 원문 뷰와 분석의 연결

1. **뷰를 지을 때**(49.4의 2): 모델에 분석이 있으면 `SourceServices::new(Documents, Navigator).with_analysis(분석)`이고, 없으면 `with_analysis` 없이다. 한 실행의 모든 뷰와 개요 패널에 같은 서비스다.
2. **뷰의 2부 알림**(`SourceNotice`의 `CompletionUnavailable`, `FixRefused`, `FixStale`)은 1부의 알림처럼 그 `Display` 글로 알림 기록에 든다(49.8). 수준은 `FixRefused`가 `Error`(내부의 어긋남, ER-4), 나머지 둘이 `Warning`이다 [출발점](49.19의 S2-G7의 읽기 17의 꼴).
3. **`Test` 목표**(49.4의 2, 계획 10.2): 2부의 뷰가 푼다(`hbs_view_source.md` 9.8의 1). 문서는 언제나 열리고 뷰는 첫 분석 전에 그 드러내기를 기다린다. 조립은 `reveal`을 한 번 부를 뿐 기다리지 않는다.
4. 레지스트리의 상태(`Loading`, `Ready`, 프로젝트 파일의 문제)는 2단계 조립의 상태 표시줄에 항목이 없다: 원문 뷰의 진단 띠가 층의 이유로 보인다(`hbs_view_source.md` 9.4). 문제 보기는 3단계다(`ux.md` 1).

### 49.24 두 크레이트의 한 사실 (계획 7.4의 8)

`hbs_workspace::COMPLETION_ITEMS_MAX`(계약 25의 한도를 넘겨준 것, `hbs_workspace.md` 27.29)와 키트의 `MENU_ITEMS_MAX`는 같다(둘 다 200). 원문 뷰가 완성 목록을 그대로 메뉴로 주므로 목록이 길면 키트가 `TooManyItems`로 거절하고, 메뉴의 한도가 작으면 목록을 다시 자르게 된다. `tests/surface/facts.rs`의 `the_completion_bound_is_the_menus`가 본다(결정 13절).

### 49.25 보장, 호출자의 의무, 가정하면 안 되는 것 (2부)

**보장.**

- 팩 자리가 없으면 레지스트리 공급도 분석도 없다(지어낸 자리가 없다). 있으면 둘 다 있고 같은 문서와 폴더를 따른다.
- 창은 레지스트리와 분석을 기다리지 않는다.
- 2부의 명령은 활성 문서 탭이 없을 때 빠지지 않고 이유와 함께 꺼진다.

**호출자의 의무.**

- 실행 파일: 실행 중인 설치의 제품 팩 자리를 준다(49.20의 2). 지어낸 자리를 주지 않는다.
- 시험: 팩 자리에 스크래치 폴더를 준다(`ScratchApp::inputs_with_packs`). N 차선의 자료를 고치지 않는다.

**가정하면 안 되는 것.**

- 팩 자리가 있으면 레지스트리가 `Ready`다(짓는 중이거나 문제가 있을 수 있다).
- `registries()`가 `Some`이면 분석이 문서를 이미 분석했다(`Analysis::snapshot`이 `None`일 수 있다).
- 개요 패널의 id나 명령의 id에 뜻이 있다.

### 49.26 fixture, 시험 틀, 사례 목록 (2부)

**fixture**(`src/fixtures/part2.rs`, 행 c2가 썼고 물결 꾸러미는 고치지 않는다. 계획 cut-11: 자기 파일).

| 값 | 담은 것 | 시험(`tests/fixture/part2.rs`) |
|---|---|---|
| `expected_commands_part2()` | `COMMANDS_PART2`의 네 줄(id, 제목), 그 차례 | 사본 시험. id가 1부의 것과 겹치지 않음. 제목이 `ux.md` 4.8의 "팔레트의 명령"의 코드 조각, 그 차례 |

- 시나리오의 파일과 사례는 `hbs_view_source::fixtures::scenario`다(`hbs_view_source.md` 9.11. 계획 8.1: 두 크레이트가 읽는 것은 원문 뷰의 fixture 하나).

**시험 틀**(`tests/support/`, 행 c1이 썼고 행 c2가 넓혔다. 물결 꾸러미는 고치지 않는다).

- `ScratchApp::write_scenario()`: 시나리오의 프로젝트 파일을 프로젝트 폴더에, std 팩을 제품 자리(`packs`, `product_place()`)에 쓴다. 제품 자리는 그 전에는 없다.
- `ScratchApp::inputs_with_packs()`: 앱 폴더와 그 제품 자리의 입력(`with_pack_places`).
- 행 c1의 `AppHarness`에 붙어 있던 `allow(dead_code)`와 낡은 주석(결정 26절)을 지웠다: S2-G7의 시험과 `surface/part2.rs`가 그것을 쓴다.

**시험 대상**(`tests/hbstudio.rs`의 모듈. 행 c2가 더한 것).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `surface/part2.rs` | 팩 자리가 없으면 두 서비스가 없고 있으면 둘 다 있음, 그래도 창이 열림 | 행 c2 |
| `surface/inputs.rs` | `with_pack_places`와 `pack_places` | 행 c1, 행 c2 |
| `surface/facts.rs` | 49.24 | 행 c1, 행 c2 |
| `fixture/part2.rs` | 위 표 | 행 c2 |
| `scenario` | 행 c1과 c2: 빈 모듈. S2-G10: 아래 사례 목록 | S2-G10 |

**사례 목록**(S2-G10이 `tests/scenario/`에 시험으로 쓴다. 계획 1.2 물결 3, 10.2. 앱은 `ScratchApp::write_scenario`와 `inputs_with_packs`로 시작한다).

- **이은 시나리오.** `scenario_cases()`의 두 사례를 조립을 거쳐: 폴더를 열고, 문서를 `open_document(경로, Test(키))`로 열고(분석 전의 드러내기가 그 테스트에 닿는다), 탭의 뷰(`source_view`)에서 걸음을 친다. 개요의 행은 등록한 개요 패널에서 보고 그 `enter`가 조립을 거쳐 캐럿을 옮긴다. 줄 옮기기, 붙여넣은 오류의 표시와 낡음, 빠른 수정(명령 `편집기: 빠른 수정`으로도), 완성(명령 `편집기: 완성 보이기`로도), 저장한 바이트(`ctrl-s`)가 사례의 것이다.
- **창이 먼저다.** 레지스트리가 `Ready`가 되기 전에 주 창의 틀이 있다(계획 1.2 물결 3).
- **명령.** `COMMANDS_PART2`의 줄마다 그 제목으로 등록되었다. `COMMANDS`와 둘의 합이 등록된 명령이다(계획 G-16: S2-G10이 합을 본다). 활성 문서 탭이 없으면 넷이 `쓸 수 없음(열린 문서 탭 없음)`이다.
- **패널.** `탐색`과 `개요`가 왼쪽에 그 차례로 등록되었다. 팩 자리 없는 시작에는 `개요`가 없다.
- **알림.** 뷰의 2부 알림과 패널의 `Refused`가 알림 기록에 그 수준으로 든다.

### 49.27 이 단계의 자리와 S2-G10의 몫

| 표면 | 행 c2의 본문 | S2-G10 |
|---|---|---|
| `AppInputs::with_pack_places`, `pack_places` | 동작한다 | `main`이 준다(49.20의 2) |
| `Models::registries`, `analysis`와 `start`가 그 둘을 짓는 일 | 동작한다 | - |
| `COMMANDS_PART2`와 id 넷 | 값이다. 등록되지 않았다 | 등록과 하는 일(49.21) |
| 개요 패널 | 없다 | 등록, 사건(49.22) |
| 원문 뷰의 분석 | 뷰는 분석 서비스 없이 지어진다 | 49.23 |

- 이 조립에는 단계 표지가 없다: 행 c2의 표면은 동작했고, 아직 없던 것(등록과 연결)은 없는 것으로 남았다. 그래서 행 c2에 단계 표지를 보는 시험이 없었다. S2-G10이 위 표의 오른쪽 칸을 썼다(49.29).
- S2-G10이 고친 것은 `src/*.rs`, `tests/scenario/**`와 이 문서의 단계 문장과 읽기다(결정 17절). `src/fixtures/**`, `tests/hbstudio.rs`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`는 고치지 않았다.
- S2-G10은 S2-G7, S2-G9, 행 c2 뒤다. S2-G7의 시험은 `COMMANDS`와 `탐색`이 등록된 전부라고 보지 않는다(계획 G-16).

### 49.28 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것 (행 c2)

**계획의 글자와 다른 곳.**

1. **`Models::registries()`와 `analysis()`는 `Option`이다.** 계획은 접근자만 적었다. 1부의 입력(`AppInputs::new`)에는 팩 자리가 없고, 지어낸 자리로 짓지 않으려면 두 서비스가 없을 수 있어야 한다(49.20의 1).
2. **`AppInputs::pack_places()`**를 더했다(계획에 없다). 입력을 준 그대로 돌려주는 접근자이고 시험 틀과 시험이 쓴다.
3. **`start`가 팩 자리로 두 서비스를 짓는 일**을 행 c2가 썼다(계획: 조립 2부는 S2-G10). 접근자가 언제나 `None`인 표지가 되지 않게 하려는 것이다. 등록과 연결은 S2-G10의 몫이다.
4. **행 c2의 `main`은 팩 자리를 주지 않았다**(49.20의 2): 그 연결과 함께 S2-G10이 했다(49.29). 그때까지 실행 파일의 앱은 1부의 앱이었다.
5. **id 넷과 패널 id**(`hbstudio.panel.outline`)를 정했다 [출발점]. 계획은 제목만 적었다.
6. **N 차선 파일의 목록**(계획 8.2): 이 크레이트는 시나리오의 파일을 `hbs_view_source::fixtures::scenario`에서 받는다(`hbs_view_source.md` 9.13의 10). `include_bytes!`의 목록이 없다.

**주도 세션에 묻는 것.**

1. **[출발점]**: 명령 id 넷, 패널 id, 2부 알림의 수준을 `ux.md`에 적을지.
2. **`uses` 줄의 걸음**(`hbs_view_source.md` 9.13의 묻는 것 2): 이은 시나리오에도 없다.

### 49.29 2부의 본문과 읽기 (꾸러미 S2-G10)

꾸러미 S2-G10이 조립 2부의 본문을 썼다. 표면, 표, 문구, fixture, 시험 틀은 행 c2의 것 그대로이고, 더한 표면은 접근자 하나다(읽기 1). 아래 읽기는 계약, `ux.md`, 참고서가 정하지 않아 S2-G10이 정한 것이다. [출발점]은 소유자 화면 확인표 1차에 오른다(`ux.md` 12절).

**구현.**

- `assembly.rs`: 한 실행의 원문 서비스(`SourceServices`) 하나를 `start`가 모델 뒤에 짓는다. 모델에 분석이 있으면 `with_analysis(분석)`이고 없으면 그것 없이다. 모든 원문 뷰와 개요 패널이 그 복제를 받는다(49.23의 1). 접근자 `outline()`(읽기 1).
- `assembly_register.rs`: 모델에 분석이 있을 때만 패널 `개요`(id `hbstudio.panel.outline`)를 왼쪽 영역에 `탐색` 다음으로 등록한다(49.22의 1). 공장은 `OutlineView::new(그 서비스, 주 창의 UiAppearance, 탭 순서 0)`다. 명령은 `COMMANDS` 뒤에 `COMMANDS_PART2`의 차례로 등록하고, 넷은 활성 문서 탭이 없으면 `쓸 수 없음(열린 문서 탭 없음)`이다(49.21). 분석이 없는 조립에서도 등록한다.
- `assembly_commands.rs`: 넷은 활성 탭 뷰의 `perform(ShowCompletions)`, `perform(ShowQuickFixes)`, `perform(NextDiagnostic)`, `perform(PreviousDiagnostic)`이다. 뷰의 `Err`는 알림 `{명령 제목}: {원인}`이다(읽기 3).
- `assembly_window.rs`: 주 창이 열리면 개요 패널의 `OutlineEvent::Refused(글)`을 알림 `Warning`으로 받는다(49.22의 2). 패널의 활성은 패널이 부르는 `Navigator::go_to`이고, 조립은 그 `Requested`를 1부의 것과 같은 길로 처리한다(문서를 열거나 그 탭을 활성으로 하고 `reveal`). 새 길이 없다.
- `assembly_tabs.rs`: 뷰를 지을 때 그 서비스를 준다. 뷰의 알림 수준은 `Rejected`, `CompletionUnavailable`, `FixStale`이 `Warning`이고 그 밖(`FixRefused`, `TargetGone`, `RenderFailed`)이 `Error`다(49.23의 2, 결정 30절의 3).
- `main.rs`: `app_places(실행 파일)`의 `product_packs`로 `PackPlaceInputs::new`를 지어 `with_pack_places`로 준다(49.20의 2). 사용자 팩 자리는 읽지 않는다. 실행 파일의 앱은 이제 2부의 앱이다.
- 이 크레이트에는 단계 표지가 없다: 단계 표지의 갈래도, 그 글 `이 단계에 없음`도 없다.

**시험**(`tests/scenario/`, 49.26의 사례 목록).

| 사례 | 모듈 |
|---|---|
| 이은 시나리오: `scenario_cases()`의 두 사례를 걸음마다. 분석 전의 드러내기(조립이 뷰를 지은 그 사건 안의 기록에 기다리는 `Test` 목표, 띠는 `찾는 중`. 정착 뒤 그 줄, 알림 없음), 정착, 텍스트 층의 표시, 등록한 개요 패널의 행과 `enter`(조립을 거쳐 캐럿이 그 줄로, 탭은 그대로 하나), 줄 옮기기의 id와 한 걸음, 붙여넣은 오류의 표시, 팔레트의 `편집기: 다음 진단`과 `편집기: 이전 진단`, 팔레트의 `편집기: 빠른 수정`과 받은 수정의 한 걸음, 정착 전의 낡음, 표시의 사라짐, 한 글자씩 친 완성의 이름표(계약 25의 표), `escape` 뒤 팔레트의 `편집기: 완성 보이기`의 같은 이름표, 받은 항목의 한 걸음, `ctrl-s`가 쓴 바이트 | `joined` |
| 창이 먼저다: UI 상태의 답을 다루는 그 사건 안에서 주 창이 열리고 그때 레지스트리는 읽는 중이다(읽기 6) | `window` |
| 명령: 넷이 그 제목으로 등록되었고(팔레트의 제목 → 그 id), 빈 질의의 팔레트가 `COMMANDS`, `COMMANDS_PART2`, 셸의 넷을 합한 수의 행을 가진다(합). 활성 문서 탭이 없으면 넷이 `쓸 수 없음(열린 문서 탭 없음)`이다. 분석이 없는 조립의 넷과 그 알림 둘(`완성: 쓸 수 없음(분석이 이어지지 않음)`, 위젯이 거절한 빠른 수정). 표시가 둘인 글에서 다음과 이전 진단의 방향과 끝에서 돌기 | `commands` |
| 패널: 배치가 패널을 적지 않으면 왼쪽은 `탐색`(먼저 등록된 것)이고 `개요`는 분석과 함께 지어졌다(`열린 문서 없음`이지 `쓸 수 없음(분석이 이어지지 않음)`이 아니다). 배치가 `개요`를 적으면 왼쪽에 `개요`. 팩 자리 없는 시작에는 `개요`가 없다 | `panels` |
| 알림: 낡은 분석의 빠른 수정(`ctrl-.`, `Warning`, 글이 그대로), 개요 패널의 `Refused`(트리가 거절한 깊이, `Warning`, 키트의 글) | `notices` |

**읽기.**

1. **접근자 `Assembly::outline() -> Option<Entity<OutlineView>>`**(표면을 더했다). 49.26의 "개요의 행은 등록한 개요 패널에서 보고"를 공개 표면만으로 시험하려면 패널의 뷰에 닿아야 하는데 셸은 등록한 패널을 내주지 않는다. 그래서 `explorer()`와 같은 꼴의 접근자를 더했다: 주 창이 열리기 전과 분석이 없는 조립에서는 `None`이다. 행 c2의 표면에 없던 것이라 주도 세션이 받아들이거나 고친다(묻는 것 1).
2. **개요 패널의 탭 순서**는 0이다(`탐색`과 원문 뷰와 같다). 보이는 낱말이 아니다.
3. **2부 명령의 거절 수준.** 뷰가 `perform`을 거절하면 알림 `{명령 제목}: {원인}`이다(49.21). 위젯의 거절(`SourceViewError::Editor(_)`, 예: 캐럿 아래에 고칠 진단이 없음)이면 `Warning`이다: 같은 거절을 키(`ctrl-.`)는 뷰의 `Rejected`로 알리고 그것이 `Warning`이다(49.8의 "사용자가 고칠 수 있는 거절"). 뷰의 문서가 없으면(`UnknownDocument`) `Error`다. 1부의 `편집기: 찾기`, `편집기: 바꾸기`는 S2-G7의 읽기 17대로 `Error`로 남겼다(묻는 것 2).
4. **원문 서비스는 한 실행에 하나**다. `start`가 짓고 뷰와 패널에 그 복제를 준다. 그래서 "한 실행의 모든 뷰와 개요 패널에 같은 서비스"(49.23의 1)가 짓는 차례로 선다.
5. **시험의 개요 패널.** 이은 시나리오는 왼쪽의 활성 패널을 `개요`로 적은 UI 상태 파일로 시작한다(앞 실행이 개요를 보이고 끝난 배치). 왼쪽 띠에서 패널을 바꾸는 것은 셸의 일이라 여기서 시험하지 않는다.
6. **창이 먼저다의 시험.** 두 배경 읽기(UI 상태, 레지스트리) 가운데 어느 것이 먼저 끝나는지는 시험 스케줄러가 씨앗마다 고른다. 시험은 창이 열리기 전에 레지스트리가 `Ready`가 되면 `Registries::reload`로 다시 읽게 한다(UI 상태 읽기보다 느린 레지스트리). 그래서 어느 씨앗에서도 같은 것을 본다: UI 상태의 답을 다루는 사건 안에서 창이 열리고 그때 레지스트리는 읽는 중이다. 다시 읽기는 8번까지다(창이 열리지 않는 변이에서 시험이 끝나도록).

**시험하지 못한 것.**

- `FixRefused`의 수준(`Error`): 그 값(`hbs_script::FixRefusal`)을 이 크레이트의 의존으로 지을 수 없고(`hbs_script`는 의존이 아니다), 진짜 분석은 내부의 어긋남에서만 수정을 거절한다(`hbs_workspace.md` 27.34). 2부 코드는 `source_notice`의 한 줄이다. 3부의 조립 수준 시험 수단은 49.31의 5에 있다.
- 실행 파일이 제품 팩 자리를 주는 것(`main.rs`): 빌드만 한다(49.15).
- 레지스트리 층과 벤치 층까지 이은 앱의 시나리오와 `uses` 줄을 함께 넣는 완성 걸음: 결정 29절의 2와 4대로 S2-G11과 3단계 G 계약의 몫이다.
- 실제 창의 그림과 실제 Windows의 키(소유자 화면 확인표).

**주도 세션에 묻는 것.**

1. 읽기 1의 접근자 `outline()`을 계약의 표면으로 받아들일지.
2. 1부의 편집기 명령(`편집기: 찾기`, `편집기: 바꾸기`)의 위젯 거절도 `Warning`으로 맞출지(S2-G7의 읽기 17을 고치는 일이라 이 꾸러미는 하지 않았다).
3. [출발점]: 패널 id `hbstudio.panel.outline`, 2부 알림과 2부 명령 거절의 수준을 `ux.md`에 적을지(49.28의 묻는 것 1과 같다).

## 단계 전체 검토의 수정 (꾸러미 S2-RF-G)

### 49.30 설정 창의 키트 사건, 탭이 닫힌 뒤 실패한 저장

2단계 단계 전체 검토(S2-R)의 G 차선 결함 가운데 조립에 닿는 것을 고쳤다(주도 세션의 판정: S2-R 결정). 계약 변경은 문구 함수 하나(`closed_save_failed_text`)와 받는 사건 둘(`hbs_view_settings.md` 49.16의 `SettingsViewEvent`의 새 갈래)이다. 다른 표면, fixture, 시험 틀은 그대로다.

1. **설정 창의 키트 사건**(검토의 honesty-3, 계약의 문제 12). 설정 창의 칸이 받지 않은 편집(`FieldRejected`)은 `Warning`, 그리지 못한 글(`RenderFailed`)은 `Error` 알림이다. 글은 뷰가 준 `{칸의 이름}: {키트의 글}` 그대로다. 탐색의 `FilterRejected`·`RenderFailed`, 셸의 `QueryRejected`·`RenderFailed`와 같은 수준이다(49.19의 17). 시험: `tests/start/settings.rs`의 `a_refused_edit_and_a_failed_paint_in_the_settings_window_are_notices`(설정 창의 검색 칸에 줄바꿈이 든 경로를 붙여 넣으면 `Warning` 알림 `설정 찾기: 줄바꿈은 넣을 수 없음`, 뷰의 `RenderFailed`는 `Error` 알림).
2. **탭이 닫힌 뒤 실패한 저장**(검토의 ui-4, 계약의 문제 19). `ctrl-s` 뒤 곧 `ctrl-w`와 `저장 안 함`으로 탭을 닫으면 문서는 저장이 끝난 뒤 닫힌다(49.19의 읽기 8). 그 저장이 실패하면 전에는 알림이 없었고(탭이 없어 `report`를 건너뛰고, 원인이 실린 스냅샷도 문서와 함께 사라짐) 사용자는 자기 `ctrl-s`가 디스크에 닿지 않은 것을 알 길이 없었다(ER-4, ER-7). 이제 문서를 닫기 전에 알림 `closed_save_failed_text`(`Error`)를 낸다: `저장하지 못함: {경로}: {원인}`, 원인은 `save_cause_text`(남은 임시 파일 포함). 끝내는 차례(49.6의 2.1~2.4, 읽기 12)는 바꾸지 않았다. 시험: `tests/start/close.rs`의 `a_save_that_fails_after_its_tab_closed_is_a_notice_with_the_file_and_its_cause`(폴더를 지워 저장이 임시 파일에서 실패), `tests/surface/text.rs`(문구 함수).
3. **`ux.md`.** 두 알림의 출처와 글(`ux.md` 1의 메시지 항목과 "알림의 글" 표)을 적는 일은 이 꾸러미의 범위 밖이라 주도 세션에 넘긴다. 새 글 둘(`closed_save_failed_text`의 꼴, `{칸의 이름}: {키트의 글}`)은 [출발점]이고 소유자 화면 확인표 1차에 오른다.
4. **테마 모드가 창에 닿는 것**(검토의 tests-1, 계약의 문제 16; 행 r2). 모양 설정 셋 가운데 테마 모드만 창에 닿는지 보는 시험이 없었다: `Look::of`에서 `light`와 `dark`의 대응을 맞바꾸거나, `settings_event`의 `set_mode`를 지우거나, 창을 만들 때 설정의 모드 대신 기본값을 주어도 모든 시험이 통과했다. 관찰할 수단은 셸과 설정 창의 기록에 render가 그린 테마를 싣는 가장 작은 계약 변경이다(`hbs_shell.md` 48.20의 4의 `ShellFrame::theme`, `hbs_view_settings.md` 49.17의 `SettingsFrame::theme`). 조립의 표면과 동작은 그대로다(모양 엔티티를 내보이지 않는다: 그것은 창이 그린 것이 아니라 조립이 쥔 것이다). 시험: `tests/start/settings.rs`의 `the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default`(`theme_mode = "dark"`로 시작하면 주 창이 `Dark`, 그때 연 설정 창도 `Dark`, 설정 서비스로 `light`와 `dark`를 주면 두 창이 그 테마, 맞지 않는 값은 기본 `system`이 시험 플랫폼의 밝은 창에서 푼 `Light`). 변이 다섯(대응을 맞바꿈, `set_mode`를 지움, 주 창을 기본 모드로 만듦, 설정 창을 기본 모드로 만듦, 바뀜을 주 창에만 적용)이 각각 잡혔다. 49.17의 "테마 모드가 창에 드는 것"은 이제 시험이 보고, 실제 창의 색은 소유자 화면 확인표에 그대로 남는다.
5. **명시적 완성 요청의 메뉴**(검토의 ui-2와 계약의 문제 18의 조립 쪽; 행 r2). 뷰는 답이 올 때 편집기에 포커스가 없으면 목록을 버린다(`hbs_view_source.md` 9.5의 2, 9.16의 2). 조립의 `편집기: 완성 보이기`는 그대로 활성 탭의 뷰에 `perform(ShowCompletions)`를 부른다: 편집기에서 연 팔레트는 닫힐 때 포커스를 편집기로 돌려주므로 메뉴가 서고(이은 시나리오의 `complete` 걸음이 본다), 다른 영역에서 연 팔레트는 포커스를 그 영역으로 돌려주므로 메뉴가 서지 않는다. 그때 알림은 없다(49.21). 이 동작은 2부 때의 것이다. 3부는 S2-CG 판정 34.1에 따라 49.31의 4로 이어진다.

## 49.31 조립 3부

설계 10장, UX 2.1.1·2.1.2(모르는 값과 쓸 수 없는 기능), 4.8(팔레트), 7.1(문제), 10절(보기), 11절(설정), 12절의 확인표, Zed 참고서 14.3·24·25절, EDT-8·EDT-10, PF-5를 따른다. G 계획 4.5절과 부록 1.7절의 3부가 정한 표다. 고정값은 `COMMANDS_STAGE3`에 이 차례로 둔다. 셸이 가진 키 이외에 키를 더 묶지 않는다.

| id | 제목 | 하는 일 | 쓸 수 없을 때 |
|---|---|---|---|
| `hbstudio.editor.view_source` | `보기: 원문` | 활성 탭의 원문 하위 보기를 고른다(`.hbt` 탭은 `.hbt` 원문, TOML 탭은 TOML 원문). 메뉴 「보기 → 원문」이 같은 명령이다(J102) | 문서 탭 또는 이 탭의 하위 보기가 없으면 그 까닭. `.csv` 탭은 이 이름의 원문이 없어 `이 탭에 해당 보기가 없음`(J96의 8) |
| `hbstudio.editor.view_steps` | `보기: 단계` | 활성 탭의 단계 하위 보기를 고른다 | 문서 탭 또는 이 탭의 단계 보기가 없으면 그 까닭 |
| `hbstudio.editor.view_diagram` | `보기: 다이어그램` | 활성 탭의 다이어그램 하위 보기를 고른다 | 문서 탭 또는 이 탭의 다이어그램 보기가 없으면 그 까닭 |
| `shell.problems.show` | `문제: 문제 보기` | 셸이 아래 문제 패널을 보이고 포커스를 준다 | 문제 패널을 만들 수 없는 실제 까닭(49.20) |
| `hbstudio.workspace.pick_dut` | `작업공간: DUT 프로필 고르기` | 열린 프로젝트의 DUT 프로필을 찾기로 골라 컨텍스트에 둔다 | 폴더가 없거나 조립에 팩 자리를 주지 않았으면 그 까닭 |

1. **탭.** 분석을 잇는 조립은 `.hbt`에 `원문`(`source`), `단계`(`steps`), `다이어그램`(`diagram`)을 이 순서대로 단다. 세 뷰가 같은 문서와 탐색기, 분석을 쓴다. 폼에서 고치면 그 문서에 편집 한 번이 들어간다. TOML은 이름 붙은 원문 하위 보기 하나로 연다. 그러면 팔레트의 원문 명령이 가리키는 이름과 그린 이름을 비교할 수 있다. 셸 55가 그리는 한 항목짜리 전환 띠는 소유자 확인표 2차 ‘하위 보기’에 올린다(OD-12). 셸이 팔레트를 닫고 명령을 보내면 활성 탭에 `set_subview`를 부른다. 다른 층이 열려 있으면 셸의 `OverlayOpen`을 보존한다. 하위 보기가 없는 탭, 요청한 보기가 없는 탭, 열린 문서 탭이 없는 경우는 각각 `쓸 수 없음(<이유>)`로 보인다. 분석이 없는 조립은 49.20을 따른다.
2. **패널.** 오른쪽의 `명령`은 `hbstudio.panel.command`, 아래의 `문제`는 `hbstudio.panel.problems`다. 셸 55의 `PROBLEMS_SHOW`와 고정 키 `Ctrl-Shift-M`은 같은 등록을 거친다. `activate_panel`은 접힌 영역을 보이고 문제 패널을 활성으로 두고 포커스를 준다. 없는 패널에 대한 `UnknownPanel`, 대화 상자가 열렸을 때 키 처리, 가운데 패널이 활성 문서 탭을 가릴 때의 포커스는 셸 55의 차례다.
3. **DUT.** 셸 48.4의 찾기에 프로젝트가 실제로 스캔한 `FileKind::DutProfile` 항목만 넣는다. 확정하면 `WorkspaceContext::set(Some(고른 경로), 지금 벤치, Some(Target::Simulation))`을 한 번 부른다. 취소하면 컨텍스트는 그대로다. 폴더가 없는 호출에는 그 까닭을 보인다. 프로필의 이름에서 벤치·역할·검증 상태를 짐작하지 않는다(OD-26, G-26).
4. **완성.** `편집기: 완성 보이기`는 활성 문서가 단계나 다이어그램이면 먼저 원문으로 바꾸고 편집기에 포커스를 준 뒤 `ShowCompletions`를 보낸다. 탐색에서 연 팔레트에도 같은 차례다(S2-CG 34.1, 49.21). 뷰는 받은 결과가 현재 문서와 리비전에 맞고 편집기에 포커스가 있을 때 메뉴를 연다.
5. **수정 거절.** `fixtures::part3::publish_refused_fix`에 조립, 문서 id, 원문 뷰 fixture의 `wrong_document_fix()`, 앱을 준다. 실제 분석에 빠른 수정이 있는 텍스트 진단을 준비한 뒤 부른다. 현재 키와 범위를 살려 그 진단을 거절로 바꾼 손 분석 사건을 보내고 범위를 돌려준다. 분석·수정 후보가 없거나 거절이 아닌 입력이면 `None`이다. 그 범위에 캐럿을 두고 빠른 수정을 요청하면 실제 뷰의 `FixRefused`가 조립의 알림 기록에 `Error`로 든다(S2-CG 31.4). 이 길은 각 크레이트의 `fixtures` 기능 뒤에 있다.
6. **공유 선택.** 남의 표지로 같은 문서의 줄을 골랐으면 원문에서 그 줄을 드러내고 캐럿을 맨 앞에 둔다. 선택을 보낸 뷰의 포커스를 유지한다. 자기 선택, 다른 문서, 조합 중의 선택은 캐럿을 옮기지 않는다. 원문 뷰 계약 12절의 기록을 쓴다.
7. **치수.** 설정 쓰기가 반영된 뒤 주 창과 설정 창이 각각 그릴 때 쓴 치수를 그 창의 기록에서 읽는다. `ShellFrame::metrics`와 `SettingsFrame::metrics`의 뜻이 같다(설정 뷰 49.18, S2-CG 34.3).

**표면과 구현 차례.** `Assembly::steps_view(&TabId)`, `diagram_view(&TabId)`, `command_view()`, `problems_view()`는 각각 그 뷰의 `Option<Entity<_>>`다. b2는 표, 독립 손 사본, 시험 수단까지 구현한다. 본문이 뷰를 만들기 전 네 접근자는 `None`이다. S3-G5a가 1~7의 등록·전환·기록을 잇는다. b2에서 시작 경로에 새 오류를 더할 필요가 없다. 3부가 프로세스를 띄워 시작하지 않는다는 것과 앞으로의 모든 명령·패널·프로세스 동작은 구별한다. 후속 꾸러미는 명령과 패널을 더 등록할 수 있다.

**창 없는 사례.** `tests/stage3/`는 `ScratchApp::write_stage3_project`의 프로젝트 파일, 고정한 프로젝트 팩, DUT 프로필, 제품 팩을 쓴다. 실제 조립의 두 창 기록·팔레트·모델을 읽는다.

- 팔레트로 세 하위 보기를 바꿔 셸 프레임의 활성 id를 보고, TOML의 이름 하나와 하위 보기 없는 탭의 거부 이유를 본다. 원문에서 고른 줄이 단계·다이어그램에 보이고 카드에서 선택하면 원문 캐럿이 그 줄 앞에 있다. 포커스와 조합은 유지된다.
- 폼에서 고친 값이 같은 원문에 보이고 저장 바이트가 손 기대값과 같다. 폴더가 없으면 DUT 찾기의 거부 이유가 보인다. 열린 프로젝트에서 `duts/ecu_a.dut.toml`을 고르면 레지스트리·DUT·벤치 층이 제공한 상태가 띠에 보이고(29.4), 빠진 역할의 완성을 확정하면 `uses`와 본문 두 줄이 한 편집으로 들어간다. 저장 바이트와 실행 취소 한 번을 본다(29.2).
- 거절된 수정의 원인과 알림 수준(31.4), 탐색에서 연 팔레트의 완성 메뉴와 포커스, 단계에서 부른 완성의 원문 전환(34.1), 설정 쓰기 뒤 두 창의 실제 치수(34.3), `Ctrl-Shift-M` 뒤 문제 패널과 포커스를 본다. 팩 자리 없는 조립에서는 새 다섯 명령이 팔레트에 있고 호출마다 실제 까닭이 보이며 분석 패널을 열지 않는다. 팩 자리 있는 조립에서는 위 전환과 패널 동작을 본다(판정 54).
- S3-G5a가 갱신하는 기존 시험은 `tests/scenario/commands.rs::the_part2_commands_and_part1_are_every_registered_command`다. 판정 53.3에 따라 새 전체 등록 목록을 기대하되 기존 명령의 포함·id·제목 검사를 보존한다. 같은 파일의 `without_the_analysis_the_completion_command_says_why`는 분석 없는 2부 명령의 까닭을 계속 검사한다. `tests/scenario/joined.rs::the_completion_case_runs_through_the_assembly`는 원문에 포커스가 있는 양성 사례다. 기존 조립 시험에는 다른 영역 포커스에서 메뉴 부재를 고정하는 사례가 없어 그 동작은 `stage3/`의 새 사례에서 확인한다.

### 49.31.1 단계 보기의 [n줄로 가기] (꾸러미 FX-UI2e, FX-LANE 요청 3)

단계 보기의 「소속 바뀜」 알림 곁의 [`{n}줄로 가기`]는 그 줄을 공유 선택으로 만들고 `hbs_view_steps::GoToLine`을 낸다(`hbs_view_steps.md` 5.1). 조립은 문서 탭을 만들 때 단계 보기의 이 사건을 구독하고, 받으면 그 문서의 탭을 앞으로 내고 원문 하위 보기로 바꾼다(`try_show_document(문서, NavTarget::Start, 원문)`). 줄의 자리는 공유 선택이 정한다: 원문은 위의 6처럼 그 줄을 보이고 캐럿을 줄 맨 앞에 둔다. 조립은 다른 자리를 주지 않는다(`NavTarget::Line`은 캐럿을 들여쓰기 뒤에 두어 공유 선택의 자리와 다르다). 보이지 못하면 그 까닭이 경고 알림이다(`ShowFailed`). FX-LANE 전에는 이 단추가 없었고, FX-LANE에서는 공유 선택만 옮겨 사람이 `보기: 원문`을 골라야 했다. 시험: `tests/fx_ui2e`의 `go_to_line_of_the_steps_view_shows_the_line_in_the_source`.

### 49.31.2 문제 패널의 프로젝트 검사 (꾸러미 FX-PRJ, 판정 96 물결 3, FR-UXA-45, FR-GAP-19)

문제 패널(위의 2)이 열린 문서의 발견과 따로 프로젝트의 모든 테스트 파일의 발견을 보인다. ADR 0032 Q가 미룬 결정을 주도 세션의 판단(FX-PRJ 지시의 판단 1~5)이 닫았다: 요청으로 돌고, `hbs check`와 같은 검사이고, 범위와 입력 세대를 말하고, 바뀌면 `낡음`이고, 상한이 코드 상수다. 서비스는 `hbs_workspace.md` 27.32.1, 패널은 `hbs_view_problems.md` 1.1이다.

| id | 제목 | 하는 일 |
|---|---|---|
| `hbstudio.problems.check_project` | `문제: 프로젝트 검사` / `Problems: Check project` | 문제 패널을 포커스 없이 앞으로 내고(`activate_panel(…, false)`) 패널의 [프로젝트 검사] 단추가 하는 일(`ProblemsView::check_project`)을 한다: 패널이 `프로젝트` 범위를 보이고 검사가 배경에서 돈다 |

- 표는 조립 자신의 `COMMANDS_PRJ`(`src/commands_prj.rs`)다. FX-RES·FX-BRK의 표처럼 `assembly_commands.rs`가 `#[path]`로 읽고 내보내지 않는다. 등록 차례는 `COMMANDS_WAVE2` 다음, FX-RES의 표 앞이다. 하는 일은 `assembly_problems.rs`(`assembly_commands.rs`가 `#[path]`로 읽는 하위 모듈)의 `project_check_command`다.
- 거절은 패널의 상태 줄(`쓸 수 없음(이유)`)이고, 같은 글이 `<명령 제목>: 쓸 수 없음(<이유>)` 경고 알림으로도 든다. 이유는 `열린 폴더 없음`, `폴더를 훑는 중`, `폴더를 읽지 못함: {시스템의 글}`이다(`hbs_view_problems::project_refusal_text_in`). 분석이 없는 조립(팩 자리 없음)에는 문제 패널이 없어 `쓸 수 없음(팩 자리를 받지 않음)` 알림이다.
- **가용성.** 팔레트의 가용성 검사(`assembly_register.rs`)는 이 꾸러미의 범위 밖이라(FX-AI가 같은 때 고친다) 명령은 늘 켜진 모양이다. 쓸 수 없을 때는 돌린 뒤의 알림과 패널의 줄이 이유를 말한다. FX-PRJ 보고의 요청이다. (꾸러미 FX-UI3가 고쳤다: 아래.)
- **FX-UI3 · 가용성과 뺀 파일(판정 96의 FX-PRJ 요청 1·3).**
  - 팔레트의 가용성 검사가 검사의 `ProjectCheck::refusal`(`hbs_workspace.md` 27.32.1.1)을 묻는다: 폴더 없음은 `열린 폴더 없음`, 훑는 중은 `폴더를 훑는 중`(`hbs_view_problems::PROJECT_NO_FOLDER`, `PROJECT_SCANNING`), 뿌리를 읽지 못함은 패널의 이유 글(`project_refusal_reason_in`, 창의 언어)로 끈다. 분석이 없으면(팩 자리 없음) `팩 자리를 받지 않음`이다.
  - 명령의 id `hbstudio.problems.check_project`는 `assembly_register.rs`에 상수로 한 번 더 적었다. FX-PRJ의 표는 `assembly_commands.rs`의 비공개 모듈이라 그 파일이 이름을 부를 수 없다. `tests/fx_ui3/palette.rs`의 `the_project_check_is_off_with_its_reason_until_a_check_would_start`가 그 제목의 팔레트 행으로 둘을 묶는다. (꾸러미 FX-CLEAN이 고쳤다, 판정 96의 FX-UI3 요청 2: `assembly_commands.rs`가 표의 모듈을 `pub(super) mod prj`로 열고, 가용성 검사가 `prj::COMMAND_PROBLEMS_CHECK_PROJECT`를 부른다. 상수 `CHECK_PROJECT`를 지웠다. id는 `commands_prj.rs`에 한 번 적힌다. 시험: `tests/fx_ui3/clean.rs`의 `the_project_checks_id_is_written_once`.)
  - 검사는 선언이 테스트 파일이 아니라고 말하는 `.hbt`(프로필의 절차 파일, 팩의 그룹 명령 파일)를 따로 검사하지 않고, 패널의 프로젝트 범위 머리가 그 수와 까닭을 말한다(`hbs_view_problems.md` 1.1.1). 그래서 `fixtures/s8/multi_profile`의 머리는 `프로젝트 · 파일 15개`다(전에는 절차 파일 셋을 더해 18개). `tests/fx_prj/`의 기대를 그렇게 바꿨다.
- **열지 않은 파일로 가기.** 패널의 발견 행은 `Navigator::request_line(경로, 검사한 글, 줄)`을 부른다. 조립이 그 파일을 열거나 그 탭을 앞으로 내고, 검사한 글의 그 줄을 지금 글에서 찾아 캐럿을 둔다(49.4의 「기록에서 원문 줄로 이동」과 같은 길). 줄을 찾지 못한 답은 패널의 상태 줄이 말한다.
- 시험: `tests/fx_prj/`(사본 `fixtures/s8/multi_profile`에서 팔레트로 검사한 열지 않은 파일의 발견과 `crates/hbs_cli/tests/fx_gen`의 `hbs check` 기대, 저장한 프로필 파일 뒤의 `낡음`, 상한 `PROJECT_CHECK_FILES_MAX`를 셋 넘는 프로젝트의 넘은 사실과 남은 수, 열지 않은 파일의 11줄로 가기, 두 언어). 등록한 명령의 수는 `scenario::commands`가 센다(`+ 1`).

### 49.32 S3-G5a의 구현과 확인

조립은 49.31의 다섯 명령을 2부 목록 뒤에 등록한다. 팩 자리가 없는 경우에도 팔레트가 다섯 행과 실제 거부 사유를 보인다. 분석을 제공한 조립은 스크립트에는 세 하위 보기를, TOML에는 이름 붙은 원문을 둔다. 명령과 문제 패널의 팩토리는 주 창에서 서비스와 그 창의 모양을 받아 뷰를 만든다. 찾기의 DUT 목록은 전체 파일 목록과 같은 스캔 세대에서 배경으로 만든다. 선택의 세대가 바뀌면 이미 닫힌 세대의 경로로 컨텍스트를 바꾸지 않는다. 창 없는 조립 시험은 전환 띠, 거부 이유, 문제 패널의 포커스, DUT 선택과 두 줄의 편집·실행 취소, 폼을 거쳐 저장한 바이트, 설정 창에서 쓴 글꼴 크기를 두 창의 실제 프레임으로 확인한다.

## 49.33 조립 4부

설계 7·10·14장, ACC-3.10, HB-20, PF-5, SIM-6과 셸 55의 고정 키를 따른다. `AppInputs::with_engine(EnginePlace)`와 `engine()`은 절대 경로를 보존한다. 두 번 주면 마지막 값이다. `main`은 작업공간의 `AppPlaces::engine`, 사용자 팩 자리, 신뢰 저장소 뿌리를 넘긴다. `Models::station()/runs()`와 `Assembly::run_panel()/results_view()/run_settings()`는 만들어진 엔티티를 돌려주는 선택 접근자다. G5b에서 실행 명령·패널·설정 대화 상자가 실제 모델에 연결된다. 접근자는 해당 조립이 만든 모델·패널과 현재 열린 대화 상자를 돌려준다.

| id | 제목 | 키 | 동작 |
|---|---|---|---|
| `shell.run.start` | `실행: 실행 시작` | `F4` | 활성 문서의 실행 설정을 셸 대화 상자로 연다 |
| `shell.run.stop` | `실행: 정지` | `Shift-F5` | 실행 패널의 정지 동작을 호출한다 |
| `shell.run.rerun` | `실행: 마지막 실행 다시` | `Ctrl-Shift-F5` | 마지막 실행의 파일과 선택으로 현재 입력을 받아 다시 실행한다 |

- 아래 영역의 `실행`(`hbstudio.panel.run`)과 `결과`(`hbstudio.panel.results`)를 등록한다. 팩 자리가 없어 분석이 없으면 분석을 요구하는 실행 뷰를 만들 수 없다(49.20). 엔진 자리가 없으면 명령은 `쓸 수 없음(엔진 자리를 모름)`이다. 세션, 마지막 실행, 열린 문서 등 현재 상태가 지은 G4 동작 사유를 보인다.
- G4의 실행 패널과 실행 설정은 하나의 `RunServices`와 그 실행 조정자를 공유한다. 대화 상자의 id는 `hbstudio.dialog.run_settings`이다. `RunSettingsEvent::Close`를 받으면 셸이 그 대화 상자를 닫는다. 새 실행이 시작되면 실행 패널을 보이고 포커스를 빼앗지 않는다. 저장, 현재 분석 대기, `Analysis::run_inputs`, 세션 열기와 실행·종료 사건 전달은 계약 58을 따른다(판정 57).
- 열린 폴더의 새 스캔과 레지스트리가 준비되면 작업공간이 준 기록 자리에서 이력을 한 번 읽는다. 실행이 끝나면 현재 열린 폴더의 이력을 다시 읽는다. 저장된 결과를 열면 판정의 원천, 실제 파일과 줄, 같은 줄·옮겨진 줄·사라진 줄이 계약 58의 값으로 보인다.
- 시작할 때 세션은 `Idle`이고 엔진을 띄우지 않는다. 시작 확인 전과 팔레트·이력 열기는 프로세스를 만들지 않는다. 정상 실행 끝은 `끝내기`이고 창을 닫을 때는 기존의 저장 안 된 탭 확인 뒤 `abandon_session`으로 제어 EOF를 보낸다. 창은 엔진을 기다리지 않는다. OS 종료가 관찰된 뒤 다음 시작의 이력에서 그 실행의 중단을 확인한다(OD-8·36). EOF만으로 프로세스 종료를 판단하지 않는다.
- `tests/run/`은 한도 있는 감독기와 gpui 시험 플랫폼에서 실제 배치의 `hbs.exe`, `hbs-sim.exe`를 사용한다(OD-10). 제품 팩과 예제 프로젝트의 사본, 앱의 사용자 팩·신뢰·UI 상태는 스크래치다. 엔진은 이 PC의 실제 사용자 팩·신뢰 자리를 읽는다. 그 자리에서만 생긴 문제 줄은 단언하지 않는다. 서로 다른 입력을 골라 거절되면 이름과 양쪽 다이제스트를 포함한 엔진의 원문 사유로 시험이 실패한다(OD-44).
- 창 닫기 사례 하나는 판정 58에 따라 실제 엔진과 계약 44의 시험용 시뮬레이터를 조합한다. 새 스크래치의 테스트 본문 첫 호출은 `main.set`이고 손 결함 계획은 역할 `main`, 멤버 `set`, 첫 번째 발생의 `no_reply`다. `Running`과 그 테스트의 진행 프레임을 관찰하고 창을 닫는다. 기록의 제어 EOF, 안전 지령과 끝 상태, 꼬리, OS가 확인한 종료, 다음 시작에서 이력으로 연 기록의 `중단`을 확인한다. 통과·다시 실행·다이제스트 거부는 정식 시뮬레이터로 검사한다.
- 손 기준은 14장의 `tests/boot.hbt`와 `duts/ecu_a.dut.toml`이다. 원문 편집의 정적 진단이 나타나고 사라진 뒤 저장하고 실행한다. 시뮬레이션에서 두 테스트 `Boot banner and current`, `Marker in RAM`이 `통과`다. 실행 단계 `시뮬레이션 실행`과 증거의 원천 `시뮬레이션`을 각각 확인한다. 첫 테스트의 선언은 17행이며 그 앞에 주석 한 줄을 삽입하면 연결된 줄은 18행이다. 다시 실행한 뒤 이력 두 항목, 디스크 입력 변조 후 판정 없는 거절과 창을 닫은 뒤의 중단 기록을 본다. 실제 Windows의 키·창 응답성과 글자 배치는 소유자 확인 대상이다.

### 49.33.1 실행 패널의 사건, 반복 회차, 수락 기록 파일 (꾸러미 FX-UI2, FX-UI2b, 판정 96; FX-UI2 요청 2, FX-UI2b 요청 3)

- **수락 기록 파일의 자리.** 조립은 시작할 때(`register_run_events`) 실행 모델에 앱 로컬 폴더(`AppFolders::local`, 로컬 앱 데이터의 `hbstudio`)의 `reviewed-run-inputs.txt`(`hbs_runs::reviewed_input::RECORD_FILE`)를 준다(`Runs::keep_reviews_in`, 계약 36의 FX-UI2 절). 그 파일이 수락한 통전·설정값 증가의 줄을 세션 너머로 지닌다. 프로젝트 폴더에 두지 않는다(버전 관리로 나갈 수 있다). 앱 폴더가 없으면 파일을 주지 않는다: 그때 앱은 세션의 무엇도 남지 않는다는 까닭을 이미 알린다. 그 파일을 쓰지 못하면(`RunsEvent::ReviewRecordFailed`) 두 언어의 경고 알림이다. 품질 규칙의 PC 단위 상태(ST-2)다.
- **`RevealReview`.** Ctrl+Shift+F5(마지막 실행 다시)의 확인 화면이 실행 패널에 그려질 때 패널이 `hbs_view_run::RevealReview`를 낸다. 조립은 실행 패널을 앞으로 낸다(새 실행이 시작될 때와 같다. 포커스는 패널이 확인 화면의 취소에 둔다).
- **`LoopRounds`(FR-GAP-20의 (3)).** 조립은 실행 패널에 `RunPanel::set_loop_rounds`로 반복 회차의 전체를 답하는 함수를 준다. 패널은 계획을 갖지 않는다. 함수는 실행한 테스트 파일의 열린 문서의 분석 계획에서 그 줄을 둘러싼 반복의 횟수를 바깥부터 준다(`repeat`이 적은 수, `for each`의 값 수, 실행이 정하는 횟수는 `None`). 그 계획의 첫 파일 다이제스트가 요청의 테스트 파일 다이제스트일 때만 답한다(다른 바이트의 계획으로 짓지 않는다). 그 밖에는 답이 없고 패널은 `모름(이 실행의 계획 없음)`이다(`hbs_view_run.md`의 FX-UI2b 절).
- 시험: `tests/fx_ui2`의 `lines_accepted_before_a_restart_are_reviewed_before_the_first_run_after_it`, `the_run_panel_comes_forward_when_it_shows_a_rerun_confirmation`, `tests/fx_ui2b`의 `a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes`.

### 49.33.2 실행 설정의 이미지 파일 (꾸러미 FX-START, 판정 96 물결 3, FR-FNB-27)

- **경로 창.** 실행 설정이 이미지 행에서 `hbs_view_run::ImageFileWanted {name}`을 내면 조립(`assembly_run.rs`)이 시스템의 경로 창(`prompt_for_paths`, 파일 하나, 폴더 아님)을 열고 고른 경로를 `RunSettingsView::set_image(name, path)`로 준다. 취소하면 아무것도 바꾸지 않는다. 창이 실패하면 경고 알림 `Image file · Unavailable (the system path window failed)`/`이미지 파일 · 쓸 수 없음(시스템 경로 창이 실패함)`, 답 없이 끝나면 `… (the system path window gave no answer)`/`…(시스템 경로 창이 답하지 않음)`이다. 플랫폼이 준 실패의 글은 한 언어라 보이지 않는다. 설정이 거부하면(실행을 준비하는 중, 선언하지 않은 이름) 그 거부의 글이 경고 알림이다. 파일을 읽거나 해시하지 않는다(엔진이 시작 때 해시한다, `hbs_wire.md` 25.1.1절).
- **벤치가 연결된 동안(`fix.md` R2).** 경로 창은 조립의 다른 경로 창처럼 경고 `hbstudio.system-path`(「시스템 경로 창이 열린 동안에는 안전 상태로 키(Ctrl+Shift+F12)를 쓸 수 없습니다」, [취소]/[경로 창 열기], `assembly_bench.rs`의 `PathPurpose::Image`) 뒤에 연다(49.13). 주 창의 덮개는 하나라 실행 설정이 경고에 자리를 비키고(대화 상자를 닫고 그 뷰를 지닌다), 경고에 답하면 같은 실행 설정이 돌아온다(`Assembly::run_settings_back`): [경로 창 열기]면 그 위에 경로 창이 열리고, [취소]면 아무것도 바꾸지 않는다. 경고를 열지 못하면 그 까닭의 알림 뒤 설정이 돌아온다.
- **실행.** 여러 파일·여러 프로필·이미지·실제 속도의 실행은 실행 설정과 실행 모델이 제어 `Start`로 엔진에 보내고 엔진이 `hbs run`과 같이 푼다(`hbs_view_run.md`, `hbs_runs.md`의 FX-START 절). 조립이 더하는 것은 위의 경로 창뿐이다.
- **시험.** `tests/fx_start`(한도 있는 감독기 아래 실제 `hbs.exe`와 `hbs-sim.exe`, 예제 프로젝트): 고치고 저장하지 않은 `pair_a.hbt`에 다른 철자의 경로로 탭에 열린 `pair_b.hbt`와 태그 `pair`를 고르면 `저장하고 실행`, 한 실행이고 그 기록이 같은 파일의 `hbs run … --tag pair`의 것(머리의 가린 자리 밖), `ecu_a`와 `ecu_b`가 두 실행이고 각 기록이 그 프로필의 `hbs run`의 것이며 패널의 차례가 실패한 `ecu_b`를 앞에 두고 그 뒤 프로필 하나의 실행에는 차례가 없음, 이미지 행의 경로 창(파일 하나)으로 고른 파일의 기록이 `hbs run --image`의 것이고 고정이 다른 프로필은 `image-digest-mismatch`. 프로세스 없이: 다른 탭의 저장 안 된 글의 태그와 테스트가 범위 행에 있음(`the_scopes_of_a_file_open_in_another_tab_are_those_of_its_open_text`), 벤치가 연결된 동안 경고 뒤에 경로 창이 열리고 같은 설정이 그 파일을 받음(`while_a_bench_is_connected_the_image_window_opens_after_the_warning`).

탭 저장 요청(49.5)은 원문 보기에서 진행 중인 조합을 한 번 확정한 뒤 그 판을 저장한다. 창 닫기(49.6)는 앞서 요청한 화면 상태 쓰기의 응답을 받은 뒤 마지막 세션 상태를 쓴다. 저장소가 유휴 상태가 되고 마지막 응답을 받은 뒤 창을 닫는다.

## 4단계 창 조립 계약 (49.13 확장)

조립은 셸의 MakeSafe 앱 동작을 한 번 등록해 현재 벤치 세션의 안전 요청으로 보낸다. 장비 연결·세대 변경·닫기 결과는 Station의 확인을 받아 셸과 맞춘다. 닫기의 안전 응답은 해당 요청으로만 반영한다. 설정 창에도 같은 앱 동작이 닿는다. 시스템 경로 창이 키를 가져가는 동안은 전용 키가 도달하지 않는다. 연결 중 이 창을 열기 전에 그 한계를 표시한다. 실제 Windows 포커스와 시스템 창은 소유자 확인 필요다.

### 안전 상태로와 남은 통전의 알림, 허가의 테스트 묶음 (꾸러미 FX-UI2, 판정 96; FX-UI2 요청 2)

- **보낼 수 없는 안전 상태로(FR-UXB-5).** 상태 표시줄의 [안전 상태로]와 Ctrl+Shift+F12가 지금 보낼 수 없으면 요청을 조용히 버리지 않는다. 경고 알림 `안전 상태로 · 쓸 수 없음(<이유>)` / `Make safe · Unavailable (<reason>)`이고, 이유는 상태 표시줄, 설정 창, 벤치 패널의 단추와 팔레트의 줄이 그린 이유다(`BenchSnapshot::make_safe_unavailable`): `safety_request_unavailable_in`의 이유이되, 살아 있는 연결 없이 기록부를 읽지 못했으면 `통전 기록부를 읽지 못함: <글>`이다(꾸러미 FX-SAFE3, 아래 「연결 없이 안전 상태로」). 그 요청을 실을 엔진 세션이 없으면(진행 중인 안전 상태로나 닫기가 아니면) ` · 요청을 보내지 않음: 장비를 직접 확인하세요` / ` · The request was not sent: check the devices directly`가 붙는다. 벤치 패널의 [안전 상태로]는 같은 이유로 꺼져 있다.
- **남은 통전(FR-GAP-12).** 조립은 시작할 때 이 PC의 통전 기록부를 배경에서 한 번 읽는다(`hbs_workspace::energize_channels`). 앞 세션이 남긴 채널이 있으면 경고 알림 `통전 가능성 남음 · 벤치 <b> · 장비 <d> · 끝점 <e> · 채널 <c> · 역할 <r>; … · [안전 상태로]로 벤치를 연결하지 않고 저장된 안전 계획을 보내거나 장비를 직접 확인하세요` / `May still be energized · … · Make safe sends their saved safety plan without connecting the bench, or check the devices directly`다(ux 3절의 고정 낱말 `통전 가능성 남음`. FX-SAFE 수정 회차 1의 R1: 연결 없는 길을 말한다). 벤치 패널도 그 채널을 보이지만 패널을 열 때에야 만들어질 수 있어서 조립이 직접 읽는다. 기록부를 읽지 못하면 `통전 기록부 · 쓸 수 없음(<이유>)`이다. 남은 채널이 없으면 알림이 없다. 실제 통전의 확인이나 측정이 아니다.
- **허가의 테스트 묶음(FR-UXB-8).** 무인 실행 허가 대화상자(`ApprovalPurpose::Permit`)를 열 때 조립은 활성 문서의 실행 입력(`Analysis::run_inputs`의 테스트 경로와 입력 다이제스트)을 그 허가의 테스트 묶음으로 제안한다(`ApprovalDialog::offer_test_bundle`): 그 테스트의 실행이 내는 묶음이다(설계 7장). 제안할 수 없으면 까닭을 준다: `열린 테스트 문서 없음`, `현재 분석이 없음`, 실행 입력이 없는 까닭(`hbs_view_run::run_inputs_reason`, 설정 창과 같은 글).
- 시험: `tests/fx_ui2`의 `make_safe_that_cannot_be_sent_says_why_and_what_to_do`, `channels_left_energized_by_an_earlier_session_are_named_at_start`. 테스트 묶음의 제안은 `hbs_view_bench`의 허가 대화상자 시험이 본다.

#### 연결 없이 안전 상태로 (꾸러미 FX-SAFE, 판정 96 물결 3, FR-GAP-12의 남은 몫)

앞 세션이 전원을 넣은 채 죽은 뒤 남은 채널을 알리고, 연결 없이 안전 상태로 보낸다(DUT-8, UC-3.10 흐름 1~2). 길은 명령줄 `hbs safe --bench <파일>`과 같은 엔진의 길(`bench.recover`, `hbs_wire.md` 29.1)이다. 조립은 새 안전 구현을 두지 않고, 엔진이 답한 것만 보인다. 코드는 `src/assembly_bench.rs`의 FX-SAFE 몫이다.

- **읽기.** 조립은 시작할 때, 프로젝트 폴더가 열릴 때(뿌리가 바뀔 때), 복구의 답 뒤에 통전 기록부를 배경에서 읽는다(`hbs_workspace::energize_channels`). 읽을 때마다 그 읽기를 Station에 준다(`hbs_view_bench::ledger::reading`). 주는 길은 아래 「읽기의 차례」다: 배경 읽기는 읽기 전에 받은 번호로 주고(`Station::begin_ledger_read`, `note_ledger_read`), `Station::note_ledger`는 곧바로 끝나는 읽기(저장소 위치 자체가 오류)뿐이다(꾸러미 AIC-C, BB-FG 별도 검토 F1). 벤치 패널의 읽기(처음과 [통전 기록부 다시 읽기])도 같은 값을 바꾼다. 조립은 기록부를 따로 지니지 않는다: 물음의 채널, 가용성, 묻는 채널은 Station의 마지막 읽기(`BenchSnapshot::ledger`)이고, 화면의 행과 같은 읽기다(수정 회차 1의 F2). 시작의 알림 줄은 위 FX-UI2 절이다.
  - **읽기의 차례(꾸러미 BB-FG, BB-X-4).** 조립의 읽기도 읽기 전에 Station에서 번호를 받고 읽은 것을 그 번호로 준다(`Station::begin_ledger_read`, `note_ledger_read`, `hbs_station.md` 「읽기의 차례」). 그래서 시작·프로젝트·답 뒤의 읽기와 벤치 패널의 읽기가 어느 차례로 끝나든, 연결 없는 [안전 상태로]의 가용성, 패널의 행, 상태 표시줄은 가장 늦게 시작한 읽기를 따른다. 읽기 하나가 실패해도 같다. 읽기가 끝나면 알림과 물음은 그 읽기가 아니라 Station의 마지막 읽기로 말한다: Station이 받지 않은 읽기(더 늦게 시작한 읽기가 먼저 왔다)는 아무것도 말하지 않는다. 다만 시작의 읽기는 받지 않았어도 시작 알림을 그 마지막 읽기로 한 번 말한다. 물음은 지금처럼 같은 채널과 폴더로 두 번 묻지 않는다. 저장소 위치 자체가 오류인 읽기는 곧바로 끝나는 읽기(`note_ledger`)다. 시험: `tests/bb_fg/ledger.rs`의 `the_start_and_panel_reads_that_end_after_a_later_read_leave_its_channels`(빈 기록부로 주 창이 열린 때 시작과 패널의 첫 읽기가 배경을 기다리는 동안 더 늦게 시작한 읽기가 `desk3`의 두 채널을 먼저 주고, 그 뒤 두 읽기가 끝나도 상태 표시줄의 [안전 상태로], 연결 없는 가용성, 패널의 [안전 상태로], 시작 알림과 물음이 그 두 채널), `an_earlier_read_that_ends_after_the_start_and_panel_reads_changes_nothing`(주 창 전에 시작한 빈 읽기가 두 읽기 뒤에 끝남).
- **알림과 그 동작.** 남은 채널이 있으면 물음 `hbstudio.bench.left-energized`를 띄운다. 제목 `Channels that may still be energized` / `통전 가능성 남은 채널`, 본문은 [안전 상태로]가 연결 없이 엔진으로 벤치마다 저장된 안전 계획을 보낸다는 것이다. 세부는 채널마다 한 줄 `통전 가능성 남음 · 벤치 … · 장비 … · 끝점 … · 채널 … · 역할 … · 벤치 파일 <경로>`이고, 파일을 모르면 `· 벤치 파일 · 쓸 수 없음(<이유>)`다. 답은 `닫기`(처음 초점, Escape)와 `안전 상태로`다. 프로젝트를 훑는 동안에는 띄우지 않는다(벤치 파일을 아직 모른다). 같은 채널과 같은 폴더로 두 번 묻지 않는다. 다른 물음이 떠 있으면 같은 글을 알림에 남긴다. 엔진이 답한 뒤의 다시 읽기는 다시 묻지 않는다.
- **벤치 파일.** 기록부의 벤치 이름 `<b>`의 파일은 열린 프로젝트의 `<b>.bench.toml` 하나다(설계 14: 벤치 이름은 파일 이름과 같다, `hbs_bench.md`의 `name-mismatch`). 없으면 `프로젝트에 <b>.bench.toml 없음`(목록이 잘렸으면 `잘린 프로젝트 목록에 <b>.bench.toml 없음`), 여럿이면 `<b>.bench.toml 파일 <n>개: <경로>, …`, 프로젝트가 없으면 `열린 프로젝트 없음`, 훑는 중이면 `프로젝트를 훑는 중`이다. 첫 일치를 고르지 않는다. 엔진은 그 파일의 주소와 unit으로 기록부 항목을 찾는다(`hbs safe`와 같다).
- **누르기.** 물음의 [안전 상태로], 상태 표시줄의 [안전 상태로]와 Ctrl+Shift+F12, 벤치 패널의 [안전 상태로]는 연결이 있으면 지금처럼 그 연결의 `bench.safe`다. 연결이 없고(또는 그 엔진 세션이 끝났고) Station의 마지막 읽기에 채널이 있으면 벤치마다 그 파일로 복구를 묻는다(`Station::request_bench(BenchRequest::Recover)`, 물은 채널은 그 읽기의 그 벤치 채널). 벤치 패널의 `통전 가능성 남음` 행(Enter, Space, 두 번 누르기)은 그 행의 벤치만 묻는다(`hbs_view_bench::LedgerSafe`). 보낼 수 없으면 `연결 없이 안전 상태로 · 쓸 수 없음(<이유>)`이고 이유는 `BenchSnapshot::recovery_unavailable`의 지금 사실이다(벤치가 연결되어 있음, 엔진 응답 대기, 통전 기록부를 읽지 않음, 통전 기록부를 읽지 못함: <글>, 마지막 조회의 통전 기록부에 채널 없음, 마지막 조회의 통전 기록부에 벤치 <b>의 채널 없음). 누르기는 말없이 사라지지 않는다. 파일을 못 찾은 벤치는 `안전 상태로 · 벤치 <b> · 벤치 파일 · 쓸 수 없음(<이유>) · 요청을 보내지 않음: 장비를 직접 확인하세요`이고 보내지 않는다. 엔진 세션이 없으면 탐색처럼 세션을 연다. 복구는 하나씩 보낸다: 다른 벤치 요청의 답을 기다리는 동안에는 기다린다. 같은 파일을 두 번 줄 세우지 않는다. 곧 보내지 못한 누르기는 그 자리에서 경고 알림 `연결 없이 안전 상태로 · 벤치 파일 <경로> · 요청됨 · 엔진 응답 대기 · 앞선 벤치 요청의 답 뒤에 보냄`(세션이 준비되지 않았으면 `· 엔진 세션이 준비되면 보냄`) / `Make safe without a connection · Bench file <path> · Requested · Awaiting engine response · sent after the answer of the bench request before it`(`· sent once the engine session is ready`)이다(수정 회차 1의 F4, ux 3절의 벤치 요청 낱말).
- **상태 표시줄의 [안전 상태로](꾸러미 FX-SAFE2, 판정 「FX-DOC2의 요청에 대한 판정」 3).** 조립은 Station이 바뀔 때마다(`sync_bench_chrome`) 셸에 `set_safety_offered(<마지막 읽기에 채널이 있음>)`을 준다(`hbs_shell.md` 「4단계 안전 제어」). 그래서 연결이 없어도(앞 세션이 전원을 남긴 채 죽은 뒤 앱을 다시 띄운 때도) Station의 마지막 읽기(`BenchSnapshot::ledger`)에 채널이 남았으면 상태 표시줄의 첫 자리에 [안전 상태로]가 그려지고, 누르면 위의 누르기(`bench.recover`)다. 켜짐과 꺼짐, 그 이유는 Ctrl+Shift+F12와 벤치 패널의 [안전 상태로]와 같은 `safety_request_unavailable_in`이다: 연결이 없으면 `recovery_unavailable(None)`의 판단이라, 복구가 답을 기다리는 동안 `쓸 수 없음(엔진 응답 대기)`로 꺼진다(눌러도 보내지 않고 그 까닭의 알림 `안전 상태로 · 쓸 수 없음(엔진 응답 대기)`). 마지막 읽기에 채널이 없고(읽기 전도 그렇다) 연결도 없으면 그리지 않는다. 읽지 못한 읽기와 설정 창의 단추는 다음 항목이다(FX-SAFE3). 답 뒤에 다시 읽은 기록부에 채널이 없으면 단추가 사라진다. 새 화면 라벨과 새 상태 낱말은 없다. 시험: `tests/fx_safe/status_bar.rs`의 `without_a_connection_the_status_bar_makes_the_ledgers_channels_safe`(연결 없이 시작과 프로젝트를 연 뒤에 단추가 켜져 있고, 누르면 재생 상대가 손 대화록 `recover.transcript`와 같은 요청을 받음), `without_channels_there_is_no_button_and_while_a_recovery_waits_it_is_off`(손 장벽 `BenchBarrier`: 빈 기록부에는 단추가 없고, 패널의 읽기가 채널을 찾으면 그려지고, 누른 복구가 기다리는 동안 그 까닭으로 꺼지고 다시 보내지 않으며, 채널을 지운 답 뒤의 읽기에서 사라짐).
- **설정 창의 [안전 상태로]와 읽지 못한 기록부(꾸러미 FX-SAFE3, FX-SAFE2의 요청 1·3).**
  - **그리는 조건.** 설정 창은 그 단추를 상태 표시줄이 그릴 때 그린다(`SettingsView::set_safety_drawn`, `hbs_view_settings.md` 49.10). 조립은 셸에 주는 두 입력, 연결된 벤치(`set_connected_bench`에 준 닫기 대상)와 연결 없이 그림(`set_safety_offered`)으로 셸의 규칙(둘 가운데 하나)을 그대로 센다(`sync_settings_safety`, 두 입력을 줄 때마다). 벤치 상태 글과는 따로다: 글만, 단추만, 둘 다 있을 수 있다. 그래서 연결 없이 기록부에 채널만 남았으면 설정 창에도 켜진 단추가 있다.
  - **한 판단.** 두 창의 켜짐, 꺼짐, 이유는 같은 `BenchSnapshot::make_safe_unavailable`이고(`hbs_station.md` 「두 창의 [안전 상태로]」), 누르면 둘 다 Ctrl+Shift+F12와 같은 누르기다(위, 연결이 없으면 `bench.recover`).
  - **읽지 못한 기록부.** 셸에 주는 `set_safety_offered`는 `BenchSnapshot::safety_offered()`다: 마지막 읽기에 채널이 있거나, 기록부를 읽지 못했을 때다. 그래서 연결이 없고 마지막 읽기가 실패면 두 창의 단추가 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)` / `Unavailable (the energization ledger could not be read: <text>)`로 꺼진 채 그려진다. 앞 세션이 전원을 남겼는지 모르는 것도 값이다(정직성 2절 2): 시작 알림 한 번에 그치지 않는다. 누르면 알림 `안전 상태로 · 쓸 수 없음(통전 기록부를 읽지 못함: <글>) · 요청을 보내지 않음: 장비를 직접 확인하세요`이고 아무 요청도 가지 않는다. 다시 읽어 채널을 찾으면 켜지고, 빈 기록부면 사라진다. 읽기 전이고 연결도 없으면 그리지 않는다.
  - **다섯 곳(수정 회차 1의 F1).** 벤치 패널의 [안전 상태로], 벤치 쪽, 팔레트의 [벤치: 안전 상태로] 줄의 이유(`hbs_view_bench::BenchAction::unavailable`)도 같은 `make_safe_unavailable`이다. 그래서 연결 없이 기록부를 읽지 못했으면 상태 표시줄, 설정 창, Ctrl+Shift+F12의 알림, 벤치 패널, 팔레트가 모두 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`이다(전에는 벤치 패널과 팔레트만 `연결 안 됨`). 팔레트의 줄은 그 두 언어로 `OneLine::bilingual_shared`를 짓는다(`src/assembly_register.rs`, 줄바꿈은 빈칸 하나로, `status::one_line`).
  - 새 화면 라벨과 새 상태 낱말은 없다(이유 글은 Station이 이미 내는 것이다). 시험: `tests/fx_safe/settings.rs`의 `the_settings_window_makes_the_ledgers_channels_safe_as_the_status_bar_does`(상태 글 없이 채널만 남은 기록부로 시작해 설정 창을 열면 두 창에 켜진 단추가 있고, 설정 창의 단추를 누르면 재생 상대가 손 대화록 `recover.transcript`와 같은 요청을 받음), `an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`(임시 폴더의 깨진 기록부와 손 장벽: 두 창의 단추가 저장소의 글로 된 그 이유로 꺼져 있고, 벤치 패널의 단추와 팔레트의 줄도 같은 이유이며, 상태 표시줄·설정 창·Ctrl+Shift+F12의 누르기가 그 이유를 세 번 알리고 아무것도 보내지 않으며, 다시 읽어 채널을 찾으면 켜져 설정 창의 누르기가 복구를 보내고, 빈 기록부면 두 창에서 사라지고 설정 창의 포커스가 검색 칸으로 가며, 연결된 벤치에도 두 창이 함께 그림), `tests/fx_wiz/reasons.rs`의 `the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`(읽지 못한 기록부의 상태를 더함).
- **결과.** 답이 오면 알림 `연결 없이 안전 상태로 · 벤치 파일 <경로> · <상태>; <낱말> · <채널 이름>[ · 엔진이 기록부 항목을 지움][ · <이유>]; …`다. 상태와 낱말은 `hbs_view_bench::ledger`의 것이다(벤치 패널의 행과 같은 글): 엔진이 모든 항목을 확인하고 물은 채널을 모두 불렀으면 `안전(확인됨)`(`LedgerRecovery::confirmed`), 아니면 `안전 미확인`, 엔진의 거부와 보내지 못함은 `쓸 수 없음(<이유>)`, 답을 잃으면 `알 수 없음 · 응답을 잃음: <까닭>`이고 물은 채널마다 `알 수 없음`이다. 채널의 낱말은 엔진이 준 끝 상태(확인됨 / 지령됨(확인 불가) / 실패 / 알 수 없음)이고, 엔진이 안전 동작을 보내지 않은 채널은 `알 수 없음 · 쓸 수 없음(<이유>)`, 물었으나 답이 부르지 않은 채널은 `알 수 없음 · <이름> · 쓸 수 없음(엔진의 답에 이 채널의 결과 없음)`이다(수정 회차 1의 F1). 확인되면 경고, 아니면 오류 알림이다. 그 뒤 기록부를 다시 읽는다: 남은 것은 엔진이 지우지 않은 것이다. 조립은 답으로 채널을 지우지 않는다. 기다리는 동안 상태 표시줄의 벤치 글은 ` · 안전 상태로 · 요청됨 · 엔진 응답 대기`를 붙인다.
- **새 화면 라벨**(영어 / 한국어): `Channels that may still be energized` / `통전 가능성 남은 채널`, `Close` / `닫기`, `Make safe` / `안전 상태로`(물음의 답), `Bench file <경로>` / `벤치 파일 <경로>`, `Bench file · Unavailable (<이유>)` / `벤치 파일 · 쓸 수 없음(<이유>)`, `Make safe without a connection` / `연결 없이 안전 상태로`, `Ledger entry cleared by the engine` / `엔진이 기록부 항목을 지움`, `Reply lost: <까닭>` / `응답을 잃음: <까닭>`, `A bench is connected` / `벤치가 연결되어 있음`, `the engine session ended: <끝>` / `엔진 세션이 끝남: <끝>`, `the path cannot be sent over the control channel` / `경로를 제어 통로에 보낼 수 없음`, 벤치 파일을 못 찾은 까닭 다섯. 수정 회차 1에서 더한 것: `the engine's answer has no result for this channel` / `엔진의 답에 이 채널의 결과 없음`, `sent after the answer of the bench request before it` / `앞선 벤치 요청의 답 뒤에 보냄`, `sent once the engine session is ready` / `엔진 세션이 준비되면 보냄`, Station의 까닭 넷(`hbs_station.md`), 시작 알림의 끝 글(위 FX-UI2 절). 새 상태 낱말은 없다.
- 시험: `tests/fx_safe/`의 `the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection`(시작의 알림 글과 물음, 프로젝트를 연 뒤의 물음, [안전 상태로], 답의 알림, 다시 읽은 기록부: 답으로 센 것과 다른 기록부 `energize-after.json`, 손 대화록과 같은 요청), `a_lost_answer_leaves_each_channel_unknown_and_in_the_ledger`(Ctrl+Shift+F12, 답 없이 끝난 엔진, 다시 보내지 않음), `a_ledger_row_of_the_bench_panel_makes_its_bench_safe`, `the_bench_panels_ledger_read_is_what_make_safe_goes_by`(F2: 빈 기록부로 시작한 뒤 패널의 다시 읽기가 찾은 채널을 상태 표시줄의 [안전 상태로]가 묻고, 그 전과 마지막 읽기에 없는 벤치의 누르기는 지금의 까닭을 말한다), `a_press_behind_another_bench_request_says_it_waits_and_goes_after_it`(F4: 탐색이 걸린 동안의 누르기, `recover-after-discover.transcript`), `a_bench_without_its_file_in_the_project_is_said_and_not_sent`, `an_engine_that_does_not_start_is_said_once_and_nothing_waits`(누른 자리의 `엔진 세션이 준비되면 보냄` 알림 하나, 복구를 위해 연 엔진 세션이 준비되기 전에 끝나면 `연결 없이 안전 상태로 · 쓸 수 없음(엔진 세션이 끝남: <끝>) · 요청을 보내지 않음: 장비를 직접 확인하세요`이고 다른 세션을 다시 열지 않는다). 엔진은 재생 상대 `hbs-peer.exe`와 `fixtures/s9/safe/`의 손 대화록이고, 기록부는 시험의 임시 폴더다. 엔진이 확인한 채널을 기록부에서 지우는 것은 시험이 그 대신 파일을 바꿔 둔다. 실제 엔진의 길은 `hbs_cli`의 `bench_run::interactive::recovery`가 본다.

## 49.22 벤치와 DUT 선택, 환영 쪽

빈 작업공간의 환영 동작은 [38.4](hbs_view_welcome.md)를 따른다. 선택한 DUT와 벤치는 창의 작업공간에 속하고 실행 중에는 바꿀 수 없다. DUT를 바꾸면 그 DUT로 얻은 기존 계획과 사전 점검의 낡음을 표시한다. 벤치 패널과 무장 내용은 [38.1~38.2](hbs_view_bench.md), DUT 프로필 쪽은 [38.3](hbs_view_dut.md)을 따른다. 두 창의 안전 키와 연결된 창의 닫기 순서는 [셸 계약](hbs_shell.md)을 따른다. 조립은 같은 Station의 연결 세대와 요청에 해당하는 결과를 전달한다. 시스템 경로 창을 열기 전에 전용 키가 거기까지 닿지 않는다는 사실을 표시한다.

벤치 패널·벤치 문서와 설정 흐름, DUT 프로필 쪽과 환영 쪽을 기존 작업공간 모델에 연결한다. 실제 연결·무장의 수명은 같은 Station에 묶인다.

### 49.22.1 새 프로젝트 (꾸러미 FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

- **여는 길.** 환영 쪽의 `새 프로젝트`(`WelcomeAction::NewProject`, `hbs_view_welcome.md` 38.4.1)를 받으면 조립(`assembly_welcome.rs`)이 예제 열기처럼 먼저 벤치 연결과 실행을 본다(`쓸 수 없음(벤치 연결 또는 실행 중)` 알림). 그다음 시스템 폴더 창(확인 단추의 글 `폴더 선택` / `Select folder`, 창의 언어. 꾸러미 UXR-L2, ADR 0070 B.5. 전에는 `새 프로젝트를 만들 폴더 선택` 같은 문장)을 띄우고, 고른 폴더로 주 창에 대화상자 `hbstudio.new_project`를 연다: `hbs_view_dut::NewProjectWizard`(`hbs_view_dut.md` 38.3.1)이고 레지스트리 공급은 창의 것이다. 고르지 않고 닫으면 아무 일도 없다. 레지스트리 공급이 없으면 `쓸 수 없음(레지스트리 없음)`이다.
- **만든 뒤.** 마법사의 `Created`에 대화상자를 닫고 곧바로 연다: `open_folder(프로젝트 폴더)`, 작업공간 문맥을 그 DUT 프로필과 대상 시뮬레이션으로(`WorkspaceContext::set(프로필, 벤치 없음, Simulation)`), 시작 테스트를 탭으로(`open_document`). 예제를 여는 길과 같다. 쓰는 사이에 벤치가 연결되었거나 실행이 시작되었으면 프로젝트는 남고 열지 않으며 경고 알림 `프로젝트를 {폴더}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)` / `Project created at {folder} and not opened: Unavailable (bench connected or run in progress)`이다. `Cancel`에는 대화상자만 닫는다.
- **실행.** 연 프로젝트의 시작 테스트는 앱의 시뮬레이션 실행(F4의 실행 설정, `hbs_view_run`)으로 돈다. 따로 짓는 길은 없다.
- **팔레트(수정 회차 1, F1).** 명령 `hbstudio.project.new_project`(`Project: New project` / `프로젝트: 새 프로젝트`)가 환영 쪽 단추와 같은 길로 마법사를 연다(`welcome_action(WelcomeAction::NewProject)`: 같은 확인, 같은 폴더 창, 같은 대화상자). 그래서 환영 쪽을 닫았거나 프로젝트를 연 뒤에도 닿는다.
  - 표는 조립 자신의 것이고 `assembly_commands.rs`의 `newprj` 모듈에 있다(`lib.rs`가 범위 밖이라 FX-RES의 표처럼 내보내지 않는다). 등록 차례는 FX-PRJ의 명령 다음이다.
  - id는 그 표에 한 번 적힌다(FX-CLEAN의 규칙). 팔레트의 가용성 검사(`assembly_register.rs`)가 표의 상수를 부른다.
  - 가용성: 벤치가 연결되었거나 끝나지 않은 실행이 있으면 `쓸 수 없음(벤치 연결 또는 실행 중)`으로 꺼진다. 환영 쪽 단추가 꺼진 모양으로 그려지는 이유와 같다. 그 밖에는 늘 켜진다.
  - 팔레트의 줄 수 시험(`tests/scenario/commands.rs`)이 이 명령 하나를 센다(`+ 1`).
- 시험: `tests/fx_newprj`의 다음 시험이다.
  - `a_new_project_is_written_opened_checked_and_run_in_simulation`: 빈 폴더, 한 타입의 역할 둘, 한계 하나, [만들기]. 손 기준과 바이트로 같은 파일, 열린 프로젝트, 실제 `hbs.exe check`의 종료 0, 앱의 시뮬레이션 실행의 판정 줄 둘을 본다.
  - `steps::each_step_refuses_what_the_declarations_do_not_hold_and_writes_nothing`
  - `steps::under_a_bench_connection_the_new_project_is_not_opened`
  - `palette::the_palettes_new_project_opens_the_wizard_and_is_off_while_a_bench_is_connected`
  - `palette::the_new_project_commands_id_is_written_once`

## 5단계 · 디버그와 패널

셸이 모니터와 팩 관리자에 기존 창의 station·workspace 상태를 주고, 실행/기록·소스 보기와 공통 선택을 연결한다. 실제 장비나 외부 프로그램에 직접 접속하는 뷰는 없다.

### 계획 재생 (꾸러미 FX-REPLAY, 판정 96 물결 3; FR-GAP-4, FR-UXB-2, FR-ALL-09)

실행도 기록 걷기도 없을 때 디버그 키가 테스트 파일의 계획 재생을 열고 걷는다(설계 8장, DEB-6, ux 7절). 재생은 실행·디버그 패널이 지닌다(계약 58의 FX-REPLAY 절). 자리와 답은 `hbs_debug`의 것이다(계약 54).

- **키의 차례**(`assembly_stage5.rs`의 `walker`, 지시의 판단 3). 디버그 명령 다섯(F5 계속, F6 일시 정지, F10, F11, Shift+F11)이 걷는 것은 이 차례로 정한다. 팔레트의 가용성과 키·명령의 동작이 같은 차례다.
  1. 진행 중인 실행(현재 실행이 끝나지 않음): 그 실행의 디버그 조작(전과 같다, 계약 54의 실행 중 표). 결과 패널에 포커스가 있어도 실행이 먼저다.
  2. 결과 패널에 포커스가 있으면 그 기록 걷기(전과 같다: 위치가 없거나 기록 끝이면 `쓸 수 없음(진행할 기록 위치 없음)`). 뒤에 바뀜(꾸러미 UXR-W3K): 열린 기록 걷기도 포커스와 상관없이 여기다. 결과 패널의 조작이 걷기를 연다(끝의 「꾸러미 UXR-W3K」).
  3. 패널이 계획 재생을 지니면 그 재생(재생 표의 칸: 켜짐, 또는 재생의 이유 `계획 끝`, `낡음`, `진행 중인 실행 없음` 따위).
  4. 활성 탭이 `.hbt` 문서이면 그 문서의 새 계획 재생. 첫 키는 재생을 열고 첫 자리에 세운다(그 키의 조작은 하지 않는다). 일시 정지는 재생에 할 일이 없어 이 경우 켜지지 않는다.
  5. 그 밖은 지금처럼 `쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)`이다.
  - 정지(Shift+F5, `shell.run.stop`)는 실행 패널의 정지다: 진행 중인 실행이 없고 재생이 있으면 재생의 Stop이다(계약 58). 뒤에 바뀜(꾸러미 UXR-W3K): 진행 중인 실행이 없고 기록 걷기가 열려 있으면 걷기를 닫는다.
- **재생 열기**(`open_plan_replay`). 엔진을 띄우지 않는다. 계획은 작업공간이 그 문서에 이미 지은 분석의 계획이다(문제 패널과 다이어그램이 쓰는 것). 열지 못하면 `계획 재생: 쓸 수 없음(<이유>)` / `Plan replay: Unavailable (<reason>)` 알림이다.
  - 분석이 아직 없으면 `찾는 중`, 실행 입력이 없으면 실행 설정과 같은 이유(`run_inputs_reason`: 저장 안 된 파일, DUT 프로필 없음 따위), 분석이 지금 것이 아니면 `문서 또는 분석 판이 바뀜`, 계획이 없거나 실행할 수 없으면 `실행 가능한 계획 없음`, 앞의 열기가 아직 진행 중이면 `계획 재생을 여는 중`이다.
  - 고르는 테스트는 그 문서의 디버그 범위다(`Documents::debug_scope`, 실행 설정이 마지막에 고른 것. 없으면 파일 전체). gutter와 중단점 목록이 같은 범위로 중단점을 푼다.
  - 중단점은 디버그 실행이 엔진에 보내는 것과 같다: `BreakpointBasis { analysis, saved, selection }`의 `capture`와 `resolve`가 그 문서와 계획 파일인 열린 문서의 중단점을 머리 줄과 함께 풀고, 정리 줄을 뺀 노드(`steps`)를 준다. 재생은 그 노드로 연다(`Replay::start_at_nodes`, 계약 54의 4.4절).
  - 재생의 바탕은 계획 파일인 열린 문서(그 문서는 0번, 가져온 파일은 `RunInputs::script_paths`의 자리)와 그 판이다.
  - 계획을 실행할 수 있게 하고, 고른 테스트를 정하고, 재생의 색인을 짓는 일은 배경 실행기에서 한다. 그 뒤 패널의 `start_replay`가 재생을 받는다.
- **드러내기와 표시**(`assembly_live_line.rs`의 `plan_replay_changed`). 패널의 `ReplayChanged`마다 재생의 자리를 실행 중 위치처럼 드러낸다.
  - 자리의 파일(그 다이제스트를 가진 실행 입력 하나)을 문서 서비스에 열고, 문서의 바이트가 그 자리의 바이트일 때만(`live_source_row`, 배경 실행기) 그 줄을 찾는다. 아니면 알림 `계획 재생 위치와 원문이 일치하지 않음` / `The plan replay position does not match the source`이다.
  - 그 탭을 앞으로 내되 보던 하위 보기(원문, 단계 카드, 다이어그램)를 바꾸지 않는다. 그 줄을 재생의 태그로 공유 선택에 낸다: 원문의 캐럿, 단계 카드와 다이어그램의 강조가 따른다.
  - 그 문서의 원문 보기, 단계 카드, 다이어그램에 `set_plan_position(줄, 계획 · n줄)`을 주고 다른 문서의 보기에는 없음을 준다. gutter는 실행 중 위치와 같은 표식을 그린다(계약 28·56·57의 FX-REPLAY 절).
  - 낡은 재생: 자리를 보였던 문서의 보기에 줄 없이 `계획 · 낡음`을 준다. 계획 끝이나 자리를 모를 때와 재생이 끝날 때는 모든 보기에서 지운다.
  - 실행이 멈춘 위치의 드러내기는 전과 같다. 멈추지 않은 실행은 기다리던 실행의 드러내기만 지우고 재생의 것은 그대로 둔다.
- **원천을 섞지 않는다.** 실행이 시작되면 패널이 재생을 끝낸다(계약 58). 결과 보기의 기록 걷기가 같은 기록에서 움직이면(`register_run_events`의 관찰: 보인 기록이 같고 위치가 다름) 조립이 패널의 `end_replay`를 부른다. 그 뒤 위치는 기록의 것이다.
- 새 화면 라벨(두 언어): `plan replay opening`/`계획 재생을 여는 중`, `The plan replay position does not match the source`/`계획 재생 위치와 원문이 일치하지 않음`. 보기의 글 `Plan · line {n}`/`계획 · {n}줄`, `Plan · Stale`/`계획 · 낡음`은 ux 3절의 위치 낱말과 신선도 낱말이다.
- 시험: `tests/fx_replay/`. 예제의 `tests/boot.hbt`를 F10으로 열어 재생 표의 칸을 손으로 옮긴 차례로 걷고(그룹 파일로 들어가고 나옴, 계획 끝의 이유, Stop), 테스트 파일과 그룹 파일의 중단점에서 서고, 편집으로 낡아 이유와 함께 거절되고(영어 창), 결과 패널의 기록 걷기가 움직이면 재생이 끝나고, 재생 중 시작한 디버그 실행이 위치와 키를 가져가는 것(한도 있는 감독기 아래의 실제 엔진)을 본다. 열기를 거절하는 알림과 보기의 글의 두 언어는 `assembly_stage5.rs`의 단위 시험이 본다.

### 시뮬레이션 실행의 모니터 (꾸러미 FX-SIMMON, FR 판정 97, FR-GAP-22)

모니터 패널이 있는 창에서 조립이 시뮬레이션 실행의 값을 모니터에 잇는다. 값 자체는 station이 받는다(`hbs_station.md`의 같은 이름 절). 조립은 실행의 사실만 준다.

- **구독.** 모니터 패널을 지을 때 `Runs::subscribe_run_monitors()`를 부른다. 그 뒤의 시뮬레이션 시작(실행과 디버그)이 실행의 모니터를 구독한다(`hbs_runs.md`).
- **실행의 사실**(`assembly_stage5.rs`의 `monitor_run`). `RunsEvent::Changed`마다 현재 실행이 시뮬레이션이고 엔진의 실행 id를 받았으면 `MonitorPanel::set_run(RunFacts)`을 준다: 실행의 세대와 엔진 실행 id, 실행 상태 낱말과 심각도(실행 패널과 한 대응인 `RunView::state_words`·`RunView::state_tone`을 모니터의 심각도로 옮긴 것, 수정 F3), 그 실행 계획의 역할과 타입. 벤치 실행과 id 없는 실행(답 전, 거부된 시작)은 사실을 주지 않는다. 다음 시뮬레이션 실행의 사실이 와도 모니터는 보이는 실행의 마지막 사실을 그 실행의 값과 함께 둔다(`hbs_view_monitor.md`의 「실행의 사실」): 끝난 실행의 머리와 띠는 다음 실행의 첫 배치까지 남는다(수정 F2).
- **계획의 역할.** 실행 요청의 파일을 연 문서의 분석 계획에서 읽는다(`plan.roles()`). 그 문서의 첫 파일 다이제스트가 요청의 다이제스트와 같을 때만 쓴다(다르면 없음: 띠 없이 값만 보인다). 실행마다 한 번 읽고 `Runtime::monitor_roles`에 (세대, 실행 id)로 둔다. 새로 읽는 파일은 없다. 뒤에 바뀜(MON-FIX2): 실행 모델의 `RunId`로 둔다(아래 「MON-FIX2」 절).
- 시험: `tests/fx_simmon/mod.rs`(한도 있는 감독기 아래의 실제 엔진과 `hbs-sim.exe`). 예제 `tests/boot.hbt`에 손으로 쓴 스크립트를 두고 11줄에 F9, 디버그 시작. 멈춘 동안 모니터의 머리가 `시뮬레이션 실행 <id> · 실행 중`이고 행이 `main.setpoint.voltage · 12 V · 설정값 되읽기 · 시뮬레이션 · 가상 시계`(띠 12), `uart.line.text · BOOT OK · 측정 · 시뮬레이션 · 가상 시계`이며 `벤치 드라이버`가 없고, 수동 조작이 `시뮬레이션 세션에는 수동 조작이 없음`으로 꺼진다. F5로 끝낸 뒤 머리가 `… · 끝남`이고 값(`main.current.current · 0.25 A …`, 띠 0.25)이 남는다. 이어서(수정 F2) 6줄에도 F9를 두고 다음 디버그 실행을 시작해 첫 읽기 전에 멈추면, 다음 실행의 시작 답이 왔어도 머리는 끝난 실행의 `… · 끝남`이고 띠 0.25가 남는다. F5로 11줄까지 가 다음 실행의 배치가 오면 머리가 `시뮬레이션 실행 <다음 id> · 실행 중`이고 끝난 실행의 값은 없다.

### 다음 실행의 첫 배치 전 (꾸러미 MON-FIX2, 판정 J166)

한 엔진 세션의 연달은 실행(프로필 여럿, 묶음)은 끝난 실행의 id(`00000001`)를 다시 가질 수 있다. 다음 실행이 시작해 첫 배치를 보내기 전에는 station이 끝난 실행의 모니터를 그대로 가지므로, 엔진 세션과 id만으로는 두 실행을 가를 수 없었다.

- **실행의 사실.** `monitor_run`이 주는 `RunFacts`에 `monitor_from`(실행의 `RunView::monitor_from`: 시작을 청할 때 station의 다음 실행 모니터 번호, `hbs_station.md`·`hbs_runs.md`의 「MON-FIX2」 절)이 더해졌다. 모니터 패널은 그 번호 이상의 실행 모니터에만 그 사실을 쓴다(`hbs_view_monitor.md`의 「MON-FIX2」 절): 다음 실행의 사실이 와도 머리는 끝난 실행의 끝 낱말이고 띠는 끝난 실행의 것이다.
- **id 없는 시뮬레이션 실행.** 현재 실행이 시뮬레이션이고 엔진의 id가 아직 없으면(시작의 답 전, 거부된 시작) `set_run(None)`을 준다. 패널은 보이던 실행의 사실을 그 실행 모니터에만 남긴다. 그래서 시작의 답보다 다음 실행의 첫 배치가 먼저 처리되어도 끝난 실행의 끝 낱말과 띠가 다음 실행의 값에 붙지 않는다. 벤치 실행은 앞과 같이 아무것도 주지 않는다.
- **계획의 역할.** `Runtime::monitor_roles`는 실행 모델의 `RunId`를 열쇠로 둔다(`KnownRoles = (RunId, Option<RunRoles>)`). 엔진 세션과 id가 같은 다음 실행도 제 계획을 새로 읽는다.
- 실행 패널의 들여다보기와 출력은 `hbs_view_run`이 같은 번호로 그 실행의 모니터를 찾는다(`hbs_view_run.md`의 「MON-FIX2」 절). 조립이 따로 잇는 것은 없다.
- 시험: `tests/uix/mod.rs`의 `the_next_run_of_an_id_in_one_engine_session_gets_its_own_head_and_plan`(손 값: 장면의 멈춘 실행이 끝나고 station의 번호 1 모니터가 끝남, 같은 엔진 세션·id의 다음 실행(번호 2로 청함, 열린 문서와 다른 바이트)이 답을 받았고 배치가 없는 동안 머리와 띠가 끝난 실행의 것, 그 첫 배치(번호 2)가 머리를 다음 실행의 상태로 하고 띠가 없음). 다른 엔진 세션의 경우는 `tests/fx_simmon`이 그대로 본다.
### 멈춘 자리의 들여다보기 (꾸러미 FX-LIVE, FR-GAP-5, FR-UXB-1)

실행 패널이 있는 창에서 디버그 실행이 멈출 때마다 엔진의 들여다보기를 받아 패널이 보인다(`hbs_view_run.md`의 FX-LIVE 절). 조립은 요청만 켠다.

- **요청.** 실행 패널의 사건을 등록할 때(`assembly_run.rs`의 `register_run_events`) `Runs::inspect_debug_halts()`를 부른다. 그 뒤의 디버그 시작(시뮬레이션과 벤치)이 들여다보기를 청한다(`hbs_runs.md`). 역할 읽기는 station이 받은 그 실행의 모니터이므로(위 절의 구독) 조립이 따로 잇는 것은 없다.
- **레지스트리(꾸러미 FU-RUN2).** 뒤에 바뀜(FU-RUN2, main `9b3e1bb`): 조립은 모니터에 주는 레지스트리를 실행 패널에도 준다(`assembly_stage5.rs`의 `registry_inputs`, 앞의 이름 `monitor_inputs`). 창을 지은 뒤와 프로젝트·레지스트리 사건마다 준비된 레지스트리의 스냅숏을 `RunPanel::set_registry`로, 같은 것을 `MonitorPanel::set_inputs`로 준다. 준비되지 않았으면 둘 다 없음이다. 그래서 벤치 멈춤의 역할 읽기가 모니터와 같은 찾기로 그 읽기 능력의 검증 수준을 보인다(`hbs_view_run.md`의 FX-LIVE 절). 시험: `tests/fu_run2/mod.rs`의 `the_run_panel_knows_the_monitors_registry_and_names_each_bench_values_level`(시나리오 프로젝트와 스크래치 제품 자리의 std 팩 레지스트리, station 시험 상대가 쥔 벤치 연결, 실행 모델의 손 멈춤: `psu.output`은 `선언됨`, `psu.watchdog_state`는 `자기 시뮬레이션과 일치`).
- 시험: `tests/fx_live/mod.rs`(한도 있는 감독기 아래의 실제 엔진과 `hbs-sim.exe`). 예제 `tests/boot.hbt`에 손으로 쓴 스크립트(공급기를 켜고, 캡처 핸들을 잡고, 릴레이를 닫고, `watch never`를 두고, 14줄의 전류 판정이 실패)를 두고 실행 설정에서 「실패나 오류가 나면 정리 전에 멈춤」을 켜 시작한다. 실패에서 멈춘 동안 패널이 `잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · 테스트 · boot.hbt · 9줄`, 핸들 `log`(줄 10), `ign`의 `contact`(줄 11), `타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)`, `준비된 관측자 · watch never · uart.line · boot.hbt · 6줄 · 판정 구간 시작 0 ns · 가상 시계`, `역할 읽기 · main.current.current · 0.25 A · 측정 · 시뮬레이션 · 나이 …`를 보이고 `벤치 드라이버`가 없다. 멈추기 전과 Shift+F5 뒤(정지 요청됨, 끝남)에는 없다.

### 사람의 물음과 답 (꾸러미 FX-ASK2, ADR 0043)

실행의 엔진이 사람의 줄(`ask`, `operator`)에 닿으면 실행 패널이 물음을 보이고 사람이 단추로 답한다(`hbs_view_run.md`의 FX-ASK2 절). 물음은 station의 제어 사건으로 실행 모델에 가고(실행 설정의 시작 길과 같다), 한계는 실행 모델이 앱의 시계로 잰다(`hbs_runs.md`). 조립이 따로 잇는 것은 없다. 실행이 시작되면 지금처럼 실행 패널이 앞에 온다. AI 대화나 자동화는 답하지 않는다.

- 시험: `tests/fx_ask2/mod.rs`(한도 있는 감독기 아래의 실제 엔진과 `hbs-sim.exe`). 손 테스트 `fixtures/s9/operator/project/tests/answered.hbt`와 s1의 `board_a` 프로필로 된 프로젝트(std 형식만)를 연다. 실행 전 F10의 계획 재생이 줄 6, 7, 8(`ask`), 9(`operator`), 10에 선다. 실행에서 패널이 `사람의 답을 기다림 · 질문`, `Is the LED green?`, `answered.hbt · 8줄`, `남은 시간 약 60초 · 엔진 시계`(FX-ASK3 C3, ux 3절의 시계 이름)와 [예]·[아니오]를 보이고, 창 없는 창의 클릭으로 [예], [확인](`사람의 답을 기다림 · 지시`, 줄 9), [아니오]를 누르면 각 답이 곧 간다. 마지막 물음은 답하지 않는다: 손 시계로 한계 1 ms 전에는 물음이 그대로이고 답이 가지 않았으며, 한계에서 앱이 `timeout`을 준다. 끝난 실행에 물음이 없고, 개수 줄이 `판정 · 통과 1 · 실패 1 · 판정 불가(운영자 응답 시간 넘김) 1`이며, 기록의 머리 뒤 줄이 손 기록 `fixtures/s9/operator/answered.run.jsonl`과 바이트로 같고 머리는 가린 멤버 밖에서 같다.

## 6단계 조립 (계약 49)

대화와 검토는 같은 모델을 관찰한다. 새 대화는 설정된 에이전트 경로와 제품 형제 지식 실행 파일을 확인한 뒤 대화별 사본과 지식 입력을 준비한다. 검토 후에는 앱이 문서 ID와 기준 판을 다시 확인한 뒤 선택한 패치를 한 번 적용한다. 다음 실행에서 확인할 변경 줄은 실행 설정에 건넨다. 대화와 검토의 조작은 실행 버튼이나 벤치 조작을 대신하지 않는다.

AppInputs::conversation_places는 엔진 설치 폴더의 hbs_knowledge_mcp.exe와 앱의 Local AppData 아래 conversations 폴더를 돌려준다. 설치 위치 누락, Known Folder 조회 실패, 상대 위치에는 해당 오류를 돌려준다. 이 조회로 파일을 만들거나 에이전트를 시작하지 않는다. 대화별 하위 폴더의 소유와 정리는 계약 42를 따른다.

### 대화의 남은 제안, 사본 이름, 첨부 후보의 가린 필드 (꾸러미 FX-UI2, FX-UI2b, 판정 96; FX-UI2 요청 2, FX-UI2b 요청 3)

- **남은 제안(FR-UXB-6).** 꾸러미 FX-AI2부터 새 요청은 앞 턴의 사본 위에서 일한다(아래 「앞 턴의 사본 위에서 일하는 다음 요청」). 새 요청이 이어 쓰지 않는 파일(이번 요청에 붙지 않은 파일)의 수락하지 않은 제안 조각이 검토에 있으면 첫 보냄은 아무것도 보내지 않고 대화에 호스트 줄 `검토하지 않은 제안이 남음` / `Unreviewed proposals remain`(본문 `아직 수락하지 않은 제안 조각이 <n>개 있다. 그 파일이 이번 요청에 붙지 않아 새 요청이 이 제안을 버린다. 먼저 검토하거나, 버리려면 같은 요청을 한 번 더 보내세요.` / `Proposed parts not accepted yet: <n>. Their files are not attached to this request, so a new request discards them. Review them first, or send the same request again to discard them.`)을 남긴다. 같은 검토 위에서 같은 글을 한 번 더 보내면 간다.
- **사본 이름(FR-FNB-19).** 한 턴의 사본 폴더는 평평하고 이름을 대소문자 없이 견준다. 파일 이름이 같은 두 문서(두 팩의 `pack.toml`, 두 폴더의 `smoke.hbt`)는 다른 이름을 받는다: 뒤의 것은 부모 폴더 이름을 앞에 붙인다(`beta__PACK.toml`), 그것도 겹치면 번호를 더한다(`beta__3__pack.toml`, 부모가 없으면 `<n>__<이름>`). 호스트는 사본을 이름이 아니라 첨부로 되찾는다. 폴더 구조와 상대 import는 에이전트에게 보이지 않는다.
- **첨부 후보의 가린 필드(FR-UXB-32).** 첨부 후보를 지을 때(배경 작업) 조립은 가린 사본이 싣지 않는 키를 원본에서 읽는다: DUT 프로필은 `hbs_assist::profile_attachment::hidden_fields`, 벤치 파일은 장비마다 `bench_attachment::hidden_fields`. 대화 패널의 칩과 고르기 목록이 `가린 사본 · 가린 필드 · <키>, …`로 보인다(`hbs_view_conversation.md`). 읽지 못하면 그 후보의 가린 필드는 `None`이고 칩은 `가린 필드 · 알 수 없음`이다(`없음`으로 보이지 않는다).
- 시험: `tests/fx_ui2`의 `a_new_request_over_unreviewed_proposals_is_told_first_and_goes_when_sent_again`, `src/assembly_assist.rs`의 `documents_with_one_file_name_get_distinct_copy_names`, `tests/stage6`의 `a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`(조립이 내놓은 DUT 칩의 가린 필드).

### 대화와 검토의 자리, step 범위와 열지 않은 파일의 첨부 (꾸러미 FX-AI, 판정 96 물결 3; FR-UXB-24, FR-GAP-18)

- **자리(FR-UXB-24, ADR 0052 결정 3).** 기본 배치에서 대화(`hbstudio.panel.conversation`)와 명령(`hbstudio.panel.command`)은 오른쪽 영역에 등록한다. 각 영역은 활성 패널 하나를 보이므로 대화를 고르면 명령 도움말과 인자 폼 대신 대화가 보인다. 검토(`hbstudio.panel.review`)는 가운데 탭이다.
  - 보조 영역은 기본으로 닫힌다. 대화는 옛 보조 영역, 검토는 옛 오른쪽·보조 영역의 배치에 활성 패널로 저장돼 있으면 그 자리를 복원한다(셸 계약의 「옛 자리에 등록된 패널」).
  - 기본 배치에서 [변경 검토 열기]는 가운데에 검토를 펼친다. 오른쪽 대화를 계속 볼 수 있다.
- **첨부 후보(FR-GAP-18, UC-6.2 흐름 1).** [첨부]의 목록은 이 차례다.
  1. 공유 선택(원문 보기와 단계 보기가 두는 `Navigator`의 선택)의 줄이 열린 테스트 파일의 step 안에 있으면 그 step 범위(`hbs_assist::step_attachment::step_at`, 배경 작업). 선택이 step 밖이면 없다.
  2. 열린 문서(지금처럼).
  3. 연 폴더 안에서 탭으로 열지 않은 파일. 목록은 탐색이 보이는 프로젝트 스냅샷의 파일 목록이다(`ProjectState::Ready`, 다시 찾는 중이면 앞 스냅샷). 첨부할 수 있는 종류(테스트, DUT 프로필, 시뮬레이션 모델, 팩 매니페스트, 타입 파일, 드라이버 기술 파일, 벤치)만이다. 벤치 파일은 장비를 나열하려고 목록을 지을 때 읽는다. 다른 파일은 고를 때 읽는다.
  - 목록을 다시 지어도 고른 step 범위와 열지 않은 파일은 남는다. 선택이 옮겨 가도 칩이 말없이 사라지지 않는다.
- **열지 않은 파일의 읽기.** 고르면 배경에서 `hbs_assist::unopened::read_unopened`로 읽고, 읽기가 끝나면 칩이 나온다. 한도는 탭이 여는 문서의 한도다. 넘으면 칩을 만들지 않고 대화에 `첨부하지 않음 · <이름> · <이유>` / `Not attached · <name> · <reason>`(이유는 `쓸 수 없음(입력 한도): 크기 <n>바이트, 한도 <m>바이트` 같은 것)를 남기고 알린다. 잘라서 붙이지 않는다. 다시 고르면 다시 읽는다.
- **칩의 기준 판과 낡음.**
  - 열린 문서 전체: 지금처럼 보낸 판, 보내기 전이면 지금 판이다. 낡지 않는다(보낼 때마다 지금 글을 보낸다).
  - step 범위: 고른 때의 판이다. 문서의 판이 그와 다르거나 문서가 닫히면 `낡음`이다.
  - 열지 않은 파일: 읽은 바이트의 다이제스트 `sha256:<16진 12자>…`다. 사본과 검토는 다이제스트 전체를 쓴다. 탭이 그 파일을 열었고 글이 같으면, 그때부터 그 문서의 첨부다(열린 문서 전체와 같다). 글이 다르면 `낡음`이다.
- **보내기.** 낡은 첨부가 있으면 아무것도 보내지 않고 `<이름> · 낡음 · 다시 첨부하세요` / `<name> · Stale · attach it again`을 대화에 남긴다. step 범위의 사본 이름은 `<줄기>.lines-<a>-<b><.확장자>`이고 내용은 `hbs_assist.md`의 FX-AI 절이다. 열지 않은 파일의 사본은 읽은 바이트 그대로다. 사본은 지금처럼 작업공간 밖에 있다.
- **검토.** step 범위의 사본은 회수할 때 step 자리로 되돌려 문서 전체의 검토가 된다(`StepAttachment::whole`).
  - 열지 않은 파일의 조각은 그 파일을 탭이 같은 글로 열 때까지 수락할 수 없다: `쓸 수 없음(파일을 열어야 수락할 수 있음) · <이름>` / `Unavailable (open the file to accept) · <name>`. 수락은 열린 문서에 되돌릴 수 있는 편집 하나로 들어가야 하기 때문이다. [모두 수락]도 그런 파일이 있으면 아무것도 반영하지 않고 같은 글을 보인다.
  - 탭이 같은 글로 열면 그 파일의 검토가 그 문서의 판으로 묶이고(`ReviewedDocument::measured_in`) 수락할 수 있다. 다른 글로 열리면 그 조각은 `낡음`이다.
- 시험: `tests/fx_ai/place.rs`의 `the_conversation_and_the_review_open_in_the_auxiliary_region_beside_the_command_panel`, `a_layout_saved_with_the_conversation_on_the_right_opens_it_there`. `tests/fx_ai/attach.rs`의 `a_step_range_and_an_unopened_file_go_to_the_agent_as_copies`(대역 에이전트 `fixtures/s6/scenario/review.script`), `an_unopened_file_has_the_limits_of_an_open_document`.

#### FX-UI3 · 검토의 자리 (판정 96의 FX-AI 요청 1·2)

- **검토는 가운데 영역의 탭이다.** 검토 패널은 `Region::Center`에 등록한다(Zed가 에이전트의 변경을 편집 영역에서 보이는 것과 같다). 가운데 띠의 등록 패널(환영, 검토, 팩 관리자) 가운데 하나이고 닫는 표시가 없다. 대화는 오른쪽 영역에 있다. 그래서 `검토: 변경 열기`나 대화의 [변경 검토 열기]가 검토를 가운데에 열어도 대화가 보인다. 처음 띄울 때 가운데의 활성 패널은 지금처럼 환영이다.
- **옛 자리 규칙은 그대로다.** 검토는 `formerly_in(Region::Right)`과 `formerly_in(Region::Auxiliary)`로 등록한다(`hbs_shell.md`의 "옛 자리에 등록된 패널"의 FX-UI3). FX-AI 앞의 판이나 FX-AI 판이 저장한 배치가 검토를 그 영역의 활성 패널로 가리키면 그 영역에 연다. 대화는 보조 영역에 저장된 배치를 `formerly_in(Region::Auxiliary)`로 복원한다.
- **대화 기록의 높이.** 대화 패널의 가상 기록 목록은 활성 영역의 남은 높이를 채운다(`hbs_view_conversation.md`의 FX-UI3).
- 시험: `tests/fx_ui3/review.rs`의 `the_conversation_and_the_review_are_seen_together_on_a_first_start`(`대화: 열기`, `검토: 변경 열기` 뒤 가운데에 검토, 오른쪽에 대화가 함께 그려짐), `a_layout_saved_with_the_review_in_a_former_place_opens_it_there`(보조 영역과 오른쪽 영역). 바꾼 `tests/fx_ai/place.rs`의 두 시험(검토는 가운데).

### 앞 턴의 사본 위에서 일하는 다음 요청 (꾸러미 FX-AI2, 소유자의 답 2026-11-26; FR-UXB-6의 남은 몫)

설계 9장의 「턴 사이의 사본」을 조립이 한다. 사본에 드는 파일과 가리는 규칙은 그대로다. 결정 기록은 ADR 0043이다.

- **사본의 계획**(`assembly_assist.rs`의 `submit_chat`). 보낼 때 고른 첨부마다 정한다.
  - 이어 씀: 앞 턴에 보낸 같은 첨부가 있고, 검토가 그 첨부의 바뀜을 아직 제안하고(`ReviewSnapshot::remaining`), 그 행이 `낡음`이 아니고, 기준이 같다(열린 문서는 같은 문서의 같은 판, 열지 않은 파일은 같은 바이트). 사본은 검토의 기준에 남은 조각의 바뀜을 더한 것이다(`ReviewSnapshot::copy_of`, 배경 작업). 그래서 수락한 바뀜은 문서에 있고 거절한 바뀜은 없다. 가린 사본은 가린 사본의 꼴 그대로이고, step 범위는 그 문서에서 같은 첫 줄 아래로 자른다(`StepAttachment::continued`).
  - 다시 만듦: 검토가 바뀜을 아직 제안하지만 기준이 바뀌었다(사람이 턴 사이에 문서를 고침). 사본은 지금 문서에서 만든다.
  - 문서에서: 그 밖(처음 보내는 첨부, 제안이 남지 않은 사본). 지금처럼 문서에서 만든다.
- **먼저 알림.** 다시 만들 사본이 있거나, 이어 쓰지 않는 파일의 조각이 남았으면 첫 보냄은 아무것도 보내지 않는다. 같은 검토 위에서 같은 글을 한 번 더 보내면 간다(FX-UI2와 같은 꼴).
  - 다시 만들 사본: 호스트 줄 `사본 · 낡음` / `Copy · Stale`. 본문은 `<이름>(기준 판 <a>, 지금 판 <b>), … · 턴 사이에 문서가 바뀌었다. 새 요청은 사본을 지금 문서에서 다시 만들고 검토하지 않은 제안 조각 <n>개를 버린다. 그렇게 보내려면 같은 요청을 한 번 더 보내세요.` / `<name> (base revision <a>, now <b>), … · The document changed between turns. A new request makes the copy again from the document and discards the proposed parts not yet reviewed (<n>). To send it so, send the same request again.`이다. 열지 않은 파일의 판은 다이제스트(`sha256:<16진 12자>…`)다. `낡음`은 ux 3절의 신선도 낱말이다.
  - 이어 쓰지 않는 파일의 조각: 위 FX-UI2 절의 `검토하지 않은 제안이 남음`. 둘이 함께면 두 줄이다.
  - 수락한 편집과 검토의 다시 짓기가 도는 동안에는 보내지 않는다: `검토를 반영하는 중` / `The review is being applied`.
  - 칩의 낡음(step 범위의 판, 다른 글로 연 파일, 위 FX-AI 절)은 지금처럼 이것보다 먼저 거부한다.
- **대화와 칩.** 보낸 뒤 이어 쓴 사본이나 다시 만든 사본이 있으면 요청 줄 아래 호스트 줄 `보낸 사본` / `Copies sent`가 첨부마다 한 줄씩 적는다: `<이름> · <k>턴의 사본 · 기준 판 <판>` / `<name> · Copy of turn <k> · Base revision <rev>`, `<이름> · 지금 문서에서 다시 만든 사본 · 기준 판 <판>` / `<name> · Copy made again from the document · Base revision <rev>`. 문서에서 처음 만든 사본은 적지 않는다. 칩은 보내기 전에 `<k>턴의 사본`과, 그 사본이 낡았으면 `낡음`을 보인다(`hbs_view_conversation.md`의 FX-AI2, 검토가 바뀔 때마다 다시 짓는다). `<k>`는 지금 검토를 낸 턴이다(`ConversationSnapshot::turns`).
- **회수와 검토**(`assembly_assist_review.rs`의 `prepare`). 턴이 끝나면 회수한 사본을 그 첨부의 검토 기준(문서, 또는 가린 사본)과 견준다: 에이전트의 제안(`Proposal`, 기준은 보낸 사본)의 기준을 바꾸고, step 범위는 지금처럼 `whole`로 문서에 되돌린다. 에이전트가 이어 쓴 사본을 그대로 두었으면(`Unchanged`) 보낸 사본이 그대로 제안이다. 그래서 여러 턴의 바뀜이 한 검토에 모인다. 조각별 수락과 거절은 지금처럼이다. 수락은 문서에 편집 하나로 들어가고 검토를 다시 짓는다. 그 판이 다음 사본의 기준 판이다.
- **제 검토 없이 끝난 요청.** 에이전트가 요청을 거부하거나, 사본 준비가 실패하거나, 보내기 전에 취소되면, 그 요청이 이어 쓴 사본의 행을 그 요청 앞의 검토에서 되살린다(`ReviewSnapshot::keeping`). 그 사본이 여전히 그 바뀜을 담기 때문이다. 그 턴에 에이전트가 사본에 한 일은 검토하지 않고, 다음 요청이 사본을 다시 쓴다.
- **새 대화.** 대화를 열 때 첨부, 보낸 사본, 알린 보냄, 검토한 턴을 비운다. 새 대화의 사본은 문서에서 만든다.
- **남은 것.** step 범위는 FX-AI대로 고른 판에 묶인다. 그 조각을 수락해 문서가 바뀌면 칩이 `낡음`이고 다시 첨부해야 한다. 다시 고른 범위는 새 첨부라서, 남은 조각은 `검토하지 않은 제안이 남음`으로 알린 뒤 버린다.
- 시험: `tests/fx_ai2/mod.rs`의 `the_next_request_works_on_the_copy_the_earlier_turn_left`(대역 에이전트 `fixtures/s9/ai_turns/turns.script`와 `fixtures/s6/scenario/review.script`: 다섯 요청과 둘째 대화), `a_step_range_carries_on_with_the_step_the_earlier_turn_left`. `tests/fx_ui2`의 `a_new_request_over_unreviewed_proposals_is_told_first_and_goes_when_sent_again`은 그대로 통과한다: 그 행은 어느 첨부의 것도 아니다.

## 7단계 · 두 언어의 화면 글 (S7-LANG2)

조립이 그리거나 건네는 고정 글은 모두 영어와 한국어의 짝이고, 창의 언어로 고른다. 언어가 바뀌면 열린 창과 떠 있는 겹침 층(찾기 막대, 파일 찾기, 탭 띠의 툴팁, 설정 창의 단추)이 다시 열지 않아도 바뀐다(UI-14, ACC-7.5).

- **표.** `COMMANDS`, `COMMANDS_PART2`, `COMMANDS_STAGE3`, `COMMANDS_STAGE4`의 제목과 `MENU`의 이름은 `UiPhrase`다. 등록은 두 언어를 함께 준다. `CHANGED_ON_DISK_CHOICES`는 `[영어, 한국어]`의 셋이다. 손으로 쓴 사본은 `fixtures::part1`~`part4`(한국어, 문서의 낱말)와 `fixtures::english`(영어)다.
- **고정 칸.** 하위 보기 단추(`Source text`/`원문`(용어집 7.3절, 꾸러미 UXR-L2. 앞에는 `Source`), `Steps`/`단계`, `Diagram`/`다이어그램`, `Settings fields`/`설정 항목`), 파일 찾기와 두 고르기의 자리 문구와 빈 줄과 잘림 이유, 팔레트의 디버그 명령이 꺼진 이유, 판정 행에서 원문으로 갈 때의 답, 팩 확인 창을 열지 못한 알림, 환영 쪽의 폴더 창 물음은 두 언어다.
- **오류.** 알림은 오류를 그대로 받아 창의 언어로 쓴다(`translated_notice`, `error_notice`). 원문 탭을 보이지 못한 까닭(`ShowFailed`), 판정 행의 줄을 찾지 못한 까닭(`LineMiss`), 5단계 명령의 실패(`StageFailure`, `PromptFailure`)는 두 언어의 글을 가진 값이다. 고정 어휘(`쓸 수 없음(이유)`, `사라짐`, `진행 중인 실행 없음`)는 `hbs_schema::language`의 선언된 짝에서 읽는다.
- **실행 파일.** 시작 오류(`StartError::message_in`)와 실행 파일의 경로를 모를 때의 글은 설정을 읽기 전이므로 기본 언어인 영어로 쓴다.
- **시험.** `tests\lang`은 표의 자리를 조립을 지나 그린 글(`hbs_ui::text_selector`)로 두 언어에서 읽는다. `tests\surface\one_language.rs`는 이 꾸러미의 범위 크레이트의 제품 원문에서 영어 짝이 없는 한국어 글을 찾는 장치다: 한국어 글은 영어 글 뒤의 둘째 피연산자이거나, 그런 자리에만 쓰는 상수의 값이거나, `english_` 짝 필드를 가진 필드의 값이어야 한다.

### 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

조립의 글은 그리는 창의 언어로 짓는다. 한국어를 고르던 언어 없는 함수(`document_status`, `settings_status`, `more_text`, `NoticeLog::line`, `changed_on_disk_message`, `open_failed_text` 같은 49.14의 문구 함수 모두)와 `StartError`의 한국어 `Display`(그래서 `std::error::Error`도)를 지웠다. 공개 표면은 `_in(UiLanguage, …)` 짝이고(작업공간에서 다시 내보내는 `io_text_in`, `unknown_text_in`, `open_error_text_in`, `save_cause_text_in`은 `hbs_workspace::Language`를 받는다), 49.14의 표는 그 한국어 판이다.

컴파일러가 찾은, 한국어를 고르던 기본을 부르던 화면 경로는 이제 창의 언어를 준다: 벤치 닫기 검토의 두 언어 근거(`|_, ko| ko`를 쓰던 자리), 승인 대화상자와 연결 검토를 열지 못한 알림(셸과 모달 오류), 고르기 물음을 열지 못한 알림. 시험의 기대값은 한국어 판을 `tests/support`의 `korean` 모듈로 이름 붙여 읽는다.

### 한 언어 장치의 남은 자리 (꾸러미 FX-UI2d, FX-UI1b 요청 3)

FX-UI1b가 셋째 규칙의 `LEFT_TO_OTHERS`에 적은 열한 자리를 고쳤고 그 목록을 지웠다. 이제 셋째 규칙이 적는 것은 시스템의 글(`SYSTEM_TEXT`, `SYSTEM_TEXT_ASSEMBLY`)뿐이다. 바로잡음: `SYSTEM_TEXT`의 `hbs_workspace/src/registry.rs` 한 자리는 처음부터 시스템의 글이 아니었다. 그 값은 `hbs_files::InputLimitExceeded`의 영어 `Display`이고, 이유 글을 그 값대로 고쳤다(아래 「꾸러미 FU-GB」).

- 화면 언어로 고친 자리:
  - `hbs_assist/src/display.rs`의 `self.korean`: 호스트 행이 두 언어의 짝을 쥔다(계약 42의 `hbs_assist` FX-UI2d 절).
  - 같은 파일의 `error.to_string()`과 `hbs_assist/src/peer.rs`의 `e.to_string()` 둘: 통신 고장을 두 언어의 머리 아래 그 원문으로 쓴다(`HostMessage::transport`).
  - `hbs_runs/src/load.rs`의 `{error}` 둘: 기록 줄이 아닌 줄을 두 언어로 말하고 코덱의 철자를 붙인다(계약 36의 FX-UI2d 절). 뒤에 바뀜(꾸러미 FU-LANG, main `80c44b1`): 괄호 안은 철자가 아니라 코덱의 고장을 그 언어로 지은 글(`WireError::message_in`)이다(계약 36의 「꾸러미 FU-LANG · 기록 줄이 아닌 줄의 이유」).
  - `hbs_view_monitor/src/form.rs`, `form/direct.rs`의 `{e}` 셋: `보낼 수 없는 값(<철자>)`(`hbs_view_monitor.md`의 FX-UI2d 절). 뒤에 바뀜(꾸러미 FU-RUN2, main `9b3e1bb`): 괄호 안은 고장의 글 `WireError::message_in`의 창의 언어다.
- 시스템의 글로 옮긴 자리(이유와 함께):
  - `hbs_runs/src/reviewed_input.rs`의 `error.to_string()`, `e.to_string()`: 수락 기록 파일의 운영체제 I/O 오류.
  - `hbstudio/src/assembly_assist.rs`의 `e.to_string()`: 대화 입력란의 키트 그리기 실패이고, 키트가 창의 언어로 지은 글이다(`hbs_view_command/src/author.rs`와 같은 꼴).
- 시험: `tests/surface/one_language.rs`의 `the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language`.

## 작성 화면의 고침 (꾸러미 FX-UI1, 판정 96)

전체 검토 FR의 작성 화면 지적을 고친 조립의 몫이다. 시험은 `tests/fx_ui1`이다(모듈의 머리글이 지적마다의 시험을 적는다).

1. **전용 키**(FR-UXA-1). 키트의 입력 보호는 `hbs_ui::install_text_input_keymap_passing(cx, &hbs_shell::DEDICATED_KEYS)`로 설치한다. 한글을 조합하는 동안에도 Ctrl+Shift+F12가 안전 상태로를 돌리고(`ux.md` 2.2), Ctrl+S가 원문 보기의 조합을 확정하고 저장한다(49.5).
2. **안전 항목 잠금**(FR-UXA-2). 조립은 `StationEvent::Changed`마다 `Documents::set_safety_locked(!bench.safety_editable())`를 맞춘다(설정 항목 보기들이 따르는 같은 규칙). 그래서 무장한 동안(또는 벤치 상태를 모르는 동안) 원문 보기의 편집, 되돌리기, Ctrl+S, 다른 모든 호출이 DUT 프로필과 벤치 파일을 바꾸거나 쓰지 못한다. 원문 보기는 거절을 `편집: 쓸 수 없음(안전 항목 읽기 전용)`으로, 저장은 `저장하지 못함: 안전 항목 읽기 전용`으로 알린다.
3. **다른 폴더의 선택**(FR-UXA-3). `open_folder`가 열린 폴더와 다른 뿌리를 열면, 새 뿌리 밖의 DUT 프로필과 벤치 파일 선택을 풀고 대상도 함께 푼다. 대상은 뿌리 안에 남은 파일 선택 곁에서만 남는다(파일 없이 고른 대상도 푼다). 바뀐 것이 없으면 문맥을 다시 정하지 않는다(세대가 그대로). 같은 폴더를 다시 열면 아무것도 풀지 않는다.
4. **보이는 문서와 공유 선택**(FR-UXA-4). 문서 탭이 활성이 될 때마다(처음 열 때 포함) 그 원문 보기의 `share_selection`을 부른다: 공유 선택이 다른 문서를 가리키거나 없으면 캐럿의 줄이 공유 선택이 된다. 그래서 개요와 명령 패널이 화면의 문서를 따른다.
5. **CSV 탭의 다시 읽기**(FR-UXA-13). 읽기 전용인 CSV 테스트의 탭이 다시 활성이 되면(처음 연 활성은 빼고, 이미 활성인 탭을 다시 열 때 포함) `Documents::reload`로 파일을 다시 읽는다. 편집이 없으므로 잃을 것이 없다. 열린 CSV를 가져오기의 원천으로 고르면 그 문서도 다시 읽어, 미리 보기가 가져오기가 읽는 바이트를 본다. 다시 읽기를 거절하면 `다시 읽지 못함: {경로}: {원인}`이다.
6. **세션의 경로**(FR-UXA-37). UI 상태의 세션은 저장한 적 없는 만든 문서(`Documents::saved_text`가 `None`)의 경로를 싣지 않는다: 그 파일은 없다.
7. **예제 만들기**(FR-UXA-38). 폴더를 고른 뒤 쓰기 전에 벤치 연결과 실행을 다시 본다: 그사이 시작되었으면 아무것도 쓰지 않고 `쓸 수 없음(벤치 연결 또는 실행 중)`을 알린다. 쓰는 동안 시작되었으면 예제는 남고 열지 않으며, `예제 프로젝트를 {경로}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)`(`Example project created at {path} and not opened: …`)을 알린다. 만들기 자체의 원자성은 `hbs_workspace.md`의 FX-UI1 절이다.
8. **창 닫기**(FR-ALL-03)는 49.6의 2.4다.

## 꾸러미 FX-UI1b (물결 2): 작성 화면의 나머지

시험 묶음은 `tests/fx_ui1b/`(`views`, `author`, `files`, `palette`, `welcome`, `chrome`, `fields`)와 바뀐 기존 시험이다.

1. **편집기 명령과 줄로 가기**(FR-UXA-16). 원문이 아닌 하위 보기가 앞에 있을 때 편집기 명령(찾기, 바꾸기, 빠른 수정, 다음 진단 같은 것)과 범위로 가는 탐색은 원문 보기로 바꾼 뒤에 돈다.
2. **「보기: 원문」**(FR-UXA-17). 읽기 전용 탭과 변환 보기에서도 켜져 있다. 뒤에 바뀜(꾸러미 BB3-FIX-UI, 판정 J96의 8): `.csv` 탭에는 이 이름의 원문이 없으므로 이 명령(메뉴의 「보기 → 원문」)은 그 탭에서 `쓸 수 없음(이 탭에 해당 보기가 없음)`으로 꺼진다. CSV 원문을 그 이름으로 고르지 않는다. `.csv` 탭의 CSV 원문은 `보기: CSV`가 고른다. TOML 탭(DUT 프로필의 폼 같은 것)에서는 그대로 원문 하위 보기로 돌아가는 길이다.
   - 뒤에 바뀜(꾸러미 BB3-FIX-REST, 판정 J102): 메뉴 항목의 이름은 팔레트 명령 `보기: 원문` / `View: Source text`의 범주 뒤와 같은 `원문` / `Source text`다(영어는 용어집 7.3절대로다. 꾸러미 UXR-L2가 `View: Source`, `Source`에서 고쳤다). 앞에는 `원문 (.hbt)` / `Source (.hbt)`였고, TOML 탭에서 TOML 원문을 고르는 항목의 이름으로 맞지 않았다. 항목은 탭의 원문을 고른다: `.hbt` 탭은 `.hbt` 원문, TOML 탭(DUT 프로필·벤치 파일)은 TOML 원문이다. `.csv` 탭에서는 위와 같이 꺼진다. 시험: `tests/fx_ui1b/views.rs`의 `the_view_menu_s_source_has_the_palette_s_name_and_picks_the_tab_s_source`(두 언어의 이름, 세 탭에서 메뉴 항목을 고름).
3. **앱 메뉴**(FR-UXA-18). 메뉴 항목은 명령을 단 항목(`add_command_menu`)이라 쓸 수 없으면 이유와 함께 꺼진다.
4. **팔레트의 새 명령**(FR-UXA-56, FR-GAP-17, FR-UXA-36, FR-GAP-11). `COMMANDS_WAVE2`의 21개: `프로젝트: 최근 폴더 열기`, `탐색: 탐색 보기`, `개요: 개요 보기`, `명령: 명령 패널 보기`, `벤치: 벤치 패널 보기`, `실행: 실행·디버그 보기`, `결과: 결과 보기`, `작업공간: 벤치 파일 고르기`, `작업공간: 대상 고르기`, `편집기: 문서 정리`, 벤치 패널의 단추 아홉(`벤치: 벤치 설정`, `탐색`, `사전 점검 시작`, `연결`, `무장`, `무장 유지`, `안전 상태로`, `무인 실행 허가`, `연결 닫기`), `대화: 첨부 고르기`, `대화: 세션 닫기`. 벤치 명령은 벤치 패널의 단추와 같은 가용성과 이유이고 같은 동작을 부른다. 벤치 파일과 대상 고르기는 상태 표시줄의 단추와 같은 이유(`choice_reason`)다. 기록 삭제와 기록 걷기의 명령 일곱은 FX-UI1b 뒤에 FX-UI2d가 같은 표에 더했고(49.11.1, 표는 28개), 결과 흐름의 일곱은 FX-RES가 `commands_wave3.rs`에 더했다(49.11.1.1).
   - **FX-WIZ2 · 벤치 명령의 이유는 한 함수(판정 96의 FX-WIZ 요청 3).** 벤치 명령 아홉의 가용성과 이유는 `hbs_view_bench::BenchAction::unavailable(&BenchSnapshot)`의 답이다(`assembly_register.rs`의 가용성이 그것을 부른다). 패널의 단추와 벤치 쪽의 단추가 쓰는 함수와 같다. 조립이 따로 짓던 `bench_reason`은 지웠다. 시험: `tests/fx_wiz/reasons.rs`의 `the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`. 뒤에 바뀜: AI 조작의 가용성을 위해 `assembly_operate.rs`에 같은 이름의 비공개 메서드 `Assembly::bench_reason`이 다시 생겼다. 그것은 `BenchAction::unavailable`의 답을 조작의 두 언어 글(`Words`)로 감쌀 뿐이라 이유를 짓는 판단은 여전히 그 함수 하나다(main `15fa57c`).
5. **문서 정리**(FR-GAP-11). `편집기: 문서 정리`는 `.hbt` 문서를 `hbs fmt`와 같은 표준형(`hbs_workspace::standard_form`)으로 바꾸는 한 편집이고 되돌리기 한 걸음이다. 이미 표준형이면 바꾸지 않는다. 표준형으로 만들 수 없으면 그 이유의 알림이다.
6. **최근 폴더**(FR-UXA-36, FR-GAP-16). 환영 쪽의 목록과 팔레트의 `프로젝트: 최근 폴더 열기`(최근 폴더의 고르기 목록)가 UI 상태의 최근 폴더를 연다. 최근 폴더가 없으면 명령은 `쓸 수 없음(최근 폴더 없음)`이다. 폴더를 열지 못하면 경로와 원인의 알림이다.
7. **새 문서의 이름**(FR-UXA-58의 이름·확장자 몫). 「새 문서」의 경로 창은 `new.hbt`를 채워 연다. 확장자 없이 이름만 치면 `.hbt`를 붙인다.
8. **창 제목**(FR-UXA-40). 주 창은 셸의 `window_title()`, 설정 창은 `설정 — hbstudio`(`Settings — hbstudio`)다.
9. **이미 열린 파일**(FR-UXA-47). 파일 찾기나 탐색으로 이미 열린 파일을 고르면(`NavTarget::Start`) 캐럿을 옮기지 않고 탭만 앞으로 온다. 다른 목표면 원문 보기로 바꾼 뒤 그 자리로 간다.
10. **대문자 확장자**(FR-UXA-48). `.CSV`, `.HBT` 파일을 열면 일반 문서로 열고 경고 알림이 `FileError::LetterCase`의 글을 말한다. 가져오기도 같은 글로 거절한다.
11. **분석 중에 연 구조 편집**(FR-ALL-25). 분석이 끝나지 않아 구조 편집을 열 수 없으면 알림 `찾는 중` 뒤에 그 문서의 분석이 발행될 때 스스로 연다. 그 사이 문서가 닫히거나 다른 구조 편집이 열리면 열지 않는다.
12. **단계 보기의 카드**(FR-UXA-20). 단계 보기에서 「시나리오: 구조 편집」은 고른 카드의 줄로 연다.
13. **알림 줄의 수**(FR-UXA-39). 알림 줄 끝의 `외 {n}건`과 `· 버린 알림 {d}건`은 글이 잘려도 잘리지 않고 끝에 붙어 그려지며(`status-tail:{글}`), 툴팁에도 있다(`StatusLine.tail`).
14. **벤치 상태와 안전 단추**(FR-UXA-24, FX-UI2 요청 4). 조립은 스테이션의 관찰로 벤치 상태의 아이콘과 색조(연결 없음은 정보, 무장은 경고, 낡음과 확인 불가는 경고)와 [안전 상태로]를 보낼 수 없는 이유를 셸과 설정 창에 준다.
15. **언어를 바꾼 뒤의 알림**(FR-UXA-25). 배선과 선택의 거절 알림 둘은 두 언어의 짝이라 창의 언어를 따른다.
16. **한 언어 장치의 셋째 규칙**(장치). `tests/surface/one_language.rs`는 짝의 `.korean`(또는 `.english`) 칸을 짝 없이 혼자 읽는 자리와, 다른 크레이트의 `Display`를 `{e}`나 `to_string()`으로 화면 글에 넣는 자리를 찾는다. 운영체제, 표준 라이브러리, gpui의 글(`ux.md` 1의 시스템의 글)은 이유와 함께 `SYSTEM_TEXT`에 적는다. 적힌 자리가 없어지면 시험이 알린다. FX-UI1b 때 같은 물결의 다른 꾸러미가 가진 파일의 자리를 적던 `LEFT_TO_OTHERS`는 FX-UI2d가 그 자리를 모두 고치고 지웠다(「한 언어 장치의 남은 자리」). 셸의 `RegistrationError`와 `NoUsableDisplay`는 화면에 쓰는 `text_in(언어)`를 얻었다.

## AI 조작의 조립 (계약 59, ADR 0045)

AI가 시킨 조작을 조립이 사람의 길로 한다. 통로, 카드, 승인은 `hbs_assist`(「AI 조작」), 동작 표는 [`hbs_control_mcp.md`](hbs_control_mcp.md) 3절이다. 이 절은 조립의 의무이고, 본문은 꾸러미 AIC-P가 썼다(`src/assembly_operate*.rs`).

- **구현의 자리(AIC-P).** `assembly_operate.rs`가 `OperateEvent`를 받아 카드 하나를 쥔다(모델이 끝나지 않은 카드를 하나까지만 여므로). `Check`와 `Perform`은 같은 차례다: 그 명령의 가용성(`register::availability`를 탭과 패널이 없는 문맥으로 부름, 또는 나눈 함수), 그다음 배경 실행기에서 4.4절의 경로(`assembly_operate_paths.rs`: `std::fs::canonicalize`로 푼 최종 경로를 대소문자 없이 견줌), 그다음 인자가 요구하는 상태(프로젝트의 저장된 테스트 파일, 열린 문서). `Check`면 `card_available`, `Perform`이면 수행한다(`assembly_operate_look.rs`, `_act.rs`, `_run.rs`).
- **나눈 판단(「가용성 판단의 자리」).** `register::folder_availability`(파일 찾기·DUT 고르기·벤치 고르기와 `list_*`·`open_document`), `RunPanel::start_reason`·`stop_reason`(실행 패널의 [시작]·[정지]와 `start_*`·`stop_run`, 두 언어), `Assembly::new_test_reason`(`파일: 새 테스트`), `Assembly::example_reason`·`open_example_project`(환영 쪽의 예제), `Assembly::choose_target`(대상 고르기 창의 답), `discover_for_operation`(탐색 창이 고르는 드라이버·전송), `approval`(무장 대화상자를 돌려줌), `new_project_at`(마법사를 돌려줌), `open_document_request`(열기 요청을 돌려줌). 사람의 명령은 같은 함수를 부르고 그 동작은 바뀌지 않았다.
- **화면의 같은 값(꾸러미 AIC-F).** `list_tests`는 탐색의 테스트 행(테스트 색인과 `ProjectSnapshot::test_line`), `get_diagnostics`는 문제 패널의 행(열린 문서의 지금 판의 분석, 파일이 없으면 팔레트의 `문제: 프로젝트 검사`처럼 검사를 돌린 보고, `assembly_operate_check.rs`), `get_plan`은 분석의 파생 계획(`hbs_plan::render`), `export_record`는 이력의 기록(배경 실행기의 `RunResults::read_from`, 결과 보기의 `export_reason`, `replace` 없는 `Runs::export_record`), `replay_plan`은 디버그 키의 계획 재생(`open_plan_replay_of`, 재생 띠의 낡음), `get_run`의 `halt`는 실행 패널의 디버그 띠, 판정 철자는 결과 패널의 판정별 수의 `VerdictKind`, `get_state`의 `documents_outside`는 셸의 탭 가운데 프로젝트 밖 파일의 수다. 화면이 지닌 값에 그것이 낼 수 없는 값(빈 이름, 유니코드가 아닌 이름, 줄 0)이 있으면 `사실을 쓰지 못함: {멤버}`다.
- **수정 회차 1의 사실(판정 G2~G8).** `list_profiles`는 DUT 고르기의 파일마다 엔진이 읽는 사슬(`hbs_workspace::read_profile_chain`), `list_benches`는 벤치 고르기의 파일마다 저장된 장비(`hbs_workspace::saved_bench_devices`), `bench_preflight`는 패널의 [사전 점검]을 기다려 그 관찰의 패널 행 가운데 경고·오류 행(`hbs_view_bench::observed_rows`), `set_breakpoint`는 F9의 모델 일(`Documents::toggle_breakpoint`, `on`과 같으면 바꾸지 않음) 뒤 중단점 목록의 답(`Documents::shown_breakpoints`)으로 `stops_at`이다. `set_breakpoint`와 `replay_plan`의 가용성은 그 파일의 문서를 활성 탭으로 친 문맥(`document_context`)에서 F9와 디버그 키(계속)의 판단이다.
- **수정 회차 2의 사실(판정 H1·H2).** `get_record`는 이력의 기록을 결과 보기처럼 읽고(배경 실행기의 `RunResults::read_from`) 테스트마다 결과 보기의 판정 낱말(`hbs_runs::aborted_by_end_in`·`verdict_text_in`), 증거 행 글(`hbs_view_results::tests_evidence_in`), CSV 내보내기의 테스트 id(`RunResults::test_id`), 끝 상태의 낱말(`hbs_view_results::end_state_text_in`)이다. 끝이 남긴 테스트는 그 뒤에 `미평가` 낱말로 온다. `list_packs`는 팩 관리자의 행(팩과 자리마다)과 그 상태 낱말(`hbs_view_packs::pack_state_text_in`), 레지스트리 문제의 글(`registry_problem_text_in`)이다. 서른다섯 동작 모두 사실을 짓는다.
- **벤치 누름의 끝(꾸러미 AIC-F).** `bench_connect`는 사람의 [연결]이 파일을 읽고, 세션을 열고, 사전 점검을 보내는 동안(`inspection_running`) 끝나지 않고, `bench_discover`는 탐색이 연 세션을 기다리는 동안(`discovery_waiting`) 끝나지 않는다. 그 누름이 엔진의 답 전에 알림으로 끝나면(파일을 읽지 못함, 저장 안 됨, 세션이 끝남, 사전 점검이 낡음) 카드는 그 알림과 같은 글로 `수행하지 못함`이다. 연결 검토가 열리면 카드는 그것을 본다(`connection_review`가 끝을 다시 판정). 뒤에 바뀜(꾸러미 FU3-FIX-A): 알림이 자리를 말하면 카드의 글은 아래 「글의 자리」대로다(벤치 파일과 프로필은 `벤치 입력`, 엔진은 `엔진 프로그램`, 엔진을 띄우는 폴더는 `엔진 폴더`). 알림은 경로 그대로다.
- **글의 자리(꾸러미 FU3-FIX-A, 판정 J84, 리뷰 FU3 A-F1~F4).** 조작이 짓는 모든 글은 계약 59의 7절 「글의 자리」를 따른다. 뿌리는 열린 프로젝트(`project_root`, 앱이 연 폴더)다. 자리는 `assembly_operate_paths.rs`의 `shown`·`place_in`(`hbs_workspace::relative_in`에 역할 이름)으로 말하고, 조작이 받은 인자로 고른 파일은 그 인자로 말한다(`assembly_operate_act.rs`의 `file_error`, `export_failure`). 길은 이렇다.
  - 조회: `get_record`의 읽기 실패와 테스트 id 조회(`record_unread`, `ExportFailure::message_with_paths`), `list_records`의 읽지 못한 기록과 이력의 실패(`history_failed`), `list_profiles`의 읽지 못한 프로필, `get_diagnostics`·`get_plan`의 층 줄(`layer_line`이 뿌리를 받음), `get_state`·`get_run`의 실행 상태 낱말(`run_state`).
  - 바꿈: `open_document`·`new_test`의 실패는 받은 프로젝트 경로로(`open_failed_text_in`, `create_failed_text_in`, `create_refused_text_in`), `save_document`의 남은 임시 파일(`text::save_error_text_with_paths`), `import_test`·`export_test`의 읽기와 쓰기 실패, `export_record`의 읽기 실패와 `InsideRecord`·`Write`·`Input`.
  - 실행: 실행 패널이 알리는 시작의 실패(`OperationStart::project`, `hbs_view_run.md`의 「조작의 시작」), 엔진의 거부(`RunOutcome::message_with_paths`), [시작]의 판단(`RunStartBlock::answer_with_paths`), `replay_plan`의 실행 입력 까닭(`StageFailure::notice_text_with_paths`).
  - 벤치: 탐색과 점검의 엔진 세션 실패(`station_words`가 뿌리를 받음), 점검의 파일 읽기(`BenchFilesError`, `bench_input_place`), `bench_discover`의 엔진 없음.
  - 엔진의 자리(2회차, 판정 J89의 N2·N3): 엔진을 쓸 수 없는 까닭은 정거장이 자리를 받아 짓고(`message_with_paths`, `reason_with_paths`), 조립은 `hbs_view_run::engine_place`로 자리를 준다: 프로젝트 아래면 상대 경로, 엔진의 파일은 `엔진 프로그램`, 띄우기 검증이 싣는 작업 폴더(엔진 파일의 폴더 자신)는 `엔진 폴더`, 그 밖의 자리는 부르는 쪽의 역할이다(판정 J96의 7, 꾸러미 BB3-FIX-OP: 실행의 [시작] 판단은 `실행 입력`, 벤치 요청의 `station_words`와 `bench_discover`의 엔진 없음은 `벤치 입력`). 같은 자리의 다른 철자(대소문자, `\\?\`)도 그 자리다. 위의 `station_words`, `finish_refusal`의 [시작] 판단, `bench_discover`의 엔진 없음이 이 길이다. 그 글이 싣는 자리는 엔진 파일과 그 작업 폴더뿐임을 코드로 확인했다(`EngineUnavailable`의 `Missing`과 `SpawnFailed`: `SpawnFailed`의 오류는 `hbs_engine_client::launch`의 `ClientError::Launch`뿐이고 그 `hbs_rpc::Error`는 띄운 프로그램과 작업 폴더, 운영체제의 글을 싣는다). 다른 자리가 글에서 찾아져도 `엔진 폴더`라 부르지 않는다.
  - 저장 안 된 입력(2회차, 판정 J89의 N1, 계약 59 4.4절 C4): `start_simulation`·`start_bench_run`은 사람 대신 저장하지 않는다. `run_file_state`가 보는 넷(테스트 파일, DUT 프로필, 벤치, `.sim.toml`) 밖의 입력(가져온 파일, 절차 파일)에 저장 안 된 편집이 있으면 실행 패널이 저장하지 않고 `OperationStep::Unavailable(저장 안 된 편집 {자리})`를 알리고, 카드는 `Unavailable`이다(`hbs_view_run.md`의 「조작의 시작」). 그래서 `start_for_operation`은 시작이 시작된 뒤 `Ok`이고 끝은 그 차례가 말한다. 시험: `tests/aic_f/places.rs`의 `an_operations_run_saves_no_unsaved_input_of_the_person`(가져온 `lib.hbt`의 편집: 이유 `저장 안 된 편집 lib.hbt`, 디스크의 바이트와 편집이 그대로, 실행 없음).
  - 경로 검사: 거부의 까닭은 계약 59의 4.4절(J85)이고 `held_refused`가 짓는다.
  - 엔진이 쓴 글(꾸러미 FU3-FIX-E, 판정 J91, 리뷰 FU3 렌즈 A 재검토 R-F1·R-F2): 엔진의 글이 지닌 호스트 자리도 위 규칙을 따른다(계약 59 7절의 「엔진이 쓴 글」). 조립은 그 자리를 `assembly_operate_paths.rs`의 `HostPlaces::place`로 준다: 열린 프로젝트 아래면 그 뿌리에서의 상대 경로(최종 이름도), 그 실행의 기록 폴더(`RunRequest::out`) 아래면 `실행 기록`, 이 PC의 저장소(`Models`의 PC 저장소 뿌리) 아래면 `PC 저장소` / `PC store`(새 역할 `role::PC_STORE`), 설치의 엔진과 그 작업 폴더면 `hbs_view_run::engine_place`, 그 밖(설치의 다른 파일도: 판정 J96의 7)은 부르는 쪽의 역할이다. `Assembly::host_places`가 뿌리 셋을 모은다.
    - 엔진의 거부와 실행 상태 낱말: `operate_runs`의 `could_not_perform`, `look::run_state`(`get_state`·`get_run`)가 `RunOutcome::message_with_paths`·`RunView::state_words_with_paths`에 `HostPlaces::place`(그 밖 `실행 입력`)를 준다.
    - 벤치 고장: `operate_station`의 무장·연결·사전 점검·닫기·탐색의 고장 글은 `bench_fault`가 `BenchFault::description_with`(`hbs_station.md`)로 짓는다(그 밖 `벤치 입력`).
    - `bench_preflight`의 문제 행: 패널의 행이 싣는 엔진의 글은 채널의 세부뿐이다(이 판이 모르는 철자는 원문으로 보인다). `placed_observation`이 그 세부의 자리를 바꾼 관찰로 행을 짓는다(그 밖 `벤치 입력`). 패널의 행은 그대로다.
    - 엔진을 쓸 수 없는 까닭: `station_words`와 `finish_refusal`은 앞과 같이 `engine_place`이고, 시작의 오류 답이 싣는 엔진의 글도 그 자리로 말한다(정거장의 `SpawnFailed`가 `ClientError::detail_with`를 부른다).
    - 시험: `tests/aic_f/places.rs`의 `an_engines_load_refusal_names_its_host_locations_by_their_places`(재생 상대가 시작 줄의 기록 폴더와 최종 이름을 옮겨 적은 적재 거부: 이유와 `get_state`·`get_run`의 상태가 `실행 기록`과 `welcome.hbt`, 시스템의 글은 그대로. 이 PC의 신뢰 기록이 깨져 있어도 앱은 시작을 엔진에 보낸다: 거부가 엔진의 답이다), `an_engines_digest_refusal_names_the_file_by_its_project_path`(다이제스트 불일치의 최종 이름이 두 언어 모두 `welcome.hbt`), `tests/aic_f/bench.rs`의 `a_refused_close_names_the_engines_host_locations_by_their_places`(벤치 닫기를 거부한 엔진의 이유가 연결이 보낸 벤치 파일을 `desk1.bench.toml`로, 패널의 고장은 경로 그대로), `src/assembly_operate_paths.rs`의 `a_location_of_the_engines_words_is_named_by_its_place`, `src/assembly_operate_run.rs`의 `a_preflights_problems_name_the_host_locations_of_the_engines_words_by_their_places`. 손 재생 대본은 `tests/aic_f/refused-load.script`, `refused-digest.script`, `close-refused-placed.script`이고 `lines.txt`에 `c-state-n`을 더했다.
  - 그대로인 것: `open_folder`, `new_project`, `open_example`의 글은 조작이 준 절대 경로와 고정 이름만 싣는다. `run_file_state`의 `저장 안 된 편집 {shown}`은 계약대로 프로젝트 밖이면 파일 이름이다. 사람의 화면(알림, 실행 패널, 벤치 패널의 행)은 엔진의 글을 쓴 그대로 보인다(판정 J91).
- **실행 요청의 파일(리뷰 FU3 A-F3).** 벤치 실행의 요청 파일은 시뮬레이션처럼 검사가 준 작업공간의 이름이다(`Held::names`). 최종 이름은 `RunChoices::selected_file`로 엔진에만 간다.

- **같은 함수.** 조작마다 그 동작의 명령이 쓰는 가용성 검사와 같은 함수를 부른다. 지금 그 검사가 명령 등록의 `available_when` 닫힘(`assembly_register.rs`의 `availability`와 그 갈래)이나 뷰의 메서드(실행 패널의 `RunPanel::available`, 결과 보기의 `ResultsView::action_reason` 같은 것) 안에 있으면, 그 판단을 한 함수로 나눠 명령과 조작이 함께 부른다. 둘째 판단을 짓지 않는다. 이유는 그 함수의 `OneLine` 두 언어 그대로 `Words`가 된다. 동작마다 판단이 지금 있는 자리와 나누는 꾸러미는 계획(`plan.md`의 「가용성 판단의 자리」)이다.
- **경로와 내용.** 경로를 받는 조작은 가용성 다음에 계약 59의 4.4절을 본다: 대화 폴더들의 뿌리(`ConversationPlaces::conversations`) 안의 경로, 프로젝트 밖으로 나가는 프로젝트 경로, 최근 폴더가 아닌 `open_folder`는 그 이유로 `Unavailable`이다. 견주기는 OS가 푼 최종 경로이고 배경 실행기에서 한다. `import_test`는 사람의 가져오기와 같은 변환을 하되 쓰지 않고 `Assist::propose_new_file`로 넘기며, 검토가 그 새 파일의 수락을 알리면 새로 쓰고(덮지 않음) 탭으로 연다. 내보내기는 덮지 않는 쓰기(`Runs::export_record`의 `replace: false`, `export_test`도 같다)다. 성공 사실의 대상은 받은 인자 그대로다(절대 경로도, 프로젝트 안이어도. 리뷰 BB3-FN F3). 팩 설치는 잇지 않는다.
- **인자 자체의 이유(꾸러미 BB3-FIX-OP, 리뷰 BB3-FN F5).** 경로 검사가 마친 뒤 승인을 묻기 전에(수행 바로 전의 다시 보기에도) 인자 자체로 쓸 수 없는 조작은 `Unavailable`이다(계약 59의 3절, 4.1절): 아직 없는 파일의 폴더가 없는 경로(`경로를 확인하지 못함 {path}: 경로에 상위 폴더가 없음`, 경로 검사가 본다), NUL 글자가 든 경로(`경로에 NUL 글자가 있음`), 경로 검사 동안 바뀐 열린 프로젝트(`열린 프로젝트가 바뀜`, `paths::same_project`), 없는 파일을 여는 `open_document`와 없는 원본의 `export_test`(그 문서가 열려 있지 않으면)·`import_test`(`프로젝트에 없는 파일 {path}`, 절대 경로 원본은 그 읽기가 낼 운영체제의 "없음"), 테스트 파일 이름이 아닌 `import_test` 원본과 CSV 이름이 아닌 `export_test` 대상(변환·쓰기의 파일 오류 글, `act::import_state`, `act::export_test_target`), 대상이 이미 있는 `import_test`(`파일이 이미 있음 {target}`)와 내보내기(`대상이 이미 있음 {path}`, `act::target_free`). 확인 뒤 대상 자리에 생긴 파일은 쓰기가 거부한다(덮지 않음): `CouldNotPerform`. 시스템이 준 오류가 아닌 실패(표준 라이브러리의 글)는 시스템의 글 자리에 싣지 않고 `시스템의 글 없음`이다(판정 J85, `paths::system_text`).
- **가져오기의 대상(리뷰 BB3-FN F4).** `import_test` 카드는 확인 때부터 대상의 `HeldPath`(부모부터 드라이브 뿌리까지의 폴더 핸들)를 `Runtime::proposal_targets`에 쥔다. 카드가 끝나지 않았거나 그 제안의 행이 검토에 있는 동안만 쥐고, 둘 다 아니면 놓는다(`Assembly::let_go_of_targets`): 사람의 거부, 에이전트의 철회, 턴의 끝, 수행 실패 어느 것으로 끝나도 그렇다. 조작의 스냅샷이 바뀔 때(`AssistEvent::ConversationChanged`)와 검토가 바뀔 때(`ReviewChanged`) 본다. 시험: `tests/aic_f/places.rs`의 `an_import_lets_go_of_its_target_however_its_card_ends`(조립이 대상을 쥔 카드를 `Assembly::held_import_targets`로 본다. 기능 `fixtures`에만 있다. 그 핸들은 파일 특성만 읽는 열기라 폴더의 이름 바꾸기를 막지 않으므로 바깥에서는 보이지 않는다).
- **`open_example`의 실패 글(판정 J96의 6).** 예제 만들기의 거부 글과 연 뒤의 거부 글은 앱이 받은 폴더 아래에 만든 자리(예제 폴더와 그 파일)를 그 폴더에서의 상대 꼴로 말하고, 앱이 이은 절대 경로를 싣지 않는다(`act::example_words`). 사람의 알림은 경로 그대로다.
- **새 파일 제안의 낡음(꾸러미 AIC-STALE).** 조립은 새 파일을 분석할 때마다 그 분석이 읽는 입력(아래 표)을 지니고, 문서·작업공간 문맥·프로젝트·레지스트리의 사건마다 지금의 입력과 견준다. 다르면 그 행을 `Assist::new_file_stale`로 낡게 하고, 그 갱신의 사건을 분석 서비스가 모두 받은 뒤(`defer`) 처음 분석한 길(`review_new_file`: `review_context`와 `assess_new`)로 배경에서 다시 분석한다. 한 행의 분석은 한 번에 하나다: 끝난 분석이 읽은 입력이 그새 바뀌었으면 행에 주지 않고 지금 입력으로 다시 분석한다. 그래서 잇달아 바뀌면 마지막 입력의 분석만 행에 든다(앞의 것이 늦게 와도 덮지 않는다). 분석이 읽지 않는 것(벤치 파일과 대상의 고름, 다른 종류의 열린 문서와 그 편집, 설정)의 바뀜은 행을 낡게 하지 않는다.

  | 분석이 읽는 입력 | 그것을 바꾸는 사건 |
  |---|---|
  | 작업공간 문맥의 DUT 프로필(`ContextSnapshot::dut`). 계획은 이것으로만 묶인다(`ReviewContext::compare_inputs`) | `ContextEvent::Changed`(DUT 고르기, 되살림). 벤치나 대상만 바꾼 같은 사건은 아니다 |
  | 레지스트리(`Registries::state`, 같은 것인지) | `RegistryEvent::Changed`(폴더 열기·닫기·훑기 뒤 다시 짓기, 프로젝트 파일이나 팩 자리 파일의 저장) |
  | 열린 폴더와 그 훑기: 대상의 자리, 계획의 뿌리인 프로젝트의 테스트 파일 | `ProjectEvent::Changed`(폴더 열기·닫기, 훑기의 시작과 끝) |
  | 저장된 바이트: 프로필 사슬, 절차 파일과 가져온 파일, 탭이 열지 않은 테스트, 대상 자리에 파일이 있는지 | `ProjectEvent::InputsChanged`(작업공간 입력 세대: 모든 저장, 훑기의 끝, 폴더 바꿈). 어느 파일을 읽는지는 읽어야 알고, 분석 서비스도 읽은 것을 이 세대마다 지닌다 |
  | 열린 테스트 문서의 글(계획의 뿌리, 파일 대신 읽음), 저장 안 된 DUT 프로필 문서의 글(파일 대신 읽음) | `DocumentEvent`(편집, 열기, 닫기, 저장으로 저장 안 됨이 풀림) |

- **본 분석으로 수락(꾸러미 AIC-STALE).** 낡은 행의 수락은 `낡음` / `Stale`로 거부한다(대화 알림). 수락은 다시 한 분석이 행이 보인 분석과 같을 때만(`NewFileRow::shows`) 쓴다. 다르면 쓰지 않고 알리며(그새 대상 자리에 파일이 생겼으면 `파일이 이미 있음 {경로}`, 거부면 그 거부의 글, 그 밖에는 `검토 기준이 바뀜` / `Review inputs changed`) 그 분석을 행에 보인다(그 수락이 읽은 입력이 지금 것일 때). 앱이 모르는 바뀜(앱 밖에서 고치거나 만든 파일)이 그 경우다.
- **사실 글의 멤버(꾸러미 AIC-STALE).** `사실을 쓰지 못함: {멤버}`의 멤버가 그 자체로 전송 필드 이름(`tools/policy/wire-fields.txt`)이면 그것을 지닌 것과 함께 쓴다(`record.started_utc`, `breakpoint.stops_at`). 조립에는 전송 필드 이름과 같은 따옴표 글이 없다(설계 11장 규칙 5).
- **같은 일.** 인자 없는 명령은 `Shell::run_command(id)`로 돈다(`hbs_shell.md` 46.8: 같은 미룸, 같은 다시 묻기). 인자가 드는 동작은 그 명령이 대화 상자나 경로 창 뒤에 부르는 모델의 일을 인자로 부른다(`open_folder`의 `Assembly::open_folder`, `start_simulation`의 실행 패널의 시작, `choose_dut`의 고르기 같은 것). 화면도 사람의 그것과 같게 바뀐다(탭이 열리고, 실행 패널이 실행을 보이고, 상태 표시줄이 고른 것을 보인다).
- **차례.** `OperateEvent::Check`에 가용성을 보고(`Assist::finish_operation(Unavailable)` 또는 `Assist::card_available`), `OperateEvent::Perform`에 가용성을 다시 보고 수행한다. 결과는 그 동작이 화면에서 이룬 첫 사실까지다: 시작은 엔진의 `started`(또는 거부, 결과 불명), 연결은 Station의 연결 관찰, 저장은 저장의 끝. 그 사실로 결과 객체의 `facts`를 짓는다(`hbs_wire::operate`의 짓기, 구현 꾸러미 W). 그동안 카드는 `수행 중`이다.
- **사람의 창.** AI 벤치 실행은 실행마다 사람의 확인을 지난다(계약 59의 4.3절). 무장되지 않은 벤치면 사람의 [무장]과 같은 길로 무장 대화상자를 띄우고 `Assist::card_waits(Arming)`이다. 사람이 무장하면 `card_resumes` 뒤 실행을 시작하고(`arming: armed_by_person`), 취소하면 `CouldNotPerform(무장 확인 취소)`다. 사람이 무장한 세션이면 벤치 실행 확인 창(`hbs_view_bench`의 새 보기, 셸의 대화 상자 층 55.5)을 띄우고 `card_waits(BenchRun)`이다. [시작]이면 실행을 시작하고(`arming: confirmed_by_person`), [취소]면 `CouldNotPerform(벤치 실행 확인 취소)`다. 설정 11, 늘 허용, 카드의 승인과 상관없이 둘 가운데 하나를 늘 지난다. 수락한 검토 줄의 실행 전 확인(계약 36의 「다음 실행 확인」)도 같게 `card_waits(PreRun)`이고 벤치 실행이면 위의 확인 뒤다. `new_project`는 새 프로젝트 마법사를 1단계로 열고 칸 셋(폴더, 프로젝트 이름, DUT 프로필 이름)을 채운 뒤 `card_waits(Wizard)`다: 마법사의 `Created`에 `Performed`, 닫힘에 `CouldNotPerform(마법사를 닫음)`이다. 마법사를 칸과 함께 여는 표면은 `hbs_view_dut`에 꾸러미 P가 더한다. 기다리는 동안 그 카드가 끝나면(`OperateEvent::Ended`) 벤치 실행 확인과 실행 전 확인은 닫고, 무장 대화상자와 마법사는 사람의 것으로 남긴다. 실행은 시작하지 않는다.
- **시작한 쪽.** 조작이 시작하는 실행은 `requested_by`를 싣는다: `Agent { agent: 대화의 에이전트, approval: 카드의 승인 }`(`hbs_record::started_by`). 실을 곳은 `hbs_runs`의 시작의 선택이다(`hbs_runs.md`의 「AI 조작: 시작한 쪽」). 사람의 시작은 지금처럼 그 멤버가 없다.
- **설정 11.** 작업공간의 설정 스냅샷이 바뀔 때마다 그 값(잘못된 값과 읽지 못한 파일은 `false`)을 `Assist::set_operations_without_approval`에 준다.
- **조작 서버의 자리.** `ConversationPlaces`에 조작 서버의 실행 파일 `hbs_control_mcp.exe`(설치된 엔진 곁, 지식 서버와 같은 규칙)를 더한다. 파일이 없으면 대화는 지식 서버만으로 열고 조작은 `쓸 수 없음(조작 서버 없음 {경로})`이다(`ux.md` 3절의 고정 문구). `ConversationPlaces`는 공개 구조체라 필드를 더하면 그것을 구조체 식으로 짓는 시험이 바뀐다: 꾸러미 P의 범위에 든다.
- **사실의 원천.** `get_state` 같은 조회의 사실은 화면이 그리는 스냅샷(Workspace, Station, Runs, 셸의 탭)에서 짓는다. render 안에서 짓지 않고, 조회를 받은 때 한 번 짓는다. 문서 크기에 비례하는 일(계획, 진단)은 배경 실행기에서 한다.
- **도구가 없는 것.** 무장 대화상자의 답, 벤치 실행 확인의 답, 검토의 수락, 실행 전 확인의 답, 마법사의 3·4단계와 [만들기], 팩 설치와 허용, 허가, 에이전트 경로와 설정 11의 바꿈, 무장 유지, 정지 유지, 기록 삭제, 수동 동사, 두 번째 정지, 사람의 줄의 답은 조립이 어떤 조작에도 잇지 않는다. 조작이 그 창을 띄울 수는 있어도(무장, 벤치 실행 확인, 실행 전 확인, 마법사) 답은 사람의 누름뿐이다.
- 시험(꾸러미 P): 재생 상대의 ACP 에이전트와 시험이 띄우는 `hbs_control_mcp.exe`(또는 시험이 서버 몫을 하는 파이프 손님)로 손 기준 `fixtures/s10/control/*.operate`의 차례를 창 없이 돈다. 엔진은 재생 상대(`agent-start.transcript`)다. 실장비와 실제 에이전트는 없다.
- 시험(꾸러미 AIC-STALE): `tests/aic_stale`의 `a_new_file_row_goes_stale_with_what_its_analysis_reads`(벤치 파일 고르기는 검토를 그대로 둠, DUT 프로필 고르기의 곧바른 낡음과 그려진 `낡음`, 낡은 행의 수락과 모두 수락이 쓰지 않음, 다음 분석, 잇단 두 고르기의 마지막 분석만, 앱이 모르는 프로필 바뀜 뒤의 수락이 쓰지 않고 새 분석을 보임). `tests/aic_a`는 그새 생긴 파일 위의 수락 뒤 행이 `파일이 이미 있음`을 보이고 훑기 뒤 다시 분석됨을 본다.

## 창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)

앱이 그리는 상자는 각지다(ADR 0046. 토글의 스위치만 모서리가 조금 둥글다, [ADR 0050](../adr/0050-rounded-toggle-switch.md)). 창 자체의 바깥 모서리는 Windows 11의 창 관리자(DWM)가 둥글게 그리므로, 조립이 창을 만들 때 그 창에 DWM의 모서리 속성을 준다([ADR 0049](../adr/0049-square-window-corners.md), [`ux.md` 9절](../spec/ux.md#9-스타일-기준)의 「간격과 모양」).

- **자리.** `src/app_window.rs`의 `open`(크레이트 안의 함수)이 제품 코드에서 창을 여는 한 곳이다. gpui의 `App::open_window`를 부르는 곳은 거기뿐이다. 주 창(`Assembly::open_main_window`, 49.3의 2)과 설정 창(`Assembly::open_settings_window`, 49.13)이 그것으로 연다. 창을 여는 자리가 더 생겨도 `open`을 지난다.
- **호출.** `open`은 gpui가 root view를 짓게 하는 함수 안에서, view를 짓기 전에(그래서 첫 그림 전에) `app_window::corners::square`를 부른다. `square`는 창의 `raw-window-handle` 핸들(`HasWindowHandle`)이 Win32 핸들이면 그 창에 `DwmSetWindowAttribute(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND)`를 부른다. 창마다 Win32 호출 하나이고 `unsafe`는 그 호출 하나다(안전 근거는 그 자리의 주석).
- **보장.**
  - 조립이 여는 창은 모두 그 속성을 받는다. 값은 "둥글게 하지 않음"(`DWMWCP_DONOTROUND`, 1)이고 속성은 `DWMWA_WINDOW_CORNER_PREFERENCE`(33)다.
  - 바꾸는 것은 그 속성 하나다. 창의 크기, 테두리, 그림자, 제목줄, 배경, 색은 그대로이고, 창을 앞으로 가져오거나 보이거나 숨기는 호출이 없다(`layers.json`의 `no-window-control`).
  - 창은 그 결과와 상관없이 열린다(ADR 0049의 이름 붙은 예외). 결과(`Asked`, `NoWin32Window`, `Refused`)는 알림도, 창을 열지 않을 까닭도 아니다. 창을 열지 못하는 것은 전처럼 gpui의 `Err`뿐이다(49.3의 4, 49.13).
  - Win32 핸들이 없는 창(gpui의 시험 플랫폼)에는 묻지 않는다. Windows가 아닌 대상에서는 그 코드가 컴파일되지 않는다.
  - 그 속성을 모르는 OS(Microsoft 문서: Windows 11 build 22000부터 지원. 그래서 Windows 10은 모른다)에서 호출이 거절되든 무시되든 창은 열리고 DWM이 그리는 모서리를 갖는다. Windows 10의 창 모서리는 원래 각지다. 판을 보는 호출은 두지 않았다(ADR 0049의 결정 5).
- **가정하면 안 되는 것.** 창 없는 시험이 바깥 모서리를 본다: 시험 플랫폼에는 Win32 창이 없다. 시험이 보는 것은 창을 여는 자리가 하나라는 것과 준 값이다. 실제 모양은 소유자 확인표에 오른다(Windows 11에서 주 창과 설정 창의 바깥 모서리가 각진지, 최대화했다가 복원한 뒤와 화면 가장자리에 붙였다가 뗀 뒤에도 그런지).
- **시험.** `tests/win_corner`의 `every_window_the_product_opens_goes_through_the_one_place_that_squares_its_corners`(`src/` 아래의 `.rs`에서 `open_window(` 호출은 `app_window.rs`의 하나뿐). `src/app_window.rs`의 단위 시험 `the_request_asks_dwm_never_to_round_the_corners`(속성 33, 값 1, 값의 크기 4바이트: 손으로 적은 `dwmapi.h`의 값)와 `a_window_without_a_win32_handle_opens_and_is_left_alone`(시험 플랫폼의 창이 `open`으로 열리고 root view가 있으며, 묻지 않음 `NoWin32Window`).
- **의존.** Windows 대상 의존 `windows`(=0.62.2, `Win32_Foundation`, `Win32_Graphics_Dwm`)와 `raw-window-handle`(=0.6.2. gpui는 그 크레이트를 다시 내보내지 않는다). [의존성 대장](../architecture/dependencies.md) 1장.

## 꾸러미 FU-GB: 시작한 쪽의 글, 셸 키에 묶은 명령, 시험 도움의 폴더

동작은 바뀌지 않는다. 사람이 보는 글, 키, 팔레트의 바이트가 그대로다.

- **시작한 쪽의 행.** 조립이 실행 패널에 주는 행(`StartedByWords`, `assembly_operate.rs`의 `started_by_row`)의 글은 `hbs_record`의 `StartedBy::text_in`이 짓는다. 결과 보기와 `hbs export`가 쓰는 같은 함수다(`hbs_record.md`의 「시작한 쪽」). 아이콘은 `StartedBy::warns`면 Warning, 아니면 Info다. 조립은 `hbs_record`에 직접 의존하지 않는다: 그 값은 `hbs_assist::operate::StartedBy`(같은 타입의 다시 내보냄)다. 시험: `assembly_operate.rs`의 단위 시험 `the_run_panels_started_by_row_keeps_its_words_and_icon`(에이전트 셋과 승인 셋, 두 언어, 아이콘을 손으로 적은 전의 글과 견줌)과 전부터 있던 `tests/aic_p/runs.rs`.
- **보기 → CSV.** `hbstudio.view.csv`는 `.hbt` 탭의 변환 CSV 표 또는 `.csv` 탭의 CSV 원문을 고른다. 같은 보기를 다시 골라도 유지한다. `Ctrl+Alt+V`는 두 형식을 왕복한다. 뒤에 바뀜(꾸러미 BB3-FIX-UI, BB3-UI F7): 문서 탭이 없으면 이 항목과 `테스트 형식 전환`, `테스트 파일 내보내기`의 이유는 이웃 항목(원문·단계·다이어그램)과 같은 `열린 문서 탭 없음`이다. 문서 탭이지만 테스트 문서가 아니면 그대로 `이 탭에 해당 보기가 없음`이다. 시험: `tests/fx_ui1b/views.rs`의 `the_view_items_say_why_without_a_tab_and_on_a_csv_tab`.
- **편집 메뉴와 팔레트.** 원문을 편집할 수 있을 때 잘라내기·복사·붙여넣기는 원문 문맥 메뉴와 같은 판정을 쓴다. 선택이 비면 잘라내기·복사는 ‘선택 없음’, 클립보드에 글이 없으면 붙여넣기는 ‘클립보드에 글 없음’으로 꺼진다. 뒤에 바뀜(꾸러미 BB3-FIX-UI, BB3-UI F11): 클립보드에 글이 있는지는 키트가 아는 값이다(`hbs_ui.md`의 「꾸러미 BB3-FIX-UI」). 메뉴, 팔레트, 탭 전환이 물을 때마다 UI 스레드에서 클립보드를 읽지 않는다: 앱의 쓰기는 곧바로 알리고, 창이 다시 활성이 된 뒤 처음 물을 때 한 번 읽는다. 시험: `tests/fx_auth/context_menu.rs`의 `clipboard_availability_matches_in_edit_menu_and_palette`(두 언어, BB3-UI F12).
- **셸 키에 묶은 명령.** 조립은 `검토: 변경 열기`(`hbstudio.panel.review`)를 `hbs_shell::CommandKey::OpenReview`에, `테스트 형식 전환`(`hbstudio.test.switch-format`)을 `CommandKey::SwitchTestFormat`에 묶어 등록한다(`assembly_register.rs`의 `shell_key`, `Command::bound_to`). 셸은 그 id를 갖지 않는다(`hbs_shell.md`의 「꾸러미 FU-GB」). 시험: `tests/fu_gb`의 `the_review_key_runs_the_assemblys_review_command`(`ctrl-shift-r`이 가운데에 검토를 보임), 전부터 있던 `tests/test_formats`(`ctrl-alt-v`)와 `tests/fx_ui1b/chrome.rs`의 팔레트 키(`Ctrl+Alt+V`, `Ctrl+Shift+R`).
- **시험 도움의 폴더 지우기.** `tests/support`의 `ScratchApp::finish`는 폴더를 지우지 못하면(그 안의 파일을 무엇이 아직 쥠, `os error 5`나 `32`) 시험을 깨지 않는다. 폴더는 `target\testkit\` 아래에 그대로 두고, 그 폴더와 원인을 적은 줄 하나를 시험의 stderr에 쓴다(`eprintln!`이 아니라 stderr에 바로 쓴다: 시험 틀은 통과한 시험의 `eprintln!`을 버린다). 다시 시도하지 않고 기다리지 않는다(sleep, 재시도 없음). `hbs_testkit::scratch_dir`는 남은 폴더를 건너 다음 이름을 쓴다. 시험: `tests/support/tests.rs`의 `finish_leaves_a_folder_it_cannot_remove_and_says_which`(나눔 없이 연 파일 하나로 지우기가 곧바로 거절됨).
- **한 언어 장치의 예외 표.** `tests/surface/one_language.rs`의 `SYSTEM_TEXT`에서 `hbs_workspace/src/registry.rs`의 `e.to_string()`은 시스템의 글이 아니다. 그 값은 `hbs_files::InputLimitExceeded`의 영어 `Display`(프로젝트 파일의 입력 한도)다. 이유 글을 그 값대로 고쳤고, 그 자리는 고치지 않고 표에 남는다(판정 파일 9절의 `WireError` 보류와 함께 본다). 뒤에 바뀜(꾸러미 FU-LANG, main `80c44b1`): 그 자리는 없어졌고 표의 줄도 지웠다(`SYSTEM_TEXT`는 스물넷). 작업공간은 넘은 한도를 값(`ProjectFileProblem::Limit(InputLimitExceeded)`)으로 지니고 보일 때 그 언어로 짓는다(`hbs_workspace.md`의 「꾸러미 FU-LANG: 프로젝트 파일의 입력 한도」).

## 패널과 문서 도구의 조립 (ADR 0054)

탐색기에는 문서·분석과 선택한 DUT 문맥을, 벤치 패널에는 선택 문맥과 문서를 연결한다. 프로젝트와 개요, Command, 벤치, Problems, 대화, 실행, 결과, 모니터의 머리는 같은 패널 뷰가 제공하는 부제와 동작을 사용한다. 더 보기를 열 때 결과 기록의 선택·표시 수와 동작 사유를 확인한다. 실행의 결과 열기는 종료한 실행의 기록을 결과 패널에서 선택한다. 모니터에서는 `MonitorPanel::manual_limit_menu`로 수동 세션 한계 입력 항목과 가용성을 받아 머리의 더 보기에 넣고, 선택하면 `toggle_manual_limit`로 직접 선택 폼을 열고 닫는다.

편집기 도구 줄은 활성 문서의 경로·캐럿 블록과 진단을 얻는다. CSV 보기의 내보내기와 파일 메뉴는 같은 명령으로 진입한다. 중단점 목록 명령은 실행·디버그를 열고 Breakpoints 탭의 목록에 포커스를 준다. Output은 같은 뷰의 탭이다.

### 문서 도구 줄과 상태 표시줄 (ADR 0054, J32·J34)

조립은 활성 문서의 프로젝트 상대 경로를 마디별로 넘긴다. 각 마디의 최소 폭은 현재 도구 줄 글꼴에서 첫 글자와 말줄임표를 그리는 데 필요한 너비다. 한 글자 이름은 그 글자의 폭을 쓴다. 전문은 경로 툴팁으로 읽는다. DUT 탭은 같은 폼의 `DutView::editor_toolbar`가 그린 경로와 열기·되돌리기·다시하기·저장을 셸의 보기 고르기에 연결한다. 원문의 현재 테스트·setup·teardown은 캐럿을 포함하는 실제 개요 항목에서 얻는다. 프로젝트 밖의 문서는 파일 이름을 사용한다. 가운데에 맞춘 꺾쇠로 마디를 나누고, 줄어든 경로는 툴팁에서 전부 읽을 수 있다. DUT와 벤치 문서의 폼과 원문은 경로와 보기 고르기를 같은 줄에 둔다. 실행 가능한 테스트 문서의 도구 줄에는 같은 명령을 호출하는 실행 단추가 있다. 도구 줄은 진단 수 묶음과 팩 상태를 나누어 상태 표시줄 항목 간격만큼 띄운다. `Pack` 아이콘으로 팩을 식별하고, 좁은 폭에서는 팩 이름부터 줄여 폴더·파일 마디, 현재 범위와 팩의 설치 상태가 함께 남도록 한다. 팩 아이콘 툴팁은 전체 이름을 보인다.

상태 표시줄의 진단 수는 활성 원문이 발행한 같은 심각도별 수를 읽는다. 알려진 오류·경고의 0은 흐리게 보이고, 풀리지 않음·정보는 양수일 때만 나타난다. 낡은 수의 툴팁에는 그 신선도 이유가 붙는다. 검사할 수 없었던 층의 수는 원문에 수가 발표됐을 때만 표시한다. 표시줄의 상태는 보조 단계의 맨 글이다.

개발용 장면 `uc04-csv-table`은 예제의 `test 1`, `uc04-csv-refused`는 `test Boot banner and current`에 캐럿을 놓고 같은 탭의 CSV 보기를 연다. 표와 거부 사유, 경로 끝의 범위가 같은 선택에서 나온다. 주 창의 장면 크기는 1400×860 DIP, 별도 설정 창은 820×520 DIP다. 실제 창을 그 크기로 유지한 채 기본 UI/내용 크기 14/15에서 `shell.zoom.in` 네 번 또는 `shell.zoom.out` 두 번으로 18/19 또는 12/13을 만든다. 저장된 설정과 촬영할 창의 실제 글꼴 크기가 맞아야 그림을 쓴다.

촬영 행렬은 총 119장이다. 보통 크기는 24개 장면 × 두 언어 × 두 테마로 96장이다. `uc04-source`·`uc09-bench`는 두 언어 One Dark에서 +4와 −2로 8장이다. 나머지 15장은 영어 One Dark +4의 `uc02-menu`, `uc04-problems`, `uc04-csv-table`, `uc04-csv-refused`, `uc05-steps`, `uc05-diagram`, `uc06-run-settings`, `uc07-debug`, `uc08-results`, `uc10-monitor`, `uc11-conversation`, `uc11-review`, `uc12-packs`, `uc13-settings`, `uc14-palette`다. CSV 표 장면은 실제 미검증 `example` 팩을 쓴다. 조립 시험 `fx_ui1b::chrome::the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`는 영어 +4(UI 18, 내용 19)에서 주 창을 1400×860과 1600×860 DIP로 그린다. 두 폭에서 조상 요소에 잘린 뒤에도 폴더·파일 마디의 첫 글자와 말줄임표, 현재 범위, `Product location (unverified)` 전체가 도구 줄에 들어가는지 확인한다. +4 파일 이름은 `<장면>-en-dark-zoom+4.png`다. `uix_scenes --list-variants`로 전체 조합을 읽을 수 있다. 모니터는 표와 수동 줄을 찍은 다음 같은 창에서 패널 머리의 더 보기를 열어 수동 세션 한계 입력과 시뮬레이션에서 꺼진 이유도 찍는다. 부속 그림은 `shots/monitor-menu/uc10-monitor-*.png`의 5장(두 언어·두 테마의 기본 4장과 영어 One Dark +4)이다.

뒤에 바뀜(꾸러미 FU3-UI): 확대 장면 열일곱(위의 `uc04-source`, `uc09-bench`와 영어 One Dark +4의 열다섯)은 +4를 두 언어·두 테마로 찍는다. 그래서 촬영 행렬은 168장이다: 보통 크기 96장, +4 68장(열일곱 장면 × 두 언어 × 두 테마), `uc04-source`·`uc09-bench`의 −2 4장(두 언어 One Dark). 모니터 부속 그림은 모니터 장면을 찍을 때마다 한 장이라 8장(두 언어·두 테마의 기본과 +4)이다. 행렬은 `Scene::zooms(theme)`이고 언어를 가리지 않는다. 예제의 시험은 `examples/uix/scenes.rs`의 `capture_matrix_has_96_default_and_72_zoomed_files`다.

뒤에 바뀜(꾸러미 BB3-FIX-UI, 판정 J96의 10): 장면 도구의 세 가지.
- **옛 그림.** `capture.ps1`은 첫 장을 찍기 전에 `target\uix\shots\`를 비운다(장면 도구의 것인지, 연결된 폴더가 아닌지 먼저 본다). 그래서 갤러리 `index.html`에는 이번에 찍은 그림만 있다. 앞에는 옛 그림이 섞였다.
- **모니터 메뉴.** 모니터의 열린 머리 메뉴는 장면 `uc10-monitor-menu`가 되었다(`Scene::MonitorMenu`, 모니터와 같은 확대: 기본과 +4, 두 언어·두 테마). 그 그림은 다른 장면처럼 `shots\`에 있고 `--list-variants`, 장 수, 갤러리에 든다. 앞에는 모니터 장면이 `shots\monitor-menu\`에 8장을 따로 써서 장 수와 갤러리 밖이었다. 촬영 행렬은 25개 장면, 176장이다: 보통 크기 100장, +4 72장(열여덟 장면 × 두 언어 × 두 테마), −2 4장. 예제의 시험은 `capture_matrix_has_104_default_and_76_zoomed_files`다(뒤에 바뀜(꾸러미 UXR-W3K): 기록 걷기의 장면이 들어 26개 장면, 180장, 보통 크기 104장).
- **환영 장면의 최근 폴더.** 환영 장면은 최근 폴더로 문서용 가짜 경로 `C:\EXAMPLE\bench-demo`를 그린다(앞에는 촬영한 worktree의 절대 경로). 환영 쪽은 최근 폴더를 읽지 않고 이름과 경로만 보인다.
뒤에 바뀜(꾸러미 UXR-T2): 장면은 엔진을 띄우지 않는다. 장면이 앱에 주는 엔진 자리는 그 장면 폴더의 없는 파일(`no-engine\hbs.exe`)이고, 엔진을 청하는 장면은 `엔진 파일이 없음`을 보일 뿐이다. `hbs.exe`는 앱이 준 자리를 모르고 이 PC의 로컬 앱 데이터(`hbstudio\station`, `hbstudio\packs`)를 쓰므로, 앞처럼 지은 `target\debug\hbs.exe`를 주면 장면이 소유자의 PC 저장소에 닿을 수 있었다(코드로 본 바로는 그런 장면은 없었다). `capture.ps1`은 장면 예제만 짓고 `hbs.exe`와 `hbs-sim.exe`를 짓지 않는다. 그래서 실제 시뮬레이션 실행의 장면은 찍을 수 없다. 예제의 시험은 `examples/uix/main.rs`의 `a_scene_has_no_engine_to_start_and_its_places_are_its_own`이다.
뒤에 바뀜(꾸러미 FU3-UI, 보드 ⑪): 같은 장면을 다시 찍으면 같은 그림이다. 디버그 멈춤이 있는 장면은 멈춤이 캐럿을 옮긴 다음 창을 한 번 그린다. 편집기는 그릴 때 그 줄로 스크롤하므로, 이 그리기가 멈춤의 스크롤을 늘 먼저 받고 그 뒤에 장면이 자기 줄을 드러낸다. 앞에는 창 자신의 프레임이 그 사이에 왔는지에 따라 장면의 드러내기가 멈춤의 스크롤을 대신해 `uc03-project`의 첫 가시 줄이 1이거나 7이었다.

## 꾸러미 LOAD-3: 실제 엔진 시험의 실시간 임대와 시험 시계의 맥박

제품의 동작은 바뀌지 않는다. 바뀐 것은 시험 도움(`tests/support`)과 그것을 쓰는 시험이다. 심장박동의 간격을 주입하는 길은 `hbs_station.md`의 「시험 경계」(`time_heartbeat`)에 있다.

- **까닭(gpui 시험 실행기).** 시험 시계는 시험 스레드가 park한 동안과 `advance_clock`으로만 나아가고, 배경 작업도 그 한 스레드에서 돈다. 두 가지가 부하에서 시험을 떨어뜨렸다.
  - 앱의 심장박동은 그 시계의 타이머로 잰다. 시험 스레드가 일하는 동안(그리기, 엔진의 사건, 그것이 일으킨 배경 작업) 시계가 멈춰 심장박동이 가지 않았고, 실행을 쥔 실제 `hbs.exe`가 3 s 임대(실시간)를 끝냈다(`heartbeat_expired`). 사건마다 `advance_clock`으로 밀던 도우미는 그 사이를 다 메우지 못했다.
  - 실행기는 타이머도 깨움도 없이 15 s를 park하면 교착으로 보고 멈춘다(vendor `scheduler`의 `test_scheduler.rs`). 심장박동이 없는 동안(세션이 `Ready`가 되기 전과 끝난 뒤) 자식의 시작이나 끝을 기다리다 그 한도에 걸렸다.
- **`AppHarness::keep_lease`(`tests/support/lease.rs`의 `Lease`).** 그 뒤에 `Ready`가 되는 세션마다 심장박동 작업을 실시간 반 초(`HEARTBEAT_INTERVAL_MS`)로 잰다. 그 모듈의 스레드 하나가 기한이 된 간격의 future를 깨우고, 보내기는 제품처럼 전경에서 한다. 전경이 돌지 않으면 보내지 않는 것도 제품과 같다. 실시간 반 초는 제품의 경계(엔진의 임대)이고, 어떤 시험도 결과를 그 시간으로 기다리지 않는다.
- **`AppHarness::pulse`.** 시험 시계의 타이머 하나가 늘 `lease::PULSE`(1 s) 안에 끝난다. 실행기가 자식을 기다리며 park해도 그 안에 돌아오므로, 늦게 시작하거나 늦게 끝나는 자식이 15 s 한도에 교착으로 잡히지 않는다. 그런 기다림의 한도는 감독기의 사례 한도(90 s)다.
- **쓰는 곳.** `tests/run/real.rs`의 `launch`(그래서 `run::close`, `run::stage_five`, `run::real`, `run::resident`의 실행 시험)와 `tests/fx_simmon`의 `launch`가 둘 다 부른다. `run::stage_five`의 `paused_real`과 사건마다의 `heartbeat`, `fx_simmon`의 `heartbeat`는 없어졌다. 재생 상대(`hbs-peer.exe`)의 대본은 심장박동을 `! aside`로 받으므로 박동 수가 바뀌어도 그대로다.
- **혼자 도는 사례.** 판정을 엔진의 3 s 임대가 정하는 넷(`fx_simmon`의 시험, `run::stage_five`의 `deleting_the_selected_record_…`, `losing_control_at_a_breakpoint_…`, `breakpoint_step_into_a_group_…`)은 `hbs_testkit::supervise_alone`으로 감독한다(`tests/run/events.rs`의 `supervisor_alone`). 심장박동은 시험 스레드의 전경에서 가므로, 같은 시험 프로세스의 다른 감독된 사례가 주는 부하가 그 전경을 임대보다 오래 붙잡을 수 있다(FU3-CONF와 같은 까닭, 판정 J82). 재생 상대 시험(`run::close`의 정지 시험)은 임대가 없어 그대로 나란히 돈다.
- **`fx_simmon`의 모니터 행 기다림.** 그 시험의 두 디버그 실행은 서로 다른 엔진 세션이고 실행 id가 보통 같다(`00000001`: 엔진은 시작 시각의 기록 폴더마다 1부터 센다). 모니터 패널은 세션 값(`MonitorSession::Run(id)`)이 같으면 옛 행을 지우지 않고 새 행을 배경에서 짓는다. 그래서 두 실행에 다 있는 읽기 키(`main.setpoint.voltage`)를 아직 남은 끝난 실행의 행에서 찾고 기다림이 끝났다(부하에서 `the ended run's values are gone`). 이제 `await_readings`는 행을 볼 때마다 먼저 쌓인 일(배경의 행 짓기 포함)을 끝까지 돌린다. 패널 쪽의 잠깐 남는 옛 행은 「남은 것」에 있다.
- **시험.** `hbs_station`의 `tests/session`의 `a_given_interval_times_the_ready_sessions_heartbeat`(주입한 간격 하나에 박동 하나, 실행기 시계로는 박동 없음, `Ready` 전에는 바꾸지 않음). `tests/support/lease.rs`의 `the_lease_clock_wakes_a_passed_due_and_keeps_a_later_one`(기한이 지난 future만 깨움). 부하에서의 확인은 꾸러미 LOAD-3의 보고에 있다.
- **남은 것.** 모니터 패널(`hbs_view_monitor`의 `set_snapshot_inner`)은 앞 실행과 같은 id의 다음 실행(다른 엔진 세션)으로 넘어갈 때 옛 행을 지우지 않아, 새 행이 지어질 때까지 다음 실행의 머리 아래에 끝난 실행의 값이 보인다(이 꾸러미의 범위 밖). `tests/fx_brk/debug.rs`, `tests/fx_live`, `tests/fx_ask2`, `tests/fx_replay/run.rs`, `tests/fx_start`, `tests/aic_f/facts.rs`는 아직 사건마다 `advance_clock`으로 심장박동을 민다(같은 위험). `fx_ask2`는 물음의 한도를 그 시계로 재므로 그대로 옮길 수 없다.
  뒤에 바뀜(꾸러미 MON-FIX, LOAD-8): 모니터 패널의 옛 행은 MON-FIX가 고쳤다. 여섯 시험은 LOAD-8이 임대와 맥박으로 옮겼다(아래 절).

## 꾸러미 LOAD-8: 남은 실제 엔진 시험의 임대

바뀐 것은 시험 도움 `tests/support/lease.rs`의 확인 하나, 그것을 쓰는 시험, 그리고 `hbs_runs`의 사람의 물음 타이머가 서는 때다.

- **까닭.** 판정 J184의 실패(`fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run`, 거터 `Unavailable`≠`Breakpoint`)는 LOAD-3과 같은 기제다. 그 실행의 기록에 `control_lost`, `reason` `heartbeat_expired`가 첫 멈춤의 줄에 있다. 시험은 실행의 사건마다 `advance_clock`으로 심장박동을 밀었고, 사건 사이의 일(그리기, 목록에서 지우기, 배경 작업)에는 시험 시계가 서서 박동이 가지 않았다. 부하에서 그 사이가 3 s를 넘자 엔진이 실행을 끝냈고, 실행이 없는 묶음 파일의 줄은 그 파일 자신의 계획으로 풀려 `계획에 없는 줄`(`Unavailable`)이 되었다. 다른 다섯 무리도 실제 엔진이 실행을 쥔 동안 같은 방식으로 박동을 밀었다(같은 위험).
- **고침.** 제품은 `hbs_runs`의 한 곳(아래 `fx_ask2`)만 바뀌었다. 실제 엔진 실행을 여는 시험은 세션 전에 `AppHarness::keep_lease`와 `AppHarness::pulse`를 부르고 사건마다의 `advance_clock`을 없앴다: `fx_brk/debug.rs`의 둘(`launch_held`), `fx_live`의 `launch`, `fx_replay/run.rs`, `fx_start`의 `launch`(그래서 `suite_g`도), `aic_f/facts.rs`의 실행하는 둘(`keep_lease`), `fx_ask2`. 박동이 밀던 `settle`이 다음 읽기의 앞에 필요한 곳(`aic_f/facts.rs`)에는 `settle`을 남겼다.
- **`fx_ask2`.** 물음의 한도는 시험 시계로 잰다. 박동이 실시간으로 가므로 이제 그 시계는 시험 스레드가 park한 동안과 시험이 옮길 때만 나아간다(앞에는 사건마다 박동이 반 초씩 밀었다). 마지막 물음은 전처럼 한도 1 ms 앞으로 시계를 한 번에 옮겨 보고, 그다음 1 ms에 `timeout`을 본다. 박동은 그 시계에 없으므로 한꺼번에 몰리지 않는다.
  - 부하에서 이 시험은 옛 코드에서도 사례 한도 90 s에 멈췄다. 원인은 제품(`hbs_runs`)이었다: 한계의 타이머를 그 작업이 처음 돈 때 지어, 옮김이 그 첫 차례보다 먼저 오면 한계가 1분 뒤로 밀렸다. 이제 타이머는 물음을 받은 차례에 선다(`hbs_runs.md`의 FX-ASK2 「한계의 타이머가 서는 때」).
- **혼자 도는 사례.** 실제 엔진이 실행을 멈춰 쥔 동안 시험이 그리고 누르는 여섯은 `hbs_testkit::supervise_alone`으로 감독한다: `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run`, `fx_live`, `fx_replay::run`, `fx_ask2`의 물음 시험, `aic_f::facts`의 실행하는 둘(`supervised_alone`). 시험 실행기에서는 배경 작업도 시험 스레드에서 돌고, 실행기는 돌 수 있는 작업 가운데 하나를 고르게 무작위로 고른다. 그래서 같은 프로세스의 다른 사례가 주는 부하와 쌓인 배경 작업이 전경의 박동을 늦출 수 있다(LOAD-3의 넷과 같은 까닭). `fx_start`와 `suite_g`는 실행을 멈춰 쥐지 않으므로 나란히 돈다. 재생 상대 시험(`…_awaits_the_engines_answer`)은 임대가 없다.
- **남은 것.** 시험 스레드가 2.5 s 넘게 전경을 돌리지 못하면 임대가 끝난다(제품과 같은 경계). 시험 실행기에서는 오래 걸리는 배경 작업이 많이 쌓여도 그렇다(제품에서는 배경 작업이 다른 스레드에서 돈다). 부하에서의 확인은 꾸러미 LOAD-8의 보고에 있다.
- **`Lease::keep`의 확인.** 세션이 이미 `Starting`, `Ready`, `Ending`이면 panic한다. 그 세션의 박동은 실행기 타이머에 남기 때문이다(「세션 전에」가 문서의 말만이 아니게).

## 계약 변경 KEY-C: 카탈로그, 적용 함수, 키 정책 표, 키 목록 (ADR 0064, 0065)

사람이 키 파일로 키를 바꾸고(유효 표, [hbs_keymap.md](hbs_keymap.md)), 조립은 그 표를 등록하는 **유일한** 자리다.

- **상태.** 계약(KEY-C, 안전 검토 뒤의 판정 J133을 담았다). 구현은 KEY-G1(1~6, 9), KEY-G2(키 편집기의 사건과 녹화 창, 7). 별도 검토(안전 렌즈)가 KEY-G1의 1, 2, 3, 9와 KEY-G2의 7을 본다. **KEY-G1이 구현했다**(`src/assembly_keys.rs`): 3의 코드 표는 `COMMAND_KEY_POLICIES`, 손 사본은 `src/fixtures/keys.rs`다. 2는 `KeyCatalog::registration`(1, 2)과 `apply_registration`(3, 4, 거절이면 앞의 등록으로)이고 `Assembly::apply_keys`가 부른다. 다시 등록도 실패하면 `AssemblyEvent::KeysLost(StartError::Keymap)`을 내고 앱을 끝낸다. 거절된 표와 쓸 수 없는 키 파일은 알림(`키를 적용하지 못함: {원인}`, `쓸 수 없음(키 파일 오류) · {이유}`)으로 보이고 마지막 거절은 `Assembly::key_refusal`에 남는다(KEY-G2의 배너). 편집기 동작은 카탈로그에 들고 그 표의 기본 묶음은 다른 기본 묶음처럼 키 파일이 바꾼다(KEY-G3). 5의 Help 키 목록의 [키 편집기 열기]는 그 창의 둘째 답이다.
  - **편집기의 키**(KEY-G3, J126의 2). KEY-G1·G2의 「편집기 키의 거절」(판정 J149의 3, `KeysRefused::EditorKeyFixed`)은 없어졌다. 편집기·찾기 막대·완성의 기본 묶음은 고정이 아니고, 키 파일의 `bind`·`unbind` 행이 다른 동작의 행처럼 적용된다. 키트가 `editor::editor_key_binding`으로 `RunEditorAction`의 묶음을 짓는다(`hbs_ui.md`의 KEY-C 절 3). 다시 읽은 표가 등록된 표와 같으면 남은 거절(`key_refusal`)을 지우는 것(J149의 6)은 그대로다.
    - **등록하는 것과 그 차례**(수정 회차 1, 판정 J168에서 넓힘). 2의 1에서 진 묶음(`overridden`·`same-key`의 둘째)은 짓지도 등록하지도 않는다. 나머지는 표의 차례를 키의 수, 그다음 그 문맥의 위 문맥 수(`KeyContext::ancestors`)로 안정 정렬한 차례로 짓고 등록한다. 키의 수가 첫째라서 chord가 모두 키 하나짜리 묶음 뒤에 있고, 접두부의 대기(`hbs_keymap.md` 10절의 `prefix`)가 언제나 걸린다. `EditorMenu`(`HbsEditor`와 같은 요소의 `menu`)와 `FindQuery`·`FindReplacement`(`HbsFindBar`와 같은 요소)는 위 문맥과 gpui의 깊이가 같아서 등록 차례가 이기는 쪽을 정한다. 정렬은 깊은 문맥이 이긴다는 표의 충돌(`hbs_keymap.md` 10절의 `shadowed`)을 파일의 행 차례와 상관없이 지킨다. 한 문맥 안의 차례(`overridden`, `same-key`를 정함)는 표의 차례 그대로다.
    - **보이는 키.** 등록에 성공할 때마다(시작의 처음 적용 포함) 편집기 동작마다 그 첫 문맥의 보이는 키(`EffectiveTable::shown_key`)를 `hbs_ui::editor::set_shown_editor_keys`로 키트에 준다. 문맥 메뉴의 클립보드 항목이 그 키를 보인다(`hbs_ui.md` 28.18).
    - **시험**(`tests/key_g3`). 키 파일의 편집기 행(`Editor`의 지우기, `FindQuery`의 다음 찾기, `EditorMenu`의 받기)과 지우기의 기본 `backspace`의 `unbind`가 거절 없이 적용되고 편집기에서 새 키가 그 동작을 하며 없앤 키는 아무것도 하지 않는다. 파일에서 `EditorMenu` 행이 `Editor` 행보다 앞이어도 메뉴가 보이면 메뉴의 키다. 키 편집기에서 편집기 행은 `기본`이고 녹화·기본값으로가 되며 부품의 키(`up`)는 녹화가 거절한다. 잠긴 키는 글, 찾기의 두 칸, 열린 완성 목록, 문맥 메뉴에서 안전 동작을 정확히 한 번 돌리고, 그 상태마다 `ctrl-k` 대기 뒤에도 한 번 돌린다. 검색 칸의 조합 중에도 그렇다(fixture의 모든 키 파일과 편집기 문맥마다 그 키를 주려는 파일). 그 파일의 행은 모두 `locked-key`로 적용되지 않는다. 수정 회차 1(`tests/key_g3/fix1.rs`): 진 묶음은 이긴 묶음이 놓아 보내도 돌지 않는다(`Editor`의 `ctrl-z`를 찾기에 주면 막대가 숨은 동안 되돌리기가 돌지 않는다). 접두부의 대기는 같은 문맥, 짧은 쪽이 깊을 때, chord가 깊을 때 모두 걸리고 1초 뒤에 짧은 쪽이 한 번 돈다. 문맥 메뉴의 키 글자는 등록된 표의 것이다(사용자 키, 없앤 기본 키 다음의 기본 키).
  - **시작 오류**(J149의 4, 7)
    - 셸 상수 표의 id 결함은 panic이 아니라 시작 오류 `StartError::Keymap`이다.
    - 처음 적용은 `first_keys`이고, 그 실패도 `StartError::Keymap`이다.
  - **`KeysLost`의 끝**(J149의 8)
    - 키를 믿을 수 없는 앱은 돌지 않는다. 그래서 묻지 않고 곧바로 끝낸다(`cx.quit()`).
    - 이 길은 49.6의 끝내는 차례(저장 안 된 편집의 질문, 쓰는 중인 저장과 설정·UI 상태 쓰기의 답 기다림)와 **다른 길**이다. 저장 안 된 편집은 잃는다.
    - 엔진은 제어 통로의 EOF로 안전 순서를 탄다(`docs/architecture/runtime.md`의 「앱 → 엔진」 줄). 엔진 쪽 시험은 `hbs_cli`의 `bench_run::interactive::idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock`와 `control::eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`다.

1. **시작의 차례**(49.3의 1을 바꾼다).
   - 키 묶음 여섯을 차례로 묶던 자리에서 **카탈로그를 짓는다**: 셸의 선언(명령이 아닌 동작 다섯과 셸의 기본 키), 키트의 편집기 동작(KEY-G1부터 선언, KEY-G3부터 기본 묶음이 고정이 아님), 설정 창·검토·대화의 선언, 그리고 조립의 명령과 그 정책 표(3). `hbs_keymap::Catalog::new`가 거절하면 `StartError::Keymap`이다(코드의 결함이고 시험이 잡는다).
   - 처음 적용은 `effective(catalog, None)`(기본 표와 잠긴 묶음)으로 2의 적용 함수를 부른다. 파일을 기다리지 않는다: 창은 지금처럼 UI 상태 파일 하나만 기다린다(49.3의 2).
   - 모델에 `Keymap`(`hbs_workspace.md`의 KEY-C 절)을 더한다. 그 사건(`Changed`)마다 스냅샷의 표로 적용 함수를 부른다. 앱 전체의 `MakeSafe` 처리기는 지금 그대로다.
2. **적용 함수**(ADR 0065의 결정 1). 앱의 키 묶음을 바꾸는 곳은 이 함수 하나다.
   1. 유효 표의 묶음마다 그 동작의 주인이 낸 짓기 함수로 gpui 묶음을 짓는다. 문맥 이름은 `hbs_keymap.md` 4절의 gpui 문맥 술어가 된다. 짓지 못하는 id가 하나라도 있으면 적용하지 않는다: 등록은 바뀌지 않고 앞의 표가 그대로 돈다(시작이면 1의 `StartError::Keymap`).
   2. 조합 중에도 도는 키는 유효 표의 `passes_composition` 동작의 키 하나짜리 묶음의 키다.
   3. `hbs_ui::replace_key_bindings`로 한 번에 바꾼다. `Err`면 그 함수가 아무것도 바꾸지 않았으므로 앞의 표가 그대로 돈다.
   4. **사후 확인**(판정 J133의 2). 바꾼 뒤 `cx.key_bindings()`의 **모든** 묶음을 본다: 키트의 `NoAction` 보호(`HbsTextInput && composing`의 묶음, `EDIT_KEYS`, `AREA_EDIT_KEYS`, 편집기의 `NoAction`), 셸, 뷰, 조립의 묶음 모두다. 차례의 어느 자리에든 `ctrl-shift-f12`를 쓰는 묶음은 두 창의 문맥(`Shell`, `HbsSettings`)의 `MakeSafe` 둘뿐이어야 하고, 그 둘이 있어야 한다. 어느 문맥이든 그 키를 쓰는 `NoAction`이나 다른 동작이 하나라도 있으면(예: `passing`에서 그 키가 빠져 조합 중 글 칸에서 보호가 그 키를 가림) 이 적용은 거절이다: 앞의 표로 1~3을 다시 하고 그 뒤에도 이 확인을 한다.
   6. 성공하면 그 표가 **등록된 표**다. 셸(보이는 키, 대기 표시)과 설정 창(키 편집기)에 그 표를 준다. 키를 보이는 모든 자리는 등록된 표만 읽는다(`hbs_keymap.md` 9.1절).
   - 한 번의 주 스레드 차례에서 끝나므로 중간 상태는 어느 창의 키 처리에도 보이지 않는다. 남은 대기 키의 처리는 `hbs_keymap.md` 16절의 1이다.
3. **명령의 키 정책 표.** `hbs_keymap.md` 12.2절이 원문이다. 조립의 코드 표(이름은 KEY-G1)가 등록하는 모든 명령의 정책과 보이는 키(`shows_key_of`)를 갖고, 카탈로그의 명령 동작은 그 표에서 짓는다. 정책을 이름에서 추정하지 않는다. 시험: 그 표가 조립의 손 사본(`src/fixtures`)과 같고, `command_titles()`의 모든 명령과 셸의 명령 넷에 줄이 있고, 줄마다 등록된 명령이 있다. 새 명령을 등록하는 꾸러미는 이 표와 그 근거를 함께 더한다(계약 변경).
4. **새 명령 셋**(KEY-G1, KEY-G2. 모두 `자유`).

   | id | 제목 | 하는 일 | 쓸 수 없을 때 |
   |---|---|---|---|
   | `hbstudio.keymap.open` | `키: 키 편집기 열기` / `Keys: Open key editor` | 설정 창을 열거나 앞으로 내고 범주 「키보드」를 고른다. 기본 chord `Ctrl+K Ctrl+S` | 없다 |
   | `hbstudio.keymap.open_file` | `키: 키 파일 열기` / `Keys: Open key file` | 로밍 앱 폴더의 `keymap.toml`을 주 창에 문서로 연다 | 폴더를 모름: `설정 폴더를 알 수 없음`. 아직 읽지 않음: `찾는 중`. 파일이 없음: `키 파일 없음` / `no key file` [출발점] |
   | `hbstudio.keymap.reload` | `키: 키 파일 다시 읽기` / `Keys: Reload key file` | `Keymap::reload` | 폴더를 모름: `설정 폴더를 알 수 없음` |

   - 그 파일을 문서로 저장하면 조립이 `Keymap::reload`를 부른다(설정 파일과 같다, 49.5).
5. **키를 보이는 자리.** 메뉴의 오른쪽 칸(`assembly_menu.rs`의 `shortcut`, `edit`), 팔레트 줄의 키(`editor_key`와 `menu::shortcut`으로 짓던 `Command::key`), Help의 키 목록(`assembly_menu_help.rs`)은 상수 표를 읽지 않고 유효 표를 읽는다(`hbs_keymap.md` 9.3절). Help의 키 목록은 지금의 유효 표 전체이고 줄마다 출처(`ux.md` 3절의 `키의 출처`)가 붙는다. 머리에 [키 편집기 열기]가 있다. `벤치: 안전 상태로`의 줄은 잠긴 키를 보인다.
6. **AI 조작.** 키 파일이나 키 편집기를 바꾸는 조작 도구는 없다(ADR 0065). 계약 59의 동작 표는 그대로다.
7. **키 편집기**(KEY-G2, 별도 검토: 안전 렌즈. **KEY-G2가 구현했다**: `assembly_keys.rs`의 `push_keys`, `write_keys`, `show_key_editor`와 `assembly_window.rs`의 설정 창 사건. 아래 「꾸러미 KEY-G2」). 설정 창의 사건을 받아 `Keymap`의 쓰기를 부르고, 녹화 창을 **설정 창의** 대화 상자 층에 띄운다. 그동안 포커스 경로에 설정 창의 문맥 `HbsSettings`가 있어 잠긴 묶음(`Settings`)이 돈다. 녹화가 앱의 묶음을 막는 길(`App::intercept_keystrokes`)은 잠긴 키를 막지 않고 녹화하지 않는다([hbs_view_settings.md](hbs_view_settings.md)의 KEY-C 절). [모두 기본값으로]는 셸의 물음(기본 답 `취소`)을 거친다. [키 파일 열기]는 4의 `hbstudio.keymap.open_file`과 같다.
8. **시험**(창 없는 앱 시험. ACC-7.19, ACC-7.20). 시험은 실제 로밍 폴더를 쓰지 않는다(폴더는 입력으로 준다).
   - KEY-G1: 키 파일이 없을 때 등록된 묶음이 지금의 묶음과 새 chord와 같다(지금의 키 시험이 그대로 통과한다). `bind`·`unbind` 행, 깨진 파일(바이트가 그대로).
   - KEY-G1, 적용의 거절: 시험이 넣은 짓지 못하는 id, `passing`에서 잠긴 키를 뺀 입력(키트의 보호가 그 키를 `NoAction`으로 가림), 깊은 문맥에 그 키를 쓴 시험 묶음. 셋 다 거절되고 앞의 묶음이 그대로 돌며, 키 편집기와 키 표시는 앞의 표를 보인다. 처음 적용의 실패는 `StartError::Keymap`이고, 다시 등록의 실패는 앱의 끝(사건)이다.
   - KEY-G1, 잠긴 키의 네 경우: `fixtures/s12/keymap/`의 모든 사용자 파일(거절되는 것 포함)에서 (가) chord 대기 중(접두부에 묶음이 없을 때와 있을 때: 있으면 접두부의 명령이 한 번, 그 뒤 안전 동작이 한 번), (나) 조합 중의 글 칸, (다) 모달이 떠 있을 때, (라) 설정 창에서 `ctrl-shift-f12`가 안전 동작을 정확히 한 번 돌린다. 경우마다 따로 시험하여 그 경우가 깨지면 그 시험이 실패한다.
   - KEY-G2, 잠긴 키의 다섯째 경우: (마) 녹화 창이 떠 있는 동안 `ctrl-shift-f12`가 녹화되지 않고 안전 동작을 정확히 한 번 돌린다. 녹화가 그 키를 삼키면 실패한다.
   - KEY-G1, 9의 벤치 다시 실행의 확인(`hbs_view_run.md`의 「계약 변경 KEY-C」의 5).
9. **벤치 다시 실행의 확인**(KEY-G1, 판정 J133, ADR 0065의 결정 3). 대상이 벤치인 마지막 실행 다시는 키, 단추, 팔레트 어느 길이든 시작 요청 앞에서 셸의 대화 상자 층에 벤치 다시 실행 확인을 연다. 조립은 실행 패널의 사건을 받아 창을 띄우고 답을 패널에 돌려준다. 창의 글과 규칙은 [hbs_view_run.md](hbs_view_run.md)의 「계약 변경 KEY-C」와 `ux.md` 7.1절의 「벤치 다시 실행의 확인」이다. 시뮬레이션의 다시 실행은 그대로다.

## 꾸러미 KEY-G2: 키 편집기의 조립 (계약 변경 KEY-C 7)

- **입력.** 조립은 설정 창을 열 때, 키 파일의 사건(`KeymapEvent::Changed`)마다, 적용에 성공하거나 거절될 때마다 열린 설정 창의 뷰에 `KeyEditorInput`(등록된 표, 카탈로그, 제목, `Keymap`의 스냅샷, 마지막 거절의 원인 두 언어)을 준다(`push_keys`). 거절된 표는 입력의 표가 아니다: 입력의 표는 언제나 등록된 표다.
- **사건.** `KeysWrite(edits)`는 `Keymap::write`를 부르고, 곧바로 거절되면 알림(`Warning`, `저장하지 못함: {원인}`, `hbs_view_settings::write_error_in`)이다. 쓰기가 끝나면 키 파일의 사건이 적용 함수를 부르고(2), 편집기는 그 결과를 받는다. `KeyFileOpenRequested`는 `키: 키 파일 열기`와 같다. `KeysReloadRequested`는 `Keymap::reload`다.
- **여는 길.** `키: 키 편집기 열기`(팔레트, `Ctrl+K Ctrl+S`, Help 키 목록의 둘째 답)는 키 파일을 다시 읽고, 설정 창을 열거나 앞으로 내고, 뷰의 `show_keys`로 범주 「키보드」를 고른다.
- **[모두 기본값으로]의 물음**은 설정 창의 대화 상자 층에 뜨는 키트의 모달 상자다(`hbs_view_settings.md`의 「꾸러미 KEY-G2」 9): 7의 「셸의 물음(기본 답 취소)」을 단추를 누른 창에서 같은 부품과 같은 기본 답으로 읽었다. 주 창의 셸 물음으로 띄우면 사람이 보지 않는 창에 물음이 뜬다.
- **키 글자의 자리(J153).** 실행 패널의 [정지]와 [마지막 실행 다시]가 상수로 박던 `Shift+F5`, `Ctrl+Shift+F5`는 등록된 표의 보이는 키(`EffectiveTable::shown_key`, `Shell`)를 `RunPanel::set_shown_keys`로 받는다(`show_keys`가 셸에 표를 줄 때 함께). 키가 없으면 이름만 보인다. 찾아본 다른 자리: 벤치 패널의 [안전 상태로]와 내보내기 창의 안내에 있는 `Ctrl+Shift+F12`는 잠긴 묶음이라 어떤 표에서도 같으므로 그대로 두었다.
- **옮긴 것.** `key_file_problem_in`과 `source_word`는 `hbs_view_settings`로 옮겼고 이 크레이트는 그것을 다시 내보낸다.
- **시험**(`tests/key_g2`). `the_locked_key_runs_once_while_a_key_is_recorded`(ACC-7.20 (마): fixture의 키 파일 열여섯마다 녹화 칸과 [받기]에서 `ctrl-shift-f12`가 안전 동작을 한 번씩 돌리고 녹화되지 않으며 쓰지 않음, 포커스 경로의 `HbsSettings`. 고칠 수 없는 파일에서는 녹화 창이 열리지 않고 배너가 까닭을 보임), `a_recorded_key_is_written_registered_and_runs`(손 바이트, 등록, 사용자 행, 주 창에서 한 번 돎), `reset_all_asks_and_then_removes_every_row`, `a_key_file_changed_on_disk_is_not_written`, `the_ways_in_open_the_key_editor`, `the_run_panel_buttons_show_the_registered_keys`(J153). 범주가 셋이 되어 `stage3/edits.rs`의 Tab 수를 하나 늘렸다.

## 꾸러미 CSVD-G: CSV 초안 가져오기 (ADR 0056)

- **가져오기의 물음.** 「테스트 파일 가져오기」에서 CSV 파일을 고르면 확인 창 `hbstudio.test.import-choice`가 묻는다: 제목 `Import test file` / `테스트 파일 가져오기`, 본문 `Import the whole CSV, or a draft that keeps each row that does not convert as an unconverted line. A draft does not run while it has one.` / `CSV 전체를 가져오거나, 바뀌지 않는 행을 변환 안 된 줄로 남기는 초안으로 가져온다. 초안은 그 줄이 있는 동안 돌지 않는다.`, 단추 [취소] [가져오기] [초안으로 가져오기](`Cancel`, `Import`, `Import as draft`). [가져오기]는 앞과 같은 엄격한 가져오기, [초안으로 가져오기]는 `scenario_file::read_draft`다. 둘 다 이어서 새 경로 창을 열고 새 파일로만 쓴다(있는 파일은 쓰지 않는다). 취소는 아무것도 하지 않는다. `.hbt`를 고르면 묻지 않는다. CSV 보기의 토글과 AI의 `import_test`는 그대로다(초안을 쓰지 않는다).
- **원본은 한 번 읽는다.** 가져오기는 `scenario_file::import`로 원본을 한 번 읽어 쓴다. CSV가 시간 열을 `Timeout`으로 썼으면(ADR 0066) 쓴 뒤 경고 알림 `<CSV 파일> · header Timeout read as WindowTime` / `<CSV 파일> · 머리 Timeout을 WindowTime으로 읽음`이 온다(`hbs convert`의 줄과 같다). 엄격한 가져오기와 초안 둘 다다.
- **초안의 알림.** 쓴 뒤 경고 알림 하나가 초안이 만든 것을 말한다: `scenario_file::draft_summary`(`Draft (<m> unconverted lines) · <새 파일> · rows converted <n> · <이유> <수>, …`). 그리고 새 파일을 탭으로 연다.
- **탭의 표시.** 문서의 게시된 분석에 `unconverted` 줄이 `n`개 있으면 그 탭의 제목 뒤에 `Draft (<n> unconverted lines)` / `초안(변환 안 된 줄 <n>)`이 선다(`Shell::set_tab_mark`). 분석이 게시될 때마다, 탭이 열릴 때, 창의 언어가 바뀔 때 다시 짓는다. 줄이 없어지면 사라진다.
- **`편집기: 이 줄 다시 변환`** (`hbstudio.editor.convert_line_again`, `Editor: Convert this line again`). 활성 탭의 원문 뷰가 캐럿 줄을 다시 변환한다(`SourceView::convert_line_again`, [hbs_view_source.md](hbs_view_source.md)의 「CSV 초안의 화면」). 가용성은 `편집기: 문서 정리`와 같다(`.hbt` 탭만). 키 정책은 `Free`이고 키가 없다. 빠른 수정(`편집기: 빠른 수정`, Ctrl+.)의 메뉴에도 같은 일이 「이 줄 다시 변환」으로 있다.
- **실행.** 초안은 `RunInputsReason::Draft`로 어떤 대상에도 돌지 않는다([hbs_view_run.md](hbs_view_run.md)의 「CSV 초안의 실행」).
- 시험: `tests/csvd_g/mod.rs`의 `a_csv_that_converts_imports_as_a_draft_with_the_strict_bytes`(엄격 바이트, `Timeout` 머리의 알림, `.hbt`는 묻지 않음, 취소), `a_draft_is_marked_shown_refused_to_run_and_converted_again`. 엄격한 가져오기의 시험(`test_formats`)은 물음에 [가져오기]로 답한다.


## 꾸러미 PKG-HINT-G: 팩 관리자에 사용자 팩 자리를 넘김

팩 관리자를 지을 때(`assembly_register.rs`의 팩 관리자 패널) 입력의 사용자 팩 자리(`AppInputs::with_pack_places`의 `PackPlaceInputs::user`)를 `PacksPanel::set_user_pack_place`로 넘긴다. 관리자는 두 자리 밖의 폴더를 [허용]할 수 없을 때 그 자리의 `<id>\<판>`을 다음 할 일로 적는다(`hbs_view_packs.md`의 「꾸러미 PKG-HINT-G」). `Models::user_packs()`가 그 자리이고, 입력이 팩 자리나 사용자 자리를 주지 않으면 `None`이다. `main.rs`는 그대로다(known-folder 호출이 성공한 때만 사용자 자리를 준다). 시험: `tests/run/stage_five.rs`의 `pack_modal_cancel_escape_and_stale_approval_send_only_the_current_confirmed_grant` 앞머리(관리자가 쥔 자리가 시험 입력의 `user-packs`다).

## 꾸러미 UXR-VIS: 처음 화면, 환영의 키, 탐색의 빈 상태

원천은 조율 가지 `packages/UXR/A-layout.md`의 L4, L11, L12, L28과 소유자의 답 4(2026-12-06)다.

- **처음 화면(L12).** 저장한 배치가 없으면 왼쪽(프로젝트)만 열리고 오른쪽, 아래, 보조는 닫힌다. 활성 패널(명령, 실행·디버그)과 처음 크기는 그대로 기억되어 상태 표시줄의 아이콘이나 명령으로 열면 그 패널이다. 실행이 시작되면 아래가 실행·디버그로 열린다(앞의 동작 그대로). 저장한 배치는 그대로 되살린다. DUT·벤치·대상의 상태는 상태 표시줄에 남는다. 시험: `tests/start/launch.rs`의 `a_first_window_opens_the_left_only_and_a_saved_layout_comes_back_whole`, `tests/fx_newprj/mod.rs`의 실행 전후 아래 영역.
- **환영의 키(L28).** 조립은 키 표를 셸에 줄 때(`show_keys`) 환영 행의 키도 준다: 폴더 열기, 새 프로젝트, 내 벤치 설정의 명령이 유효 표(사용자 키 파일을 반영)에서 갖는 키이고, 예제 열기는 명령이 없어 빈다. 시험: `tests/key_g1/welcome.rs`.
- **탐색의 빈 상태(L4).** `ExplorerEvent::OpenFolderRequested`를 받으면 파일 메뉴의 폴더 열기와 같은 폴더 고르기를 연다.
- **실행 패널의 더 보기(L11).** 실행 패널은 디버그 메뉴의 명령을 더 보기에 들이고(`header_menu`), 머리의 정지와 마지막 실행 다시를 더 보기 항목으로도 둔다. 머리가 좁아 숨긴 동작이 거기에 있다. 두 항목은 머리 단추와 같은 가용성이고, 쓸 수 없는 동안 단추와 같은 글(`hbs_view_run::action_reason`)로 꺼져 있다(수정 회차 1). 패널 더 보기의 꺼진 항목은 모두 제목 메뉴의 꼴 `쓸 수 없음(이유)`로 이유를 보인다. 시험: `tests/lang/commands.rs`의 `the_run_more_menu_gives_stop_and_rerun_the_buttons_reasons`.
- **리터럴 검사.** `lib.rs`의 단위 시험 `dimension_literals`. 설정 창의 첫 크기는 이름 붙은 상수 `SETTINGS_WINDOW_SIZE`다.

## 꾸러미 UXR-FLOW: 알림 목록, 이유의 다음 동작, 기다림의 신호, 작업 표시줄 깜박임, 첫 걸음

리뷰 UXR의 P2, P3, P6(U3, U4, U5, U11, U28, U29, G13, G14), ADR 0070 A.3, 판정 UXR-W의 3과 8.

- **알림 목록**(`notice_list.rs`, `NoticeList`, 대화 상자 id `NOTICE_LIST_DIALOG` = `hbstudio.notices`). 메시지 항목의 누름과 팔레트 명령 `보기: 알림 목록` / `View: Notices`(`hbstudio.view.notices`)가 연다. 다른 겹침이 떠 있으면 셸의 거절이 알림이다. 연 때의 기록 전부를 새것부터 보인다(`NoticeList::rows`, `notices`). 머리 줄은 `알림 {n}건 · 기록 상한 {NOTICES_MAX}건`에 버린 것이 있으면 ` · 버린 알림 {d}건`이다(`head_in`). 여러 줄인 알림은 줄마다 한 행이고, 첫 행에 수준의 아이콘, [복사](`copy`: 알림의 전체 글, 모든 줄), 다음 동작이 있으면 그 단추(`act`)가 있다. 행은 높이가 고정이고 가상 목록이다. 열면 모든 알림이 본 것이 된다. [닫기]와 Escape가 닫는다. 다음 동작의 단추는 목록을 닫고 그 동작을 한다. 행은 열 때와 화면 언어가 바뀔 때 짓는다: 두 언어로 지은 알림은 열린 동안 언어가 바뀌어도 새 언어의 행이 되고(`Notice::text_in`), [복사]도 그 언어의 글이다(UXR-L2, 리뷰 I9).
- **다음 동작**(`next_action.rs`, `NextAction`). 사람이 고쳐서 풀 수 있는 이유에서 고치는 자리로 가는 한 걸음이다: `PickDutProfile`(상태 표시줄의 DUT 프로필 찾기), `PickBenchFile`(상태 표시줄의 벤치 파일 찾기, 꾸러미 UXR-T2), `Setting(SettingKey)`(설정 창의 그 항목: 범주를 고르고 찾기 칸에 항목 이름, `hbs_view_settings::SettingsView::show_item`), `OpenFile(path)`(그 파일의 탭), `ShowBenchPanel`(벤치 패널). 앱은 값을 고르거나 허용하거나 답하지 않는다. `Notice::with_action`이 알림에 붙이고 `Assembly::next_action`이 한다. 붙인 자리는 보고 UXR-FLOW의 표다.
  - DUT 프로필과 벤치 파일의 고르기는 그 명령(`COMMAND_PICK_DUT`, `COMMAND_PICK_BENCH`)을 거친다: 지금 고를 수 없으면(열린 폴더 없음, 실행 중) 그 이유를 알린다. 앞에는 말없이 아무 일도 없었다(꾸러미 UXR-T2).
  - 키만이 아니라 메뉴에서 거부된 명령의 알림(`run_menu`)에도 그 이유의 다음 동작이 붙는다(직행 시작의 이유와 `벤치: 장비 더하기…`의 이유, 꾸러미 UXR-T2).
  - 사전 점검과 연결이 저장 안 된 벤치·DUT 프로필 때문에 끝나면 알림은 `저장 안 됨 · {파일 이름들}` / `Unsaved · {names}`이고(전에는 `저장 안 됨 · 벤치 또는 DUT 프로필`) 다음 동작은 첫 파일의 탭이다. 그 조작을 기다리는 AI 조작도 같은 글로 끝난다.
  - 문제 패널의 `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)` 행의 Enter(`hbs_view_problems::ProblemsEvent::PickDutProfile`)가 DUT 프로필 찾기를 연다.
  - 대화 패널의 에이전트 경로 이유(비었음, 파일이 없음, 파일이 아님)와 `AI 조작 · 승인 없이 진행(설정 11)` 줄의 [설정 열기](`ConversationAction::OpenSetting`, `OpenApprovalSetting`)가 그 설정 항목을 연다. 이유의 설정은 `HostMessage::setting`이다.
- **기다림과 시간의 신호**(상태 항목 `STATUS_SIGNALS` = `hbstudio.status.signals`, 세 항목 뒤에 등록되고 `STATUS_ITEMS`에 들지 않는다). 줄은 셋까지다. 각 줄의 누름이 그 패널을 보이고 포커스한다. 신호는 답하지 않는다: 무장 유지, 정지 유지, 답은 그 패널의 단추를 사람이 누른다(ADR 0065).
  - `StatusKind::IdleLimit`: 벤치 패널의 유휴 한계 줄 그대로(`BenchPanel::countdown`). 남은 시간은 패널이 엔진의 시계 표본으로 세는 것과 같다(`BenchPanel::idle_left`). 남은 시간이 `IDLE_LIMIT_WARNING`(60초) 아래로 내려오면 그 줄이 알림 하나가 되고 다음 동작은 벤치 패널이다. 알림은 그때의 카운트다운 값(`IdleCountdown`)에서 두 언어로 지어 언어가 바뀌면 새 언어로 보인다(UXR-L2, 리뷰 I9. 전에는 그때 언어의 글로 남았다). 신호 줄도 언어가 바뀌면 다시 짓는다. 같은 카운트다운에서 다시 알리지 않고, 무장 유지로 다시 늘면 다시 알릴 수 있다.
  - `StatusKind::PauseLimit`: 실행 패널의 디버그 띠의 `벤치 일시 정지 중 · 장비 전원 공급 중`과 일시 정지 한계의 줄을 ` · `로 이은 것(`DebugFrame::bench_power`, `remaining`). 누르면 실행·디버그 패널이다.
  - `StatusKind::Waiting`: `사람의 답을 기다림 · {n}건` / `Awaiting operator answer · {n}`(`waiting_text_in`). 툴팁에 기다림마다 한 줄(`waits_in`): 실행의 물음(그 머리, 실행 패널), AI 조작 카드의 `허용 기다림`·`무장 확인 기다림`·`벤치 실행 확인 기다림`·`실행 전 확인 기다림`·`마법사 기다림`(`조작 {n} · {상태}`, 대화 패널), 에이전트의 권한 카드(`권한 요청 · {제목}`, 대화 패널). 누르면 첫 기다림의 패널이다.
- **작업 표시줄 깜박임**(`app_window::flash_taskbar`, Windows의 `FlashWindowEx`, `FLASHW_TRAY | FLASHW_TIMERNOFG`). 주 창이 활성이 아닐 때만 묻는다. 때는 둘이다: 앱이 끝나기 전부터 본 실행이 끝났을 때, 그리고 기다림의 수가 오를 때(위 `waits_in`의 모든 기다림). 창이 활성이 되면 Windows가 멈춘다. 소리, 설정, 시스템 토스트는 없다. Win32 핸들이 없는 창(gpui의 시험 플랫폼)은 건드리지 않는다. 시험은 부르는 자리를 센다(`Assembly::taskbar_flashes`).
- **첫 걸음.** 환영 쪽의 `화면 언어` 줄(`hbs_view_welcome::WelcomeLanguage`)이 설정 10을 사람이 고른 값으로 쓰고 창은 곧 그 언어다. 기본 영어는 그대로이고 OS 언어를 읽지 않는다. 예제를 열면(`open_example_project`) 환영 쪽에 안내(`WelcomeView::set_guide`)가 선다. 예제의 탭은 앞에 남는다: `실행: 실행 시작`이 예제를 돌리는 길이 그대로다. 걸음 [실행…]은 예제의 탭으로 실행 설정을 열고, [디버그…]는 같은 창을 디버그를 켜고 연다(`RunSettingsView::set_debug`). 사람이 [시작]을 누르기 전에는 아무것도 돌지 않는다. [결과 보기]는 결과 패널이다. [안내 닫기]가 안내를 거둔다.
- **설명서**(`도움말: 설명서` / `Help: Manual`, `hbstudio.help.manual`, 도움말 메뉴의 첫 행). 앱 폴더(엔진의 폴더)의 `manual\README.md`를 문서 탭으로 연다. 시작할 때 한 번 찾는다. 없으면 `쓸 수 없음(앱 폴더에 설명서 없음)` / `Unavailable (no manual in the app folder)`, 엔진 자리를 모르면 `쓸 수 없음(앱 폴더를 모름)` / `Unavailable (app folder unknown)`이다. 다른 자리(소스 트리의 `docs\manual`)를 대신 열지 않는다.
- **키 정책.** 새 명령 둘(`hbstudio.view.notices`, `hbstudio.help.manual`)은 `자유`이고 기본 키가 없다(`COMMAND_KEY_POLICIES`). `hbs_keymap.md` 12.2의 표에는 아직 없다(보고 UXR-FLOW의 「리드에게 요청」).
- 시험: `tests/flow/`(`notices.rs`, `actions.rs`, `signals.rs`, `welcome.rs`), `tests/start/status.rs`의 `pressing_the_message_item_opens_the_notice_list_and_marks_all_seen`.

## 꾸러미 UXR-L2: 언어 전환 뒤 남는 알림 없음(리뷰 I9, ACC-7.25)

- 조립이 지은 알림은 두 언어로 짓는다(`translated_notice`): 앱 폴더의 문제, UI 상태 읽기·쓰기 실패, 탭이 닫힌 뒤의 저장 실패, 다시 읽기 거절, 선택 확인 창을 열지 못함, 에이전트 출력이 끝남과 그 오류, 벤치 닫기의 안전한 끝을 확인하지 못한 이유. 마지막은 조립이 벤치 닫기를 끝낼 때(`finish_bench_close`, 이유는 `[영어, 한국어]`) 셸이 그 닫기를 `SafetyUnconfirmed`로 끝냈으면 알림을 낸다. 셸의 `CloseCancelled { SafetyUnconfirmed }` 사건은 알림을 다시 내지 않는다.
- 탐색의 `ExplorerEvent::FilterRejected`와 개요의 `OutlineEvent::Refused`는 키트의 거절 값(`InputError`, `TreeError`)을 싣고, 조립이 알림의 글을 두 언어로 짓는다.
- 한 글로 남은 알림: 키트가 그리지 못한 글(`RenderFailed`, 셸·탐색·원문 뷰·대화가 넘김)과 시스템 경로 창의 오류 글(운영체제의 글)이다.
- 시험: `tests/lang/switch.rs`.

## 꾸러미 UXR-L2: 문체, 수, 크기, 열기 창의 글, 키 등록 실패의 글

- **열기 창(ADR 0070 B.5, `ux.md` 13.2).** 조립의 열기 창 넷(폴더 열기와 파일 열기 `system_open_path`, 실행 설정의 이미지 파일 `image_file`, 테스트 파일 가져오기, 환영의 폴더 창)은 `hbs_ui::path_window::open_one(창 언어, PathChoice)`로 짓는다. 확인 단추의 글은 `폴더 선택` / `Select folder`, `파일 선택` / `Select file`이다. 전에는 셋이 글 없이(`prompt: None`, 운영체제의 단추 글), 환영의 셋은 문장(`새 예제 프로젝트를 만들 폴더 선택`, `새 프로젝트를 만들 폴더 선택`, `벤치 설정 파일을 만들 폴더 선택`), 가져오기는 `테스트 파일 가져오기`였다. 시험: `tests/lang/windows.rs`의 `the_welcome_folder_windows_ask_in_the_window_language`(환영의 둘과 폴더 열기, 두 언어), `hbs_cli`의 `every_open_window_is_made_by_the_kit`.
- **키 등록 실패의 글(리뷰 I8).** `KeysRefused::Kit`은 키트의 `KeymapReplaceError`를 들고 `text_in(lang)`이 그 짝의 창 언어 글을 쓴다(실행 중 키 파일 적용의 거절 알림 `키를 적용하지 못함: {원인}`). 창과 설정 앞의 시작 오류 `StartError::Keymap`(첫 등록과 키 표의 결함: `not an action id: …`, `not a key context: …`, 셸 표의 `the shell's table holds no action id: …`, 카탈로그 결함의 `Debug` 글)과 실행 중 등록을 잃고 앱이 끝날 때의 글(`KeysLost`, 표준 오류)은 영어 반쪽이다(`ux.md` 13.2: 설정을 읽기 전, 창이 없는 자리).
- **문체와 조사(`ux.md` 13.3).** 디스크에서 바뀐 파일의 물음은 제목 `디스크의 파일이 바뀜`, 글 `'{title}' 파일이 다른 프로그램에서 바뀌었다.`, 덧붙임 `다시 읽으면 지금 편집은 이 문서를 닫기 전까지 되돌리기로 되찾을 수 있다. 덮어쓰면 디스크의 변경이 사라진다.`이다(49.14의 `CHANGED_ON_DISK_*`, `changed_on_disk_message_in`). 화면 상태 파일을 받지 않음은 `화면 상태 파일을 쓰지 않음: {까닭}: 옮긴 자리 {새 경로}`다. 남은 제안과 다시 만들 사본의 본문, 벤치가 연결된 동안의 새 테스트 거절(`…새 문서는 먼저 물음`), 경로 창 경고, 통전 가능성 남은 채널, 배선 변경, 가져오기의 물음, AI 조작 카드의 `조작 카드 {n}: 이 답을 기다리지 않음`도 평서체와 명사형이다.
- **영어의 수.** 남은 제안 `Proposed parts not accepted yet: {n}. …`, 다시 만들 사본 `… discards the proposed parts not yet reviewed ({n}). …`, 여러 파일 `{n} file`/`files` 같은 글은 1에서 단수다(`hbs_ui::english_noun`).

## 꾸러미 UXR-L3: 알림의 시스템의 글에 운영체제 표지

[`ux.md`](../spec/ux.md) 1절의 「시스템의 글은 원문이다」와 13.1절의 원문 표지를 49.14의 문구 함수에 넣었다(판정 UXR-W의 「UXR-L2」 2).

- **원인의 글.** 49.14의 표에서 `io_text_in`이라 적은 자리는 이제 `system_text_in`(`hbs_workspace::document_words`)이다: 시스템의 글이 운영체제 표지 뒤에 선다, `운영체제 원문: {글}` / `OS raw text: {text}`. `시스템 오류 {code}`와 `시스템의 글 없음`은 제품의 낱말이라 표지가 없다. 닿는 글: 열기·다시 읽기의 원인(`open_error_text_in`), 만들기(`create_failed_text_in`), 저장의 걸음과 남은 임시 파일(`save_error_text_in`, `closed_save_failed_text_in`, `save_cause_text_in`), 폴더를 열지 못함(`folder_failed_text_in`), 화면 상태를 읽지·저장하지 못함과 그 둘째 원인, 앱 폴더의 둘째 원인(`{폴더}: 운영체제 원문: {글}`), 창의 문서 실패(`assembly_window.rs`).
- **공개 표면.** `hbstudio::io_text_in`(작업공간의 다시 내보내기)은 없어지고 `system_text_in`이 그 자리다. `open_error_text_in`과 `save_cause_text_in`은 이제 이 크레이트의 함수로 표지 붙은 꼴을 준다(`hbs_workspace::document_words::open_error_text_with(…, system_text_in)`, `save_cause_system_text_in`). 같은 이름의 작업공간 함수는 표지 없는 꼴이고 다른 꾸러미의 뷰가 아직 쓴다(`hbs_workspace.md`의 「UXR-L3」).
- **AI 조작의 경로 확인.** `assembly_operate_paths.rs`의 `경로를 확인하지 못함 {경로}: {까닭}`의 시스템의 글도 표지 뒤다(`운영체제 원문: {글}` / `OS raw text: {text}`).
- 시험: `tests/surface/text.rs`의 `io_text_is_the_message_else_the_code_else_no_system_text`, `src/assembly_operate_paths.rs`의 `a_failure_names_the_argument_and_the_systems_text`. 앱 시험의 기대 글은 `tests/support`의 `io_text`(이제 `system_text_in`)로 짓는다.

## 꾸러미 UXR-RUN: 실행 입구와 F5, 키 표, 끝난 뒤의 결과 (계약 변경 UXR-C2, ADR 0071의 묶음 A·D)

- **새 명령 셋**(`assembly_direct.rs`): `디버그: 디버그 시작`(`hbstudio.debug.start`), `실행: 디버그 없이 실행`(`hbstudio.run.start_without_debugging`), `디버그: 계획 재생`(`hbstudio.debug.plan_replay`). 팔레트에서 단계 5의 명령 뒤에 온다. 메뉴 Run의 첫 항목이 `디버그 없이 실행`, 메뉴 Debug의 첫 두 항목이 `디버그 시작`과 `계획 재생`이다(그 뒤 구분선).
- **직행 시작의 판단**(`direct::judge`, 키·팔레트·메뉴·실행 패널 머리의 [실행]·[디버그]가 하나): 실행 패널의 시작 판단(`다른 실행이 진행 중임`, 엔진, 열린 세션) → 활성 탭이 `.hbt` 테스트 파일인가(`쓸 수 없음(테스트 파일이 아님)`) → 상태 표시줄의 DUT 프로필(`쓸 수 없음(DUT 프로필을 고르지 않음)`, 다음 동작 DUT 프로필 고르기) → 대상(`쓸 수 없음(대상을 고르지 않음)`, 다음 동작 대상 고르기, 새 `NextAction::PickTarget`). 아무것도 고르지 않는다(PRD-6: 하나뿐인 프로필도). 판단을 지나면: 대상이 벤치이거나 그 문서가 저장 안 됨이거나 실행 입력이 `저장 안 됨`이면 그 탭의 실행 설정 창을 연다(디버그 선택은 입구의 것, 벤치는 상태 표시줄의 대상 그대로, 시작은 사람의 [시작]이나 [저장하고 실행]). 그 밖에는 `RunPanel::start_direct`다. 탐색 트리의 고른 테스트 행을 범위로 쓰는 것은 이 꾸러미에 없다(`hbs_view_explorer`가 고른 행을 내놓지 않는다; 묶음 B).
- **직행 시작은 벤치 요청이 되지 않는다**(수정 회차 2, 주도 세션의 규칙). 직행 시작이 준비하는 동안 대상, 벤치 연결, 무장, DUT 프로필, 실행 입력이 바뀌면 시작 요청 없이 끝나고 실행 패널이 그 까닭을 알린다(`hbs_view_run.md`의 「꾸러미 UXR-RUN」). 벤치 실행은 실행 설정 창의 [시작]과 무장·확인의 길로만 시작한다. 직행 시작의 실행 전 확인은 실행 패널에 뜨고, 결과가 패널을 앞으로 낸다(`RevealReview`).
- **F5의 길.** 등록이 `Registry::add_key_route(hbs_shell::DEBUG_START_OR_CONTINUE, …)`로 F5의 길을 준다(`stage5::start_or_continue`): 걸을 것(진행 중인 실행, 결과 패널 포커스의 기록, 패널의 계획 재생)이 있으면 `디버그: 계속`, 없으면 `디버그: 디버그 시작`. 디버그 키의 걷기(`Walker`)에 "새 계획 재생"은 없다. AI 조작 `replay_plan`의 판단은 `디버그: 계획 재생`의 가용성이다.
- **키 정책 표**(`COMMAND_KEY_POLICIES`, 133줄)는 `hbs_keymap.md` 12.2와 12.5다. 새 기본 묶음(`WAVE2_DEFAULTS`, 23줄)은 카탈로그의 기본 묶음 끝에 `Shell` 문맥으로 더해지고, `f5`는 셸의 표가 F5의 동작에 준다. 12.5의 명령 가운데 묶음 B·C·E의 스물(`fixtures::keys::NOT_YET_REGISTERED`)은 카탈로그에 선언되고 키가 등록되지만 그 꾸러미가 명령을 등록하기 전에는 팔레트에 줄이 없고 키는 아무 일도 하지 않는다(등록되지 않은 명령의 키, `hbs_shell.md` 55.3). Help의 키 목록은 그 줄의 제목 대신 id를 보인다.
- **실행 패널의 더 보기**(수정 회차 1). 머리의 [실행]·[디버그]가 좁은 머리에서 먼저 숨으므로 더 보기에 `디버그 없이 실행`(`more_commands`)과 `디버그 시작`(메뉴 Debug에서 나눠 받은 줄)이 있고, 둘 다 셸의 판단으로 같은 이유에 꺼진다.
- **키의 알림.** `ShellNotice::KeyRefused`는 경고 알림 `{명령의 제목}: 쓸 수 없음({이유})`이고, 직행 시작의 이유나 `벤치: 장비 더하기…`의 이유(꾸러미 UXR-T2)이면 다음 동작이 붙는다. 같은 글의 알림이 아직 보지 않은 채 가장 새것이면 다시 쌓지 않는다(`NoticeLog::push_unless_newest`, 키의 알림에만. 안전 상태로 같은 다른 알림은 누를 때마다 쌓인다).
- **실행이 끝난 뒤.** 지켜본 실행이 깨끗하지 않게 끝나면(`hbs_view_run::ended_unclean`, 프로필 여럿이면 마지막 실행이 끝난 뒤에 그 가운데 하나라도) 결과 패널을 그 영역의 앞으로 낸다(닫혀 있으면 연다, 포커스는 그대로: `bring_results_forward`). 깨끗한 끝에는 패널을 바꾸지 않는다. `결과: 다음 실패`·`결과: 이전 실패`가 돌면 같은 방법으로 결과를 앞으로 낸다.

## 꾸러미 UXR-TEST: 테스트 중심 실행, 문맥 메뉴, 팔레트 (계약 변경 UXR-C2, ADR 0071의 묶음 B·F)

- **마지막 판정**(`assembly_marks.rs`). 이력, 프로젝트, 진행 중인 실행, 상태 표시줄의 선택이 바뀌면 배경에서 `test_marks`를 짓고 탐색에 준다. 테스트마다 `hbs_runs::last_records`의 기록: 판정 글 `· {단계 낱말}`, 저장된 바이트의 다이제스트(`ProjectSnapshot::saved_digest`)와 기록의 다이제스트가 다르면 `· 낡음`, 견주지 못하면 `· 쓸 수 없음(이유)`. 끝나지 않은 기록은 `기록 미완`, 그 테스트를 고른 진행 중인 실행은 `실행 중`, 기록이 없으면 `기록 없음`. DUT 프로필·대상이 없거나 이력을 읽지 않았거나 읽지 못했으면 모든 행이 그 이유다. 툴팁: 판정, 단계, DUT, 시작 시각(`YYYY-MM-DD hh:mm:ss UTC`), 신선도, `기록`.
- **직행 시작의 범위**(`assembly_direct.rs`). 포커스가 탐색에 있고 테스트 행이나 테스트 파일 행이 골라져 있으면 그 행, 아니면 활성 `.hbt` 탭. 행, 표지, 커서의 명령은 그 테스트 하나다. 벤치나 저장 안 된 입력은 `RunSettingsView::preset`으로 채운 실행 설정 창을 열 뿐이다. 행과 표지의 동작은 창이 한가할 때 돈다(사건 뒤로 미룸). 새 명령 `실행: 커서의 테스트 실행`, `디버그: 커서의 테스트 디버그`(기본 키 없음, 꺼지는 이유에 `커서가 테스트 안에 없음`). 메뉴 실행·디버그에 같은 항목이 있다.
- **결과로 가기.** 표지의 기록을 `ResultsView::reveal`로 고르고 결과 패널을 앞으로 내고 포커스를 준다. 기록이 없으면 알림 `결과로 가기: 쓸 수 없음(기록 없음)`.
- **실패한 것만 다시 실행**(`assembly_rerun_failed.rs`, `실행: 실패한 것만 다시 실행`, 기본 키 없음). 마지막 실행의 기록에서 실패·판정 불가·오류만, 지금 파일에 있는 것만(없는 수는 센다), 이름이 다른 테스트를 고르지 않을 때만. 시작 앞에 알림 `다시 돌릴 테스트 {n}개 · 실패 {a} · 판정 불가 {b} · 오류 {c}`와 들지 않은 수. 꺼지는 이유: 진행 중인 실행, `기록 없음`, `기록 미완`, `다시 돌릴 테스트 없음`, 프로필 여럿의 실행(이 판은 다시 돌리지 않음), 실행 묶음, 다른 테스트도 고르는 이름, [마지막 실행 다시]의 이유. 입구: 팔레트, 메뉴 실행, 결과 패널의 더 보기. 벤치는 [마지막 실행 다시]와 같은 벤치 다시 실행 확인(창의 선택 줄에 이름들).
- `fixtures::keys::NOT_YET_REGISTERED`에서 위 세 명령이 빠졌다(열일곱 남음: 묶음 C·E).
- 시험: `tests/uxr_test/mod.rs`, `assembly_marks.rs`·`assembly_rerun_failed.rs`의 단위 시험.
- **Help 키 목록.** 12.5절의 명령 가운데 뒤 꾸러미가 등록하는 열일곱(`DECLARED_LATER`, 묶음 C·E)은 id가 아니라 계약의 제목과 `· 아직 없음` / `· not available yet`으로 보인다. 그 키는 등록될 때까지 아무 일도 하지 않는다.
- **문맥 메뉴.** 탐색, 결과 이력, 문제, 팩 목록의 행에 메뉴가 있다(각 뷰의 계약 문서). 조립은 탐색의 동작만 받는다.
- 탐색의 뷰는 창이 열린 뒤에도 `WindowParts::explorer`에 남는다(직행 시작의 판단과 표지의 판단이 읽는다).

## 꾸러미 UXR-RUN2: 문서 묶음, 준비 중의 이유, 벤치 다시 실행 확인의 줄, 판정의 아이콘과 검증 수준, 표지의 툴팁 (계약 변경 UXR-C2, ADR 0071의 결정 2·4·7)

- **문서 묶음**(`ux.md` 1 「문서 묶음」, 4.8). 진단 수를 셸에 줄 때(`refresh_document_indicators`) 활성 탭의 원문 뷰가 있으면 그 뷰의 사실 뷰(`SourceView::status_facts`)를 `Shell::set_document_facts`로 함께 준다(없으면 `None`). 편집기 도구 줄은 경로와 범위, 보기 고르기, [실행]만이고, 검사 상태, 팩 상태, 중단점 알림, 계획 재생의 자리는 상태 표시줄의 진단 수 뒤에 선다. 시험: `tests/uxr_run/run2.rs`, `tests/fx_ui1b/chrome.rs`의 두 시험(새 배치로 고침).
- **준비 중의 이유.** 직행 시작, 실행 설정, 다시 실행, AI 조작의 시작이 준비되는 동안(진행 중인 실행 없음) 시작 입구, 팔레트의 시작 명령(`디버그: 디버그 시작`, `실행: 디버그 없이 실행`, `shell.run.start` 같은 것), AI 조작의 시작 응답은 `실행 시작을 준비하는 중` / `Preparing to start the run`이다(`hbs_view_run.md`의 「꾸러미 UXR-RUN2」). 손 기준 `fixtures/s10/control/unavailable.operate`의 장면은 사람의 실행이 도는 동안이라 `다른 실행이 진행 중임`이 그대로 맞다: 그 파일은 바꾸지 않았다. 준비 중의 응답은 `tests/aic_p/lines.txt`의 손 줄 `c-start-preparing`·`r-start-preparing`이고 시험은 `aic_p::runs::a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent`다.
- **벤치 다시 실행 확인의 줄.** `실행: 실패한 것만 다시 실행`이 말한 줄을 실행 패널에 넘기고(`rerun_failed(names, line)`), 벤치 다시 실행 확인 창(`confirm_bench_rerun`)이 그 줄과 다시 돌릴 테스트의 이름을 한 줄씩 보인다(`BenchRunSelection::Tests`, `BenchRunRequest::rerun_line`. 전에는 이름을 쉼표로 이은 `테스트 a, b`였다). 창의 [시작]과 무장·연결의 요건, 처음 포커스 [취소]는 그대로다.
- **판정의 아이콘과 검증 수준**(`assembly_marks.rs`, `ux.md` 3 「탐색의 테스트 행의 마지막 판정」). `낡음`인 판정은 아이콘 `Refresh`(색은 판정의 것), 저장된 바이트와 견주지 못한 판정은 `Warning`과 경고 토큰이다. 벤치 실행의 판정 툴팁 끝에 벤치 역할마다 `{역할} · {능력} · {검증 수준}`(`선언됨`, `자기 시뮬레이션과 일치`), 능력을 보고하지 않은 벤치 역할은 `{역할} · 검증 수준 알 수 없음`이 붙는다(`LastRecord::roles`). 시뮬레이션의 판정에는 없다.
- **표지의 툴팁.** 원문 뷰가 위젯에 준다(`hbs_view_source.md`의 「꾸러미 UXR-RUN2」): 조립의 표지 판단(`set_marker_judge`. 꾸러미 UXR-W3K부터 값 `set_marker_judgments`)의 이유가 그대로 툴팁의 이유다.

## 꾸러미 UXR-NAV: 탐색 (계약 변경 UXR-C2, ADR 0071의 결정 3·묶음 C, `ux.md` 4.9)

### 49.30 탐색의 명령과 「찾기」 패널

`assembly_nav.rs`. 명령 여덟을 등록한다(`hbs_keymap.md` 12.5, 키는 그 표대로): `찾기: 찾기 보기`, `편집기: 선언으로 가기`(`F12`), `편집기: 쓰는 곳 찾기`(`Shift+Alt+F12`), `프로젝트: 프로젝트에서 찾기`(`Ctrl+Shift+F`), `편집기: 줄로 가기`(`Ctrl+G`), `프로젝트: 테스트로 가기`(`Ctrl+T`), `보기: 뒤로`(`Alt+Left`), `보기: 앞으로`(`Alt+Right`). `fixtures::keys::NOT_YET_REGISTERED`와 Help 키 목록의 `DECLARED_LATER`에서 이 여덟이 빠졌다(아홉 남음: 묶음 E). Help의 그 줄은 `· 아직 없음` 없이 제목이다.

- **가용성.** 선언으로 가기와 쓰는 곳 찾기는 활성 탭이 `.hbt` 테스트 파일의 원문일 때(아니면 `열린 문서 탭 없음` / `이 탭에 해당 보기가 없음`), 분석이 없으면 팩의 이유다. 쓰는 곳 찾기, 프로젝트에서 찾기, 테스트로 가기는 폴더의 이유(`열린 폴더 없음`, `폴더를 훑는 중`, 읽지 못함)로도 꺼진다. 줄로 가기는 원문 보기가 있는 탭(`.hbt`, TOML)이다. 뒤로·앞으로는 갈 자리가 없으면 `돌아갈 자리 없음` / `앞으로 갈 자리 없음`이다. 캐럿 아래가 어떤 이름인지는 명령을 돌린 뒤 분석의 답이 말한다: 그 이유는 알림 `{제목}: 쓸 수 없음({이유})`이다.
- **선언으로 가기.** `Analysis::declaration`으로 묻고 답을 기다린다. 새 요청, 캐럿의 이동, 글의 바뀜은 앞의 답을 버린다. `Found`는 `Navigator::request_line`(그 파일을 열고 열린 문서에서 그 줄을 찾음). `Unknown`에 후보가 있으면 찾기 `hbstudio.finder.declared`(자리 문구 `알 수 없음 · {이름}`, 줄은 이름과 선언한 파일의 상대 경로, 선언의 차례, 검색어 비움)를 열고, 고른 이름의 선언 줄로 간다. 후보가 없으면 알림 `선언으로 가기: 알 수 없음 · {이름}`. `NeedsProfile`은 알림과 다음 동작 DUT 프로필 찾기. `NoDeclaration`은 `이 이름에는 가는 선언이 없음`, `Missing`은 `선언한 파일을 모름` / `DUT 프로필의 파일에서 선언한 줄을 찾지 못함`.
- **찾기 패널**(`PANEL_SEARCH` `hbstudio.panel.search`, `찾기` / `Search`, 아래 영역, 상태 표시줄 아이콘 `Search`, 분석이 있을 때만 등록). 쓰는 곳 찾기는 활성 문서의 글과 캐럿으로 `ProjectSearch::find_references`를 부르고 패널을 보인다(포커스는 그대로). 프로젝트에서 찾기는 패널을 보이고 검색 칸에 포커스를 주며, 원문의 선택이 한 줄이면 칸에 넣는다. 줄 행의 `SearchViewEvent::Go`는 `NavTarget::Position { line, expect: 찾은 글 }`의 이동이다(다르면 `찾은 뒤에 바뀐 줄`).
- **줄로 가기.** 활성 원문의 줄마다 스칼라 수를 배경에서 세고 찾기 `hbstudio.finder.go_to_line`(`FinderQuery::Lines`, 자리 문구 `{n}줄, {c}칸 · 전체 {m}줄`, 빈 문구 `줄 번호, 또는 줄:칸을 적음`)을 연다. 고르면 그 자리로(`NavTarget::Position`).
- **`이름:줄`.** 파일 찾기는 `FinderQuery::NamesAt`로 열리고, `ConfirmedAt`이면 `NavTarget::Position`으로 연다. 글에 없는 자리는 파일이 열리고 `가려는 자리가 글에 없음`이다.
- **테스트로 가기.** 스캔의 색인에서 테스트(제목, 태그 · 파일. 읽지 못한 태그는 `태그 알 수 없음`)와 그룹(이름, 파일)을 배경에서 짓고 찾기 `hbstudio.finder.go_to_test`가 `찾는 중`으로 열렸다가 받는다. 저장 안 된 편집이 있는 파일의 줄은 `· 저장된 내용 기준`. 고르면 `NavTarget::Test` / 그룹 줄로 간다(탐색의 행과 같은 길).
- **위치 이력.** `NavigatorEvent::Requested`와 `NavLineEvent::Requested`(탐색, 개요, 문제, 결과, 파일 찾기, 선언, 찾기 패널, 테스트로 가기)와 줄로 가기가 가기 전의 자리(파일, 열린 문서의 줄 id, 줄, 칸)를 쌓는다. 마지막과 같은 파일·줄이면 다시 쌓지 않는다. 새 이동은 앞으로의 목록을 비운다. 상한은 코드 상수 `LOCATION_HISTORY_MAX` 100이고 넘치면 가장 오래된 것이 빠진다. 다른 폴더가 열리면 비운다(저장하지 않는다). 뒤로·앞으로는 창의 갱신 뒤에 지금 자리를 반대 목록에 두고, 열린 문서는 그 줄 id로(편집을 따라), 닫힌 문서는 다시 열어 줄과 칸으로 간다. 줄이 사라졌거나 칸이 없으면 `가려는 자리가 글에 없음`이다.
- 시험: `tests/uxr_nav/mod.rs`(선언과 후보, 줄로 가기·`이름:줄`·이력, 찾기 패널·쓰는 곳·테스트로 가기), `tests/scenario/commands.rs`(명령 수 + 8), `key_g1::catalog`(등록과 정책 표).

## 꾸러미 UXR-WORK: 작업대 (ADR 0071의 결정 5·묶음 E, `ux.md` 1, 2.1.1, 2.1.3, 4.7)

- **명령.** 조립은 셸의 작업대 명령 넷(`hbs_shell::WORKBENCH_COMMANDS`: 영역 최대화, 패널을 옮기는 셋)을 자기 명령과 함께 등록한다: 가용성은 `hbs_shell::workbench_availability`, 실행은 `Shell::run_workbench_command`이고 그 뒤의 거부는 `{제목}: {셸의 글}` 알림이다. 자기 명령 둘: `탭: 닫은 탭 다시 열기`(`hbstudio.tab.reopen_closed`)와 `파일: 디스크에서 다시 읽기`(`hbstudio.file.reload`)(`assembly_work.rs`). 키는 `hbs_keymap.md` 12.5절대로이고, Help 키 목록에서 이 여섯 줄의 `아직 없음`이 사라졌다(`DECLARED_LATER`, fixture `NOT_YET_REGISTERED`에는 탭 전환기 둘과 다른 탭 닫기가 남는다).
- **UI 상태 판 2.** 닫을 때 쓰는 UI 상태(49.6의 2.3, 49.10)에 더 든다: 열린 문서 탭마다의 캐럿과 스크롤(`SourceView::place`, 한 경로는 한 번), 탐색의 펼친 행(연 폴더의 행이 먼저, 앞서 연 폴더의 담은 행이 그 뒤), 결과의 이력 열과 실행의 요약 열의 끈 폭. 셸의 배치 글(판 2)은 옮긴 패널의 자리를 담는다. 시작할 때: 창이 열린 뒤 담은 펼침과 열 폭을 주고, 세션의 문서마다 연 뒤 그 자리를 되살린다(`SourceView::restore_place`: 지금 글에 없는 자리는 문서의 처음, 알림 없음). 폴더를 열 때 앞 폴더의 펼친 행을 담고 그 폴더의 담은 행을 되살린다(`ExplorerView::restore_expansion`). 판 1의 UI 상태 파일은 받지 않은 파일이 되어 옆으로 옮겨지고 알림이 된다(`hbs_workspace.md`의 「꾸러미 UXR-WORK」). 영역 최대화는 담지 않는다.
- **창이 활성이 될 때.** 셸의 `WindowActivated`마다 열린 문서 모두를 디스크와 한 번 견준다(`Documents::compare_with_disk`, 백그라운드). 다르면(또는 없으면) 그 문서에 표시를 두고, 탭의 툴팁 첫 줄에 ` · 디스크의 파일이 바뀜`(없으면 ` · 디스크에 파일 없음`)을 붙이고, 활성 문서이면 문서 항목에 같은 글의 줄(`StatusKind::ChangedOnDisk`, 경고)을 두고, 알림 하나(`디스크의 파일이 바뀜: {경로}` / `File changed on disk: {path}`, 다음 동작은 그 파일 열기)를 낸다. 같은 표시가 이미 있으면 다시 알리지 않는다. 견주지 못한 파일은 `파일을 견주지 못함: {경로}: {원인}` 알림이고 표시는 그대로다. 문서의 글, 저장 안 된 편집, 되돌리기 이력은 바뀌지 않는다. 표시는 다음 견줌이 같다고 답하거나, 다시 읽거나(`Reloaded`), 쓰거나(`Saved`, 덮어쓰기 포함), 탭이 닫히면 사라진다. 타이머와 감시는 없다.
- **`파일: 디스크에서 다시 읽기`.** 활성 문서 탭이 없으면 `쓸 수 없음(열린 문서 탭 없음)`. 돌면 그 문서만 디스크와 견주고: 같으면 `파일: 디스크에서 다시 읽기: 쓸 수 없음(디스크의 파일이 같음)` 알림, 다르거나 없으면 저장이 거부될 때와 같은 물음(`다시 읽기` / `덮어쓰기` / `취소`, 49.5의 4)을 저장 안 된 편집이 없어도 띄운다. 덮어쓰기의 판은 견줄 때 읽은 판이다(없는 파일과 여는 한도를 넘은 파일은 없는 판: 덮어쓰기 전에 다시 묻는다). 새로 만들고 쓰지 않은 문서는 `쓸 수 없음(디스크에 파일 없음)` 알림이다. 가용성의 판단은 동기라 디스크를 읽지 않으므로 같은 디스크의 거절은 돈 뒤의 알림이다.
- **`탭: 닫은 탭 다시 열기`.** 문서 탭이 닫힐 때 파일이 있는 문서이면 그 경로와 캐럿의 자리를 이번 실행의 목록에 둔다(`CLOSED_TABS_MAX` 32개, [출발점]). 명령은 가장 나중에 닫은 것부터, 이미 열린 파일은 건너뛰고, 디스크의 파일을 연 뒤 그 자리(글에 없으면 처음)에 캐럿을 놓는다. 닫을 때 버린 글은 되살리지 않는다. 목록이 비면 `쓸 수 없음(닫은 탭 없음)`이고, 남은 것이 모두 열려 있었으면 같은 글의 알림이다. 열지 못하면 「문서를 열지 못함」 알림이다.
- **남은 것.** 탭 전환기(`shell.tab.switcher`, `shell.tab.switcher_back`)와 다른 탭 닫기(`shell.tab.close_others`)는 이 꾸러미에서 만들지 않았다(보고의 `status: blocked`). 뒤에 바뀜: 꾸러미 UXR-FIN2가 등록했다(아래 절).
- 시험: `tests/uxr_work`(다시 띄운 앱의 패널 자리·열 폭·캐럿·스크롤·펼침과 최대화 없음, 짧아진 파일의 처음, 판 1 파일, 창 활성의 견줌과 되돌리기, 다시 읽기, 닫은 탭 다시 열기), `tests/scenario/commands.rs`(명령 수), `tests/key_g1/catalog.rs`(등록된 줄).

## 꾸러미 UXR-FIN: 언어의 후속과 물결 2의 경미 후속

- **빠른 수정 `선언된 이름에서 고르기…`.** 원문 뷰의 `ChooseDeclaredName`을 받아 그 이름의 첫 바이트에서 `Analysis::declaration`을 묻고, 답이 후보 있는 `Unknown`이면 선언으로 가기의 후보 목록과 같은 줄(선언의 차례, 검색 칸 빔, 머리 `알 수 없음 · {이름}`)을 고르기 목록 `hbstudio.finder.declared_fix`로 띄운다. 사람이 고른 이름으로 `SourceView::replace_declared_name`을 부른다. 후보가 없으면 알림 `선언된 이름에서 고르기…: 쓸 수 없음(고를 선언된 이름 없음)`이다.
- **실행 표지의 툴팁.** 원문 탭마다 작업공간의 고름(`WorkspaceContext`)과 실행 패널을 지켜보다 바뀌면 `SourceView::refresh_marker_tooltip`을 부른다(검토 UXR-RUN2 F2). 뒤에 바뀜(꾸러미 UXR-W3K): 판단이 값이 되어 그 관찰은 없어졌다. 바뀐 판단을 주는 `set_marker_judgments`가 열린 툴팁을 다시 묻는다.
- **탐색 판정의 `찾는 중`.** 저장된 바이트를 아직 견주지 못한 판정의 아이콘은 `Search`, 색은 흐린 글이다(`ux.md` 3절 표). 읽지 못한 바이트는 그대로 `Warning`이다.
- **표지 붙은 시스템의 글.** 디스크와 견주지 못한 알림(`파일을 견주지 못함: {경로}: 운영체제 원문: …`)도 표지 붙은 꼴이다.
- **시험.** `uxr_nav::the_quick_fix_of_an_unresolved_call_lets_the_person_choose_a_declared_name`, `uxr_nav::a_press_on_the_caret_item_goes_to_a_line`, `key_g1::rerun::a_bench_rerun_of_the_failed_tests_shows_its_line_and_names`(검토 UXR-RUN2 F1: 조립을 거친 벤치 다시 실행 확인 창의 줄과 이름), `assembly_marks`의 `a_verdict_is_current_stale_or_not_compared_with_its_phase_word`(`찾는 중`의 `Search`).

## 꾸러미 UXR-FIN2: 물결 2의 남은 코드

- **실행 패널 머리의 판단(재진입 패닉).** 조립은 머리의 [실행]·[디버그]의 판단을 값으로 준다(`Assembly::give_start_reasons`, `assembly_direct.rs`): `실행: 디버그 없이 실행`과 `디버그: 디버그 시작`의 `Shell::command_refusals`를 두 언어의 `쓸 수 없음(이유)`로 지어 `RunPanel::set_start_reasons`에 준다. 그 판단이 읽는 것이 바뀔 때마다 다시 준다: 셸(활성 탭, 포커스가 있는 패널. 포커스가 영역에 들어오면 셸이 알린다), 작업공간 문맥, 문서, 실행 패널, 실행 모델, 스테이션, 탐색(고른 행이 바뀌면 탐색이 알린다). 전에는 머리가 그릴 때 조립의 클로저가 셸을 읽었고, 셸이 고쳐지는 동안 그려지면 패닉했다. 같은 꼴(그릴 때 조립의 클로저로 셸을 읽음)은 다른 패널에 없다: 탐색 행의 판단(`StartJudge`)과 실행 표지의 판단(`marker_judge`)은 셸이 아니라 실행 패널과 모델을 읽는다. 뒤에 바뀜(꾸러미 UXR-W3K): 그 둘도 값이 되었다(아래 「꾸러미 UXR-W3K」).
- **탭 명령.** `hbs_shell::TAB_COMMANDS` 셋을 작업대 명령 뒤에 등록한다(`assembly_work.rs`의 `TAB_COMMANDS`, 가용성 `hbs_shell::tab_availability`, 실행 `Shell::run_tab_command`, 그 뒤의 거부는 `{제목}: {셸의 글}` 알림). `DECLARED_LATER`, `NOT_YET`과 fixture `NOT_YET_REGISTERED`는 없어졌다: Help 키 목록에 `아직 없음`이 없다. 다른 탭 닫기의 `모두 저장`은 셸의 `SaveRequested { then_close: false }`를 지금의 저장 길로 받고 보고한다(`hbs_shell.md`의 「꾸러미 UXR-FIN2」).
- **실패한 것만 다시 실행의 프로필 여럿**(계약 변경 UXR-C2의 [요구], `ux.md` 7). 마지막 실행이 DUT 프로필 여럿의 묶음이면 판단(`judge`)이 묶음의 끝난 실행마다 그 기록에서 다시 돌릴 것을 찾는다(`Rerun::Profiles`): 다시 돌릴 것이 없는 프로필은 빠지고 돌지 않는다. 어느 프로필의 기록이 없거나 끝나지 않았거나 이름이 다른 테스트도 고르면 그 이유로 꺼진다. 모두 없으면 `다시 돌릴 테스트 없음`. 프로필은 그 실행의 것이라 [마지막 실행 다시]의 프로필 비교를 하지 않고, 대상은 본다: 벤치면 `쓸 수 없음(벤치 실행은 DUT 프로필 하나로 돈다)`, 없으면 `쓸 수 없음(대상을 고르지 않음)`. 돌 때 프로필마다 알림 `{프로필 파일 이름} · 다시 돌릴 테스트 {n}개 · …`을 내고 `RunPanel::rerun_failed_series`로 한 묶음을 시작한다. 이름 붙은 한계 「프로필 여럿의 실행」의 꺼진 이유(`여러 DUT 프로필의 실행은 여기서 다시 돌리지 않음`)는 없어졌다. 프로필 하나의 실행은 지금과 같다(벤치는 벤치 다시 실행 확인). `실행 묶음의 항목이 테스트를 고름`의 영어는 다른 이유처럼 소문자로 시작한다(`a run suite's entries select its tests`).
- **글.** 줄로 가기의 자리 문구 영어 `Line {n}, column {c} · Lines: {m}`(전에는 `Ln {n}, Col {c} · …`), 빈 문구의 요청은 해요체 `줄 번호, 또는 줄:칸을 적으세요`. 테스트로 가기에서 태그를 읽지 못한 테스트는 탐색과 같은 `태그를 읽지 못함` / `Could not read tags`(전에는 `태그 알 수 없음` / `tags unknown`). 알림 목록과 알림 항목의 `버린 알림 {d}건`의 영어는 1에서 단수다(`1 discarded notice`).
- 시험: `tests/uxr_fin2`(`the_run_head_draws_while_the_shell_is_in_its_update`: 셸의 고침 안에서 연 창이 머리를 그림. 고치기 전 코드로는 그 패닉이 났다, `the_tab_keys_run_and_save_all_writes_before_it_closes`, `engine::the_failed_tests_of_several_profiles_run_again_each_with_its_profile`, `engine::a_direct_start_whose_bench_or_inputs_moved_ends_with_no_request`), `tests/key_g1/catalog.rs`(모든 정책 행이 등록된 명령).

## 꾸러미 UXR-W3K: 열고 닫는 기록 걷기, 행과 표지의 판단은 값 (계약 변경 UXR-C4, ADR 0072의 묶음 K)

화면의 규칙은 `ux.md` 7.2절 「기록 걷기」, 요구는 ACC-7.45다. 결과 보기 쪽은 `hbs_view_results.md`의 「꾸러미 UXR-W3K」다.

- **걸을 것의 차례**(`assembly_stage5.rs`의 `walker`). 진행 중인 실행 → 열린 기록 걷기(포커스가 어디에 있든) 또는 결과 패널에 포커스가 있을 때의 기록(그 조작이 걷기를 연다) → 실행·디버그 패널의 계획 재생 → 없음(`쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)`). 앞에는 둘째가 "결과 패널에 포커스가 있을 때"뿐이어서, 원문으로 포커스를 옮기면 다음 키가 다른 것을 걸었다(리뷰 U7). F5의 동작(`start_or_continue`)도 같은 차례로 계속과 디버그 시작을 가른다.
- **닫기.** `Shift+F5`(`shell.run.stop`)는 진행 중인 실행이 없고 걷기가 열려 있으면 걷기를 닫는다(`stage5::closes_walk`): 가용성은 엔진과 상관없이 켜지고 명령은 `ResultsView::close_walk`다. 실행이 있으면 지금처럼 실행의 정지다. 새 실행이 보이면(`runs_event`, 다른 실행 id, 끝나지 않은 단계) 걷기를 닫는다. 계획 재생이 열리면(`plan_replay_changed`의 자리가 있음) 걷기를 닫는다. 다른 기록을 고르거나 그 기록을 지우면 결과 보기가 스스로 닫는다.
- **재생을 끝냄.** 결과 보기의 관찰(`register_run_events`)이 걷기가 열려 있거나 같은 기록에서 움직이면 패널의 재생을 끝낸다(`end_replay`). 걷기와 재생은 함께 열려 있지 않다.
- **원문이 따라온다**(`assembly_walk.rs`). 결과 보기가 바뀔 때마다 `follow_walk`가 `walk_target`을 읽는다. 새 자리(`moves`가 다름)면 그 기록 줄의 파일을 연다(`Documents::open`. 열린 문서면 그 문서). 문서가 오면 실행이 읽은 바이트와 지금 문서의 글을 배경에서 줄 비교한다(`hbs_text::compare_lines`, 결과 행의 연결과 같은 비교). 비교하는 동안 문서가 바뀌었으면 다시 비교한다.
  - `같음`이나 `옮겨짐`: 그 탭을 원문 보기로 앞으로 내고(`try_show_document(…, Start, true)`) 그 전의 포커스를 되돌려 둔다(포커스는 옮기지 않는다). 그 줄이 공유 선택이 된다(걷기 자신의 태그. 원문은 포커스 없이 캐럿을 옮겨 따라온다). 원문 뷰에 자리 `기록 · {n}줄`(옮겨졌으면 `기록 · {n}줄 · 옮겨짐`, `n`은 지금 문서의 줄 번호)과 그 줄을 준다(`set_plan_position`: gutter의 실행 중 위치 표식, 상태 표시줄의 문서 묶음의 글). 결과 보기의 위치 줄에 `옮겨짐`을 준다.
  - `사라짐`, 기록에 그 줄이 없음, 비교 한도, 파일을 열지 못함, 기록이 파일을 정하지 못함: 원문은 움직이지 않고 표식과 글이 없으며 결과 보기의 위치 줄이 그 낱말이나 `쓸 수 없음(이유)`를 말한다. 닮은 줄로 가지 않는다.
  - 표식이 선 문서가 고쳐지거나 다시 읽히면 같은 비교를 그 자리에서 다시 한다(앞으로 내거나 캐럿을 옮기지 않음): 글의 줄 번호와 `옮겨짐`이 지금 문서를 따르고, 그 줄이 없어지면 표식이 없어지고 `사라짐`이 된다.
  - 자리는 원문 뷰만 받는다. 단계 카드와 다이어그램은 계획 재생의 자리만 받는다(계약이 원문을 적는다). 원문 뷰의 자리 칸은 하나이고 재생의 자리가 먼저다(`give_source_places`): 둘이 함께 서지 않는다.
- **`결과: 여기서 기록 걷기`**(`hbstudio.results.walk_from_here`, 자유, `hbs_keymap.md` 12.6). 결과 보기의 고른 행의 줄에서 걷기를 연다(`ResultsView::walk_from_selected`). 가용성은 `walk_from_reason`의 이유다. 거절은 `<명령 제목>: 쓸 수 없음(<이유>)` 알림이다. 포커스는 그대로다. 기록 행의 문맥 메뉴에도 같은 항목이 있다(결과 보기의 것). 등록 차례는 UXR-FIN2의 탭 명령 다음이다. 팔레트의 명령 수는 하나 늘었다.
- **행과 표지의 판단은 값이다**(UXR-FIN2의 요청 3, `assembly_direct.rs`의 `give_row_judgments`). 탐색 행의 직행 시작 판단과 원문 뷰마다의 실행 표지 판단(`MarkerJudgments`: 시작의 이유, `기록 없음`, 탐색의 표지가 기록을 지닌 테스트)을 그리기 밖에서 짓고 `ExplorerView::set_start_reason`, `SourceView::set_marker_judgments`로 준다. `give_start_reasons`(실행 패널 머리의 판단)를 부르는 모든 관찰(셸, 작업공간 문맥, 문서, 실행 패널, 실행 모델, 스테이션, 탐색)에서, 탐색의 표지를 새로 준 뒤에, 원문 뷰를 만들 때 준다. 전에는 탐색이 그릴 때와 표지 툴팁을 물을 때 조립의 클로저(`StartJudge`, `marker_judge`)가 실행 패널과 작업공간 문맥을 읽었다: 그 모델이 고쳐지는 동안 그려지면 UXR-FIN2와 같은 재진입 패닉이 난다.
- 시험: `tests/uxr_w3k/mod.rs`. `the_open_walk_keeps_the_keys_and_the_row_and_the_source_follow`(ACC-7.45: 결과의 F11이 걷기를 열고 열지 않았던 파일을 열며 포커스가 그대로, 편집기로 옮긴 뒤 F10이 재생을 열지 않고 그 기록을 걷고, 걸음마다 행과 `기록 · {n}줄`, `사라짐`의 걸음은 원문과 캐럿이 그대로이고 위치 줄이 말하며, 옮겨진 줄은 `기록 · 13줄 · 옮겨짐`, `Shift+F5`가 닫고 그 뒤 F10의 알림, 팔레트의 `여기서 기록 걷기`, 재생이 걷기를 닫고 걷기가 재생을 끝냄, 진행 중인 실행이 걷기를 닫고 키를 가져감), `the_explorer_and_the_markers_draw_while_the_run_panel_is_in_its_update`(실행 패널과 작업공간 문맥을 고치는 중에 연 창에서 탐색이 그려지고 표지의 툴팁이 답하며, DUT 프로필을 고르면 둘이 다음 판단을 말함). 손 기록은 `hbs_runs::fixtures::MIXED_RECORD`에 손으로 셈한 다이제스트의 입력 사본을 붙인 것이다.

## 꾸러미 UXR-W3M: 프로젝트 단위의 중단점과 켜고 끄기, 걷기의 포커스 (계약 변경 UXR-C4, ADR 0072의 묶음 M)

- **UI 상태.** 조립은 UI 상태의 `breakpoints`(판 3, `hbs_workspace.md`의 「꾸러미 UXR-W3M」)를 쥐고(`assembly_kept.rs`), 연 폴더의 훑기가 정규 경로를 놓으면 그 폴더의 몫을 `Documents::keep_breakpoints_of`로 준다. 다른 폴더가 열려 그 폴더의 정규 경로가 놓이면 앞 폴더의 것을 `folder_breakpoints`로 거둬 목록의 맨 앞에 둔다. 닫기의 차례(49.6의 2.3)가 쓰는 값은 지금 폴더의 것(열린 문서의 모음 포함)이 먼저이고 폴더는 `BREAKPOINT_FOLDERS_MAX`개까지다.
- **이름 붙은 한계.** 한 폴더에 `FOLDER_BREAKPOINTS_MAX`(128)개보다 많은 중단점, 글이 `BREAKPOINT_TEXT_MAX`(256 바이트)보다 긴 줄의 중단점은 UI 상태에 쓰지 않는다: 앱이 끝날 때까지만 있다. UI 상태 파일이 `UI_STATE_MAX_BYTES` 안에 남게 하는 상한이다.
- **명령.** `hbstudio.breakpoints.toggle`(`중단점: 고른 중단점 켜고 끄기`, 자유, `hbs_keymap.md` 12.7)이 목록의 `perform(Toggle)`을 돌린다(`commands_brk.rs`). 목록의 `GoToFile`은 그 파일을 탐색처럼 그 줄(`NavTarget::Position`, 기대한 글과 함께)로 연다.
- **AI 조작 `set_breakpoint`.** `on`이고 그 줄의 중단점이 꺼져 있으면 F9로 지우지 않고 그 자리에서 켠다(목록의 [켜기]와 같음). `on`이 아니면 지금처럼 F9의 일이라 꺼 둔 것도 지운다.
- **걷기의 포커스.** 열린 기록 걷기의 걸음이 다른 문서의 탭을 앞으로 내면, 포커스가 앞에 있던 다른 문서의 탭(원문, 단계, 다이어그램) 안에 있었을 때는 그 포커스를 되돌리지 않는다: 앞으로 온 탭의 원문이 포커스를 갖는다(셸의 `activate_tab`). 숨은 탭의 편집기가 포커스를 쥐지 않아 친 글자가 보이지 않는 문서를 고치지 않는다(UXR-W3K 판정 2). 그 밖의 자리(결과 패널 등)에 있던 포커스는 지금처럼 그대로다. 시험: `tests/uxr_w3k`의 `a_walk_step_to_another_document_leaves_no_focus_in_a_hidden_editor`.
- 시험: `tests/fx_brk/w3m.rs`(닫은 탭과 다시 띄운 앱 뒤의 중단점, 목록의 `space`, 꺼 둔 줄의 F9, 문맥 메뉴, 줄이 바뀐 파일의 `위치 잃음`), `tests/fx_brk/debug.rs`의 `a_closed_group_files_breakpoint_stops_and_one_turned_off_does_not`(실제 엔진).

## 꾸러미 UXR-W3N: 검토와 대화의 흐름, 경로 고르기 (계약 변경 UXR-C4, ADR 0072의 묶음 N)

화면의 규칙은 `ux.md` 8.2절과 11절, 요구는 ACC-7.48, ACC-7.49다. 뷰와 모델 쪽은 `hbs_view_review.md`, `hbs_view_conversation.md`, `hbs_view_settings.md`, `hbs_assist.md`의 「꾸러미 UXR-W3N」이다. 코드는 `assembly_w3n.rs`다.

- **명령 셋**(`hbs_keymap.md` 12.8, 모두 자유, 기본 키 없음, UXR-W3M의 명령 다음에 등록). 팔레트의 명령은 138개다.
  - `검토: 원문 줄로 가기`(`hbstudio.review.go_to_source`): 검토 패널의 `go_to_source`. 가용성은 `ReviewPanel::source_refusal`의 이유다.
  - `대화: 기다리는 카드로 가기`(`hbstudio.conversation.go_to_waiting_card`): 대화 패널을 보이고(닫힌 영역이면 연다) `focus_waiting_card`. 가용성은 `waiting_cards`가 0이면 `쓸 수 없음(기다리는 카드 없음)`이다. 답하지 않는다.
  - `대화: 닫은 대화 열기`(`hbstudio.conversation.open_closed`): 대화 패널을 보이고 `open_closed_list`. 가용성은 모델의 `closed_conversations`가 비면 `쓸 수 없음(닫은 대화 없음)`이다.
- **원문 줄로 가기.** `ReviewAction::GoToSource { file, line }`을 받으면 그 첨부(대화의 첨부 목록 `targets`: 열린 문서의 경로, 열지 않은 파일의 경로)를 `remember_place` 뒤에 `NavTarget::Position { line, column: None, expect: None }`으로 연다(뛰는 이동, `ux.md` 4.9. 그 줄이 글에 없으면 줄로 가기의 알림). 첨부가 더는 없으면 `쓸 수 없음(원문 파일이 더는 붙어 있지 않음)` 알림이다.
- **모두 거절의 물음.** 검토 패널의 `ReviewPrompt`를 셸의 물음(`open_prompt`)으로 보이고 셸의 답(id가 `hbstudio.review.reject_all.`로 시작)을 `answer_reject_all`로 돌려준다(중단점 모두 지우기와 같은 길). 열지 못하면 취소로 답하고 알린다. `ReviewAction::RejectAll { basis }`는 `Assist::reject_review(basis, None)`이고 `ReviewAction::Notice`는 경고 알림이다. 검토를 반영하는 동안(`editing`)에는 버리지 않는다.
- **신호 항목.** 상태 표시줄의 신호 항목의 줄을 누르면, 그 줄이 대화 패널을 가리키고 대화 패널에 답 단추로 기다리는 카드가 있을 때 `focus_waiting_card`의 길로 간다(`signal_to_waiting_card`). 단추 없는 기다림(무장 확인, 벤치 실행 확인, 실행 전 확인, 마법사)은 앞처럼 패널만 보인다.
- **검토를 열 때의 포커스(꾸러미 UXR-T2).** `검토: 변경 열기`(팔레트, `Ctrl+Shift+R`)와 대화 패널의 [변경 검토 열기]는 검토를 보인 뒤 `ReviewPanel::take_focus`로 검토의 키가 듣는 자리에 포커스를 둔다(`assembly_assist.rs`의 `open_review`). 다른 겹침 층이 떠 있어 셸이 거절했거나 검토가 놓인 영역이 그려지지 않으면 포커스를 옮기지 않는다. 검토 탭을 누르거나 `Ctrl+PageDown`으로 고르면 앞처럼 포커스는 가운데 영역이다(`hbs_shell.md` 46.4).
- **에이전트 경로의 [찾아보기…].** 설정 창의 `BrowseRequested(key)`는 다른 경로 창과 같이 벤치가 연결된 동안 먼저 안전 상태로 키의 경고를 거친다(`before_path`의 `PathPurpose::AgentPath`). 시스템 경로 창(`path_window::open_one`, 파일 하나, `파일 선택`)이 고른 경로는 설정 창의 `browsed`로 칸에 들어가 친 것과 같이 쓰인다. 그새 설정 창이 닫혔으면 `Settings::set`로 쓰고 거부는 알림이다. 유니코드 글이 아닌 경로는 쓰지 않고 `저장하지 못함: 고른 경로가 유니코드 글이 아님: <경로>` 알림이다. 닫은 창은 아무것도 바꾸지 않는다.
- 시험: `tests/uxr_w3n/mod.rs`. `closed_conversations_are_read_in_this_run_only`(팔레트의 세 이유, 닫은 대화의 목록과 읽기, 대화 폴더 밖의 파일에 그 글이 없음, 다시 띄운 앱에 닫은 대화 없음, 조작 동작 서른다섯), `the_browse_button_writes_the_chosen_file_and_a_closed_window_changes_nothing`, `the_review_and_the_waiting_card_with_a_stand_in_agent`(손 대본의 가짜 상대 `review.script`: 기다리는 카드로 가기가 답하지 않음, 검토가 첫 조각으로 열리고 포커스가 목록에 있음, 원문 줄로 가기와 `보기: 뒤로`, 모두 거절의 셸 물음과 `escape`, 확인한 거절, 닫은 세션의 행). 포커스는 `tests/uxr_t2`의 `the_review_opened_from_the_palette_hears_its_keys`(열자마자 `Shift+Alt+Z`가 물음을 엶, 여는 것은 답하지 않음, 팔레트가 떠 있으면 포커스 그대로, 보이지 않는 검토는 제안이 와도 포커스를 가져가지 않음).

## 꾸러미 UXR-W3H: 첫 벤치를 한 흐름으로 (계약 변경 UXR-C4, ADR 0072의 묶음 H)

화면의 규칙은 `ux.md` 2.3절, 마법사는 `hbs_view_bench.md`, 팩 관리자의 입구는 `hbs_view_packs.md`의 「꾸러미 UXR-W3H」다. 코드는 `assembly_w3h.rs`다.

- **대화상자.** 마법사는 셸의 대화 상자 `hbstudio.setup`이고 조립이 `setup`에 쥔다(`setup_wizard()`). `벤치 설정…`(메뉴, 팔레트, 벤치 패널, 환영 쪽)은 새 벤치, `벤치: 장비 더하기…`는 상태 표시줄이 고른 DUT 프로필과 벤치 파일의 더하기 갈래(`SetupMode::Add`)로 연다. 기다리는 마법사가 있으면(아래) 그것을 다시 보이고 새로 만들지 않는다: 다른 갈래이면 알림 `쓸 수 없음(열려 있는 벤치 설정을 먼저 닫아야 함)`이다(수정 회차 1의 F4: 버릴 것은 닫기의 물음을 거쳐야 버려진다).
- **겹침 층 하나.** 셸은 겹침 층을 하나만 보인다(`hbs_shell.md` 46.6). 그래서 닫기의 물음과 팩 관리자의 허용 흐름은 마법사의 자리를 잠시 쓰고, 마법사는 그동안 층에서 내려 쥐고 있다가 그대로 다시 보인다(친 값과 걸음이 남는다). `ux.md` 2.3의 "마법사 위에"는 이 차례다.
- **닫기의 물음.** `AskClose { roles }`면 마법사를 내리고 셸의 물음 `hbstudio.setup.close`를 연다: 제목 `벤치 설정을 닫음` / `Close bench setup`, 글 `적용한 역할 {n}개와 입력한 값을 버림` / `Applied roles {n} and the typed values are discarded`(1이면 `1 applied role and the typed values are discarded`), 단추 [취소]와 [닫기], 처음과 Escape는 [취소]다. [취소]는 마법사를 다시 보이고 [닫기]는 버린다. 물음을 열지 못하면 마법사를 다시 보인다.
- **[프로젝트에 두기].** `PlaceTemplate { folder }`를 팩 관리자의 `place_template`로 보내고, 그 답(`TemplateAnswer`)이나 보내지 못한 까닭을 마법사의 `template_answer`로 돌려준다.
- **[허용…].** `Allow { folder }`면 마법사를 내리고 팩 관리자를 보이고 `allow_folder`를 부른다. `AllowReady`에 id 칸에 포커스를 준다. 사람이 id를 치고 [허용]을 누르면 팩 관리자의 확인 창(셸의 물음)이고, 그 물음이 답해지면(어느 쪽이든) 마법사가 다시 보인다: 허용이면 레지스트리가 다시 읽혀 마법사는 드라이버 걸음에 남은 채 그 드라이버를 보인다.
- **끝 화면.** `ChooseBench`는 DUT 프로필과 벤치 파일을 한 바뀜으로 고른다(`change_dut_and_bench`: 배선 변경의 확인 한 번, 둘 다 바뀌거나 둘 다 그대로. 수정 회차 1의 F2). 그동안 마법사는 층에서 내려가고, 바로 바뀌었거나 그 물음이 답해지면(`after_wiring_question`) 돌아온다: 그 뒤 끝 화면의 [사전 점검 시작]이 켜진다. `Preflight`는 저장한 벤치가 문맥의 고른 벤치일 때만 마법사를 닫고 벤치 패널의 [사전 점검 시작]과 같은 `bench_action`이다. 아니면 알림 `사전 점검 시작 · 쓸 수 없음(저장한 벤치를 고르지 않음)`이고 아무것도 청하지 않는다(F1). 마법사는 문맥의 바뀜을 `set_chosen_bench`로 받는다. `OpenPackManager`는 저장했으면 닫고 아니면 내린 뒤 팩 관리자를 보인다. 저장(`Saved`)만으로는 아무것도 고르거나 점검하지 않는다(앞에는 저장하면 그 벤치를 대상으로 골랐다).
- **명령.** `벤치: 장비 더하기…`(`hbstudio.bench.add_device`, 자유, `hbs_keymap.md` 12.9). 메뉴 Bench의 `장비 더하기…`와 벤치 패널 머리의 더 보기에 있다. 가용성은 DUT 프로필과 벤치 파일이 골라졌고, 벤치 연결도 실행도 없고, 레지스트리가 있을 때다(`쓸 수 없음(벤치 파일과 DUT 프로필을 먼저 고르세요)`, `쓸 수 없음(벤치 연결 또는 실행 중)`). 팔레트의 명령은 139개다. 명령은 창의 갱신 안에서 돌므로 대화상자는 그 뒤에 연다.
- **템플릿 자리.** `main.rs`가 `hbs_workspace::app_places`의 `templates`(실행 파일 옆 `templates`)를 `PackPlaceInputs::with_templates`로 준다.
- **벤치 쪽의 입구와 다음 동작(꾸러미 UXR-T2).** 벤치 쪽(문서 탭)에 [장비 더하기…]가 있다(`hbs_view_bench.md` 38.3의 「UXR-T2」). 조립은 쪽이 생길 때와 상태 표시줄의 고르기·연결·실행이 바뀔 때마다 쪽에 켜짐이나 꺼진 이유를 알리고(`refresh_bench_pages` → `BenchEditor::set_add_device`), 누름(`page_add_device`)은 조립이 다시 판단한 뒤 같은 명령으로 보낸다. 판단은 한 함수(`add_refusal`)다.

  | 상태(이 차례) | 이유 | 다음 동작 |
  |---|---|---|
  | 벤치 파일을 고르지 않음 | `벤치 파일과 DUT 프로필을 먼저 고르세요` | `PickBenchFile` |
  | 고른 벤치가 이 쪽의 파일이 아님(쪽에서만) | `고른 벤치가 아님 · 고른 벤치 {이름}` / `not the chosen bench · chosen bench {name}`. 두 파일의 이름이 같으면 이름 대신 경로다 | `PickBenchFile` |
  | DUT 프로필을 고르지 않음 | `벤치 파일과 DUT 프로필을 먼저 고르세요` | `PickDutProfile` |
  | 벤치 연결 또는 실행 중 | `벤치 연결 또는 실행 중` | 없음(고르기로 풀리지 않는다) |
  | 레지스트리 없음 | `레지스트리 없음` | 없음 |

  다음 동작은 고르기 창을 열 뿐 고르지 않는다. 쪽에서는 꺼진 단추 곁의 단추이고, 명령의 키와 메뉴에서는 알림의 단추다.
- **시험.** `tests/uxr_w3h/mod.rs`: `the_driver_steps_template_is_placed_and_allowed_through_the_pack_manager`(재생 상대 `template.peer`: 거부된 두기와 행의 이유, 둔 상태, 엔진에 간 `template` 몸, 허용 흐름의 검사, id와 확인 전에는 `enable`이 가지 않음, 확인 뒤 마법사가 드라이버 걸음으로 돌아옴), `the_close_question_is_the_shells_and_the_add_command_needs_the_chosen_files`(물음의 처음 답, [취소]로 돌아온 값, [닫기], 장비 더하기의 꺼진 이유와 더하기 갈래). 열쇠 표: `fixtures/keys.rs`의 `FREE` 124. 꾸러미 UXR-T2: `tests/uxr_t2`의 `the_bench_pages_add_device_adds_to_the_chosen_bench_only`, `the_refused_add_command_offers_the_missing_choice`.

## 꾸러미 UXR-W3I: 이 PC의 무인 실행 허가 목록과 거두기 (계약 변경 UXR-C4, ADR 0072의 묶음 I)

`ux.md` 2.3절의 「무인 실행 허가의 목록」의 조립이다(`assembly_w3i.rs`).

- **명령.** `hbstudio.bench.permits` `벤치: 무인 실행 허가 목록` / `Bench: Unattended permits`(자유, 늘 쓸 수 있음). 메뉴 Bench의 `무인 실행 허가 목록`, 벤치 패널 머리의 더 보기, 팔레트다. 등록된 명령은 140개다(확인이 뒤따름 12, 키 없음 3, 자유 125). 기본 키는 없다.
- **열기.** 목록(`hbs_view_bench::PermitListDialog`)을 셸의 대화 상자 `hbstudio.permits`로 열고 엔진에 `list`를 청한다. 엔진 세션이 없으면 세션을 열고 `Ready`가 되면 청한다. 세션이 먼저 끝나면 청하지 않는다. [새로 고침]이 다시 청한다. 스스로 다시 읽지 않는다.
- **읽기를 청하지 못한 까닭(꾸러미 UXR-T2).** 그 까닭은 알림이 아니라 목록 안의 줄 `쓸 수 없음({이유})`다(`PermitListDialog::set_read`). 엔진 세션이 닫히는 중이면 `엔진 세션 닫는 중` / `closing the engine session`, 제어 통로가 끝났으면 `제어 통로 끝남: {원인}` / `control channel ended: {cause}`, 준비되기 전에 끝났으면 `엔진 세션이 끝남: {원인}` / `the engine session ended: {cause}`이고, 세션을 열지 못하거나 요청을 보내지 못했으면 그 이유다. 닫히는 중이거나 제어 통로가 끝난 세션은 기다리지도 바꾸지도 않는다: 끝난 뒤의 [새로 고침]이 새 세션을 연다. 까닭은 세션의 상태를 따라 바뀌고 다음에 청한 읽기가 끝낸다.
- **거두기.** 행의 [거두기]가 목록을 층에서 내리고 셸의 물음 `hbstudio.permits.revoke`를 연다: 제목 `무인 실행 허가를 거둠`, 그 행의 줄, 글 `거둔 허가는 되살릴 수 없다. …`, 단추 [취소]와 [거두기], 처음 포커스와 Escape는 [취소]다. [거두기](답 1)만 `Station::request_permits(PermitRequest::Revoke(id))`를 부른다. 어느 답이든 목록이 그대로 돌아오고, 엔진의 답이 오면 목록이 바뀐다. 보내지 못하면 알림 `{id} · 거두기 · 쓸 수 없음({이유})`이다.
- **사람만.** 거두기는 명령이 아니어서 키 파일과 키 편집기가 키를 줄 동작이 없다. AI 조작에는 그 도구가 없다(계약 59의 표, `hbs_wire.md`의 「꾸러미 UXR-W3I」).
- **시험.** `tests/uxr_w3i`: `a_person_revokes_a_permit_from_the_list_behind_the_shells_question`(재생 상대 `permits.peer`: 명령이 목록을 열고 `list`를 청함, 물음의 처음 포커스와 Escape가 [취소]이고 Escape는 아무것도 보내지 않음, [거두기]가 그 id의 `revoke`를 보내고 답의 목록이 행을 바꿈, `permit_unknown` 거부의 이유, [새로 고침]의 빈 목록, 벤치는 건드리지 않음), `no_command_and_so_no_key_revokes_a_permit`(허가를 이름에 지닌 명령은 발급(키 없음)과 목록(자유)뿐). 꾸러미 UXR-T2: `tests/uxr_t2`의 `a_permit_list_that_was_not_read_says_why`(세 상태의 열기와 [새로 고침], 세션을 대신 열지 않음)와 `revoke::a_permit_is_revoked_only_by_the_answer_of_the_question`(거두기가 거쳐야 하는 이름 다섯이 모든 크레이트의 `src`에서 적힌 자리를 파일과 함수로 못박는다. 명령의 이름과 상관없이 다른 거두기의 길을 잡는다. 보지 못하는 것: 열린 셸의 물음을 코드가 대신 답하는 길, 그 다섯 이름을 매크로로 짓는 것).

## 꾸러미 UXR-W3J: 멈춘 자리의 이름과 멈춘 까닭 (계약 변경 UXR-C4, ADR 0072의 묶음 J)

- 실행 패널이 있으면 조립이 `Runs::inspect_debug_halts`와 함께 `Runs::name_debug_halts`를 부른다: 앱의 디버그 시작은 들여다보기와 이름·멈춘 까닭을 청한다. 화면은 `hbs_view_run.md`의 「꾸러미 UXR-W3J」다.
- 시험: `tests/fx_live`(실제 엔진의 실패 멈춤에서 Inspect의 첫 줄이 `멈춘 까닭 · 실패 · boot.hbt · 14줄`, 다음 줄이 관측 0.25 A·측정·시뮬레이션의 판정 줄, 이름 없는 테스트의 `이름 없음`).

## 꾸러미 UXR-W3O: 팩 관리자의 검사에서 허용까지, 적합성 시험 (계약 변경 UXR-C4, ADR 0072의 묶음 O)

- **명령.** `hbstudio.packs.test`(`팩: 고른 팩의 적합성 시험`, `src/assembly_w3o.rs`). 팩 관리자를 보이고 `PacksPanel::test_chosen`을 부른다. 가용성은 패널의 `conformance_reason`이다(`hbs_keymap.md` 12.10). 메뉴에는 두지 않는다.
- **진행 중인 실행.** 실행 모델이 바뀔 때마다 패널에 `set_run_active`로 알린다(`packs_run`). 적합성 시험은 그동안 `쓸 수 없음(다른 실행이 진행 중임)`이다.
- **id 칸의 포커스.** 패널의 `AllowReady`에 id 칸으로 포커스를 옮기는 것은 팩 관리자가 가운데에 보이고 겹침 층이 없을 때뿐이다(`packs_shown`): 검사를 기다리는 사이에 다른 탭으로 갔으면 포커스를 빼앗지 않는다. 벤치 설정 마법사의 [허용…]도 같은 길이다.
- **허용.** 확인 창은 앞의 `PackConfirmation` 그대로다: 취소가 처음이고 Escape다.
- **시험.** `tests/uxr_w3o`의 `a_pack_is_inspected_allowed_and_tested_as_the_hand_transcript_says`(재생 상대, 손 대화록 `fixtures/s16/control/pack-flow.transcript`와 `pack-flow.lines`. 설치 대화상자의 칸에 다른 폴더를 남긴 채 목록에서 고른 팩으로 지난다), `a_run_in_progress_turns_the_conformance_test_off`. 장면 도구의 그림은 엔진을 띄우지 않는 `uc12-packs`(상세 머리의 [폴더 검사])뿐이다. 바뀐 파일과 적합성 결과의 구역은 엔진의 답이 있어야 해서 찍지 않았다: 장면은 엔진을 띄우지 않는다(「문서 도구 줄과 상태 표시줄」의 꾸러미 UXR-T2).

## 꾸러미 UXR-T1: 멈춘 자리의 줄로 가기, 재생의 알림 (`ux.md` 7.2)

- 실행 패널의 이름 행과 멈춘 까닭의 줄에서 청한 `NavLineEvent::Requested`는 결과의 것과 같은 길이다: 앞 자리를 위치 이력에 쌓고(`remember_place`) 그 파일을 열어 실행이 읽은 글의 줄을 지금 문서에서 찾는다. 닿지 못한 까닭은 패널이 알린다.
- 계획 재생을 열 때 푼 중단점의 `RunBreakpoints::lost`를 `ReplayStart::lost`로 준다. 알림은 패널이 낸다.
- 시험: `tests/uxr_t1`, `tests/fx_replay`의 `the_replays_start_says_the_breakpoints_whose_location_is_lost`.

## 꾸러미 TEST-STORE: 시험의 엔진은 감독된 작업자에서만

- 앱 시험의 설치(`tests/support/engine.rs`)는 감독된 작업자에서만 실제 `hbs.exe`를 놓는다. 작업자의 앱 자료는 `target\testkit\` 아래의 사용자 폴더다(`hbs_testkit.md` 20절). 그 밖의 시험에는 대본 없는 재생 상대를 엔진의 자리에 놓는다: 엔진을 띄우지 않는 시험이고, 띄우게 되어도 그 PC를 쓰는 사람의 PC 저장소와 팩에 닿지 않는다.
- 앱에 주는 자리(`AppInputs`)는 앞처럼 시험의 스크래치 폴더다. 앱의 PC 저장소(`scratch\station`)와 엔진의 PC 저장소(사용자 폴더)는 앞처럼 서로 다르다.
- 시험: `support::engine::an_unsupervised_test_gets_the_replay_peer_for_an_engine`.
