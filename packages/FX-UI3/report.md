# FX-UI3 보고
- rev: 16 | package: FX-UI3 | status: done
- branch: pkg/FX-UI3 | commit: 51d8bdaece799a7d81651f69838a0e26cfcf3d05 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일(공통 규칙 5절)이다. 이의는 없다. 하지 못한 몫은 하나다: 판단 1의 FX-ENG5 몫인 `미평가(<끝>)`. 그 철자가 기점에 없다(아래 「남은 것」 1).

- 시험은 모두 핵심 gate의 선택에서 돈다.
- "변이"는 고치기 전 코드(기점 3f841f50)에서 그 시험이 잡는 실패다.
- (돌림) 표시는 커밋한 코드에 변이를 넣어 시험이 실패하는 것을 보고 `git checkout --`으로 되돌린 것이다.

| 지적 | 한 일 | 시험 | 변이 |
|---|---|---|---|
| FX-END 요청 2, FX-ENG5 요청 2 (판단 1) | **고침. FX-ENG5 몫 하나는 남음.**<br>- 새 함수 `hbs_runs::aborted_by_end_in`: 명령줄 `output.rs`의 `aborted_by`와 같은 규칙이다. 사람의 정지는 그 종류, 줄이 따로 없는 끝은 `not_run_text_in`의 낱말이다.<br>- 결과 보기의 행, 실행 패널의 끝 사실, 판정 요약(`verdict_counts_in`)이 이 함수를 부른다.<br>- `RunResult::ends`의 끝마다 정지 행 같은 Warning 행을 둔다. 자리는 원인 행 다음, 정지 줄 뒤다. 첫 끝과 뒤의 끝 모두다. | `hbs_runs`<br>- `words::tests::a_test_an_end_cut_is_aborted_with_that_end_as_its_reason`<br>- `results::fx_ui3::the_make_safe_that_cut_the_test_is_its_reason_in_the_counts`<br>- `results::fx_ui3::an_end_after_the_first_is_a_fact_and_the_first_stays_the_reason`<br>`hbs_view_results`<br>- `results::fx_ui3::the_make_safe_that_cut_the_test_is_its_reason_and_has_its_row`<br>- `results::fx_ui3::an_end_after_the_first_has_its_row_after_the_stops`<br>`hbs_view_run`<br>- `run::fx_ui3::the_make_safe_that_cut_the_test_is_its_reason_and_its_row`<br>- `run::fx_ui3::an_end_after_the_first_has_its_row_after_the_stops` | 기점의 결과 보기: 행은 `시뮬레이션 실행 · 중단 · Output switches without a check`이고 끝의 행이 없다.<br>기점의 실행 패널: 끊긴 테스트의 줄이 없다(`stopped`가 없으므로). 끝의 줄도 없다.<br>기점의 셈: `중단 1`. |
| FX-MRG2 요청 1의 읽는 쪽 (판단 2) | **고침.** `RunResults::input_path`가 `Header::path_kind(index)`를 읽는다.<br>- `from_root`: 뿌리 아래의 이름들이다.<br>- `as_received`: 뿌리에서의 경로 꼴이어도 쓴 그대로다.<br>- 같은 digest의 항목이 종류를 달리 쓰면 없음이다.<br>- 멤버가 없는 입력은 FX-MRG2 규칙 그대로다. | `hbs_runs`: `load::record_paths::a_version_3_path_is_what_its_kind_says_and_one_without_a_kind_keeps_the_rule_before`<br>`hbs_view_results`: `results::fx_ui3::a_version_3_path_links_by_its_kind_and_a_version_2_path_by_the_rule_before` | 기점은 `as_received`인 `tests/second.hbt`를 뿌리와 잇는다. 그래서 다른 자리의 파일이 그 기록의 문서로 이어진다. 결과 보기 시험에서는 그 행이 `Same`이고 Enter가 그 파일을 요청한다. |
| FX-UI2e 요청 2 (판단 3) | **고침.** 판정 증거의 위치 낱말을 `StatusWord::Measurement`로 바꿨다: `측정` / `Measurement`. 영어 `Measured`를 박은 시험은 없었다. | `hbs_view_results`: `record::presentation::the_evidence_position_is_the_fixed_word_measurement` | 기점의 영어 행이 `Measured · …`다. |
| FX-UI2e 요청 3 (판단 4) | **고침.**<br>- 단추: `Previous failure row` / `Next failure row`.<br>- 팔레트 제목: `Results: Previous failure row` / `Results: Next failure row`.<br>- 한국어는 그대로다. | `hbs_view_results`: `results::fx_ui3::the_failure_buttons_are_not_the_words_of_a_reason`<br>`hbstudio`: 바꾼 `fx_res::the_results_flow_rows_are_in_the_windows_language` | 기점의 단추는 `text:Previous failure`, 팔레트 행은 `Results: Previous failure`다. |
| FX-AI 요청 1 (판단 5) | **고침.**<br>- 검토를 `Region::Center`에 등록했다. 등록은 `.formerly_in(Right).formerly_in(Auxiliary)`다.<br>- `Panel::formerly_in`은 이제 여러 옛 영역을 받는다. 적은 차례로 처음 이름이 맞는 영역이고, 제 영역이 우선이다. | `hbstudio`<br>- `fx_ui3::review::the_conversation_and_the_review_are_seen_together_on_a_first_start`<br>- `fx_ui3::review::a_layout_saved_with_the_review_in_a_former_place_opens_it_there`<br>`hbs_shell`: `shell::tests::a_panel_moved_twice_opens_in_the_former_region_the_saved_layout_shows`<br>바꾼 시험: `fx_ai::place`의 둘 | 기점에서는 검토가 보조 영역에서 대화를 가린다. 그래서 가운데가 검토가 아니고 보조 영역이 검토다.<br>(돌림) 옛 영역을 마지막 하나만 두는 `formerly_in`에서는 셸 시험이 `[Right]`의 기대 `Right`에 `Center`로 실패한다. |
| FX-AI 요청 2 (판단 6) | **고침.**<br>- 패널은 `size_full`이다.<br>- 기록은 `flex_1`이고 `min_h`는 `HISTORY_ROWS_MIN`(3, [출발점]) 행이다.<br>- 기록 아래 줄들은 `flex_none`인 묶음 하나에 둔다. 기록만 남은 높이를 받는다.<br>- 목록은 지금처럼 `uniform_list`로 가상화한다. | `hbs_view_conversation`: `tests::the_history_fills_the_height_its_region_leaves` | (돌림) `.h(px(320.))`로 되돌리면 400px 창과 900px 창의 기록 높이 차가 500px가 아니고 167px다. |
| FX-GEN-W2 요청 1 = FX-BRK 요청 2 (판단 7) | **고침.**<br>- `assembly_register.rs`의 `list_availability`가 세 동작에 `BreakpointList::reason`을 묻는다.<br>- `목록 보기`는 실행 패널이 있으면 켜진다.<br>- 실행 패널이 없으면 넷 모두 `팩 자리를 받지 않음`이다. | `hbstudio`: `fx_ui3::palette::the_breakpoint_commands_are_off_with_the_lists_reason`<br>바꾼 시험: `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`의 끝. 알림 대신 팔레트의 꺼진 이유를 본다. | 기점에서는 행이 켜져 있다(이유 `None`). 기대는 `쓸 수 없음(중단점 없음)`이다. |
| FX-GEN-W2 요청 4 (판단 8) | **고침.**<br>- 프로필 문서의 사슬을 풀 수 없으면 새 지적 하나를 잎의 `extends` 값에 둔다: `profile-chain-unresolved`, `error`, `binding`.<br>- 원인은 넷이다: 먼 층을 읽지 못함, 복호 실패, 사슬이 돎, 길이 한도.<br>- 글은 두 언어다(아래 「설계 결정」). | `hbs_workspace`: `derived::fx_ui3::a_profile_whose_chain_cannot_be_resolved_says_why_on_its_extends` | 기점에는 이 지적이 없어 "one finding"에서 실패한다. |
| FX-PRJ 요청 1·3 (판단 9) | **고침.**<br>(1) `ProjectCheck::refusal()`을 더했다. `check`도 같은 함수로 거절한다. 팔레트는 다음 이유로 끈다.<br>- 폴더 없음: `열린 폴더 없음`<br>- 훑는 중: `폴더를 훑는 중`<br>- 뿌리를 읽지 못함: 패널의 이유 글<br>- 분석 없음: `팩 자리를 받지 않음`<br>(3) 선언으로 가른 `.hbt`는 `ProjectCheckReport::left_out`에 둔다(`NotOnItsOwn::ProcedureFile`/`PackGroupFile`).<br>- 프로필 파일마다 스스로 적은 `procedures`, 그리고 `RegistryReady::group_command_files`로 가른다.<br>- 검사하지 않고 상한에 세지 않는다.<br>- 패널의 프로젝트 범위 머리에 줄 하나로 그 수와 까닭을 보인다. | `hbs_workspace` `project_check::fx_ui3::`<br>- `the_group_command_files_a_pack_declares_are_left_out`<br>- `a_file_is_left_out_by_a_declaration_and_never_by_its_name`<br>- `the_check_says_why_it_would_not_start_before_it_is_asked`<br>`hbs_view_problems` `problems::fx_ui3::`<br>- `the_left_out_line_counts_each_declaration_in_both_languages`<br>- `a_refusal_has_one_reason_for_the_palette_and_the_panel`<br>`hbstudio`: `fx_ui3::palette::the_project_check_is_off_with_its_reason_until_a_check_would_start`<br>바꾼 시험: `project_check::every_test_file_is_checked_as_hbs_check_checks_it`, `fx_prj`의 둘(파일 15개, 뺀 파일의 줄) | 기점에서는 팩 자리 폴더의 그룹 명령 파일 셋을 테스트 파일로 검사한다(`files`가 셋). 팔레트 행은 켜져 있다.<br>`multi_profile`은 18개를 검사했다. 절차 파일 셋이 든 수다. |
| FX-CLI5 요청 4 (판단 10) | **고침.**<br>- `preflight_refusal_text_in`은 이 판이 쓰는 철자 가운데 고정 어휘가 없는 것을 철자만으로 보인다. 그 철자는 `PREFLIGHT_SPELLINGS_WITHOUT_A_WORD`에 있다.<br>- `이 버전이 모르는 값`은 모르는 철자에만 쓴다. | `hbs_runs`: `words::tests::a_known_refusal_without_a_word_is_its_spelling_and_only_an_unknown_one_is_unknown`<br>`hbstudio`: `fx_ui3::words::every_preflight_kind_is_known_to_the_results_screen`<br>바꾼 시험: `hbs_view_results`의 `fx_ui2e::a_preflight_refusal_shows_the_fixed_words_and_the_spelling` | 기점의 행은 `사전 점검 · 이 버전이 모르는 값 image-missing · app`이다. |
| FX-MON 요청 2 (판단 11) | **고침.**<br>- 새 `hbs_view_monitor::guard_effect`: 제품 팩이 아닌 타입에서 power 등급(`energize`, `destructive`, `unguarded`)이 아닌 등급을 `energize`로 다룬다.<br>- 가드가 올리면 선언 곁에 가드의 등급을 보인다: `효과 등급 · setpoint · 가드 energize`.<br>- 이 글을 쓰는 곳: 효과 등급 줄, 멤버 목록, 요약 줄.<br>- 경고는 가드의 등급으로 정한다. | `hbs_view_monitor`<br>- `form::names::tests::the_guards_class_stands_beside_a_class_it_raises`<br>- `form::pickers::the_effect_line_says_the_guards_class_beside_the_declared_one`<br>`hbstudio`: `fx_ui3::monitor::the_guard_class_is_the_engines_bench_effect`<br>바꾼 시험: `pickers`의 `demo.fan` 목록·요약, `fx_mon`의 std `psu` | 기점의 줄은 `효과 등급 · setpoint`이고 Info다. 가드는 그 호출을 `energize`로 다룬다. |

