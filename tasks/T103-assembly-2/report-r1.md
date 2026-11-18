# T103 r1 보고
- Instruction-Rev: 13
- task: T103-assembly-2 | round: 1 | status: blocked
- branch: task/T103-assembly-2 | commit: aefbb8b49f8edc9b7ba53515264ca28eac32db20 | gate: FAIL

## 변경 요약

허용 범위의 구현과 추가 UI 진단 196개를 완료했다. **수용 기준 1의 설정 파일 없음·기본값 사용 상태 표시줄 문구가 남아 blocked다.** 기존 설정 뷰의 표시 로직을 고쳐야 하지만 이번 범위는 포커스 표면 추가만 허용한다. **최종 gate는 FAIL**이며, 변경하지 않은 대역의 probe 시험에서 Windows Job 대기가 시간 초과됐다. 원인은 미확정이다.

- 백그라운드 known folder 조회 → 단일 SettingsService 생성 → Reload 완료 → 첫 주 창 순서로 조립했다.
- 주 창의 UiAppearance와 SettingsAppearance를 먼저 만들고, 같은 appearance를 원문·탐색·슬롯·다이어그램·두 상태 항목의 factory에 전달한다.
- 같은 settings와 Workspace로 KnowledgeSupply를 만들고 유지한다. 시작 때 조회하지 않고 프로젝트 열기 사건이 조회를 시작한다.
- Ctrl+,로 SettingsPanel을 뿌리로 가진 설정 창 하나를 열거나 앞으로 가져온다. 매 요청에 Reload를 한 번 보내고 공개 Focusable로 포커스를 준다.
- 다이어그램 중앙 탭은 Workspace의 문서·프로젝트 선택을 따른다. 문서 해제 시 참조·구독·파생 표시를 놓는다.
- Revision의 Display를 쓰고 editor_id로 재읽기 전 결과를 구분한다. 같은 Editor는 “낡음(기준 rN)”, 다른 Editor는 “낡음(다시 읽기 전, 기준 rN)”이다.
- 원문 주 목록, 다이어그램 주·상세 목록에 막대를 켰다. Page 키와 기존 Alt 키를 검사하고, 막대 off 회귀시험 및 조건 삭제 변이를 확인했다.

## 수용 기준별 근거

| 기준 | 근거와 결과 |
|---|---|
| 1 시작 | startup_loads_dark_twenty_before_the_first_main_paint: 창 반환 전 dark/20 적용, 셸 상태줄 첫 그리기 높이·색. startup_broken_settings_keeps_cause_and_defaults와 startup_location_error_keeps_cause_and_defaults: 원인·기본값. startup_without_settings_uses_defaults_without_creating_a_file: 부재·기본값·파일 미생성. **Missing 상태줄 문구는 미충족.** 시작 조회 0회도 확인한다. |
| 2 모양 | settings_keyboard_edits_update_both_windows_through_one_service: 설정 창 키로 dark/UI20→light/UI21, 셸·설정 창·원문·탐색·슬롯·다이어그램·지식 항목의 실제 그리기 치수/배경. 두 factory_shares_appearance_and_repaints 시험은 같은 entity와 UI/내용 글꼴의 목록·입력 그리기. 설정 상태 항목은 같은 appearance 전달, 셸 상태줄 그리기 및 기존 설정 뷰 시험을 함께 근거로 둔다. |
| 3 설정 창 | settings_shortcut_reloads_each_open_and_focuses_one_window: 외부 파일 변경 후 열기/앞으로 요청마다 Reload, 같은 창, 포커스·Tab. settings_close_keeps_main_and_main_close_removes_settings: 창 수명. settings_shortcut_is_suppressed_by_a_real_composition_event: 실제 시험 플랫폼 키 사건과 한글 조합. |
| 4 단일 service | production initialize에서 한 번 생성해 모양 연결·설정 창·지식 공급자에 같은 Entity 전달. 설정 창 변경이 주 창·디스크에 반영되는 시험과 지식 주입 시험. |
| 4-1 닫기 | 기존 close::tests의 시나리오와 assertion 유지. 준비만 target 아래 설정 위치→Reload→주 창으로 변경. closing_settings_discards_unconfirmed_path_input은 미확정 설정 입력 폐기·주 창 유지를 검사한다. |
| 5 지식 | project_open_starts_injected_knowledge_and_updates_registered_status: 조회 0회→프로젝트 삽입→조회 중→세 응답→불러옴/대역/연동 미검증. K 공유 fixture와 with_backend만 사용한다. |
| 6 다이어그램 | 실제 셸 탭 전환·active ID·그리기. workspace_switches_documents_and_projects_without_retaining_closed_documents: 문서 교체·닫기·프로젝트 선택 교체·엔터티 해제. |
| 7 낡음 | stale_render_labels_distinguish_reload_even_when_revision_numbers_match: 재읽기 전후 r0가 같아도 editor_id로 구분, render 상태 문구에 Debug 표기 없음. |
| 8 막대/키 | 원문의 scrollbar_page_keys_move_selection_without_changing_source_commands, 다이어그램의 scrollbars_page_keys_and_alt_case_keys_keep_separate_navigation. Page 왕복·원문 불변·Alt 이동·상세 목록 분리. |
| 9 막대 off | list_without_scrollbar_ignores_page_keys: 중간 선택·오프셋·viewport·행 경계 불변. 막대 조건 삭제 변이에서 50→43 선택 변경으로 실패. |
| 10 등록 | 모든 앱/셸/뷰 바인딩 뒤 install_text_input_keymap. 기존 시작 키 시험 및 새 IME 사건 시험. 셸은 변경하지 않았다. |
| 11 사용자 확인 | 아래 15분 점검표. 실제 창·OS 입력·IME·DPI는 실행하지 않았다. |
| 12 검증/범위 | 최종 gate FAIL(517.227초, 499 PASS/1 FAIL). 추가 UI 진단 196 PASS(148.441초). 변경 22개 경로를 허용 목록과 대조했고 작업 트리는 깨끗하다. 아래 검증 상세 참조. |

