# FX-PORT 보고
- rev: 16 | package: FX-PORT | status: done
- branch: pkg/FX-PORT | commit: 9e7c41cc4b117f52c916768f399bcb9c15548a24 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**판단마다 한 일**(공통 규칙 5절). 모두 고쳤다. 이의와 범위 밖 요청은 없다.

| 판단 | 한 일 | 시험 | 잡는 변이(고치기 전 코드에서 실패) |
|---|---|---|---|
| 1. 엔진의 `PortLost` 예외 | **고침.** `walk::leave_all`의 `cut.filter(… != PortLost)`를 지웠다. 시뮬레이터의 `PortLost`와 세션의 `ConnectionFailed`가 끊은 준비·본문의 판정 줄이 `not_evaluated(port_lost)`다. 앞선 실패·오류는 그 이유와 막은 줄을 따른다(FX-ENG2와 같은 `cut_part`). | 엔진 `stage_three::fx_port`<br>- `the_lines_a_lost_port_cut_in_the_body_are_not_evaluated_for_it`(시뮬레이터와 연습 세션)<br>- `the_lines_a_lost_port_cut_in_a_setup_fail_no_setup`<br>- `a_failure_before_the_lost_port_keeps_its_reason_for_the_lines_it_stopped`<br>- `a_port_lost_in_a_cleanup_cuts_no_line_of_it`<br>- `a_port_lost_in_a_file_setup_cuts_its_line_and_fails_its_tests_as_before` | 예외를 되살림: 엔진 9개 실패(`fx_port` 넷, `lost::port_lost_in_a_window`, `replay::sim_lost_…`, `stage_two::scenarios::stream_faults_…`, `stage_two::streams::the_port_lost_while_a_barrier_…`, `positions::failed_setup_…`). 명령줄 5개 실패(`scenarios::peer::sim_lost`, 멈춤 시험, `streams::stream_faults_with_the_replay_peer`, `streams::watermark` 둘). 정리 중의 시험은 다른 변이(아래 "변이 확인"의 2)를 잡는다 |
| 2. 접기의 자리 | **고침.** 판 3에서 `fault` `port_lost`가 그때 열린 테스트·파일 범위를 끊는다(`Open::cut_by(PortLost)`). 그 뒤의 `not_evaluated(port_lost)`가 그 범위에 선다. 판 1·2에서는 아무것도 끊지 않는다(그 줄은 `Misplaced`, 접기는 지금 그대로) | 기록 `cut_lines::`<br>- `the_lines_an_end_cut_are_not_evaluated_for_it_after_its_line`(`ENDS`에 `PortLost`)<br>- `a_cut_line_has_no_place_without_its_end_before_it`(포트 상실의 자리 없는 꼴)<br>- `a_lost_port_cuts_the_setup_from_version_3_only`<br>- `the_records_a_lost_port_cut_fold_to_their_results`<br>전송 `port_lines::` 셋 | 접기가 자르지 않음: 기록 6개, 전송 2개 실패. 모든 판에서 자름: 기록 2개(`a_lost_port_cuts_the_setup_…`, `a_cut_line_has_no_place_…`), 전송 1개(`a_record_a_lost_port_cut_is_its_older_record_…`) 실패 |
| 3. 판 3 기준 | **고침.** 새 손 기준 셋(`fixtures/s7/ports/`). 포트 상실 실행을 기준과 견주던 시험은 그것과 견준다. 판 1 기준은 바이트를 바꾸지 않았고 그것을 접는 시험은 그대로다 | 아래 목록 | 위 1의 변이로 엔진과 명령줄의 기준 시험이 진다 |
| 4. 속성 시험 모형 | **고침.** 모형에 `Item::Cut`(포트 상실이 끊은 줄)을 더했다. FX-ENG5의 반례를 규칙으로 정했다: 판 3에서 그 테스트의 `fault` `port_lost` 뒤에 오는 준비의 `not_evaluated` 줄은 준비 실패를 세우지 않는다. 다른 끝이 준비를 끊은 뒤와 같다. 새 속성은 끊은 줄이 `fault` 뒤, 정리 밖에만 서고, 첫 어긋난 줄이 `Misplaced`임을 본다 | `properties::`<br>- `a_well_formed_record_folds_by_the_rules_of_its_lines`(넓힘)<br>- `the_teardown_lines_change_nothing_but_the_cleanup`(넓힘)<br>- `a_line_a_lost_port_cut_stands_after_its_fault_outside_the_teardown`(새)<br>- `any_lines_fold_without_a_panic_to_what_they_hold`(판정에 `port_lost`을 섞음) | 접기가 자르지 않음: 속성 셋 실패(최소 반례 `[Run(Fault(PortLost)), Cut(Setup)]`) |

