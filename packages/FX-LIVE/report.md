# FX-LIVE 보고
- rev: 16 | package: FX-LIVE | status: done
- branch: pkg/FX-LIVE | commit: 9deff3fead17aea6b92d741936f45a49f8f2f099 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적마다 한 일**

- **FR-GAP-5 고침.** 디버그로 멈춘 동안 잡고 있는 자원, 타깃 상태, 준비된 관측자를 엔진이 멈춤 관찰에 싣고, 실행 패널이 역할 읽기와 함께 한곳에 보인다.
  - 시험: `hbs_engine` `tests/live`의 넷과 `src/inspect.rs`의 단위 시험, `hbs_wire` `tests/control/live.rs`의 셋, `hbs_cli` `tests/fx_live`, `hbs_engine_client` `tests/live`의 둘, `hbs_station` `tests/monitor/runs.rs`의 `a_runs_monitor_and_its_last_values_are_found_by_their_session`, `hbs_view_run` `tests/run/fx_live.rs`의 셋, `hbstudio` `tests/fx_live`.
  - 고치기 전 코드에서: 디버그 관찰(`DebugChanged`)에는 run, target, token, state, frames, step, at, until뿐이고, 엔진에 그 상태를 내는 표면이 없으며, 패널에 그 행이 없다. 위 시험은 모두 고치기 전 코드에서 컴파일되지 않거나(새 표면) 실패한다. 실패 방식 그대로의 관찰: `hbstudio` `fx_live`의 실패로 멈춘 실행에서 패널에는 위치, 관찰 시각, 프레임의 줄만 있고 들여다보기 행이 없다.
- **FR-UXB-1 고침.** 같은 원인이라 한 번에 고쳤다. 시뮬레이션 실행의 멈춤에서 역할 읽기는 FX-SIMMON이 station에 둔 그 실행의 모니터에서 패널이 찾는다(`StationSnapshot::monitor_of`). 벤치 실행은 그 연결의 모니터에서 찾는다. 잡고 있는 자원·타깃 상태·준비된 관측자는 두 대상에서 같은 꼴로 엔진이 싣는다. 시험은 위와 같다(벤치의 원천은 `hbs_view_run`의 `what_a_halt_lacks_is_said_and_a_bench_value_names_its_driver`).

**층마다 바꾼 것**

- `hbs_engine`: `Engine::inspection() -> Result<Option<Inspection>, EngineError>`(새 모듈 `src/inspect.rs`). 멈춤이 아니면 `None`이다.
  - 보유(`walk::Held`)가 잡힌 줄과 핸들의 스트림을 함께 지닌다.
  - 엔진이 `handle`의 기록 줄에서 `debugger@1` 역할의 `state` 읽기를 적어 둔다(`TargetReads`). 벤치의 `return_to_bench`가 지운다.
  - `Walk::observers`가 무장했고 판정하지 않은 줄을 모은다.
  - 세 목록은 `INSPECTION_ENTRIES_MAX`(64)개까지이고 넘친 수를 센다.
- `hbs_wire`(묶음 D의 더하기, 기존 바이트 그대로):
  - `run.debug_start`의 선택 멤버 `inspect`, `run.debug_changed`의 선택 멤버 `inspection`과 그 타입(`Inspection`, `HeldEntry`, `HeldKind`, `HeldBy`, `TargetEntry`, `ObserverEntry`, `ObserverMode`), `DebugState::is_halt`.
  - 읽기와 쓰기가 거절하는 것: 멈춤이 아닌 상태의 들여다보기, 종류와 맞지 않는 보유의 멤버, `done`이 아닌 읽기의 상태, 시계 없는 구간 시작, 상한을 넘은 목록.
- `hbs_cli`: 청한 시작의 실행 다리(`RunBridge::with_inspection`)가 멈춤 관찰에 엔진의 들여다보기를 옮겨 싣는다.
  - `RunBridge::observed`가 엔진을 받는다(시뮬레이션 세션과 벤치 구동 둘 다).
  - 타깃의 마지막 `state`는 모니터 읽기 꼴로 옮긴다(`monitor::observed`. 모니터의 값 변환을 함께 쓴다).
