# FX-END 보고
- rev: 16 | package: FX-END | status: done
- branch: pkg/FX-END | commit: 5fb92cf8d31a7d1b7a426f8b64976975c6d4c190 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**항목마다 한 일**(공통 규칙 5절).

| 항목 | 한 일 | 시험 | 잡는 변이(고치기 전 코드에서 실패) |
|---|---|---|---|
| 판단 1·2: 끝 자체를 적는 줄, `중단(끝)`, 종료 2 (FX-ENG4 요청 1) | **고침.** <br>- 기록 판 3에 새 줄 종류 `run_end` {`reason`, `step`?, `at`, `clock`}을 더했다. 정지 줄과 같은 꼴이고, 이유는 `NotRunReason` 철자다.<br>- 엔진은 실행의 첫 끝이 자기 줄이 없는 끝이면 그 줄을 한 번 쓴다.<br>- 접기:<br>  - 준비·본문의 끝은 테스트를 `Aborted`로 끊는다. 그 끝의 이유는 새 필드 `TestResult::cut_by`에 둔다.<br>  - 정리의 끝은 정리 실패이고, 그 철자로 남는다.<br>  - `run_end` 줄이 있으면 종료 2다.<br>- 결과 줄은 `중단(<끝>)`과 끝의 줄 `[<단계>] <끝>: <위치>`다. JUnit·CSV의 이유와 `[run]`도 그 끝이다 | 엔진 `stage_three::fx_end::*` 여덟(아래). 기록 `run_end::*` 여섯. 전송 `run_end_lines::*` 셋. 명령줄 `fx_end::an_identity_mismatch_that_cut_the_last_test_is_shown_folded_and_exported`, `output::tests::an_end_that_cut_the_last_test_is_its_reason_and_has_its_line`. 바꾼 기대 `stage_two::guard::a_mismatched_identity_stops_the_run` | 옛 코드에는 그 줄이 없었다. 끊긴 테스트는 판정 없음이나 통과로 접혔고 종료는 0이었다. 돌려서 확인한 것:<br>- 엔진이 줄을 쓰지 않게 하면 엔진 끝 시험 일곱과 `guard` 하나가 실패한다.<br>- 접기의 `aborted`와 종료 조건을 빼면 기록 `run_end` 시험 다섯이 실패한다.<br>- 손 기준 기록에서 `run_end` 줄만 빼면 판정 없음·종료 0으로 접힌다. `the_reference_record_of_a_make_safe_that_cut_the_last_test`가 이것도 단정한다 |
| 판단 3: `let`의 걷기 시험 (FX-ENG4 요청 2, FX-SIMCMD 남은 것) | **시험을 더함.** 시뮬레이션의 `host_only` 코드 명령으로 `let s = call acme.speed …`와 `let w = $s`를 걷기로 돌린다. `let` 줄 둘의 원천(`command`, `from`), 값, 출처, 구간을 본다. FX-SIMCMD의 둘째 테스트에도 같은 단정을 더했다 | 엔진 `stage_two::fx_end::a_command_output_and_its_copy_leave_their_let_lines_through_the_walk`. 명령줄 `fx_simcmd::a_host_only_code_command_runs_to_its_verdict_and_record`(`assert_named_and_copied`, 실제 호스트) | FX-ENG4 전의 걷기는 이 두 줄을 쓰지 않았다(값이 기록에 없었다). 지금 코드는 이미 맞게 돌므로, 이 동작을 지키는 시험이다 |
| 판단 4: 낡은 문장 (FX-SIMCMD 요청 1) | **고침.** `hbs_engine.md` 「시뮬레이션 세션의 `host_only` 코드 명령」의 호스트 항목이 `hbs_cli.md` 「시뮬레이션 실행의 `host_only` 코드 명령」 절을 가리킨다. `fixtures/README.md`에 `s8/multi_profile`, `s9/sim_command` 절을 더했다 | 문서 | - |
| 판단 5, FX-DOC1 6c: 끝 상태 영어 | **고침.** `Commanded (unconfirmed)`를 ux 3의 `Commanded (unverifiable)`로 바꿨다. 두 언어로 시험할 수 있게 `end_state_in`을 더했다 | `output::tests::every_end_state_has_its_fixed_word_in_both_languages` | 옛 글은 영어 단정에서 실패한다 |
| 판단 5, FX-DOC1 6e: 사전 점검 거부 고정 어휘 | **요청(범위 밖).** 그 줄은 `src/load_text.rs`의 `refusal_spelling_in`이 짓는다. 부르는 곳은 `src/run.rs`, `bench/execute.rs`, `session.rs`다. 모두 범위(`output.rs`, `text.rs`) 밖이다. 리드에게 요청 1 | - | - |
| 판단 5: `hbs_record.md` 「내보내기 판 2」의 `<property>` 문장 | **고침.** `dut`, `dut_digest`, `dut_model`이 `<properties>` 안의 `<property>` 요소라고 적었다 | 문서(손 기준 xml이 그 꼴) | - |
| 판단 6: 벤치 사건 증거의 이른 쪽 (FX-BENCH 요청 3) | **고침.** 공통 계수기가 검증되지 않은 벤치에서, 지연 없는 창의 줄이 동작을 보낸 뒤에 받은 항목은 이른 쪽이 보낸 순간이다.<br>- 창이 열렸으면 `js`다.<br>- 창이 열리기 전이면 엔진이 보낸 순간이다.<br>- 보내기 전에 받은 항목은 지금처럼 장벽의 끝이다.<br>`hbs_engine.md` 16.4의 E3와 이름 붙은 예외를 고쳤다. FX-BENCH 시험의 기대를 통과로 바꿨다 | 엔진 `stage_three::fx_end::an_event_received_after_the_send_is_evidence_from_the_send`, `an_event_received_before_the_send_is_no_evidence_of_its_window`(지키는 시험). 명령줄 `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`(실제 `hbs-driver-std.exe`): 통과, 증거의 시작이 `START`의 `t.start`, 종료 0 | 새 갈래를 끄면 앞의 엔진 시험이 `판정 불가(가장자리에 걸침)`로 실패한다(돌려서 확인). 명령줄 시험은 옛 엔진에서 판정 불가·종료 1이었다 |
| 판단 7: 걸린 교환이 없을 때의 `Stream` (FX-BENCH 수정 회차 요청 1) | **고침.** `run.rs`의 `streamed`에서, `pending`이 `Nothing`일 때 엔진 오류(`lost_place`)를 내던 검사를 지웠다. 그 메시지는 `event` 줄로 남고 줄 판정 규칙대로 다룬다. `hbs_engine.md` 16.3에 적었다 | 엔진 `stage_three::fx_end::a_message_while_no_exchange_is_outstanding_is_written_and_judged`. 재생하는 연습 호스트 `Drive`에서 `main.on`이 통전 기록부 쓰기를 기다리는 동안 CAN 프레임이 오고, 공통 계수기는 없다 | 옛 검사를 되살리면 엔진이 입력을 거부해 시험이 패닉한다(돌려서 확인) |

