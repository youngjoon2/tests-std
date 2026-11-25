# FX-ENG4 보고
- rev: 16 | package: FX-ENG4 | status: done
- branch: pkg/FX-ENG4 | commit: f052bb7c8972c114091364c9ef5f3d1b9a17781a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**항목마다 한 일**(공통 규칙 5절). 고친 것 넷, 이의 없음. 남긴 것은 "계약과 다른 점, 남은 것"과 "리드에게 요청"에 있다.

| 항목 | 한 일 | 시험 | 잡는 변이 |
|---|---|---|---|
| 비정상 끝의 `not_run`(FX-ENG2 요청 1, FX-STOP 요청 2) | **고침.** 선택한 테스트가 모두 돌기 전에 실행이 끝나면, 엔진이 들어가지 않은 선택 테스트마다 `not_run`을 그 끝의 이유로 쓴다. `NotRunReason`은 `#[non_exhaustive]`다. 철자: `stopped`, `safety_requested`, `control_lost`, `port_lost`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`. 접기 규칙 5를 넓혔고, `not_run`이 하나라도 있으면 종료 2다. 내보내기의 `[run]` 행이 줄이 따로 없는 끝의 철자를 싣는다 | 엔진 `stage_three::fx_eng4::*` 아홉, `stage_two::guard::a_mismatched_identity_leaves_the_later_tests_unrun`. 기록 `ends::*` 여섯. 전송 `end_lines::a_test_left_unrun_by_any_end_reads_and_writes_as_its_hand_bytes`. 명령줄 `fx_eng4::a_lost_port_of_hbs_run_leaves_the_next_test_unrun_shown_folded_and_exported`, `output::tests::every_end_has_its_word_for_the_tests_it_left_unrun`, `output::tests::a_test_left_unrun_by_any_end_has_its_line` | 옛 엔진은 사람의 정지가 아닌 끝에서 남은 테스트를 기록에 쓰지 않았다. 시뮬레이터의 "안전 상태로"와 절전은 종료 0이었다. 옛 접기는 `stopped`가 아닌 이유를 받지 않았고(`stop` 줄 없이는 `Misplaced`), `not_run`이 종료 코드를 바꾸지 않았다 |
| FR-FNA-25 `let`의 원천 | **고침.** `LetEvent`의 `role`·`reading`을 `source: LetSource`(`Reading`, `Command`, `From`)로 바꿨고, `origin`은 `Option`이다. 전송은 `reading`, `command`{`id`,`output`}, `from` 가운데 정확히 하나다. 엔진은 `let y = $x`(값이 있을 때)와 `let x = call …`(출력이 왔을 때)에 `let` 줄을 쓴다 | 엔진 `fx_eng4::a_copied_name_leaves_its_let_line`, `fixtures::command_callbacks::the_let_of_a_command_output_names_the_command_and_its_output`. 기록 `ends::the_let_of_a_command_output_or_a_copy_stands_in_version_2`, `ends::the_let_of_any_source_stands_in_its_test`. 전송 `end_lines::the_let_of_a_command_output_and_of_a_copy_read_and_write_as_their_hand_bytes`, `end_lines::a_let_without_one_source_or_without_its_origin_is_refused`, `generated`(세 원천의 왕복) | 옛 걷기는 복사와 명령 출력에 줄을 쓰지 않았다. 그 값은 기록 어디에도 없었다. 옛 전송과 접기에는 `reading`이 아닌 원천을 담을 자리가 없었다 |
| 명령줄 `stopped` 낱말(FX-ENG2 요청 6) | **고침.** `output.rs`의 `not_evaluated`에 `Stopped` 갈래를 더했다: 「정지」/「Stop」(`미평가(정지)`). 주석도 고쳤다 | `output::tests::every_verdict_has_its_word_and_its_reason`(`미평가(정지)` 사례를 더함) | 옛 코드는 그 갈래가 없어 `unreachable!`에 닿았다 |
| 사건 줄의 약한 항목(FX-ENG2 요청 7, D-3을 넓힘) | **고침.** 약한 출처의 맞는 항목, "모름" 낱말의 항목, 약한 근거의 오른쪽(X3)을 지닌 줄의 항목은 사건 `expect`를 끝내지 않는다. 그 뒤의 강한 맞음은 통과다. 끝까지 강한 맞음이 없으면, 덮음이 온전할 때 판정 불가(약한 근거)이고 `origin`은 그 출처다. `never`는 그대로다 | 엔진 `stage_two::streams::a_strong_match_after_weak_items_passes_the_expect`, `weak_item`(기대를 바꿈), `stage_two::scenarios::stream_faults_gives_the_reference_lines`. 명령줄 `streams::stream_faults_with_the_replay_peer` | 옛 엔진은 첫 약한 항목에서 판정 불가로 끝냈다 |

**변이 확인 방법.** 커밋한 뒤 소스를 잠시 바꿔 돌렸고, 끝난 뒤 되돌렸다. 작업 트리는 깨끗하다.
- `Run::cut_walk`가 `not_run`을 쓰지 않게 바꿨다: `fx_eng4` 열 가운데 여덟이 실패했다. 통과한 둘은 `let` 복사 시험과 정리 중의 제어 상실 시험이다. 정리 중의 제어 상실은 걷기 자신(`walk::step`)이 쓴다.
- `stream.rs`를 기점 `d8a98970`의 것으로 되돌렸다: `weak_item`, `a_strong_match_after_weak_items_passes_the_expect`, `stream_faults_gives_the_reference_lines`가 실패했다.
- `fold.rs`에서 종료 코드의 `not_run` 조건을 빼고 줄 없는 끝도 `stop` 뒤에만 서게 했다: `ends::a_test_any_end_left_unrun_folds_and_exits_2`가 실패했다.
- `output.rs`는 옛 꼴(빠짐없는 `match`)이면 `#[non_exhaustive]` 열거 앞에서 컴파일되지 않는다.

