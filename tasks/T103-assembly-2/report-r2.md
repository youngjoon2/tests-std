# T103 r2 보고
- Instruction-Rev: 13
- task: T103-assembly-2 | round: 2 | status: done
- branch: task/T103-assembly-2 | commit: 0850a2bb93dd562c2f8b7a597b0c05f290c21794 | gate: PASS

## 변경 요약

r1의 설정 상태 표시 막힘을 brief-v2/fix-r2의 허용 범위에서 해결했다. r1 커밋 aefbb8b49f8edc9b7ba53515264ca28eac32db20 위에 이어서 작업했으며 rebase하지 않았다.

- 기존 SettingsStatus가 서비스의 Missing을 “설정 파일 없음 · 기본값 사용”으로 표시한다. 파일 없음 자체는 정보 아이콘이다.
- LocationUnavailable은 기존 “설정 파일 사용 불가(위치를 알 수 없음)”와 서비스의 원인을 유지하며 기본값 사용을 함께 표시한다.
- 파일 상태가 남아 있어도 메모리에 변경값이 적용될 수 있으므로, 기본값 안내는 현재 Empty인 모양 항목만 따른다. 일부만 비었으면 해당 항목명을 적고, 모두 값이 있으면 기본값 안내를 빼며 원인·저장 실패는 유지한다.
- 최초 저장 중의 “저장 중”과 저장 성공 뒤의 “저장됨”도 유지한다. 서비스 상태를 위조하거나 별도 상태 그리기를 추가하지 않았다.
- 설정 뷰 회귀 시험 2개를 추가하고 기존 시작 시험 2개를 보강했다. 설정 접점 문서는 허용된 상태 표시 문장 한 줄만 추가했다.

이번 회차의 변경 파일은 설정 뷰 presentation.rs/tests.rs, 실행 파일 assembly_tests.rs, 설정 접점 문서의 네 개다. 대역·감독 시간 한도는 변경하지 않았다. 최종 gate는 PASS다. 전체 시험 1,249개 통과, 실패·무시 0개이며 r1의 두 대역 시간 초과는 재현되지 않았다.

## 수용 기준별 근거

아래는 r1 구현을 포함한 전체 수용 기준이다. 시험은 실제 창을 열지 않는 GPUI TestPlatform이며, 실제 Windows의 시각 품질로 확대 해석하지 않는다.