**변이 확인.** 커밋 뒤 소스를 잠시 바꿔 돌렸고 되돌렸다. 작업 트리는 커밋과 같다.
1. `leave_all`에 `PortLost` 예외를 되살림 → 위 표의 엔진 9개, 명령줄 5개.
2. `leave_all`이 정리(`TestAt::Teardown`)의 줄도 끊게 함 → `fx_port::a_port_lost_in_a_cleanup_cuts_no_line_of_it`.
3. 접기의 `fault` `port_lost`가 아무것도 끊지 않게 함 → 기록 `cut_lines` 셋, `properties` 셋, 전송 `port_lines` 둘.
4. 접기가 판 1·2에서도 끊게 함 → 기록 `cut_lines` 둘, 전송 `port_lines` 하나.

**바꾼 기존 시험**
- `hbs_engine`
  - `tests/lost`의 `port_lost_in_a_window`: `fault`와 `leave` 사이에 9·10·12행의 `not_evaluated(port_lost)`가 있다. 접으면 테스트 오류이고 검사는 0이다. 모듈 글을 고쳤다.
  - `tests/replay`의 `sim_lost_gives_the_reference_lines`: `events_sim_lost_cut()`과 견준다.
  - `tests/stage_two/scenarios.rs`의 `stream_faults_gives_the_reference_lines`: `events_stream_faults_cut()`과 견준다.
  - `tests/stage_two/streams.rs`의 `the_port_lost_while_a_barrier_is_outstanding`: 무장하던 관찰자와 열린 창의 관찰자가 판정 없이 `not_evaluated(port_lost)`다.
  - `tests/stage_three/positions.rs`의 `failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`: 포트 상실(`Fault::Exit`)이 끊은 5행이 `not_evaluated(port_lost)`다. 계획 경로가 있고 막은 줄은 없다.
- `hbs_record`
  - `tests/cut_lines/`: 위 표와 같다.
  - `tests/properties/`: 위 표와 같다.
- `hbs_cli`
  - `tests/scenarios/mod.rs`: `sim_lost` 시나리오의 `record`는 새 `RUN_SIM_LOST_CUT`(`fixtures/s7/ports/a_sim_lost.run.jsonl`), `result`는 `result_sim_lost_cut`이다. 머리 시험이 쓰는 `RUN_SIM_LOST`는 판 1 그대로 남겼다.
  - `tests/scenarios/peer.rs`의 멈춤 시험 `a_simulator_that_does_not_answer_is_lost_at_the_deadline`: `events_sim_lost_cut()`과 견준다.
  - `tests/streams/mod.rs`의 `STREAM_FAULTS_RUN`: `TEXT_RUN_STREAM_FAULTS_CUT`, `result_stream_faults_cut`. `stream_faults_with_the_replay_peer`와 `watermark` 둘이 쓴다.
  - `tests/support/mod.rs`의 `reissued_header`: 이미 판 3인 기준 머리는 `record`를 바꾸지 않는다. 입력마다 가린 `path_kind`만 더한다. 판 1 머리는 지금처럼 둘 다 한다.

## 수용 기준별 근거