**엔진 시험의 끝(`hbs_engine` `tests/stage_three/fx_eng4.rs`).** 끝마다 `not_run`과 이유, 끊은 범위를 떠난 뒤의 자리, 접기, 종료 코드, `hbs_record::export`의 JUnit·CSV(돌지 않은 테스트 행과 `[run]` 행)를 본다.
- `a_make_safe_a_control_loss_and_a_suspend_leave_the_next_test_unrun`: 안전 상태로, 제어 상실, 절전 × 시뮬레이션과 연습 세션
- `a_control_loss_in_a_cleanup_leaves_the_next_test_unrun_after_it`: 시뮬레이션과 연습 세션
- `a_lost_port_of_the_simulator_leaves_the_next_test_unrun`
- `a_lost_connection_of_a_session_leaves_the_next_test_unrun`: 종료 4
- `an_expired_pause_leaves_the_next_test_unrun`
- `an_expired_idle_limit_leaves_every_test_unrun`: 시작 때 만료. 전에는 테스트가 하나도 없는 기록이라 종료 3이었다
- `an_error_that_ends_the_run_leaves_the_next_test_unrun`: 통전 기록부 쓰기 실패, `run_error`
- `an_unstored_release_plan_leaves_the_next_test_unrun`
- `a_cut_file_setup_keeps_its_failure_and_leaves_its_tests_unrun_otherwise`

**바꾼 기존 시험과 fixture.** 모두 판단대로 바꿨다.
- `hbs_engine`
  - `tests/lost`의 `port_lost_at_every_other_exchange`: 첫 안전 계획 중에 포트를 잃으면 남은 테스트의 `not_run`이 있다.
  - `tests/stage_three/positions.rs`: 시험 머리의 판을 1에서 `RECORD_VERSION`으로. 끝이 남긴 `not_run`은 판 2에만 선다.
  - `tests/stage_two/streams.rs`의 `weak_item`: 두 줄이 창 끝에 줄 차례로 정해진다.
  - `tests/stage_two/mod.rs`와 `tests/steps/stage_two.rs`: `let`의 원천 표기.
  - `tests/stage_three/fx_eng1.rs`의 `Drive`: 주입이 실행을 끝내면 답하지 않는다. `Started`의 시각에서 시작한다. `EndAdapter`와 `RestartSafeOnly`에 답한다. 통전 기록부의 결과를 고를 수 있다. 레지스트리와 쌍둥이를 받는 `simulated_in`.
