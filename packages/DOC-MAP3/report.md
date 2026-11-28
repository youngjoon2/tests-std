# DOC-MAP3 보고
- rev: 18 | package: DOC-MAP3 | status: done
- branch: pkg/DOC-MAP3 | commit: 1bd9c55d351889fcf85bc802de1a97c12f9eeb8f | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더에 보고 파일 쓰기를 막아 `D:\hbstudio-wt\coord\packages\DOC-MAP3\report.md`를 쓰지 못했다. 보고 본문 전체가 아래다.)

## 변경 요약

`docs/architecture/code-map/app.md`(1754줄)를 새로 썼다. 범위 밖 파일은 고치지 않았다.

- **파일 머리.** 다음을 둔다.
  - 기준 `20eff48`.
  - 다른 지도(`README.md`, `pure.md`, `io.md`)로 가는 표.
  - 크레이트 스물셋의 계층·파일 수·줄 수 표.
  - 「이 계층이 지키는 것」: RS-1, PF-1~3, DR-2, 새 패널의 등록 한 줄, 두 언어, HB-19를 코드의 자리와 함께 적었다.
  - 시험과 검증 수준의 공통 사항.
  - 「의존 그림」: Mermaid, 사각 노드만.
- **크레이트 절.** 스물셋마다 `## <크레이트>` 절이 있다. 칸은 한 줄 표, 의존, 모듈, 입구, 주의, 시험이다. 뷰 열여섯은 그 앞에 「자리와 자료」(자리, 스냅샷, 사건·동작)가 있다.
- **`hbs_ui` 절 뒤.**
  - 「키트의 부품」 표: 부품 서른여섯 줄, 칸은 파일, 하는 일, 쓰는 곳.
  - 「테마, 치수, 아이콘, 글꼴, 화면 문구」: 새 문구와 새 아이콘을 더하는 코드의 방식을 함께 적었다.
- **`hbstudio` 절 뒤.**
  - 「동작 색인」: 팔레트 명령 여든둘을 표마다, 키맵 스물다섯, 뷰가 설치하는 키.
  - 「AI 조작의 길」: 통로에서 카드 끝까지의 파일. 동작 서른다섯마다 가용성 함수와 수행 파일.
  - 「시작의 차례」: `main`에서 세션 복원까지 아홉 걸음.

## 수용 기준별 근거

1. **절, 칸, 표.**
   - 스크립트가 본 것: `## hbs_*`·`## hbstudio` 절 스물셋이 다 있는지, 절마다 한 줄 표의 머리와 `**의존.**`, `**모듈.**`, `**입구.**`, `**주의.**`, `**시험.**`가 있는지, 뷰 열여섯에 `**자리와 자료.**`와 `- 자리:`, `- 스냅샷:`, `- 사건·동작:`이 있는지.
   - 결과: 빠짐 0.
   - 키트의 부품 표는 `### 키트의 부품`, 동작 색인은 `### 동작 색인`이다.
2. **모듈 표와 동작 색인이 빠짐없다.**
   - **모듈 표.** 절마다 `**모듈.**`과 `**입구.**` 사이 표의 첫 칸 경로를 모아 그 크레이트 `src/**/*.rs` 목록과 맞댔다. `/`로 끝나는 칸(`fixtures/`)은 그 폴더 아래 파일을 모두 다룬다고 본다. 결과: 스물셋 모두 빠진 파일 0, 트리에 없는 경로 0. 합은 339개 파일이다.
   - **동작 색인.**
     - 등록 표를 소스에서 읽어 상수를 id로 풀었다. 82개이고 겹침이 없다.

       | 표 | 수 |
       |---|---|
       | `SHELL_COMMANDS` | 4 |
       | `COMMANDS` | 9 |
       | `COMMANDS_PART2` | 4 |
       | `COMMANDS_STAGE3` | 5 |
       | `COMMANDS_STAGE4` | 3 |
       | `COMMANDS_WAVE2` | 29 |
       | `COMMANDS_PRJ` | 1 |
       | `COMMANDS_NEWPRJ` | 1 |
       | `COMMANDS_WAVE3` | 7 |
       | `assembly_stage5.rs`의 `commands` | 9 |
       | `COMMANDS_BRK` | 4 |
       | `INTERACTION_COMMANDS` | 6 |

     - `Command::new`와 `registry.add_command`를 부르는 곳은 `crates/hbstudio/src/assembly_register.rs` 한 곳뿐이다(grep).
     - 색인 표 첫 칸의 id 82개와 맞댔다: 빠짐 0, 남음 0.
     - 키: `KEYMAP` 18줄과 `install_debug_keymap` 7줄의 키 25개가 키맵 표에 모두 있다.
     - AI 조작: `hbs_wire::operate`의 `OPERATIONS`(`TOOL_COUNT` 35)의 이름 35개가 「AI 조작의 길」 표에 모두 있다.