| 기준 | 근거 |
|---|---|
| 1 시작 | startup_loads_dark_twenty_before_the_first_main_paint: 첫 창 전에 dark/UI20 로드, 첫 셸 그리기의 치수·색. startup_without_settings_uses_defaults_without_creating_a_file: Missing, 파일 미생성, 등록된 SettingsStatus의 파일 없음·기본값 사용을 검증하도록 r2 보강. startup_broken_settings_keeps_cause_and_defaults는 원인·기본값·원문 보존. startup_location_error_keeps_cause_and_defaults는 원인과 기본값 안내를 r2에서 함께 검증. 시작 지식 조회 0회도 확인한다. |
| 2 모양 | settings_keyboard_edits_update_both_windows_through_one_service: 두 창·셸·원문·탐색·다이어그램·슬롯·지식 항목의 변경된 그리기. 원문·탐색 factory_shares_appearance_and_repaints는 동일 entity와 UI/내용 글꼴을 검증. 설정 항목도 동일 appearance를 소비한다. |
| 3 설정 창 | settings_shortcut_reloads_each_open_and_focuses_one_window: 열기/앞으로 요청마다 Reload, 창 하나, 진입 포커스·Tab. settings_close_keeps_main_and_main_close_removes_settings: 창 수명. settings_shortcut_is_suppressed_by_a_real_composition_event: 시험 플랫폼의 실제 조합 사건. 셸은 변경하지 않았다. |
| 4 단일 service | initialize가 SettingsService를 하나 만들고 설정 창·모양 연결·지식 공급에 같은 Entity를 전달한다. 설정 편집과 지식 주입 시험이 이를 소비한다. |
| 4-1 닫기 | 기존 close::tests의 시나리오와 assertion 유지. 준비만 비동기 시작 순서로 변경했다. closing_settings_discards_unconfirmed_path_input은 설정 창의 미확정 입력 폐기를 검증한다. |
| 5 지식 | project_open_starts_injected_knowledge_and_updates_registered_status: with_backend로 조회 0회→프로젝트 열기→조회 중→불러옴·대역·연동 미검증. 실제 프로세스 없음. |
| 6 다이어그램 | 중앙 탭 등록·실제 셸 탭 전환·그리기. workspace_switches_documents_and_projects_without_retaining_closed_documents: 보이는 문서·프로젝트·공유 선택 교체 및 문서 엔터티 해제. |
| 7 낡음 | stale_render_labels_distinguish_reload_even_when_revision_numbers_match: 같은 r0 번호여도 editor_id로 재읽기 전을 구분하고 Debug 표기를 거절한다. |
| 8 막대/키 | 원문 scrollbar_page_keys_move_selection_without_changing_source_commands, 다이어그램 scrollbars_page_keys_and_alt_case_keys_keep_separate_navigation: 막대·Page 키·원문 불변·기존 Alt 이동·상세 목록 분리. |
| 9 막대 off | list_without_scrollbar_ignores_page_keys. r1에서 조건 삭제 변이의 실패(선택 50→43)와 복원 뒤 통과를 확인했다. r2에서 키트 제품 코드를 건드리거나 변이를 반복하지 않았다. |
| 10 등록 | 모든 앱·셸·뷰 등록 뒤 install_text_input_keymap. 기존 초기화·IME 시험. |
| 11 사용자 확인 | 아래 15분 점검표. 실제 입력·화면 읽기·실행 파일 실행은 하지 않았다. |
| 12 검증/범위 | 최종 gate PASS, 434.709초. 시험 1,249 PASS/0 FAIL/0 ignored, 완료된 시험 결과 줄의 실행 시간 합계 162.56초. 의존성·라이선스·경로 검사 통과. 전체 변경 24개 경로가 허용 범위이며 r2 커밋은 네 파일이다. |

r2 회귀 시험:

- missing_status_tracks_defaults_and_successful_save: 실제 Reload의 Missing 안내·파일 미생성, 실제 서비스 Saving 게시의 적용값·저장 중, Ready/저장됨 전환, 파일 제거 후 재읽기의 Missing 안내를 검증한다.
- location_error_status_tracks_only_defaults_still_applied_in_memory: 위치 원인·초기 기본값·일부 기본값·모두 메모리 값인 상태·저장 안 됨·재읽기 후 기본값 복귀를 검증한다.
- 두 시험을 r1 제품 코드로 실행하면 각각 누락된 문구의 assertion에서 실패한다. 수정 코드의 설정 뷰 시험 8개는 모두 통과했다.

## 설계 결정과 이유

1. r1의 시작·창 조립은 유지했다. known folder 조회와 설정 읽기는 백그라운드이며, Reload 완료 뒤 첫 주 창을 연다. 지식 공급은 프로젝트 열기에 반응한다.
2. 주 창 콜백에서 appearance와 SettingsAppearance를 만든 다음 Registry를 구성해 셸 factory 서명을 유지한다. 같은 appearance를 원문·탐색·슬롯·다이어그램·상태 항목에 전달한다. 설정 창에는 별도 appearance 하나를 두고 같은 SettingsService를 따르게 했다.
3. 설정 창 banner는 “설정”이다. Focusable로 진입하고 Ctrl+,는 Shell 문맥에만 등록한다. 설정 창 안의 Ctrl+,는 미바인딩이다. 주 창이 닫기 확인을 통과하면 보관한 설정 창도 닫힌다. 설정 창만 닫으면 앱·service는 유지한다.
4. r2의 표시 변경은 SettingsStatus의 기존 Presentation::status에 한정했다. Missing은 정보성 상태, LocationUnavailable은 원인이 있는 오류로 유지한다. 다른 저장 오류가 있으면 파일 상태와 함께 오류로 표시한다.
5. “기본값 사용”은 파일 상태만으로 결정하지 않는다. 서비스가 위치 오류 뒤에도 메모리 편집을 허용하는 계약 때문에 Empty인 테마·UI 글꼴·내용 글꼴만 검사한다. 파일 IO·다른 위치·서비스 상태 변경은 추가하지 않았다.
6. 기존 시험의 기대를 완화하거나 바꾸지 않았다. r2는 r1 시작 시험의 미충족 주석을 실제 문구 assertion으로 대체하고 위치 오류 assertion을 추가했다. 새 뷰 시험 fixture는 가짜 위치 오류를 주입할 수 있게 확장했다. r1의 닫기/시작 시험 준비 변경과 원문/탐색 생성자 인자 변경은 r1 보고와 같다.

