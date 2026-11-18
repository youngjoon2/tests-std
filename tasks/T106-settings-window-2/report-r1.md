# T106 r1 보고
- Instruction-Rev: 13
- task: T106-settings-window-2 | round: 1 | status: done
- branch: task/T106-settings-window-2 | commit: db8da1ce00aa61e1b3be9e5b8d97e4f31e08cb8e | gate: PASS

## 변경 요약

설정 패널을 왼쪽 범주와 오른쪽 항목, 위 검색과 상태·오류 배너로 바꿨다. 범주는 모양, 연동, 파일과 모르는 설정이다. 테마는 Menu, 글꼴 둘은 숫자 칸과 −/+ stepper, 경로 여섯은 기존 TextInput이며 항목마다 기본값으로를 둔다. 새 키 등록 함수와 견본 연결을 더했다.

모델·키트·hbstudio 제품 코드·매니페스트·lock은 바꾸지 않았다. SettingsPanel 생성 서명·직접 창 root·Focusable, SettingsAppearance와 SettingsStatus의 공개 표면은 그대로다. lib.rs에서 패널을 panel.rs로 분리했고 기존 presentation의 상태 문구를 재사용한다. 최종 변경은 허용된 8개 파일이며 git status --porcelain=v1 출력은 없다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 변경 경계 | gate paths PASS. assembly_tests.rs diff는 두 설정 시험의 컨트롤 도달 방식과 필요한 paint뿐 |
| 2 기존 계약 | hbstudio의 열기/앞으로 가져오기 Reload, 영역 포커스/Tab, 한 서비스, 닫을 때 입력 버림, Ctrl+, 무반응, PanelBackground, 두 창 수명 시험 유지·통과 |
| 3 범주/검색/배너 | categories_search_names_descriptions_case_and_empty_results_are_rendered, warning_banner_keeps_errors_visible_outside_their_category |
| 4 컨트롤/보존 | 기존 설정 8개 시험, numeric_fields_submit_exact_values_and_model_rejections_without_writing, every_setting_reset_preserves_unknown_bytes, pointer_reset_and_step_after_a_draft_are_ordered_before_deferred_blur |
| 5 창 안 키/IME | window_escape_menu_and_search_follow_precedence, clean_input_escape_and_ctrl_w_discard_drafts_without_blur_save, composing_enter_escape_and_app_shortcuts_remain_owned_by_the_kit, 기존 경로 IME/Tab 시험 |
| 6 비용 | unknown 4,000개에서 표시 중 생성 행 >0 및 <40. File 6개, Integration 16개 컨트롤의 Tab 순환. 검색은 알려진 9개 고정 메타데이터만 이벤트 시 계산 |
| 7 견본 | 기존 격리 위치 시험과 test=true 컴파일. 새 install_keymap을 입력 보호보다 먼저 등록, 최초 패널 영역 focus. 실행하지 않음 |
| 8 사용자 확인 | 아래 10분 점검표. 실제 Windows 창·입력·높은 DPI 확인은 미실시 |
| 9 문서/검증 | 접점 문서 뷰 절 갱신. 아래 gate 원문과 수·시간 |

최종 gate의 Cargo 결과 합계는 **1,285 passed, 0 failed, 0 ignored**다(130개 결과 블록, 단위·통합·견본·문서 시험 포함). 전체 gate의 벽시계 시간은 **306.500초**다. Cargo가 표시한 결과 블록 실행 시간의 합계는 175.97초이며 빌드·도구 단계와 구분한다.

| 대상 | 수 | 실행 시간 |
|---|---:|---:|
| hbs_view_settings | 16 (기존 8 + 추가 8) | 3.59초 |
| settings 견본 | 1 | 0.00초 |
| hbstudio (기존 설정 창 시험 포함) | 31 | 9.68초 |
| hbs_project (설정 모델 포함, 수정 없음) | 255 | 12.46초 |

## 설계 결정과 이유

### 짜임과 비용

| 위치 | 내용과 이유 |
|---|---|
| 위 | 검색 칸, 파일·저장·잘못된 값의 상태 배너. 다른 범주나 검색 결과에서도 오류를 볼 수 있음 |
| 왼쪽 | 모양, 연동, 파일과 모르는 설정. 파일·원문 보존 자료의 자리를 명시 |
| 오른쪽 | 이름, 적용 시점을 포함한 설명, 상태와 현재 원문 값, 컨트롤, 기본값으로 |
| 파일 범주 | 실제 사용 경로, 파일 상태, 다시 읽기, 모르는 설정의 가상 목록 |

검색은 이름·설명의 부분 문자열 비교이며 ASCII 대소문자만 무시한다. 한글은 그대로 비교하고 정규화·분해하지 않는다. 값과 모르는 키·값은 검색 대상이 아니다. 범주를 고르면 검색을 비우고, 검색어만 지우면 고른 범주로 돌아간다. unknown 전체를 검색하지 않아 수천 항목을 foreground에서 검색하지 않는다. 목록은 기존 VirtualList에 스크롤 막대를 켰다. 검색·문구·stepper 상태 준비는 render 밖이고 IO는 기존 모델이 맡는다.