- `hbs_engine_client`: `DebugStart::inspect`를 기억한다(`State::inspected`). 청하지 않은 시작의 관찰에 들여다보기가 오면 원문을 가진 프로토콜 끝이다. 새 타입을 다시 내보낸다.
- `hbs_runs`: `Runs::inspect_debug_halts()`(그 뒤의 디버그 시작이 `inspect: Some(true)`). 새 타입을 다시 내보낸다.
- `hbs_station`: `StationSnapshot::monitor_of(&MonitorOf)`(한 실행의 모니터: 시뮬레이션은 엔진 세션과 실행 id, 벤치는 연결 세대), `MonitorSnapshot::last_readings()`.
- `hbs_view_run`: 새 모듈 `src/inspection.rs`.
  - `RunPanel::inspection()`이 멈춤의 행을 `show`에서 짓고(그리는 동안 계산하지 않는다) 위치 줄 뒤에 상태 라벨로 그린다.
  - 종류마다 `INSPECTION_ROWS_MAX`(8)행이고 나머지는 엔진이 센 수와 함께 한 행이다.
  - 시계 이름은 디버그 띠와 같은 함수(`debug_controls::clock_text`)로 쓴다.
- `hbstudio`: `assembly_run.rs`의 `register_run_events`가 실행 패널이 있으면 `inspect_debug_halts()`를 부른다.
- 계약: 여덟 문서를 고쳤다. 어느 것도 파일 끝에 붙이지 않았다.
  - `hbs_wire.md`: 「5단계 · 실행 디버그 제어」 아래 「FX-LIVE · 멈춤의 들여다보기」
  - `hbs_engine.md`: 「계약 39의 디버그·수동·코드 명령 제어」 아래
  - `hbs_cli.md`: FX-SIMMON 절 곁
  - `hbs_engine_client.md`, `hbs_runs.md`, `hbs_station.md`, `hbs_view_run.md`, `hbstudio.md`
- 정책: `wire-fields.txt`에 `held_omitted`, `targets_omitted`, `observers_omitted`, `from_ns`. `wire-keys.txt`에 `inspect`, `held`, `observers`, `by`.
- 손 기준(새 파일): `fixtures/s9/live/inspection.transcript`, `fixtures/s9/live/inspection.lines`, 손 프로젝트 `fixtures/s9/live/project/`(`tests/live.hbt`, `duts/board_l.dut.toml`, `duts/board_l.sim.toml`). 기존 fixture는 바꾸지 않았다.
- 새 필드 때문에 고친 기존 시험: `DebugStart`·`DebugChanged`를 짓는 자리에 `inspect: None`, `inspection: None`을 더했다. 기대는 바꾸지 않았다.
  - `hbs_cli`: `tests/bench_run/interactive/debug_faults.rs`, `fx_bench.rs`, `tests/fx_start/mod.rs`
  - `hbs_runs`: `src/debug.rs`, `src/fixtures/mod.rs`, `tests/runs/replay.rs`

## 수용 기준별 근거

1. **공통 4절의 1.** 지적 둘 다 고쳤다. 시험 이름은 위에 있다.
2. **공통 4절의 2.** 이 꾸러미에 걸린 4절의 판단(D-n)은 없다. 지시의 판단 2대로 제어 통로의 계약 변경을 `hbs_wire.md`와 새 손 대화록에서 같은 커밋으로 했다.
3. **공통 4절의 3.** 사람·장비·스크린샷·sleep·합성 입력이 필요한 확인은 기준으로 쓰지 않았다(아래 「소유자 확인 필요」).
4. **공통 4절의 4.** 핵심 gate PASS(아래).
5. **지시 수용 1.** `hbstudio` `tests/fx_live`의 `the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`.
   - 조건: 실제 `hbs.exe`와 `hbs-sim.exe`(한도 있는 감독기), 예제 `tests/boot.hbt`에 손으로 쓴 스크립트, 실행 설정의 「실패나 오류가 나면 정리 전에 멈춤」.
   - 14줄의 전류 판정이 실패해 멈춘 동안 패널이 보이는 것:
     - `잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · 테스트 · boot.hbt · 줄 9`, 핸들 `log`(줄 10), `ign`의 `contact`(줄 11)
     - `준비된 관측자 · watch never · uart.line · boot.hbt · 줄 6 · 판정 구간 시작 0 ns · 가상 시계`
     - `역할 읽기 · main.current.current · 0.25 A · 측정 · 시뮬레이션 · 나이 … · 가상 시계`, `uart.line.text · BOOT OK · 측정 · 시뮬레이션`. `벤치 드라이버`는 없다.
   - 타깃이 없는 실행: `타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)`(Warning 아이콘).