## gate 출력

최종 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T103-assembly-2\brief-v2.md
```

최종 gate PASS, 434.709초. 입력·툴체인·형식·clippy·전체 시험·의존성·라이선스·경로 검사가 모두 통과했다. 시험 결과 127개 줄의 합계는 1,249 PASS/0 FAIL/0 ignored이며, 각 결과 줄의 시험 실행 시간 합계는 162.56초다(빌드·doctest 컴파일 시간과 구별). cargo의 전체 시험 빌드 출력은 3분 31초였다. 실패 출력은 없다. 마지막 요약부 원문:

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 24 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

추가 진단(정식 gate를 대체하지 않음):

- r1 제품 코드 + 새 회귀 시험 2개: 의도한 실패, 0 PASS/2 FAIL, 시험 0.09초, 컴파일 포함 26.504초. 원래 수정 파일 바이트를 finally에서 복원했다.
- 수정 제품 코드의 설정 뷰 전체: 8 PASS, 시험 3.50초, 컴파일 포함 34.329초.
- 최초 gate 시도는 병렬 읽기 검토가 발견한 최초 저장 중 표시를 보완하기 위해 clippy 단계에서 중단했다. 최종 gate는 보완 뒤 새로 실행한 결과다.
- 실행 파일 빌드 PASS: cargo build --locked --offline -j 2 -p hbstudio, 19.062 초(cargo 출력 18.91초). target/debug/hbstudio.exe를 갱신했으며 실행하지 않았다.

회귀 실패의 핵심 원문:

```text
---- tests::missing_status_tracks_defaults_and_successful_save stdout ----
assertion `left == right` failed
  left: "설정 · 저장 요청 없음"
 right: "설정 파일 없음 · 기본값 사용"

