# S47-X 7단계 검토 (렌즈 D: 엔진, 디버그, 지식 통로)
- reviewed_commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | base: d793800fff2bdeccba120ab2bcb9df92dc0ce0ef (범위 1은 6d48d88de32ced0732d5c2db74c4c1759ead17cb...38271668) | verdict: 수정 필요

## 수행한 검증

- 읽은 것: 루트 `AGENTS.md`, `brief.md`, `scope.txt`, `plan-7.md`, `report-7.md`, `review-brief-7.md`, 판정 85·87~90절, 계약 36(`hbs_runs.md`), 41(`hbs_knowledge_mcp.md`), `hbs_station.md`·`hbs_engine.md`·`hbs_cli.md`·`safety-gate.md`의 해당 절, `ux.md` 3절, main의 `dependencies.md`·`wire-keys.txt`·`wire-fields.txt`.
- 범위 1(`6d48d88d...38271668`): 렌즈 D의 크레이트(`hbs_engine`, `hbs_engine_client`, `hbs_runs`, `hbs_station`, `hbs_debug`, `hbs_link`, `hbs_knowledge_mcp`, `hbs_wire`, `hbs_rpc`)에는 바뀐 것이 없다.
- 범위 2(`d793800f...499ca9d4`): 33a7db1d(S7-DEBUG)와 a45e9f0f(S7-N-KNOW)는 차이를 끝까지 읽었다. d134b8c2(S7-N2)에서는 `protection.rs`의 덩어리를 읽었다. 4df7aa94·c108e684·416de225·3c3d81c9에서는 렌즈 D 크레이트와 `hbs_cli`의 엔진·벤치 몫을 읽었다. 이 넷의 바뀐 줄은 화면 글과 언어 선택뿐이었다. 안전 논리, 가드, 무장, 장비 링크가 바뀐 줄은 찾지 못했다.
- 판정 89의 실패 기록: `D:\hbstudio\target\lead\adr38-main-full.log`, `target\testkit\case-7232-13\testkit-worker.stderr`, 실행 기록 `target\testkit\group-debug-session-55576-0\project\.hbstudio\runs\20261124T130853Z-00000001\run.jsonl`(28줄)을 읽었다.
  - 보고가 든 사건 번호와 기록이 맞다. 4·7·10·14·18은 `pause paused`, 6은 `enter call:6`, 17은 `leave call:6 ran_to_end`, 19는 `control_lost heartbeat_expired`(테스트 파일 7행), 21~26은 두 역할의 `safe`·되읽기·`end_state`, 27은 `tail`이다. 실패한 모델 값은 `cause: Stopped, exit: Some(Errored)`, 기록은 `control_lost: true`이다.
  - 판정 89.1의 "첫 `AtBreakpoint` 전에 끝났다"는 실제와 다르다. 멈춤 다섯 번 뒤에 제어 상실이 왔다. 보고의 읽기가 맞다.
  - 중단점은 시작 요청 자체에 실린다(`hbs_runs/src/control.rs` `start_selection`의 `DebugStart { breakpoints, .. }`). 그래서 "중단점 목록이 늦게 닿는다"는 가설은 구조상 해당하지 않는다.
- 원인 대조:
  - 엔진(`hbs_cli/src/engine_control.rs:391-462`)이 `last_heartbeat`를 새로 잡는 곳은 initialize, connect, 실행 시작, heartbeat 메시지뿐이다(511·600·680·714·778행). 디버그 조작은 기한을 새로 잡지 않는다.
  - Station의 심박(`hbs_station/src/session.rs:233-258`)은 `background_executor().timer(500 ms)`를 쓰고, 앞 심박의 답을 받은 뒤에 다음 타이머를 건다.
  - 고정한 Zed 커밋의 `scheduler` 크레이트(`test_scheduler.rs`의 `block_until`, `park`, `advance_clock`)에서는 park를 허용하면(`hbstudio/tests/run/real.rs:21`) 시험 시계가 park한 실제 시간만큼만 흐른다. `run_until_parked`는 시계를 밀지 않는다.
  - 그래서 하네스 안에서 심박은 park한 시간이 500 ms 쌓일 때만 간다. 옛 시험은 부하(2.5 s가 8.7 s로 늘어남) 아래에서 실행 시작부터 3 s를 넘겨 `heartbeat_expired`가 났다.
  - 제품 쪽 원인도 확인했다. 제어 상실 뒤 엔진은 `observe_debug`(`hbs_engine/src/debug.rs:262`, `safety.is_some()`)에서 `StopRequested`를 알린다. 옛 `finished()`는 이 상태를 `Stopped`로 옮겼다. 보고 89절의 두 갈래(모델의 원인 오표시와 시험의 심박 시각)가 둘 다 맞다.