## 설계 결정과 이유

1. 셸 factory 서명은 그대로 두고 주 창 콜백에서 appearance를 만든 뒤 Registry를 구성한다. 고정 ID의 등록 오류는 프로그램 불변식 오류이며 다른 Registry로 대체하지 않는다.
2. 설정 창에는 별도 UiAppearance 하나를 만들고 같은 service를 따른다. 각 창의 OS appearance 통지를 받는다. 주 창은 SettingsAppearance 연결을 유지하고 설정 창은 기존 SettingsPanel의 내부 연결만 쓴다.
3. 설정 창 banner는 “설정”이다. 견본 격리 안내를 넣지 않았다. 설정 창에는 Shell 문맥이 없어서 Ctrl+,는 미바인딩이다. 검색·Escape·Ctrl+W 등의 설정 창 2차 기능은 추가하지 않았다.
4. CloseGuard 생성·원문 전달·native 요청·메뉴 종료 연결은 유지했다. 주 창 닫힘 뒤 defer에서 보관한 설정 창만 닫고, 마지막 창 닫힘에서 앱이 종료된다. 설정 창만 닫으면 앱과 service는 유지된다.
5. 실행 파일에 render나 파일 IO를 추가하지 않았다. known_folders와 설정 읽기·쓰기는 기존 모델을 호출한다. 파일 생성은 target 아래 시험 fixture뿐이다.
6. 기존 main 시험은 src/tests.rs로 옮겼다. 기존 앱/닫기 fixture의 준비만 비동기 시작으로 바꿨다. 원문·탐색 fixture는 기존 new 대신 수정한 create를 거친다. 기존 assertion 및 다이어그램 기존 기대값은 유지했다.

## gate 출력

최종 명령:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T103-assembly-2\brief.md
```

최종 gate **FAIL**, 517.227초. 입력·툴체인·형식·전체 clippy는 통과했다. 시험은 499개 통과/1개 실패, 완료된 시험 묶음 실행 시간 합계 275.15초다. UI 시험 및 의존성·경로 단계 전에 중단됐다. 수용 12의 gate PASS는 미충족이다.

실패 부분과 마지막 요약 원문:

```text
---- completed_shapes_are_saved_before_each_cli_and_mcp_wait stdout ----

thread 'completed_shapes_are_saved_before_each_cli_and_mcp_wait' (51104) panicked at crates\hbs_hilbench_double\tests\support\job_object.rs:69:5:
assertion `left != right` failed: Windows test Job: 대기 작동이 시간 초과되었습니다. (os error 258)
  left: 0
 right: 0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    completed_shapes_are_saved_before_each_cli_and_mcp_wait

test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.05s