**엔진 끝 시험** (`hbs_engine` `tests/stage_three/fx_end.rs`)

테스트가 하나뿐이라 끝이 마지막 테스트를 끊는다. 각 시험이 보는 것:
- `run_end` 줄 하나와 그 이유, 위치(줄과 경로), 시각, 시계
- 그 줄이 테스트의 `leave` 앞에 있음, `not_run` 없음
- 접기: `Aborted`, `cut_by`, `stopped` 없음
- 종료 코드: 2, 연습 세션의 끝 상태가 미확인이면 4
- `export`의 JUnit `error type="aborted" message="<철자>"`, `[run]`의 철자, CSV의 같은 행

시험 목록:
- `a_make_safe_and_a_suspend_that_cut_the_last_test_are_said_and_are_its_reason`: 안전 상태로와 절전을 시뮬레이터와 연습에서 각각
- `an_expired_pause_that_cut_the_last_test_is_said_and_is_its_reason`: 연습 세션만(시뮬레이터의 일시 정지에는 한계가 없다). 시각은 한계의 순간
- `an_unstored_safe_plan_that_cut_the_last_test_is_said_and_is_its_reason`: 시뮬레이터의 해제 계획
- `an_error_that_ended_the_run_in_the_last_test_is_said_and_is_its_reason`: 연습 세션의 통전 기록부 쓰기 실패(`run_error`)
- `an_identity_mismatch_that_cut_the_last_test_is_said_and_is_its_reason`: `ecu_a` 쌍둥이
- `an_expired_idle_limit_is_said_without_a_place`: 유휴 한계는 실행이 시작하면 거두어지므로 시작에서만 끝낸다. 위치 없는 줄, 테스트는 `not_run`, 종료 2
- `a_make_safe_in_the_cleanup_fails_the_cleanup_and_keeps_the_verdict`: 판정은 통과 그대로, 정리 실패 `safety_requested`, 종료 2

