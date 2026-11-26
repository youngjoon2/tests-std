# FX-LIVE 보고
- rev: 16 | package: FX-LIVE | status: done
- branch: pkg/FX-LIVE | commit: 1b7cbb586b199fb8b8a29205e20581a450be3fe4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

수정 회차 1이다. 앞서 보고한 커밋 9deff3fe 위에 두 커밋을 더했다(보고한 커밋은 다시 쓰지 않았다):
- b6e0fdbc: base b29ffa50의 병합
- 1b7cbb58: 수정

조율 폴더의 `report.md`는 하네스가 쓰기를 막아 이 본문 전체를 마지막 메시지로 낸다.

## 변경 요약

**결함별로 한 일**

- **F1 [주요] 고침.** 타깃 상태로 세는 것은 이 실행의 기록에 든 `read` 줄뿐이다.
  - `Engine::handle`은 실행이 시작 전 단계(`Stage::Unstarted`)를 떠나는 입력에서 적어 둔 읽기를 지운다. 이것이 유일한 장치이고, `return_to_bench`의 지움은 겹쳐서 뺐다.
  - 읽기는 기록이 받는 줄만 적는다. `record_failed`로 버린 줄은 적지 않는다(`retain` 뒤에 적는다).
  - 그래서 이 실행의 멈춤에서 한 수동 읽기(`cause: manual`)는 센다. 유휴의 수동 읽기와 앞 실행의 읽기는 세지 않는다.
  - 1회차 보고의 "수동 읽기는 세지 않는다"는 틀린 글이었다. 계약 글(`hbs_engine.md`, `hbs_wire.md`, `hbs_cli.md`)을 코드와 맞췄다.
  - 시험은 벤치 꼴이다(F5와 같은 시험).
- **F2 [주요] 고침.** 새 알림 `run.debug_inspection`을 두었다. 엔진에서 클라이언트로 가는 알림이고 정상 차선이며, 몸은 `{run, token, inspection}`이다.
  - **다리(`hbs_cli` `run_bridge/debug.rs`).** 그 토큰에 마지막으로 보낸 들여다보기를 지닌다. 관찰할 때마다 `Engine::inspection()`과 대어 보고, 다를 때만 하나를 세운다.
    - 그 토큰의 관찰이 아직 나가지 않았으면 그 관찰의 `inspection`을 바꾼다.
    - 토큰이 바뀌면 세워 둔 것을 버린다.
    - 내는 차례는 디버그 답, 관찰, 다시 보냄이다. 제어 소유자가 `Method::DebugInspection`으로 보낸다.
  - **토큰 규칙.** `run.debug_changed`와 그 토큰 규칙은 바꾸지 않았다. 멈춤의 토큰은 그대로라 계속·정지·단계는 다시 보냄 뒤에도 받아들여진다.
  - **클라이언트.** 새 사건 `ClientEvent::Inspection`을 두었다. 받는 것은 다음이 모두 맞을 때뿐이고, 그 밖은 원문을 가진 프로토콜 끝이다.
    - 시작이 `inspect`를 청했다.
    - 활성 실행이 같다.
    - 토큰이 지금 쥔 디버그 토큰과 같고, 그 관찰이 멈춤이었다(`halt_clocked`).
    - 관측자에 구간 시작이 있으면 그 멈춤의 관찰에 시계가 있었다.
  - **모델(`hbs_runs`).** 같은 토큰일 때만 `RunView::debug`의 `inspection`을 바꾼다. 받은 때·토큰·상태·줄·순간은 그대로다.
  - **패널.** `show`가 그 스냅숏으로 행을 다시 짓는다.
  - **계약.** 같은 커밋에 넣은 것:
    - `hbs_wire.md`의 FX-LIVE 절
    - 손 대화록 `fixtures/s9/live/manual.transcript`(새 파일, 벤치 꼴)
    - 정책 `wire-fields.txt`의 `run.debug_inspection`
    - `hbs_cli.md` 「멈춤의 토큰」의 고친 글
    - 기존 대화록의 바이트는 그대로다.
