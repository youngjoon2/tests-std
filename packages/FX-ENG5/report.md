# FX-ENG5 보고
- rev: 16 | package: FX-ENG5 | status: done
- branch: pkg/FX-ENG5 | commit: 5dfd7d45af2095c13f2cb2da8603ccfae9d56f77 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**항목마다 한 일**(공통 규칙 5절)

| 항목 | 한 일 | 시험 | 잡는 변이(고치기 전 코드에서 실패) |
|---|---|---|---|
| 3a·판단 1: 두 번째 끝 | **고침.** 아래 목록 1 | 엔진 `stage_three::fx_eng5::`<br>- `a_make_safe_in_the_cleanup_of_a_first_stop_is_said_and_fails_the_cleanup`(시뮬레이터·연습)<br>- `the_same_end_is_said_once_and_an_end_that_skips_nothing_has_no_line`<br>- `a_mismatch_in_the_cleanup_of_a_first_stop_is_said_and_leaves_the_stop_as_the_end`<br>기록 `cut_lines::a_later_end_is_a_fact_and_fails_the_cleanup_it_skipped`<br>전송 `cut_lines::the_reference_record_of_a_make_safe_in_the_cleanup_of_a_stop`(손 기준 기록) | 옛 엔진은 뒤의 끝에 줄이 없었다. 첫 정지의 정리를 "안전 상태로"가 건너뛰어도 정리 실패 없이 접혔다. 전송 시험이 `run_end`를 뺀 기록으로 이것을 단정한다 |
| 3b·판단 2: 끊긴 판정 줄 | **고침(포트 상실 밖).** 아래 목록 2 | 엔진 `fx_eng5::`<br>- `the_lines_an_end_cut_in_the_body_are_not_evaluated_for_it`(안전 상태로·절전은 시뮬레이터와 연습, 일시 정지 만료는 연습)<br>- `the_lines_an_end_cut_in_a_setup_are_not_evaluated_for_it_and_fail_no_setup`<br>- `the_lines_of_a_test_cut_while_its_watches_arm_are_not_evaluated_for_the_end`<br>- `a_failure_before_the_end_keeps_its_reason_for_the_lines_it_stopped`<br>기록 `cut_lines::the_lines_an_end_cut_are_not_evaluated_for_it_after_its_line`, `a_cut_line_has_no_place_without_its_end_before_it`<br>전송 `cut_lines::the_line_an_end_cut_reads_and_writes_as_its_hand_bytes`, `the_reference_record_of_a_make_safe_that_cut_a_check`<br>명령줄 `fx_end::an_identity_mismatch_that_cut_the_last_test_is_shown_folded_and_exported`(실제 `hbs.exe`·`hbs-sim.exe`, 19행 `not_evaluated(identity_mismatch)`) | 옛 엔진은 끊긴 줄을 쓰지 않았다. 옛 스키마·접기는 그 철자를 읽지 못했다 |
| 판단 3: 판 | **고침.** 판 3의 철자로 더했다.<br>- 판 1·2에서 `control_lost` 줄은 끊음으로 표시되지 않아 새 철자가 `Misplaced`다.<br>- `run_end`는 원래 판 3뿐이다.<br>- `port_lost`는 어느 판에서도 자리가 없다 | 기록 `cut_lines::a_cut_line_has_no_place_without_its_end_before_it` | - |
| 판단 4: 명령줄 낱말 | **고침.** `output.rs`에 `not_evaluated_in(lang, reason)`을 두었다. 끝의 이유를 7.6절 표의 낱말로 보인다(`미평가(안전 상태로)` / `Not evaluated (Make safe)`). 표는 `end_word_in` 하나로 모았고 `not_run_word_in`도 그것을 쓴다 | `output::tests::every_end_has_its_word_for_the_lines_it_cut`(두 언어, 열 끝, 미평가 테스트의 줄) | 옛 코드는 새 이유에서 `unreachable!`에 닿는다 |
| (같은 규칙의 틈) 정지가 watch 무장을 끊을 때 | **고침.** FX-STOP 때는 사람의 정지가 `TestAt::Arm`/`Arming`을 찾으면 바로 정리로 가서 watch 줄과 본문 줄이 기록에 없었다. 이제 `not_evaluated(stopped)`다. 계약 FX-STOP 절의 "끊은 부분의 남은 판정 줄은 미평가"와 같은 규칙이다 | `fx_eng5::the_lines_of_a_test_cut_while_its_watches_arm_are_not_evaluated_for_the_end`(정지 사례) | 옛 걷기는 두 줄을 쓰지 않았다 |
| (3a에 딸림) 뒤의 신원 불일치의 `not_run` | **고침.** 걷기 안의 불일치가 뒤의 끝이면(첫 정지의 정리 중) 남은 테스트는 실행의 끝(정지)의 `not_run`이다(17.12.1 "이유는 먼저 온 끝"). `Control::end`가 실행의 끝을 돌려준다 | `fx_eng5::a_mismatch_in_the_cleanup_of_a_first_stop_…` | 옛 코드는 `not_run(identity_mismatch)` |

