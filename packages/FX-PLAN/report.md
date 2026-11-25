# FX-PLAN 보고
- rev: 16 | package: FX-PLAN | status: done
- branch: pkg/FX-PLAN | commit: 82c80ae4f3b1cea180355f6918b043383efaab5c | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일이다. 시험 이름은 모두 핵심 gate에서 돈다. "변이"는 고치기 전 코드에서 그 시험이 보는 실패다.

- **FR-ALL-01의 계획 몫(D-16): 고침.**
  - 한 파일 안에서 테스트 제목이 다른 테스트의 첫 `id`이거나 그 거꾸로이면 결합 진단 `test-name-ambiguous`(error)가 뒤의 제목이나 `id` 이름에 선다. 계획은 돌지 않는다.
  - 여러 파일의 실행에서 `--test X`의 X가 한 테스트의 제목이면서 다른 테스트의 `id`이면 사전 점검이 `TestNameAmbiguous`(`test-name-ambiguous`, subject X, 원천 없음)로 거절한다. 첫 일치를 고르지 않는다. 공개 함수 `ambiguous_names`를 더했다.
  - 시험: `preflight::a_title_that_is_the_id_of_another_test_is_test_name_ambiguous`, `preflight::a_selection_name_of_two_tests_is_refused_with_its_name`, `selection::every_preflight_kind_has_its_spelling`.
  - 변이: 진단이 없고, 거절이 없으며 `selected`가 두 테스트다.
- **FR-FNA-12(D-6): 고침.**
  - 주석 줄과 줄 머리에 탭이 있는 줄은 사슬에서 자기보다 깊지 않은 열린 줄을 닫는다. 탭은 일괄 수정처럼 한 단위로 센다.
  - 닫힌 줄의 자식이 되었을 줄은 부모가 없다. `orphan-indent`이고 어느 블록에도 붙지 않는다. 사슬에 남은 가장 깊은 줄, 곧 잃은 부모가 놓였을 자리 아래의 `Broken`이다.
  - 4.3절의 `orphan-indent` 판단에 탭 줄도 넣었다.
  - 시험: `rules::a_line_whose_parent_became_a_comment_joins_no_block`(입력 A와 B, 줄 머리의 `# test U`, 같거나 더 깊은 주석, 부모 앞의 주석, 두 단계 사이의 주석), `rules::a_line_after_a_tab_header_joins_no_earlier_block`.
  - 변이: 입력 A의 6행이 진단 없이 `within 1 s`의 자식이고, 입력 B의 `main.off`가 `step A` 안에 있다.
- **FR-FNA-13: 고침.**
  - 목록 프로필의 `$dut` 값을 그 프로필에 대어 본다: 한계(`limit-exceeded`는 주석과 함께, `limit-negative`), 선언 범위(`range-exceeded`), 자리의 타입(`dimension-mismatch`, `value-type`).
  - 데이터는 `Profile { profile, limit }`이다.
  - 시험: `scenarios::binding::fx_plan::a_dut_value_is_held_against_the_limits_of_every_listed_profile`, `scenarios::binding::fx_plan::a_listed_profiles_value_of_another_type_or_outside_a_range_is_found_with_the_profile`.
  - 변이: 두 시험 모두 진단이 없다.
- **FR-FNA-14(D-7): 고침.**
  - `call dut.<이름>`을 펼친 안쪽 줄은 목록의 다른 프로필 값으로 검사하지 않는다. 안쪽 문맥의 `check`를 비운다.
  - 목록의 프로필이 자기 절차 파일에 그 그룹을 갖는지는 기존대로 본다.
  - 시험: `scenarios::binding::fx_plan::a_procedure_of_the_run_profile_is_not_checked_with_another_profiles_values`.
  - 변이: 절차 파일에 `dut-value-missing`(ecu_b)이 서고 `call-has-errors`가 붙어 계획이 돌지 않는다.
- **FR-FNA-15: 고침.**
  - `hbs_catalog::group_command`가 `param`의 범위 끝과 기본값을 선언 타입에 대어 본다(`value-type`).
  - 아래 끝이 위 끝보다 큰 범위는 범위 전체에 `range-order`다. 범위 밖 기본값은 `value-type`이다. 둘 다 정의 없이 `Param`이 된다.
  - 시험: `hbs_catalog` `commands::group_command_holds_a_range_and_a_default_to_the_declared_type`.
  - 변이: 다섯 경우 모두 정의가 생긴다.