**바꾼 기존 시험(계약이 판단대로 바뀐 것)**

- `hbstudio`
  - `fx_ai::place`의 둘: 검토는 가운데다.
  - `fx_brk`의 끝: 꺼진 팔레트 행을 본다.
  - `fx_prj`: 파일 수 18→15, 뺀 파일의 줄, 줄이 하나 늘어 낮은 패널에서 행이 하나 덜 보여 `reveal`로 그 행까지 스크롤.
  - `fx_mon`: std 타입의 가드 등급.
  - `fx_res`: 영어 팔레트 제목.
  - `fx_ui2e`: 주석 하나.
- `hbs_view_results`: `fx_ui2e`의 사전 점검 행, 도우미 넷을 `pub(super)`로 열었다.
- `hbs_view_monitor`: `names`·`pickers`의 기대.
- `hbs_workspace`: `project_check`의 기대.

## 수용 기준별 근거

**공통 4절**
1. 위 표다. 시험은 모두 핵심 gate의 선택(소유 크레이트 아홉과 `hbstudio`)에서 돌았다.
2. 계약 문서를 판단대로 고쳤다. 모두 다루는 절의 하위 절이나 그 자리다. 파일 끝에 붙인 절은 없다.
   - `hbs_runs.md`: FX-MRG2 절 아래 「FX-UI3 · 기록 판 3 머리의 경로 종류」, FX-UI2e 절 아래 「FX-UI3 · 끝이 끊은 테스트, …」
   - `hbs_view_results.md`: FX-MRG2 절의 항목, FX-UI2e 절의 사전 점검 문장, 새 「FX-UI3」 하위 절(FX-UI2b 앞)
   - `hbs_view_run.md`: FX-UI2e 항목 뒤의 FX-UI3 항목
   - `hbs_view_conversation.md`: 「대화 기록」 절 뒤의 FX-UI3
   - `hbs_view_review.md`: FX-UI3 절(FX-UI2b 앞)
   - `hbs_shell.md`: 「옛 자리에 등록된 패널」의 항목
   - `hbs_workspace.md`: 27.32.1.1(27.33 앞), 27.40.2의 7을 고치고 27.40.2.1
   - `hbs_view_problems.md`: 1.1.1
   - `hbs_view_monitor.md`: FX-MON 절의 「가드는 그대로다」 문장과 그 아래 FX-UI3 하위 절
   - `hbstudio.md`: FX-RES 표의 두 제목, 49.11.3의 FX-UI3 항목, 49.31.2의 FX-UI3 항목, FX-AI 절 아래 「FX-UI3 · 검토의 자리」
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다.
   - 창 없는 gpui 시험, 단위 시험, 디스크의 손 기록만 썼다.
   - 키와 누르기는 gpui 시험 창의 시뮬레이션이다.
   - 띄운 프로세스는 기존 조립 시험의 `hbs.exe`·`hbs-sim.exe`뿐이다.
