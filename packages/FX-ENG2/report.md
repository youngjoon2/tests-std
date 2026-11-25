# FX-ENG2 보고
- rev: 16 | package: FX-ENG2 | status: done
- branch: pkg/FX-ENG2 | commit: 77e1e4eca430e5a90cd3ed45a4ebfe0280e7a5b9 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절). 고친 것 여덟, 범위 밖이라 요청한 것 셋, 이의 없음.

**변이 확인 방법.** "잡는 변이"는 고치기 전 코드에서 시험이 실패한다는 뜻이다. 실제로 돌려서 확인했다.
- 엔진 시험: `crates/hbs_engine/src`만 기점 71bb9f76으로 되돌리고 돌렸다. 새 시험과 바꾼 시험 15개가 모두 실패했다.
- 계획 시험: `crates/hbs_plan/src`를 되돌리고 돌렸다. 새 시험 2개가 실패했다.
- 접기 시험: `crates/hbs_record/src/fold.rs`를 되돌리고 돌렸다. 새 시험 1개가 실패했다.
- 확인한 뒤 되돌림을 모두 풀었다.

| 지적 | 한 일 | 시험 | 잡는 변이 |
|---|---|---|---|
| FR-FNA-4 | **고침.** 판정 줄이 없는 `wait`, `repeat`, `for each`가 실행 때의 값 때문에 돌지 못하면, 엔진이 그 노드의 단계로 `node_error` 줄을 쓴다.<br>- 원인 `value_unavailable`: 값이 없는 이름. `text`는 `$이름`, 값 없음<br>- 원인 `invalid_duration`: 시간이 아닌 시간. 읽은 값을 싣는다<br>- 원인 `invalid_count`: 0~`MAX_REPEAT` 밖의 횟수. 읽은 값을 싣는다<br>접기는 원래 있다: 본문에서는 오류, 정리에서는 정리 실패 | `hbs_engine` `stage_two::fx_eng2::a_node_without_a_judging_line_writes_its_error`<br>`stage_two::slots::a_time_a_let_read_below_zero_is_the_nodes_error`(기대에 줄 하나를 더함) | 옛 엔진은 줄을 쓰지 않았다. `repeat $n`(n = -1)인 테스트가 통과, 종료 코드 0이었다. 정리의 `wait $d`가 돌지 않아도 정리가 통과했다 |
| FR-FNA-5 (D-2) | **고침(엔진 몫).**<br>(a) 폴링 줄의 덮임:<br>- "d + T에 물은 표본"을 "d + T나 그 뒤에 물은 표본"(시각이 창 끝을 지남)으로 바꿨다.<br>- 간격은 d + T까지만 잰다.<br>- 판정의 근거는 창 안에 든 표본뿐이다. `always`·`never` 통과의 표본 수, 증거, 값, 출처도 그렇다.<br>- 창 끝에 걸치거나 끝 뒤에 물은 맞는 표본은 근거가 아니다. 그래서 15절 20번을 지웠다.<br>- `wait until`의 시간 초과는 언제나 실패다.<br>(b) 지연 없는 창의 사건 줄은 동작을 보낸 순간 `js`를 안다. 답 앞에 온 항목도 `[s, …]`에 대어 센다.<br>(c) 엔진은 줄이 모두 결정되면 다음으로 간다(지금도 그렇다). 벤치 호스트의 이른 `TimeReached`는 범위 밖이라 요청 4로 넘겼다 | `stage_two::fx_eng2::bench_times_let_absence_pass_and_expect_fail`<br>`stage_two::fx_eng2::the_timeout_of_a_wait_until_is_a_fail_on_a_bench`<br>`stage_two::fx_eng2::an_event_that_races_the_answer_counts`<br>`stage_three::fx_eng2::a_rehearsal_window_passes_an_always_and_fails_an_expect`<br>`stage_three::fx_eng2::a_rehearsal_wait_until_times_out_as_a_fail`<br>`windows::a_meeting_always_sample_across_the_end_is_no_evidence`(이름과 기대를 바꿈) | 옛 엔진에서:<br>- 늦게 물은 끝 표본 때문에 `always`와 `expect`가 판정 불가(관측 공백)였다.<br>- 끝에 걸친 맞는 표본 때문에 `always`가 판정 불가(가장자리 걸침)였다.<br>- `wait until`의 시간 초과가 판정 불가라서 다음 줄이 돌았다.<br>- 답 앞에 온 사건을 버려서 실패했다 |
| FR-FNA-10 (D-3) | **고침.** 약한 표본은 창 안 `expect`(`for D` 포함)와 `wait until`을 끝내지 않는다. 약한 표본은 약한 출처, "모름" 낱말, 약한 근거의 `let`에서 온 값이다.<br>- 끝까지 참이 없고 창 안의 약한 표본이 있으면 `expect`는 판정 불가(약한 근거)이고 `origin`은 그 출처다.<br>- `always`, `never`, 감시는 그대로다.<br>- 사건 줄의 E8도 그대로다(아래 "계약과 다른 점, 남은 것" 2) | `stage_two::fx_eng2::a_weak_sample_does_not_end_an_expect_or_a_wait_until`<br>`stage_three::fx_eng2::a_rehearsal_weak_sample_does_not_end_an_expect`<br>`windows::weak_origin_is_inconclusive`(이름과 기대를 바꿈)<br>`context::an_inconclusive_or_erring_window_of_the_setup_stops_before_the_body`(약한 사례를 다시 씀) | 옛 엔진은 첫 약한 표본에서 판정 불가로 끝냈다. `wait until`은 다음 줄이 조건이 선 것처럼 돌게 했다 |
| FR-FNA-9 (D-4) | **고침.**<br>- 시간에 걸쳐 읽는 줄의 원천이 `$이름`이나 `call`이면 계획이 `source-not-sampled`(error)로 거부한다. 그런 줄은 창 안의 판정 줄과 `let`, `wait until`, `watch`다.<br>- 창 밖 `expect`와 `let`은 지금처럼 받는다.<br>- `Engine::new`도 그런 계획을 `UnexpectedInput`으로 거부한다. 다만 계획기를 거친 계획은 여기 닿지 않는다(아래 "남은 것" 4) | `hbs_plan` `scenarios::binding::fx_eng2::a_line_over_time_of_a_name_or_a_call_is_source_not_sampled` | 옛 계획은 모두 받았다. 그러면 엔진이 `UnexpectedInput`으로 실행을 끊거나, 본문을 멈추지 않는 오류 줄을 썼다 |
| FR-FNA-11 (D-5) | **고침.**<br>- 엔진이 바이트의 `contains`(이어진 바이트)와 주소의 순서·범위를 판정한다.<br>- 계획은 양, 정수, 주소가 아닌 값(바이트 포함)의 순서·범위를 `order-on-word`로 거부한다. 그 진단 글도 넓혔다 | `hbs_engine` `stage_two::fx_eng2::bytes_contain_bytes_and_addresses_are_ordered`<br>`hbs_plan` `scenarios::binding::fx_eng2::an_order_on_bytes_is_refused_and_one_on_addresses_is_taken` | 옛 엔진은 모두 견줄 수 없음(오류)으로 판정했다. 옛 계획은 바이트의 순서·범위를 받았다 |
| FR-FNA-25 | **요청(범위 밖).** 리드에게 요청 3 | - | - |
| GEN-X-10 (D-25) | **고침.** DUT 한계(`LimitBinding`)의 `min`이 0보다 작으면, 가드가 한계에 묶인 값의 음수를 받는다.<br>- 최대를 넘으면 거부한다.<br>- 최소 아래는 적고 보낸다.<br>- 정격은 이 규칙을 바꾸지 않는다 | `stage_two::fx_eng2::a_negative_value_is_taken_under_a_limit_whose_min_is_below_zero`<br>`hbs_cli` `fx_gen::the_pack_types_at_run_time`(`signed` × `nova_a`가 종료 0, `No verdict`) | 옛 가드는 음수를 언제나 `negative`로 거부했다 |
| GEN-R-12 (D-26) | **요청(범위 밖).** 리드에게 요청 2 | - | - |
| FX-STOP 요청 1 (D-1) | **고침.**<br>- `hbs_schema::NotEvaluatedReason::Stopped`(`stopped`)를 더했다.<br>- 엔진이 사람의 정지가 끊은 판정 줄을 `not_evaluated(stopped)`로 쓴다.<br>- 앞선 실패나 오류가 이미 있었으면 그 이유를 따른다. 그런 것은 기다리던 실패, 스트림이 낸 오류다.<br>- 정지가 끊은 줄에는 `unrun`이 없다.<br>- 접기는 그 줄을 같은 테스트의 준비·본문을 끊은 `stop` 뒤에서만 받는다. 판 1, 앞선 정지 없음, 정리, `unrun`은 `Misplaced`다 | `hbs_record` `stop::the_lines_a_stop_cut_are_not_evaluated_stopped_and_only_after_a_stop`<br>`hbs_engine` `stage_three::fx_stop::a_first_stop_records_itself_cleans_up_and_leaves_the_next_test_unrun`(기대를 `Stopped`로 바꿈)<br>`hbs_schema` `label::*`(철자, 판정 16개) | 옛 엔진은 `earlier_error`를 썼다. 옛 접기는 `stopped`를 거부했다 |
| FX-STOP 요청 2 | **요청(범위 밖).** 리드에게 요청 1 | - | - |
| FX-GEN 요청 6의 D-25 몫 | **고침.**<br>- `tests/fx_gen`의 `signed` 칸을 바꿨다.<br>- `fixtures/s8/multi_profile/tests/signed.hbt`의 주석을 고쳤다.<br>- `code` 칸 주석은 FX-ENG3(D-8)를 가리키게 고쳤다.<br>- 시험 이름을 `the_pack_types_and_what_fx_eng2_will_change`에서 `the_pack_types_at_run_time`으로 바꿨다 | `fx_gen::the_pack_types_at_run_time` | - |
| FX-GEN과 FX-STOP의 병합 간섭(주도 세션 알림) | **고침.** `tests/fx_gen`의 `hold`가 머리 줄 `[Simulation run] DUT profile: <이름>`을 기대에 넣는다. 걸러 내지 않는다. 기록을 쓴 실행이면 기대에 넣는다. 사전 점검에서 거부되었지만 기록을 쓴 실행도 그렇다 | `fx_gen` 7개 모두 통과한다(`target\t2.log`, 핵심 gate) | 머리 줄이 없거나 다른 프로필이면 실패한다 |