- `hbs_record`
  - `tests/stage_two_runs`: `stream_faults` 주석 줄의 번호(41에서 40으로).
  - `tests/part_b`와 `src/fixtures`(`build_b.rs`, `stage2.rs`, `records_b.rs`, `results_b.rs`): `LetSource`, 그리고 `stream_faults` n 40·41의 손 기대.
- `hbs_wire`: `tests/generated`, `tests/line_values`, `tests/widened`의 `LetEvent`.
- 바꾼 루트 fixture는 `fixtures/s2/runs/stream_faults.run.jsonl`이다. n 40과 41만 손으로 다시 썼다: n 40은 `never` 통과, n 41은 `expect` 판정 불가(약한 근거), `through` 3500000000. `fixtures/README.md`에는 `s7/ends` 절을 더했다.
- 새 손 기준은 `fixtures/s7/ends/port-lost.script`, `port-lost.csv`, `port-lost.xml`이다.

## 수용 기준별 근거

- **공통 4절 1.** 위 표다. 시험은 모두 핵심 gate의 선택에서 돈다. 선택은 바뀐 파일의 소유 크레이트 hbs_cli, hbs_engine, hbs_record, hbs_wire, 범위의 크레이트 항목, 바뀐 fixture를 읽는 크레이트 hbs_run_store다.
- **공통 4절 2.** 판단이 걸린 계약 문서를 같은 커밋에서 고쳤다. 어느 절도 파일 끝에 붙이지 않았다.
  - `hbs_record.md`
    - 2절 표면: `LetEvent`, `LetSource`.
    - 4.2절 `let` 행.
    - 7절 종료 코드 2행.
    - 기록 판 2 절: 규칙 5와 「정하지 않았던 것」을 고쳤다. 새 하위 절 「모든 끝의 돌지 않은 테스트와 `let`의 원천 (FX-ENG4 …)」은 FX-ENG2 하위 절 뒤, 「내보내기 판 2」 앞에 있다.
    - 내보내기 판 2: `[run]`의 이유.
  - `hbs_wire.md`: 새 8.2절(8절 「기록 줄」 안), FX-STOP 절의 `not_run` 행.
  - `hbs_engine.md`: 5.3.1절의 약한 표본, 16.4절 E8, 16.27절 7·17행, 17.12절, 새 17.12.1절.
  - `hbs_cli.md`: 7.1의 2b행, 7.2의 `NotEvaluated`, 새 7.6절(7.5 뒤, 8절 앞).
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다. TCP도 쓰지 않았다.
- **공통 4절 4.** 핵심 gate PASS(아래).
- **지시 1(끝마다).** 시뮬레이션과 연습 세션의 쌍둥이로 위 엔진 시험이 돈다. 각 시험이 보는 것: `not_run`과 이유, 기록이 접힘, 종료 코드, JUnit·CSV.
  - 재생 상대로는 `hbs run`의 포트 상실을 실제 `hbs.exe`로 돌렸다(`tests/fx_eng4/`). 결과 줄, 종료 2, 기록의 `not_run`과 `hbs export`를 손 기준과 견준다.
  - 콘솔 낱말은 `src/output.rs`가 두 언어로 본다.
- **지시 2(`let`).**
  - `let y = $x`: 걷기를 거친 엔진 시험이 줄을 쓰고 접는다.
  - `let x = call …`: 줄을 짓는 함수의 시험과 전송·접기 시험이 본다. 걷기를 거친 시험은 아래 "남은 것" 2를 보라.
  - 판 1·2 기록을 지금처럼 접는 시험은 그대로 돈다(`hbs_record`의 `fold`, `stage_two_runs`, `incremental`, `stop`).
  - 판 1 기록에서 `command`·`from` 원천은 `Misplaced`다(`ends::the_let_of_a_command_output_or_a_copy_stands_in_version_2`).
- **지시 3(약한 항목).** 약한 맞음 두 번(약한 출처, 모름) 뒤의 강한 맞음이 통과한다(`a_strong_match_after_weak_items_passes_the_expect`). 약한 맞음만 있으면 판정 불가(약한 근거)다(`weak_item`, `stream_faults`).

## 설계 결정과 이유

