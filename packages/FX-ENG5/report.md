# FX-ENG5 보고
- rev: 16 | package: FX-ENG5 | status: done
- branch: pkg/FX-ENG5 | commit: 3384a84a2c671c57b83270690a901dbf7e503a02 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- base: 28ed0dadc6ea4e6717340b9aaab616e2e4935e8c(수정 회차 1. 보고했던 커밋 5dfd7d45 위에 병합 커밋을 더했고, 그 커밋은 다시 쓰지 않았다)

## 변경 요약

### 수정 회차 1: 결함마다 한 일

**F1 [주요] FX-CLI5와의 병합 충돌: 고침.**
- 허락받은 대로 main `28ed0dad`를 이 가지에 `git merge`로 합쳤다. 충돌은 이 worktree에서 풀었다.
- 병합 커밋: `3384a84a`.
- 자동으로 합쳐진 파일: `output.rs`, `hbs_cli.md`, `hbs_record.md`, `fixtures/README.md`.
- 충돌 난 파일은 둘이다.
  - `crates/hbs_wire/tests/hbs_wire.rs`
    - 모듈 줄은 이미 둘 다 살아 있었다(`cut_lines`, `path_kinds`).
    - 충돌은 머리 주석 한 문장이었다. FX-END, FX-CLI5(`path_kind`), FX-ENG5를 그 차례로 함께 적었다.
  - `docs/interfaces/hbs_wire.md`
    - FX-CLI5의 8.4(머리 입력의 경로 종류)는 main 그대로 8.4로 두었다.
    - 이 꾸러미의 절은 그 뒤 8.5(끝이 끊은 판정 줄)로 다시 매겼다.
    - 그 절을 가리키던 곳은 `crates/hbs_wire/tests/cut_lines/mod.rs` 머리 주석 하나다. 8.5로 고쳤다.
    - `hbs_cli.md`에서 "8.4절"이라 적은 다른 곳은 모두 FX-CLI5의 8.4이거나 `hbs_cli.md` 자신의 8.4라 그대로 맞다.
- 다른 계약 문서는 절 번호가 겹치지 않는다.
  - `hbs_cli.md`: FX-CLI5는 7.5.1, 이 꾸러미는 7.8.
  - `hbs_record.md`: FX-CLI5는 「기록 판 3: 입력 경로의 종류」, 이 꾸러미는 「끝이 끊은 판정 줄과 뒤의 끝」.
  - `hbs_engine.md`: 17.12.3은 이 꾸러미만 고친다.
- 코드 명령 호스트를 옮긴 일(`packs/command/host.rs`, `sim_commands.rs` 삭제): 이 꾸러미의 시험은 그 자리에 기대지 않아 맞출 것이 없었다.
- 합친 뒤 확인:
  - `git merge-tree --write-tree 28ed0dad HEAD`는 충돌 없이 끝난다(종료 0). `28ed0dad`는 HEAD의 조상이다.
  - 지시한 시험은 모두 핵심 gate에서 돌고 통과했다.

| 시험 | 개수 |
|---|---|
| `hbs_wire` `path_kinds` | 4 |
| `hbs_wire`·`hbs_record` `cut_lines` | 6 |
| `hbs_wire` `pin` | 9 |
| `hbs_cli` `fx_end` | 1 |
| `hbs_cli` `headers` | 10 |

### 첫 회차의 변경(그대로)

**항목마다 한 일**(공통 규칙 5절)