**바꾼 기존 시험과 도구**
- `guard::a_mismatched_identity_stops_the_run`: `fault`와 `leave` 사이에 `run_end identity_mismatch file/test:1 @0`이 선다.
- `stage_two/mod.rs`: `describe`에 `run_end` 갈래를 더했다.
- `fx_eng1.rs`의 `Drive`:
  - `with`를 `pub(super)`로 했다.
  - `Subscribe`·`Mark` 효과에 답한다.
  - 주입한 스트림 메시지는 효과를 끝내지 않는다(기존 시험은 스트림을 넣지 않는다).
- `fx_eng4.rs`: 도우미를 다른 글에도 쓰게 넓혔다(`ended_in`, `header_of`, `reports_of`, `unstored_release_plan`). 그 파일의 기대는 그대로다.
- `fx_eng3.rs`: `run_code_of`, `code_registry`, `CodeRun`을 공개했다.
- `hbs_record`의 `src/fixtures`와 `tests/{builders,exit,part_b,verdicts}`: 구조체 식에 새 필드를 넣었다.
- `hbs_cli` `tests/fx_bench`: 기대를 통과·종료 0으로 바꿨다.

## 수용 기준별 근거

- **공통 4절 1.** 위 표다. 시험은 모두 핵심 gate의 선택에서 돈다.
- **공통 4절 2.** 계약 문서를 같은 커밋에서 고쳤다. 파일 끝에 붙인 절은 없다.
  - `hbs_record.md`:
    - 2절 표면, 7절 2행
    - FX-ENG4 하위 절의 표 뒤 문장과 접기 규칙, 기록 판 3 절의 문장
    - 새 하위 절 「끝 자체를 적는 줄 (FX-END …)」: 기록 판 3 뒤, 「내보내기 판 2」 앞
    - 내보내기 판 2의 `<property>` 문장과 FX-END 문장
  - `hbs_wire.md`: 새 8.3절(8.2 뒤)
  - `hbs_engine.md`: 16.3, 16.4의 이름 붙은 예외, 17.12.1의 남은 것, 새 17.12.2, `host_only` 절의 호스트 항목
  - `hbs_cli.md`: 7.1 표의 2행과 새 2e행, 7.2의 `Aborted`, 새 7.7절(7.6 뒤)
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다. 띄운 실제 프로세스는 `hbs.exe`, `hbs-sim.exe`, 그리고 기존 FX-BENCH 시험의 `hbs-driver-std.exe`(루프백 재생 상대)뿐이다.
- **공통 4절 4.** 핵심 gate PASS.
- **지시 기준 1: 끝마다 마지막 테스트를 끊는 시험.**

| 끝 | 시뮬레이터 | 연습 세션 | 실제 `hbs.exe`·`hbs-sim.exe` |
|---|---|---|---|
| 안전 상태로 | ○ | ○ | |
| 절전 | ○ | ○ | |
| 유휴 만료 | | ○(시작에서만, 끊은 테스트 없음) | |
| 일시 정지 만료 | | ○ | |
| 저장되지 않은 계획 | ○ | | |
| 신원 불일치 | ○ | | ○ |
| 실행 오류 | | ○ | |

- **지시 기준 2: 새 손 기준 기록.** `fixtures/s7/ends/make-safe.run.jsonl`(판 3)과 그 보고 `make-safe.csv`·`.xml`. `hbs_wire` 시험이 줄마다 같은 바이트로 왕복하고, 접고, 보고를 견준다.
- **판 1 기록과 FX-STOP·FX-ENG4 기준을 지금처럼 접는 시험.** 그대로 둔다. 바꾸지 않았다.

## 설계 결정과 이유

- **새 줄 종류 `run_end`.** `stop`의 새 종류로 하지 않았다.
  - `StopKind`는 사람의 정지다. 그리고 `hbs_runs`·`hbs_view_run`이 `StopKind`를 빠짐없는 `match`로 써서, 갈래를 더하면 그 크레이트가 깨진다.
  - `EventBody`는 `#[non_exhaustive]`라 새 갈래는 넓히기만 한다.
