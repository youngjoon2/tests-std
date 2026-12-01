# LOAD 보고
- rev: 22 | package: LOAD | status: done
- branch: pkg/LOAD | commit: 25eee54e999e4cf99f15ec331ecde18094333246 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- **원인.** 셋 모두 시험이 시간에 기댄 것이었다. 제품과 감독기 기한은 원인이 아니다. `supervisor.rs:370`은 「작업자가 실패했다」는 일반 보고일 뿐이다.
  1. **제어 파이프.** 입력 전부(요청 34개, 심장박동 32개)를 한 번에 썼다. 그래서 엔진이 stdin 읽기를 따라가야만 받기 큐(16)가 넘치지 않았다. 큐가 넘치면 연결이 끝나는 것은 계약대로다.
  2. **경쟁 연결.** 시험이 둘째 엔진을 기다리는 동안 첫째에 심장박동을 보내지 않았다. 그래서 첫째가 3 s 뒤 제어를 잃었다.
  3. **수동 읽기.** 데모 팩의 `reply_timeout` 200 ms가 붙잡힌 답의 시간을 묶었다.
- **고침.** 제품 코드, 끝 코드 표, 계약 상수는 바꾸지 않았다.
  - **`hbs_testkit`.**
    - 새 도우미 `start_unread_stdout` → `Unread{write, stderr_line, finish}`. `run_unread_stdout`는 지웠다(쓰는 곳이 하나뿐이었다).
    - 공통 부분을 나눴다: `lines.rs`의 `Captured`, `started::input_writer`.
  - **시험 1.** 입력을 묶음으로 쓴다. 묶음 끝에 모르는 알림 `EXAMPLE_PROBE`(손 파일 `tests/control/probe.notification`)를 두고, 엔진이 그것을 stderr에 말한 뒤 다음 묶음을 쓴다. 단언은 그대로다.
  - **시험 2.** `Client::read_beside` 등으로 둘째를 기다리는 동안 첫째에도 심장박동을 보낸다.
  - **시험 3.** `Case::patient_driver`(30 s)를 쓴다. 레지스트리 다이제스트 `PATIENT_REGISTRY`는 손으로 지었다(`sha256sum`과 .NET 두 도구로 계산). `run_request_with`를 더했다.
  - **문서.** `hbs_testkit.md` 2·14절, `hbs_cli.md` 「꾸러미 LOAD」.

## 수용 기준별 근거
1. **재현(옛 코드, CPU 부하, 시험마다 16회).**
   - 시험 1: 3회 실패(`protocol_fault` 2회, 거두기 뒤 stdout 열림 1회).
   - 시험 2: 2회 실패(첫째가 잠금을 놓음).
   - 시험 3: 부하로는 0회였다. 그래서 기제를 직접 재현했다: 붙잡는 시간을 400 ms 늘리면 200 ms 드라이버는 실패하고 patient는 통과했다.
   - 시험 2의 기제도 따로 재현했다: 4 s 침묵에 `heartbeat_expired`.
2. **결정성.** sleep이 없다. 촉발은 시험마다 다르다: 1은 stderr 줄, 2는 엔진의 답, 3은 상대의 바이트와 답이다. 남은 실시간 경계는 제품 상수뿐이다.
3. **확인(새 코드, 부하 아래 시험마다 50회).** 모두 통과했다.
   - 셋을 함께, CPU 부하: 20/20
   - 시험마다 따로: 20/20씩
   - 전체 시험 실행 2벌을 부하로 셋을 함께: 10/10
4. **새 시험이 잡는 변이.**
   - `cases::unread::…`와 `stderr_lines_pace_the_input_and_finish_returns_every_byte_and_the_code`: stdout을 도중에 읽는 변이로 실패를 확인했다.
5. **다른 `start_bounded` 사용자.** 드라이버 셋, `hbs_control_mcp`, `hbs_rpc`, `hbs_simhost`, `hbs_knowledge_mcp`, `hbs_engine_client`가 모두 통과했다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_testkit]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
- 첫 gate는 `FAIL [scans]`였다: `.rs` 안의 `"jsonrpc"`.
- 알림 줄을 파일로 옮긴 뒤 PASS다.

## 계약과 다른 점, 남은 것
- **계약 47의 표면.** `run_unread_stdout`가 없어지고 `start_unread_stdout`/`Unread`가 생겼다.
- **같은 원인으로 남은 범위 밖 시험(무거운 부하에서 떨어짐).** 데모 팩 200 ms 계열이다(J75-3).
  - `manual::direct_manual_scope_pins_…`
  - `safety::explicit_safety_during_end_readback_revokes_once`, `safety::explicit_safety_while_idle_revokes_once`
  - `streams::uncredited_monitor_batches_…`
  - `a_wrong_safety_readback_refuses_to_close_…`
  - `required_target_is_checked_before_open_…`
  - `safety::heartbeat_loss_after_an_unconfirmed_energized_run_…`
  - `pack_commands::shipped_templates_…`
- **hbstudio 시험 넷(추정, 재현하지 않음).** 감독기의 공통 기한 탓이 아니다.
  - `fx_simmon`과 `stage_five:368`: 엔진의 실시간 3 s 임대와, gpui 시험 시계로 보내는 앱의 심장박동이 맞지 않는다(J78·J82 한계).
  - `run::close`: vendor gpui `TestScheduler`의 15 s 하드 기한이다.
  - `losing_control_at_a_breakpoint_…`: 판단하지 못했다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `code-map/io.md`(`hbs_testkit`): `run_unread_stdout` 지움, `lines.rs`·`unread.rs` 더함, 스레드 목록.
- `handover.md`: 받기 큐 줄, 부하 시험의 이 셋, J103 N3.

## 리드에게 요청
1. 계약 47 표면의 변경을 받아 달라.
2. 데모 팩 200 ms 계열의 후속 꾸러미를 정해 달라. 이제 `PATIENT_REGISTRY`와 `run_request_with`가 있다.
3. hbstudio 시험 넷의 꾸러미를 정해 달라(`crates/hbstudio`가 범위에 필요하다).

REPORT LOAD 25eee54e999e4cf99f15ec331ecde18094333246 gate=PASS