# P3-N2T 검토
- reviewed_commit: 0f157a11323bbae267d1a978720e9f0ec16b5742 | base: b9279673f28e7ded7e8095cca661fd814b921c6e | verdict: PASS

차단 0, 주요 0, 경미 2.

## 수행한 검증
- `git diff b9279673f...0f157a11`을 끝까지 읽었다(파일 19개). 바뀌지 않은 자리 가운데 `world.rs`의 `advance`·`invoke`·`transact`, `run.rs`의 `carry_out`·`evaluate`·`same_key`·`in_field`, `event.rs`, `expr.rs`, `answer.rs`, `world/faults.rs`, `hbs_catalog`의 `session.rs`·`session_decl.rs`, `hbs_schema`의 `compare`·`to_base`·`convert`·`to_nanos`를 함께 읽었다.
- 대조한 글: `hbs_sim.md` 5·6.4절과 「P3-C1」, `hbs_catalog.md` 「P3-C1」, ADR 0061의 결정 8·11·19, 주도 세션의 판정 「P3-N2T」, `session.timeline`, `bus.type.toml`, `fixtures/s15/aggregate/basis.cases`.
- cargo와 gate는 돌리지 않았다(지시대로). 시험의 질은 코드를 읽어 판단했다.
- 범위: 바뀐 경로는 `crates/hbs_sim/**`와 `docs/interfaces/hbs_sim.md`뿐이다. 보호 경로, `Cargo.toml`, 의존성, `fixtures/`의 변경은 없다. 커밋 메시지 셋은 영어이고 귀속 줄이 없다. 작업 트리는 깨끗하다. private 값은 없다(시험의 비밀은 `EXAMPLE-KEY-0001` 같은 가짜).
- 이유 없는 `allow`, 재시도, 기본값 채우기는 없다. `tick`의 `.ok()`는 시작과 갱신이 이미 막은 값에만 닿는다.

**초점 1, 정직성: 길을 찾지 못했다.**
- 끝난 세션의 사건: 끝남, 정지, 멈추는 동작은 모두 `Sessions::end`로 `running`에서 뺀다. 틱과 바뀜 시각은 `running`에서만 나온다. 끝난 세션의 읽기와 정지에는 값이 없다.
- 덮지 못한 구간: `from`은 max(t - W, 0, D + 1)이고 t를 넘지 않는다. D의 시각에 남은 항목은 세지 않는다. 엔진의 판정 규칙(구간의 길이 < 창이면 `samples_lost`, 결정 19)에 대어 보면 버린 항목에 닿은 창은 D = t - W일 때도 길이가 W - 1이라 판정되지 않는다. D < t - W인 창은 온전하다.
- 없는 값: 항목 없는 `min`·`max`는 목록에 없다. 이력이 지금 시각에 넘친 경우의 0들은 길이 0의 구간과 함께 나간다(판정 3).
- 이력은 성공한 호출의 사건만 담는다(`transact`의 성공 갈래). 넘친 호출은 사건도 이력도 남기지 않는다.
- 실패한 갱신: 바꾼 값을 사본에 만들고 모든 확인과 필드 계산 뒤에 한 번에 넣는다.

**초점 2, 결정성: 길을 찾지 못했다.** 해시 차례의 모음, 벽시계, 스레드가 없다. 한 시각의 차례가 고정이고(블록, 응답, 끝남, 시작한 차례의 틱, 고르기) 모든 틱과 끝남이 바뀜 시각이라 `advance`를 나누는 방법에 기대지 않는다. 나눈 수가 결과를 바꾸는 것은 `MAX_ACTIVATIONS`와 사건 줄의 상한뿐이고 계약의 것이다.

## 수용 기준 대조
1. 충족. 사례 여섯, 호출 21의 답, 사건, 핸들, 출처를 견주고 거부된 호출 뒤의 세계가 같음도 본다. 세계는 타입 파일의 복호가 아니라 손 값 `rig_bus_v1()`으로 짓지만, 둘이 같음을 `hbs_catalog`의 `the_accepted_file_is_the_hand_type`이 본다(시험을 읽어 확인했다). 잡는 변이: 틱의 시각이 하나 어긋남.
2. 충족. 요구한 여덟마다 시험이 있고 변이를 댈 수 있다.
   - 끝남과 틱: 틱을 끝남 앞에 둠. 주기: 언제나 지금부터 셈, `<=`를 `<`로. 선언 밖 갱신: 인자를 하나씩 넣음. `max_live`: 끝난 세션이나 다른 역할을 셈.
   - 멈추는 동작: 역할을 넘음, 거부된 동작이 멈춤. 정지: 끝남을 지움. 핸들: 다시 씀. 넘침: 틱 수나 이력이 남음.
   - 판정 2(갱신의 범위)는 `an_update_is_held_to_the_declared_range`와 넓힌 `an_update_that_does_not_fit_changes_nothing`이 본다(범위 밖 인자가 앞이든 뒤든 함께 온 인자가 바뀌지 않는다).