| 항목 | 한 일 | 시험 | 잡는 변이(고치기 전 코드에서 실패) |
|---|---|---|---|
| 3a·판단 1: 두 번째 끝 | **고침.** 아래 「3a에서 한 일」 | 엔진 `stage_three::fx_eng5::`<br>- `a_make_safe_in_the_cleanup_of_a_first_stop_is_said_and_fails_the_cleanup`(시뮬레이터·연습)<br>- `the_same_end_is_said_once_and_an_end_that_skips_nothing_has_no_line`<br>- `a_mismatch_in_the_cleanup_of_a_first_stop_is_said_and_leaves_the_stop_as_the_end`<br>기록 `cut_lines::a_later_end_is_a_fact_and_fails_the_cleanup_it_skipped`<br>전송 `cut_lines::the_reference_record_of_a_make_safe_in_the_cleanup_of_a_stop` | 옛 엔진은 뒤의 끝에 줄이 없었다. 첫 정지의 정리를 "안전 상태로"가 건너뛰어도 정리 실패 없이 접혔다 |
| 3b·판단 2: 끊긴 판정 줄 | **고침(포트 상실 밖).** 아래 「3b에서 한 일」 | 엔진 `fx_eng5::`<br>- `the_lines_an_end_cut_in_the_body_are_not_evaluated_for_it`<br>- `the_lines_an_end_cut_in_a_setup_are_not_evaluated_for_it_and_fail_no_setup`<br>- `the_lines_of_a_test_cut_while_its_watches_arm_are_not_evaluated_for_the_end`<br>- `a_failure_before_the_end_keeps_its_reason_for_the_lines_it_stopped`<br>기록 `cut_lines::the_lines_an_end_cut_are_not_evaluated_for_it_after_its_line`, `a_cut_line_has_no_place_without_its_end_before_it`<br>전송 `cut_lines::the_line_an_end_cut_reads_and_writes_as_its_hand_bytes`, `the_reference_record_of_a_make_safe_that_cut_a_check`<br>명령줄 `fx_end::an_identity_mismatch_that_cut_the_last_test_is_shown_folded_and_exported`(실제 `hbs.exe`·`hbs-sim.exe`, 19행) | 옛 엔진은 끊긴 줄을 쓰지 않았다. 옛 스키마와 접기는 그 철자를 읽지 못했다 |
| 판단 3: 판 | **고침.** 판 3의 철자로 더했다. 판 1·2에서는 `Misplaced`다. `port_lost`는 어느 판에서도 자리가 없다 | 기록 `cut_lines::a_cut_line_has_no_place_without_its_end_before_it` | - |
| 판단 4: 명령줄 낱말 | **고침.** `not_evaluated_in`을 두고 7.6절 표의 끝 낱말을 쓴다: `미평가(안전 상태로)` / `Not evaluated (Make safe)`. 낱말 표는 `end_word_in` 하나다 | `output::tests::every_end_has_its_word_for_the_lines_it_cut` | 옛 코드는 새 이유에서 `unreachable!`에 닿았다 |
| 같은 규칙의 틈: 정지가 watch 무장을 끊을 때 | **고침.** 이제 `not_evaluated(stopped)`다 | `fx_eng5::the_lines_of_a_test_cut_while_its_watches_arm_…`(정지 사례) | 옛 걷기는 그 줄을 쓰지 않았다 |
| 3a에 딸림: 뒤의 신원 불일치의 `not_run` | **고침.** 실행의 끝(먼저 온 끝)을 쓴다 | `fx_eng5::a_mismatch_in_the_cleanup_…` | 옛 코드는 `not_run(identity_mismatch)`였다 |

**3a에서 한 일**
- `Control`은 실행의 끝 뒤에 받아들인 끝을 한 번씩 둔다.
- 그 끝이 왔을 때 걷기가 이어지고 있었으면(첫 정지, 정리 중의 제어 상실) 그 끝의 `run_end` 줄을 쓴다.
- 앞 끝의 안전 순서가 이미 진행 중이었으면 줄이 없다. 같은 끝은 한 번이다.
- 비상을 세운 자리가 그 끝의 이름을 함께 둔다(`emergency_end`). 그래서 이름 없는 비상만 `run_error`다.
- 접기:
  - 테스트의 이유(`cut_by`)는 첫 끝이다.
  - 뒤의 끝은 `RunResult::ends`에 사실로 남는다.
  - 정리에 선 뒤의 끝은 정리 실패다.
  - 같은 이유의 `run_end` 둘째 줄은 `Misplaced`다.

**3b에서 한 일**
- 걷기를 끊는 끝(`Control::cutting`)이 선 부분의 돌지 않는 판정 줄을 그 끝의 미평가로 쓴다(`walk::cut_part`, `leave_all`).
- 대상: 파일 준비, 준비, 본문의 줄, 무장한 watch의 줄, 무장 중이던 watch와 본문의 줄.
- 앞선 실패나 오류가 있으면 그 이유를 따른다(FX-ENG2와 같다).
- 접기는 끝의 줄(`stop`, `run_end`, 판 3의 `control_lost`) 뒤에서만 받는다.

**변이 확인(첫 회차에 돌려서 확인)**