4. 핵심 gate PASS(아래).

**지시의 수용 기준**

1. **끝(FX-END·FX-ENG5).**
   - FX-END의 손 기준 `fixtures/s7/ends/make-safe.run.jsonl`을 실행 폴더에서 연다(`hbs_runs::fixtures::MAKE_SAFE_RECORD`가 `include_str!`로 읽는다). 결과 보기와 실행 패널은 두 언어로 보인다:
     - `중단(안전 상태로)` / `Aborted (Make safe)`
     - 끝의 줄 `안전 상태로 · no_verdict.hbt · 줄 7 · 기록 · 0 ns · 가상`(패널은 `… · 줄 7`)
   - 뒤의 끝은 손 기록 `LATER_END_RECORD`로 봤다: 정지 뒤 정리 15행의 "안전 상태로". 기점의 접기가 받는다. 정지 줄 뒤에 `안전 상태로 · two.hbt · 줄 15 …`가 선다.
   - `미평가(안전 상태로)`와 FX-ENG5의 손 기준 둘(`cut-lines`, `stop-then-make-safe`)은 기점에 없어 하지 못했다(남은 것 1).
2. **경로.** 같은 프로젝트에서 각 기록이 맞는 문서로 이어진다.
   - 판 3 `from_root`: 프로젝트의 파일
   - 판 3 `as_received`, 같은 글: 어떤 파일도 아님
   - 판 3 `as_received`, 절대 경로: 그 파일
   - 판 2, 표시 없음: 프로젝트의 파일