6. **지시 수용 2.** `hbs_cli` `tests/fx_live`의 `a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it`.
   - 실제 엔진의 실패 멈춤 관찰이 손 대화록의 줄과 바이트가 같다(가림과 테스트 파일 다이제스트의 자리 표시 뒤).
   - 그 밖의 관찰에는 들여다보기가 없다. 청하지 않은 같은 실행의 멈춤은 들여다보기 없는 앞의 꼴이다.
   - 두 실행의 기록 줄이 같다: 엔진이 들여다보기를 위해 읽지 않았다.
   - 클라이언트 쪽은 `hbs_engine_client` `tests/live`, 손 바이트의 읽기·쓰기는 `hbs_wire` `tests/control/live.rs`다.
7. **지시 수용 3.** 새 화면 라벨은 두 언어다(아래 목록). 상태 낱말은 ux 3절의 고정 어휘(출처, 원천, `알 수 없음`, `쓸 수 없음(이유)`, 수동 조작 결과)뿐이다. 새 상태 낱말은 없다(`hbstudio`의 한 언어 검출 시험도 통과).
8. **지시 목표 2(같은 모양, 원천이 보임).** 엔진의 들여다보기는 대상과 상관없이 같은 꼴이다(`Inspection::source`가 실행의 원천). 패널은 역할 읽기와 타깃 상태 값마다 원천(시뮬레이션 / 벤치 드라이버)을 보인다.
9. **지시 목표 3(멈춘 자리의 것만).** 세 층이 같은 규칙이다.
   - 엔진: 멈춤이 아니면 `None`.
   - wire: 멈춤이 아닌 관찰의 들여다보기를 거절한다.
   - 패널: 진행 중·정지 요청됨·끝남에 행이 없다(`hbs_view_run`의 `only_a_halt_is_inspected_and_a_long_list_is_counted`, `hbstudio` `fx_live`의 멈추기 전과 Shift+F5 뒤).
10. **지시 판단 1(엔진이 아는 것만).** 엔진이 모르는 것은 모른다로 실린다(`hbs_engine`의 `a_target_has_the_last_state_the_run_read_and_none_before`, `a_target_whose_state_read_failed_has_its_outcome_and_no_state`).
    - 타깃이 없는 실행: 빈 `targets`.
    - 읽지 않은 타깃: `outcome` 없음.
    - 답하지 않은 타깃: 그 결과(`failed` 등)와 상태 없음.
11. **지시 판단 3(상한).** 엔진의 세 목록은 64개까지이고 `*_omitted`가 센다(`src/inspect.rs`의 단위 시험, wire의 넘친 목록 거절). 패널은 종류마다 8행과 `그 밖에 n개`(엔진이 센 수 포함)다.

**시험마다 잡는 변이**

