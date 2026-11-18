# T103 r2 리뷰 (첫 리뷰)
- task: T103-assembly-2 | round: 2 | reviewed_commit: 0850a2bb93dd562c2f8b7a597b0c05f290c21794
- main_at_review: a47b6246d6064db648707e5b38d158a45d8a7e11 | merge_tree: c13f36df18373ae5732c3d636f3ed8ea1e6b73ee
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief-v2.md`, `fix-r2.md`). r1(`aefbb8b`)은 막힘 보고라 리뷰하지 않았다. 이것이 첫 리뷰이고 r1과 r2의 변경 전체(기준 9fba259부터)를 본다. 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 시작 때 여유 commit 11.0 GiB, 다른 cargo 빌드 하나(dev-a) |
| 1~2 | main = `a47b624…`(지시서의 기준 9fba259 뒤에 T101, T100, ops 커밋이 들어감). detached |
| 3 | `git merge --no-ff --no-edit 0850a2b…` 충돌 없음 |
| 4 | merge_tree `c13f36df18373ae5732c3d636f3ed8ea1e6b73ee` |
| 5 | main의 gate 사본(`-j 2`)을 `-Tree D:\hbstudio-wt\review-3 -Brief …\brief-v2.md -ChangeBase a47b624…`로 돌렸다. PASS, 470초. PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 130번(통과 합계 1,277), 대소문자를 가린 `FAILED` 0번. hbstudio 31, hbs_view_settings 8, hbs_view_diagram 20, hbs_view_source 21, hbs_view_explorer 23, hbs_ui 78개 |
| 6 | `git diff a47b624...0850a2b`를 처음부터 끝까지 읽었다. 바뀐 경로 24개(아래). 모두 수정 가능 경로 안이다. 바뀐 파일은 병합된 상태로도 읽었다 |
| 7 | 변이 열아홉(아래) |

- 대역 시험: r1의 두 시간 초과 시험(`every_scenario_runs_all_five_queries_against_independent_contract_expectations`, `completed_shapes_are_saved_before_each_cli_and_mcp_wait`)은 이 gate 안에서 둘 다 통과했다. 그래서 매니저가 정한 판정 방법(T077 선례: 대역 시간 한도만 실패하면 따로 돌려 본다)은 쓸 일이 없었다.
- 파일 IO: 이 작업은 파일 IO 코드를 새로 쓰지 않는다. 설정 읽기·쓰기는 T067의 서비스를 부르고, known folder 조회는 백그라운드 실행기에서 기존 `known_folders()`를 부른다. 시험의 설정 폴더는 `target\` 아래(`t074-tests`, `t103-startup-existing-*`)이고 성공하면 지운다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.
- 바뀐 경로 24개: `Cargo.lock`(hbstudio 의존 세 줄), `crates/hbs_ui/src/scrollbar_tests.rs`, `crates/hbs_view_diagram/src/{lib,panel,tests}.rs`, `crates/hbs_view_explorer/{README.md,src/lib.rs,src/tests.rs}`, `crates/hbs_view_settings/src/{lib,presentation,tests}.rs`, `crates/hbs_view_source/{README.md,src/lib.rs,src/tests.rs,src/view.rs}`, `crates/hbstudio/{Cargo.toml,NOTICE.md}`, `crates/hbstudio/src/{assembly,assembly_tests,main,settings_window,tests}.rs`, `crates/hbstudio/src/close/tests.rs`, `docs/interfaces/hbs_project_settings.md`(두 줄).
- 매니페스트: `hbstudio`의 일반 의존에 `hbs_view_settings`, `hbs_view_knowledge`, `hbs_view_diagram` 셋(승인됨). dev 의존 변경 없음. 지식 시험은 `hbs_project/fixtures/knowledge.rs`를 `#[path]`로 쓴다. lock은 hbstudio 의존 목록 세 줄뿐이다. 새 외부 패키지가 없고 gate의 구조·라이선스 검사가 PASS다.