3. **검토와 대화.** 첫 띄우기에서 `대화: 열기`, `검토: 변경 열기`를 한다. 그러면 가운데에 검토, 보조 영역에 대화, 오른쪽에 명령 패널이 함께 그려진다.
4. **중단점 명령.** 중단점이 없을 때, 하나 있고 고르지 않았을 때, 골랐을 때의 팔레트 이유가 매번 목록의 이유와 같다.
5. **풀 수 없는 사슬.** 다섯 문서(원인 넷, 복호 실패는 둘)의 3행 `extends` 값에 원인 있는 `error`가 선다. 풀리는 nova_a에는 없다.
6. **화면 라벨.** 새 화면 라벨은 두 언어다(아래). 새 상태 낱말은 없다. 조립의 한 언어 검출 시험(`surface::one_language`)이 통과했다.

**새 화면 라벨 (영어 / 한국어)**

- 끝의 행
  - 결과 보기: `<end> · <file> · Line <n> · Record · <at> · <clock>` / `<끝> · <파일> · 줄 <n> · 기록 · <시각> · <시계>`
  - 실행 패널: `<end> · <file> · Line <n>` / `<끝> · <파일> · 줄 <n>`
  - 정지 줄과 같은 꼴이다. 끝의 낱말은 `hbs_cli.md` 7.6의 표다.