- 새 실행 모델:
  - `stop_acknowledged`는 정지 RPC가 승인될 때만 켜진다(`control.rs:277`, `315`).
  - `end()`(463-468행)는 기록의 첫 `ControlLost`(`load.rs`)가 있으면 `Finished`·`Stopped`를 `ControlLost`로 바꾼다.
  - `stopping` 동안 진행 아닌 사건은 미뤘다가 승인이 온 뒤 `drain`으로 반영한다. 끝 알림이 승인을 앞질러 원인이 바뀌는 차례는 찾지 못했다.
- `hbs_runs`의 `futures`:
  - main과 가지의 `dependencies.md` futures 행이 이미 `hbs_runs`를 일반 의존으로 적고 있다.
  - 범위 2에서 `Cargo.lock`은 바뀌지 않았다. 기능은 작업공간의 `std`, `async-await` 그대로다.
  - 쓰는 것은 `futures::channel::oneshot` 하나뿐이고 `block_on`은 쓰지 않는다.
- S7-N2의 무장·안전 동시 요청 시험(`hbs_cli/tests/bench_run/interactive/protection.rs:194-275`): 답을 요청 id로 모으게 바뀌었다. 안전 순서의 회귀를 숨기지 않는다고 판단한다.
  - 안전 순서는 여전히 다음 단언들이 고정한다.
    - 장비 바이트 `ID? HEALTH? PROT? OFF`: 요청 뒤에 보호 쓰기가 없고, `OFF`는 취소된 `PROT?` 뒤에 있다.
    - 끊긴 무장의 답이 `MakingSafe`와 `arming_interrupted`를 싣는다.
    - 안전의 답이 `SafeUnconfirmed`이고 채널은 `Unknown`이다.
    - `Armed` 알림이 없다.
    - 뒤의 `Keep`이 거부된다.
  - 이 시험이 더는 보지 않는 것은 두 답 사이의 차례뿐이다. `hbs_cli.md`, `hbs_wire.md`, `safety-gate.md`에서 그 차례를 정한 글은 찾지 못했다.
  - 늦게 온 옛 답은 `BenchObservation.revision`이 막는다(`hbs_wire/src/control/bench.rs:116-118`, `hbs_station/src/bench.rs:335-414`, `tests/bench/revisions.rs`).
- S7-N-KNOW:
  - `"excerpt"` 키는 이제 `hbs_wire/src/knowledge/mcp.rs:25-28`에만 있다.
  - `hbs_wire`와 `hbs_rpc` 밖의 Rust 글에서 `"offset"`, `"excerpt"`, `"tools"`를 JSON 키로 쓰는 곳을 훑었더니 없었다. main의 `wire-keys.txt`는 `hbs_rpc`를 제외한다. 그래서 보고가 요청한 이름 셋을 목록에 넣어도 가지의 Rust 글과 부딪히지 않는다.
  - 바이트는 전과 같다. `Vec<u8>`과 `&[u8]`은 같은 JSON 배열로 직렬화된다.
  - 협상 시험은 initialize 결과 전체를 손 기준(`handshake-results-v2.json`)과 견준다. 쪽 시험은 `offset`을 `names::OFFSET`으로 바꿔 넣는다.
