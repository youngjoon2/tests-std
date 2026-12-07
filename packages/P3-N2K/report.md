# P3-N2K 보고
- rev: 25 | package: P3-N2K | status: done
- branch: pkg/P3-N2K | commit: b5ddab8a3dcf7a8aae68adf4ad071ba2bed9fb19 | gate: PASS

## 변경 요약
- **복호기(`hbs_catalog`).** 쌍둥이만 거부하던 세션과 집계의 선언을 팩의 진단으로 거부한다. 새 철자는 없다.
  - 인자와 사건 필드의 타입이 다른 `filter`: `filter` 값에 `aggregate-invalid`.
  - 정수나 양이 아닌 `min`·`max`, ns를 늘 정확히 나타내지 못하는 `max_gap`의 단위: `aggregate` 값에 `value-type`.
  - 대조하다 더 찾은 것: 쌍둥이 세션이 주는 값의 타입(`set`, `emit`, `fields`의 식, `int`가 아닌 필드의 틱 수, `set`에 쓴 표): 그 값에 `value-type`(새 모듈 `twin_fit.rs`).
- **쌍둥이(`hbs_sim`).** 집계의 인자가 선언된 `range`를 어기면 `Rejected`(창과 그 밖의 인자). 범위와 견줄 수 없는 양은 시작, 갱신, 집계에서 `Rejected`(F2). `World::new`의 확인은 바꾸지 않았다.
- **글과 손 사례.** `hbs_catalog.md`, `hbs_sim.md`(「표면」의 `detail` 타입 포함), `fixtures/README.md`, 코드 지도(낡은 골격의 두 줄, 검토의 「계약의 문제」 4). `decl.cases`에 사례 아홉을 더했다. 꼴이 그대로라 판은 1이다(`fixtures/README.md` 규칙 4). 있는 사례는 그대로다.

## 수용 기준별 근거
1. 충족.
   - 손 사례: `aggregate-filter-type`, `twin-aggregate-no-order`, `twin-max-gap-minutes`, `twin-max-gap-hours`, `twin-ticks-type`, `twin-session-field-type`, `twin-session-set-type`, `twin-session-set-table`, `twin-session-emit-type`. `every_case_gives_its_findings`가 사례 56을 본다.
   - 그 밖의 시험: `tests/session_decl`의 새 시험 다섯, `tests/properties`의 불변식. std 여섯, 실린 supply, `demo`, `rig.bus@1`은 지금처럼 복호된다(있는 시험).
2. 충족. 아래 「대조표」.
3. 충족. 시험과 변이는 아래 「변이」.
4. 충족. 핵심 gate PASS.

### 대조표: `World::new`의 거부와 복호기의 진단
**세션과 집계.** 복호한 타입에서는 남은 차이가 없다.

| `World::new`의 거부 | 복호기의 진단 |
|---|---|
| 세션이 타입에 없음 | `twin-name-unknown` |
| `every`·`lasts`의 이름이 없음, 시간이 아님, `secret` 인자 | `twin-name-unknown` |
| `every`·`lasts`의 리터럴이 시간이 아님, 0 이하, ns 미만 | `value-type` |
| 스스로 끝나는 세션에 `lasts` 없음 / `until_stop`에 `lasts` | `key-missing` / `key-unknown` |
| `set`의 왼쪽이 변수가 아님, `emit`의 읽기나 필드가 없음, `fields`의 필드가 없음 | `twin-name-unknown` |
| `set`·`emit`·`fields`의 식이 자리의 타입에 맞지 않음, `set`의 표 | **`value-type`(새)** |
| `int`가 아닌 필드의 틱 수 | **`value-type`(새)** |
| `stopped_by` 없음 / 그 동작의 쌍둥이 항목 없음 | `session-stop-unfit` / `twin-incomplete` |
| 집계 읽기가 아님 | `value-type` |
| 레벨이 아님, `of`가 사건이 아님, `over`가 시간이 아님 | `aggregate-invalid`(이름이 없으면 `member-unknown`, `param-unknown`) |
| `filter`의 필드가 없음 | `field-unknown` |
| `filter`의 타입이 다름 | **`aggregate-invalid`(새)** |
| 집계 필드가 없음, 원시의 `field`가 없음 | `twin-name-unknown` |
| `count`·`max_gap`·`min`·`max`의 타입이 필드와 다름 | `value-type` |
| `min`·`max`가 정수나 양이 아님 | **`value-type`(새)** |
| 단위 없는 양의 필드 | 복호기가 낼 수 없는 값(양은 `unit`으로만 선언된다) |
| (거부 없음. 실행 중의 `Err(Value)`) `max_gap`의 단위 | **`value-type`(새)** |

**세션 밖의 쌍둥이.** 남은 차이다. 까닭은 모두 같다: `hbs_catalog.md` 10절과 15절 13행의 결정(복호기는 이름과 꼴만 본다)이고, 이 꾸러미의 문제(세션과 집계의 선언) 밖이다.

| `World::new`만 거부하는 것(`hbs_sim.md` 4.2, 4.6) |
|---|
| 변수의 처음 값이 다섯 종류 밖(바이트), 표의 타입이 여덟 밖 |
| 정격의 `min`과 `max`의 차원이 다름, 그 종류에 묶인 동작 인자가 그 차원의 양이 아님 |
| 동작의 `set`·`put`·`emit`·`later`, 읽기의 값·`otherwise`·`case`, 규칙의 `set`·`emit`의 타입 |
| 쌍둥이 조건의 값의 타입 |