별도 변경 여부 배지는 추가하지 않았다. 기존 ‘설정 값’, ‘비었음 · 기본값 사용’, 저장 상태가 뜻을 구분하며, 저장 실패 중 메모리 값을 파일 값이라고 오해하지 않게 한다. Zed의 미확인 세부 모양이라고 주장하지 않는다. 파일 고르기는 이번에 넣지 않았다. 후속으로 사용자가 명시적으로 고른 경로만 기존 칸에 넣는 대화상자를 제안한다. 숨은 탐색이나 실행 확인은 붙이지 않는다.

### 입력과 조작

숫자는 12~24로 잘라 맞추지 않는다. i32로 표현 가능한 숫자는 Font(n)으로 보내고, abc나 i32 범위를 넘는 문자열 등 변환 불가 텍스트는 기존 문자열 값(Path)으로 숫자 키에 보내 모델의 ‘항목과 값의 종류가 다름’ 거절을 그대로 표시한다. 모델에 원문 숫자 명령이 없어 사용하는 전달 방식이며 숫자 센티널·모델 변경은 없다. 빈 숫자 칸도 숫자 아님으로 거절하고 기본값 복구는 명시 버튼으로 한다.

편집 중 reset은 해당 draft를 버리고, step은 pending edit 뒤 StepFont를 FIFO로 보낸다. 같은 프레임 pointer와 지연 blur 순서를 조율했고, 조합 중 버튼 명령은 키트의 blur 확정·Changed 뒤에 처리한다. 닫기는 closing 표시로 뒤늦은 blur 저장을 막는다. 파일 오류/읽는 중에는 편집 칸·메뉴 대신 기존 값·원인과 비활성 버튼을 보인다. 숨길 입력의 포커스를 검색으로 돌려 Escape가 비활성 TextInput에 갇히지 않게 한다.

### 키 표

| 키 | 동작 |
|---|---|
| Escape (글 칸 draft) | 해당 미확정 입력만 취소. 검색에서는 검색어 비우기 |
| Escape (메뉴 열림) | 메뉴만 닫고 trigger로 복귀 |
| Escape (그 밖) | 설정 창 닫기 |
| Ctrl+W | 미확정 입력을 버리고 설정 창 닫기 |
| Ctrl+F | 메뉴를 닫고 검색 칸으로 이동 |
| Tab/Shift+Tab | 검색 → 범주 → 현재 항목 순환. 열린 Menu 안에서는 키트의 항목 순환 |
| 조합 중 Enter/Escape/앱 키 | 마지막에 등록한 입력 보호에 맡김. 부모 raw keydown 우회 없음 |
| Ctrl+, | 설정 창에는 Shell 문맥이 없어 무반응 |

### 문구 표와 근거

| 문구 | 근거와 유지 의미 |
|---|---|
| 저장됨 / 저장 중 / 저장 안 됨 | 기존 presentation::save_text, ST-6. 검사·실행 성공을 뜻하지 않음 |
| 설정 파일 없음 · 기본값 사용 | 기존 Presentation::status, T103 r2. 읽기만으로 파일을 만들지 않음 |
| 깨진 설정 파일 / 사용 불가(위치를 알 수 없음) | 기존 파일 상태·SettingsProblem 원인/발췌, ER-2와 ST-6 |
| 이 버전이 모르는 값 / 기본값으로 그림 | 기존 item_notice, ux 3절 고정 어휘·ADR 0009 M4. 원문 보존 |
| 파일 있음 · 실행해 보지 않았다 / 사용 불가(이유) | 기존 path_notice. 정체·실행 가능성·호환성을 주장하지 않음 |
| Codex 세 파일 있음 / Codex 사용 불가 | 기존 codex_availability 결과. 읽기/변경 때 관찰한 세 경로의 뜻 유지 |
| 이 버전이 모르는 설정 · 원문 보존 | 기존 unknown 목록의 뜻, ST-6. 검색 대상 아님을 추가 안내 |
| 즉시 반영, 기본 system/16px/15px, 12~24 정수 px | ADR 0009·설정 접점의 모양 적용/범위 |
| 일치하는 설정 없음 | 새 검색 빈 결과. 임의 대체 항목을 보이지 않음 |

### hbstudio 시험 변경

- settings_keyboard_edits_update_both_windows_through_one_service: 예전 reload/system/light 대신 검색·범주 셋·Menu까지 Tab 5회, Enter→Down→Enter로 light를 고른다. popup을 등록할 paint를 추가했다. 다음은 theme trigger→reset→숫자→minus→plus의 Tab 4회다. 모든 단정은 그대로다.
- closing_settings_discards_unconfirmed_path_input: 예전 Tab 12회 대신 Tab 3회/Enter로 연동 범주, paint 뒤 Tab 2회로 첫 경로 칸. 입력 후 확인 없이 창을 제거하는 흐름과 모든 단정은 그대로다.
- 나머지 외부 설정 시험은 수정하지 않았다.