- **끝의 이유를 정하는 곳.** `Control::unrun: Option<NotRunReason>`에 먼저 온 끝을 한 번만 정한다(`Control::end`).
  - 이유가 따로 있는 끝은 생기는 자리에서 정한다.
    - Stop: `control.rs`
    - Safety: `control.rs`
    - 만료: `control.rs`의 `expire_session`, `session_run.rs`의 `session_wake`
    - 제어 상실: `session_run.rs`
    - 절전: `session_run.rs`
    - 포트 상실: `run.rs`의 `port_lost`, `ladder.rs`의 `connection_failed`
    - 저장되지 않은 계획: `run.rs` 두 곳, `sim_safety.rs`, `journal.rs`, `session_run.rs`
    - 신원 불일치: `walk.rs`의 `mismatched`, `manual.rs`, `command.rs`
  - 그 밖에 원인 있는 안전화(`begin_scoped_safety`에 `Some(detail)`)는 `run_error`로 받는다.
  - `emergency`의 `kind` 글자에서 이유를 추론하지 않았다. 그 글자는 장치가 준 글일 수 있다(예: 시뮬레이터의 해제 계획 저장 실패는 저장 답의 `kind`를 그대로 쓴다). 그래서 자리마다 명시했다.
- **쓰는 곳.** `Run::cut_walk`가 열린 범위를 떠난 뒤 `walk::unrun`을 부른다.
  - `cut_walk`를 부르는 끝은 셋이다: 시뮬레이터의 안전화, 세션 사다리의 끝, 시뮬레이터의 포트 상실.
  - 걷기가 시작되기 전(`Stage::SafePlans`)에 끝나면 처음부터 모든 선택 테스트를 쓴다.
  - `walk::step`의 정지 갈래는 정지만이 아니라 정리 중의 제어 상실에도 같은 함수로 쓴다.
  - `stopped_unrun`은 이유를 받는 `unrun` 하나로 합쳤다.
- **끊긴 파일 준비.** 어떤 끝은 기록에서 파일 준비의 실패다. 접기가 파일 준비 실패로 읽는 `control_lost`, `port_lost`, `identity_mismatch`가 그렇다. 그런 끝이 파일 준비를 끊었거나 파일 준비가 앞서 실패했으면, 그 파일의 테스트는 지금처럼 `file_setup_failed`다. 기존 `positions` 시험이 박아 둔 동작이다.
  - 그 밖의 끝은 아무것도 실패하지 않았으므로 `not_run`이다. FX-STOP의 첫 정지와 같다.
  - 이 규칙이 시뮬레이터의 두 번째 정지가 파일 준비를 끊을 때 같은 테스트를 `file_setup_failed`와 `not_run`으로 두 번 쓰던 일(FX-STOP의 숨은 결함)도 없앴다.
- **접기의 자리.**
  - 끝을 적는 줄이 모든 기록에 있는 이유는 그 줄 뒤에만 선다: `stopped`는 `stop`, `control_lost`는 `control_lost`, `port_lost`는 `fault` `port_lost`.
  - 나머지 이유는 시뮬레이터에서 끝 자체를 적는 줄이 없다. "안전 상태로"가 그렇다. 그래서 `not_run` 줄이 그 끝의 기록이다.
  - 새 줄 종류나 정지 줄의 새 종류는 만들지 않았다. 판단 밖이다.
- **종료 코드.** 돌지 않은 테스트가 있으면 실행이 끊긴 것이고 설계 7장의 `중단`이라 2다. 4가 먼저다.
- **내보내기의 `[run]`.** 종료 2인 실행이 JUnit에서 오류 없이 보이지 않게 했다. 그래서 줄이 따로 없는 끝의 철자를 `[run]` 이유에 fault 다음 한 번씩 더했다. 테스트가 하나도 들어가지 않은 실행도 `no_tests`가 아니라 그 끝의 오류다. FX-STOP 기준(`s7/stop`)은 바뀌지 않는다.
- **`let`.**
  - 원천을 열거로 둔 까닭: `role`/`reading` 두 칸으로는 명령 출력과 이름 복사를 정직하게 담을 수 없다.
  - 반복 변수를 옮긴 `let`에는 장치의 출처가 없다. 그래서 `origin`을 선택으로 했고, `reading`·`command`에는 반드시 있다(전송이 강제한다).
  - 이름 복사에는 증거 구간이 없다. 엔진의 이름 칸은 구간을 지니지 않고, 그 시각은 옮겨 온 이름의 줄에 있다.
  - 값 없는 이름을 옮기면 줄을 쓰지 않는다. 기록할 값이 없다.
  - 전송의 `command`는 객체 {`id`, `output`}다. `id`는 `command_value` 줄과 같은 `이름@major` 글이다. `wire-keys.txt`에 `output`을 더했다.
  - 판은 올리지 않았다. FX-ENG2처럼 판 2의 철자 표를 넓혔고, 판 1 기록에서는 새 꼴이 `Misplaced`다.