3. **철자와 링크.**
   - **backtick 안의 것.** 결과: 어긋남 0.
     - 식별자: `::`·`.`로 나눈 조각마다 `crates/`, `tools/`, 뿌리 `Cargo.toml`의 낱말 집합에 있는지 보았다.
     - 경로: 저장소 뿌리나 그 절 크레이트의 `src/` 기준으로 있는지 보았다.
     - 화면 낱말·명령 id·키: 트리에 그 글자 그대로 있는지 보았다.
     - 예외로 둔 것: 커밋 해시 `20eff48`, glob 꼴(`hbs_*`, `crates/hbs_view_*/src` 같은 것), `.\tools\cargo.ps1`로 시작하는 명령.
   - **`Type::item` 600쌍.** `item`이 소문자면 그 타입의 `impl`과 `fn item`이 한 파일에 있는지 보았다. 대문자면 그 `enum`·`struct`·`impl`과 같은 파일에 있는지 보았다. 패턴이 못 맞춘 셋은 손으로 확인했다: `Arc::ptr_eq`, `Instant::now`는 std이고 `Registry::default`는 `#[derive(Default)]`다.
   - **링크.** 상대 링크를 `docs/architecture/code-map/` 기준으로 풀어 파일이 있는지 보았다. 앵커는 대상 파일의 머리를 GitHub 규칙(소문자, 구두점 지움, 공백은 `-`, 겹치면 `-1`)으로 바꾼 값과 견주었다. 결과: 어긋남 0.
   - **예외(아직 없는 문서).** DOC-MAP1·2가 이 앵커의 절(`## hbs_xxx`)을 두면 맞는다.
     - `README.md`
     - `pure.md`: `#hbs_text`, `#hbs_schema`, `#hbs_script`, `#hbs_catalog`, `#hbs_bench`, `#hbs_plan`, `#hbs_record`, `#hbs_debug`
     - `io.md`: `#hbs_wire`, `#hbs_files`, `#hbs_machine_store`, `#hbs_engine_client`, `#hbs_run_store`, `#hbs_agent`, `#hbs_control_mcp`, `#hbs_knowledge_mcp`, `#hbs_cli`, `#hbs_simhost`
     - `../runtime.md`
4. **규범과 코드가 다른 곳.** 아래 「리드에게 요청」에 적었다. 지도 본문에는 코드의 사실만 두고 계약과 견주는 문장은 뺐다.
5. **핵심 gate PASS.** 아래에 원문이 있다.

## 설계 결정과 이유

- **초안의 나눔.**
  - 크레이트 무리마다 보조 에이전트 아홉이 같은 꼴로 초안을 썼다. 꼴은 이 꾸러미가 정한 문서다.
  - 파일 머리, 동작 색인, AI 조작의 길, 시작의 차례는 이 에이전트가 코드를 읽고 썼다.
  - 합친 뒤 위 스크립트로 철자, 경로, 링크, 빠짐을 모두 다시 보았다.
  - 스크립트는 작업 폴더 밖의 임시 폴더에 있고 커밋하지 않았다.
