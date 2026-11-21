# S2-N12 2단계 물결 3b: `hbs_wire` (묶음 B와 기록 부분 B의 읽기와 쓰기)
- package: S2-N12 | 단계: 2 | 물결: 3b | 차선: N

## 문제

계약 29b(묶음 B: 구독, 크레딧, 장벽, 워터마크, 스트림 항목)와 29c(기록 부분 B)의 표면, 손으로 쓴 기준 대화록과 기록이 계약 2부와 3부로 병합되었다(S2-C2 행 e2, S2-C3). `hbs_wire`의 읽기와 쓰기는 아직 1단계의 것이고, 새 꼴은 골격(`WireError::NotInThisStage`)이다. 이 꾸러미가 본문을 채운다. 시뮬레이터 호스트(S2-N15), 저장소(S2-N13), 명령줄의 `run`(S2-N16b)이 이것을 기다린다.

## 목표

- 부록 C 3.2.4와 3.3.6의 전송 부분: 2단계의 모든 기준(대화록, 기록, `variants.lines`)과 1단계의 모든 기준이 바이트로 같게 읽히고 쓰인다. 머리가 선언한 단위의 양은 레지스트리 없이 읽히고, 머리가 선언하지 않은 기호는 그 글을 지닌다.
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_wire.md` 전체(특히 4절, 8절, 14~18절), `hbs_record.md`(4절, 4.5절, 17절), `hbs_run_store.md`, `hbs_rpc.md`(29a). 설계 4장의 장비 프로토콜, 7장.
- `D:\hbstudio-wt\coord\packages\S2-C\part-proto.md` 2절과 3.2~3.3절(특히 3.2.4, 3.3.6).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N12 행. `S2-C\decisions.md` 23~25절, 31절, 34절. ADR 0028 D(`as`).
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(수정 회차와 부록의 행 e2), `S2-C3\report.md`(행 h2·29c, i1·i2, j1, j2, j3 소절).

## 계약과 접점

- 표면, 동작, 기준은 계약 문서가 정한다. 기준 파일과 fixture(`src/fixtures/**`, `fixtures\`)는 고치지 않는다. 본문이 기준과 다르게 답해야 하면 멈추고 보고한다. 기준은 손으로 쓴 것이고 이 크레이트가 뱉은 것을 기준으로 삼지 않는다.
- 결정 17절: 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_wire.md`에 적는다.
- 넘어온 것:
  - 결정 23절의 1: 묶음 B `data`에서 `as`가 빠진 값은 `NotOfType`이다. 묶음 A는 동결한 읽기를 지킨다.
  - 결정 23절의 3, 31절의 11: 머리가 선언하지 않은 단위 기호의 값은 `UnknownUnit`(글을 지닌 값)이다. 1단계 시험 `hbs_wire/tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 둔 `Volt`, `v`, `mV2`의 `WrongType`을 W-2 (a)의 넘김으로 `UnknownUnit` 기대로 바꾼다(빈 기호의 답은 그대로). 머리를 읽을 때 `units`를 거르지 않는다. `tests/line_values`의 거절 시험을 본문 시험으로 바꾼다.
  - 결정 31절의 10: `Value::Unit`의 기록·전송 철자는 `as: "unit"`이고 값의 글은 단위 기호다. `hbs_wire.md` 16절 28행을 맞춘다(`hbs_record.md` 14절 39행은 같은 물결의 S2-N11이 맞춘다).
  - 결정 25절(F32): `ratings`의 꼴은 `{"items":[{kind, min?, max}]}`이고 정격이 없으면 `{}`다. `ratings_from_wire`와 `ratings_to_wire`의 본문.
  - S2-C2 행 e2의 요청 5: 단위 표 인자와 `unit_table`을 팩 단위가 든 표로 시험한다; `as`를 세 자리(`hbs_wire.md` 4.1절)에서 쓰고 읽는다; `tests/bundle_b`의 골격 시험과 `as`의 "모르는 멤버" 시험은 이 꾸러미가 바꾼다.
  - S2-C3 행 j1의 요청 7: `fixtures\s2\runs\variants.lines`(부분 B)를 제품 단위 표로 읽으면 `line_variants_b()`와 같고 같은 바이트로 다시 쓰인다; `demo_fan_limit.run.jsonl`을 머리의 `units`로 지은 표로 읽으면 `events_demo_fan_limit()`와 같다; `as: "unit"` 줄은 이 꾸러미의 시험이 손으로 쓴다(기준 파일을 고치지 않는다).
- **골격을 없애는 자리**(결정 34절의 12): `WireError::NotInThisStage`를 없애면 `crates/hbs_cli/src/text.rs`의 그 갈래 줄과 `hbs_cli.md` 8.3절의 그 행도 함께 지운다(그 줄과 행만). 그것을 고정한 `hbs_cli`의 시험 사례가 있으면 그 사례만 고친다.
- 하류(`hbs_run_store`, `hbs_simhost`, `hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). 동결 묶음 A의 바이트는 그대로다.
- 같은 main에서 S2-N9b, S2-N11이 다른 worktree에서 돈다. S2-N11도 `hbs_cli/src/text.rs`의 다른 갈래 줄을 고친다: 이 꾸러미는 `WireError`의 줄 밖을 다시 쓰지 않는다.

- **S2-C3 수정 회차에서 넘어온 것**(결정 39·40절, `S2-C3\report.md`의 "리드에게 요청" 중 수정 회차의 5):
  - 새 기록 키 `through_raw`(C10), `refused` 진단 항목의 데이터 셋 `profile`·`safe_order`·`file`(C3, `hbs_record.md` 19.2절)의 읽기와 쓰기. 이 판의 쓰기가 그 줄을 `Unencodable`로 거절하는 것은 이 꾸러미에서 사라진다.
  - F19: 다시 읽어 같은 값이 되지 않는 `UnknownUnit`(쓰는 표가 가진 기호, 빈 기호)은 쓰지 않는다. F32: `outside_region`의 `first`, `last`는 주소 값의 철자다. `read_refused`의 바이트.

## 범위 밖

- 시뮬레이터 호스트(S2-N15), 저장소(S2-N13), 엔진(S2-N14), 명령줄의 `run`(S2-N16b).

## 수용 기준

1. 부록 C 3.2.4: 2단계 기준 대화록의 메시지마다 읽은 값이 그 fixture와 같고 다시 쓰면 같은 바이트다. 1단계 기준 대화록도 바이트로 같다.
2. 부록 C 3.3.6의 전송 부분: 기준 기록마다 줄을 읽은 사건이 `events_<id>()`와 같고 다시 쓰면 같은 바이트다. 머리가 선언한 단위의 양은 레지스트리 없이 읽히고, 선언하지 않은 기호는 그 글을 지닌다.
3. 위 "넘어온 것"의 사례마다 시험이 있다.
4. 크레이트에 `NotInThisStage`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 철자, 멤버의 차례, 오류의 갈래를 만나면 지어내지 않고 보고한다.

## 검토

- `hbs_wire`는 ADR 0026의 목록이므로 별도 검토가 하나 있다. 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N12\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