- 장비 안전(AGENTS 3절):
  - 범위 2의 추가 줄에서 `env::var`, `Command::new`, `Tcp*`/`UdpSocket`, `LoadLibrary`, `sleep`, `#[allow`, `#[ignore`를 훑었다. 찾은 것은 `presentation.rs`의 `unwrap_or_default()`(언어 기본값 영어) 하나다.
  - `withhold_foreground_heartbeat`는 `fixtures` 기능에만 있고 dev 의존에서만 켜진다. 장비 쪽으로는 fail-closed인 방향(심박을 끊어 제어 상실로 감)이다.
  - `--lang`과 `export`는 벤치 경로에 닿지 않는다.
  - 실장비 경로를 여는 스위치나 우회로는 찾지 못했다.
- cargo는 돌리지 않았다(검토 초점의 지시).

## 수용 기준 대조

| 항목 | 판단 |
|---|---|
| 판정 89.2: 원인이 제품인지 시험인지와 근거 | 보고 89절에 원인과 근거가 있고 기록과 맞다. 제품 수정(`end()`의 기록 원인, 승인 뒤에만 `Stopped`)이 코드에 있다. 시험은 정지 사건마다 심박을 하나 보낸다. 다만 "사람 요청이 아닌데 `Stopped`"를 잡는 시험이 없고(F1), 시험이 벽시계에 기대는 몫이 남는다(F3) |
| 판정 87.4.1: 오류 발췌 키와 손 바이트 | 키는 `hbs_wire`에 있고, `{"tools":{}}`와 `"offset":` 치환은 fixture와 `names`로 옮겼다. 옮긴 오류 경로에는 시험이 없다(F5) |
| S7-N2의 동시 요청 시험 | 안전 순서는 장비 바이트와 상태 단언이 고정한다. 결함 없음 |
| `hbs_runs`의 `futures` | 의존성 대장과 맞고 lock 변경이 없다. 결함 없음 |
| AGENTS 3절 | 결함 없음 |
| ACC-7.5(렌즈 C와 겹침) | `hbs_runs`의 끝 원인 글이 고정 어휘와 다르다(F2) |

## 결함

F1 [주요] `crates/hbs_runs/src/control.rs:406-412`(`finished()`의 `stop_acknowledged`), `crates/hbstudio/tests/run/stage_five.rs:613-649`(`losing_control_at_a_breakpoint_preserves_the_recorded_cause`). 어긴 요구: AGENTS 9절의 시험의 질, 판정 89.2("정지 원인이 사람의 요청이 아닌데 `Stopped`로 기록되는 경쟁").
   실패 방식: `finished()`를 S7-DEBUG 앞의 판단("phase가 `StopRequested`이면 `Stopped`")으로 되돌려도 모든 시험이 지난다.
   - 새 시험은 기록에 `control_lost`가 있으므로, `end()`의 466행이 `Stopped`를 `ControlLost`로 바꾸어 그 변이를 가린다.
   - 사람이 정지하는 시험(`close.rs`, `hbs_runs/tests/runs/replay.rs`, `breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame`)은 두 판에서 결과가 같다.
   - 엔진 쪽 `StopRequested`(`DebugChanged`)를 넣고 control_lost 없이 끝내는 시험은 `hbs_runs`, `hbs_view_run`, `hbstudio` 어디에도 없다.
   - 그 변이에서는 엔진이 스스로 `StopRequested`를 알리고 기록에 control_lost가 없는 디버그 실행이 아무도 정지를 누르지 않았는데 `정지 완료`로 끝난다. 엔진이 스스로 알리는 경우는 `hbs_engine/src/debug.rs:262`의 `safety.is_some()`이나 `simulator_safety`이고, 예를 들면 벤치 디버그 실행 중의 "안전 상태로"다.
   - 기대: 이 입력에서 사람 정지의 승인 없이 `Stopped`가 나오지 않음을 단언하는 시험이 있다.

