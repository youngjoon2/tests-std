# S1-10 보고
- rev: 14 | package: S1-10 | status: done
- branch: pkg/S1-10 | commit: 4b672531e9603956fef27ab3fa8dd36ea8d63819 | gate: PASS

## 변경 요약

- `crates/hbs_sim/src/`: 골격의 세 본문(`World::new`, `World::advance`, `World::invoke`)을 채웠다. `SimError::NotInThisStage`를 없앴다. 공개 표면(시그니처, 파생 trait, 나머지 오류 갈래)은 그대로다.
  - `setup.rs`: 4절의 확인(4.1 역할, 4.2 쌍둥이, 4.3 모델)과 그 결과인 바뀌지 않는 설정 `Setup`(역할마다 쌍둥이, 모델의 규칙). 이름은 여기서 한 번 찾는다. 값은 그 자리의 종류에 대어 본다. 조건의 단위도 여기서 `units`로 찾아 양으로 바꿔 둔다.
  - `run.rs`: 호출과 시계가 바꾸는 `Live`(지금 시각, 역할마다 상태 변수, 규칙마다 상태)와 평가. 변수의 값(입력은 바탕값에 살아 있는 `draw`를 더한 값), 읽기(5.4), 동작(5.3), 규칙 상태(6.1), 고르기(6.2), 다음 활성화 시각(6.3)이 여기에 있다.
  - `condition.rs`: 조건의 맞음(7.1)과 평가(7.2).
  - `arguments.rs`: 인자의 확인(5.2).
  - `world.rs`: 공개 `World`. 실패할 수 있는 호출은 `Live`의 사본에서 하고, 끝까지 성공할 때만 바꿔 넣는다. 그래서 `Err`는 세계를 바꾸지 않는다.
- `crates/hbs_sim/tests/`: `skeleton/`을 지우고 동작의 시험으로 바꿨다. `surface/`의 갈래 목록에서 `NotInThisStage`를 뺐다(결정 9절 56). `premises/`는 그대로다.
  - `start/`(13.1), `scenarios/`(13.2), `timing/`(13.3), `answers/`(13.4), `refusals/`(13.5와 8절의 `Value`)를 더했다.
  - `hand_built/`는 표가 보여 주지 않는 계약 동작, `properties/`는 14절의 속성 시험 넷, `support/`는 공용 도우미다.

## 수용 기준별 근거

1. "구현 꾸러미가 닫는 것"(14절)
   - **13절의 행마다 시험이 있다.**
     - 13.1의 세 행과 빈 세계: `start::*` 5개.
     - 13.2의 `pass` 1~14행과 그 아래 네 항목: `scenarios::*`.
     - 13.3의 a~k: `timing::a_*` ~ `timing::k_*`.
     - 13.4의 1~12행: `answers::row_1_*` ~ `row_12_*`. 행마다 세계가 `==`로 그대로인지도 본다.
     - 13.5의 1~25행: `refusals::row_1_*` ~ `row_25_*`.
     - 값은 `==`로 견준다. `TwinValue`의 필드 이름, 양의 mantissa·scale·`Unit`, 출처, 답의 필드 순서까지 본다.
   - **규칙의 시간**
     - `on + 300 ms`에 정확히 나타난다: `timing::a`.
     - 그 전의 `off`가 활성화를 없앤다: `timing::b`, `timing::i`.
     - `off`의 시각에 빠진다: `timing::c`, `timing::d`.
     - `initial`이 처음 값을 바꾼다: `start::the_foreign_model_*`, `timing::the_start_state_of_the_model_is_what_the_rule_reads`, `timing::h`.
     - 1.3절 시나리오의 읽기 값: `scenarios::*`.
   - **속성 시험**(넷 모두 `failure_persistence: None`). 호출은 `set`(전압 아홉 가지), `on`, `off`, 네 읽기, 앞으로 가는 `advance`를 섞는다.
     - 결정성: `the_same_calls_give_the_same_answers_and_worlds`.
     - `advance`를 나누어도 같다: `advancing_in_two_steps_gives_the_world_of_one_advance`.
     - 읽기, `Unsupported`, `Rejected`, `Err`는 세계를 바꾸지 않는다: `readings_refusals_and_errors_leave_the_world_as_it_was`. 13.5의 23·24행 세계를 섞어, 고를 수 없는 동작과 `advance`의 `Err`까지 본다.
     - panic이 없다: `no_type_model_or_call_makes_the_world_panic`. 타입과 모델을 무작위로 바꾸고, 아무 역할·멤버·인자·시각으로 부른다.
   - **8절의 갈래마다 사례가 있다.**
     - `UnknownRole`: 13.5의 2, 3, 17행과 13.4의 10행.
     - `DuplicateRole`: 13.5의 1행.
     - `UnknownName`: 13.5의 4, 7, 8, 15행.
     - `Mismatch`: 13.5의 5, 6, 10~14, 16, 18~21, 25행.
     - `TimeBackwards`: 13.4의 12행.
     - `Unsettled`: 13.5의 22~24행.
     - `Value`: 표에 없어 사례 셋을 더했다. 동작, `new`, 읽기에서 각각 나온다(`refusals::a_conversion_without_a_result_is_a_value_error_of_the_verb`, `refusals::a_sum_without_a_result_is_a_value_error_of_new_and_of_the_reading`).