- **판을 올리지 않았다.** 판 3의 새 철자로 더했다. 판 3은 아직 내보낸 적이 없고, 판을 올리면 `pin` 시험과 `record-version.cases`가 함께 움직인다. 판 1·2 기록에서 `run_end`는 `Misplaced`다.
- **줄은 첫 끝에만 쓴다.** `Control::end`가 첫 끝만 정하던 규칙 그대로다. 첫 끝이 자기 줄이 있는 끝(정지, 제어 상실, 포트 상실)이면 쓰지 않는다.
- **쓰는 자리.** 끝을 받아들이는 자리 몇 곳에서는 걷기가 한 걸음을 가는 중이라 `Run::stage`가 비어 있다.
  - 그래서 `Control::end(reason, now)`가 이유와 받아들인 시각만 둔다.
  - 줄은 걷기가 서 있을 때 쓴다: `advance` 고리의 머리, `begin_scoped_safety`, `cut_walk`(범위를 떠나기 전), `walk::mismatched`.
  - 위치는 정지 줄과 같은 `walk::stop_step`이다.
  - `Started` 전과 실행이 끝난 뒤에는 쓰지 않는다.
- **`TestResult::stopped`를 넓힌 방법.** 꼴을 바꾸면 `hbs_runs::aborted_by_stop_in(StopKind)`를 쓰는 G 크레이트들이 깨진다.
  - 그래서 `stopped`는 두고 `cut_by: Option<NotRunReason>`을 더했다. 준비·본문을 끊은 첫 끝이다. 정지는 `Stopped`이고 종류는 지금처럼 `stopped`에 있다.
  - 제어 상실과 포트 상실은 지금 꼴 그대로다(`cut_by` 없음). 기존 손 기준 `s7/export/bench.*`가 바뀌지 않게 하려는 것이다.
- **미평가 이유는 늘리지 않았다.** 정지 밖의 끝에서 엔진은 `leave_all`로 범위만 떠나고 남은 판정 줄을 쓰지 않는다. 그 이유가 설 줄이 없다.
- **정리의 끝.** 두 번째 정지처럼 정리 실패로 접고 본문 판정은 그대로 둔다(설계 7장).
- **벤치의 보낸 순간.**
  - 창이 열렸으면 `Span::start`를 쓴다. 기록의 동작 줄 `t.start`와 같다.
  - 엔진이 낸 순간(`known_start`)은 호스트가 실제로 보낸 시각보다 이를 수 있다. 그것을 쓰면 실제 벤치에서 다시 `js`에 걸친다. 실제 드라이버 시험이 이를 보인다.
  - 창이 열리기 전에 받은 항목만 `known_start`를 쓴다.
- **화면 라벨.** 새 낱말은 없다. 끝의 낱말은 FX-ENG4의 이유 라벨(예: `Make safe`/`안전 상태로`)을 쓴다. `No position`/`위치 없음`은 FX-STOP의 것이다. 새 상태 낱말은 짓지 않았다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1926 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 705 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택:
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_engine, hbs_record, hbs_wire
  - 범위의 크레이트 항목: 위 넷과 hbs_simhost, hbs_engine_client, hbs_run_store
  - 바뀐 fixture를 읽는 크레이트: hbs_cli, hbs_wire
  - 풀리지 않은 읽는 쪽: hbs_bench
- 바뀐 경로 57개가 모두 허락되었다.
- 커밋 5fb92cf8과 같은 트리로 돌렸다. 로그는 `D:\hbstudio-wt\n2\target\gate2.log`다.
- 앞선 실패 한 번(`gate1.log`)은 clippy의 `type_complexity`였다. 고친 뒤 시험 도우미의 `unwrap`도 고쳤다.
- G 차선 소비자도 `cargo check -p hbs_runs -p hbs_view_results -p hbs_view_run --all-features --tests --locked`로 컴파일했고 통과했다.

## 계약과 다른 점, 남은 것