- **FR-FNA-17: 고침.**
  - 코드 명령은 확인 읽기를 선언하지 않는다. 그래서 코드 명령의 `call` 아래 창, 그리고 코드 명령을 부르는 그룹의 `call` 아래 창에서 `never`가 `stimulus_unconfirmed` 깃발과 경고를 받는다.
  - 시험: `scenarios::binding::fx_plan::a_never_after_a_code_command_is_stimulus_unconfirmed`.
  - 변이: 경고가 없고 깃발이 거짓이다.
- **FR-FNA-18: 고침.**
  - 새 결합 종류 `window-reversed`(error)를 더했다. `within D .. T`의 D가 T보다 늦으면 `within` 줄의 노드 범위에 선다. 나열한 값은 짝마다 본다.
  - 시험: `scenarios::binding::fx_plan::a_window_that_starts_after_it_ends_is_window_reversed`.
  - 변이: 진단이 없다.
- **FR-FNA-19: 고침.**
  - 건너뛴 테스트의 목록 프로필 검사가 이제 `watch` 줄의 값도 본다.
  - 부르는 그룹(파일 그룹, 팩 그룹, 그 그룹이 부르는 그룹)의 값도 본다. 깊이는 `MAX_CALL_DEPTH`까지이고 그룹마다 한 번이다.
  - 그룹의 진단은 그룹 파일에 서고, 테스트 파일의 `call` 줄은 `call-has-errors`를 받는다.
  - 시험: `scenarios::binding::fx_plan::a_skipped_test_checks_the_dut_values_of_its_watch_and_its_groups`.
  - 변이: 진단이 없다.
- **FR-FNA-20: 고침.**
  - 줄이 쓰지 않아 선언 기본값으로 보내는 한계 인자도 한계에 대어 본다. 범위는 `ROLE.VERB`이고 `from`은 `arg:<인자>`다.
  - 시험: `scenarios::binding::fx_plan::a_declared_default_of_a_limit_bound_argument_is_held_against_the_limit`.
  - 변이: 진단이 없다.
- **FR-FNA-21: 고침(사전 점검 오류로).**
  - 시뮬레이션 사전 점검이 계획의 역할마다 프로필 역할의 `needs`를 타입의 그룹에 대어 본다. 타입에 없는 그룹은 `GroupNotOffered`(`역할.그룹`, 원천 없음)다. 벤치는 이미 같은 경우를 거절했다.
  - 처음에는 결합 진단으로 했다. 그러나 `hbs_engine`의 `gate_inputs` 시험은 1단계 레지스트리에 `needs = ["protection", "watchdog"]` 프로필을 묶는데, 결합 진단이면 이 시험이 깨진다. `hbs_engine`은 고치지 않는 크레이트라 사전 점검으로 옮겼다. 지적의 기대("정적 오류나 사전 점검 오류")에 맞는다.
  - 시험: `preflight::a_group_the_profile_role_needs_and_the_type_lacks_is_not_offered_in_simulation`.
  - 변이: 거절이 없다.
- **FR-FNA-22: 고침.**
  - 시뮬레이션 사전 점검이 줄이 쓰는 동작의 `released_by` 동작과 그 동작의 `requires_fresh` 읽기에 쌍둥이 항목이 있는지 본다. 없으면 원천 없는 `CannotSimulate`다.
  - 시험: `preflight::the_verb_that_releases_a_line_needs_its_twin_entry`.
  - 변이: 거절이 없다.
- **FR-FNA-23: 고침.**
  - 매니페스트 설정의 기본값이 자기 범위 밖이면 그 키는 `SchemaFault { part: Default, kind: value-type }`이고 채우지 않는다.
  - 이 동작을 박아 둔 시험의 기대를 바꿨다: `stage3::settings::settings_cases_preserve_written_filled_missing_and_refused_values`. 범위 `1 .. 2`에서 기본값 9는 `SchemaFault`, `1 .. 9`에서 9는 `Filled`다.
  - 변이: `Filled { 9 }`.