### 구현을 읽기 전에 정한 기대값(지시서, 접점 문서, ux.md에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 시험 폴더의 설정에 dark, UI 글꼴 20 | 첫 창의 첫 그리기가 dark/20. 기본값 프레임이 먼저 없다 | 결정 2, 수용 기준 1 |
| 설정 파일 없음 | 기본값으로 그리고, 상태 항목에 파일 없음과 기본값 사용. "저장 요청 없음"만이 아니다. 파일을 만들지 않는다 | 수용 기준 1, fix-r2 1, `ux.md` 11절(ST-6), 설정 접점 "상태와 오류" |
| 위치 조회 실패 | 원인과 기본값 사용. 메모리의 변경은 적용되지만 "저장 안 됨"이 보인다 | fix-r2 1, 설정 접점 80~81줄 |
| 깨진 파일, 읽을 수 없는 파일 | 원인과 "기본값으로 그림"(ADR 0009 M4). 원문을 덮어쓰지 않는다 | 설정 접점 77~79줄 |
| 시작 | hilbench 조회가 시작 경로에 없다. 프로젝트를 열면 백그라운드 조회 | PF-5, 결정 5 |
| 설정에서 테마·글꼴을 바꿈 | 셸, 원문, 탐색, 다이어그램, 슬롯, 상태 항목 둘이 새 값으로 그려진다 | 결정 3, 수용 기준 2 |
| 원문·탐색 `create`, 슬롯 등록 줄 | 창의 모양 객체를 받는다. 뷰 안에 `UiAppearance::defaults`가 없다 | 결정 3 |
| `Ctrl+,` 처음 | 설정 창 하나, 포커스가 패널 안, Tab이 안에서 움직임, `Reload` 한 번 | 결정 4, 수용 기준 3 |
| `Ctrl+,` 다시 | 새 창 없음, 있는 창이 앞으로, `Reload` 한 번 더 | 결정 4 |
| 설정 창 닫기 / 주 창 닫기 | 주 창과 앱은 그대로 / 설정 창도 닫히고 앱이 끝난다 | 결정 4 |
| 설정 service | 하나. 설정 화면, 모양 연결, 지식 공급이 함께 쓴다 | 수용 기준 4 |
| 미저장 문서와 닫기·메뉴 "종료" | T073의 확인이 그대로. T073 시험의 뜻이 그대로 | 결정 2, 수용 기준 4-1 |
| 다이어그램 | 중앙 탭 "다이어그램". 보이는 문서와 새 프로젝트의 공유 선택을 따른다. 닫힌 문서를 붙들지 않는다 | 결정 6 |
| 같은 Editor의 낡은 결과 / 다시 읽기 뒤 | "낡음(기준 rN)" / 다시 읽기 전임을 함께. `editor_id`로 가른다 | 결정 7, 접점 2 10.4 |
| 원문·다이어그램 목록 | 막대가 켜지고 PageUp·PageDown이 선택을 옮긴다. 다이어그램 `alt-pageup`·`alt-pagedown`은 그대로 | 결정 8 |
| 키트 시험 | 막대를 끈 목록은 Page 키에 선택과 오프셋이 그대로. 막대 조건을 지우면 실패 | 결정 9 |
| 키 등록 | 모든 앱 바인딩에 문맥, 모두 `install_text_input_keymap` 앞, 조합 중에는 `Ctrl+,`가 불리지 않는다 | 수용 기준 3·10 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- 시작(`main.rs`)
  - `known_folders()`를 백그라운드 실행기에서 부르고, 그 결과로 `SettingsService` 하나를 만들어 `Reload`를 보낸다. 그 완료를 기다린 뒤 지식 공급(`KnowledgeSupply::new`, 시험은 `with_backend`)을 같은 service와 `Workspace`로 만들고 `initialize_workspace`를 부른다.
  - 파일 없음, 깨짐, 위치 오류는 시작 실패가 아니다(서비스의 snapshot). `Reload`의 오류는 서비스가 닫힌 경우(`ProblemKind::Closed`)뿐이다. 그때와 창 열기 실패는 기존과 같이 stderr와 종료 코드로 끝난다.
