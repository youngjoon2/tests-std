# S1-11 보고
- rev: 14 | package: S1-11 | status: done
- branch: pkg/S1-11 | commit: f5b066e934615cf9c9ba7084493d941a82e2464c | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S1-11\report.md` 쓰기를 막았다. brief에 "파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다"고 되어 있어 보고서 전체를 여기에 둔다. 리드가 그 경로로 옮겨 달라. worktree `D:\hbstudio-wt\n1`의 작업 트리는 깨끗하다. 이번 회차에 커밋 하나를 더했고, 보고한 커밋 61dc60c는 다시 쓰지 않았다.)

## 변경 요약

수정 회차다. `fix.md`의 결함마다 한 일:

- **F1 고침.** `windows::a_breaking_always_sample_across_the_end_is_an_edge_straddle`.
  - 사례: 1 s 창의 `always main.voltage in 11 V .. 13 V`에서 d + T에 물은 표본이 9 V를 1.05 s에 답한다.
  - 기대: 판정 불가(`edge_straddle`). 표본 11, 근거 [0, 1.05 s], gap 100 ms, 값과 출처는 없다. 테스트의 판정도 fold로 본다.
  - `judge.rs`에서 어긴 표본이 걸치는 갈래를 지우면 `pass`가 나오고 이 시험이 깨진다.
- **F2 고침.** 시험 둘을 더했다.
  - `context::an_inconclusive_or_erring_window_of_the_setup_stops_before_the_body`: `setup`의 `main.set` 아래 `within 200 ms` 창에 `expect main.setpoint.voltage in 11 V .. 13 V`와 `expect main.output == off`를 둔다.
    - 첫 표본의 출처가 `commanded_unconfirmed`: 그 줄은 판정 불가(약한 근거)다. 같은 순간의 `output` 읽기와 판정을 마친 뒤 멈춘다.
    - 첫 표본 읽기가 `not_sent`: 그 줄은 오류다. 그 자리에서 멈추고 창의 다른 줄은 미평가(`earlier_error`)다.
  - `context::an_inconclusive_or_erring_check_of_the_setup_stops_before_the_body`: 창 밖 `setup` 검사의 읽기가 `commanded_unconfirmed`(판정 불가)인 경우와 `not_sent`(오류)인 경우.
  - 네 경우 모두 기대 줄 전체를 손으로 쓰고 `assert_lines`로 견준다. 본문 판정 줄은 미평가(`earlier_error`)이고, `teardown`이 돌고, `flow`는 `stopped_on_error`다. fold로는 `(error, setup_failed)`다.
  - 검토가 든 세 변이를 하나씩 넣어 보았다.
    - 1130에서 `Inconclusive(_)`를 빼면 앞의 시험이 깨진다.
    - 1133에서 `Section::Setup`을 빼면 앞의 시험이 깨진다.
    - 1163을 `Fail | Error`로 좁히면 뒤의 시험이 깨진다.
- **F3 고침.** `windows::an_always_pass_names_the_lowest_origin_of_its_samples`.
  - 사례: 300 ms의 표본은 `acknowledged`, 마지막(d + T) 표본은 12.5 V `setpoint_readback`, 나머지는 `measured`다.
  - 기대: 통과 줄의 값은 12.5 V(마지막 표본), 출처는 `acknowledged`(가장 낮은 출처)다.
  - 마지막 표본의 출처를 쓰도록 바꾸면 깨진다.
- **F4 고침.** `guard::a_value_below_zero_that_cannot_be_compared_is_incomparable`.
  - 사례: `voltage` 묶음이 A인 프로필에서 되읽은 값이 `-5 V`다. 견줄 수 없으면서 음수다.
  - 기대: 항목은 `incomparable`이다. 음의 값 점검을 비교 앞으로 옮기면 깨진다.
  - 인자 쪽은 지은 계획으로 닿을 수 없다. 음수 인자는 계획기가 `limit-negative`로 막고, 묶음이 없으면 `limit-unbound`로 막는다. 그래서 되읽은 필드로만 보였다.
- **F6 고침.** `src/judge.rs`를 바꾸었다.
  - `Int`끼리는 양처럼 차례와 같음으로 견준다(`InRange` 포함).
  - `Bool`끼리는 같음과 다름만 견준다.
  - 그 밖의 종류가 다른 값, 낱말과 참거짓의 차례나 범위는 지금처럼 견줄 수 없음이다.
  - `Holds::Incomparable`과 `holds`의 주석을 맞추었다.
  - 새 모듈 `tests/compare/`를 더했다. 타입은 `supply@1`을 손으로 바꾼 것이다(정수 읽기 `count`, 참거짓 읽기 `enabled`, 안전 확인 `enabled == false`). 포트는 각본 포트다.
    - `a_truth_value_confirms_the_safe_state`: 확인 읽기 `false`는 `confirmed`, `true`는 `failed`다.
    - `integers_and_truth_values_are_judged_by_their_value`:
      - `count` 3은 `== 3`, `!= 4`, `< 4`, `>= 3`, `in 1 .. 3`에서 통과하고 `> 3`에서 실패한다.
      - `enabled` 참은 `== true`, `!= false`에서 통과하고 `== false`에서 실패한다.
      - `enabled < true`와 `enabled in false .. true`는 오류다.
  - 정수 갈래나 참거짓 갈래를 빼면 이 시험들이 깨진다.
- **F7 고침.** 지금 코드의 선택과 차례를 받아들이고 그것을 보는 시험을 더했다: `windows::a_meeting_always_sample_across_the_end_is_an_edge_straddle`.
  - 1 s 창에서 맞는 마지막 표본이 걸친다: `edge_straddle`.
  - 길이 0인 창에서 하나뿐인 맞는 표본이 걸친다: `edge_straddle`. 표본 부족보다 앞이다.
  - 첫 표본이 늦은 창(`on`이 250 ms 늦게 답한다)에서 맞는 마지막 표본이 걸친다: `observation_gap`. 덮임 점검보다 뒤다.
  - 311이나 333을 지우면 깨진다. 333과 334, 332와 333의 차례를 바꿔도 깨진다.
- **F8 고침.** `lost::port_lost_at_every_other_exchange`의 안전 계획 저장 부분을 세 경우로 넓혔다.
  - `Written(ReplyLost)`: `safe_plan` 줄 `unknown`, `{kind: reply_lost}`.
  - `Written(Deadline)`: `unknown`, `{kind: deadline}`.
  - `NotWritten`: `not_sent`, `PortLost::detail`.
  - 세 경우 모두 결함 줄, 끝 상태 `unknown`, `Finished(PortLost)`를 본다. 늘 `not_sent`와 `PortLost::detail`을 쓰도록 바꾸면 깨진다.
- **F5**: 보류다(`fix.md`). 바꾸지 않았다.

**변이 확인.** 위의 변이 열두 개(F1, F2 셋, F3, F4, F6 둘, F7 셋, F8)를 하나씩 넣고 통합 시험을 돌렸다. 변이마다 그 결함의 시험만 깨졌다. 소스는 되돌렸고, 커밋한 내용으로 핵심 gate를 다시 통과시켰다.

**이번 회차에 바뀐 파일:**
- `src/judge.rs`: 비교(F6).
- `tests/compare/mod.rs`: 새 모듈. `tests/hbs_engine.rs`에 모듈을 등록했다.
- `tests/context/mod.rs`: 구동 도우미 `run`이 실패 답만이 아니라 아무 답으로나 첫 호출 하나를 바꾼다. F2의 시험 둘을 더했다.
- `tests/windows/mod.rs`: F1, F3, F7. 글 `LATE_ON`은 이름만 `ALWAYS_VOLTAGE`로 바꾸었다.
- `tests/guard/mod.rs`(F4), `tests/lost/mod.rs`(F8).

시험은 통합 시험 75개와 문서 예 7개다. 앞 회차에는 통합 시험이 67개였다.

**앞 회차의 구현**(그대로다):
- `Engine::new`와 `Engine::handle`의 본문을 채우고 `EngineError::NotInThisStage`를 없앴다. 공개 표면은 그 갈래 하나 말고 바뀌지 않았다.
- `src/engine.rs`: `new`는 계획을 선언에 맞추고(`fit`) 실행 문맥을 짓는다. `handle`은 복사본에서 입력을 받고, 받았을 때만 상태를 바꾼다.
- `src/fit.rs`: 3절의 다섯 규칙.
- `src/guard.rs`: 6절의 가드. `CheckedCall`은 이 모듈만 짓는다.
- `src/judge.rs`: 조건 판정, 창 밖 `expect`, 창 줄, 끝 상태표.
- `src/run.rs`: 상태 기계. 안전 계획, 테스트, 창, 문맥, 끝 안전화, 포트 잃음, 받지 않는 입력.
- `tests/`: `skeleton/`을 `fitting/`으로 바꾸었다. 시험 모듈은 `harness`, `lines`, `scenarios`, `replay`, `guard`, `context`, `windows`, `replies`, `safing`, `lost`, `inputs`, `properties`이고, 이번 회차에 `compare`를 더했다.

## 수용 기준별 근거

**1. 13절 "구현 꾸러미가 닫는 것"**
- **시뮬레이터 시나리오 다섯**: `scenarios::pass_gives_the_reference_lines`, `fail_current_...`, `fail_teardown_...`, `foreign_setpoint_refuses_the_on_and_never_calls_it`, `no_verdict_...`, 그리고 `nothing_ends_at_once`. 엔진이 낸 몸은 머리와 꼬리를 뺀 `events_<id>()`와 줄마다 `==`로 같다. 호출 기록은 `hbs_sim.md` 13.2절과 같다.
- **재생 상대 시나리오 둘**: `replay::peer_faults_gives_the_reference_lines`, `replay::sim_lost_gives_the_reference_lines`.
- **11절 사례마다 시험**:

  | 사례 | 시험 |
  |---|---|
  | `limit_runtime` | `guard::limit_runtime_refuses_against_the_run_time_profile` |
  | `limit_rules`(둘) | `guard::limit_rules_name_the_rule_a_read_back_value_broke`. 규칙의 차례는 `guard::a_value_below_zero_that_cannot_be_compared_is_incomparable`(F4) |
  | `unbound_runtime` | `guard::unbound_runtime_refuses_before_any_read` |
  | `effect_refused` | `guard::effect_refused_names_the_effect_class` |
  | `args_mismatch`(둘) | `fitting::arguments_other_than_the_verb_declares_do_not_fit` |
  | `precondition_<cause>`(일곱) | `guard::precondition_causes_name_why_the_read_back_cannot_be_used` |
  | `setup_expect_fails` | `context::setup_expect_fails_stops_before_the_body`. 판정 불가와 오류는 `context::an_inconclusive_or_erring_window_of_the_setup_stops_before_the_body`, `..._check_of_the_setup_...`(F2) |
  | `teardown_expect_fails` | `context::teardown_expect_fails_is_a_cleanup_failure` |
  | `teardown_action_fails` | `context::teardown_action_fails_keeps_the_verdict` |
  | `earlier_error` | `context::earlier_error_stops_the_body` |
  | `weak_origin` | `windows::weak_origin_is_inconclusive_at_once` |
  | `observation_gap` | `windows::observation_gap_when_the_first_sample_is_late` |
  | `edge_straddle` | `windows::edge_straddle_when_the_only_match_lies_across_the_end`(`expect`), `windows::a_breaking_always_sample_across_the_end_is_an_edge_straddle`(F1), `windows::a_meeting_always_sample_across_the_end_is_an_edge_straddle`(F7) |
  | `too_few_samples` | `windows::too_few_samples_in_a_window_of_length_zero` |
  | `reply_<kind>` | `replies::every_reply_becomes_the_line_result_as_it_is` |
  | `end_state_<cell>` | `safing::every_cell_of_the_end_state_table`, 참거짓 확인은 `compare::a_truth_value_confirms_the_safe_state`(F6) |
  | `two_roles` | `safing::two_roles_are_made_safe_in_the_reverse_order_of_power`, `safing::the_powered_roles_come_first_then_the_open_order` |
  | `port_lost`(셋) | `lost::port_lost_in_a_window` |
  | `port_lost_confirming`(둘) | `lost::port_lost_while_confirming` |

- **표 밖의 시험**:
  - `lost::port_lost_during_a_wait_writes_no_wait_line`, `lost::port_lost_at_every_other_exchange`(안전 계획 저장 셋(F8), 기한이 지난 동작, 안전 요청 둘), `lost::port_lost_keeps_the_end_states_already_written`
  - `windows::a_passed_sample_instant_is_visited_late`, `windows::each_line_is_sampled_at_its_own_period`, `windows::an_always_pass_names_the_lowest_origin_of_its_samples`(F3)
  - `context::an_error_in_a_window_of_the_body_stops_at_once`, `context::a_wait_records_how_late_its_time_was_reached`
  - `compare::integers_and_truth_values_are_judged_by_their_value`(F6)
  - `guard`의 인자 규칙, `safing::the_run_goes_on_when_the_safe_plan_was_not_stored`, `fitting`에서 3절 규칙마다 하나
- **거부된 호출은 포트 기록에 없다**: 거부 사례마다 `Ran::members()`로 견준다.
- **결정성**: `scenarios::the_same_inputs_give_the_same_effects`, `properties::the_same_answers_give_the_same_effects`.
- **4.4절의 받지 않는 입력**: `inputs::inputs_that_do_not_answer_are_refused_and_change_nothing`, `inputs::started_opens_every_role_once_with_one_channel`, `inputs::a_plan_without_tests_ends_at_started`, `properties::inputs_that_do_not_answer_change_nothing`.
- **속성 시험 셋은 `ProptestConfig { failure_persistence: None, .. }`로 돈다.** 이번 회차에 바꾸지 않았다.

**2. `NotInThisStage` 없음.** `crates/hbs_engine` 안에 그 낱말이 없다. 골격 시험은 `fitting::every_runnable_plan_of_the_slice_fits_its_declarations`로 바뀌었다.

**3. 핵심 gate PASS.** 범위의 `crate` 항목인 `hbs_cli`의 clippy와 시험도 함께 돌았다. 출력은 아래에 있다.

**4. 기준 사건과 같다.** fixture는 고치지 않았고 어긋난 곳이 없다. 기준 사건 여덟에는 정수와 참거짓 값이 없어서 F6의 비교 변경이 그 결과를 바꾸지 않는다. 시나리오 시험은 모두 통과한다.

**5. 결정 (a)대로다.** `limit_runtime`은 최대가 24 V인 손 지은 프로필로 지은 계획을 `dut_board_a()`로 돌린다. `unbound_runtime`은 `dut_board_a()`로 지은 계획을 `dut_no_feeds()`로 돌린다.

**6. 깎지 않고 거부한다.** 어긴 규칙을 가르고, 인자 이름이 맞지 않으면 `ContextMismatch`이고, `CheckedCall`은 가드만 짓는다. 앞 회차와 같다. 규칙의 차례는 F4의 시험이 본다.

**7. 별도 검토.** 검토가 끝났다. 이 회차는 그 결함을 고친 것이다(ADR 0026: 재검토 없음).

## 설계 결정과 이유

이번 회차:
1. **비교의 모양(F6).**
   - `order`는 차례가 있는 쌍(같은 차원의 양 둘, 정수 둘)의 차례를 준다. `compare`와 `InRange`가 그것을 함께 쓴다.
   - 차례가 없는 쌍 가운데 같음과 다름만 있는 것(낱말 둘, 참거짓 둘)은 따로 본다. 그 밖은 `Incomparable`이다.
   - 양의 결과는 바뀌지 않는다. `Quantity::compare`의 오류는 앞처럼 견줄 수 없음이다.
2. **F2 시험의 창에 줄을 둘 둔 이유.** 5.5절 `setup` 행은 "실패와 판정 불가는 그 순간의 읽기를 마친 뒤, 나머지는 그 자리에서" 멈춘다고 적는다. 줄이 둘이면 한 시험에서 두 갈래가 보인다. 판정 불가 뒤에는 같은 순간의 `output` 판정이 있고, 오류 뒤에는 그 줄이 미평가다.
3. **F6 시험은 각본 포트로 답한다.** 손 지은 읽기 `count`와 `enabled`에는 쌍둥이 정의가 없다. 시험은 엔진의 판정만 본다.

앞 회차(그대로다):
1. 거래식 `handle`: 바뀌는 `Run`만 복제하고 계획과 선언은 `Context`에 둔다.
2. 계획을 실행 프로그램으로 옮긴다. 나중 계약의 노드 갈래는 `ContextMismatch`로 거부한다(F5 보류).
3. 가드의 단계를 타입으로 묶었다(`admit` → `Admitted` → `next`). 사전 조건 읽기가 다 지나기 전에는 동작 호출을 지을 길이 없다.
4. 창 줄은 집계만 가진다.
5. 표본 순간은 가장 이른 미판정 순간부터 찾고, 지난 순간은 늦게 찾아간다.
6. 끝 상태표는 함수 하나다.
7. 엔진 상태에 맵이 없다.
8. 생길 수 없는 상태에는 panic 대신 `ContextMismatch`나 `UnexpectedInput`으로 답한다.
9. 시험 구조: 쌍둥이 포트와 훅, 각본 포트, 손 빌더로 쓴 기대 줄, fold로 본 판정.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 exter
nal packages before target filtering
[gate] Selection: owners of changed files [hbs_engine]; crate entries [hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 297 file(s) from 21 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

`fix.md`가 받아들인 읽기다. 문서에는 단계 끝의 문서 꾸러미가 적는다.

1. **gap**: 답이 늦은 동작의 창에서 첫 표본으로 판정한 줄의 gap은 s에서 첫 물음까지의 거리다.
2. **`always`의 맞는 표본이 창 끝에 걸치면** 판정 불가(가장자리에 걸침)다. 차례는 덮임 점검 다음, 표본 부족 앞이다(F7, 계약의 문제 1). 이번 회차에 시험을 더했다.
3. **`u64` ns를 넘는 시각**은 `u64::MAX`에서 멈춘다.
4. **표본과 창 밖 `expect`의 판단 차례**:
   1. `done`이 아님과 필드 없음은 오류다.
   2. 약한 출처는 판정 불가다. 그 표본은 센다.
   3. 견줄 수 없는 값은 오류다. 그 표본은 세지 않는다.
   4. 그다음에 비교한다.
5. **비교.** 이번 회차에 바뀌었다(F6, 계약의 문제 2).
   - 양과 양은 `Quantity::compare`로, 정수와 정수는 수로 견준다. 둘 다 차례와 같음이 있고 `InRange`를 받는다.
   - 낱말과 낱말, 참거짓과 참거짓은 `==`와 `!=`만 받는다.
   - 그 밖은 견줄 수 없음이다.
   - 5.3절의 "비교" 문장에 정수와 참거짓을 더해야 한다.
6. **`requires_fresh` 읽기가 여럿이면** 선언 순서로 읽고, 첫 거부가 답이다.
7. **`Engine::new` 4번**: 동작의 `requires_fresh` 읽기가 그 타입의 레벨 읽기여야 한다.
8. **하한 미만 노트**는 `min`과 `min_origin`이 둘 다 있을 때만 쓴다(계약의 문제 3, 지금대로 둔다).
9. **문맥마다 멈추는 때**:
   - 본문: 실패가 멈춤을 기다리는 동안 같은 순간의 읽기가 오류를 내면 그 자리에서 멈춘다. 이유는 먼저 온 실패를 따른다.
   - `setup` 창: 실패와 판정 불가는 그 순간의 읽기를 마친 뒤 멈춘다.
   - 창 밖 `expect`: 통과가 아니면 곧바로 멈춘다.
   - `teardown` 창: 오류는 그 줄만의 것이다.
10. **그 밖의 둘**: 동작의 `Done` 답에 값이 있어도 줄에 쓰지 않는다. 테스트가 없는 계획의 `Started`도 4.4절의 역할 규칙으로 본다.

남은 것:
- **F5**(보류): 1단계에 없는 노드 갈래의 `ContextMismatch`가 어느 역할을 댈지. 계약 25가 정한다.
- **F4의 인자 쪽**: 지은 계획으로는 닿지 않는다. 계획기가 같은 규칙으로 먼저 막는다. 그래서 되읽은 필드로만 시험했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 문서 꾸러미에서 `hbs_engine.md`의 골격 문장(머리의 "상태", 2절의 골격 표, 14절의 `skeleton` 시험 설명)을 정리해 달라. 위 "계약과 다른 점"의 2와 5(5.3절의 `always` 걸침과 비교)도 함께 적어 달라. 이 꾸러미는 `docs/`를 고치지 않았다.
2. 이 보고서를 `D:\hbstudio-wt\coord\packages\S1-11\report.md`에 옮겨 달라(쓰기가 막혔다).