- **모듈 표의 경로.** 그 크레이트 `src/` 아래의 상대 경로다(머리에 적었다). 그 밖의 곳은 저장소 뿌리부터 쓴다.
- **시험 명령.** 모두 `.\tools\cargo.ps1 test -p <크레이트> --all-features`로 맞췄다.
  - gate의 시험 단계가 `--all-features`로 돈다(`tools/README.md`).
  - 여러 크레이트의 통합 시험이 `fixtures` 기능 없이는 `compile_error!`다. 그래서 `AGENTS.md` 6절의 `.\tools\cargo.ps1 test -p <크레이트>`만으로는 그 시험들이 컴파일되지 않는다.
  - `hbstudio` 절에는 시험이 쓰는 실행 파일을 먼저 짓는 명령도 적었다. gate의 차례와 같다.
- **`hbstudio`의 계층 칸은 "실행 파일"이다.** `tools/policy/layers.json`(`layer: exe`, `gpui: all`)과 설계 11장을 따랐다(아래 요청 33).
- **뷰의 차례.** 지시의 차례다(source … welcome).
- **줄 수.** `wc -l`로 셌다. 스물셋의 `src` 합은 339개 파일, 146482줄이다. 지시의 "약 18만 줄"은 세는 기준이 달라 보여 쓰지 않았다. `tests/`의 시험 코드는 크레이트마다 "시험" 칸에 무리로만 적었다.
- **검증 수준.** 머리에 셋을 적었다. 시험은 창 없는 gpui 시험이다. 눈으로 볼 것은 `requirements.md` 4장의 "소유자 확인 필요"다. 시뮬레이션과 재생 상대의 시험은 실장비 검증이 아니다. 화면을 띄우거나 읽지 않았다.

## gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 아직 없는 문서로 가는 링크(수용 기준 3의 예외)는 DOC-MAP1, DOC-MAP2, DOC-RUN, DOC-HAND가 그 파일과 절을 두면 맞는다. 앵커 이름은 `## hbs_xxx` 꼴을 기대한다.
- 시험이 다른 크레이트의 실행 파일을 쓰는데 `testBins.map`에 없는 곳이 셋 있다(요청 34). 돌려 보지 않아 실제로 실패하는지는 모른다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

**A. 규범과 코드가 다른 곳**(공통 판단 3). 어느 쪽도 고치지 않았다. 항목마다 위치, 규범의 글, 코드의 사실을 적는다.

`docs/interfaces/hbstudio.md`

1. **49.3의 1, 시작의 키 묶음과 모델.**
   - 규범: 키 묶음은 셋이다(셸의 `install_keymap`, `hbs_view_settings::install_keymap`, 키트의 `install_text_input_keymap`). 모델 엔티티는 여섯이다.
   - 코드(`assembly.rs`): `Assembly::start`는 키 묶음 여섯을 설치한다: `hbs_shell::install_keymap`, `hbs_shell::install_debug_keymap`, `hbs_view_review::install_keymap`, `hbs_view_conversation::install_keymap`, `hbs_view_settings::install_keymap`, `hbs_ui::install_text_input_keymap_passing(cx, &DEDICATED_KEYS)`. 모델은 그 여섯과 `Registries`, `Analysis`에 더해 `Assist`, `Station`, `Runs`가 있다.
2. **머리(5행 근처), 의존.**
   - 규범: 일반 의존은 "gpui, gpui_platform, hbs_ui, hbs_shell, hbs_workspace, 세 뷰, hbs_text"이고, 시험 의존은 `hbs_plan`의 fixtures다.
   - 코드: 일반 의존은 `hbs_*` 스물다섯이다(모델 넷, 뷰 열여섯, `hbs_schema`, `hbs_plan` 포함). 시험은 열두 크레이트의 `fixtures`를 켜고, `hbs_plan`의 fixtures는 켜지 않는다.
3. **머리, 파일 접근.**
   - 규범: "파일을 직접 읽거나 쓰지 않는다".
   - 코드: `std::fs::symlink_metadata`가 `assembly_assist_review.rs`, `assembly_operate.rs`, `assembly_operate_act.rs`에 있다. `std::fs::canonicalize`(`assembly_operate_paths.rs`)는 AI 조작 절이 적었다.