- **FR-FNA-28의 계획·시뮬레이터 몫: 고침.**
  - `hbs_sim`의 쌍둥이 거부 글 여섯 개와 `hbs_plan/src/closure.rs`의 import 상한 글을 영어로 바꿨다. 호스트와 리더가 이 글을 영어 `detail` 안에 싣기 때문이다. 이제 한 언어 글 안에 다른 언어가 섞이지 않는다.
  - `hbs-sim`이 끝날 때의 stderr 한 줄은 끝난 상태를 두 언어로 쓴다. 호스트는 언어 설정을 읽지 않는다(환경 변수와 설정을 읽지 않는 계약).
  - 시험: `hbs_sim` `arguments::tests::the_refusals_of_the_arguments_are_english`, `hbs_simhost` `streams::sixteen_requests_are_held_while_a_message_waits_and_the_seventeenth_ends_the_session`(stderr 바이트. 기대를 바꿨다).
  - 변이: 거부 글이 한국어이고, stderr의 상태 낱말이 한국어만 있다.
- **FR-FNA-29: 고침.**
  - `ReplaceToken`, `AddArgument`, `InsertChild`가 CR이 든 글을 `NotOneLine`으로 거절한다. `InsertRoot`와 같다.
  - 시험: `s2_surface::edits::a_carriage_return_in_the_text_of_an_edit_is_refused`.
  - 변이: 세 편집 모두 계획된다.
- **FR-FNA-30: 고침.**
  - (a) `quote-not-ascii` 수정은 둥근 따옴표를 ASCII 따옴표로 읽어 구간과 주석을 정한다. 짝이 함께 바뀌고, 짝 사이의 `#`은 주석이 아니다.
  - (b) `unit-not-ascii` 수정이 `°C`, 켈빈 기호, 전각 라틴 글자와 `％`, 그리고 제품 단위를 쓰는 네모 단위 글자 열일곱 개를 고친다.
  - 시험: `s2_surface::fixes::a_pair_of_curly_quotes_around_a_mark_changes_together`, `s2_surface::fixes::the_unit_letters_of_the_input_methods_are_spelled_in_ascii`.
  - 변이: (a)는 `text="BOOT # OK”`가 되고, (b)는 `NoFix`다.
- **FR-FNA-31: 고침.**
  - 명령, `call`, `start` 줄 아래에서 첫 토큰이 `test`, `about`, `step`이고 코드로 읽으면 `이름 =`로 시작하는 줄은 인자 줄이다.
  - 시험: `rules::an_argument_named_as_a_title_keyword_takes_spaces_around_its_equals`.
  - 변이: `child-not-allowed`.
- **FR-FNA-32(D-6): 고침.**
  - 공백 머리의 묶음 아래에 들여쓰기에 탭이 있는 줄이 오면 그 줄도 묶이고 머리는 바뀌지 않는다. 그래서 그 뒤 줄도 같은 머리에 묶인다.
  - 지금 동작을 박아 둔 `rules::a_line_under_a_broken_open_line_is_not_taken`을 `rules::a_tab_line_under_a_broken_head_is_held_with_the_lines_after_it`으로 바꿨다.
  - 변이: 4행이 `child-not-allowed`를 받는다.