**1. 두 번째 끝(3a)에서 한 일**
- `Control`이 실행의 끝 뒤에 받아들인 끝을 한 번씩 둔다(`later`).
- 그 끝이 왔을 때 걷기가 이어지고 있었으면 줄을 쓰는 자리(`say_end`)가 그 끝의 `run_end` 줄을 쓴다.
  - 걷기를 이어 가게 하는 첫 끝은 첫 정지와 정리 중 제어 상실이다.
  - 위치와 시각 규칙은 첫 끝과 같다.
- 앞 끝의 안전 순서가 이미 진행 중이었으면 건너뛴 것이 없어 줄이 없다.
- 같은 끝은 한 번이다.
- 접기:
  - 테스트의 `cut_by`는 첫 끝 그대로다.
  - 뒤의 끝은 `RunResult::ends`에 사실로 남는다.
  - 정리에 선 뒤의 끝은 그 철자의 정리 실패다.
  - 같은 이유의 `run_end` 둘째 줄은 `Misplaced`다.
- 종료 코드 규칙은 그대로다.

**2. 끊긴 판정 줄(3b)에서 한 일**
- 걷기를 끊는 끝(`Control::cutting`)이 선 부분의 돌지 않는 판정 줄을 그 끝의 미평가로 쓴다(`walk::cut_part`, `leave_all`).
  - 끊는 끝은 실행의 끝, 또는 걷기가 이어질 때 온 뒤의 끝이다.
- 쓰는 줄의 범위:
  - 파일 준비·준비·본문의 프레임마다, 안쪽부터.
  - 준비를 끊으면 watch 줄과 본문 줄까지.
  - 본문을 끊으면 정해지지 않은 무장 watch까지.
  - watch를 무장하던 테스트를 끊으면 watch 줄과 본문 줄.
- 앞선 실패나 오류가 있으면 그 이유와 막은 줄을 따른다(FX-ENG2와 같은 규칙). 디버거에 잡힌 실패, 스트림이 낸 오류나 위반, 그 순간의 읽기를 기다리던 실패가 그렇다.
- 접기는 그 줄을 끝의 줄이 준비·본문을 끊은 뒤에만 받는다. 끝의 줄은 `stop`, `run_end`, 판 3의 `control_lost`다.
- 포트 상실이 끊은 줄은 범위 밖이라 쓰지 않는다(요청 1).

**변이 확인.** 돌려서 확인하고 되돌렸다. 작업 트리는 커밋과 같다.
- `say_end`가 뒤의 끝을 쓰지 않게 함 → `fx_eng5` 3개 실패.
- `leave_all`의 끊은 줄을 끔 → `fx_eng5` 4개와 `positions::failed_setup_and_interrupted_setup_…` 실패.
- 이름 붙은 비상을 무시함(모든 비상을 `run_error`로 받음) → 실패 12개. `fx_eng5` 6개, FX-END `fx_end` 5개, `positions` 1개다. 뒤의 `run_error` 줄이 더 서기 때문이다.
- `cut_part`가 앞선 멈춤을 보지 않게 함 → `a_failure_before_the_end_…` 실패.
- 불일치의 `not_run`을 불일치 철자로 되돌림 → `a_mismatch_in_the_cleanup_…` 실패.
- 정지의 무장 중 줄을 끔 → `the_lines_of_a_test_cut_while_its_watches_arm_…` 실패.
- "걷기가 이어짐"에서 안전 순서 조건을 뺌 → `the_same_end_is_said_once_…` 실패.
- 접기 변이:
  - `run_end`가 끊음을 표시하지 않게 함 → 기록 `cut_lines` 2개 실패.
  - 같은 이유 둘째 줄 검사를 끔 → `a_later_end_is_a_fact_…` 실패.
  - `control_lost`의 판 3 조건을 판 1로 낮춤 → `a_cut_line_has_no_place_…` 실패.