F2 [주요] `crates/hbs_runs/src/lib.rs:140-168`(`RunOutcome::message`, `message_in`). 어긴 요구: `ux.md` 3절 고정 어휘("같은 뜻에 다른 낱말을 쓰지 않는다"), 판정 86.12(고정 어휘는 선언한 두 언어 쌍에서 온다), ADR 0037(ACC-7.5).
   실패 방식: 이 글을 두 언어로 단언하는 시험이 없다(`제어 상실`, `Control lost`, `"Ended"`를 보는 시험이 없음). 세 가지가 어긋난다.
   - 영어 화면에서 일반 종료한 실행의 실행 패널 상태(`hbs_view_run/src/panel.rs:133`)가 `Ended`다. ux 3절의 실행 상태 축과 선언 쌍(`hbs_schema/src/language.rs:178`의 `Finished => ("Finished", "끝남")`)은 `Finished`다. 같은 패널의 디버그 상태 글(`debug_controls.rs:74·90·99`)도 `Finished`다. `정지 완료`와 `끝남`은 선언 쌍을 쓰지 않고 글자로 다시 쓰여 있다.
   - S7-DEBUG가 들인 새 원인 글 `제어 상실 · heartbeat_expired`(`Control lost · …`)의 `제어 상실`은 ux 3절의 어느 표에도 없는 상태 문구다. 보고의 "리드에게 요청"에도 없다.
   - `message()`는 한국어로 고정되어 있다(141행). `hbstudio/src/assembly_run.rs:143-144`는 이 값으로 결과 보기의 "쓸 수 없음" 이유를 만든다. 그래서 영어 화면에도 `엔진 종료 · …`, `제어 상실 · …`, `… · 실행 기록 폴더가 없음`이 나온다.
   - 기대: 화면의 끝 원인 낱말은 고정 어휘의 선언 쌍에서 오고 화면 언어를 따른다. 새 낱말은 두 열로 ux 3절에 들어가거나 요청된다.

F3 [경미] `crates/hbstudio/tests/run/stage_five.rs:36-51`(`paused_real`과 그 주석). 어긴 요구: AGENTS 12절(프로세스 수준 시험은 사건으로 촉발한다), 판정 89.2.
   실패 방식: 이제 관찰한 정지마다 심박이 하나 간다. 남는 문제는 셋이다.
   - 엔진은 실행 시작과 심박에서만 3 s 실시간 기한을 새로 잡는다(`engine_control.rs:391-462`).
   - 시험의 Station 타이머는 시험 스레드가 park한 실제 시간과 명시적 전진으로만 흐른다.
   - 그래서 다음 구간 가운데 하나라도 시험 스레드가 바쁜 채(settle, draw, 분석) 실시간 3 s를 넘으면 같은 `heartbeat_expired`와 `debug run ended early`가 난다: 실행 시작에서 첫 정지까지, 두 정지 사이, 마지막 정지에서 정지 승인까지. 판정 89의 부하는 2.5 s를 8.7 s로 늘렸다. 성패가 사건이 아니라 구간의 벽시계 길이에 달려 있다.
   - 주석 "GPUI's test dispatcher only advances its foreground heartbeat timer when the test moves the virtual clock"은 park하는 동안 시계가 흐르는 것을 빠뜨렸다. 보고 89절도 이 기제를 밝히지 않고 "지연이 기록에 없다"에서 멈춘다.
   - 기대: 이 시험의 성패가 구간의 실시간 길이에 달리지 않거나, 남는 한계가 보고에 이름 붙은 한계로 적혀 있다.

F4 [경미] `crates/hbs_runs/src/control.rs:233-238`(`request_debug_control`의 `!a.stopping` 조건). 어긴 요구: AGENTS 2절의 1·6(아는 대로만 말한다), 계약 36의 "같은 요청을 두 번 보내지 않는다"와 그 거부 낱말.
   실패 방식: 디버그 정지를 보내고 엔진의 답을 기다리는 동안 Shift+F5나 F10을 누르거나 중단점 바꾸기(`launch.rs:822`)가 가면 거부된다. 거부 이유는 진행 중인 실행이 있는데도 `쓸 수 없음(진행 중인 실행 없음)`(`RunError::NoActiveRun`, `lib.rs:228`)이다. 그 글이 알림과 `LaunchEvent::Failed`로 간다. 같은 상황에서 `stop()`의 이유는 `쓸 수 없음(정지가 이미 요청됨)`이다. 이 새 거부를 보는 시험이 없다. 기대: 거부 이유가 사실(정지 답 대기)과 맞다.