**바꾼 기존 시험과 fixture.** 모두 판단대로 바꿨다.
- `hbs_engine`:
  - `tests/windows`: 두 시험의 이름과 기대.
  - `tests/context`: 약한 사례. `setup_stopped_at`를 더했다.
  - `tests/stage_two/slots.rs`: `node_error` 줄 하나. `with_delay`를 `pub(super)`로 열었다.
  - `tests/stage_two/mod.rs`: `describe`에 `node_error`의 꼴을 더했다.
  - `tests/stage_three/fx_stop.rs`: `Stopped`.
  - `tests/stage_three/fx_eng1.rs`: `Drive::rehearsal_with`를 열었다.
- `hbs_plan` `tests/scenarios/binding/fx_plan`: FR-FNA-17 시험은 이제 레벨 `fan.speed`를 읽는다. 전의 `never call …`은 D-4로 거부된다. 시험의 깃발은 자극에서 온다. `code_registry`에 `alpha` 팩을 붙이고 `with_fan`을 더했다.
- `hbs_cli` `tests/fx_gen`: 위 표의 두 행.
- 바꾼 루트 fixture: `fixtures/s8/multi_profile/tests/signed.hbt`(주석만). 그 밖의 기준 파일과 기준 기록은 바이트를 바꾸지 않았다.