4. **49.1과 49.16, 소스 자리와 시험 모듈.**
   - 규범: 자식 모듈 여섯과 `fixtures/part1.rs`·`part2.rs`, 시험 모듈 여섯.
   - 코드: 자식 모듈은 열일곱이다. `commands_part3.rs`, `commands_part4.rs`, `commands_wave3.rs`, `commands_brk.rs`, `commands_prj.rs`, `fixtures/part3.rs`, `part4.rs`, `english.rs` 등이 더 있다. 시험 모듈 폴더는 마흔셋이다.
5. **49.2, 공개 표면.**
   - 문서에 없는 공개 항목: `Models::assist`, `Assembly::welcome_view`, `Assembly::monitor_panel`, `Assembly::packs_panel`, `Assembly::author_dialog`, `Assembly::conversation_panel`, `Assembly::review_panel`.
   - `Notice`: 문서는 pub 필드 둘만 적는다. 코드에는 비공개 필드 `translations`도 있어서, 크레이트 밖에서 구조체 식으로 짓지 못한다.
6. **절 번호 49.22가 둘이다.** `### 49.22 개요 패널`과 `## 49.22 벤치와 DUT 선택, 환영 쪽`. 코드 주석은 같은 번호를 두 뜻으로 인용한다.
7. **1076행 근처(FX-WIZ2), `bench_reason`.**
   - 규범: "조립이 따로 짓던 `bench_reason`은 지웠다".
   - 코드: `crates/hbstudio/src/assembly_operate.rs`에 `Assembly::bench_reason`이 있다. AI 조작용이고 `BenchAction::unavailable`을 감쌀 뿐이라 판단은 하나다.

`docs/interfaces/hbs_shell.md`

8. **키의 수.**
   - 규범: 표면 표(31행)는 "키는 열여섯 개다", 251·1186·1691행은 "열여섯 줄"이라고 쓴다.
   - 코드: `KEYMAP`은 18줄이다. `ctrl-shift-f12`(`MakeSafe`)와 `ctrl-shift-r`(`OpenReview`)이 더 있다. `crates/hbs_shell/src/keymap.rs`의 `KEYMAP` 주석도 16만 센다.
9. **표면 표의 함수 이름.**
   - 규범: `unsaved_confirm_message`, `close_window_message`.
   - 코드: `unsaved_confirm_message_in`, `close_window_message_in`뿐이다. 7단계 절은 이 바뀜을 적었다.
10. **머리, 의존.**
    - 규범: "일반 의존은 `gpui`와 `hbs_ui`뿐이다".
    - 코드: `serde`, `serde_json`도 있다. `layout_text.rs`에만 쓴다. `dependencies.md`는 둘을 적었다.

`docs/architecture/overview.md`

11. **3절 보충, 셸이 아는 것.**
    - 규범: "`hbs_shell`은 특정 패널이나 도메인 타입을 모른다".
    - 코드: `crates/hbs_shell/src/shell.rs`에 조립의 id가 글자로 있다: `REVIEW_COMMAND = "hbstudio.panel.review"`, `SWITCH_FORMAT_COMMAND = "hbstudio.test.switch-format"`. `shell_palette.rs`의 `bound_hint`도 둘을 쓴다.
    - 문서: `hbs_shell.md`는 `ctrl-shift-r`의 `hbstudio.panel.review`만 적는다. `hbstudio.test.switch-format`은 어느 문서에도 없다.
    - 도메인 낱말: 셸은 `ContextChoice`, `BenchCloseRequest`, `ShellOverlay::BenchCloseConfirm`, `CloseCancel::SafetyUnconfirmed`, 벤치 세션 세대도 안다. `hbs_shell.md`의 4단계 안전 제어 절이 이것을 허락한다. 다른 크레이트의 도메인 타입은 쓰지 않는다.

`docs/interfaces/hbs_ui.md`, `docs/design/11-modules.md`