2. `hbs_sim`에 `NotInThisStage`가 없다(grep 0건). 그것을 보던 `tests/skeleton/`은 지웠고, 그 자리를 `start/`의 동작 시험이 맡는다.
3. 핵심 gate PASS. 범위 파일의 `crate` 항목인 `hbs_engine`, `hbs_simhost`의 시험도 함께 돌았다(아래 gate 출력의 Selection 줄).
4. 13절의 행마다 시험이 있다(1번 항목). `tests/surface/`의 갈래 목록도 고쳤다.

새 시험이 잡는 변이의 예(검토 9절용):
- `hand_built::the_rules_of_one_round_do_not_see_each_other`: 한 차례 안에서 앞 규칙의 바뀜을 뒤 규칙이 보는 구현(순차 평가)은 `Ok`로 고르고, 규칙의 순서에 따라 답이 달라진다.
- `hand_built::the_expressions_of_a_verb_see_the_state_before_it`: `set`을 차례로 넣어 서로의 새 값을 보는 구현에서는 두 번째 `on` 뒤 `output`이 `on`이다.
- `hand_built::an_activation_time_beyond_the_clock_is_never_reached`: `t0 + after`를 포화 덧셈이나 감싸는 덧셈으로 셈하는 구현.
- `timing::f`, `timing::g`: 철자로 비교하는 구현(`9000 mV`와 `9 V`), `>=`의 경계를 빼는 구현.
- `timing::a`, `timing::b`, `timing::c`: 활성화를 `to` 앞에서 멈추는 구현, `off`가 대기를 지우지 않는 구현, 같은 시각의 `on`이 남은 대기를 이어받는 구현.
- `refusals::row_22` ~ `row_24`: 같은 목록의 되풀이를 보지 않아 끝없이 도는 구현, 첫 차례 앞의 목록을 빼는 구현(22), 실패한 `advance`가 `now`를 옮기는 구현(24).
- `answers::row_*`의 `==` 확인과 셋째 속성 시험: 실패한 호출이 반쯤 적용된 상태를 남기는 구현.
- `hand_built::a_reading_answers_the_fields_its_entry_gives_in_type_order`: 항목 순서로 답하는 구현, 항목이 주지 않는 필드를 0으로 채우는 구현.
- `hand_built::a_parameter_the_twin_uses_must_be_given`: `required`만 보고 `{p}`로 쓰는 인자를 보지 않는 구현.
- `scenarios::an_argument_is_stored_as_given_and_read_in_the_field_unit`: 인자를 받을 때 단위를 바꿔 넣는 구현.

## 설계 결정과 이유

1. **설정과 살아 있는 상태를 나눴다.** `World { setup: Setup, live: Live }`다.
   - `Setup`은 `new`가 확인한 쌍둥이와 규칙이고 바뀌지 않는다. `Live`는 시각, 상태 변수, 규칙 상태다.
   - `advance`와 동작은 `Live`의 사본에서 하고, 끝까지 성공할 때만 바꿔 넣는다. 그래서 8절의 "그대로"가 구조로 지켜진다.
   - 호출마다 복제하는 것은 작은 `Live`뿐이다. 타입과 조건은 복제하지 않는다.
2. **이름은 `new`에서 한 번 확인하고, 실행 중에는 이름으로 찾는다.** 실행 중의 찾기가 실패할 길은 `new`가 막았다. 그래도 코드는 그 경우에 panic이나 색인 대신 문서의 오류(`UnknownRole`, `UnknownName`, `Mismatch`)로 답한다. 이 크레이트의 src에는 색인(`[]`)도 `unwrap`도 없다.
3. **4.4의 꼴을 어긴 손 지은 값의 갈래**(계약이 아니다)
   - 쌍둥이 읽기 항목의 꼴을 어긴 것(`when`과 `otherwise`, 필드 하나)과 맨 이름이 아닌 쌍둥이 조건: `Mismatch { 역할, 그 읽기 }`.
   - 맨 이름의 모델 조건: `UnknownRole(그 이름)`. 그 이름이 역할의 자리에 있기 때문이다.
   - 사건 읽기를 가리키는 모델 조건: `UnknownName { 역할, 읽기 }`.
   - 조건 값의 `ValueExpr::Unsupported`와 뒤 계약의 식 꼴: 그 자리의 `Mismatch`.
   - 뒤 계약의 피연산자 꼴과 효과 꼴: 댈 이름이 없어 `Unsettled { at: 0 }`이다. 그런 규칙으로는 시작 시각을 고를 수 없다는 뜻으로 골랐다. 지금 만들 수 있는 값으로는 닿지 않는 갈래다.