## 수용 기준별 근거

- **공통 4절 1.** 위 표다.
  - 고친 지적마다 시험이 핵심 gate의 선택에서 돈다. 그 선택은 소유 크레이트 hbs_cli, hbs_engine, hbs_plan, hbs_record, hbs_schema와 범위의 크레이트 항목이다.
  - 변이는 위 "변이 확인 방법"대로 돌려서 확인했다.
- **공통 4절 2.** 판단이 걸린 계약 문서를 같은 커밋에서 고쳤다.
  - `hbs_engine.md`:
    - 3절: D-4 거부.
    - 5.3절: 덮임, 표본 규칙 2, `expect`와 `always`의 끝, 비교(D-5).
    - 새 하위 절 5.3.1: 벤치와 연습의 시각, 약한 표본(D-2, D-3).
    - 5.4절: `always` 통과 행.
    - 5.5절: 정지의 이유.
    - 6.1절: D-25 행.
    - 11절의 `weak_origin`.
    - 15절: 12, 20(지움), 22.
    - 16.8절: X4.
    - 16.25절: 5, 8.
    - 16.27절: 3(답 앞의 항목).
    - FX-STOP 절: 정지가 끊은 것.
  - `hbs_record.md`:
    - 기록 판 2 절: 규칙 3, 엔진이 쓰는 것, 정하지 않은 것.
    - 그 절의 새 하위 절 「정지의 미평가 이유와 판정 줄 없는 노드의 오류 (FX-ENG2…)」. 파일 끝이 아니라 기록 판 2 절 안, 「내보내기 판 2」 앞에 두었다.
    - 20.2절: `NodeError` 행.
    - 19.4절: 5를 닫음.
  - `hbs_plan.md`:
    - 4.4절, 새 하위 절 4.4.1(D-4), 4.5절.
    - 4.12절: `source-not-sampled`, `order-on-word`.
    - 4.13.1절: `order-on-word`.
    - 4.13.5절.
  - `hbs_schema.md`: `NotEvaluatedReason`의 표면과 철자 표.
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.
  - D-2·D-3은 두 시각 모두에서 확인했다.
    - 시뮬레이션의 점 시각: `tests/windows`, `tests/stage_two`의 기준 기록. 바이트가 같다.
    - 벤치 같은 실제 시각, 재생하는 호스트: 시간이 걸리는 읽기, 늦게 답한 대기, 답 앞에 온 스트림 메시지. `tests/stage_two/fx_eng2.rs`가 이것이다.
    - 연습 세션: 엔진 시계와 무장. `tests/stage_three/fx_eng2.rs`가 이것이다.