## gate 출력

명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T106-settings-window-2\brief.md`.

최종 실행: 종료 코드 0, 306.500초. 마지막 요약부 원문:

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-2e181db9561d48148a76e81912c2c154.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

개발 중 gate 1(50.073초), gate 2(243.620초), gate 3(10.558초)는 각각 아래 컴파일 오류로 종료 코드 1이었다. 수정 뒤 위 최종 gate가 통과했다. 실패 부분 원문:

~~~text
error[E0425]: cannot find type `App` in this scope
  --> crates\hbs_view_settings\src\presentation.rs:43:46
   |
43 |     fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
   |                                              ^^^ not found in this scope

For more information about this error, try `rustc --explain E0425`.
error: could not compile `hbs_view_settings` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
~~~

~~~text
error[E0716]: temporary value dropped while borrowed
   --> crates\hbs_view_settings\src\window_tests.rs:294:28
    |
292 |           let position = f
    |  ________________________-
293 | |             .cx
294 | |             .debug_bounds(&format!("{target}-label"))
    | |____________________________^^^^^^^^^^^^^^^^^^^^^^^^^- argument requires that borrow lasts for `'static`
    |                              |
    |                              creates a temporary value which is freed while still in use
295 |               .expect("the visible button label identifies its pointer target")
296 |               .center();
    |                        - temporary value is freed at the end of this statement

For more information about this error, try `rustc --explain E0716`.
error: could not compile `hbs_view_settings` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [tests]: cargo failed (exit 101)
~~~

~~~text
error[E0308]: mismatched types
   --> crates\hbs_view_settings\src\window_tests.rs:306:31
    |
306 |             f.cx.debug_bounds(format!("{target}-label"))
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&str`, found `String`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `hbs_view_settings` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
~~~

## 접점

추가 표면은 `hbs_view_settings::install_keymap(&mut gpui::App)` 하나다. HbsSettings 문맥이며, 모든 앱 키 등록 뒤 install_text_input_keymap을 마지막에 부르는 기존 의무를 따른다. 생성자/render가 등록하지 않는다. 실행 파일에서 호출하는 연결은 조립 3차에서 수행한다. 컴파일되는 소비 예는 examples/settings.rs, headless fixture는 src/tests.rs·src/window_tests.rs다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 실제 앱/견본을 띄우지 않았고 데스크톱 입력·화면/다른 창 조회도 하지 않았다. 아래는 사용자 확인 필요다.

### 사용자 확인 필요: 10분

| 시간 | 점검 |
|---|---|
| 0~2분 | 개발용 settings 견본의 격리 문구와 폴더 확인. 모양/연동/파일 범주, 이름/설명 검색, 한글·ASCII 검색, 빈 결과와 검색 지우기 |
| 2~4분 | theme 메뉴 system/light/dark, 두 숫자 칸18 및30/abc 거절, stepper 한 걸음, 각 항목 기본값으로 |
| 4~6분 | 가짜 경로 칸 Enter/blur 확정과 Escape 취소, Codex 세 칸 상태, 파일 상태·깨진 값 배너·모르는 설정 원문 |
| 6~8분 | Tab 순환, 열린 메뉴 Escape, draft Escape→다음 Escape 닫기, Ctrl+W 닫기, Ctrl+F. 한글 조합 중 Enter/Escape 및 버튼 클릭 |
| 8~10분 | 높은 DPI와 두 글꼴 크기의 가독성/스크롤/말줄임/툴팁. 실행 파일에서 Ctrl+, 열기와 두 창 모양 동기화. 설정 창 새 키는 조립 3차 연결 뒤 확인 |

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드를 새로 가져오지 않았다. 기존 키트/GPUI 시험 패턴과 NOTICE.md(Apache-2.0) 범위에서 작성했다. Zed GPL 소스는 열거나 복사하지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 경로 도움말과 path_notice의 ‘연동 미검증’·‘실행해 보지 않았다’를 유지했다. hilbench나 장비·실제 AI 에이전트를 찾거나 실행하지 않았다.

## 매니저에게 요청

조립 3차에서 initialize_workspace의 install_text_input_keymap 앞에 hbs_view_settings::install_keymap(cx)를 호출해야 실행 파일에도 새 창 키가 적용된다. 파일 고르기는 ADR 0015의 미정 사항으로 위 후속 제안만 남긴다. 이번 범위의 추가 의존성/접점 변경 요청은 없다.

## 사용자 지시

> [dev-b] T106 r1: D:\hbstudio-wt\coord\tasks\T106-settings-window-2\brief.md를 읽고 수행