**공통 4절**
1. 위 표다. 시험은 모두 핵심 gate의 선택에서 돈다. 선택: hbs_cli, hbs_engine, hbs_record, hbs_wire, hbs_simhost, hbs_engine_client, hbs_run_store, 풀리지 않은 읽는 쪽 hbs_bench.
2. 계약 문서를 같은 커밋에서 고쳤다. 파일 끝에 붙인 절은 없다.
   - `hbs_engine.md`
     - 5.8절의 3(미평가 줄을 쓴다는 문장)과 기준 줄, 보장 9.
     - 16.15절 `port_lost`·`port_lost_in_stream` 행, 16.27절의 18, 결정 표의 8.
     - 17.12.3의 "포트 상실은 지금처럼" 항목을 FX-ENG5 때의 사실로 고쳤다.
     - 새 17.12.4는 17.13 앞이다.
   - `hbs_record.md`
     - 16.5절 읽기 6.
     - 「끝이 끊은 판정 줄과 뒤의 끝」 접기 2의 `port_lost` 항목.
     - 새 하위 절 「포트 상실이 끊은 판정 줄」은 그 절의 끝, 「내보내기 판 2」 앞이다.
   - `hbs_wire.md`: 새 8.5.1. 9절 앞이다.
   - `hbs_cli.md`: 새 7.8.1. 8절 앞이다.
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다. TCP도 쓰지 않았다.
4. 핵심 gate PASS(아래).

**지시 기준 1.** `fx_port::the_lines_a_lost_port_cut_in_the_body_are_not_evaluated_for_it`. 시뮬레이터의 `PortLost`(대기 중, `Outstanding::None`)와 연습 세션의 `ConnectionFailed`에서 각각 돈다.
- 8행 `expect`와 닫지 않은 4행 watch가 `not_evaluated(port_lost)`다. 줄은 비어 있다.
- 차례는 `fault` 뒤, 테스트의 `leave` 앞이다. `leave`의 흐름은 `port_lost`다. `run_end`는 없고, 정리의 `main.off`는 보내지 않는다.
- 접기: 테스트 `오류`, `cut_by` 없음, 검사 0, 준비 실패 없음. 두 줄이 테스트의 줄이다. `faults`는 `[PortLost]`다.
- 종료 코드: 시뮬레이터는 2, 연습은 끝 상태가 확인되지 않아 4다.
- 실제 `hbs.exe`(재생 상대)로도 본다: `scenarios::peer::sim_lost`와 `streams::stream_faults_with_the_replay_peer`의 기록이 판 3 손 기준과 바이트로 같다.

**지시 기준 2.** 판 1·2의 포트 상실 기준 기록은 지금처럼 접힌다. 바이트는 바꾸지 않았다.
- 기존 시험이 그대로 돈다:
  - `hbs_record`: `fold::every_scenario_record_folds_to_its_result_and_exit`, `stage_two_runs`
  - `hbs_wire`: `lines`, `stage_two_lines`, `reissues`
  - `hbs_run_store`: 기준 시험
  - `hbs_cli`: `headers`
- 더한 시험:
  - `cut_lines::the_records_a_lost_port_cut_fold_to_their_results`(판 1 기록의 접기)
  - `cut_lines::a_lost_port_cuts_the_setup_from_version_3_only`: 판 1·2에서는 포트 상실 뒤 준비의 미평가 줄이 지금처럼 준비 실패다.
  - `port_lines::a_record_a_lost_port_cut_is_its_older_record_with_the_cut_lines`: 판 3 기준에서 끊은 줄을 빼고 머리를 판 1로 하면 판 1 기준과 같다. 판 1·2 머리에서는 첫 끊은 줄이 `Misplaced`다.

**지시 기준 3. 바꾼 기준 시험과 새 판 3 기준 파일**
- 새 판 3 기준 파일(손으로 씀). 판 1 기준의 머리에서 `record`만 3으로 바꾸고, `fault` 뒤에 끊은 줄을 넣고, 그 뒤의 `n`을 다시 매겼다:
  - `fixtures/s7/ports/sim_lost.run.jsonl`: 1단계 `sim_lost`에 9행 `expect`, 10행 `always`, 12행 `expect`(n 8~10).
  - `fixtures/s7/ports/a_sim_lost.run.jsonl`: 2단계 `a_sim_lost`의 머리(`record` 3) 아래 위 파일의 머리 뒤 줄 그대로.
  - `fixtures/s7/ports/stream_faults.run.jsonl`: 2단계 `stream_faults`에 일곱째 step 44행 `expect`(n 47).