- **공통 4절 4.** 핵심 gate PASS(아래).

## 설계 결정과 이유

- **폴링 줄의 끝(D-2).**
  - 줄은 d + T나 그 뒤에 물은 첫 표본으로 끝난다. 그 표본이 시각이 창 끝을 지났다는 증거, 곧 폴링 줄의 워터마크다.
  - 간격은 `min(물은 순간, d + T)`까지 잰다. 창 뒤의 시간은 창의 공백이 아니기 때문이다.
  - 시뮬레이션에서는 그 표본을 정확히 d + T에 묻는다. 그래서 점 시각의 모든 기준 기록이 바이트 그대로다.
- **창 안의 근거(D-2).**
  - `always`·`never`의 통과는 창 안에 든 표본만으로 한다. 이것이 설계 6.5절 "통과는 증거 구간이 판정 구간 안에 통째로"다.
  - 그래서 이 통과의 `samples`, `evidence`, `value`, `origin`은 창 안 표본의 것이다.
  - 끝에 걸친 맞는 표본은 통과의 근거도 반대의 근거도 아니다. 이것으로 15절 20번(가장자리 걸침)을 지웠다. 그 규칙이 있으면 끝 표본이 늘 걸치는 벤치에서 어느 `always`도 통과하지 못한다.
  - 판정을 정하는 걸친 표본은 지금처럼 가장자리 걸침이다. `expect`에서 맞는 표본, `always`에서 어긴 표본이 그렇다.
  - 창 끝까지 창 안의 표본이 하나도 없으면 `expect`, `let`, `for D`는 판정 불가(표본 없음)다. 들여다보지 않은 창에서 실패를 말하지 않기 위해서다.
- **`wait until`(D-2·D-3).**
  - 별도 갈래 `Kind::Until`로 두었다. 맞으면 지나가고, 시간 초과는 덮임과 약한 표본에 상관없이 실패다(설계 6.6절).
  - 약한 표본은 대기를 끝내지 않는다.
- **답과 경주한 사건(D-2).**
  - 지연 없는 창의 사건 줄은 `counted_from_send` 표시를 단다. 동작을 보낼 때(`Acting::Sent`) `sent(s)`로 `js`를 안다.
  - 그 뒤 답 앞에 온 항목은 상수 메모리 그대로 `[s, …]`에 대어 센다.
  - 보내기 전에 온 항목은 지금처럼 가장 늦은 순간의 것만 쥔다. 시뮬레이션에서는 보냄과 답이 한 순간이라 답이 같다.
  - 지연 창의 `js`(`d + D`)는 답과 함께만 알 수 있으므로 옛 규칙 그대로다.