| 시험 | 잡는 변이 |
|---|---|
| `hbs_engine` `live::a_failure_halt_names_what_the_scopes_hold_and_the_watch_armed` | 보유의 줄·주인을 잃음, 차례가 바뀜, 판정한 watch를 넣거나 무장한 watch를 뺌, 이름으로 타깃을 지음, 계속한 실행에 들여다보기를 줌 |
| `live::a_pause_in_a_wait_until_leaves_its_line_armed` | 현재 노드의 `wait until`을 빠뜨림, 구간 시작을 잃음 |
| `live::a_target_has_the_last_state_the_run_read_and_none_before` | 읽기 전에 상태를 줌, 보낸 동작에서 상태를 짐작함, 다른 타입의 역할을 타깃으로 넣음 |
| `live::a_target_whose_state_read_failed_has_its_outcome_and_no_state` | 답 없는 읽기를 상태로 보임, 또는 읽지 않음으로 보임 |
| `inspect::tests::a_list_past_the_bound_keeps_its_first_entries_and_counts_the_rest` | 말없이 자름, 다른 상한, 차례 바뀜 |
| `hbs_wire` `control::live::the_inspection_reads_and_writes_the_hand_bytes` | 멤버를 잃거나 차례를 바꿈, 종류·줄을 잘못 읽음, 넘친 수를 0으로 읽음, 시작의 `inspect`를 버림 |
| `control::live::without_the_request_no_member_is_written` | 없는 멤버를 `false`/`null`로 씀(묶음 D의 바이트가 바뀜) |
| `control::live::the_inspection_refuses_what_it_cannot_mean` | 진행 중·정지 요청·모르는 상태의 들여다보기, 종류와 맞지 않는 멤버, 줄 있는 수동 보유와 줄 없는 테스트 보유, `done`이 아닌 읽기의 상태, 시계 없는 구간, 넘친 목록을 받아들임 |
| `hbs_cli` `fx_live::a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it` | 엔진이 싣지 않음, 다른 관찰에 실음, 청하지 않은 시작에 실음, 들여다보기를 위해 읽기를 일정에 넣음(기록이 달라짐) |
| `hbs_engine_client` `live::a_halts_inspection_reaches_the_caller_whose_start_asked_for_it` | 시작에서 요청을 버림, 호출자에게 가는 길에 잃음 |
| `live::an_inspection_the_start_did_not_ask_for_is_a_protocol_fault` | 청하지 않은 들여다보기를 받아들임 |
| `hbs_station` `a_runs_monitor_and_its_last_values_are_found_by_their_session` | 보이는 모니터를 다른 실행의 것으로 줌, id만으로 찾음, 옛 값을 남김, 필드를 섞음 |
| `hbs_view_run` `run::fx_live::the_panel_shows_the_halts_inspection_with_the_runs_monitor_values` | 줄·주인 없는 보유, 읽지 않은 타깃을 상태로, 답 없는 읽기를 읽지 않음으로, 시계 없는 구간, 센 수를 버림, 원천·나이 없는 값, 고정 어휘 밖의 상태 낱말 |
| `run::fx_live::what_a_halt_lacks_is_said_and_a_bench_value_names_its_driver` | 빈 목록을 아무것도 없이(깨끗한 것처럼) 그림, 디버거 없는 실행에 타깃을 지음, 벤치 값에서 원천의 검증 수준을 빠뜨림 |
| `run::fx_live::only_a_halt_is_inspected_and_a_long_list_is_counted` | 진행 중·정지 요청·끝난 실행에 그림, 긴 목록을 다 그리거나 세지 않고 자름 |
| `hbstudio` `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` | 멈춤에 위치만 보임(고치기 전), 보유·watch 누락, 타깃을 지음, 실행의 값이 없거나 벤치 원천, 멈추기 전·정지 뒤에 그림 |

**새 화면 라벨(영어/한국어)**
- `Held resource`/`잡고 있는 자원`, `No held resources`/`잡고 있는 자원 없음`
- `state pair {}`/`상태 쌍 {}`, `released by {}`/`놓는 동작 {}`, `handle {}`/`핸들 {}`
- `test`/`테스트`, `file scope`/`파일 범위`, `manual operation`/`수동 조작`
- `Target state`/`타깃 상태`, `no debugger role in this run`/`이 실행에 디버거 역할 없음`, `not read in this run`/`이 실행에서 읽지 않음`, `last read {}`/`마지막 읽기 {}`, `no state field`/`state 필드 없음`
- `Armed observer`/`준비된 관측자`, `No armed observers`/`준비된 관측자 없음`, `judged from {} · {} clock`/`판정 구간 시작 {} · {} 시계`, `window not yet open`/`창이 열리기 전`
- `Role reading`/`역할 읽기`, `no monitor values of this run`/`이 실행의 모니터 값 없음`, `Age {} · {} clock`/`나이 {} · {} 시계`
- `{} more`/`그 밖에 {}개`
- 기존 글을 그대로 쓴 것: `Verification level unknown`/`검증 수준 알 수 없음`(모니터 패널의 글), `Yes`/`예`, `No`/`아니요`. 관측자의 모드는 테스트 언어의 키워드(`watch always`, `watch never`, `expect`, `always`, `never`, `let`, `wait until`) 그대로다.

## 설계 결정과 이유

- **요청으로만 싣는다.** `run.debug_start`의 `inspect`로 청한 시작에만 싣는다(FX-SIMMON의 `monitor`와 같은 길).
  - 늘 실으면 실제 엔진과 견주는 기존 손 대화록의 바이트가 바뀐다(`debug-session.transcript`, `debug-cycle.transcript`를 읽는 `hbs_cli`·`hbs_engine_client` 시험).
  - 그래서 이 길이 묶음 D의 동결을 지킨다. 조립이 `Runs::inspect_debug_halts()`로 켠다.
- **엔진이 짓는다.** 보유와 관측자는 걷기의 내부 상태라 엔진 밖에서 알 수 없다.
  - 엔진은 효과를 내지 않는 조회(`inspection`)로 준다. 호스트는 토큰이 바뀌는 멈춤 관찰에 그것을 옮길 뿐이다.
  - 기록과 장비 호출은 그대로다(`hbs_cli` 시험이 두 기록을 견준다).