- 단추: `Previous failure row` / `이전 실패`, `Next failure row` / `다음 실패`
- 팔레트: `Results: Previous failure row` / `결과: 이전 실패`, `Results: Next failure row` / `결과: 다음 실패`
- 사슬 지적: `The profile chain cannot be resolved: <cause>` / `프로필 사슬을 풀 수 없다: <원인>`. 원인은 넷이다.
  - `a farther layer cannot be read (<…>)` / `먼 층을 읽지 못한다(<…>)`
  - `a farther layer cannot be decoded (<…>)` / `먼 층을 복호하지 못한다(<…>)`
  - `the chain comes back to a profile it holds (<a → b → a>)` / `사슬이 돈다(<a → b → a>)`
  - `the chain is longer than its limit of <n> layers` / `사슬이 길이 한도 <n>층을 넘는다`
- 뺀 파일의 줄: `Files not checked on their own: <n> · procedure files of DUT profiles: <p> · group command files of packs: <g> · the checks of the test files that use them read them` / `따로 검사하지 않은 파일 <n>개 · DUT 프로필의 절차 파일 <p>개 · 팩의 그룹 명령 파일 <g>개 · 그것을 쓰는 테스트 파일의 검사가 읽음`
- 가드의 등급: `<declared> · Guard <class>` / `<declared> · 가드 <class>`
- 팔레트 이유는 있던 글을 상수로 냈다: `No folder open` / `열린 폴더 없음`, `The folder is being scanned` / `폴더를 훑는 중`

## 설계 결정과 이유

**1. `aborted_by_end_in`**
- 명령줄 `aborted_by`와 같은 갈래다: `(Some(Stopped)|None, Some(kind))`는 정지, `(Some(end), _)`는 끝의 낱말, 나머지는 `None`이다.
- 판 2 기록의 정지(`cut_by` 없음)도 정지의 낱말이다.
- 끝의 줄은 정지 줄과 같은 도우미(`end_row`)로 짓는다.

**2. 아는 철자의 표**
- `hbs_runs`는 `hbs_plan`에 의존하지 않는다. 그래서 이 판이 쓰는 철자를 손으로 적은 상수(20개)로 두었다.
- 철자의 출처: `PreflightKind`의 14개, 엔진 `safe_order.rs`의 2개, 명령줄 `bench/execute.rs`의 4개.
- `hbstudio`의 시험이 `PreflightKind`의 17 갈래를 모두 알아보는지 본다.
- 명령줄의 시험 `load_text::tests::the_refusal_words_are_the_results_screens`는 이 함수의 `"<철자>" => W::<낱말>,` 줄을 실행 때 읽는다. 그래서 새 갈래(`known if … => return …`)는 그 꼴을 쓰지 않았다. gate 선택 밖이라 따로 돌려 통과를 봤다.

**3. 경로 종류**
- `from_root`라도 글이 보통 이름들이 아니면 잇지 않는다. 쓴 그대로다.
- 판 3에서 멤버가 없는 항목은 판 2 규칙을 따른다.

**4. 검토의 자리**
- 가운데의 등록 패널은 띠의 닫을 수 없는 탭이다. 차례는 환영, 검토, 팩 관리자다.
- 처음 활성은 지금처럼 환영이다.
- 옛 자리는 오른쪽(FX-AI 앞)과 보조 영역(FX-AI) 둘이다. 셸에 여러 옛 영역을 받게 했다.

**5. 대화 기록의 높이**
- 기록 아래의 줄들은 `flex_none` 묶음에 둔다.
- 그러지 않으면 낮은 영역에서 칩 목록(`uniform_list`)이 줄어 사라진다. FX-AI 시험이 그것을 잡았다.
- 최소 세 행은 [출발점] 상수다.