- **D-3의 범위.** 판단 D-3이 고치라고 적은 계약은 5.3 규칙 2와 16.25의 5다.
  - 이 둘은 폴링 표본의 규칙이다. 지적의 위치도 `judge.rs`와 `walk.rs`의 폴링 줄이다.
  - 그래서 사건 줄의 E8은 바꾸지 않았다. E8은 약한 출처의 맞는 항목이 줄을 정하면 판정 불가라는 규칙이다.
  - 사건에도 넓히면 기준 기록 `stream_faults`의 n 40, 41이 바뀐다. 차례와 `through`가 바뀐다(아래 "남은 것" 2).
- **정지와 앞선 멈춤(D-1).**
  - 정지가 준비나 본문을 끊을 때, 이미 멈춤이 걸려 있으면 그것이 흐름과 이유를 정한다. 걸려 있는 멈춤은 스트림이 낸 곧바로 멈춤(`halt`)이나 그 순간의 읽기를 기다리는 실패(`stopping`)다. 이것은 5.5절 "본문을 먼저 멈추게 한 것"이다.
  - 사람의 정지는 막은 줄(`setup_failure`)을 쓰지 않는다.
- **노드 오류(FR-FNA-4).**
  - 판정 줄이 있는 노드는 지금처럼 그 판정 줄이 오류를 진다.
  - 판정으로 값을 내지 못한(실패) 이름을 읽는 노드는 줄을 쓰지 않는다. 실패가 이미 판정에 있다. 철자는 `hbs_record`의 `stage3` fixture가 보인 꼴(`value_unavailable`, `invalid_count`)을 따르고 `invalid_duration`을 더했다.
  - FR-FNA-4는 `wait`/`repeat`/`for each`만 다룬다. 그래서 정리의 동작·`start`가 값 없는 이름 때문에 돌지 않는 경우는 바꾸지 않았다(아래 "남은 것" 5).
- **D-4의 범위.**
  - `call` 원천: 코드 명령의 출력 선언에 폴 주기도 스트림도 없다(`hbs_catalog`의 `CodeOutput`). 그래서 표본 순간이 없다.
  - 설계 5장이 "폴링하는 읽기라면 주기"를 말하지만, 그 선언이 생기기 전에는 계획이 거부한다.
- **화면 라벨이 아닌 진단 글(두 언어).**
  - `source-not-sampled`:
    - en: "This line reads its source over time, and a $name or a call is not read over time. Read a reading of a role here, or judge the value with expect outside a window."
    - ko: "이 줄은 원천을 시간에 걸쳐 읽는데 `$이름`과 `call`은 시간에 걸쳐 읽지 않는다. 여기에는 역할의 읽기를 쓰거나, 창 밖의 `expect`로 그 값을 판정한다"
  - `order-on-word`(글을 바꿈):
    - en: "Ordering and ranges are available only for quantities, integers and addresses."
    - ko: "순서 비교와 범위는 양, 정수, 주소에만 쓴다"
  - 새 상태 낱말은 없다. `stopped`의 화면 글은 FX-STOP이 정한 라벨 「정지」/「Stop」이다(`미평가(정지)`).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1938 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 608 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택:
  - 소유 크레이트: hbs_cli, hbs_engine, hbs_plan, hbs_record, hbs_schema.
  - 범위의 크레이트 항목: hbs_cli, hbs_simhost, hbs_engine_client.
  - 풀리지 않은 읽는 쪽: hbs_bench.
- 작업 트리는 커밋 77e1e4ec와 같은 상태로 gate를 돌렸고, 그대로 커밋했다. 전체 로그는 `D:\hbstudio-wt\n2\target\gate3.log`다.
- 이 꾸러미의 다른 커밋 다섯(09357d1b … 76b86655)은 진행 중에 남긴 것이다.

## 계약과 다른 점, 남은 것