12. **「표면과 조합」, 모양과 언어.**
    - 규범: `UiAppearance`는 "창별 모드, OS 밝기, 두 글꼴 크기"이고, `UiStyle`은 "`Theme`와 `UiMetrics`의 값 묶음"이다.
    - 코드: `UiStyle`에 `language`가 있고, `UiAppearance`가 언어와 `set_language`를 갖는다.
    - 계약에 없는 것: `UiLanguage`, `UiLanguage::label`, `UiLanguage::select`, `UiLanguage::labels`, `ui_format!`. 7단계 절은 `UiStyle::language`와 `UiPhrase`만 적는다.
13. **「5단계 · 디버그 gutter와 모니터 띠」, 여백 표시.**
    - 규범: 넷이다(●·◈·○·▶).
    - 코드: `GutterMark`는 여섯이다. `Pending`(`…`)과 `Unavailable`(`×`)이 더 있다(`crates/hbs_ui/src/debug_display.rs`).
14. **설계 11장의 `hbs_ui` 줄.**
    - 규범: "단위 칸, 팝오버, 진행 표시, 폼 배치".
    - 코드: 그 이름의 부품이 없다. 떠 있는 목록은 `Menu`, `ComboBox`, 편집기 메뉴이고, 띠 그래프는 `StripChart`다.

뷰 계약

15. **`hbs_view_source.md` 2절, 사건.**
    - 규범: 사건은 `SourceViewEvent` 하나이고 2부도 더하지 않는다.
    - 코드: `EventEmitter<AuthorLine>`도 있다. 계약은 이것을 문맥 메뉴 절에만 적는다.
    - 계약에 없는 것: `SourceNotice::Breakpoint`, `SourceView::toggle_current_breakpoint`, `SourceView::breakpoint_rows`. `SourceView::share_selection`은 `hbstudio.md`에만 있다.
16. **`hbs_view_explorer.md` 49.2, 함수 시그니처.**
    - 규범: `failure_note(failure)`, `issue_note(issue)`, `open_error_note(error)`, `visible_rows(snapshot, expanded, filter)`.
    - 코드: 넷 다 첫 인자로 `hbs_ui::UiLanguage`를 받는다(`strings.rs`, `rows.rs`). 계약에 S7-LANG 절이 없다.
17. **`hbs_view_steps.md` 2절.** `StepsFrame` 필드 목록에 `layer`가 없다. 코드에는 있다.
18. **`hbs_view_command.md` 2절.**
    - 규범: `CommandFrame`의 필드 목록과 `CommandTarget`의 변형 셋.
    - 코드: `rows`, `layer` 필드와 `CommandTarget::Pending`이 더 있다. `rows`와 `Pending`은 「요청 대기와 화면 행」이 글로만 적는다. `layer`는 이름이 나오지 않는다.
19. **`hbs_view_problems.md` 2절, `ProblemRecord`.**
    - 규범: 메시지 첫 줄을 쥔다.
    - 코드: `place`가 모든 줄을 ` / `로 잇는다. 같은 계약의 FX-UI1b 절은 코드와 같다.
20. **`hbs_view_settings.md` 49.2와 49.3의 4.**
    - 49.2의 골격에 없는 것: `SettingsViewEvent::MakeSafe`, `SettingsFrame`의 `metrics`, `set_bench_status`·`set_bench_status_style`·`set_safety_unavailable`·`set_safety_drawn`, `SettingsItem::name`.
    - Tab 차례: 49.3의 4와 `ux.md` 11절에는 모르는 키 목록의 자리가 없다. 코드는 그것을 끝에 둔다(`TAB_UNKNOWN = 60`).
21. **`hbs_view_welcome.md` FX-UI1b 절.**
    - 규범: 최근 폴더 단추는 "글은 폴더 이름, 툴팁은 경로"이고 "단추 셋 아래에" 있다.
    - 코드: 단추 글은 `format!("{name} · {path}")`이고, 툴팁은 키트 `Button`의 기본(같은 글)이다. 시작 단추는 넷이다(`NewProject`).