**6. 팔레트 가용성**
- 프로젝트 검사의 명령 id는 `assembly_register.rs`에 상수로 한 번 더 적었다.
- FX-PRJ의 표(`commands_prj.rs`)는 `assembly_commands.rs`의 비공개 모듈이다. 그 파일과 그 표는 범위 밖이다.
- 같은 파일을 `#[path]`로 두 번 읽으면 clippy `duplicate_mod`다.
- 팔레트 행 시험이 둘을 묶는다. 리드에게 요청 2.

**7. 사슬 지적**
- 종류의 철자는 `profile-chain-unresolved`, 심각도는 `error`, 층은 `binding`이다(먼 층과 견주는 값).
- 그 프로필은 쓸 수 없으므로 오류다. 그 프로필로 검사한 테스트는 지금처럼 `DutProfileNotLoaded`다.
- 사슬이 돈 이름은 잎부터 적고, 잎의 이름이 다시 나오면 거기서 끊는다.
- 글은 `LocalizedText::render`로 짓는다. 한 언어 검출 장치의 규칙 때문이다.

**8. 프로젝트 검사에서 뺄 파일**
- 절차 파일은 프로젝트 폴더 아래의 DUT 프로필 파일마다 그 파일 자신의 `procedures`다.
  - 사슬의 층은 `extends`가 같은 폴더의 파일을 가리키므로 저마다 훑기에 든다.
  - 단위 표는 레지스트리의 것이고, 없으면 제품 표다.
  - 읽거나 복호하지 못한 프로필은 아무것도 빼지 않는다.
- 팩의 그룹 명령 파일은 레지스트리를 지을 때 자리·폴더·`file`로 경로를 만든다.
  - 고르지 않은 팩도 든다. 선언은 선언이기 때문이다.
  - `.hbstudio`는 훑기가 건너뛴다. 그래서 실제로는 팩 폴더를 프로젝트로 열 때(팩 개발) 빠진다.
- `import`로만 닿는 `family.hbt`, `common.hbt`는 선언이 없어 지금처럼 검사한다.
- 뺀 파일의 줄은 입력 세대 줄 아래다. 낮은 패널에서 나무가 한 행 덜 보인다. `fx_prj` 시험을 그 행으로 스크롤하게 바꿨다.

**9. 가드의 등급**
- 규칙은 엔진의 수동 요청 길(`manual.rs`: `bench_effect(declared, !product_type)`)이다.
- 신뢰는 `pack_of_type`의 `PackState::Product`다.
- 모니터는 엔진에 의존할 수 없다. 그래서 `hbstudio` 시험이 엔진 원문의 다음 넷을 실행 때 읽어 모든 등급에서 `guard_effect`와 견준다:
  - `bench_effect`, `power_effect`의 본문
  - 수동 요청의 호출
  - `run.rs`의 `product_type` 식