- **사건 줄.** `Found::Weak(origin)`은 아무것도 정하지 않고 줄에 마지막 약한 출처를 쥔다(창이 열리기 전에 온 항목은 `Early::weak`).
  - 창 끝의 차례는 폴링 줄과 같다: 덮음이 온전하지 않으면 관측 공백이 먼저, 그다음 약한 근거, 그다음 실패.
  - 바뀐 기준 `stream_faults`는 손으로 고쳤다.
- **화면 라벨**(상태 낱말이 아닌 이유 라벨, 영어/한국어):
  - `Make safe` / `안전 상태로`
  - `Control lost` / `제어 상실`
  - `Port lost` / `포트 상실`
  - `Idle limit expired` / `유휴 한계 만료`
  - `Pause limit expired` / `일시 정지 한계 만료`
  - `Safe plan not stored` / `안전 계획 저장 안 됨`
  - `Suspend` / `절전`
  - `Identity mismatch` / `신원 불일치`
  - `Run error` / `실행 오류`
  - 정지는 FX-STOP의 `Stop` / `정지`다.
  - 모르는 철자는 ux 3의 `Value unknown to this version <철자>` / `이 버전이 모르는 값 <철자>`로 보인다.
  - 새 상태 낱말은 짓지 않았다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1896 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 695 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택:
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_engine, hbs_record, hbs_wire
  - 범위의 크레이트 항목: hbs_cli, hbs_simhost, hbs_engine_client
  - 바뀐 fixture를 읽는 크레이트: hbs_cli, hbs_record, hbs_run_store
  - 풀리지 않은 읽는 쪽: hbs_bench
- 커밋 f052bb7c 그대로의 작업 트리에서 돌렸다. 전체 로그는 `D:\hbstudio-wt\n1\target\gate3.log`다.

## 계약과 다른 점, 남은 것

1. **마지막 테스트를 끊은 "안전 상태로"(정직성 틈, 판단 필요).** 남은 선택 테스트가 없으면 `not_run` 줄이 없다. 시뮬레이터의 "안전 상태로", 절전, 만료, 실행 오류가 마지막 테스트를 끊은 경우가 그렇다.
   - 이때 기록에는 그 끝을 적는 줄이 없다. 끊긴 테스트는 `stopped_on_error`로 떠날 뿐이다.
   - 그래서 그 전까지의 판정 줄이 통과였으면 접기가 통과나 판정 없음, 종료 0을 낸다. 설계 7장은 「중단」을 2로 본다.
   - 세션에는 `arm` `disarmed`(이유 `safety_requested` 등)가 있지만, 접기가 그것을 끊음으로 읽는 규칙은 없다.
   - 제어 상실과 포트 상실은 자기 줄이 있어 지금도 2다(`Aborted`나 fault).
   - 고치려면 끝 자체를 적는 줄이나 끊긴 테스트의 이유가 필요하다. 지시의 판단(`not_run`만)에 없어 짓지 않았다(요청 1).
2. **`let x = call …`을 걷기를 거쳐 시험하지 못했다.** 코드 명령은 지금 벤치 세션에서만 돈다. `begin_command`는 `RunTarget::Bench`와, 고른 제품·사용·개발 상태의 팩을 요구한다. 시험 재료의 레지스트리(`registry_demo`)는 demo 팩이 `NotEnabled`이고, 팩 상태를 바꾼 레지스트리를 공개 API로 지을 수 없다.
   - 그래서 줄을 짓는 함수(`walk::output_let`), 그 함수를 부르는 `command_ended`의 자리, 전송, 접기를 따로 시험했다.
   - FX-ENG3의 `host_only` 시뮬레이션(D-8)이 병합되면 `let s = call demo.spin_sample …`을 시뮬레이션에서 돌려 걷기를 거쳐 시험할 수 있다(요청 2).