- **F3 [경미] 고침.** wire 시험 `a_list_past_the_bound_is_refused_when_read`를 더했다.
  - `held`, `targets`, `observers` 각각 64개를 지닌 `run.debug_changed`는 읽히고, 65개는 거절된다.
  - `run.debug_inspection`도 같다.
- **F4 [경미] 고침.** `hbs_cli` `run_bridge/debug.rs`에 컴파일 때 단언을 두었다: `const _: () = assert!(hbs_engine::INSPECTION_ENTRIES_MAX == control::INSPECTION_ENTRIES_MAX);`. 엔진은 순수 계층이라 wire를 모르므로 두 값을 다 아는 cli에 두었다.
- **F5 [경미] 고침.** 벤치 대화형 시험 `hbs_cli` `tests/bench_run/interactive/live.rs`를 더했다. 실제 `hbs.exe engine` 소유자를 쓰고 `bench/drive.rs`의 `send_debug_position` 길을 거친다.
  - 팬: 표준 드라이버와 루프백 재생 상대
  - 타깃: `fixtures/s5/debugger/native-rsp` 팩의 드라이버로 둔 재생 상대 `fixtures/s9/live/probe.peer`
  - 원천 `bench`를 본다.
- **판단 2.** 관측자 행의 한국어 `창이 열리기 전`을 `판정 구간 시작 전`으로 바꿨다. 영어 `window not yet open`은 그대로다. `hbs_view_run`의 코드·시험·`hbs_view_run.md`를 고쳤다.

**병합(b6e0fdbc)**

- 충돌은 둘이었고 두 쪽을 모두 지켰다.
  - `crates/hbs_engine_client/tests/hbs_engine_client.rs`의 mod 줄: `credit`과 `live`
  - `tools/policy/wire-keys.txt`: FX-LIVE 절과 FX-ASK1 절
- FX-ASK1이 기록의 판정 모드에 `Ask`를 더했다. 그래서 패널 관측자 행의 `match`에 `ask` 갈래 하나를 더했다(`hbs_view_run.md`의 모드 목록에도 넣었다).

**바뀐 파일(1b7cbb58)**

- wire
  - 코드: `control.rs`(Method 28에서 29, 방향·종류), `control/debug.rs`(`DebugInspection`), `bodies/debug_control.rs`, `mask.rs`
  - 시험: `tests/control/{live,masks,mod}.rs`
- 엔진: `engine.rs`, `inspect.rs`
- cli
  - 코드: `run_bridge.rs`(`Update::Inspection`), `run_bridge/debug.rs`, `engine_control.rs`
  - 시험: `tests/bench_run/interactive.rs`(시험 클라이언트가 새 알림을 받음), `tests/bench_run/interactive/live.rs`(새 파일)
- 클라이언트
  - 코드: `events.rs`, `state.rs`, `requests.rs`, `types.rs`, `lib.rs`
  - 시험: `tests/live/mod.rs`
- runs: `control.rs`, `tests/runs/{mod,live}.rs`
- view_run: `inspection.rs`, `tests/run/fx_live.rs`
- 손 fixture: `fixtures/s9/live/{manual.transcript, probe.peer}`
- 정책: `tools/policy/wire-fields.txt`
- 문서: `hbs_wire.md`, `hbs_engine.md`, `hbs_cli.md`, `hbs_engine_client.md`, `hbs_runs.md`, `hbs_station.md`, `hbs_view_run.md`

## 수용 기준별 근거