**바꾼 기존 시험과 도구**
- `hbs_engine` `tests/stage_three/positions.rs`의 `failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`: 준비를 끊은 제어 상실 뒤 5행이 `not_evaluated(control_lost)`이고 막은 줄은 없다. 포트 상실은 지금처럼 줄이 없다.
- `tests/stage_three/fx_eng1.rs`: `Drive::simulated_imaged`를 더했다. `simulated_in`이 그것을 부른다.
- `hbs_schema` `tests/label`: 철자 표와 판정 25개.
- `hbs_cli` `tests/fx_end`: 기존 시험에 19행의 단정을 더했다. 새 `mod` 줄은 없다.

## 수용 기준별 근거

**공통 4절**
1. 위 표다. 시험은 모두 핵심 gate의 선택에서 돈다.
2. 계약 문서를 같은 커밋에서 고쳤다. 파일 끝에 붙인 절은 없다.
   - `hbs_engine.md`: 17.12.2의 두 문장. 새 17.12.3은 17.13 앞이다.
   - `hbs_record.md`: 2절 표면(`cut_line`, `of_cut_line`), 「끝 자체를 적는 줄」의 두 문장. 새 하위 절 「끝이 끊은 판정 줄과 뒤의 끝」은 「내보내기 판 2」 앞이다.
   - `hbs_schema.md`: 표면과 7절 철자 표.
   - `hbs_wire.md`: 새 8.4. 9절 앞이다.
   - `hbs_cli.md`: 7.2의 `NotEvaluated` 행. 새 7.8은 8절 앞이다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다.
4. 핵심 gate PASS.

**지시 기준 1.** `fx_eng5::a_make_safe_in_the_cleanup_of_a_first_stop_is_said_and_fails_the_cleanup`. 시뮬레이터와 연습 세션 각각에서 돌린다: `wait`(7행)에서 첫 정지, 정리의 `main.off`(10행)에서 "안전 상태로".
- 줄: `stop`(7행)과 `run_end`(`safety_requested`, 10행, `teardown`)가 둘 다 테스트를 떠나기 전에 있다. `run_error` 줄은 없다.
- 접기: `중단`, `stopped=Stop`, `cut_by=Stopped`, 정리 실패 `safety_requested`(10행), `ends=[safety_requested]`.
- 종료 코드: 2. 연습에서 끝 상태가 확인되지 않으면 4.

**지시 기준 2.** `fx_eng5::the_lines_an_end_cut_in_the_body_are_not_evaluated_for_it`. 안전 상태로와 절전은 시뮬레이터와 연습, 일시 정지 만료는 연습에서 돈다.
- 8행 `expect`와 닫지 않은 4행 watch가 `not_evaluated(<끝>)`이다. `run_end` 뒤, 테스트를 떠나기 전에 선다.
- 접으면 `중단(<끝>)`이고 검사는 0이다.

**지시 기준 3.**
- 판 1·2와 FX-STOP·FX-ENG4·FX-END 기준 기록의 접기 시험은 그대로 돈다. 그 바이트는 바꾸지 않았다.
  - 기록: `tests/stop`, `ends`, `run_end`, `fold`
  - 전송: `stop_lines`, `end_lines`, `run_end_lines`
  - 명령줄 기준 시나리오
- 새 판 3 손 기준은 새 파일이다:
  - `fixtures/s7/ends/cut-lines.run.jsonl`, `.csv`, `.xml`
  - `fixtures/s7/ends/stop-then-make-safe.run.jsonl`, `.csv`, `.xml`

## 설계 결정과 이유