1. **사전 점검 거부의 고정 어휘(6e 명령줄 몫)는 고치지 못했다.** 범위 밖이다. 요청 1.
2. **첫 끝 뒤의 끝은 줄이 없다.** 예: 첫 정지의 정리 중에 온 "안전 상태로"는 정리를 건너뛰지만 자기 줄이 없다. FX-END 전과 같다.
3. **정지 밖의 끝이 끊은 판정 줄은 기록에 없다.** 테스트는 `중단(끝)`이고 끝의 줄이 위치를 말하지만, 돌지 않은 줄 하나하나는 보이지 않는다.
4. **제어 상실이 끊은 테스트는 지금처럼 `중단`(이유 없음)이다.**
5. **연습 세션의 저장되지 않은 계획은 만들 수 없었다.** std `supply`의 연습 세션은 세션을 연 뒤 계획을 다시 저장하지 않는다. 그래서 시뮬레이터의 해제 계획으로만 시험했다(FX-ENG4와 같다).
6. **명령줄로 끝까지 확인한 끝은 신원 불일치뿐이다.** 다른 끝을 넣으려면 범위 밖인 `src/run.rs`가 필요하다. 다른 끝의 결과 줄은 `output.rs` 단위 시험이 일곱 끝 모두에 대해, 위치 있음과 없음으로 본다.
7. **화면(G 차선)은 고치지 않았다.** 지금 화면은 `run_end`가 끊은 테스트를 이유 없이 `중단`으로 보이고, `RunResult::ends`는 보이지 않는다. 기록 API는 넓히기만 했고 위 G 크레이트들의 컴파일을 확인했다.
8. **소유자 확인 필요.** 없음.

**새 루트 fixture**(손으로 씀, 다이제스트는 Git Bash `sha256sum`):
- `fixtures/s7/ends/make-safe.run.jsonl`, `make-safe.csv`, `make-safe.xml`
- `fixtures/s7/ends/ecu_a.dut.toml`: `[identify]`가 `0xEC0A0002`라 모델과 다르다
- `fixtures/s7/ends/identity-mismatch.csv`, `identity-mismatch.xml`

바꾼 기존 fixture 파일은 `fixtures/README.md` 하나다.

## 의존성과 lock 변경

- 없음.
- 보호 경로는 허용된 `tools/policy/wire-fields.txt`에만 손댔다: 줄 종류 `run_end`. `wire-keys.txt`는 그대로다.

## 리드에게 요청

1. **사전 점검 거부 줄의 고정 어휘(6e 명령줄 몫).** `crates/hbs_cli/src/load_text.rs`의 `refusal_spelling_in`이 ux 3 낱말과 철자를 함께 보여야 한다. 예: `시뮬레이션할 수 없음 · cannot-simulate`, `DUT 모델 없음 · dut-model-missing`, `허용 안 됨 · driver-not-enabled`. 화면 쪽 `hbs_runs::preflight_refusal_text_in`과 같은 표다. 함께 바뀌는 것:
   - `src/run.rs`의 `refusal_line` 시험
   - `src/load_text.rs`의 시험
   - `tests/headers/refusals.rs`
   - `tests/fx_simcmd`의 `cannot-simulate` 단정
   - `hbs_cli.md` 20.9
2. **G 꾸러미.** 결과 보기와 실행 패널이 `TestResult::cut_by`로 `중단(<끝>)`을 보이고, `RunResult::ends`를 정지 행처럼 보여야 한다(`hbs_cli.md` 7.7의 2e행과 같은 사실). 낱말은 `hbs_runs::not_run_text_in` 표를 그대로 쓸 수 있다.
3. **판단 필요(선택).**
   - (a) 첫 끝 뒤의 "안전 상태로"도 줄을 남길지.
   - (b) 정지 밖의 끝이 끊은 판정 줄을 `not_evaluated`로 쓸지. 그러면 이유도 정해야 한다(`stopped`를 넓히거나 새 이유).
   - (c) 제어 상실에도 `cut_by`를 둘지. 손 기준 `s7/export/bench.*`가 바뀐다.
4. **문서 2차.** 설명서의 결과 줄과 내보내기 흐름에 `중단(<끝>)`과 끝의 줄을 적는다. 벤치 사건 `expect`가 이제 통과할 수 있으므로, 「지금 판의 한계」에 그 한계가 적혀 있으면 지운다.

REPORT FX-END 5fb92cf8d31a7d1b7a426f8b64976975c6d4c190 gate=PASS