4. **겹친 이름은 처음 것을 쓴다(4.4).** 쌍둥이 항목, `set`의 왼쪽, `values`의 필드가 겹치면 처음 것만 쓴다. 뒤의 것도 `new`에서 확인은 한다. 변수는 상태 변수에서 먼저 찾고, 그다음 입력에서 찾는다(4.2의 "상태 변수나 입력"의 순서).
5. **조건은 모두 평가한다.** 규칙의 `when`, 쌍둥이 읽기의 `when`, `in`의 양 끝은 앞의 것이 거짓이어도 모두 평가한다.
   - 그래서 평가 오류(`Value`, `Mismatch`)가 다른 조건의 값이나 조건의 순서에 가려지지 않는다. 6.2의 "답은 규칙의 순서에 기대지 않는다"와 같은 생각이다.
   - 계약은 단락 평가를 정하지 않았다. 확인을 요청한다(아래 1).
6. **고르기의 되풀이 판정**은 그 시각에 나온 상태 목록을 모두 기억해 견준다(6.2의 3).
   - 차례 수의 상한은 두지 않았다. 상한을 두면 계약에 없는 새 오류가 생기기 때문이다.
   - 1단계의 모델(규칙 하나나 둘)에서는 몇 차례면 끝난다. 확인을 요청한다(아래 2).
7. **읽기의 답**은 쌍둥이 항목이 주는 필드를 타입이 선언한 자리 순서로 정렬해 만든다. 변환도 그 순서로 한다.
8. **`Rejected::detail`**은 카탈로그 진단과 같은 꼴의 한국어 글이다(예: "`ramp`는 `set`의 인자가 아니다", "인자 `limit`가 없다"). 계약이 아니다.
9. **속성 시험의 무작위 세계**
   - 절반쯤은 `new`가 거부하고 절반쯤 지어진다. 임시 측정에서 1000건 중 497건이 지어졌고, 그 측정 코드는 지웠다.
   - 지어진 세계에서는 모든 갈래의 답(읽기, 동작, `Rejected`, `Unsupported`, `UnknownRole`, `TimeBackwards`, `Mismatch`, `Value`)이 나온다.
   - 지연은 0, 100 ms, 300 ms, `u64::MAX`만 쓴다. 한 `advance`가 지나는 활성화 수를 작게 두기 위해서다(10절: 비용은 그 수에 비례할 수 있다).

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-10\scope.txt base=20f441927fa40aaaa88ba30309cb19fff5aef36a; 18 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 157 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 603 files outside legacy/ (603 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 163 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_sim]; crate entries [hbs_engine, hbs_simhost]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 271 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`hbs_sim`의 통합 시험 92개와 doctest 2개가 통과했다. `hbs_engine`과 `hbs_simhost`의 시험도 모두 통과했다. 남은 `NotInThisStage` 163건은 다른 크레이트에 있다. gate는 커밋한 뒤에 다시 돌렸다(전체 출력: D:\hbstudio-wt\n3\target\gate-S1-10.txt).

## 계약과 다른 점, 남은 것

- 공개 표면에도, 계약 문서가 적은 동작에도 다른 점은 없다. fixture와 기준 표에서 틀려 보이는 것도 없었다. 13절의 모든 행이 손으로 센 값 그대로 통과한다.
- `docs/interfaces/hbs_sim.md`(범위 밖)에 골격 때의 글이 남아 있다. 고치지 않았다(아래 3).
  - 머리의 "상태" 문단
  - 2절: `SimError` 목록의 `NotInThisStage`, 골격 표와 그 아래 세 항목
  - 8절 표의 `NotInThisStage` 행
  - 11절의 첫 행
- 14절은 "8절의 갈래마다 ... 13.5절이 그 사례다"라고 하지만, 13.5에는 `Value`와 `TimeBackwards`의 행이 없다. `TimeBackwards`는 13.4의 12행에 있다. `Value`는 이 꾸러미가 사례 셋을 더했다(1번 수용 기준).

## 의존성과 lock 변경

없음. `Cargo.toml`, `Cargo.lock`, `clippy.toml`을 고치지 않았다.

## 리드에게 요청

1. 설계 결정 5(조건을 단락 없이 모두 평가)를 계약의 읽기로 확인해 달라. 단락 평가로 바꾸면, 앞의 조건이 거짓일 때 뒤 조건의 평가 오류가 보이지 않게 된다.
2. 설계 결정 6: 고르기의 차례 수에 코드 상수 상한이 필요한가. 필요하다면 상한을 넘었을 때의 답(새 갈래, 또는 `Unsettled`의 뜻을 넓히기)이 계약 변경이다.
3. 병합 때 `docs/interfaces/hbs_sim.md`의 골격 글(위 "남은 것")과 14절의 "13.5절이 그 사례다" 문장을 지금에 맞춰 달라.
4. 설계 결정 3에서 뒤 계약의 꼴에 `Unsettled { at: 0 }`을 쓴 것이 괜찮은가. 이름을 담지 않는 갈래 가운데 더 맞는 것이 표면에 없어서 골랐다.
