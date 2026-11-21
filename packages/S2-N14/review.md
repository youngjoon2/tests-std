# S2-N14 검토
- reviewed_commit: 53aaa6fe34fe506a39a3686149095b3a189d0013 | base: 41d55e6bcf1ffcfd3c2e9627f0dfbd72975d50ac | verdict: 수정 필요

검토 에이전트 셋이 행으로 나눠 보았다: r1 노드와 범위(`41d55e6..ed70ccc`), r2 스트림(`ed70ccc..802568c`), r3 시나리오와 마무리(`802568c..53aaa6f`). 이 파일은 세 결과를 묶은 것이다. 결함마다 지금 트리 `53aaa6f`에서 그 자리를 다시 읽었다. 아래 줄 번호는 `53aaa6f`의 것이다.

## 수행한 검증
- 읽은 문서: worktree의 `AGENTS.md`(main과 같다), `brief.md`, `scope.txt`, `report.md`(세 행의 소절), `S2-C\decisions.md`의 23, 29, 31, 33, 34, 39~41, 43, 46절, `part-proto.md` 3.4.4절, `hbs_engine.md`의 3절, 5.5절, 5.8절, 15절의 27, 16.7~16.12절, 16.25~16.30절, 설계 6.5절의 해당 문장.
- 행 셋이 끝까지 읽은 것(행 결과의 "수행한 검증"): r1은 src 전부와 `tests/stage_two/{mod,forms,runs,scopes,guard,declarations}`, `fitting`, `harness`, `inputs`, `hbs_record`의 fold와 그 시험. r2는 `stream.rs`, `run.rs`, `walk.rs`, `fit.rs`, `judge.rs`, `port.rs`, `engine.rs`, `lib.rs`와 `stage_two`의 `streams`, `properties`. r3은 r3 차이의 8개 파일 전부와 `stream_faults.transcript`에 대 본 `Replay`, 16.14절과 `hbs_sim.md` 21.2절에 대 본 `Served`.
- 결함마다 다시 읽은 자리:
  - F1: `guard.rs` 270~437(`admit`, `regions`), `fit.rs` 262~295(`args_fit`, `invoke_fits`: 인자 이름과 필수만 본다), `hbs_engine.md` 3절("`new`는 인자의 값을 보지 않는다", "계획이 틀렸거나 … 선언에서 온다"), `hbs_plan/src/value.rs`의 `fits`.
  - F2: `walk.rs` 1334~1343(`note_stop`), 1723~1757(`serve`), 1893~1972(`sampled`), 1975~1997(`stop_of`), 2038~2115(`run_stop`), 2560~2616(`unfilled`, `not_done`), 2619~2636(`judged_line`), 3573~3670(`answered`). 멈춤을 대신하는 자리 다섯(1754, 1970, 2585, 2613, 2629)을 grep으로 셌다.
  - F3: `value.rs` 56~104, `hbs_plan/src/bind.rs` 555~573(`step_block`은 이름을 자르지 않는다), `hbs_plan/src/head.rs` 313~385(이름은 테스트 끝에서 자른다).
  - F4: `walk.rs` 2927~2940, `bind.rs` 575~605, `hbs_plan/src/limits.rs`.
  - F5: `properties.rs` 전부(212줄).
  - F6: `fit.rs` 296~321, `hbs_cli/src/text.rs` 240~253과 그 diff, `hbs_plan/src/preflight.rs` 397~412.
  - F7: `walk.rs` 2539~2545(`nanos`), 2704~2715, 3144~3149, `run.rs` 126~128(`lost_place`).
  - F8: `walk.rs` 1184~1240(`arm`), `stream.rs` 130~143, 326~441(`open`, `item`의 `Early`).
  - F9: `judge.rs` 529~558, `hbs_engine.md` 579행(L2), 설계 6장 147행.
  - F10~F15: 각 시험 함수와 그 문서 주석. F15는 `fixtures/s2/example/duts/ecu_a.sim.toml`과 `fixtures/s2/demo/duts/rig_a.sim.toml`의 `[[rule]]`(조건 없는 규칙은 `put`뿐이다).
  - F16: `let _ =`와 `_cx`를 grep했다.
  - F17: `report.md` 517~525행, `target\gate-r3.log`의 끝.
