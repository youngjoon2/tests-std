# S47-X 검토 (5단계, 렌즈 A 엔진·안전)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

## 수행한 검증

- 읽은 글: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-5.md`, `plan-5.md`, `report-5.md`, `report.md`의 진행 표, `fix-4b.md`, `verify-4.md`의 새 문제 절, 판정 64·73~79절, 설계 16장 5절과 8장, 7장의 신원 규칙(44행), `requirements.md`의 ACC-5.x, `safety-gate.md`의 차이 전부, `hbs_engine.md`·`hbs_link.md`·`hbs_cli.md`·`hbs_engine_client.md`·`hbs_machine_store.md`·`hbs_record.md`의 차이, `hbs_wire.md` 32·33절과 "실행 디버그 제어", "수동 호출과 모니터".
- 읽은 코드(기준에서 보고 커밋까지의 차이, worktree는 읽기만 했다):
  - `hbs_engine`: `debug.rs`, `command.rs`, `manual.rs`, `control.rs`, `engine.rs`, `run.rs`, `walk.rs`의 차이 전부(디버거 방문, 실패에서 멈춤, `CommandAction`, `command_ended`, 신원 점검), `ladder.rs`, `arming.rs`, `session.rs`, `session_run.rs`, `fit.rs`, `guard.rs`, `journal.rs`, `port.rs`.
  - `hbs_link`: `command.rs`, `command/process.rs`, `command/bind.rs`, `host.rs`, `session.rs`.
  - `hbs_cli`: `run_bridge.rs`, `run_bridge/debug.rs`, `session.rs`(시뮬레이션 디버그 대기), `bench/drive.rs`, `bench/drive/commands.rs`, `bench/drive/live.rs`, `bench/manual.rs`, `bench/manual_scope.rs`, `bench/interactive.rs`, `bench/bus_open.rs`, `bench/connection.rs`, `bench/recovery.rs`, `bench/execute.rs`의 버스 열기와 `close_bound`, `bench/mod.rs`, `bench/service.rs`, `packs/command.rs`, `packs/command/values.rs`, `engine_control.rs`의 디버그 요청 몫, `run.rs`의 코드 명령 사전 점검.
  - `hbs_adapter`(`debugger.rs`, `declares_safety_timing`), `hbs_engine_client`(디버그 토큰, 수동, 감시), `hbs_machine_store`(개발 허용, `bus_opens`).
  - `hbs_plan/preflight.rs`의 코드 명령 거부(HB-23 확인용).
- 읽은 시험: `hbs_engine/tests/debug/mod.rs`, `stage_three/arming/manual.rs`, `stage_three/arming.rs`의 디버그 유지·허가 수명·개발 중 팩 시험, `hbs_engine/src/fixtures/command_callbacks.rs`, `hbs_cli/tests/bench_run/commands.rs`, `hbs_link/src/command.rs`의 시험.
- cargo와 gate는 돌리지 않았다(검토 지시). 결함은 모두 코드를 읽어 실패 방식을 따라간 것이다.

## 수용 기준 대조

| 기준·항목 | 근거 | 판단 |
|---|---|---|
| ACC-5.1 중단점에서 보내기 전 멈춤, 그룹 안 Step In, Step Over·Out, 낡은 토큰 거부 | `walk.rs`의 `Work::Start` 앞 `debug.visit`, `debug.rs`의 `Goal`, `suspend_before_dispatch_...`, `stepping_over_the_group_...`, 실제 프로세스 `real_debug_...` | 있음 |
| ACC-5.1 벤치 정지 기한, 유지, 만료 시 안전 순서만 | `control_boundary`의 `pause_at`, `KeepPaused`, `interactive_debug_keep_replaces_...` | 있음 |
| ACC-5.1 멈춤 중 제어 상실 | `hold_after_the_failed_read_...`, `real_debug_eof_while_held_...`, `port_lost`의 디버그 정지 허용 | 있음 |
| UC-5.4 실패에서 멈춘 뒤 계속·정지 | `stop_now`가 실패를 `debug_failure`에 보관하고 재개 때 `run_stop` | 재개 길에 시험 없음(F5) |
| 수동 조작: 가드, 무장, 한계, 되읽기·기록부 앞 전원 호출 없음, 잃은 쓰기 재전송 없음, 수동 중 EOF | `manual.rs`, `manual_guards_...`, `manual_power_waits_...`, `manual_loss_...`, `manual_eof_...` | 엔진은 있음. 제품 호스트에서 정지 중 수동과 디버그 제어가 겹치면 세션이 끝남(F1) |
| ACC-5.3 콜백: 역할 묶음, 효과 등급, 가드를 지난 호출만, 끝난 부모, 기한, 측정 출처 | `command.rs`, `link/command.rs`의 `Exchange`, `values::finished`의 근거 대조, `only_the_bound_role_...`, `output_requires_...`, `a_command_cannot_promote_...` | 있음. 동사 콜백의 가드 거부가 기록되지 않음(F2), 신원 불일치가 실행을 멈추지 않음(F3) |
| 전원 역할의 워치독, 개발 중 팩과 무인 허가 | `selected_power_roles`의 `Use::Code`, `check_unattended`, `check_permit_packs`, `a_callback_capable_of_energizing_...`, `a_human_can_arm_a_development_device_...` | 있음 |
| HB-23 | `begin_command`가 벤치 대상만, 사전 점검이 시뮬레이션에서 `CannotSimulate` | 있음 |
| 4단계 둘째 수정 회차의 엔진·링크 몫(허가 수명 1~86,400초, 신원 불일치의 허가 거부, `health_declared`, `arming_deadline`, 버스 열기 의도와 `hbs safe`의 SafeOnly 확인, `idle_control_loss`) | `engine.rs`, `arming.rs`, `session.rs`, `bus_open.rs`, `recovery.rs`, `live.rs`, 수명 경계 시험(86,400 통과, 86,401 거부) | 렌즈 A에서 새 결함 없음 |
| 관문 목록의 5단계 행(지시 "결함 장치", 계획 "관문에 … 추가한다") | `safety-gate.md`에 5단계 절이 없음 | 없음(F4) |

## 결함

F1 [주요] `hbs_cli/src/run_bridge/debug.rs:106-117`(`apply_debug`), `hbs_cli/src/bench/drive.rs:341-346`, `hbs_engine/src/control.rs:58-61`. 디버그 제어는 허용되지 않는 상태에서 장비 동작 없이 거부되어야 한다(`hbs_wire.md` "실행 디버그 제어": "허용되지 않는 상태에서는 장비 동작을 보내지 않는다. 수락 응답은 기존 requested 모양"). 판정 64 K6·K7(오류로 끝나는 벤치 고리는 엔진 사다리를 돌릴 수 있으면 돌린다).
   실패 방식: 대화형 벤치 실행이 중단점에서 멈춘 동안 `bench.manual`(at=halted)로 수동 읽기를 보내고, 그 장비 답이 오기 전에 같은 토큰으로 `run.debug_control`의 continue(또는 step-in, step-over, step-out)를 보낸다. 엔진은 `SessionControl::Resume`에서 `UnexpectedInput("a manual request is outstanding")`을 낸다(엔진 시험 `manual_at_a_breakpoint_...`가 이 `Err`를 기대한다). 그러나 호스트의 `apply_debug`는 `DebugRejected` 밖의 오류를 그대로 올리고 drive는 `CliError::Engine`으로 끝난다. 그래서 벤치 세션 전체가 엔진의 끝 안전 없이 닫히고(어댑터 EOF의 저장 계획에만 기댐), 실행 기록은 끝 상태 없이 남고, 클라이언트는 Debug 꼴 글(`UnexpectedInput { detail: ... }`)을 받는다. 기대: 그 제어 하나만 거부되고 세션, 실행, 걸린 수동 요청은 그대로다. 이 겹침을 보는 제품 시험이 없다(정지 중 수동은 엔진 시험만 있다).

F2 [주요] `hbs_engine/src/walk.rs:513-546`(`CommandAction::admit`), `hbs_engine/src/command.rs:518-534`. `hbs_engine.md` 계약 39 절("host.invoke는 실제 역할의 동사나 읽기에 기존 가드·무장·한계·기록 순서를 적용한다"), AGENTS 2절의 2·6.
   실패 방식: 콜백 `host.invoke`가 한계를 넘는 값(예: 최대 12 V인 역할에 `set voltage=50 V`), 무장 없는 energize 동사, 범위 밖 인자, 명령 선언 밖 효과의 동사를 부른다. 가드나 `prepare`가 거부해 장비 호출은 없다. 그러나 거부는 `Detail`로 바뀌어 팩에 `rejected`로만 가고, 실행 기록에는 거부된 action 줄이 없다. 팩이 그 거부 뒤에도 `done`과 출력으로 끝내면 기록은 그 명령의 통과만 보인다. 같은 함수의 읽기 콜백 거부는 `line.refused(...)`로 기록되므로(`command.rs:507`) 동사만 빠진다. `only_the_bound_role_and_declared_effect_can_make_a_checked_call`은 팩에 간 `Rejected`와 호출 수만 단언하고 기록 줄을 보지 않아 이 빠짐을 잡지 못한다. 기대: 스크립트 줄의 가드 거부와 같은 거부 줄(역할, 동사, 인자, 거부 원인)이 명령의 줄 위치로 남는다.

F3 [차단] `hbs_engine/src/walk.rs:558`(`CommandAction::advance`의 `Progress::Mismatch` → `CommandProgress::Refused`), `walk.rs:4309-4332`, `command.rs:561-569`. 설계 7장 44행("다르면 그 호출을 거부하고 안전화하며 두 값을 기록한다"), `hbs_engine.md` 16.11의 7과 `identity_mismatch` 행("destructive 호출이 거부되고, 실행이 안전화되고"), 같은 파일의 줄 길(`Progress::Mismatch => return Ok(true)` → `mismatched`)과 놓기 길의 주석("Another board: nothing but the end safing goes to it"), 수동 길(`run.emergency`)이 지키는 규칙.
   실패 방식: 선언 효과에 `destructive`가 있는 코드 명령과 `[identify]`가 있는 DUT 프로필로 벤치 실행을 한다. 다른 보드가 물려 있어 콜백의 destructive 동사 앞 신원 읽기가 다른 값을 돌려준다. 그 호출은 거부되고 `identity_mismatch` 고장 줄은 남지만, 엔진은 그 콜백에 `rejected`만 답하고 명령과 실행을 계속한다. 팩의 다음 energize·setpoint 콜백, 명령 뒤의 스크립트 줄, 남은 테스트가 불일치로 드러난 보드에 나간다. 기대: 스크립트 줄과 수동 조작처럼 신원 불일치에서 실행이 멈추고, 그 보드에는 끝 안전화만 간다. 이 길의 시험이 없다. 장비 안전 쪽 규칙의 fail-open이라 차단으로 적는다. 판정은 주도 세션이 한다.

F4 [주요] `docs/interfaces/safety-gate.md`(6절 뒤에 5단계 절이 없음). 지시 "지키는 것 · 결함 장치"(4~7단계가 더하는 동작 위치의 결함 장치는 `safety-gate.md`와 그 단계 계획의 결함 행대로, "보고서는 관문 목록의 새 행마다 그것을 닫는 시험이 어느 결함을 쓰는지 적는다"), `plan-5.md` 끝 문단("관문에 콜백의 수명·지연·선언 밖 호출, 수동·디버그 변경과 제어 유실, 장비 RSP·대역 DLL의 오류·기한·EOF, 기록 실패를 추가한다"), 판정 68·77.9의 칸 꼴.
   실패 방식: 5단계가 더한 동작 위치(콜백의 장비 호출, 수동 읽기·쓰기, 정지 중 수동, 디버그 정지·유지·만료, 실패에서 멈춤)가 관문 목록의 어느 행에도 없다. 그래서 위치×결함 칸(거부, 무응답·기한, 답 전 종료, 제어 EOF, 기록 실패, 한계 위반)이 시험 이름이나 `해당 없음(이유)`로 채워졌는지 대조할 수 없다. `report-5.md`는 "4단계 보고의 관문표"를 가리키지만 그 표에는 5단계 위치가 없다. 실제로 F1(정지 중 수동 × 디버그 제어)과 F3(콜백 × 신원 불일치)은 이런 칸이 있었다면 비었을 자리다. 렌즈 E와 겹친다.

F5 [주요] `hbs_engine/tests/debug/mod.rs:145-169`, `hbs_engine/src/walk.rs:1070-1081`, `walk.rs:1788-1800`. AGENTS 9절 "새 시험마다 그것이 잡을 변이 하나", UC-5.4(정지하면 정리를 거친다).
   실패 방식: `pause_on_failure`로 멈춘 뒤의 시험은 제어 EOF 하나뿐이다. continue, step, stop으로 재개하는 길(`section.debug_failure.take()` 뒤의 `run_stop`)을 지나는 시험이 없다. 예를 들어 재개 때 보관한 실패를 `run_stop` 대신 버리고 `done`으로 넘기는 변이를 넣으면, 준비에서 실패한 테스트의 본문이 이어 실행되거나 실패한 줄 뒤의 줄이 장비로 나가는데 어떤 시험도 실패하지 않는다. 기대: 실패에서 멈춘 뒤 각 재개 조작이 원래 실패로 그 구역을 멈추고 정리로 가는 것을 단언하는 시험.

F6 [주요] `hbs_cli/src/bench/manual.rs:428`, `manual.rs:438-441`, `hbs_cli/src/run_bridge/debug.rs:113`, `run_bridge/debug.rs:67,70,73`, `hbs_cli/src/engine_control.rs:930`. 판정 78.4("제어 통로의 `detail`에는 호스트가 지은 문장을 싣지 않는다. 장비·OS·파일이 낸 원문이나 닫힌 철자만 싣는다. 불리언과 Rust `Debug` 꼴은 화면에 나오지 않는다").
   실패 방식: 가드가 거부한 수동 요청의 답 `ManualResult.detail`이 `format!("{r:?}")`(예: `LimitRefused([LimitNote { ... }])`)이고, 다른 결과의 detail은 `"{kind} · {text}"`로 엔진이 지은 영어 문장(`external command interrupted`, `safety interrupted manual admission`)을 싣는다. 디버그 제어의 거부 detail도 엔진 문장(`stale debug token`, `operation unavailable in this debug state`)이나 `format!("{error:?}")`다. 이 글이 제어 통로의 바이트가 되고 화면에 닿을 수 있다. 기대: 닫힌 철자와 원문만. 렌즈 C와 겹친다.

F7 [경미] `hbs_engine/src/command.rs:396-397`. 설계 8장("일시 정지는 명령 사이에서 걸린다").
   실패 방식: 코드 명령이 도는 중에 F6(pause)을 누르면 `pause_requested`가 서고, 그 명령의 남은 콜백은 모두 `script control prevents a new callback`으로 거부된다. 명령이 끝난 뒤 멈추는 대신 명령의 결과가 바뀐다(대개 실패). F2 때문에 그 거부는 기록에도 없다. 기대: 걸린 명령은 끝까지 돌고 그 뒤 경계에서 멈추거나, 다르게 정한다면 계약에 적고 거부를 기록한다.

F8 [경미] `hbs_engine/src/walk.rs:5066`, `walk.rs:532`, `hbs_cli/src/bench/drive/commands.rs:133,147`. 판정 77.7·78.4의 같은 갈래.
   실패 방식: 코드 명령의 결과 불명은 기록 `node_error`의 cause text에 `format!("{} {:?}", detail.kind, detail.text)`(예: `deadline Some("external command deadline elapsed")`)로 남는다. 콜백 가드 거부는 `format!("{e:?}")`로, 팩에 가는 거부 detail은 `format!("{}: {:?}", d.kind, d.text)`로 Rust Debug 꼴이 된다. 기대: 철자와 원문을 나눠 싣는다.

## 계약의 문제

1. `hbs_engine.md`의 계약 39 절은 한 문단뿐이다. 디버그 제어(정지할 위치, 토큰 증가, 상태 전이, 실패에서 멈춤, 정리 구간은 멈추지 않음), 수동 조작의 위치 규칙(유휴와 정지 중, 걸린 호출과 겹침), `Owner::Manual` 점유의 수명, 콜백의 신원 규칙은 엔진 계약에 없고 `hbs_wire.md`와 `hbs_record.md`의 문장에 흩어져 있다. F1·F3 같은 겹침을 계약 글만으로 판정할 수 없다.
2. 코드 명령이나 수동 요청이 걸린 동안의 Stop은 정리를 거치는 정지가 아니라 비상 안전 순서다(`control.rs:30-32`). 보수적인 선택이지만 UC-5.4의 "정지하면 정리를 거친다"와 다르고, 어느 계약에도 적혀 있지 않다.
3. `run.debug_control`의 거부에는 닫힌 철자 표가 없다(오래된 토큰, 허용되지 않는 상태, 끝난 실행, 걸린 수동 요청). F6의 detail을 고치려면 철자를 계약에 먼저 정해야 한다.
4. 조작 가능 여부의 표가 둘이다: 모델 쪽 `hbs_debug`의 live 표와 엔진의 `debug_request`. 정지 중 수동처럼 엔진만 아는 상태에서는 두 표가 다르게 답한다. 어느 쪽이 기준인지 계약에 없다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 위 결함은 코드를 읽어 따라간 실패 방식이고 실행으로 재현하지 않았다.
- `hbs_cli/src/bench/observation.rs`(4단계 둘째 수정 회차의 큰 몫), `monitor.rs`, `probe_report.rs`, `packs/management.rs`, `packs/command_test.rs`는 렌즈 A의 질문(제어·가드·기록 순서)에 닿는 곳만 훑었다. 그 몫은 렌즈 C·D·F가 본다.
- `hbs_cli/tests/bench_run/interactive/*`의 4단계 관문 시험이 칸을 단언하는지(판정 78.2)는 렌즈 E의 몫이라 대조하지 않았다.
- GDB·TRACE32 드라이버가 `declares_safety_timing`을 끌 때 엔진이 무장을 거부하는지는 엔진 쪽 예산 계산까지만 따라갔고 드라이버 쪽은 보지 않았다(렌즈 B).
- `hbs_debug`의 live 표와 엔진 상태 전이를 칸마다 대조하지 않았다.
- 실제 장비, 포트, DLL, Python, GUI는 열지 않았다.

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요