- 타입 있는 꼴과 접기(`hbs_record::fixtures`, 새 `src/fixtures/ports.rs`): `TEXT_RUN_SIM_LOST_CUT`, `TEXT_RUN_A_SIM_LOST_CUT`, `TEXT_RUN_STREAM_FAULTS_CUT`, `events_sim_lost_cut`, `result_sim_lost_cut`, `events_stream_faults_cut`, `result_stream_faults_cut`. 종료 코드는 판 1 기록의 것(`exit_sim_lost`, `exit_stream_faults`)이다.
- 새 기준과 견주게 바꾼 시험:
  - `hbs_engine`: `replay::sim_lost_gives_the_reference_lines`, `stage_two::scenarios::stream_faults_gives_the_reference_lines`
  - `hbs_cli`
    - `scenarios::peer::sim_lost`(시나리오 표의 `record`)
    - `scenarios::peer::a_simulator_that_does_not_answer_is_lost_at_the_deadline`
    - `streams::stream_faults_with_the_replay_peer`
    - `streams::watermark::a_message_level_unknown_member_and_an_unknown_clock_leave_the_watermark_raw_and_uncounted`
    - `streams::watermark::a_message_level_unknown_member_leaves_a_known_clock_s_watermark_raw_and_uncounted`
- 손 기대를 바꾼 시험(기준 파일 없음): `lost::port_lost_in_a_window`, `stage_two::streams::the_port_lost_while_a_barrier_is_outstanding`, `stage_three::positions::failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`.
- 판 1 기준 그대로(옛 파일과 견줌):
  - `hbs_cli`의 `headers`(머리만)
  - `hbs_record`·`hbs_wire`·`hbs_run_store`의 판 1 기록 시험
  - `hbs_engine`의 `support`·`steps`·`surface`(줄의 단계와 낱말)

## 설계 결정과 이유

**`fault`가 무엇을 끊는가**
- `fault` 줄에는 위치가 없다. 그래서 그때 열린 테스트나 파일 범위를 끊는다.
- 정리 중에 잃으면 엔진은 끊은 줄을 쓰지 않는다. 접기도 정리 문맥의 끊은 줄을 기존 규칙으로 `Misplaced`로 둔다. 그래서 문맥을 추측할 필요가 없다.
- 열린 범위가 없을 때의 `fault`(테스트 사이, 걷기 밖)는 아무것도 끊지 않는다.

**판 가르기**
- `self.version >= 3`일 때만 끊는다.
- 판 1·2의 기록이 그대로 접히게 하려는 것이다. 판 1의 준비 미평가 줄이 준비 실패를 세우는 결과도 그대로다.
- 판 3의 FX-PORT 전 기록에는 끊은 줄이 없어 같은 결과로 접힌다(시험이 본다).

**준비 실패 규칙**
- `judged`의 기존 규칙을 그대로 따른다: 끝이 끊은 범위에서 준비의 `not_evaluated`는 준비 실패를 세우지 않는다.
- 포트 상실도 판 3에서 그 끝 가운데 하나가 되어, FX-ENG5가 본 반례가 규칙이 된다.
- 계약 문서와 속성 모형에 규칙으로 적었다.

**`cut_by`**
- 포트 상실은 지금처럼 `TestResult::cut_by`를 세우지 않는다. 자기 줄과 흐름이 접는다(제어 상실과 같다, `hbs_record.md` 「끝 자체를 적는 줄」 규칙 4).
- 테스트 판정은 흐름 `port_lost`의 오류 그대로다.

**기준 파일의 머리**
- 판 1 기준의 머리에서 `record`만 바꿨다. `path_kind`는 넣지 않았다. 판 3 머리에서 멤버가 없는 것은 허용된 꼴이고, `hbs_wire`가 줄마다 왕복할 수 있다(가린 `"*"`는 `PathKind` 철자가 아니라 읽을 수 없다).
- 명령줄 비교는 `path-kind.cases`로 가린 `path_kind`를 더한다(`support::reissued_header`가 판 3 머리를 받게 넓힘).