- 조립(`assembly.rs`)
  - 키 등록은 셸, 원문, 탐색, 슬롯, 다이어그램, 설정 창(`Ctrl+,`, 문맥 `Shell`) 순서이고, 그 뒤에 `install_text_input_keymap`이다.
  - 주 창의 콜백에서 `UiAppearance` 하나와 `SettingsAppearance`(같은 service)를 만든 뒤 Registry를 꾸린다. 탐색, 원문, 슬롯, 다이어그램, 설정 상태 항목, 지식 상태 항목의 생성 함수가 그 모양 객체를 받는다. 셸의 생성 서명은 그대로다.
  - 고정 등록 이름의 오류는 내부 불변식이라 `panic!`이다(ER-5가 허용하는 경우). 지금 등록 이름은 서로 다르다.
  - `CloseGuard`를 만들고 창의 닫기 요청, 원문 뷰, 메뉴 "종료"에 잇는 것은 전과 같다.
  - `on_window_closed`: 설정 창이 닫히면 보관한 핸들을 지운다. 주 창이 닫히면 설정 창을 `defer`로 닫는다. 창이 하나도 없으면 `quit`. 설정 창만 닫으면 앱과 service가 남는다.
- 설정 창(`settings_window.rs`)
  - `open`은 요청마다 `Reload`를 한 번 보낸다. 창이 있으면 앞으로 가져와 패널의 포커스 핸들에 포커스를 준다. 없으면 `UiAppearance` 하나를 새로 만들어 `SettingsPanel::new(service, appearance, "설정", …)`을 뿌리로 연다. 패널이 스스로 다는 `SettingsAppearance`가 같은 service를 따른다.
  - 열지 못하면 주 창에 오류 대화(`설정 창을 열 수 없음`)를 보인다. 조용히 넘어가지 않는다.
  - 설정 창 안에는 `Shell` 문맥이 없어 `Ctrl+,`가 아무 일도 하지 않는다(보고서의 결정).
- 설정 뷰
  - `SettingsPanel`에 `Focusable`을 더했다. 기존 `FocusRegion`의 핸들을 준다. 접점 문서에 그 한 줄이 있다.
  - r2: `Presentation::status`가 Missing이면 "설정 파일 없음", LocationUnavailable이면 기존 문구(원인 포함)에 `with_default_appearance`가 " · 기본값 사용"을 붙인다. 붙이는 기준은 지금 Empty인 모양 항목(테마, UI 글꼴, 내용 글꼴)이다. 셋 다 비면 "기본값 사용", 일부면 "기본값 사용(그 항목 이름)", 없으면 붙이지 않는다. 위치 오류 뒤 메모리에 들어간 값을 기본값이라고 하지 않으려는 것이다.
  - 다른 문제(저장 안 됨, 잘못된 값 등)가 있으면 파일 문구를 맨 앞에 두고 함께 오류로 보인다. 깨짐·읽을 수 없음의 문구와 tone은 전과 같다. 접점 문서에 그 문장이 한 줄 있다.
- 다이어그램
  - `create(workspace, appearance, window, cx)`가 `for_workspace`로 패널을 만든다. 자리에서 `FocusRegion::new`를 만든다. 주석의 "셸이 가진 영역"을 고쳤다.
  - `Workspace`를 관찰해 보이는 문서가 바뀌면 `set_document`, 프로젝트가 바뀌면 새 프로젝트의 `SelectionModel`로 구독을 바꾼다. 문서는 `WeakEntity`로만 들고, 닫히면(놓이면) 비운다. 기존 `new`, `from_analysis`, `set_analysis`는 그대로다.
  - 낡음: 결과의 `stamp.editor_id()`가 지금 문서의 것과 다르면 "낡음(다시 읽기 전, 기준 rN)", 같으면 "낡음(기준 rN)"이다. N은 `Revision`의 `Display`다.
  - 주 목록과 상세 목록에 막대를 켰다.