F5 [경미] `crates/hbs_knowledge_mcp/src/server.rs:76-90`, `crates/hbs_wire/src/knowledge/mcp.rs:25-28`(`with_excerpt`). 어긴 요구: 판정 87.4.1(S7-N-KNOW의 손 대화록), AGENTS 9절의 시험의 질.
   실패 방식: 옮긴 경로를 지나는 시험도 손 대화록도 없다. 이 경로는 해석할 수 없는 줄, 중복 키, 틀린 봉투를 받아 `-32700`·`-32011`·`-32600`과 `excerpt`를 돌려준다. `hbs_knowledge_mcp/tests`와 `fixtures/s6/knowledge`에는 그런 입력 줄이 없다. 그래서 키 철자를 바꾸거나, 발췌를 빼거나, 코드를 바꿔도 모든 시험이 지난다. 기대: 손 입력 줄과 손 기준 응답이 이 오류 응답의 바이트를 고정한다.

F6 [경미] `docs/interfaces/hbs_runs.md`(계약 36)의 "요청과 모델 사건" 절. 어긴 요구: 브리프의 계약 글 규칙, 판정 86.14("적히지 않은 공개 표면을 고친다").
   실패 방식: 공개 표면과 규칙 넷이 계약 36에 없다.
   - 공개 `EndCause::ControlLost(ControlLoss)`
   - `RunOutcome::message_in`
   - 기록에 control_lost가 있으면 `Finished`·`Stopped` 대신 `ControlLost`가 된다는 규칙
   - `Stopped`는 정지 요청이 승인된 뒤에만 나온다는 규칙

   계약은 여전히 "실행 도중 제어가 끝나면 원인을 `EngineEnded`에 적고"만 말한다. 기대: 계약 글이 코드의 끝 원인 규칙과 같다.

## 계약의 문제

1. 엔진이 스스로 끝낸 실행의 모델 원인을 계약 36이 정하지 않는다. 안전 요청, 시뮬레이터 안전, 콘솔 신호로 기록이 `RunEnd::Interrupted`이고 control_lost는 없는 실행이다. S7-DEBUG 뒤로는 디버그 실행도 일반 실행처럼 `끝남`이 된다. 그런데 ux 3절에서 `끝남`의 뜻은 일반 종료이고, `hbs_engine.md` 1284행은 Interrupted를 성공 쪽으로 옮기지 않는다고 적는다. 어느 낱말이 맞는지 정해져야 F1의 시험이 무엇을 단언할지도 정해진다.
2. 동시에 걸린 두 벤치 요청(무장 중의 "안전 상태로")의 답 차례를 계약이 정하지 않는다. S7-N2가 시험을 id 수집으로 바꾼 근거는 "차례를 보장하지 않고 revision이 늦은 답을 막는다"인데, 그 근거가 계약 글에 없다.
3. 시험 하네스의 심박 관계가 하네스 규칙(`hbs_testkit.md`, `hbstudio` 시험 지원)에 적혀 있지 않다. Station 심박은 gpui 시험 시계를 따르고, 엔진 기한은 벽시계 3 s다. 실제 엔진으로 실행을 오래 여는 앱 시험은 모두 같은 조건을 갖는다. 지금은 `stage_five`의 두 디버그 시험이 그렇다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 보고가 말한 `run::stage_five` 다섯 시험 5회 연속 통과와 핵심 gate PASS는 확인하지 않았다.
- 실패 회차에서 시험 스레드가 park한 시간의 합은 기록에 없다. F3의 기제는 코드와 고정한 Zed 커밋의 원천으로 추론했다.
- `handshake-results-v2.json`의 `initialized` 값이 손으로 쓴 것인지 확인할 수 없다. 그 `instructions` 글은 서버 원천(`hbs_wire/src/knowledge/mcp.rs:85`)의 글자와 같다.
- `hbs_engine`, `hbs_debug`, `hbs_link`, `hbs_rpc`는 두 범위에서 바뀌지 않아 이번에 다시 읽지 않았다. `observe_debug`의 해당 줄만 읽었다.
- `제어 상실`과 `Control lost` 글이 실제 화면에 어떻게 그려지는지는 소유자 확인 필요다.

REVIEW S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 verdict=수정 필요