- **합친 것.** 행 r1의 F1(레벨 줄의 같은 순간 오류)과 행 r2의 F1(스트림의 감시 위반)은 같은 결함이다: 걸려 있던 멈춤이 오류와 감시 위반의 멈춤을 대신한다. F2로 합쳤다.
- **옮긴 것.** 행 r1이 "계약의 문제 2"로 적은 L2의 표본 하나짜리 통과는 설계 6.5절의 글이 분명하고 코드가 이 꾸러미의 것이라(base에는 `Hold`가 없다) 결함 F9로 옮겼다.
- **등급을 바꾼 것.** 행 r1의 F3(영역 점검의 열린 갈래)는 주요에서 차단으로 올렸다: 가드의 안전 점검이 형식을 모르는 값에서 열린 채 지나간다(9절의 "안전(3절)").
- **뺀 것.** 없다. 세 결과의 결함은 모두 그 자리에서 사실이었고, 주도 세션의 결정(23, 29, 31, 33, 34, 39~41, 43, 46절)이 이미 정한 것은 없었다.
- 범위: base부터 바뀐 28개 경로가 모두 `scope.txt`의 `path` 줄 안이다. 보호 경로 변경은 없다. 기준 파일과 다른 크레이트의 fixture(`fixtures\`, `src/fixtures/**`)는 바뀌지 않았다.
- 더한 줄을 훑었다: private 값(포트, 주소, 사용자 경로와 이름), `#[allow`, `#[ignore`, `.unwrap()`, `todo!`, `dbg!`. 없다. `#[expect]`는 모두 이유가 달린 `too_many_arguments`다.
- `crates/hbs_engine`의 src와 tests에 `NotInThisStage`가 없다(grep). `lib.rs` 42~44행에 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH` 단언이 있다.
- `target\gate-r3.log`의 마지막 줄은 `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`이다(13:56, 커밋 시각과 같다). 작업 트리는 깨끗하고 HEAD는 `53aaa6f`다.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조
1. **3.4.4절 표의 행마다 사례: 있다. 동작은 둘에서 어긋난다.**
   - 레벨 행(r1): `runs.rs`(`delayed`, `full`, `two`, `block`, `call` 창, `hold_*` 넷, `let_*` 다섯, `wait_until_*` 둘), `scopes.rs`(`scope_*` 넷, `watch_*` 셋, `release_*` 다섯).
   - 스트림 행(r2): `streams.rs`(`event_pass_early`부터 `port_lost_in_stream`까지 표의 모든 행, 사건 줄의 창 다섯, 사건 `watch_*`, `let_*`, `stream_outside_window`).
   - 두 행은 계약의 글자대로 지을 수 없어 읽기로 지었다: `absence_nothing_observed`, `port_lost_in_stream`(계약의 문제 2, 3).
   - `watch_*`의 "teardown runs under `on fail continue` too"는 같은 순간의 창 줄 실패가 겹치면 서지 않는다(F2). 장벽의 답과 같은 순간의 항목도 같다(F8).
2. **시나리오와 데모: 충족.** `s1_boot`, `s2_flash`, `s3_cycle`(첨부 `trace_s3_cycle()`까지), `suite`, `pair`(`--tag pair`), `demo_fan`이 `Served`로 돌아 `events_<id>()`의 엔진 줄과 줄마다 같다. `stream_faults`는 대화록을 대 보는 `Replay`로 같고 끝이 `PortLost`다. `demo_fan_limit`은 `into_runnable`이 `Err`이고, 넓은 한계로 지은 계획을 `rig_a`로 돌리면 가드가 정적 거부와 같은 주석으로 거부하고 호출이 없다. 바깥 팩의 타입과 그룹은 `registry_demo()`로 돈다. 기대는 `hbs_record::fixtures`에서만 온다. 경미 F13, F14.
3. **끼어들기 속성: 부분 충족.** `a_never_passes_only_on_complete_coverage`(256 사례)와 고정 사례 하나가 있다. 그러나 "워터마크가 `je`에 닿음"을 엔진이 적은 `through`로 판단한다(F5).
4. **넘어온 것과 16.2절의 선언:**
   - 결정 23절의 16: 계약 24 멤버 표가 `hbs_engine.md` 16.29절과 보고서에 있다. 어느 멤버도 말없이 빠지지 않는다. `Param::range`는 "보지 않는다"고 적었다(계약의 문제 9).
   - 결정 31절의 9, 35절의 7: 단언이 있다.
   - 결정 33절의 5: 뒤쪽 절반(대기가 `next_event_time`의 걸음으로 감)은 시나리오가 돈다. 앞쪽 절반(시각 0의 사건)에는 도는 사례가 없다(F15).
   - 결정 39절의 9(C7): 하네스의 `Twin::opened`가 그룹과 정격을 주고 `guard.rs`가 그 점검을 본다.
   - 결정 39절의 6(C12): `event_pass_early`의 `@300`, 시나리오의 메시지 `at`.
   - 결정 41절의 3: (a)는 fold의 새 자리와 `tests/part_b`의 `a_release_after_the_last_test_of_a_file_without_teardown_is_the_files`, 엔진의 파일 해제 시험. 자리가 결정의 글과 다르다(계약의 문제 1). (b)는 H2와 `hbs_record.md` 14절의 49가 기준 기록의 꼴(해제 `resource`에 단계 없음)에 맞춰졌다.
   - S2-C3 수정 회차의 것: 쌍의 보유와 H2(`release_*`), `not_known`의 L5(`declarations`, 신원), `[identify]`(신원 사례), `allow_unguarded`, F7(`a_mismatch_after_an_unverifiable_condition_is_a_mismatch`), F35(`mask` 기본값), C10(`foreign_clock_watermark`의 `through_raw`), C13(`seq_gap`), E7의 주석(`weak_item`, `two_event_windows`). 모두 사례가 있다.
   - 16.11절 5번의 영역 점검은 이미지 구간이 영역 밖인 경우와 `Unreadable`의 사례가 없다(F10).
5. **골격 없앰과 gate: 충족.** 크레이트에 `NotInThisStage`가 없다. `hbs_cli/src/text.rs`에서는 그 갈래 줄과 단언 하나만, `hbs_cli.md` 8.4절에서는 그 행만 지웠다. 8.3절에는 엔진의 행이 없다. 핵심 gate는 로그 기준 PASS다. 다만 남았던 파생 읽기 자리의 답이 정직성 규칙을 어긴다(F6).

## 결함
F1 [차단] `crates/hbs_engine/src/guard.rs:385-431`(`regions`의 `match (&param.value_type, value)`, 마지막 갈래 `_ => {}`). 어긴 요구: `hbs_engine.md` 16.11절의 5(타입이 `address`인 인자마다 그 주소가, `image`인 인자마다 그 구간마다가 영역 안), 설계 7장 "읽지 못하는 형식은 거부한다", `hbs_engine.md` 3절 "계획이 틀렸거나 계획기를 돌아 지은 계획이어도, 장비 호출의 점검은 계획이 아니라 선언에서 온다", AGENTS 3절(가드).
   실패 방식: 엔진에 준 레지스트리에서 `probe.write32`의 `addr`가 `address`인데, 계획이 같은 id의 다른 선언으로 지어져 그 값이 `Value::Int(0x20000000)`이다(11절 `args_mismatch`와 같은 짓는 법. `Engine::new`는 인자 값을 보지 않는다, 3절). 관찰: `(Address, Int)`가 "any other argument writes nothing" 갈래로 빠지고, 영역을 보지 않은 `destructive` 호출이 신원 읽기 뒤 `CheckedCall`로 나간다. `image` 인자에 `Value::Path`가 아닌 값이 와도 같다. 기대: 거부. 같은 경우 한계 점검은 `incomparable`로 거부한다(fail-closed).
   등급: 행 검토는 주요로 매겼다. 계획과 엔진이 한 레지스트리를 쓰는 제품 길에서는 닿기 어렵다. 그래도 가드의 안전 점검이 형식을 모르는 값에서 열린 채 지나가는 길이고, 3절이 바로 그 경우(선언과 다른 계획)를 막으라고 적었으므로 차단에 둔다. 장치의 답이 선언과 다른 형식의 값으로 슬롯을 채울 수 있는지는 확인하지 못했다(확인하지 못한 것).

F2 [주요] `crates/hbs_engine/src/walk.rs` 1754(`serve`의 `halt`), 1970(`sampled`), 2585(`unfilled`의 `Errored`), 2613(`not_done`), 2629(`judged_line`). 다섯 자리 모두 `section.stopping.take().map_or(stop, |(earlier, _)| earlier)`로, 걸려 있던 멈춤이 오류나 감시 위반의 멈춤을 대신한다. 어긴 요구: T2(16.7절: `on fail continue`에서도 본문이 멈추고 흐름은 `stopped_on_watch`), 설계 6.7절 "오류와 watch 위반은 언제나 정리로 간다", 행 r1 자신의 읽기(16.25절의 2: "오류와 감시 위반은 `continue`에서도 본문을 멈춘다"). 5.5절과 15절의 27("이유는 먼저 온 실패를 따른다")은 실패도 본문을 멈추는 `on fail stop`의 경우다.
   실패 방식 (가), 레벨 줄: `on fail continue` 테스트의 동작 아래 창에 `always main.voltage in 11 V .. 13 V`와 `always main.current < 1 A`가 있다. 100 ms 표본에서 첫 줄이 실패해 `StepFailure`가 미뤄지고, 같은 순간 둘째 줄의 읽기가 `failed`로 답하거나 가드가 거부해 오류가 된다. 관찰: 멈춤이 `StepFailure`로 바뀐다. step 안이면 그 step만 `stopped_on_fail`로 나가고 다음 step이 돈다. step 밖이면 `run_stop`이 `Ok(false)`로 아무것도 멈추지 않고 테스트가 `ran_to_end`로 나간다. 기대: 그 순간에 본문이 멈추고, 남은 판정 줄은 미평가, `teardown`으로 간다.
   실패 방식 (나), 스트림: `on fail continue`, `watch never uart.line contains "PANIC"`, step One의 동작 창에 같은 `never` 줄, 그 뒤에 step Two가 있다. 쌍둥이가 300 ms에 "PANIC" 항목 하나를 내고 그 항목은 두 창 안에 다 든다. `judge_message`가 감시 줄에 `halt = Watch`, 창 줄에 `stopping = (StepFailure, 300)`을 둔다. 관찰: `serve`가 `halt`를 꺼낸 뒤 `StepFailure`로 바꿔 돌린다. step One만 `stopped_on_fail`로 나가고 step Two가 돌며, 흐름은 `stopped_on_watch`가 아니다. 창 줄이 step 밖이면 감시 위반이 통째로 사라지고 본문이 끝까지 돈다. `on fail stop`에서는 같은 입력이 흐름을 `stopped_on_fail`로 적는다. 기대: 300 ms에 본문이 멈추고, 흐름 `stopped_on_watch`, 남은 줄은 미평가(앞의 실패), 그다음 `teardown`.
   실패 방식 (다), 남은 `halt`: `halt`가 걸린 채 걸린 교환이 `done`이 아닌 답을 받는다(3668행의 `_ => not_done`, 2280행의 `Progress::Refused`). `not_done`은 `halt`를 보지 않고 `Stop::Error`로 틀을 모두 나간다(안쪽 범위의 `leave`가 `stopped_on_error`). 남은 `halt`는 다음 `serve`에서 빈 틀에 `run_stop`으로 다시 돌아 `section.stopped`를 `Watch`로 덮는다. 관찰: 테스트의 `leave`는 `stopped_on_watch`이고 안쪽 범위는 `stopped_on_error`다. 기대: 한 멈춤이 흐름과 미평가 이유를 정하고 범위의 `leave`가 서로 맞는다.
   이 겹침을 잡는 시험이 없다(suite의 감시와 `continue` 사례에는 같은 순간의 오류나 같은 스트림의 창 `never`가 없다).

F3 [주요] `crates/hbs_engine/src/value.rs:100`(`Slot::Empty => Err(Unfilled::Errored)`)과 `walk.rs` 2038~2115(`run_stop`은 돌지 않은 `let`의 슬롯을 비운 채 둔다). 어긴 요구: X3(16.8절) "값을 내지 못한 `let`의 `$name`을 읽는 줄은 그것을 멈춘 것에 따라 미평가(앞의 실패)나 오류다. `on fail continue`에서도". `let` 이름의 범위는 테스트다: `hbs_plan/src/bind.rs`의 `step_block`은 이름을 자르지 않고, `head.rs` 385행이 테스트 끝에서 자른다.
   실패 방식 (가): `on fail continue`, `step A`에 `expect main.output == on`(실패)과 그 뒤 `let v = main.voltage`, `step B`에 `expect $v > 1 V`가 있다. 관찰: B의 판정이 `error`이고 본문이 `stopped_on_error`로 멈춘다. 기대: B는 `not_evaluated:earlier_failure`이고 본문이 이어져 `ran_to_end`다.
   실패 방식 (나): `on fail stop`, 본문의 실패 뒤에 `let v`가 있고 `teardown`이 `expect $v > 1 V`를 읽는다. 관찰: `teardown`의 줄이 `error`이고 fold가 정리 실패를 세운다. 기대: 미평가(앞의 실패).

F4 [주요] `crates/hbs_engine/src/walk.rs:2930`(`Value::Int(count) => u32::try_from(count.max(0)).unwrap_or(u32::MAX)`). 어긴 요구: 정직성 규칙 6(없는 것을 0이나 기본값으로 바꾸지 않는다), brief의 "추측 금지"(16.25절에 이 읽기가 없다), AGENTS 11 "상한은 코드 상수다". `MAX_REPEAT`는 계획기가 아는 값에만 선다: `bind.rs` 589~604행은 `Known::One`과 `Known::Each`만 보고 슬롯 값은 보지 않는다.
   실패 방식: `let n = …`가 `-1`을 읽은 뒤 `repeat $n`. 관찰: 몸이 한 번도 돌지 않고, 기록에 회차도 이유도 없다. `$n`이 `2000000`이면 `MAX_REPEAT`(1 000 000)를 넘는 회차를, `5000000000`이면 `u32::MAX` 회차를 돈다. 회차마다 호출과 줄이 생긴다. 기대: 정한 규칙이 없으므로 지어내지 않고 보고한다. 규칙이 정해지면 그 규칙대로 원인이 보이는 줄이다(계약의 문제 9).

F5 [주요] `crates/hbs_engine/tests/stage_two/properties.rs:176`(`covered`가 판정 줄의 `through`를 워터마크로 쓴다)과 168~171행의 문서 주석. 어긴 요구: 수용 기준 3(3.4.4절의 속성 "a `never` line is 통과 only if the watermark reached `je` and no gap occurred"), AGENTS 9 "시험의 질"(이름 붙인 변이를 잡아야 한다).
   실패 방식: 판정 줄의 `through`는 엔진이 판정에 쓴 값을 적은 것이다. `Run::streamed`에서 실행 시계 비교(`*on == clock`)를 빼서 `adapter` 시계의 `through`도 세는 변이를 넣자. `Hooked::Late`로 `je`를 넘긴 사례에 `adapter` 시계 `through`가 `at + 1200 ms`인 메시지가 섞이면, 엔진은 `through ≥ 1000 ms`를 적고 통과로 판정한다. 속성은 `covered = true`, `Pass`로 받아들인다. 문서 주석이 잡는다고 적은 "a watermark of another clock counted"를 잡지 못한다. 워터마크 계산을 틀리게 하는 다른 변이(메시지의 `at`으로 올림, `done`이 아닌 장벽의 (b))도 판정과 `through`가 서로 맞으므로 지난다. 기대: 속성이 기록의 `event` 줄(시계와 함께)에서 "워터마크가 `je`에 닿음"을 엔진 출력과 따로 판단한다. 빈틈과 `Raw` 쪽은 이미 따로 판단한다. 그 변이는 사례 `foreign_clock_watermark`가 잡는다고 보고됐지만, 속성의 주장은 서지 않는다.

F6 [주요] `crates/hbs_engine/src/fit.rs:312`(`reading.derived.is_none()`)과 그 결과의 사용자 글 `crates/hbs_cli/src/text.rs:244-247`. 어긴 요구: 정직성 규칙 1과 7(경로가 없으면 "쓸 수 없음(이유)"), brief의 "추측 금지"(판정 불가의 이유를 지어내지 않고 보고한다)와 목표("엔진이 계약 25의 모든 노드 꼴을 돌린다").
   실패 방식: 창 안에 `expect uart.number pattern="V=*" unit=V > 1 V`가 든 파일은 `hbs check`와 사전 점검을 지난다(`hbs_plan/src/preflight.rs` 398~409행: "a derived one is the engine's"). 그 파일을 `hbs run`으로 돌리면 역할을 연 뒤 `Engine::new`가 `ContextMismatch { role: uart }`로 답하고, 사용자는 "hbs: 내부 결함: 계획의 역할 uart이 선언과 맞지 않는다"를 본다. 선언은 맞고 결함도 아니다. 엔진에 추출기가 없을 뿐이다. base에서는 같은 입력에 "쓸 수 없음(이 단계에 없음)"이 보였다: 정직하던 글이 원인을 잘못 대는 글로 바뀌었다. 기대: 원인을 말하는 "쓸 수 없음(<이유>)"이나 실행 전의 거부. 행이 스스로 요청했고(16.30절의 1), 고정된 표면에는 정직한 답이 없다(계약의 문제 8). 같은 꼴: 계획기가 받는 사건 읽기의 창 안 `always`와 `watch always`도 엔진에서 `ContextMismatch`, 곧 "내부 결함"이다(16.28절의 2).

F7 [경미] `crates/hbs_engine/src/walk.rs` 2706(`wait`), 3144~3149(`duration_of`)와 그것을 부르는 창 길이, 지연, `for D`(3199, 3201, 3239행). 어긴 요구: 4.4절(`UnexpectedInput`은 걸린 교환에 답하지 않는 입력), AGENTS 4 "실패는 원인이 보이는 오류로 드러낸다".
   실패 방식: 시간 슬롯(`wait $d`, `within $t`)의 값이 음수 시간이면 `to_nanos`가 오류라 `nanos`가 `None`이고 `lost_place()`가 된다. 엔진은 그 앞의 맞는 `Reply`에 `UnexpectedInput("the run has no step that waits for this input")`로 답한다. 엔진은 그 자리에 멈추고 끝 안전화를 내지 않는다(호스트의 중단 길에 맡겨진다). 기대: 그 노드의 오류(원인과 함께). F4, 계약의 문제 9와 뿌리가 같다(슬롯 값의 실행 때 영역).

F8 [경미] `crates/hbs_engine/src/walk.rs` 1199~1211(`arm`의 사건 감시). 어긴 요구: T2.
   실패 방식: 다른 스트림의 사건 감시 둘(s1, s2)이 있다. mark s1이 `done`으로 답한 뒤, mark s2가 걸린 동안 s1의 메시지가 온다(차례 번호가 `mark_seq`보다 크고 "PANIC"이 든다). mark s2가 같은 순간의 점 구간으로 답한다. `arm`이 감시 1을 `span.start = now`로 열고 `Early`가 실패를 정한다. 판정 줄은 쓰지만 멈춤은 두지 않는다(그 자리의 주석 "it stops nothing in the body"는 E2의 무장 실패를 말한다). 관찰: 본문이 끝까지 돌고 흐름은 `ran_to_end`, 뒤 줄도 판정된다. `Early`가 오류를 정한 경우(거르개 필드 없음)도 같다. 기대: 위반이 본문을 멈추고(`stopped_on_watch`) `teardown`이 돈다. 쌍둥이와 시뮬레이터는 V2의 비우기 때문에 닿지 않고, 각본 포트와 점 구간으로 답하는 호스트는 닿는다.

F9 [경미] `crates/hbs_engine/src/judge.rs` 529~556(`Kind::Hold`의 `long && inside`). 어긴 요구: 설계 6.5절 "폴링하는 레벨에서 `for D`와 `always`는 그 길이를 덮는 표본이 둘 이상 있어야 통과다", L2(`hbs_engine.md` 579행)의 끝 문장.
   실패 방식: 창 가운데에서 맞는 표본 하나의 교환 구간이 `D` 이상이면(늦은 답, 또는 `for 0 s`) `count`가 1인 줄이 그 표본에서 통과한다. 기대: 표본 하나짜리 줄은 통과가 아니다(판정 불가(표본 부족)). 16.25절의 14는 `je`에 닿은 줄만 정했다. 쌍둥이에서는 구간이 점이라 `for 0 s`(계획기가 받는다면)에서만 닿고, 교환에 시간이 걸리는 벤치에서는 짧은 `D`에서 닿는다.

F10 [경미] `crates/hbs_engine/tests/stage_two/guard.rs:333`(`a_region_that_cannot_be_shown_refuses_the_call`). 어긴 요구: AGENTS 12 "시험은 동작이 깨지면 실패해야 한다", 9 "시험의 질".
   실패 방식: 이미지 구간이 영역 밖인 `load`와 `ImageState::Unreadable`(→ `ImageCause::Unreadable`)의 사례가 없다(`present()`의 구간은 영역 안이다). `regions`에서 구간 점검을 없애거나 `Unreadable`을 `Missing`으로 바꾸는 변이가 모든 시험을 지난다. 행 r3의 `s2_flash`도 영역 안 구간만 본다.

F11 [경미] `crates/hbs_engine/tests/stage_two/streams.rs:721-743`(`call_event_window`). 어긴 요구: AGENTS 9 "시험의 질".
   실패 방식: 문서 주석은 "an item of the call counted"를 잡는다고 하지만 각본은 `On::Wait(1000)` 하나뿐이고, 호출의 마지막 교환 동안 온 항목이 없다. 그 항목을 세는 변이가 있어도 시험은 지난다.

F12 [경미] `crates/hbs_engine/tests/stage_two/streams.rs:982`(`a_capture_takes_the_lines_of_its_stream`). 어긴 요구: AGENTS 9 "시험의 질".
   실패 방식: 문서 주석은 "a capture of another stream"을 잡는다고 하지만 메시지가 모두 구독 1(`uart`)의 것이다. 모든 스트림의 메시지를 잡는 변이가 있어도 잡은 목록이 같다.

F13 [경미] `crates/hbs_engine/tests/stage_two/scenarios.rs:855-863`(`the_scenarios_run_the_same_twice`). 어긴 요구: AGENTS 9 "시험의 질".
   실패 방식: 주석은 "the order of arrival between equal instants"에 기대는 순서도 잡는다고 한다. 그런데 두 실행 모두 같은 `Served`가 같은 도착 차례로 준다. 같은 순간의 도착 차례에 기대는 엔진도 이 시험을 지난다. 잡을 수 있는 것은 실행마다 순서가 달라지는 맵 순회뿐이다.

F14 [경미] `crates/hbs_engine/tests/stage_two/scenarios.rs:831-840`과 `hbs_engine.md` 16.29절의 4. 어긴 요구: 16.29절 4의 서술("열기의 순서, 그룹, 정격은 대화록이 알린 것"), 각본 포트는 대화록의 답을 준다는 것.
   실패 방식: `stream_faults`의 `Started`는 대화록이 아니라 `World::opened`(쌍둥이 선언)에서 짓고, 대화록과는 역할 차례만 견준다. 쌍둥이의 그룹, 정격, 채널이 대화록의 열기 답과 달라져도 시험은 쌍둥이 값으로 돌고 지난다. 지금은 두 값이 같다.

F15 [경미] `crates/hbs_engine/tests/stage_two/scenarios.rs:109-110`(`Served::new`의 `drop(world.take_events(usize::MAX))`)과 보고서 행 r3의 "결정 33절의 5" 항목. 어긴 요구: brief 수용 기준 4("넘어온 것"의 사례마다 시험).
   실패 방식: `ecu_a.sim.toml`과 `rig_a.sim.toml`에는 조건 없는 `emit`이 없다(조건 없는 규칙은 `put`뿐이다). 그래서 어느 시나리오에서도 `World::new`가 사건을 내지 않는다. 그 줄을 지우거나 그 사건을 구독에 넘기도록 바꿔도 모든 시험이 지난다. 보고서는 이 항목을 "`Served`가 따르고 시나리오가 그 위에서 기준과 같다"고 적었지만, 그 길은 시험에서 한 번도 돌지 않는다.

F16 [경미] `crates/hbs_engine/src/walk.rs:3739`(`let _ = handles;`), `walk.rs:2130`(쓰지 않는 매개변수 `_cx`), `tests/stage_two/scopes.rs:428`(`let _ = (Flow::RanToEnd, LineOutcome::Done);`), `tests/stage_two/runs.rs:526`(`let _ = name("main");`). 어긴 요구: AGENTS 10 "쓰지 않는 코드를 남기지 않는다".
   실패 방식: 쓰지 않는 매개변수와 import를 `let _`와 `_`로 가렸다. 그 값을 지워도 동작이 같다.

F17 [경미] `report.md`의 행 r3 소절 "gate 출력"(517~525행). 어긴 요구: AGENTS 8절의 5(gate 출력의 마지막 요약부를 원문 그대로 붙인다).
   실패 방식: 붙인 것이 원문이 아니다. `test result` 줄 여러 개를 `|`로 묶어 고쳐 쓴 줄과 PASS 한 줄뿐이고 `[gate]` 단계 줄이 없다. 원문은 `target\gate-r3.log`에만 있다(그 마지막 줄 `[gate] PASS (...)`는 확인했다).

## 계약의 문제
1. **결정 41절의 3 (a)의 자리.** 결정은 "inside the file scope, just before the file scope's `leave`"다. `teardown`이 없는 파일에는 테스트 뒤에 열린 파일 범위가 없다: 기록의 파일 범위는 `file_setup`과 `file_teardown`뿐이다. 행 r1은 해제를 열린 범위 밖에 쓰고, fold(`open.is_none()`인 해제 동작과 `resource`를 받음), H2, `hbs_record.md` 14절의 49를 그 자리에 맞췄다. 이로써 결정 41절이 받아들인 읽기 49의 "열린 범위가 없는 해제는 `Misplaced`"가 이 경우에 바뀌었다. 보고서는 이것을 "(a)대로"라고 적었고 결정의 글과 다르다는 것은 적지 않았다. 주도 세션이 이 자리를 확인해야 한다.
2. **`absence_nothing_observed`**("no watermark, no barrier answer usable")는 글자대로 설 수 없다. 장벽이 `done`이 아니면 E2가 관측 공백을 주고, `done`이면 B16 (b)가 장벽 끝의 워터마크를 준다. 구현은 "장벽 자신의 워터마크 위로 오르지 않음"으로 읽었고(16.27절의 6) 판정 줄에 `through=0`이 남는다. E6의 "워터마크 없음"과 다르다. 16.28절의 요청 4대로 정해야 한다.
3. **`port_lost_in_stream`**("armed observers 판정 불가")과 5.8절의 3("미평가 줄은 쓰지 않는다. 흐름 낱말이 말한다")이 어긋난다. 구현은 5.8절을 따라 판정 줄을 쓰지 않는다(16.27절의 18). 한쪽 글을 고쳐야 한다.
4. **`roles_to_open`과 `[identify]`**(16.26절의 1). 16.9절의 글(도는 부분에 `destructive` 동작이 있으면 신원 조건이 읽는 역할을 연다)을 구현이 지키지 못한다: `roles_to_open(plan)`은 프로필의 조건도 효과 등급도 모른다. 그 결과 실행 중의 맞는 신원 읽기 입력에 `UnexpectedInput`이 나고, 엔진의 끝 안전화가 없어 호스트의 중단 길에 맡겨진다. 표면이나 사전 점검의 결정이 필요하다.
5. **구독의 그룹 점검**(16.28절의 3). 16.11절의 2는 호출의 점검이고 구독은 호출이 아니다. C7 동안 제품 길은, 동작이라면 `group_not_offered`로 거부될 그룹 멤버 사건을 구독한다. 16.11절의 "읽기 호출" 목록은 사건 읽기의 관찰이 구독이라는 점을 말하지 않는다.
6. **거르개가 자리보다 먼저**(16.27절의 7). 이 차례에서는 판정 구간 밖의 항목이 줄을 오류로 정할 수 있다: 지연 창의 `js` 앞, 또는 통째로 `je` 뒤의 항목이 거르개 필드가 없거나 견줄 수 없을 때다. E4는 1단계 표본(언제나 창 안)을 견준 글이다. 주도 세션이 확인해야 한다.
7. **창이 열리기 전에 온 항목의 판정은 창이 열릴 때 쓴다**(16.27절의 3). 16.3절의 "사건을 받을 때 기록된다"와 다르다. `d`를 모르므로 미루는 수밖에 없어 보이지만 계약 글로 정해야 한다(16.28절의 요청 5).
8. **파생 읽기와 사건 읽기의 `always`(F6의 근원).** 계약 25(계획기, 사전 점검)는 파생 읽기를 "엔진의 것"으로 받는데, 계약 29d에는 추출기 `number`의 글이 없고(`hbs_catalog.md` 16.4절이 엔진에 미룬다), `EngineError`의 남은 세 갈래는 `hbs_cli.md` 8.4절에서 모두 "내부 결함"이다. 그래서 `NotInThisStage`를 없애라는 brief를 지키면서 정직한 답을 낼 길이 표면에 없다. 추출기의 글, 계약 25의 정적 또는 사전 점검 거부, `EngineError`의 갈래 가운데 하나가 필요하다. 계획기가 받는 사건 읽기의 창 안 `always`와 `watch always`(16.28절의 2)도 같다.
9. **슬롯 값의 실행 때 영역(안전에 닿음).** `hbs_plan.md`의 `range-exceeded` 행은 "슬롯의 값은 실행 때의 일이다"라 적었지만 16.11절의 가드에는 `Param::range`의 규칙이 없다. 그래서 `let` 슬롯에서 온 인자는 타입이 선언한 범위 밖이어도 엔진을 지나 장비에 간다. 막히는 것은 프로필 한계가 그 인자를 묶은 경우뿐이다(16.29절 표, 16.30절의 요청 2). HB-12는 "한계"만 말한다. 같은 빈자리가 `repeat $n`의 회차(F4)와 음수 시간 슬롯(F7)에도 있다: 실행 때 슬롯 값이 그 자리의 영역 밖이면 무엇을 하는지 계약이 정해야 한다.
10. **해제의 안전 동작에 필수 인자가 있는 경우.** 해제는 인자 없이 `admit`을 부르고(16.25절의 9), 필수 인자 점검(3절의 5)은 계획의 줄에만 선다. 계약은 안전 동작에 매개변수가 없다고 적지 않았다. std의 안전 동작에는 매개변수가 없어 지금은 닿지 않는다.
11. **범위 밖의 낡은 글**(16.30절의 요청 3). `hbs_cli.md` 8.4절 끝의 글머리는 없어진 `Engine(NotInThisStage)` 행을 아직 든다. 결정 41절의 4와 46절의 6에 따라 S2-N16b의 몫이다. 20.11절의 "`EngineError::NotInThisStage`의 8.4절 글"과 21.7절의 "스트림이 있는 계획에 `NotInThisStage`" 문장도 낡았다. 이 둘을 고칠 꾸러미는 정해지지 않았다.

## 확인하지 못한 것
- cargo, gate, 시험, 변이를 돌리지 않았다(지시). 통과는 보고서와 `target\gate-r3.log`에 기댔다. 그 로그가 커밋한 트리의 것인지는 시각(13:56, 커밋과 같다)과 깨끗한 작업 트리로만 미루어 보았다. 보고서가 말한 변이들도 돌려 보지 않았다. 위 실패 방식은 모두 코드를 손으로 따라간 결과다.
- 장치나 드라이버의 답이 선언한 필드 타입과 다른 형식의 값(예: `address` 필드에 `Int`)으로 `let` 슬롯을 채울 수 있는지 보지 않았다. 그렇다면 F1이 같은 레지스트리의 제품 길에서도 닿는다.
- 계획기가 `for 0 s`, 음수나 큰 `repeat $n`의 슬롯, 음수 시간 슬롯을 실제로 받는지는 `bind.rs`를 읽어 미루었다. 시험으로 짓지 않았다(F4, F7, F9).
- 같은 창 안에서 앞선 창 안 `let`을 뒤 줄이 `$name`으로 읽는 꼴을 계획기가 받는지 보지 않았다. 받는다면 `open_windows`가 창을 열 때 풀어서 오류가 된다.
- `teardown`이 없는 파일의 해제에서 안전 동작에 `requires_fresh`가 있으면 그 사전 조건 `read` 줄이 열린 범위 밖에 온다. fold가 그 줄을 `Misplaced`로 볼 것이다. std 안전 동작에는 `requires_fresh`가 없어 보지 않았다.
- 3.4.4절 `watch_*` 행의 "본문에서 위반"(대기가 아닌 자리)의 레벨 사례가 있는지 행마다 다 대 보지 않았다.
- `Served`로 도는 여섯 시나리오는 기록 줄만 견준다. 포트가 낸 요청과 메시지를 각 시나리오의 대화록(`s1_boot.transcript` 등)과 차례마다 대 보지는 않았다.
- `Engine::new`가 오류일 때의 호스트 길(`hbs_cli/src/session.rs` 365~395행, 역할을 연 뒤 `host.abort`)에서 안전화가 도는지는 1단계 코드이고 보지 않았다. F6의 파생 읽기 계획과 계약의 문제 4가 이 길에 닿는다.
- 32개를 넘는 순간의 나눔과 `through` 생략은 어느 시나리오에서도 돌지 않는다. 그 갈래는 읽기로만 보았다.
- 시험의 `describe` 짧은 글이 기록 바이트와 맞는지 보지 않았다.
- 아래쪽 틀에 열린 창이 남는 꼴(그러면 그 창의 줄이 메시지를 못 받는다)은 노드 차례상 없다고 보았지만 모든 노드 꼴을 다 따라가지는 않았다.

REVIEW S2-N14 53aaa6fe34fe506a39a3686149095b3a189d0013 verdict=수정 필요