| 변이 | 실패한 시험 |
|---|---|
| 뒤의 끝을 쓰지 않음 | `fx_eng5` 3개 |
| 끊긴 줄을 끔 | `fx_eng5` 4개, `positions` 1개 |
| 이름 붙은 비상을 무시함 | `fx_eng5` 6개, `fx_end` 5개, `positions` 1개 |
| 앞선 멈춤을 보지 않음 | `a_failure_before_the_end_…` |
| 불일치의 `not_run`을 불일치 철자로 되돌림 | `a_mismatch_…` |
| 정지의 무장 중 줄을 끔 | `the_lines_of_a_test_cut_while_its_watches_arm_…` |
| "걷기가 이어짐"에서 안전 순서 조건을 뺌 | `the_same_end_is_said_once_…` |
| 접기: `run_end`가 끊음을 표시하지 않음 | 기록 `cut_lines` 2개 |
| 접기: 같은 이유 둘째 줄 검사를 끔 | `a_later_end_…` |
| 접기: 판 3 조건을 판 1로 낮춤 | `a_cut_line_has_no_place_…` |

**바꾼 기존 시험과 도구**
- `hbs_engine` `positions::failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`: 기대를 `not_evaluated(control_lost)`로 바꿨다.
- `fx_eng1.rs`: `Drive::simulated_imaged`를 더했다.
- `hbs_schema` `tests/label`: 철자 표와 판정을 25개로 늘렸다.
- `hbs_cli` `tests/fx_end`: 19행의 단정을 더했다.

## 수용 기준별 근거

- **공통 4절 1~4.**
  - 시험은 위 표와 같다. 모두 핵심 gate의 선택에서 돈다.
  - 계약 문서는 같은 커밋에서 고쳤고, 파일 끝에 붙인 절은 없다.
    - `hbs_engine.md`: 17.12.2, 17.12.3
    - `hbs_record.md`: 표면과 「끝이 끊은 판정 줄과 뒤의 끝」
    - `hbs_schema.md`
    - `hbs_wire.md`: 8.5(이 회차에 8.4에서 다시 매김)
    - `hbs_cli.md`: 7.2, 7.8
  - 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.
  - 핵심 gate PASS.
- **지시 기준 1.** `fx_eng5::a_make_safe_in_the_cleanup_of_a_first_stop_is_said_and_fails_the_cleanup`(시뮬레이터와 연습).
  - `stop` 줄(7행)과 `run_end`(`safety_requested`, 10행 `teardown`)가 둘 다 있다.
  - 정리 실패 `safety_requested`가 남는다.
  - 테스트는 `중단`, `cut_by=Stopped`다.
  - 종료 코드는 2이고, 미확인이면 4다.
- **지시 기준 2.** `fx_eng5::the_lines_an_end_cut_in_the_body_are_not_evaluated_for_it`.
  - 대상 끝: 안전 상태로와 절전은 시뮬레이터와 연습에서, 일시 정지 만료는 연습에서.
  - 8행 `expect`와 4행 watch가 `not_evaluated(<끝>)`이고, `run_end` 뒤, 테스트를 떠나기 전에 선다.
  - `중단(<끝>)`으로 접히고 검사 수는 0이다.
- **지시 기준 3.**
  - 판 1·2와 FX-STOP·FX-ENG4·FX-END 기준 기록의 접기 시험은 그대로이고, 기준 기록의 바이트도 그대로다.
  - 새 판 3 손 기준은 새 파일이다: `fixtures/s7/ends/cut-lines.*`, `stop-then-make-safe.*`.

## 설계 결정과 이유

첫 회차 그대로다.
- 뒤의 끝은 "그 끝이 왔을 때 걷기가 이어지고 있었는가"로 저울질한다. 판단은 `Run::say_end`가 한다.
- 비상에 끝의 이름을 함께 둔다(`emergency_end`). 뒤의 끝을 세면 "안전 상태로" 뒤에 `run_error` 줄이 하나 더 서는 것을 막는다.
- 끊긴 줄의 이유는 그 부분을 실제로 끊은 끝이다(`Control::cutting`). `not_run`의 이유는 실행의 끝이다.
- `cut_part`는 `run_stop`처럼 줄과 `leave`를 번갈아 쓴다. 앞선 멈춤의 차례도 정지 경로와 같다.
- watch를 닫는 중(`Disarm`)과 해제 중에는 끝의 위치가 없다. 두 번째 정지와 같은 규칙이다.
- 포트 상실은 1·2단계 기준 기록이 범위 밖이다. 그래서 엔진도 쓰지 않고 접기도 자리를 주지 않는다. 자리를 두면 속성 시험이 반례를 찾았다.
- 판 가르기는 `control_lost`가 판 3에서만 끊음을 표시하는 것 하나로 한다.
- 손 기준은 1단계 `pass.hbt`로 썼다. 1~22행은 1단계 기준 기록의 줄이고, 나머지 줄과 보고는 손으로 썼다.
- 새 화면 낱말이나 상태 낱말은 없다.
- 곁의 변화: 두 번째 정지가 첫 정지가 처리되기 전에 걷기를 끊는 경우에도 남은 줄이 `not_evaluated(stopped)`로 선다.