error: test failed, to rerun pass `-p hbs_hilbench_double --test probe`
[gate] FAIL [tests]: cargo failed (exit 101)
```

이전 gate(1,250.599초)는 같은 미변경 패키지의 every_scenario_runs_all_five_queries_against_independent_contract_expectations에서 60초 제한(실제 60.2247751초, 자식 exit 99)에 실패했다. 최종 실행에서는 이 계약 묶음 7개가 18.36초에 통과했고, 별도의 probe 시험이 위와 같이 실패했다. 두 시간 초과의 원인은 미확정이며 제한을 늘리거나 시험을 제외하지 않았다.

추가 진단(정식 gate를 대체하지 않음)은 **196개 PASS**, 시험 실행 시간 합계 31.13초, 컴파일 포함 148.441초다. 신규 시험은 17개(조립 10, 다이어그램 3, 원문 2, 탐색 1, 키트 1)다. 기존 앱/닫기 시험 21개의 assertion을 바꾸지 않고 통과했다.

```powershell
cargo test --locked --offline --all-features -j 2 -p hbstudio -p hbs_ui -p hbs_view_diagram -p hbs_view_source -p hbs_view_explorer -p hbs_view_settings -p hbs_shell
```

| 진단 시험 묶음 | 수 | 실행 시간 |
|---|---:|---:|
| hbs_shell | 11 | 1.08초 |
| hbs_ui | 78 | 1.47초 |
| gallery 예제 | 1 | 0.59초 |
| hbs_view_diagram | 20 | 1.74초 |
| diagram 예제 | 1 | 0.10초 |
| hbs_view_explorer | 23 | 2.08초 |
| hbs_view_settings | 6 | 3.89초 |
| settings 예제 | 1 | 0.04초 |
| hbs_view_source | 21 | 5.64초 |
| hbstudio(기존 21 + 신규 10) | 31 | 14.32초 |
| region_focus | 3 | 0.18초 |

첫 추가 진단은 667.924초였고, 새 시험 9개가 루트 Shell을 빌린 상태에서 draw를 호출해 재진입 오류를 냈다. 시험 코드의 draw 세 곳을 VisualTestContext의 window 문맥으로 옮겼다. 검증 조건과 제품 코드는 이 수정에서 바뀌지 않았고 위 재실행에서 모두 통과했다.

최종 실행 파일 빌드도 PASS: cargo build --locked --offline -j 2 -p hbstudio, 42.673초(cargo 출력 42.45초). 산출물은 target/debug/hbstudio.exe이며 실행하지 않았다.

변이 검증 핵심 원문:

```text
assertion `left == right` failed: pageup changed selection
  left: Some(43)
 right: Some(50)

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 77 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p hbs_ui --lib`
```

정상 시험 1개 PASS(0.04초). list.rs의 Page 키 갈래에서 if self.scrollbar.is_some()만 제거하고 finally에서 원래 바이트를 복원했다. 이 제품 파일은 커밋 변경에 없다. baseline_exit=0, mutant_exit=101, 두 실행 전체 80.061초.

## 접점

- SettingsPanel: Focusable을 추가했다. 기존 FocusRegion의 핸들을 반환하며 설정 접점 문서에는 설명 한 줄만 더했다. 설정 창 조립 시험이 진입·Tab 소비자 fixture다.
- 원문·탐색 create는 (workspace, appearance, window, cx)를 받는다. README와 호출부를 맞췄다.
- 다이어그램 create도 같은 인자를 받고 내부에서 FocusRegion을 만든다. 기존 new/from_analysis/set_analysis 표면은 유지했다.
- 셸과 모델 계층의 공개 접점은 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

**수용 1의 Missing 상태 표시줄 문구가 남았다.** hbs_view_settings/src/presentation.rs의 Presentation::status는 Broken/Unavailable/LocationUnavailable만 파일 문제에 넣고 Missing은 제외한다. Missing + SaveState::Unchanged이면 SettingsStatus는 “설정 · 저장 요청 없음”을 표시한다. 설정 창에는 파일 없음·기본값이 보이지만 이는 상태 표시줄을 요구한 수용 기준을 대신하지 못한다.

지시서는 설정 뷰를 “설정 창에 처음 포커스를 줄 공개 표면을 더하기만”으로 제한하며, 범위 밖에 “설정 화면의 포커스 표면 밖의 변경”을 명시했다. AGENTS 7절은 범위 밖 수정이 필요하면 멈추고 보고하도록 한다. 따라서 이 표시 로직을 바꾸거나 서비스 상태를 위조하거나 대체 렌더를 만들지 않았다. 해당 요구를 시험이 통과했다고 쓰지 않는다. 위치 조회 실패의 원인은 보이지만 상태줄에 기본값 사용을 명시하는 것도 기존 표시 정책이므로 함께 검토할 항목이다.

최종 gate의 probe 시험 실패도 남았다. hbs_hilbench_double은 이번 변경에 없고 수정 가능 경로도 아니다. 정식 gate의 의존성·경로 단계는 미실행이며, 추가 UI 진단을 gate PASS로 대체하지 않는다.