- 이 판의 로더는 `Product`를 주지 않는다(`hbs_catalog` 주석: 설치 목록이 아직 없음). 그래서 std 팩도 `제품 자리(미검증)`이다. 그 결과:
  - 실제로 모든 타입의 비전력 동사가 `· 가드 energize`로 보인다(`fx_mon`의 `psu.off`, `set`).
  - 이것은 엔진이 지금 하는 일 그대로다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_runs, hbs_shell, hbs_view_conversation, hbs_view_monitor, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_view_problems (docs/interfaces/hbs_view_problems.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 11 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1850 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 418 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 51d8bdae와 같은 트리로 돌렸다. 로그는 `D:\hbstudio-wt\g2\target\fxui3-gate2.log`이고, 첫 커밋 fb979885의 트리는 `fxui3-gate1.log`로 통과했다.
- gate 선택 밖이라 따로 돌린 시험: `hbs_cli`의 `load_text` 단위 시험 13개. `the_refusal_words_are_the_results_screens`가 통과했다.
- `git merge-tree --write-tree 51d8bdae pkg/FX-ENG5`는 충돌이 없다.
- 작업 트리는 깨끗하다. 커밋은 둘이다: fb979885(본 변경), 51d8bdae(실패 단추 시험과 문서 한 줄).

## 계약과 다른 점, 남은 것

1. **`미평가(<끝>)`(판단 1의 FX-ENG5 몫)는 하지 않았다.**
   - `NotEvaluatedReason`의 끝 갈래(`safety_requested` 등)는 FX-ENG5가 더한다. 기점에는 없다.
   - `verdict_text_in`의 `NotEvaluated` 갈래는 지금처럼 `other => 이 버전이 모르는 값 <철자>`다. FX-ENG5와 병합해도 컴파일은 되지만, 그 줄은 그 꼴로 보인다.
   - 할 일: 갈래마다 `not_run_text_in`과 같은 낱말을 다는 열 줄. 그리고 FX-ENG5의 손 기준 `cut-lines`·`stop-then-make-safe`를 결과 보기·실행 패널에서 여는 시험. 리드에게 요청 1.
2. **같은 id를 두 번 적었다.** 프로젝트 검사의 명령 id가 `assembly_register.rs`의 상수로 한 번 더 있다(설계 결정 6).
3. **절차 파일의 선언은 프로젝트 폴더 아래 프로필 파일의 것이다.** 폴더 밖의 프로필이 폴더 안의 절차 파일을 선언하는 경우는 보지 않는다. `extends`는 같은 폴더라 사슬은 빠지지 않는다.
4. **문서 2차(범위 밖)**
   - `docs/spec/ux.md`
     - 1절의 그림과 [출발점]: 검토가 가운데 탭이다(FX-AI가 보조 영역으로 적었다).
     - 2.1 문제 행: 뺀 파일의 줄.
     - 3절 아이콘 표: 모니터 효과 등급 줄은 가드의 등급으로 경고한다.
   - 설명서(`docs/manual/README.md`)
     - 1520·3744·4833·5174행 근처의 `Previous failure`/`Next failure` 영어를 `… row`로.
     - 결과 보기·실행 패널의 `중단(<끝>)`과 끝의 줄.
     - 프로젝트 검사의 뺀 파일.
     - `profile-chain-unresolved`.
     - 모니터의 `가드 <등급>`.
5. **소유자 확인 필요**
   - 가운데 띠의 `검토` 탭: 자리, 환영·팩 관리자와의 차례, 검토 패널이 넓은 가운데에서 읽히는 모양.
   - 보조 영역 12rem에서 대화 패널: 기록 세 행 이상, 아래 줄들의 잘림.
   - 문제 패널 프로젝트 범위 머리의 뺀 파일 줄의 길이와 잘림, 낮은 아래 패널.
   - 결과 보기의 끝 행 길이.
   - 모니터 효과 등급 라벨 `· 가드 energize`의 길이(툴바), 멤버 목록의 곁 글.

## 의존성과 lock 변경

- 없음. 매니페스트, `Cargo.lock`, 보호 경로를 바꾸지 않았다.
- 루트 `fixtures/`는 바꾸지 않았다. 읽기만 한다: `fixtures/s7/ends/make-safe.run.jsonl`(`include_str!`), `fixtures/s8/multi_profile`.
- 새 손 기록 `crates/hbs_runs/src/fixtures/later-end.run.jsonl`(판 3)은 손으로 썼다. 머리는 `stopped.run.jsonl`의 것에 판 3과 실행 `00000006`이다.

## 리드에게 요청

1. **FX-ENG5 병합 뒤의 작은 G 꾸러미.**
   - `hbs_runs::verdict_text_in`의 `NotEvaluated` 끝 갈래 열 개에 `미평가(<끝>)` 낱말을 단다(`not_run_text_in`과 같은 표, `hbs_cli.md` 7.8).
   - 결과 보기·실행 패널에서 FX-ENG5의 손 기준 `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`을 두 언어로 연다.
   - 끝의 줄과 `중단(<끝>)`은 이 꾸러미가 했다.
2. **명령 id의 한 자리.** `assembly_commands.rs`의 `mod prj`를 `pub(super) mod prj`로 열면 `assembly_register.rs`의 `CHECK_PROJECT` 상수를 지우고 `prj::COMMAND_PROBLEMS_CHECK_PROJECT`를 부를 수 있다. 그 파일이 범위에 든 꾸러미의 일이다.
3. **판단 필요(선택). 가드 등급이 사실상 모든 std 동사에 붙는다.** 설치 목록이 없어 `Product` 상태가 나오지 않기 때문이다. 화면은 엔진의 실제 다룸을 보이므로 정직하다. 다만 std 팩을 `Product`로 확인하는 길(설치 목록, OD-46 (a))이 생기기 전까지 모든 비전력 동사가 경고로 보인다.
4. **문서 2차.** 위 「남은 것」 4.

REPORT FX-UI3 51d8bdaece799a7d81651f69838a0e26cfcf3d05 gate=PASS