수정 회차에서 정한 것:
- 절 번호: main에 먼저 들어간 FX-CLI5의 8.4는 그대로 두고, 이 꾸러미의 절을 8.5로 옮겼다. 이미 병합된 main의 문서와 시험이 FX-CLI5의 8.4를 가리키기 때문이다(`hbs_cli.md` 7.5.1, `hbs_record.md`).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1976 file(s) from 45 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 715 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택:
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_engine, hbs_record, hbs_schema, hbs_wire.
  - 범위의 크레이트 항목: 위 다섯과 hbs_simhost, hbs_engine_client, hbs_run_store.
  - 바뀐 fixture를 읽는 크레이트: hbs_wire.
  - 풀리지 않은 읽는 쪽: hbs_bench.
- 시험 2019개가 통과했고 실패는 0이다.
- 커밋 `3384a84a`와 같은 작업 트리로 돌렸다. 로그는 `D:\hbstudio-wt\n2\target\eng5-r2-gate.log`다.

## 계약과 다른 점, 남은 것

첫 회차 그대로다.
1. 포트 상실이 끊은 판정 줄은 여전히 기록에 없다(요청 1).
2. watch를 닫는 중의 끝은 닫기가 끊긴 watch 줄을 쓰지 않는다. 두 번째 정지와 같다(요청 3).
3. 해제 중의 뒤의 끝은 위치가 없어 정리 실패로 세지 않는다. 두 번째 정지와 같다.
4. 끊긴 줄은 막은 줄이 없어 지금 명령줄 결과 줄에 나오지 않는다. 낱말은 7.8절에 있다.
5. G 차선 `hbs_runs::verdict_text_in`은 새 이유를 `이 버전이 모르는 값 <철자>`로 보인다.
   - 와일드카드 갈래라 컴파일은 깨지지 않는다(grep으로 확인).
   - N 차선이라 G 크레이트는 짓지 않았다(요청 2).
6. 소유자 확인 필요: 없음.

새 루트 fixture는 손으로 썼다: `fixtures/s7/ends/cut-lines.{run.jsonl,csv,xml}`, `stop-then-make-safe.{run.jsonl,csv,xml}`. 바꾼 기존 fixture는 `fixtures/README.md`다.

## 의존성과 lock 변경

- 없음.
- 보호 경로는 바꾸지 않았다. 병합으로 들어온 FX-CLI5의 `tools/policy/wire-fields.txt` 변경은 main의 것이고, 이 꾸러미가 고친 것이 아니다.

## 리드에게 요청

1. **포트 상실이 끊은 판정 줄.** 계약 변경 꾸러미로 다루기를 바란다. 엔진 예외를 지우고 접기에 자리를 주면 함께 바뀌는 것:
   - 2단계 기준 기록 `fixtures/s2/runs/a_sim_lost.run.jsonl`, `stream_faults.run.jsonl`
   - `hbs_cli` `tests/scenarios/peer.rs`, `tests/streams/`
   - `hbs_record` `src/fixtures`와 속성 시험 모형
   - `hbs_engine` `tests/replay`, `tests/scenarios`
   - 1단계 판 1 기준 `sim_lost`를 머리만 바꿔 견주는 시험에는 따로 판 3 기준이 필요하다.
2. **FX-UI3.** `hbs_runs::verdict_text_in`의 `NotEvaluated`에 끝 낱말을 더해 주기 바란다(`hbs_cli.md` 7.8절). 결과 보기는 뒤의 끝의 줄도 보인다.
3. **판단 필요(선택).** watch를 닫는 중의 끝에도 위치와 끊긴 줄을 줄지.
4. **문서 2차.** 설명서에 뒤의 끝의 줄과 `미평가(<끝>)`를 적는다.

REPORT FX-ENG5 3384a84a2c671c57b83270690a901dbf7e503a02 gate=PASS