---- tests::location_error_status_tracks_only_defaults_still_applied_in_memory stdout ----
assertion `left == right` failed
  left: "설정 파일 사용 불가(위치를 알 수 없음): FAKE settings location unavailable"
 right: "설정 파일 사용 불가(위치를 알 수 없음): FAKE settings location unavailable · 기본값 사용"

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.09s
```

r1의 두 대역 시험 모두 최종 gate 안에서 통과했다. fix-r2의 별도 실행 조건(그 시간 한도만으로 gate가 실패)이 성립하지 않아 개별 재실행은 하지 않았다. 원문:

~~~~text
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok
test completed_shapes_are_saved_before_each_cli_and_mcp_wait ... ok
~~~~

## 접점

r2는 공개 타입·서명을 바꾸지 않았다. 설정 접점의 상태와 오류 절에 Missing/LocationUnavailable의 상태 표시 및 현재 Empty 모양 항목만 기본값이라고 알리는 문장 한 줄을 추가했다.

r1의 공개 표면은 유지한다: SettingsPanel의 Focusable, 원문·탐색 create(workspace,appearance,window,cx), 다이어그램의 동일 생성 표면. 다이어그램의 new/from_analysis/set_analysis는 유지한다. 소비자 fixture는 실행 파일의 assembly_tests와 각 뷰의 시험이다. 셸·모델 접점은 변경하지 않았다.

## 지시서와 다른 점, 남은 것

fix-r2와 brief-v2의 명시 허용에 따라 r1의 설정 상태 표시 막힘을 해소했다. brief-v2의 범위 밖 절에 남아 있는 포커스 외 변경 금지 문장은 v2 변경 설명과 fix-r2가 허용한 상태 표시·회귀 시험에는 적용하지 않았다.

코드·gate의 미해결 항목은 없다. 실제 Windows의 시각 품질·IME·높은 DPI는 사용자 확인 필요로 남긴다. r1의 대역 시간 초과는 이번 gate에서는 재현되지 않았으며 T102의 대역·시간 한도 변경을 가져오거나 임의 수정하지 않았다.

### 사용자 확인 필요 — 15분

개발자는 실제 창을 띄우거나 OS 입력을 합성하거나 화면을 읽지 않았다. 사용자가 worktree에서 실행할 명령:

```powershell
& .\target\debug\hbstudio.exe
```

1. **3분 — 설정:** Ctrl+,로 별도 설정 창을 열고 다시 눌러 같은 창이 앞으로 오는지 본다. Tab으로 테마·UI/내용 글꼴을 바꾸어 모든 탭과 두 창의 반영을 확인한다. 설정 창만 닫으면 주 창은 남는다. 확정하지 않은 경로 입력은 설정 창을 닫으면 사라진다.
2. **2분 — 파일 상태:** 설정 화면이 표시한 파일의 원본을 보관한다. 파일이 없을 때 상태줄의 “설정 파일 없음 · 기본값 사용”, 깨진 파일일 때 원인·기본값·변경 차단을 확인한 뒤 원본을 복구한다. 위치 조회 실패는 가짜 오류를 주입한 창 없는 시험으로 확인했으며 실제 사용자 폴더를 바꾸어 재현하지 않았다.
3. **4분 — 지식 대역:** 개발용 대역을 시험 폴더의 hbs_hilbench_double-classified.exe로 복사해 설정 1에 지정한다(T078, 대역 README P11). fixtures/classified.csv도 시험 폴더로 복사해 연다. 불러옴·대역 classified·연동 미검증, 다이어그램/슬롯의 분류·대표 시간을 확인한다. 정상 시나리오 hbs_hilbench_double.exe로 바꾸면 미제공 분류는 “제공 안 됨”으로 돌아가야 한다. 가짜 잘못된 시험 경로에서는 사용 불가·지식 없음·이유가 보여야 한다. 상세의 실행 파일·시각·타임아웃 없음과 키보드 재조회 중 대역 표시 유지도 본다. 실제 hilbench를 찾거나 실행하지 않는다.
4. **3분 — 문서/닫기:** 다이어그램 탭, 원문과의 공유 선택, 편집 뒤 “낡음(기준 rN)”과 재읽기 뒤 “다시 읽기 전”을 확인한다. 미저장 문서에서 X·메뉴 종료를 각각 확인한다. 주 창이 닫기 확인을 통과하면 설정 창도 닫혀야 한다.
5. **3분 — 막대/DPI:** 원문·다이어그램 주/상세 목록에서 막대 끌기와 PageUp/PageDown을 확인한다. 높은 DPI·좁은 창에서 글자·상태줄·툴팁·상세의 겹침과 포커스를 본다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

r2는 의존성과 lock을 변경하지 않았으며 외부 코드를 가져오지 않았다. r1의 hbstudio 일반 경로 의존 세 개(hbs_view_settings/hbs_view_knowledge/hbs_view_diagram)와 Cargo.lock의 해당 세 줄만 유지한다. 새 외부 패키지·workspace 패키지는 없다. 기존 GPUI Apache-2.0 출처 고지는 r1의 NOTICE에 유지되어 있다.

## "연동 미검증"으로 둔 가정

새 가정은 없다. K의 대역·프로필·분류 출처와 연동 미검증을 그대로 소비한다. 기본 위치의 known folder 해석, 파일 있음과 실행/호환 검증의 차이, P11의 미검증 상태를 확인된 사실로 올리지 않는다. 대역 미선언을 실제 hilbench 확인으로 해석하지 않는다.

## 매니저에게 요청

없음. 설정 상태 표시의 막힘을 해소했고 최종 gate가 통과했다. 지정된 reviewer-hbstudio-3의 전체 리뷰로 넘길 수 있다.

## 사용자 지시

> [dev-b] T103 r2: D:\hbstudio-wt\coord\tasks\T103-assembly-2\fix-r2.md를 읽고 수행