1. **벤치 폴링의 간격(D-2, 계약의 문제).** 표본 간격은 설계대로 엄격하다. 앞 표본에서 p보다 늦지 않게 물어야 한다. 그런데 이렇다:
   - 첫 표본은 `d`에 곧바로 묻는다.
   - 뒤의 표본은 대기의 답 뒤에 묻는다.
   - 그래서 호스트가 대기에 L만큼 늦게 답하면 첫 간격부터 p + L이고, 판정 불가(관측 공백)다.
   - 결과: 늦음이 없는 호스트에서만 벤치의 `always`·`never`·`for D` 통과와 `expect` 실패가 선다.
   - 시험은 늦음이 끝 대기에만 있는 경우(통과·실패가 선다)와 모든 대기가 늦은 경우(`wait until` 실패만)로 썼다.
   - 엔진이 늦음을 메우는 규칙(허용 폭, 앞당긴 표본 순간)은 설계에 없어 짓지 않았다. 판단을 바란다(요청 5).
2. **사건 줄의 약한 항목(D-3, 계약의 문제).** E8은 그대로다. 그래서 약한 출처로 맞은 항목 하나나 "모름" 낱말 항목 하나가 사건 `expect`를 그 자리에서 판정 불가로 끝낸다.
   - 사건에 D-3을 넓히는 것은 판단이 적은 계약 범위 밖이다.
   - 넓히면 기준 기록 `stream_faults.run.jsonl`의 n 40, 41(차례와 `through`), `events_stream_faults()`, `result_stream_faults()`가 바뀐다.
3. **D-2 (c).** 벤치에서 사건이 줄을 모두 정해도 창은 대기의 끝까지 간다. 엔진은 이른 `TimeReached`를 받으면 그 순간 다음으로 간다(16.3절, V5). 하지만 벤치 호스트(`hbs_cli/src/bench/drive.rs`)는 스트림 메시지 뒤에 대기를 일찍 끝내지 않는다(요청 4).
4. **D-4의 엔진 쪽 거부.** `Engine::new`의 `unsampled` 점검을 시험이 직접 밟지 못한다.
   - 계획기를 거친 계획은 그 줄의 노드가 없다.
   - 손으로 지은 `RunnablePlan`은 `hbs_plan` 밖에서 지을 수 없다.
   - 그래도 실행 중의 엔진 오류 대신 짓기에서 거부하려고 둔다. `misplaced_event`와 같은 꼴이다.
5. **정리의 동작·`start`가 값 없는 이름 때문에 돌지 않을 때.** 지금처럼 줄이 없고 정리 실패가 아니다. FR-FNA-4는 `wait`/`repeat`/`for each`만 다뤄서 바꾸지 않았다.
6. **결과 화면의 `stopped`.** 여기에는 영향이 없다: `hbs_cli/src/output.rs`의 미평가 낱말(`not_evaluated`)은 막은 줄(`unrun`)이 있는 줄에만 쓰이고, 정지가 끊은 줄에는 그것이 없다(접기가 거부한다). 그래서 `unreachable!`에 닿지 않는다. 다음 두 곳은 손봐야 한다:
   - `hbs_view_results/src/words.rs`는 범위의 판정 `not_evaluated(stopped)`를 낱말 없이 철자로 보인다(`unknown_reason`).
   - `output.rs`의 주석("이 빌드가 읽는 모든 이유가 갈래에 있다")은 이제 틀리다.
   - 요청 6.
7. **소유자 확인 필요.** 없음.

## 의존성과 lock 변경

- 없음.
- 보호 경로(`tools/policy/wire-fields.txt`, `wire-keys.txt`)는 바꾸지 않았다. 새 철자 `stopped`, `value_unavailable`, `invalid_duration`은 값이고, 새 멤버 이름이 아니다.

## 리드에게 요청

1. **FX-STOP 요청 2(안전 상태로, 제어 상실, 포트 상실의 `not_run`).** 고치지 못했다.
   - 막는 것: `hbs_record::NotRunReason`은 `#[non_exhaustive]`가 아니다. 그리고 `crates/hbs_cli/src/output.rs`의 `not_run_word`가 빠짐없이 맞춘다. 갈래를 더하면 hbs_cli가 컴파일되지 않는다.
   - 필요한 범위: `hbs_cli/src/output.rs`(낱말 두 언어와 그 시험), `hbs_record`(철자, 접기 규칙 5를 정지 밖의 끝에 넓힘), `hbs_engine`.
   - 엔진에서 고칠 자리: `control.rs` `control_boundary`, `ladder.rs`의 걷기 끝(926행 근처의 `leave_all`), `run.rs`의 포트 상실(1854행 근처). 지금은 사람의 정지일 때만 `stopped_unrun`을 부른다.
   - 철자 제안: `safety_requested`, `control_lost`, `port_lost`.
   - 판정 하나가 더 필요하다: 그 밖의 비정상 끝(유휴·일시 정지 만료, 기록부 실패, 저장되지 않은 안전 계획)에도 줄을 남길지.