- 원문 뷰와 탐색 뷰: `create`가 모양 객체를 받는다. 원문 줄 목록에 막대를 켰다. 그 밖의 동작은 그대로다.
- 시험
  - `assembly_tests.rs`(새 시험 10개): 시험 플랫폼에서 `initialize`를 그대로 부르고, 설정 폴더와 위치 오류는 `target\` 아래 가짜로 준다. 시작 순서, 상태 항목 문구, 두 창의 수명, `Ctrl+,`의 `Reload`와 포커스, 설정 창 키로 바꾼 모양이 주 창의 여러 패널 그리기에 닿는지, 조합 중 `Ctrl+,`, 지식 조회의 시작을 본다.
  - 기존 앱·닫기 시험 21개: 준비만 새 시작 순서(`tests::start`)로 바꿨다. 단정은 그대로임을 r1 이전 `main.rs`의 시험 모듈과 대조해 확인했다.
  - 원문·탐색의 `factory_shares_appearance_and_repaints_*`, 원문의 Page 키 시험, 다이어그램의 Workspace·낡음·막대 시험, 설정 뷰의 상태 시험 2개, 키트의 막대 없는 목록 시험.

### 변이 (review-3에서 하나씩 적용하고 그 패키지의 시험을 돌린 뒤 되돌렸다)

명령: `cargo test --locked -j 2 -p <패키지> --bin hbstudio` 또는 `--lib`. 변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37). 기다린 적은 없었다.

| # | 변이 | 결과 |
|---|---|---|
| M1 | 시작에서 `Reload`의 완료를 기다리지 않고 창을 연다 (결정 2) | 잡힘: `startup_loads_dark_twenty_before_the_first_main_paint`, `startup_without_settings_uses_defaults_without_creating_a_file` |
| M2 | 원문 패널 등록 줄이 자기 기본 모양 객체를 만들어 넘긴다 (결정 3) | 잡힘: `settings_keyboard_edits_update_both_windows_through_one_service` |
| M3 | 설정 상태 항목 등록 줄이 자기 기본 모양 객체를 만들어 넘긴다 (결정 3, 수용 기준 2) | **살아남음**(31개 통과). F1 |
| M4 | `Ctrl+,`를 다시 누르면 새 설정 창을 연다 (결정 4) | 잡힘: `settings_shortcut_reloads_each_open_and_focuses_one_window` |
| M5 | 열기·앞으로 가져오기에서 `Reload`를 보내지 않는다 (결정 4) | 잡힘: 같은 시험 |
| M6 | 주 창이 닫혀도 설정 창을 닫지 않는다 (결정 4) | 잡힘: `settings_close_keeps_main_and_main_close_removes_settings` |
| M7 | 새 설정 창이 패널에 포커스를 주지 않는다 (결정 4) | 잡힘: `settings_shortcut_reloads_each_open_and_focuses_one_window`, `settings_keyboard_edits_update_both_windows_through_one_service` |
| M17 | `Ctrl+,` 바인딩의 문맥을 없앤다 (수용 기준 3·10) | 잡힘: 28개. 키트의 등록 검사가 시작을 실패시킨다 |
| M18 | `Ctrl+,`를 `install_text_input_keymap` 뒤에 등록한다 (수용 기준 3·10) | 잡힘: `settings_shortcut_is_suppressed_by_a_real_composition_event` |
| M8 | 다이어그램이 `Workspace`를 관찰하지 않는다 (결정 6) | 잡힘: `workspace_switches_documents_and_projects_without_retaining_closed_documents` |
| M9 | 다시 읽기 전의 결과를 구분하지 않는다 (결정 7) | 잡힘: `stale_render_labels_distinguish_reload_even_when_revision_numbers_match` |
| M10 | 낡음의 revision을 Debug 꼴로 보인다 (결정 7) | 잡힘: 같은 시험 |
| M11 | 원문 줄 목록의 막대를 끈다 (결정 8) | 잡힘: `scrollbar_page_keys_move_selection_without_changing_source_commands`, `factory_shares_appearance_and_repaints_list_and_input` |
| M12 | 다이어그램 상세 목록의 막대를 끈다 (결정 8) | 잡힘: `scrollbars_page_keys_and_alt_case_keys_keep_separate_navigation` |
| M13 | 키트 `VirtualList`의 Page 키 갈래에서 막대 조건을 지운다 (결정 9) | 잡힘: `list_without_scrollbar_ignores_page_keys` |
| M14 | 설정 파일 없음의 상태 문구를 r1의 것으로 되돌린다 (fix-r2) | 잡힘: `missing_status_tracks_defaults_and_successful_save` |
| M15 | 위치 조회 실패의 상태 문구에 기본값 사용을 붙이지 않는다 (fix-r2) | 잡힘: `location_error_status_tracks_only_defaults_still_applied_in_memory` |
| M16 | 기본값 사용을 지금 Empty인 항목과 상관없이 붙인다 | 잡힘: 위의 두 시험 |
| M19 | 탐색 `create`가 받은 모양 객체 대신 자기 기본 모양 객체를 만든다 (결정 3) | 잡힘: `factory_shares_appearance_and_repaints_rows_and_input` |

살아남은 M3 말고는 모두 컴파일되었고 시험의 단정이나 시작 실패로 잡혔다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | `startup_loads_dark_twenty_before_the_first_main_paint`(창이 돌아올 때 이미 dark/20, 첫 셸 그리기의 상태줄 높이·색), `startup_without_settings_uses_defaults_without_creating_a_file`("설정 파일 없음 · 기본값 사용", 파일 미생성), `startup_broken_settings_keeps_cause_and_defaults`, `startup_location_error_keeps_cause_and_defaults`, 설정 뷰의 상태 시험 2개. 시작 시험마다 지식 조회 0회를 단정한다. M1·M14·M15·M16 |
| 2 | 확인됨(시험 공백 하나) | `settings_keyboard_edits_update_both_windows_through_one_service`: 셸, 탐색, 원문, 슬롯, 다이어그램, 지식 상태 항목, 설정 창의 그리기가 바뀐 값이다. 원문·탐색의 `factory_shares_appearance_*`. M2·M19. 설정 상태 항목의 그리기는 시험이 보지 않는다(F1, M3) |
| 3 | 확인됨 | `settings_shortcut_reloads_each_open_and_focuses_one_window`, `settings_close_keeps_main_and_main_close_removes_settings`, `settings_shortcut_is_suppressed_by_a_real_composition_event`. 셸은 바뀌지 않았고 셸 시험 11개가 통과한다. M4~M7·M17·M18. `Reload`가 "한 번"인지는 관찰 1 |
| 4 | 확인됨 | 코드: `initialize`가 service를 하나 만들어 `initialize_workspace`(모양 연결, 설정 창, 상태 항목)와 지식 공급에 같은 entity를 넘긴다. 시험: 설정 창의 편집이 주 창의 모양과 디스크에 닿는다 |
| 4-1 | 확인됨 | `close::tests`의 14개가 준비만 바꾸고 단정 그대로 통과한다(diff 확인). `closing_settings_discards_unconfirmed_path_input` |
| 5 | 확인됨 | `project_open_starts_injected_knowledge_and_updates_registered_status`: 조회 0회 → 프로젝트 → 조회 중 → 세 응답 → 불러옴·대역·연동 미검증. `with_backend`, 프로세스 없음 |
| 6 | 확인됨 | 등록(`assert_registered_panel_paint`의 중앙 탭 전환), `workspace_switches_documents_and_projects_without_retaining_closed_documents`. M8 |
| 7 | 확인됨 | `stale_render_labels_distinguish_reload_even_when_revision_numbers_match`: 다시 읽기는 같은 `OpenDocument`에 새 Editor를 둔다. 둘 다 r0이어도 `editor_id`로 가른다. Debug 글자가 없다. M9·M10 |
| 8 | 확인됨 | 원문 `scrollbar_page_keys_move_selection_without_changing_source_commands`, 다이어그램 `scrollbars_page_keys_and_alt_case_keys_keep_separate_navigation`. M11·M12 |
| 9 | 확인됨 | `list_without_scrollbar_ignores_page_keys`. 보고서의 변이와 따로 이 리뷰에서도 M13 |
| 10 | 확인됨 | 등록 순서(코드), 기존 `explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection`, `startup_protects_shell_bindings_only_while_input_is_composing`. M17·M18 |
| 11 | 확인됨 | 보고서의 15분 점검표. 실행 명령 한 줄, 설정·파일 상태·지식 대역·문서와 닫기·막대와 DPI. 위치 조회 실패는 창 없는 시험으로만 봤다고 적었다 |
| 12 | 확인됨 | 보고서의 시험 수와 시간, gate 시간. 이 리뷰의 gate PASS, 경로 24개 허용 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbstudio/src/assembly_tests.rs`의 `settings_keyboard_edits_update_both_windows_through_one_service`(와 `assert_registered_panel_paint`). 어긴 요구: 수용 기준 2("상태 표시줄 항목의 그리기가 모두 새 값이다(그리기 기록)"), TS-1.
   실패 방식: 설정 상태 항목(`SettingsStatus`)이 창의 모양 객체 대신 따로 만든 기본 모양 객체를 써도 시험이 모두 통과한다.
   - 변이 M3: `assembly.rs`의 설정 상태 항목 등록 줄에서 `UiAppearance::defaults`로 새 객체를 만들어 넘겼다. 그러면 설정을 dark·UI 21로 바꿔도 그 항목만 기본 테마와 16px로 그려진다. 그래도 hbstudio 시험 31개가 통과한다.
   - 그리기를 보는 상태 항목은 지식 항목(`knowledge-details-*`)뿐이다. 셸 상태줄의 높이와 배경은 셸이 그린 것이라 설정 항목의 모양 객체를 가리지 못한다.
   - 지금 코드는 같은 객체를 넘긴다(읽어서 확인). 회귀를 막는 단정이 없다는 결함이다.