**뒤의 끝의 줄**
- "남은 절차를 건너뛰게 하면"을 "그 끝이 왔을 때 걷기가 이어지고 있었는가"로 정했다.
  - `Run::say_end`가 본다: 걷는 중이고, `Run::safety`가 없고, 시뮬레이터 안전화 표시가 없다.
  - 다른 첫 끝은 곧바로 안전 순서로 가므로, 뒤의 끝이 더 건너뛰게 하는 것이 없다.
- 줄은 FX-END처럼 받아들일 때 이유와 시각만 둔다. 실제로는 걷기가 서 있는 자리에서 쓴다: `advance` 머리, `begin_scoped_safety`, `cut_walk`, `mismatched`.
- 그래서 정리 중의 뒤의 끝은 `teardown` 위치를 가지고, 접기가 정리 실패로 읽는다.

**이름 붙은 비상(`Run::emergency_end`)**
- `begin_scoped_safety`는 모든 비상에 `run_error`를 더했다. 뒤의 끝을 세자 "안전 상태로" 뒤에 `run_error` 줄이 하나 더 섰다.
- 끝을 받아들이는 열세 자리가 비상을 세울 때 그 끝을 곁에 둔다. 비상과 함께 세우고 함께 거둔다.
- 이름 없는 비상만 `run_error`다. 첫 끝의 동작은 전과 같다.

**끊는 끝(`Control::cutting`)**
- 끊긴 줄의 이유는 그 부분을 실제로 끊은 끝이다.
- `not_run`의 이유는 지금처럼 실행의 끝이다.

**`cut_part`**
- `run_stop`처럼 프레임마다 줄과 `leave`를 번갈아 쓴다. 접기의 자리 규칙이 그 차례를 바란다.
- 앞선 멈춤의 차례는 정지 경로와 같다.
- `on fail continue`의 실패는 그 step의 프레임에만 적용한다.
- 걷기가 끝나므로 이름 칸(slot)은 바꾸지 않는다.
- `run_stop`에서 `not_evaluated_reason`과 `test_lines`를 떼어 함께 쓴다. 동작은 같다.

**watch**
- 사람의 첫 정지는 watch를 정상으로 닫는다. 정지 밖의 끝은 닫지 않는다. 그래서 정해지지 않은 무장 watch가 끊긴 줄이다.

**포트 상실 제외**
- 쓰면 1·2단계 기준 기록과 그것을 견주는 `hbs_cli` 시험이 바뀐다. 이 꾸러미의 범위 밖이다.
- 엔진은 쓰지 않는다. `leave_all`에 명시한 예외이고 문서에도 적었다.
- 접기도 그 줄에 자리를 주지 않는다. 처음에 둔 자리는 `hbs_record` 속성 시험(`a_well_formed_record_folds_by_the_rules_of_its_lines`)이 반례를 찾아 지웠다. 포트 상실 뒤 준비의 미평가 줄이 준비 실패를 세우지 않는 반례다.

**판 가르기**
- `control_lost` 줄은 판 3에서만 끊음을 표시한다.
- 별도의 판 검사는 이것과 겹쳐서 변이가 잡히지 않았다. 그래서 지웠다.

**손 기준 기록**
- 1단계 `pass.hbt`를 썼다. `wait`(11행) 뒤에 판정 줄(12행)이 있어서다.
- 머리는 `make-safe`의 꼴에 `pass`의 다이제스트를 넣었다.
- 1~22행은 1단계 기준 기록에서 옮겼다. 나머지 줄과 CSV·XML은 손으로 썼다.

**화면 라벨**
- 새 낱말은 없다.
- 이유는 FX-ENG4의 끝 라벨이고, 판정 낱말은 ux 3의 `미평가`/`Not evaluated`다.

**곁의 변화(같은 규칙)**
- 두 번째 정지가 첫 정지가 처리되기 전에 걷기를 끊는 경우가 있다. 이때 남은 줄이 이제 `not_evaluated(stopped)`로 선다.
- FX-STOP 손 기준의 내보내기는 바뀌지 않았다. gate의 명령줄 시험이 통과했다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1972 file(s) from 45 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 713 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택:
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_engine, hbs_record, hbs_schema, hbs_wire
  - 범위의 크레이트 항목: 위 다섯과 hbs_simhost, hbs_engine_client, hbs_run_store
  - 바뀐 fixture를 읽는 크레이트: hbs_wire
  - 풀리지 않은 읽는 쪽: hbs_bench