2. **GEN-R-12 (D-26).** 고치지 못했다. std `supply.type.toml`에 선언을 달면 제품 팩의 바이트가 바뀐다. 그러면 다음이 함께 필요하다:
   - `crates/hbs_files/src/product.rs`의 제품 팩 표(판, 팩 지문). 이것 없이는 std가 `ProductUnverified`가 되어 모든 무장이 `pack_not_allowed`가 된다.
   - `hbs_files` `tests/product_check`와 `fixtures/s7/csv/std.digests`.
   - `hbs_cli/src/bench/execute.rs` 786행 근처: 보호 되읽기를 그룹 이름 `protection`/`watchdog`로 고른다.
   - `hbs_cli/src/bench/observation.rs` 562행 근처: 보호 근거를 `protection` 이름으로 본다.
   - 이 둘은 범위 밖이다. 엔진만 바꾸면 std의 보호가 무장에서 빠지므로(안전 퇴행) 엔진 몫도 하지 않았다.
   - 제안:
     - 타입 파일: `[group.<g>]`에 `protects = "hardware"`(OVP·OCP의 setpoint 동작) 또는 `"watchdog"`을 둔다.
     - 모델: `DeviceType`에 새 필드를 둔다. 구조체 글자는 모두 `hbs_catalog` 안에 있다.
     - 엔진: `arming.rs` 164~166행, `guard.rs` 742~747행, `session.rs`의 `has_group(…, "watchdog")`이 그 선언을 읽는다.
     - std `supply`가 두 그룹에 선언을 단다(0.6.0). 선언 없는 같은 이름의 팩 그룹은 보통 그룹이다.
3. **FR-FNA-25(`let x = call …`, `let y = $x`의 `let` 줄).** 고치지 못했다.
   - 막는 것: `let` 줄의 `reading` 멤버가 `<역할>.<읽기>` 철자다(`hbs_wire`의 `joined`). `LetEvent`의 `role`·`reading`도 `Name`이라 코드 명령의 출력과 이름 복사를 담을 자리가 없다.
   - 필요한 범위: 기록 형식 변경. `LetEvent`의 원천을 갈래로 두고 `hbs_wire` 부호기·해석기, 손 바이트, 결과 화면(`hbs_runs`)을 함께 바꾼다.
   - 제안: `reading`을 선택으로 두고 `command`(id, 출력)나 `from`(이름)을 더한다. 판 2의 철자 표를 넓히는 작은 계약 변경이다.
4. **D-2 (c), 벤치 호스트의 이른 `TimeReached`.** `hbs_cli/src/bench/drive.rs`가 대기 중에 스트림 메시지를 엔진에 넘긴 뒤 `TimeReached { now }`를 바로 주면 된다(V5). 엔진은 아직 기다릴 것이 있으면 새 `WaitUntil`을 낸다.
5. **벤치 폴링 간격의 판단**("남은 것" 1). 셋 가운데 고르는 판단이 필요하다:
   - 엄격한 지금 규칙: 늦은 호스트는 관측 공백.
   - 엔진이 앞 표본에서 주기보다 앞당겨 묻는다.
   - 늦음의 허용 폭을 코드 상수로 둔다.
6. **화면 낱말 `stopped`.**
   - `hbs_view_results/src/words.rs`의 `NotEvaluated` 갈래에 「Stop」/「정지」를 더한다(FX-UI2d 몫).
   - `hbs_cli/src/output.rs`의 `not_evaluated`에도 같은 갈래를 더하고 주석을 고친다.
7. **D-3을 사건 줄에 넓힐지**("남은 것" 2).
8. **절차.** 꾸러미 중간에 `cargo fmt --all`을 토큰 스크립트를 거치지 않고 한 번 직접 돌렸다(빌드 없음, 서식만). 그 뒤의 검사는 `.\tools\cargo.ps1 fmt`와 gate로 했다.

REPORT FX-ENG2 77e1e4eca430e5a90cd3ed45a4ebfe0280e7a5b9 gate=PASS
