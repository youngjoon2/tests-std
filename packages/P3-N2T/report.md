# P3-N2T 보고
- rev: 25 | package: P3-N2T | status: done
- branch: pkg/P3-N2T | commit: 0f157a11323bbae267d1a978720e9f0ec16b5742 | gate: PASS

## 변경 요약
주도 세션의 판정을 반영했다(커밋 0f157a113을 더함. 앞 보고는 b4d1aae7a).
- 판정 1(`lasts` 갱신의 거부): 동작은 그대로. 계약의 「갱신」에 적었다.
- 판정 2(갱신의 범위): 고침. 갱신도 선언된 범위를 보고, 이름·타입·범위 가운데 하나라도 어긋나면 아무것도 바꾸지 않고 `Rejected`다. 계약의 「갱신」을 고치고 시험 `an_update_is_held_to_the_declared_range`를 더하고 `an_update_that_does_not_fit_changes_nothing`을 넓혔다. 속성 시험은 다시 모든 `advance`가 받아들여짐을 본다.
- 판정 3(지금 시각의 넘침): 동작은 그대로. 계약의 「창」에 적었다.

꾸러미 전체:
- `World`의 세션 호출 넷과 `aggregate`에 본문을 썼다. `SessionError::NotInThisStage`를 없애고 `MAX_AGGREGATE_ITEMS`(65,536)를 더했다. 이 크레이트에 단계 표지가 없다.
- 자리: `src/session/check.rs`(`World::new`의 확인), `session/live.rs`(도는 세션, 틱), `session/aggregate.rs`(이력, 원시), `src/world/sessions.rs`(호출). `advance`, `next_event_time`, 동작 수행에 세션을 이었다.
- 시험 `tests/session_skeleton`을 `tests/sessions`(통합 시험 56)로 바꿨고, 단위 시험 하나를 더했다.
- `docs/interfaces/hbs_sim.md`의 「P3-C1」: 골격 글을 고치고 「구현 (꾸러미 P3-N2T)」을 더했다(4.6절과 6.4절에 한 줄씩).

## 수용 기준별 근거
1. `timeline::the_world_gives_the_answers_and_events_of_the_hand_timeline`: 여섯 사례, 호출 21. 타입은 손 값 `rig_bus_v1()`이다. 타입 파일을 이 크레이트에서 복호하지는 않는다: 둘이 같다는 것은 `hbs_catalog`의 `tests/session_decl`이 본다. 손 줄의 어긋남은 없었다.
2. `rules`(시험 30). 요구한 것: 끝남과 틱 `the_end_comes_before_the_tick_of_the_same_instant`, 주기 `another_period_moves_the_next_tick`, 선언 밖 갱신 `an_update_that_does_not_fit_changes_nothing`, `max_live_counts_…`, `the_stopping_verb_…`와 `a_refused_stopping_verb_stops_nothing`, `a_stop_ends_the_ticks_and_undoes_no_end`, `a_handle_is_never_given_again`, 넘침 `a_tick_that_overflows_the_events_leaves_nothing`.
3. `aggregates`(시험 14). `from`: `a_window_from_before_the_world_…`, `an_answer_covers_from_after_…`, `the_rest_of_a_dropped_instant_…`, `a_history_overflown_in_one_instant_…`. 값 없음과 정확한 견줌: `min_and_max_are_exact_…`, `min_and_max_do_not_round`, `a_filter_leaves_…`. 항목 없는 틈: `max_gap_counts_both_ends_…`. `0x100`과 `256`은 세계에 오기 전에 같은 `Value::Int`라서, 값의 철자가 남는 양(`9 V`, `9000 mV`)으로도 본다.
4. `properties::it_does_not_matter_how_the_time_passes`: 한 번에, 일정한 걸음으로, 바뀜 시각마다 간 세 세계의 답, 사건, 세계가 같다. 벽시계는 gate의 순수 규칙이 막는다.
5. `build`: 거부 사례 세션 23, 장비 세션 2, 집계 16, 차례 3.
6. 주기 0, 음수, ns 미만, `u64` 밖: 리터럴은 복호기(`hbs_catalog`의 `session_decl.rs`의 `tick`, `value-type`)와 `World::new`가 막고, `{p}`의 값은 시작과 갱신이 `Rejected`로 막는다. 1 ns 주기는 `MAX_ACTIVATIONS`가 묶는다. `u64`를 넘는 시각은 오지 않는다. 이력은 65,536개까지, 끝난 세션은 상태 1바이트만 남는다(핸들을 다시 쓰지 않고 끝난 뒤에도 읽히므로 시작 수에 비례한다). 시험: `a_time_that_is_no_time_above_zero_…`, `the_ticks_of_one_advance_are_bounded`, `a_time_beyond_the_clock_…`, `an_advance_ends_whatever_the_times_are`.
7. 변이는 아래, gate는 PASS.