- **FR-FNA-33: 고침.**
  - `import "lib/x.hbt"`의 `line-invalid`가 원인을 말하는 둘째 문장을 쓴다: 경로는 작은따옴표로 쓰고, `"..."` 안의 `\`는 탈출로 읽힌다. 종류와 범위는 그대로이고, 말뭉치 `fixtures/s2/script/diag/line_invalid.diag`도 그대로다.
  - 시험: `rules::an_import_path_in_double_quotes_names_its_cause`, `kind::tests::the_import_text_is_line_invalid_with_its_own_sentence`.
  - 변이: 모든 `line-invalid`와 같은 문장이다.
- **FR-VER-4: 정적 검사 몫은 고침, 일부는 요청.**
  - 시뮬레이션 사전 점검이 모델이 쓰는 역할(시작 상태, 규칙의 조건, 규칙의 효과)을 프로필에 대어 본다. 없는 역할은 `ModelRoleUnknown`(`model-role-unknown`, subject는 역할)으로 시뮬레이터를 띄우기 전에 거절한다.
  - 공개 함수 `model_refusals(dut, model)`가 계획 없이 같은 답을 준다.
  - stderr의 두 언어는 위 FR-FNA-28이다.
  - 시험: `preflight::a_model_role_the_profile_does_not_have_is_refused_with_the_role`.
  - 변이: 거절이 없다.
  - 요청으로 남긴 것: `hbs check`가 이 함수를 부르는 일과, 모델 파일의 위치("리드에게 요청" 2, 3).
- **FR-VER-8: 고침.**
  - `.hbt`에서 CSV로 바꿀 때 거절은 원인이 된 줄 하나에만 서고, detail이 원인을 이름 짓는다. 원문을 되풀이하지 않는다.
  - 숫자가 아닌 테스트나 step 제목은 그 줄만 거절하고 아래 줄은 따로 본다.
  - 대응이 없는 읽기의 기대는 꼴을 보기 전에 `Unresolved`다.
  - 다른 줄이 읽는 역할의 `uses` 줄은 원인이 아니다.
  - 시험: `scenario_csv::a_refusal_names_its_cause_on_the_line_that_is_its_cause`.
  - 변이: welcome의 네 줄이 모두 Structure이고 detail이 그 줄 그대로이며, 대응 없는 `expect`도 Structure다.

판단 D-6, D-7, D-16에 따른 계약 문서 변경:
- `hbs_script.md`: 4.2(닫는 줄, 1번의 탭 묶음, 4번의 부모를 잃은 줄, 결과 목록), 4.3, 4.4, 18.1(인자 줄), 20(line-invalid의 둘째 문장), 23(CR), 24(따옴표, 단위 글자)
- `hbs_plan.md`: 3.6, 4.10의 7·14·20, 4.12와 4.13.1(새 종류 둘, 기본값의 한계), 4.13.5, 6.2(선택, 프로필 그룹, 해제 동작, 모델 역할), 6.3(철자), 18.6 규칙 6, CSV 표면
- `hbs_catalog.md` 23.6, `hbs_sim.md` 24, `scenario-csv.md`

## 수용 기준별 근거

1. 지시의 지적 스물한 개(FR-ALL-01의 계획 몫과 FR-FNA-28의 계획·시뮬레이터 몫 포함)를 모두 고쳤다. 지적마다 시험 이름과 변이는 위에 있다. FR-VER-4는 정적 검사와 시뮬레이터 몫을 고쳤고, `hbs check` 연결과 모델 파일 위치는 범위 밖이라 요청했다.
2. D-6, D-7, D-16에 걸린 계약 문서(`hbs_script.md` 4.2~4.4, `hbs_plan.md` 4.10의 20과 14, 6.2, 6.3, 4.12)를 같은 커밋에서 고쳤다. 지금 동작을 박아 둔 시험도 바꿨다:
   - `rules::a_line_under_a_broken_open_line_is_not_taken` → `rules::a_tab_line_under_a_broken_head_is_held_with_the_lines_after_it`
   - `rules::a_line_at_the_bound_is_broken_and_one_under_it_is_read`
   - `s2_surface::edits::a_step_moved_out_of_a_loop_reports_the_comment_left_behind_as_reparented` → `s2_surface::edits::a_step_moved_out_of_a_loop_leaves_the_comment_behind`
   - 생성기 `properties::trees`(줄 사이 주석을 한 단계 깊게 쓴다)
3. 사람, 장비, 스크린샷, sleep이 필요한 확인은 없다.
4. 핵심 gate의 마지막 줄은 `[gate] PASS (core: …)`다(아래).

## 설계 결정과 이유

- **D-6을 "닫는 줄"로 구현했다.**
  - 주석 줄과 탭 줄은 그 자리에 줄이 있었다면 닫혔을 열린 줄을 닫는다. 기준은 너비가 그 줄 이상인 열린 줄이다.
  - 이렇게 하면 부모를 잃은 줄이 기존 4.3절의 길(`orphan-indent`나 `indent-jump`)로 간다. 나무는 줄 차례를 지킨다. 처음 시도한 "잃음 표지"는 차례를 깨서 속성 시험에 걸렸다.
  - 결과: 열 0의 주석 뒤에 오는 테스트 본문 줄도 부모를 잃는다. 주석이 된 `test U`일 수 있기 때문이다.
  - 부모 깊이와 자식 깊이 사이의 비배수 주석은 닫지 않는다.
- **FR-FNA-32의 탭 줄.** 공백 머리 아래의 탭 줄은 탭의 너비를 몰라 머리 아래일 수 있다. 그래서 묶는다. 판단 D-6의 "깨진 머리 줄 아래의 줄은 그 머리 줄의 진단 하나로 묶인다"를 그대로 따랐다.
- **FR-FNA-33은 새 종류 대신 `line-invalid`의 둘째 문장으로 했다.**
  - 새 스크립트 종류에는 말뭉치 사례 파일이 필요하다(`fixtures/s2/script/diag/`). 그러려면 `line_invalid.diag`를 바꿔야 하는데, 범위 파일에 `fixtures/`가 없다.
  - 문장은 계약이 아니다. 종류와 범위는 그대로 둔다.
- **D-16의 정적 검사는 error다.** 제목 중복과 `id` 중복이 error이기 때문이다. 이렇게 하면 한 파일 안에서는 제목 하나가 언제나 테스트 하나를 가리킨다. 화면이 제목 글을 넘겨도 정확히 한 테스트가 돈다. 사전 점검의 거절은 여러 파일 실행의 경우다.
- **D-7.** 목록의 프로필은 자기 절차 파일에 그 그룹이 있는지만 본다. 자기 절차 줄은 그 프로필로 도는 실행이 검사한다. 실행 하나가 다른 프로필의 절차 파일을 펼치지 않는다.
- **FR-FNA-13의 한계.** 목록 프로필의 그 역할에 그 한계 종류의 묶음이 없으면 말하지 않는다. 짓지 않고, 가드가 그 실행에서 본다.
- **FR-FNA-17.** 코드 명령의 `call`은 효과 등급과 상관없이 확인되지 않는 자극으로 본다. 동작 줄도 `confirmed_by`가 없으면 등급과 상관없이 확인되지 않는 자극이다(3.6절). 같은 규칙이다.
- **FR-FNA-28.** 쌍둥이와 import 상한의 detail은 전송과 진단에서 한 글로 실린다. 그래서 둘레 글(영어 `detail`)과 같은 언어로 했다.

화면 라벨로 새로 지은 글(상태 낱말이 아닌 것), 영어·한국어 짝:
- `test-name-ambiguous`: "Another test of this file has this name as its title or id. A run that selects tests by name could not tell the two apart." / "이 파일의 다른 테스트가 이 이름을 제목이나 `id`로 쓴다. 이름으로 테스트를 고르는 실행은 둘을 가르지 못한다"
- `window-reversed`: "The window starts after it ends: in within D .. T, D must not be later than T." / "창이 끝보다 늦게 시작한다. `within D .. T`의 D는 T보다 늦지 않아야 한다"
- `line-invalid`의 import 문장: "Write the import path in single quotes ('...'): in \"...\" a backslash is read as an escape." / "import의 경로는 작은따옴표로 쓴다('...'). \"...\" 안의 `\`는 탈출로 읽힌다"
- 그룹 param: "The value is not one of the parameter's type." / "인자의 타입의 값이 아니다", "The lower end of the range is above its upper end." / "범위의 아래 끝이 위 끝보다 크다", "The default is outside the parameter's range." / "기본값이 인자의 범위 밖이다"
- CSV 거절 원인 열네 개(`scenario_csv/reverse.rs`의 `cause` 모듈. 예: "the test title is not a decimal number above the one before (it is the TC# column)" / "테스트 제목이 앞의 것보다 큰 10진 번호가 아님(TC# 열)")
- hbs-sim stderr: "Unavailable (not serving) · 쓸 수 없음(서빙하지 않음)", "The transport broke while serving · 서빙 중에 전송이 끊김". "쓸 수 없음"은 ux 3절의 고정 어휘이고 영어는 Unavailable이다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_plan, hbs_script, hbs_sim, hbs_simhost]; crate entries [hbs_engine, hbs_cli, hbs_files]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md), hbs_view_source (docs/interfaces/hbs_script.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2350 file(s) from 51 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 580 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **D-6이 다른 꾸러미의 시험을 깬다(핵심 gate 밖).**
  - `crates/hbs_view_steps/tests/steps/moves.rs`의 `leaving_a_loop_reports_reparented_comment_and_reindented_old_lines` 입력은 `repeat 2` 아래에서 `  # remains`(너비 2)가 `    step Check` 위에 있는 꼴이다.
  - D-6에서 그 `step`은 `orphan-indent`이고 옮기기는 `BrokenContext`다. 이 크레이트에서 같은 꼴의 시험은 깊은 주석으로 바꿨다.
  - D-6 아래에서는 맞는 문서에서 `MoveBlock`이나 `RemoveBlock`이 `reparented`를 내는 길이 사실상 없다. 앞 주석이 옮긴 줄보다 얕으면 그 줄이 부모를 잃기 때문이다. `InsertUses`의 `reparented`는 남는다.
  - gpui 크레이트(`hbs_view_*`, `hbs_workspace`, `hbstudio`)의 시험은 N 차선이라 돌리지 않았다. 문자열 안 `.hbt`를 대략 훑어 새로 부모를 잃는 줄을 찾았고, 위의 하나만 나왔다.