- **F1.** 시험 `bench_run::interactive::live::a_bench_halts_inspection_follows_the_calls_at_it_and_holds_only_this_runs_reads`가 본다.
  - 연결 뒤 유휴에서 `probe.state`를 읽는다(done halted).
  - 무장한 뒤 디버그 실행이 실패에서 멈추면 `targets == [{role: probe}]`(읽지 않음)이다.
  - 그 멈춤의 수동 읽기 뒤 들여다보기의 타깃은 `done`, `halted`다.
  - 실행 기록에서 Pause 전에는 probe 읽기가 없고, 첫 probe 읽기는 Pause 뒤의 `ReadCause::Manual`이다.
  - 변이 M1(시작의 지움을 끔)에서 "F1: the idle read" 단언이 실패함을 확인했다.
- **F2.**
  - 같은 벤치 시험이 실제 엔진으로 본다.
    - 멈춤의 수동 `cooler.stop` 뒤 같은 토큰의 `run.debug_inspection`이 오고, `held`가 비었다.
    - 수동 읽기 뒤 둘째 것이 타깃의 상태를 지닌다.
    - 멈춤 토큰의 `continue`가 받아들여진다.
    - 다시 보냄은 그 둘뿐이고, 관찰 토큰은 늘어나기만 한다.
  - 클라이언트: `hbs_engine_client` `live::a_halts_inspection_again_reaches_the_caller_at_the_halts_token`(손 대화록, 저널이 대화록의 요청 줄과 같음), `live::an_inspection_again_that_is_not_the_halts_is_a_protocol_fault`(앞 토큰, 아직 보지 못한 토큰, 청하지 않은 시작, 멈춤이 아닌 토큰).
  - 모델: `hbs_runs` `runs::live::a_halts_inspection_again_replaces_the_halts_and_keeps_the_halt`(보유 `cooler`에서 빈 보유로, 토큰·상태·줄·순간·`debug_received`가 같음, 계속이 감, 저널 일치).
  - 패널: `hbs_view_run` `run::fx_live::the_panel_shows_the_halts_inspection_now`(같은 벤치 멈춤에서 쌍 행이 `잡고 있는 자원 없음`이 되고, 타깃 행이 `타깃 상태 · probe · halted · 측정 · 벤치 드라이버 · 검증 수준 알 수 없음 · …`이 됨).
  - wire: `control::live::the_halts_inspection_again_reads_and_writes_the_hand_bytes`.
- **F3.** `control::live::a_list_past_the_bound_is_refused_when_read`. 변이 M5(`Inspection::read`의 `check_entries`를 무시)에서 "held past the bound"로 실패함을 확인했다.
- **F4.** 변이 M4(엔진 상한 65)에서 `hbs_cli`가 E0080 "assertion failed: hbs_engine::INSPECTION_ENTRIES_MAX == control::INSPECTION_ENTRIES_MAX"로 짓지 않음을 확인했다.
- **F5.** 벤치 시험이 타깃 상태의 `source == Bench`를 단언한다. 변이 M3(`inspect.rs`의 `source`를 `Source::Simulated`로 고정)에서 실패함을 확인했다.
- **판단 2.** `run::fx_live::the_panel_shows_the_halts_inspection_with_the_runs_monitor_values`의 기대 행이 `… · 줄 9 · 판정 구간 시작 전`이다.

## 설계 결정과 이유

- **새 알림을 둔 까닭.** `run.debug_changed`를 같은 토큰으로 다시 쓰면 동결된 토큰 규칙(같거나 작은 토큰은 프로토콜 끝)에 걸린다. 그래서 판단대로 새 알림을 두었다.
- **몸에는 상태와 시계가 없다.** 멈춤의 상태와 시계는 그 토큰의 관찰 것이다. 멈춤인지, 구간 시작의 시계가 있는지는 받는 쪽이 그 관찰로 판정한다. 클라이언트가 `halt_clocked: Option<bool>`로 지닌다.
- **다리의 다시 보냄은 바뀌었을 때만이다.** 시뮬레이션 세션은 입력마다, 벤치 구동은 효과를 다 낸 뒤마다 관찰하므로, 대어 보지 않으면 같은 것을 거듭 낸다.
  - 아직 나가지 않은 관찰이 있으면 그것을 고친다: 그 토큰의 첫 관찰이 낡은 것을 싣지 않게 하고, 알림 수를 줄인다.
  - 토큰이 바뀌면 버린다: 낡은 토큰의 알림은 클라이언트에서 프로토콜 끝이 된다.
  - 시뮬레이션의 멈춤에는 수동 조작이 없으므로, 사실상 벤치에서만 나간다. 길은 공용이다.