## 이전 결함의 상태

첫 리뷰라 없음(r1은 막힘 보고).

## 지시서의 문제

없음. v1이 상태 표시를 막은 것은 fix-r2와 brief-v2가 이미 바로잡았다.

관찰(결함 아님)
1. 수용 기준 3의 "`Reload`가 한 번씩"은 코드에서 요청마다 한 번이다. 시험은 열기·앞으로 가져오기 뒤 디스크의 새 값이 보이는 것으로 `Reload`가 나간 것을 본다. 두 번 보내도 시험은 통과한다. 겉으로 드러나는 차이는 없다.
2. 설정 창 안에는 `Shell` 문맥이 없어 `Ctrl+,`가 아무 일도 하지 않는다. 지시서가 개발자에게 맡긴 결정이고 보고서와 시험에 적혀 있다.
3. 설정 창은 자기 `UiAppearance`를 따로 두고, 패널이 다는 `SettingsAppearance`로 같은 service를 따른다. 창마다 OS 밝기 통지를 받으려는 결정이다. 두 창이 함께 바뀌는 것은 시험이 본다.
4. 파일은 있으나 모양 키가 없는 경우(`{}`)의 상태 항목은 "설정 · 저장 요청 없음"이고 기본값 사용을 따로 적지 않는다. 지시서와 fix-r2가 요구한 것은 파일 없음과 위치 조회 실패뿐이다. 설정 화면의 항목 줄은 빈 값을 보인다.
5. 시작 실패(서비스가 닫힌 `Reload`, 창 열기 실패)는 전과 같이 stderr와 종료 코드로 끝난다. 릴리스 빌드는 창 없는 실행이라 사용자에게는 보이지 않는다. 이번에 생긴 꼴은 아니다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 첫 프레임, 두 창의 앞으로 오기와 포커스, 한글 IME 조합, 높은 DPI, 막대 끌기 | 시험 플랫폼만 썼다. 실행 파일을 띄우지 않았다(지시서). 보고서의 15분 점검표가 사용자 확인 필요로 넘긴다 |
| 실제 hilbench와 대역 실행 파일의 지식 조회 | 이 PC에 설치본이 없다. 시험은 `KnowledgeSupply::with_backend`의 가짜 응답이다. 분류·대표 시간(P11)은 연동 미검증이다 |
| 실제 사용자 폴더의 설정 위치(known folder) | 시험은 `target\` 아래 폴더와 가짜 위치 오류를 넘긴다. 실제 위치를 읽지 않았다 |
| 성능 목표 | 재지 않았다. 시작 경로에 포그라운드 IO가 없음을 코드로만 봤다 |

## gate 출력

시험 병합 트리(main a47b624 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t103r2-gate.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 9fba2597e92f97cca0088975484ea7750d3624ba HEAD
> git merge-base --is-ancestor a47b6246d6064db648707e5b38d158a45d8a7e11 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T103-assembly-2\brief-v2.md; change-base=a47b6246d6064db648707e5b38d158a45d8a7e11
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
...
Running unittests src\main.rs (target\debug\deps\hbstudio-469f7f908ab095d7.exe)
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.15s
Running unittests src\lib.rs (target\debug\deps\hbs_view_settings-a8dc8f9145ced3d9.exe)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.31s
Running unittests src\lib.rs (target\debug\deps\hbs_view_diagram-f42ccf63a04b5d2c.exe)
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s
Running unittests src\lib.rs (target\debug\deps\hbs_view_source-b3995f3a6502740e.exe)
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.94s
Running unittests src\lib.rs (target\debug\deps\hbs_view_explorer-301ed3d623c95b0c.exe)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s
Running unittests src\lib.rs (target\debug\deps\hbs_ui-42f68a5343287587.exe)
test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.72s
...
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok
test completed_shapes_are_saved_before_each_cli_and_mcp_wait ... ok
...
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-133c27a2793243328539b14109d73b70.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 24 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate_exit=0 seconds=470`.