### 사용자 확인 필요 — 15분

개발자는 실행하지 않았다. 사용자가 worktree에서 실행할 명령:

```powershell
& .\target\debug\hbstudio.exe
```

1. **3분 — 설정:** Ctrl+,로 별도 창을 열고 다시 눌러 같은 창이 앞으로 오는지 본다. Tab으로 테마·UI/내용 글꼴을 바꾸어 모든 탭과 두 창의 반영을 확인한다. 설정 창을 닫아도 주 창은 남아야 한다. 확정하지 않은 경로 입력은 설정 창을 닫으면 사라진다.
2. **2분 — 오류:** 설정 화면이 보여 주는 파일의 원본을 보관하고 구문을 깨뜨린 뒤 Ctrl+,로 다시 읽는다. 원인·기본값·변경 차단을 확인하고 원본을 복구한다. 파일 없음 상태줄 표시는 위 미충족 항목이다.
3. **4분 — 지식 대역:** 개발용 대역을 시험 폴더의 hbs_hilbench_double-classified.exe로 복사해 설정 1에 지정한다(T078, 대역 README P11). 대역 폴더의 fixtures/classified.csv도 시험 폴더로 복사해 연다. 불러옴·대역 classified·연동 미검증, 다이어그램/슬롯의 분류·대표 시간을 본다. 정상 시나리오 hbs_hilbench_double.exe로 바꾸면 미제공 분류가 제공 안 됨으로 돌아가는지 본다. 잘못된 시험 경로는 사용 불가·지식 없음·이유를 보여야 한다. 상세의 실행 파일·시각·타임아웃 없음과 키보드 재조회 중 대역 표시 유지도 본다. 실제 hilbench를 찾거나 실행하지 않는다.
4. **3분 — 문서/닫기:** 다이어그램 탭, 원문과 공유 선택, 편집 뒤 낡음과 재읽기 뒤 “다시 읽기 전”을 확인한다. 미저장 문서에서 X·메뉴 종료를 각각 확인한다. 주 창이 닫기 확인을 통과하면 설정 창도 닫혀야 한다.
5. **3분 — 막대/DPI:** 원문·다이어그램 주/상세 목록의 막대 끌기와 PageUp/PageDown을 확인한다. 높은 DPI·좁은 창에서 글자·상태줄·툴팁·상세의 겹침과 포커스를 본다.

시험 플랫폼의 그리기·포커스는 실제 Windows의 시각 품질이나 IME 검증을 대신하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

hbstudio 일반 경로 의존에 hbs_view_settings/hbs_view_knowledge/hbs_view_diagram 세 개를 추가했다. Cargo.lock은 hbstudio 의존 목록 세 줄만 바뀌었다. 새 외부 패키지·workspace 패키지·dev 의존은 없다. 지식 시험은 기존 hbs_project/fixtures/knowledge.rs를 재사용한다.

이번 작업에서 외부 구현을 새로 복사하지 않았다. 기존 종료 콜백의 Apache-2.0 예제 출처를 유지했다. 공개 GPUI API는 고정 zed e8bc16acee5ae1937600d571d441c4b5d7b0d288의 Apache-2.0 gpui 소스만 참고했다. hbstudio/NOTICE.md에 app.rs/async_context.rs/window.rs 사용을 추가하고 기존 라이선스 사본을 유지했다. GPL 모듈은 읽거나 의존하지 않았다.

## "연동 미검증"으로 둔 가정

새 가정은 없다. K의 대역·프로필·분류 출처와 연동 미검증을 그대로 소비한다. 기본 위치의 known folder 해석, 파일 있음과 실행/호환 검증의 구별, P11 제안 계약의 미검증 상태를 확인된 사실로 올리지 않았다. 대역 미선언을 실제 hilbench 확인으로 해석하지 않았다.

## 매니저에게 요청

수용 1 완료를 위해 SettingsStatus/Presentation::status의 Missing 표시와 해당 뷰 회귀시험을 수정할 수 있도록 범위를 열어 달라. 최소 변경은 파일 없음·기본값 사용을 기존 상태 항목에 표시하는 것이다. 위치 조회 실패의 기본값 사용 문구도 함께 범위를 정해 달라. 범위 승인 또는 수용 기준 정정 전에는 완료로 판정할 수 없다. 별도로 미변경 hbs_hilbench_double의 Windows Job/probe 및 계약 시험 시간 초과 원인을 담당 트랙에서 확인해 달라. 최종 gate PASS도 필요하다.

## 사용자 지시

> [dev-b] T103 r1: D:\hbstudio-wt\coord\tasks\T103-assembly-2\brief.md를 읽고 수행