- **타깃은 타입 id로.** 설계 3장의 `debugger@1`이 "디버거 드라이버가 있는 타깃"의 선언이다(`state`: running / halted / disconnected / unknown).
  - 점 없는 타입 id는 std 팩만 낼 수 있으므로(`hbs_catalog.md` 23.4의 6) 그 id가 그 선언을 가리킨다.
  - 역할 이름이나 보낸 동작에서 상태를 짐작하지 않는다. 이 실행이 읽은 마지막 `state`만 싣는다. 읽지 않았으면 모른다, 답하지 않았으면 그 결과다.
  - 결과 낱말은 수동 결과의 철자(`ManualCompletion`)를 다시 쓴다. 두 철자표가 같고, `hbs_wire.md`가 "기록 결과와 같은 뜻"이라 적는다. 새 철자표를 두지 않았다.
- **역할 읽기는 모니터의 것.** 엔진은 값의 이력을 쥐지 않는다.
  - 지시대로 모니터의 마지막 값을 쓰고, 패널이 Station에서 그 실행의 모니터를 찾는다(모니터 패널이 무엇을 보이든).
  - 나이는 멈춤의 관찰 시각과 마지막 배치 시각 가운데 늦은 것까지다(그 값의 시계에서). 같은 시계의 시각이 없으면 알 수 없음이다.
- **관측자.** 일시 정지가 열린 창의 줄을 판정 불가로 닫으므로(설계 8장) 멈춤에 남는 관측자는 `watch`, `wait until`, 창 전의 사건 줄이다. 엔진은 열린 창의 판정하지 않은 줄을 모으는 길도 지닌다(그런 꼴이 오면 정직하게 싣는다).
- **패널의 상한 8.** 패널의 행은 가상 목록이 아니어서 `END_FACTS_MAX`(8)와 같게 했다. 엔진의 상한(64)은 전송의 상한이다.
- **`hbstudio.rs`의 줄.** 지시대로 `mod fx_live;`를 `mod stage6;` 뒤에 두었다. rustfmt가 한 무리 안의 `mod`를 정렬하므로 둘 사이에 빈 줄 하나를 두었다. 빈 줄이 없으면 `fx_live`가 `fx_safe` 앞으로 옮겨진다.
- **`hbs_view_run` 시험 모듈의 조건.** `tests/run/fx_live.rs`는 `hbs_station::fixtures::publish`를 쓰므로 `#[cfg(feature = "fixtures")]` 아래에 있다. gate는 `--all-features`로 돌려 실행한다.

## gate 출력

```
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine, hbs_engine_client, hbs_runs, hbs_station, hbs_view_run, hbs_wire, hbstudio]; crate entries [hbstudio, hbs_simhost]; readers of changed files [hbs_cli (fixtures/s9/live/inspection.transcript), hbs_engine_client (fixtures/s9/live/inspection.transcript), hbs_wire (fixtures/s9/live/inspection.lines, fixtures/s9/live/inspection.transcript), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2584 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 767 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋한 트리 `9deff3fe` 그대로에서 돌았다. 작업 트리는 깨끗했고 그 뒤에 고친 것은 없다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 위의 계약 문서 여덟을 같은 커밋에서 고쳤다.
- **fixture 폴더의 설명.** 문서 2차가 `fixtures/README.md`로 옮길 글이다. `fixtures/s9/live/`(FX-LIVE, FR-GAP-5·FR-UXB-1)의 파일은 모두 손으로 썼다.
  - `project/`: 손 프로젝트.
    - `tests/live.hbt`: 공급기와 콘솔. 준비에서 공급기를 켜고, 핸들 `log`로 `uart.capture`를 잡고, `watch never uart.line contains "PANIC"`를 둔다. 500 ms 뒤 전류 0.25 A를 0.5 A .. 1 A로 판정해 11줄에서 실패한다.
    - `duts/board_l.dut.toml`, `duts/board_l.sim.toml`: FX-SIMMON의 `board_m`과 같은 규칙(켠 뒤 300 ms에 `READY`와 250 mA).
  - `inspection.transcript`: 손 대화록.
    - 담은 것: 앱의 악수(`bench_control`), `"inspect":true`로 청한 디버그 시작(다이제스트 자리 표시), 시작 답, 실패 멈춤의 `run.debug_changed`, 그 토큰의 정지와 답.
    - 멈춤의 `inspection`: 쌍 `output`(줄 8), 핸들 `log`(줄 9), 0 ns의 `watch never`, 타깃 없음.
    - 읽는 시험: `hbs_wire` `tests/control/live.rs`, `hbs_cli` `tests/fx_live`(실제 엔진. 테스트 파일 다이제스트를 자리 표시로 바꿔 견준다), `hbs_engine_client` `tests/live`(재생 상대).
  - `inspection.lines`: `run.debug_changed`의 몸 두 줄(`#` 줄은 주석).
    - 벤치의 일시 정지: 놓는 동작의 보유, 수동 보유, 읽은 타깃, 창 전의 사건 줄, 넘친 수.
    - 시뮬레이션의 중단점: 읽지 않은 타깃과 답 없는 타깃.
    - 읽는 시험: `hbs_wire` `tests/control/live.rs`.