22. **`hbs_view_bench.md` 「AI 조작: 벤치 실행 확인」.**
    - 규범: `BenchRunRequest`의 `selection: Option<SharedString>`. 그리고 무장된 벤치 세션의 재생 대화록이 없어 시험하지 않았다는 글.
    - 코드: `selection`은 `Option<BenchRunSelection>`(`Test`, `Tag`)이다(`run_confirm.rs`). `crates/hbstudio/tests/aic_p/bench.rs`에 `an_armed_bench_run_waits_for_the_persons_confirmation`이 있다(`bench-armed.script`, `fixtures/s10/control/bench-armed.operate`).
23. **`hbs_view_dut.md` 38.3, 행.**
    - 규범: 행은 레일과 한계다.
    - 코드: `fields.rs`의 `role_rows`가 역할 행도 짓는다. `ux.md` 2.1은 "레일, 한계, 역할"이라 계약의 빠짐이다.
24. **`hbs_view_run.md`.**
    - 22행: `RunPanelView::series_lines`. `RunPanelView` 타입은 없고, 코드는 `RunPanel::series_lines`다.
    - 216~217행 코드 블록: `OperationStep::Unavailable(LocalizedText)`와 `OperationStart`의 `pub bench: bool`이 없다. 222행 글은 둘을 말한다.
25. **`hbs_view_results.md`.**
    - 33행: `tests/surface`가 서비스, 경고 낱말 둘과 아이콘, 단계 낱말을 본다고 쓴다. 실제로 `tests/surface/mod.rs`는 서비스 셋만 본다. 그 낱말들은 `tests/results/`(`mod.rs`, `bb_fg.rs`, `fx_ui2c.rs`)가 본다.
    - 150행: `src/record.rs`의 단위 시험이라 부르는 시험의 본문은 `tests/results/presentation.rs`에 있고 `#[path]`로 들어간다. 틀린 것은 아니다.

모델 계약

26. **`hbs_workspace.md` 「꾸러미 FX-UI1b (물결 2)」의 문서 정리, `standard_form`.**
    - 규범: `standard_form(text) -> Result<String, FormatRefusal>`.
    - 코드(`crates/hbs_workspace/src/lib.rs`): `standard_form(text: &hbs_text::TextDocument) -> Result<Vec<hbs_text::Patch>, FormatRefusal>`.
27. **`hbs_workspace.md` 27.5의 3, 문맥을 고르는 화면.**
    - 규범: "2단계에는 이것을 고르는 화면이 없다(고르기는 4단계). 시험이 고른다".
    - 코드: 지금은 화면이 `WorkspaceContext::set`을 부른다. 부르는 곳은 `hbs_view_run`의 `launch.rs`·`settings.rs`와 `hbstudio`의 `assembly_welcome.rs`·`assembly_selection.rs`다. `crates/hbs_workspace/src/context.rs`의 머리 주석도 같은 옛 글이다.
28. **`hbs_workspace.md` 27.9, `cx.notify`.**
    - 규범: 서비스 여섯은 `cx.notify`를 부르지 않는다.
    - 코드: 여섯 밖의 entity `SetupWrite`는 `SetupWriteEvent::Changed`와 함께 `cx.notify`를 부른다. 계약에 이에 대한 글이 없다.
29. **`hbs_workspace.md`, 문서에 없는 공개 표면.**
    - 어느 문서에도 없는 것: `Documents::set_live_breakpoints`, `live_breakpoints`, `set_live_step`, `live_step`, `select_debug_scope`, `Analysis::author_source`, `AuthorSource`, `AuthorOp`, `unresolved_plan_lines`, `SetupWriteEvent`, `Registries::pack_folder`, `ReviewIssue`.
    - 다른 크레이트의 계약에만 있는 것: `NavLineEvent`, `Navigator::request_line`, `answer_line`, `ReviewContext`, `Analysis::review_context`, `energize_channels`, `toggle_breakpoint`, `LiveLineChanged`, `live_source_row`, `DutDocumentReader`.
30. **`hbs_assist.md` 「AI 조작」 코드 블록.**
    - 규범: 다시 내보내는 사실 타입에 `CapabilityLevel`과 `Evidence`가 있다.
    - 코드: `crates/hbs_assist/src/operate.rs`는 둘을 내보내지 않는다. `hbs_wire::operate`에도 그런 타입이 없다.