모델(`.sim.toml`)의 거부는 타입 파일의 선언이 아니라 넣지 않았다.

### 변이
바꾸고 시험을 돌리고 되돌렸다. 스물넷 모두 시험이 잡는다.

| 변이 | 잡은 시험 |
|---|---|
| `filter`를 보지 않음 | `every_case_gives_its_findings`, `a_filter_has_the_type_of_the_events_field` |
| 열거끼리의 `filter`를 거부 | `a_filter_has_the_type_of_the_events_field` |
| 순서 없는 타입을 받음 / `max`만 봄 / 양을 거부 | `min_and_max_take_an_integer_or_a_quantity`(첫째는 손 사례도) |
| `max_gap`의 단위를 보지 않음 / 기호 `min`·`h`만 봄 | `the_unit_of_max_gap_holds_every_nanosecond`(첫째는 손 사례도) |
| 세션의 값을 보지 않음 | `every_case_gives_its_findings`, `what_a_twin_session_gives_has_the_type_of_its_place` |
| 복호되지 않은 이름을 어긋남으로 봄 | `a_type_that_did_not_decode_is_not_held_against` |
| `set`의 표를 받음 | 손 사례, `what_a_twin_session_gives…` |
| 틱 수의 필드를 보지 않음 | 손 사례 |
| 표의 열쇠, 마스크의 한쪽, 변수, 리터럴을 보지 않음, 열거 인자를 낱말 변수에 거부, 기본 필드의 `emit`을 보지 않음, 사건의 표를 거부(일곱) | `what_a_twin_session_gives…` |
| 세션을 응답 앞에 둠(F1) | `a_tick_comes_after_the_answers` |
| 집계의 범위를 보지 않음 / 창의 범위만 봄 | `an_aggregate_is_held_to_the_declared_ranges` |
| 견줄 수 없는 양을 범위 안으로 침(F2) | `a_value_that_cannot_be_compared_with_its_range_is_refused` |
| 아래 끝 / 위 끝을 밖으로 침 | `an_aggregate_is_held_to_the_declared_ranges`, 있는 시험 여럿 |

- 견줄 수 없는 양의 변이는 처음에 살아남았다(주기는 뒤의 시간 확인이 다시 막는다). 시간이 아닌 인자를 시험에 더한 뒤 잡는다.
- 돌리지 않은 것: F2의 앞 코드로 되돌림(`Err`를 돌려주는 시그니처가 없어졌다).

## 설계 결정과 이유
1. **세션의 값의 타입까지 넣었다.** 목표 1의 넷째 줄(더 있으면 같은 규칙)대로다. 15절 13행의 결정과 만나는 자리라 세션 표에만 걸고, 10절과 4.4절에 예외로 적었다.
2. **`filter`는 `aggregate-invalid`.** 타입이 틀린 `over`와 같은 꼴(집계가 가리키는 선언의 타입)이다. 원시와 세션의 값은 있는 규칙(맞지 않는 타입은 `value-type`)을 따랐다.
3. **단위는 배율로 본다.** 1 ns와 시계의 가장 긴 시간이 그 단위로 정확히 옮겨지는지 본다. 그래서 팩 단위에도 선다.
4. **맞음의 규칙이 두 크레이트에 있다.** 세계의 확인은 손 값을 다시 보는 것이라 그대로 두었다(지시).
5. **견줄 수 없는 양의 글을 따로 두었다.** 자릿수 때문에 견줄 수 없는 값은 수로는 범위 안일 수 있어 「범위 밖」이라 하면 거짓이다.
6. **창의 뜻을 보던 시험**은 `rate`의 범위를 뗀 타입으로 옮겼다(1 ns, `u64` 끝의 창을 쓴다). 손 시간선은 그대로다.

## gate 출력
```
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_catalog, hbs_sim]; crate entries [hbs_catalog, hbs_sim, hbs_plan, hbs_bench, hbs_simhost]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s15/session/pack/decl.cases)]; unresolved readers [hbs_bench]
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 계약과 다른 점은 없다.
- 남은 것(고치지 않았다):
  1. `min`·`max`의 사건 필드와 집계 필드의 단위가 정확히 옮겨지지 않으면(`s`와 `min`, `degC`와 `K`) `max_gap`과 같이 실행 중에 집계 전체가 `Err(Value)`다. `World::new`도 복호기도 보지 않는다.
  2. 집계의 `filter`에 바탕 단위로 옮길 수 없는 양을 주면(범위가 없는 인자) `Rejected`가 아니라 `Err(Value)`이고, 이력에 견줄 항목이 있을 때만 그렇다.

## 의존성과 lock 변경
없음

## 리드에게 요청
1. 위 「남은 것」 둘을 어디서 닫을지(1은 같은 규칙으로 복호기가, 2는 쌍둥이가 볼 수 있다).
2. 세션 밖 쌍둥이의 값의 타입(대조표의 둘째 표)도 복호기가 볼지. 15절 13행의 결정을 바꾸는 일이다.