- **소유자 확인 필요.**
  - 실행 패널의 들여다보기 행이 실제 창에서 읽기 좋은지(행 수, 긴 줄의 잘림, 아이콘).
  - 실장비 벤치 실행의 멈춤에서 같은 꼴로 보이는지. 이 판은 시뮬레이션과 손 값으로만 확인했다.
- **남은 것(고치지 않음).**
  - 벤치의 멈춤 동안 사람의 수동 조작이 보유를 바꾸어도 디버그 토큰이 그대로면, 들여다보기는 그 멈춤의 처음 것으로 남는다(`hbs_cli.md`에 적었다). 역할 읽기는 모니터의 배치로 계속 바뀐다.
  - 수동 읽기(`bench.manual`)의 `state`는 타깃의 마지막 읽기로 세지 않는다. 기록의 `read` 줄만 센다.
- 이 꾸러미의 파일 수정은 모두 편집 도구로 했다. rustfmt는 토큰 스크립트로 돌렸다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **ux 3절 「라벨의 아이콘」 표(범위 밖, `docs/spec/ux.md`).** 실행 패널의 들여다보기 행의 아이콘을 표에 한 행으로 더하는 일을 문서 꾸러미에 넘긴다.
   - `Info`: 보유, 관측자, 읽은 값, `… 없음`, `그 밖에 n개`.
   - `Warning`: `타깃 상태`의 `쓸 수 없음(이유)`와 `알 수 없음`, `역할 읽기 · 쓸 수 없음(이유)`.
2. **시뮬레이션 실행의 멈춤에서 레벨 watch가 가상 시계를 돌린다.** 관찰이고 고치지 않았다. 이 꾸러미의 결함이 아니다.
   - 원인: 엔진은 일시 정지 동안에도 `watch`를 읽으려고 다음 표본의 `WaitUntil`을 낸다(설계 8장 "watch는 계속 돈다", FR-FNA-24). 시뮬레이션 세션은 그것을 곧바로 `sim.advance`로 보낸다(`session.rs`의 `Effect::WaitUntil`).
   - 결과: 레벨 `watch`(예: `watch always main.voltage < 15 V`)가 무장된 실행이 디버그로 멈추면, 사람이 계속하거나 정지할 때까지 가상 시간이 100 ms씩 쉬지 않고 가고 읽기 줄이 기록에 쌓인다.
   - 확인: 순수 엔진 시험의 쌍둥이 상대에서 그런 멈춤이 1000 입력 안에 가라앉지 않았다. 그래서 이 꾸러미의 시험은 사건 `watch`를 쓴다.
   - 설계 16장 UC-5.3의 "시뮬레이션 세션(가상 시간)의 한계 적용은 설계에 없다(열림)"와 같은 자리의 열린 결정이다. 시뮬레이션의 멈춤에서 가상 시계를 세울지, watch를 어떻게 다룰지 판단이 필요하다.
3. **값의 글이 두 뷰에 있다.** 역할 읽기의 값·출처·원천의 글을 `hbs_view_run`(`src/inspection.rs`)과 `hbs_view_monitor`(`src/series.rs`)가 각자 짓는다(뷰끼리는 의존하지 않는다). `hbs_view_monitor`는 이 꾸러미 범위 밖이라 그대로 두었다. 한 곳(예: `hbs_station`의 글 함수)으로 모으는 일을 다음 꾸러미에 둘지 정해 주기 바란다.
4. **벤치 값의 검증 수준.** 실행 패널은 팩의 검증 수준을 모르므로 벤치 드라이버 원천에 `검증 수준 알 수 없음`을 붙인다. 모니터 패널은 조립이 준 수준을 보인다. 조립이 모니터처럼 수준을 실행 패널에도 줄지는 다음 판단이다.

REPORT FX-LIVE 9deff3fead17aea6b92d741936f45a49f8f2f099 gate=PASS
