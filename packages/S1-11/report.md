# S1-11 보고
- rev: 14 | package: S1-11 | status: done
- branch: pkg/S1-11 | commit: 61dc60c4dacaadca16abbc8563db80ec189991ba | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S1-11\report.md` 쓰기를 막았다. brief의 "파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다"에 따라 보고서 전체를 여기에 둔다. 리드가 그 경로에 옮겨 달라. worktree `D:\hbstudio-wt\n1`의 작업 트리는 깨끗하고, 커밋 하나다.)

## 변경 요약

`hbs_engine`의 두 본문 `Engine::new`와 `Engine::handle`을 채우고 `EngineError::NotInThisStage`를 없앴다. 공개 표면(시그니처, 파생, 오류 갈래)은 그 갈래 하나 말고 바뀐 것이 없다.

- `src/engine.rs`: `new`는 계획을 선언에 맞추고(`fit`) 실행 문맥을 짓는다. `handle`은 실행 상태(`Run`)의 복사본에서 입력을 받고, 입력을 받았을 때만 원래 상태를 바꾼다(8절 10: 오류는 엔진을 바꾸지 않는다).
- `src/fit.rs`(새 파일): 3절의 다섯 규칙. 계획을 실행 프로그램(역할, 테스트, 세 가지 노드)으로 옮긴다.
- `src/guard.rs`: 6절의 가드.
  - `admit`이 효과 등급, 묶음, 인자 값을 이 순서로 본다.
  - `Admitted::next`와 `Awaiting::judge`가 사전 조건 읽기를 내고 그 답을 판단한다.
  - `read`가 레벨 읽기 호출을 짓는다.
  - `CheckedCall`은 이 모듈만 짓는다. 필드가 비공개이고, compile_fail 문서 예 넷은 그대로다.
- `src/judge.rs`(새 파일): 조건 판정, 창 밖 `expect`, 창 줄의 표본과 창 끝(5.3, 5.4절), 끝 상태표(5.7절).
- `src/run.rs`(새 파일): 상태 기계. 안전 계획 저장, 테스트(enter, setup, 본문, teardown, leave), 창의 표본 순간 방문, 문맥(5.5절), 끝 안전화, 포트 잃음(5.8절), 4.4절의 받지 않는 입력.
- `src/lib.rs`: 골격 문구를 뺀 크레이트 문서.
- `tests/`:
  - `skeleton/`을 지우고 `fitting/`(`Engine::new`의 동작 시험)으로 바꾸었다.
  - 새 모듈: `harness`(구동기, 쌍둥이 포트, 각본 포트), `lines`(기대 줄을 손으로 짓는 빌더, 글에서 계획 짓기, fold), `scenarios`, `replay`, `guard`, `context`, `windows`, `replies`, `safing`, `lost`, `inputs`, `properties`.
  - `steps/`는 그대로 두었다. `surface/`는 머리 주석 한 줄("skeleton" 낱말)만 고쳤다.

시험은 통합 시험 67개와 문서 예 7개다.

## 수용 기준별 근거

**1. 13절 "구현 꾸러미가 닫는 것"**

- **쌍둥이 포트의 시뮬레이터 시나리오 다섯**: `scenarios::pass_gives_the_reference_lines`, `fail_current_gives_the_reference_lines`, `fail_teardown_gives_the_reference_lines`, `foreign_setpoint_refuses_the_on_and_never_calls_it`, `no_verdict_gives_the_reference_lines`. `nothing_ends_at_once`도 있다.
  - 엔진이 낸 `Record`의 몸은 머리와 꼬리를 뺀 `events_<id>()`와 `==`로 같다.
  - 호출 기록은 `hbs_sim.md` 13.2절의 표와 같다. `pass`는 21개다. `foreign_setpoint`는 `setpoint`, `output`, `off`, `output`이고 `on`이 없다.
- **재생 상대 시나리오 둘**: `replay::peer_faults_gives_the_reference_lines`와 `replay::sim_lost_gives_the_reference_lines`. `peer_faults`의 읽기 원문은 `TEXT_RAW_RESULTS`의 두 줄을 `Unknown(NotUnderstood)`로 준다. 두 시험 모두 각본의 답을 다 썼는지 본다.
- **11절 사례마다 시험**:

  | 사례 | 시험 |
  |---|---|
  | `limit_runtime` | `guard::limit_runtime_refuses_against_the_run_time_profile`(정적 진단의 노트와 같은 항목인지도 본다) |
  | `limit_rules`(둘) | `guard::limit_rules_name_the_rule_a_read_back_value_broke` |
  | `unbound_runtime` | `guard::unbound_runtime_refuses_before_any_read`(`on`과 `set`) |
  | `effect_refused` | `guard::effect_refused_names_the_effect_class`(`destructive`, `unguarded`) |
  | `args_mismatch`(둘) | `fitting::arguments_other_than_the_verb_declares_do_not_fit` |
  | `precondition_<cause>`(일곱) | `guard::precondition_causes_name_why_the_read_back_cannot_be_used`(답 13개: `Unknown`의 원인 다섯, 장비와 어댑터의 거부, 낱말과 다른 차원의 읽을 수 없는 값) |
  | `setup_expect_fails` | `context::setup_expect_fails_stops_before_the_body` |
  | `teardown_expect_fails` | `context::teardown_expect_fails_is_a_cleanup_failure` |
  | `teardown_action_fails` | `context::teardown_action_fails_keeps_the_verdict`(창 줄이 미평가 `earlier_error`를 받고 다음 노드가 돈다) |
  | `earlier_error` | `context::earlier_error_stops_the_body` |
  | `weak_origin` | `windows::weak_origin_is_inconclusive_at_once`(창 안과 창 밖) |
  | `observation_gap` | `windows::observation_gap_when_the_first_sample_is_late` |
  | `edge_straddle` | `windows::edge_straddle_when_the_only_match_lies_across_the_end` |
  | `too_few_samples` | `windows::too_few_samples_in_a_window_of_length_zero` |
  | `reply_<kind>` | `replies::every_reply_becomes_the_line_result_as_it_is`(답 10개) |
  | `end_state_<cell>` | `safing::every_cell_of_the_end_state_table`(확인 읽기 9가지 × 안전 응답 6가지) |
  | `two_roles` | `safing::two_roles_are_made_safe_in_the_reverse_order_of_power`, `safing::the_powered_roles_come_first_then_the_open_order` |
  | `port_lost`(셋) | `lost::port_lost_in_a_window` |
  | `port_lost_confirming`(둘) | `lost::port_lost_while_confirming` |

  표 밖에 더한 시험:
  - `lost::port_lost_during_a_wait_writes_no_wait_line`, `lost::port_lost_at_every_other_exchange`(안전 계획 저장, 기한이 지난 동작, 안전 요청), `lost::port_lost_keeps_the_end_states_already_written`
  - `windows::a_passed_sample_instant_is_visited_late`, `windows::each_line_is_sampled_at_its_own_period`
  - `context::an_error_in_a_window_of_the_body_stops_at_once`, `context::a_wait_records_how_late_its_time_was_reached`
  - `guard`의 인자 규칙: `above_max` 둘을 한 줄에, `incomparable`, 같은 차원의 다른 단위
  - `safing::the_run_goes_on_when_the_safe_plan_was_not_stored`
  - `fitting`에서 3절 규칙마다 하나
- **거부된 호출은 포트 기록에 없다**: 거부 사례마다 시험이 `Ran::members()`로 호출 기록을 견준다.
- **결정성**: `scenarios::the_same_inputs_give_the_same_effects`, `properties::the_same_answers_give_the_same_effects`.
- **4.4절의 받지 않는 입력**:
  - `inputs::inputs_that_do_not_answer_are_refused_and_change_nothing`: 시나리오 넷의 모든 단계에서 받지 않는 입력을 먼저 넣는다. 그 실행의 효과가 넣지 않은 실행과 같다.
  - `inputs::started_opens_every_role_once_with_one_channel`, `inputs::a_plan_without_tests_ends_at_started`, 끝난 뒤의 `AlreadyFinished`.
  - `properties::inputs_that_do_not_answer_change_nothing`.
- **속성 시험 셋은 `ProptestConfig { failure_persistence: None, .. }`로 돈다.**
  - 무작위 포트가 내는 것: 모든 답 갈래, 모든 출처, 빠진 필드, 늦은 답, 저장되지 않은 안전 계획, 아무 교환에서나 포트 잃음.
  - 보는 것:
    - panic이 없다.
    - 4.1절의 효과 모양, 호출 번호, 기한이 지켜진다.
    - 동작 줄 하나에 동작 호출이 하나 있고, 거부된 줄에는 호출이 없다. 읽기 줄 하나에 읽기 호출이 하나 있다.
    - enter와 leave가 짝을 이루고, 채널마다 끝 상태가 하나다.
    - 시각이 있는 줄에는 언제나 시계가 있다.
    - 실행이 `PortLost`로 끝나는 것은 포트를 잃었을 때뿐이다.
  - 무작위 포트가 실제로 포트 잃음과 거부를 한 실행 안에서 함께 만드는지, 임시 단언을 넣었다 되돌려 확인했다.

**2. `NotInThisStage` 없음**: `crates/hbs_engine` 안에 그 낱말이 없다. 골격 시험(`tests/skeleton/`)은 `tests/fitting/`의 동작 시험으로 바뀌었다. `every_runnable_plan_of_the_slice_fits_its_declarations`가 돌 수 있는 계획 여덟을 모두 받는다.

**3. 핵심 gate PASS**: 범위의 `crate` 항목인 `hbs_cli`의 clippy와 시험도 함께 돌았다. 아래에 출력을 붙였다.

**4. 기준 사건과 같다**: fixture는 고치지 않았고 어긋난 곳이 없었다.

**5. `limit_runtime`과 `unbound_runtime`은 결정 (a)대로다**: 최대가 24 V인 손 지은 프로필로 지은 계획을 `dut_board_a()`로 돌리고, `dut_board_a()`로 지은 계획을 `dut_no_feeds()`로 돌린다. `fitting::limits_are_not_looked_at_when_the_engine_is_made`가 `new`가 한계를 보지 않는다는 것을 따로 본다.

**6. 깎지 않고 거부한다, 어긴 규칙을 가른다, `ContextMismatch`, `CheckedCall`은 가드만 짓는다**:
- 거부 줄의 항목이 `AboveMax`, `Negative`, `Incomparable`로 갈린다(`guard` 시험).
- 인자 이름이 선언과 맞지 않는 계획은 `new`가 `ContextMismatch { role: main }`으로 거부한다(`fitting` 시험).
- `CheckedCall`의 필드는 `guard` 모듈 안에서만 보인다.

**7. 별도 검토**: 주도 세션의 몫이다.

## 설계 결정과 이유

1. **거래식 `handle`.** 바뀌는 상태(`Run`: 시계, 호출 수, 연 역할, `energize` 순서, 끝 상태를 쓴 역할, 단계, 걸린 교환)만 복제한다. 계획과 선언은 바뀌지 않는 문맥(`Context`)에 둔다. 그래서 "오류는 엔진을 바꾸지 않는다"가 구조로 보장된다. 복제하는 것은 작은 커서와 창 줄의 집계뿐이다.
2. **계획을 실행 프로그램으로 옮긴다.** `PlanNodeKind`가 `#[non_exhaustive]`라서 와일드카드 갈래가 있어야 한다. 실행 중에 그 갈래를 만나지 않도록 `new`에서 미리 옮긴다. 나중 계약의 노드 갈래(이 빌드에는 없다)는 `ContextMismatch`로 거부하고, 계획의 첫 역할을 든다. 계획에 역할이 없으면 프로필 이름을 든다.
3. **가드의 단계를 타입으로 묶었다.** `admit`가 `Admitted`를 주고, `next`가 `Read(CheckedCall, Awaiting)`이나 `Send(CheckedCall, below_min)`를 준다. 사전 조건 읽기가 다 지나기 전에는 동작 호출을 지을 길이 없다. 가드는 호출마다 `Arc<Registry>`에서 타입을, `Arc<DutProfile>`에서 묶음을 읽는다. 계획의 값은 점검할 대상일 뿐이다.
4. **창 줄은 집계만 가진다**: 표본 수, 첫 물음, 마지막 물음과 답, gap, 덮임, d + T에 물은 표본의 유무, 마지막 값, 가장 낮은 출처. 줄마다 메모리가 일정하다.
5. **표본 순간 방문.** 아직 판정되지 않은 줄들의 다음 순간 가운데 가장 이른 것을 찾는다. 그 순간이 지금보다 늦으면 `WaitUntil`을 내고, 아니면 곧바로 그 순간의 줄을 줄 순서로 읽는다. 지난 순간은 건너뛰지 않고 늦게 찾아간다. 엔진은 지금과 같은 시각을 요청하지 않는다.
6. **끝 상태표는 함수 하나다**(`judge::end_state`, `judge::unconfirmed`). 확인 읽기의 답과 잃은 확인 읽기가 같은 표를 지난다.
7. **엔진 상태에 맵이 없다.** `Vec`과 줄 순서만 쓴다(8절 4).
8. **실행 중에 생길 수 없는 상태**(선언이 바뀌어야 생긴다)는 panic 대신 `ContextMismatch`나 `UnexpectedInput`으로 답한다. `UnexpectedInput`의 글은 "the run has no step that waits for this input"이다. 이 경로에는 닿을 수 없어서 시험이 없다.
9. **시험 구조.**
   - 쌍둥이 포트는 `hbs_sim::World` 위에서 11절의 규약대로 돈다. 훅(호출 훅의 `Hooked::Twin`, `Late`, `Instead`와 안전, 저장, 대기 훅)으로 사례에 필요한 답만 바꾼다.
   - 각본 포트는 대화록의 답을 차례로 주고, 효과의 종류와 멤버가 각본과 맞는지 본다.
   - 기대 줄은 손 빌더로 쓴다. 테스트의 판정은 줄에 머리와 꼬리를 붙여 `hbs_record::fold`로 접어서 본다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 exter