31. **`hbs_station.md` 「전달과 시간」.**
    - 규범: "조립은 같은 세대의 사건을 Runs에 전달한다".
    - 코드: 전달하는 것은 `hbs_view_run`의 `Launch`다. `StationEvent::Control`이 오면 `Runs::receive`를, `SessionReady`가 오면 `Runs::start_with`를 부른다. `crates/hbstudio/src`에는 `receive` 호출이 없다.
32. **`hbs_station.md` 「생성과 관찰」.**
    - 규범: "`start_session`은 시뮬레이션 실행 하나를 위한 요청이다".
    - 코드: 실행 패널 밖에서도 부른다. 벤치 설정 마법사의 탐색(`hbs_view_bench/src/setup.rs`), 팩 관리자(`hbs_view_packs/src/manager.rs`), 조립의 사전 점검과 복구(`hbstudio/src/assembly_bench.rs`)다.

계층 표

33. **`hbstudio`의 계층.**
    - 규범: `AGENTS.md` 5절 표와 `overview.md` 2절 표는 `hbstudio`(조립만)를 UI 계층 줄에 둔다.
    - 정책과 설계: `tools/policy/layers.json`은 `layer: exe`이고, 설계 11장은 "실행 파일 | `hbstudio` | 조립만"이다. 지도는 layers.json을 따랐다.

**B. 정책(`tools/policy/layers.json`의 `testBins`)**

34. 시험이 빌드 폴더의 실행 파일을 쓰는데 `testBins.map`에 그 크레이트가 없거나 항목이 모자란 곳이 셋이다. 그 크레이트만 고른 gate나 깨끗한 `target`에서 이 시험이 실패하는지는 돌려 보지 않았다.
    - `hbs_station`: `tests/probes/`의 V-2가 `hbs.exe`, `hbs-sim.exe`를 복사한다. map에는 `hbs_testkit`뿐이다.
    - `hbs_view_run`: `tests/run/mod.rs`, `second_stop.rs`, `fx_ask3.rs`가 `hbs-peer.exe`를 복사한다. map에 없다.
    - `hbs_view_bench`: `tests/approval/live.rs`가 `hbs_cli`의 예제 `approval_session.exe`와 `hbs-driver-std.exe`를 복사한다. map에 없다.

**C. 코드 주석의 어긋남(규범 아님, 참고)**

- `crates/hbs_workspace/src/registry.rs` 머리 주석: `hbs_files::load_registry`라고 쓴다. 실제 호출은 `load_registry_with_drivers`다.
- `crates/hbs_station/Cargo.toml`의 `fixtures` 주석: 실제는 `fixtures = []`다.
- `crates/hbs_view_problems/Cargo.toml`의 `src/fixtures/` 설명: 실제로는 `#[cfg(test)]` 단위 시험 하나다.
- `crates/hbs_view_settings/src/text.rs`: `[fault_text]`를 가리킨다. 함수 이름은 `fault_text_in`이다.
- `crates/hbstudio/src/status.rs` 36행: `hbs_view_settings::refusal_text`를 가리킨다. 함수 이름은 `refusal_text_in`이다.
- `crates/hbs_shell/src/shell_window.rs`: `set_context_choices` 위의 주석이 `set_connected_bench`를 설명한다.
- `crates/hbs_shell/src/fixtures/layout_text.rs` 머리 주석: 조립의 시험이 읽는다고 쓴다. 그런데 `crates/hbstudio`에는 `layout_text_v1`을 부르는 곳이 없다.

**D. 저장소 밖에 남은 빈 파일**

- 초안을 쓰던 보조 에이전트 하나가 Git Bash에서 잘못된 명령을 써서 `C:\Program Files\Git\fix_e2.py`를 만들었다(0바이트).
- 그 에이전트가 지우려 했으나 안전 검사가 막았다.
- 저장소에는 영향이 없다. 소유자가 지워야 한다.

REPORT DOC-MAP3 1bd9c55d351889fcf85bc802de1a97c12f9eeb8f gate=PASS