- **F1의 장치는 하나다.** 실행의 시작이 지운다(fix.md의 "실행의 시작이 앞의 것을 지운다"). 1회차의 `return_to_bench` 지움과 "시작한 뒤에만 적음" 조건은 겹치는 장치라 넣지 않거나 뺐다.
- **벤치 시험의 타깃 드라이버.** 처음에는 `dll_fault.rs`처럼 실제 TRACE32 드라이버와 시험 스탠드인 DLL을 썼다. 그 드라이버의 `initialize`가 EOF 기한과 지연 한도를 선언하지 않아 무장이 `safety_bound_unknown`으로 남는다. 그래서 `commands.rs`·`debug_faults.rs`가 쓰는 재생 상대(`hbs-peer.exe`)를 `native-rsp` 팩의 드라이버로 두고, 그 장치 대화록을 손 fixture `probe.peer`로 두었다. 팩 다이제스트는 시험이 계산해 자리 표시를 바꾼다.
- **벤치 시험의 실행 입력 다이제스트.** 타깃 팩이 든 이 프로젝트의 레지스트리 다이제스트는 손으로 알 수 없다. 그래서 첫 디버그 시작을 엔진이 `digest_mismatch`로 거절하면, 그 답의 다이제스트로 다시 시작한다. 시험하는 것은 다이제스트가 아니라 들여다보기라서 택했다.
- **기대 시계는 `adapter`다.** 벤치 시험의 타깃 상태 시계는 드라이버 답의 시계 그대로 `adapter`다. 기록이 지닌 값을 바꾸지 않는다.
- **새 시험이 잡는 변이.** 위 근거의 M1~M6에 더해 다음을 확인했다.
  - M7: 모델이 다시 보냄을 새 위치로 받아 `debug_received`를 새로 함. `runs::live`의 받은 때 단언이 실패한다.
  - M8: 패널이 처음 지은 행을 붙잡음. `the_panel_shows_the_halts_inspection_now`가 실패한다.
  - M2: 다리가 같은 토큰에서 다시 보내지 않음. 벤치 시험이 실패한다.
  - M6: 클라이언트의 토큰 대조를 뺌. "live-older"에서 실패한다.
  - 변이는 모두 편집 도구로 넣고 되돌렸으며, 되돌린 뒤 차이를 확인했다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2622 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 791 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **순서.** 수동 호출의 답(`bench.manual` 응답)과 `run.debug_inspection` 사이의 순서는 정하지 않았다. 두 길이 독립이다. 손 대화록은 답을 먼저 두었고, 클라이언트와 모델은 어느 순서든 받는다.
- **`hbs_wire.md` 33절 표.** 동결된 묶음 D의 표에 새 메서드를 더하지 않았다. FX-LIVE 절에 적었다.
- **소유자 확인 필요.** 실장비 벤치에서의 멈춤 들여다보기, 수동 호출 뒤의 다시 보냄, 화면의 행은 확인하지 못했다(시험은 장비 없이 재생 상대로만 본다).
- **1회차의 남은 것.** 1회차의 "멈춤의 토큰"과 "수동 읽기는 세지 않는다"는 이번 회차에서 고쳤다.

## 의존성과 lock 변경

없음

## 리드에게 요청

없음

REPORT FX-LIVE 1b7cbb586b199fb8b8a29205e20581a450be3fe4 gate=PASS