- 결과: 시험 2008개 통과, 실패 0.
- 커밋과 같은 트리로 돌렸다. 로그는 `D:\hbstudio-wt\n2\target\eng5-gate3.log`다.
- 앞선 실패 둘:
  - gate1: clippy. 전송 시험 도우미에 `unwrap`이 있었다.
  - gate2: 위의 속성 시험.

## 계약과 다른 점, 남은 것

1. **포트 상실이 끊은 판정 줄은 여전히 없다.** 범위는 `port_lost` 흐름으로 떠난다. 철자는 있으나 접기에서 자리가 없다(요청 1).
2. **watch를 닫는 중(`TestAt::Disarm`)에 온 끝.** 위치가 없어 닫기가 끊긴 watch 줄을 쓰지 않는다. 두 번째 정지도 같다(요청 3).
3. **해제 중에 온 뒤의 끝.** 위치 없는 `run_end`라서 정리 실패로 세지 않는다. 두 번째 정지와 같은 규칙이다.
4. **명령줄 결과 줄.** 끊긴 줄은 막은 줄이 없어 지금 결과 줄에 나오지 않는다. 낱말은 7.8절에 있다.
5. **G 차선.**
   - `hbs_runs::verdict_text_in`이 새 이유를 `이 버전이 모르는 값 <철자>`로 보인다.
   - 와일드카드 갈래라 컴파일은 깨지지 않는다고 grep으로 확인했다. N 차선이라 G 크레이트는 짓지 않았다(요청 2).
6. **소유자 확인 필요.** 없음.

**새 루트 fixture**(손으로 씀)
- `fixtures/s7/ends/cut-lines.{run.jsonl,csv,xml}`
- `fixtures/s7/ends/stop-then-make-safe.{run.jsonl,csv,xml}`

바꾼 기존 fixture는 `fixtures/README.md` 하나다.

## 의존성과 lock 변경

- 없음.
- 보호 경로는 바꾸지 않았다. 새 철자는 값이라 `wire-fields.txt`·`wire-keys.txt`가 그대로다.

## 리드에게 요청

1. **포트 상실이 끊은 판정 줄(3b의 남은 몫).** 엔진이 쓰게 하면 다음을 함께 바꿔야 한다. 계약 변경 꾸러미가 적당하다.
   - `walk::leave_all`의 `PortLost` 예외를 지운다.
   - 접기가 `fault port_lost` 뒤에 그 줄의 자리를 준다.
   - 2단계 기준 기록: `fixtures/s2/runs/a_sim_lost.run.jsonl`, `stream_faults.run.jsonl`(44행).
   - `hbs_cli` 시험: `tests/scenarios/peer.rs`(`sim_lost`), `tests/streams/`(`stream_faults`).
   - `hbs_record`: `src/fixtures`(`events_sim_lost`, `events_stream_faults`와 결과), 속성 시험 모형(`tests/properties`).
   - `hbs_engine`: `tests/replay`, `tests/scenarios`.
   - 1단계 `fixtures/s1/runs/sim_lost.run.jsonl`은 판 1이라 새 철자가 설 수 없다. 머리만 바꿔 견주는 시험에는 따로 판 3 기준이 필요하다.
2. **FX-UI3.** `hbs_runs::verdict_text_in`의 `NotEvaluated` 갈래에 끝의 낱말을 더한다. `not_run_text_in` 표와 같은 낱말이고, `hbs_cli.md` 7.8절에 있다. 결과 보기의 끝의 줄은 뒤의 끝도 보인다.
3. **판단 필요(선택).** watch를 닫는 중의 끝에도 위치와 끊긴 줄을 줄지.
4. **문서 2차.** 설명서에 뒤의 끝의 줄(정리 실패)과 `미평가(<끝>)`를 적는다.

REPORT FX-ENG5 5dfd7d45af2095c13f2cb2da8603ccfae9d56f77 gate=PASS