3. **`hbs run` 콘솔로 확인한 끝은 포트 상실뿐이다.** 다른 끝을 콘솔까지 확인하려면 콘솔 사건을 `hbs run`에 넣어야 한다.
   - 그런 주입은 `src/run.rs`의 단위 시험(`RunBridge`)에서만 되고, 그 파일은 이 꾸러미 범위 밖이다.
   - 그래서 다른 끝의 결과 줄은 `output.rs`의 낱말·줄 시험, 엔진 시험(기록, 접기, 종료 코드, JUnit·CSV)으로 확인했다.
   - 엔진 모드의 제어 상실을 재생 상대로 돌리려면 `two.hbt`의 실행 입력 다이제스트를 손으로 적어야 해서 두지 않았다.
4. **`Started` 전의 끝.** 세션이 `Started` 전에 끝나면(`Stage::Unstarted`) `not_run`을 쓰지 않는다. 그때는 실행 기록의 머리도 아직 없다.
5. **화면.** `hbs_runs::not_run_text_in`은 새 이유를 `이 버전이 모르는 값 <철자>`로 보인다(FX-UI2e의 몫).
   - `hbs_runs`, `hbs_view_results`, `hbs_view_run`은 고치지 않았다.
   - 그 크레이트들이 `NotRunReason`을 `as_str`과 `==`로만 쓰고 `LetEvent`의 `step`·`clock`·`evidence`만 읽는 것을 grep으로 확인했다. 그래서 컴파일이 깨지지 않는다고 판단했다. G 차선이라 이 worktree에서 컴파일하지는 않았다.
6. **시험 위치.** 지시는 새 시험을 `crates/hbs_cli/tests/fx_eng4/`에 두라고 했다. 명령줄 시험은 거기 두었다.
   - 엔진·기록·전송 시험은 각 크레이트의 시험 묶음에 두었다: `hbs_engine` `tests/stage_three/fx_eng4.rs`, `hbs_record` `tests/ends/`, `hbs_wire` `tests/end_lines/`.
   - 쌍둥이 운전기와 손 기록 도우미가 그 크레이트 안에 있어서다. FX-ENG2·FX-STOP과 같은 배치다.
7. **소유자 확인 필요.** 없음.

## 의존성과 lock 변경

- 없음.
- 보호 경로는 범위가 허용한 `tools/policy/wire-keys.txt`에만 손댔다. `let`의 `command` 원천 멤버 `output`을 더했다.
- `wire-fields.txt`는 그대로다. 새 이유 철자는 값이다.

## 리드에게 요청

1. **끝이 마지막 테스트를 끊었을 때의 기록**("남은 것" 1). 시뮬레이터에서 "안전 상태로", 절전, 만료, 실행 오류가 마지막 테스트를 끊으면, 기록에는 그 끝이 없고 종료가 0일 수 있다. 판단을 바란다. 길은 둘이다.
   - 끝 자체를 적는 줄을 둔다. 예: 정지 줄과 같은 꼴의 줄, 또는 `stop` 줄의 새 종류.
   - 끊긴 테스트를 `Aborted`와 그 끝의 이유로 접는다. `TestResult::stopped`를 끝의 이유로 넓힌다.
2. **`let x = call …`의 걷기 시험**("남은 것" 2). FX-ENG3이 시뮬레이션의 `host_only` 코드 명령을 넣은 뒤, `demo.spin_sample`의 `let`과 `$` 복사를 걷기를 거쳐 보는 시험을 더하기를 권한다. 기록 쪽은 `hbs_engine` `fx_eng4`의 `a_copied_name_leaves_its_let_line`와 같은 꼴이다.
3. **FX-UI2e.** 새 `not_run` 이유의 낱말을 `hbs_runs::not_run_text_in`에 넣어야 한다. 낱말 표는 `hbs_cli.md` 7.6절에 있다. `let` 줄의 원천(`LetSource`) 표시도 FX-UI2e의 몫이다.

REPORT FX-ENG4 f052bb7c8972c114091364c9ef5f3d1b9a17781a gate=PASS