nal packages before target filtering
[gate] Selection: owners of changed files [hbs_engine]; crate entries [hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 296 file(s) from 21 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

계약 문서와 결정이 글자로 정하지 않아 내가 이렇게 읽은 것들이다. 1~3은 주도 세션의 확인이 필요하다.

1. **gap과 "표본 하나로 판정된 줄의 gap은 0"(5.4절).** 5.3절의 정의대로 계산한다: s에서 첫 물음까지를 포함해 물음 사이의 가장 긴 거리. 1단계 쌍둥이와 기준 기록에서는 s가 첫 물음이므로 표본 하나로 판정된 줄의 gap은 언제나 0이다. 답이 늦은 동작(s < d)의 창에서 첫 표본으로 판정된 줄은 0이 아니라 그 거리를 적는다. 0으로 적으면 덮이지 않은 구간이 기록에서 사라진다.
2. **`always`의 맞는 표본이 창 끝에 걸칠 때.** 5.3절은 어긴 표본이 걸치는 경우만 적었다. "표본이 통과의 근거가 되는 것은 그 구간이 [s, d + T] 안에 있을 때뿐"이라는 규칙에 따라, 덮임이 온전해도 창 끝에서 판정 불가(가장자리에 걸침)로 한다. 판단 순서는 관측 공백 다음, 표본 부족 앞이다. 이 경우를 보는 시험은 없다. 쌍둥이의 답은 창 끝에 걸치지 않는다.
3. **시각이 `u64` ns를 넘을 때.** d + T, 다음 표본 순간, 대기의 목표 시각은 `u64::MAX`에서 멈춘다(saturating). 584년을 넘는 시각에서만 일어난다. 그 경우 대기는 지금에서 끝난 것으로 적힌다(`late` 0). 닿을 수 없는 경우라 오류 갈래를 따로 두지 않았다.
4. **표본과 창 밖 `expect`의 판단 순서.** 먼저 `done`이 아님과 필드 없음은 오류다. 다음으로 약한 출처는 판정 불가이고, 그 표본은 센다. 견줄 수 없는 값은 오류이고, 그 표본은 세지 않는다. 그다음에 비교한다.
5. **비교.** 양과 양은 `Quantity::compare`로, 낱말과 낱말은 `==`와 `!=`로만 견준다. 그 밖(낱말의 순서나 범위, 종류가 다른 값, 1단계에 없는 정수·참거짓·글)은 모두 견줄 수 없음이다. 결정 12절의 S1-8 3번과 같은 읽기다.
6. **`requires_fresh` 읽기가 여럿일 때.** 선언 순서로 하나씩 읽고, 첫 거부가 답이다. 그 뒤의 읽기는 하지 않는다. 1단계 타입에는 하나뿐이다.
7. **`Engine::new` 4번에 한 조건을 더했다**: 동작의 `requires_fresh` 읽기가 그 타입의 레벨 읽기여야 한다. 3절 4번의 "노드가 부르는 읽기"에 이 읽기도 든다고 읽었다. 가드가 선언에 없는 읽기를 보내지 않게 하려는 것이다.
8. **하한 미만 노트**는 묶음에 `min`과 `min_origin`이 둘 다 있을 때만 쓴다. 복호한 프로필에는 언제나 둘 다 있다.
9. **문맥마다 멈추는 때.**
   - 본문 창에서 실패가 멈춤을 기다리는 동안, 같은 순간의 남은 읽기가 오류를 내면 그 자리에서 멈춘다. `flow`와 미평가의 이유는 먼저 온 실패를 따른다.
   - `setup`의 창에서 실패나 판정 불가가 나면 그 순간의 읽기를 마친 뒤 멈춘다. 창 밖 `expect`의 판정이 통과가 아니면 곧바로 멈춘다.
   - `teardown`의 창에서 오류는 그 줄만의 것이고, 다른 줄은 창 끝까지 간다.
10. **그 밖의 둘.** 동작의 `Done` 답에 값이 있어도 줄에 쓰지 않는다(호스트가 비운다, `hbs_cli.md` 11.1절). 테스트가 없는 계획의 `Started`도 4.4절의 역할 규칙으로 본다.
11. 기준 파일과 이웃 계약 문서 사이의 어긋남은 찾지 못했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 위 "계약과 다른 점"의 1~3을 확인해 달라.
2. `hbs_engine.md`의 골격 문장을 문서 꾸러미에서 정리해 달라: 머리의 "상태", 2절의 골격 표, 14절의 `skeleton` 시험 설명. 이 꾸러미는 `docs/`를 고치지 않았다.
3. ADR 0026에 따른 별도 검토를 붙여 달라.
4. 이 보고서를 `D:\hbstudio-wt\coord\packages\S1-11\report.md`에 옮겨 달라(쓰기가 막혔다).