**`sim_lost`의 판 3 기준이 둘인 까닭**
- 지시가 1단계와 2단계를 따로 적었다.
- 엔진 시험과 멈춤 시험은 1단계 타입 있는 꼴(`events_sim_lost`)을 쓴다. 명령줄 비교는 2단계 머리의 바이트가 필요하다.
- 두 파일의 머리 뒤 줄이 같다는 것은 `port_lines::the_reissued_record_a_lost_port_cut_is_the_stage_one_lines_under_its_header`가 본다.

**타입 있는 꼴**
- 손으로 쓴 판 1 타입 있는 꼴(`events_sim_lost`, `events_stream_faults`)에서 머리의 판을 3으로 바꾸고, 손으로 쓴 끊은 줄을 `fault` 바로 뒤에 넣고, 다시 번호를 매긴다.
- 결과도 손으로 쓴 판 1 결과에 끊은 줄을 더한다.
- 시험 대상 코드(`fold`, `hbs_wire`, 엔진)가 낸 것은 쓰지 않았다.

**화면 라벨과 상태 낱말**
- 새 것은 없다.
- `미평가(포트 상실)` / `Not evaluated (Port lost)`는 FX-ENG5·FX-ENG4의 낱말이다(`hbs_cli.md` 7.8).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1952 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 719 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 9e7c41cc와 같은 깨끗한 트리에서 돌렸다. 로그는 `D:\hbstudio-wt\n2\target\port-gate2.log`이고 시험 1820개 통과, 실패 0이다.
- 커밋 전 탐색 gate(`D:\hbstudio-wt\n2\target\port-gate1.log`)도 PASS였다.

## 계약과 다른 점, 남은 것

1. **G 차선**
   - `hbs_runs`·`hbs_view_*`는 짓지 않았다(N 차선).
   - 화면의 `미평가(<끝>)` 낱말은 FX-UI3의 몫이다(판정 「FX-ENG5의 요청에 대한 판정」 2).
   - 포트 상실이 끊은 줄도 같은 갈래로 보인다. 이 꾸러미는 철자나 열거를 더하지 않았으므로 그 크레이트의 컴파일에는 영향이 없다.
2. **watch를 닫는 중(`TestAt::Disarm`)에 잃은 포트.** 다른 끝과 같이 줄이 없다(판정 「FX-ENG5의 요청에 대한 판정」 3, 보류).
3. **`hbs_record.md` 16.6절의 「다른 여덟에 해제가 없는 까닭」.** `sim_lost`에 대해 "그 뒤에 줄이 없다"고 한 문장은 해제 줄의 이야기라 고치지 않았다.
4. **`hbs_record::fixtures::REFERENCE_RECORD`의 문서.** "저장소의 모든 기준 기록은 판 1"이라는 문장은 FX-END 이후 이미 맞지 않는다(`fixtures/s7/ends`, `s8`). 이 꾸러미의 요구가 아니라 고치지 않았다.
5. **소유자 확인 필요.** 없음.

**바꾼 기존 루트 fixture**: `fixtures/README.md` 하나다(새 절 `s7/ports`, `s7/stop` 절 뒤).

## 의존성과 lock 변경

- 없음.
- 보호 경로는 바꾸지 않았다. `port_lost`는 이미 있는 철자의 값이라 `wire-fields.txt`·`wire-keys.txt`가 그대로다.

## 리드에게 요청

1. **문서 2차.** 설명서에 포트 상실로 끝난 실행에서도 끊긴 판정 줄이 `미평가(포트 상실)`로 남는다는 것을 적는다.
2. **FX-D26.** 같은 크레이트를 고친다. 이 커밋에서 겹칠 수 있는 자리:
   - `hbs_wire/tests/hbs_wire.rs`의 `mod` 목록과 모듈 글
   - `hbs_record/src/fixtures/mod.rs`의 `mod`·`pub use`
   - `hbs_engine/tests/stage_three/mod.rs`
   - 계약 문서의 새 하위 절(17.12.4, 8.5.1, 7.8.1, 「포트 상실이 끊은 판정 줄」)
3. **보고 파일.** 이 본문을 `D:\hbstudio-wt\coord\packages\FX-PORT\report.md`로 옮겨 주기 바란다(subagent는 조율 폴더에 보고 파일을 쓰지 못한다).

REPORT FX-PORT 9e7c41cc4b117f52c916768f399bcb9c15548a24 gate=PASS