**돌려 본 변이: 47개, 모두 잡혔다**(하나씩 넣고 `hbs_sim`의 단위·통합 시험을 돌렸다).
- 세션: 끝남을 틱 뒤로 / 「지금 이하」 경계 하나 / 언제나 지금부터 / 같은 주기가 다시 시작 / 갱신의 첫 인자만 봄 / `max_live` 하나 많이, 역할을 넘어 셈 / 멈추는 동작이 안 멈춤, 역할을 넘음 / 정지가 끝남을 지움 / 세션이나 끝남이 바뀜 시각이 아님 / 사건을 `set` 뒤에 계산 / 시간 0 받음 / 범위 안 봄 / 비밀을 지님, 타입으로 봄 / 핸들 다시 씀 / `lasts` 갱신 받음 / 마지막 틱 안 적음 / 틱을 블록 앞, 고르기 뒤, 거꾸로 / 갱신 안 남김 / 필드 차례 / 멈추는 동작 없는 장비 세션 / 끝난 세션이 계속 돎 / 시작 순간의 틱 / 쓰는 인자 안 봄 / 실패한 시작이 남음 / 갱신의 범위 안 봄 / 첫 인자의 범위만 봄.
- 집계: 버린 것을 잊음 / `from`이 버린 것을 모름 / 버린 시각의 나머지를 셈 / `from`이 `to` 뒤 / 창의 시작 하나 / 필드 없는 항목 통과 / 없는 최소가 0 / 틈의 앞, 뒤 끝 빠짐 / 이력 상한 하나 / 거르기 타입 안 봄 / 거부된 호출의 이력 / 역할을 넘는 이력 / 최소와 최대 / 지어낸 `lost`.

**돌리지 않은 변이**: `build`의 거부를 하나씩 지운 것(거르기 타입과 멈추는 동작 둘만 돌렸다), 거부 글의 언어, 겹친 항목의 첫째, 시작 시각의 사건을 이력에서 뺌, 집계 필드의 출처.

## 설계 결정과 이유
계약의 글자가 정하지 않은 자리다. 앞 절의 규칙을 따랐고 「구현」 절에 적었다. 1~3은 주도 세션이 판정했고 계약에 적혔다.
1. `lasts`가 읽는 인자의 갱신은 `Rejected`다(판정 1).
2. 시작과 갱신이 선언된 `range`를 본다(판정 2).
3. 이력이 지금 시각에 넘치면 `from = to = 지금`, 항목 0이다(판정 3).
4. **한 시각의 차례**는 블록, 응답, 세션(끝남, 시작한 차례의 틱), 고르기다. 끝남도 바뀜 시각이다: `session.transcript`의 `finished`가 37 ms에 서려면 필요하다.
5. **이력은 쌍둥이의 집계가 읽는 사건만** 지닌다: 다른 타입의 세계는 그대로다. 성공한 호출의 사건만 들고, 항목은 `Arc`라 세계의 복제가 항목을 베끼지 않는다.
6. **`World::new`에 더한 확인**: 거르는 인자와 사건 필드의 타입이 다르면 `Mismatch`(아니면 언제나 0개다). 장비에 사는 세션의 멈추는 동작에 쌍둥이 항목이 없으면 `UnknownName`.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
커밋 0f157a113 그대로에서 돌렸다. `hbs_sim` 296 + 4 + 문서 시험 3, `hbs_simhost` 80 + 19 통과. `hbs_engine`의 시험은 이 gate에 들지 않았다(공개 서명은 그대로다).

## 계약과 다른 점, 남은 것
- 계약과 다른 점은 없다(판정 1~3이 계약에 적혔다).
- 쌍둥이의 정격은 세션의 인자에 걸지 않는다: 답에 `OutsideRating` 갈래가 없고 계약에도 없다.

## 의존성과 lock 변경
없음

## 리드에게 요청
**다음 조각(시뮬레이터 호스트, 엔진)이 알 것:**
- 집계 읽기는 `World::aggregate`로 부른다. `invoke`는 `Unsupported`로 답한다.
- 끝남은 사건을 내지 않는다. 호스트는 `next_event_time`의 시각마다 나아간 뒤 자기 핸들을 `session_read`로 읽어 `finished`를 찾는다. 멈추는 동작(`invoke`) 뒤에도 같다.
- 쌍둥이는 끝난 세션의 갱신을 `Rejected`로 답한다. `hbs_cli.md`의 표는 그사이 끝난 세션의 갱신도 `done`으로 받으므로 호스트가 어느 답을 낼지 정해야 한다.
- 세션의 `secret` 인자 자리에는 어떤 `Value`를 주어도 되고 세계는 지니지 않는다. 동작의 `secret` 인자는 지금도 언제나 `Rejected`다(「세션이 없는 타입은 그대로」라서 두었다): `unlock` 같은 동작을 시뮬레이션하려면 정해야 한다.
- 결함 계획은 세션과 집계의 호출을 세지 않는다(P3-C3).
- 기본값은 세계가 채우지 않는다.

**범위 밖 문서:** `docs/architecture/code-map/pure.md`의 `hbs_sim` 파일 지도에 새 파일 넷.

REPORT P3-N2T 0f157a11323bbae267d1a978720e9f0ec16b5742 gate=PASS