3. 충족. `from`의 네 경우, 값 없는 `min`·`max`, 반올림하지 않는 견줌, 항목 없는 `max_gap`과 양 끝에 시험이 있다. `0x100`과 `256`은 세계에서 같은 `Value::Int`라 그 사례만으로는 변이를 못 잡지만 `9 V`·`9000 mV`가 잡는다.
4. 충족. 한 번에, 일정한 걸음, 바뀜 시각마다의 세 세계에서 호출마다 답과 세계 전체를 견준다. 갱신, 정지, 멈추는 동작, 집계가 섞이고 시각이 자주 겹친다. 잡는 변이: `advance`가 멈춘 시각에서만 끝남을 봄.
5. 충족. 거부마다 자리(`UnknownName`, `Mismatch`의 이름)를 견준다.
6. 충족. 주기 0·음수·ns 미만·`u64` 밖, 1 ns 주기, 시계의 끝에 시험이 있다. 이력은 상한이 있고 끝난 세션은 상태 1바이트다. 막는 자리는 보고와 「구현」에 적혔다(한 자리의 어긋남은 F2).
7. 충족. 돌린 변이와 돌리지 않은 변이를 갈라 적었다. gate는 보고의 PASS다(다시 돌리지 않았다).

그 밖: 세션이 없는 타입에서는 `run_sessions`가 하는 일이 없고 이력이 비어, 있는 동작은 그대로다. `World::new`가 `transact`를 지나게 바뀌었지만 오류와 상한의 판정은 앞과 같다. `NotInThisStage`는 이 크레이트에 남지 않았다.

## 결함
F1 [경미] `crates/hbs_sim/tests/sessions/`, `hbs_sim.md` 「구현」의 「한 시각의 차례」(블록, 응답, 세션, 고르기). 응답과 세션의 차례를 보는 시험이 없다.
   실패 방식: `World::advance`에서 `run_sessions`를 `run_answers` 앞으로 옮겨도 실패할 시험이 없다. 블록의 시험(`a_tick_comes_after_the_blocks_and_before_the_rules`)에는 응답 규칙이 없고 속성 시험의 세계에는 모델이 없다. 응답과 틱이 한 시각에 서면 사건의 차례와, 응답의 `put`을 읽는 틱 사건의 값이 문서와 달라지는데 통과한다. 이 변이는 보고의 돌린 목록에도 돌리지 않은 목록에도 없다.

F2 [경미] `crates/hbs_sim/src/arguments.rs`의 `range_refusal`. 「구현」의 「인자」: 주기와 길이가 `u64` 안이 아니면 「시작과 갱신이 `Rejected`다」, 「시작」의 「범위. 어긋나면 `Rejected`」.
   실패 방식: 범위가 선언된 인자(`rig.bus@1`의 `periodic.period`, `1 ms .. 10 s`)에 바탕 단위로 옮길 수 없는 양(예: `i128::MAX` h)을 주면, 범위를 먼저 견주다 `Quantity::compare`가 넘쳐 `Err(SessionError::Sim(SimError::Value(..)))`가 나온다. 기대는 `Rejected`다. 범위를 뗀 타입에서는 `Rejected`이고, 시험 `a_time_that_is_no_time_above_zero_is_refused`는 범위를 뗀 타입만 본다. 세계는 바뀌지 않고, 이런 값은 실제 테스트에서는 가드가 먼저 막을 것이라 경미로 본다.

## 계약의 문제
결함이 아니라 주도 세션이 알아 둘 것이다.
1. **복호기보다 좁은 `World::new`.** 「표면」은 이 확인을 「복호기가 이미 본 것을 다시 보는 것」이라 하지만 새 확인 둘은 복호기가 보지 않는다: 집계 인자의 `filter`와 사건 필드의 타입이 다름, 정수나 양이 아닌 `min`·`max`. 그런 팩은 정적 검사를 지나고, 그 역할이 든 시뮬레이션은 집계를 쓰지 않아도 세계를 짓지 못한다. 거부 자체는 정직하다(받으면 언제나 0개다). 같은 규칙을 `hbs_catalog`에 둘지는 정해지지 않았다.
2. **판정 2의 까닭이 닿는 다른 자리.** 「시뮬레이션이 벤치보다 너그럽지 않다」에 비추면 집계 창의 선언된 `range`(`rate.window`의 `10 ms .. 60 s`)와, 세션의 `limit` 인자에 대한 쌍둥이의 정격은 쌍둥이가 보지 않는다. 둘 다 「구현」에 적혀 있고 세션의 답에는 `OutsideRating` 갈래가 없다. 엔진 조각에서 누가 보는지 정하면 된다.
3. **단위가 `min`이나 `h`인 `max_gap`.** 틈이 그 단위로 정확히 나누어지지 않으면 집계 전체가 `Err(Value)`다(`count`도 나가지 않는다). 시험 `a_gap_is_not_rounded`가 이 동작을 고정하지만 계약에는 글이 없다. 호스트 조각이 이 오류를 어떤 답으로 옮길지 정해야 한다.
4. **낡은 글(이 꾸러미의 범위 밖이거나 앞부터 있던 것).** `docs/architecture/code-map/pure.md` 753행과 785행이 아직 골격과 `session_skeleton/`을 말한다(보고는 새 파일 넷만 적었다). `hbs_sim.md` 「표면」 코드 블록의 `Rejected { detail: String }`은 UXR-L1 뒤로 `LocalizedText`다.

## 확인하지 못한 것
- gate PASS와 시험 수, 돌린 변이 47개는 보고의 말이다.
- `hbs_engine`과 `hbs_cli`의 시험은 이 꾸러미의 gate에 들지 않았다. `hbs_sim` 밖에서 `SessionError`를 쓰는 코드가 없음은 훑어 보았다. 병합 뒤의 전체 gate가 본다.
- 1 ns 주기의 세션에서 호스트가 바뀜 시각마다 나아갈 때 실제 시간이 얼마나 드는지는 다음 조각의 몫이라 보지 않았다.

REVIEW P3-N2T 0f157a11323bbae267d1a978720e9f0ec16b5742 verdict=PASS