- **FR-VER-4.** `SimModel`의 역할 이름에는 모델 파일의 범위가 없다(조건의 범위는 조건 글 안의 자리다). 그래서 거절은 역할 이름만 싣고 "파일과 위치"는 싣지 못한다.
- **FR-FNA-13.** 건너뛴 테스트(실행의 프로필이 목록에 없음)의 목록 프로필 값은 지금처럼 있는지만 본다. 그 테스트의 줄을 목록 프로필로 묶지는 않는다.
- **FR-FNA-28.** 쌍둥이 거부 글은 영어 한 벌이다. 화면 언어에 따라 바뀌려면 전송 `detail`이 두 언어를 실어야 하는데, 그것은 프로토콜 변경이다.
- 루트 `fixtures/`는 바꾸지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `hbs_view_steps`의 `leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`(위)의 입력을 D-6에 맞게 바꿔야 한다. 그 시험이 보던 `reparented`는 D-6에서 맞는 문서로는 생기지 않는다. 다른 G 차선 시험에도 같은 꼴(부모와 자식 사이의 얕은 주석, 열 0의 주석 뒤 본문 줄)이 있을 수 있다. 전체 gate로 확인이 필요하다.
2. FR-VER-4의 `hbs check` 몫(FX-CLI): `hbs check`가 `identity_refusals`처럼 `hbs_plan::model_refusals(dut, model)`를 불러 그 줄을 써야 정적 검사가 모델의 역할 잘못을 보인다.
3. FR-VER-4의 "모델 파일의 위치": `hbs_bench`의 모델 복호가 역할 이름의 범위를 지녀야 거절이 위치를 실을 수 있다. 하려면 계약 변경이다.
4. FR-FNA-33을 전용 종류(`import-needs-raw` 같은 것)로 하려면 `fixtures/s2/script/diag/`의 말뭉치 변경이 범위에 들어야 한다. 지금은 `line-invalid`의 둘째 문장이다.
5. 핵심 gate에서 `hbs_cli` 시험이 `hbs-driver-t32.exe`와 `hbs-adapter-rig.exe`를 찾는데, core 모드의 실행 파일 빌드(`-p hbs_testkit -p hbs_simhost -p hbs_driver_std --bins`)는 이 둘을 짓지 않는다. 처음 gate에서 두 시험이 그 때문에 실패했고, `cargo build -p hbs_adapter -p hbs_driver_t32 --bins`로 미리 지은 뒤 통과했다. `tools/`의 `testBins.map` 확인을 바란다.
6. 소유자 확인 필요: 새 진단 문장, CSV 거절 원인, hbs-sim stderr 줄이 화면과 명령줄에서 어떻게 보이는지.

REPORT FX-PLAN 82c80ae4f3b1cea180355f6918b043383efaab5c gate=PASS
