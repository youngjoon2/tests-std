# S7-STOP3 보고
- rev: 16 | package: S7-STOP3 | status: done
- branch: pkg/S7-STOP3 | commit: 292ae5bdca48ca88973e149f331c970edf7751d5 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- `crates/hbs_runs/src/lib.rs`: 공개 `AcceptedStops`(`None`, `Cleanup`, `SkippingCleanup`)와 `RunView::stops`. 엔진이 받아들인 사람의 정지를 스냅샷에 발행한다(디버그가 아닌 실행에는 엔진의 디버그 관찰이 없어서 화면이 첫 정지 뒤와 두 번째 정지 뒤를 가르려면 이 값이 필요하다).
- `crates/hbs_runs/src/control.rs`: S7-STOP2의 비공개 `Stops`를 `AcceptedStops`로. `stop()`(run.stop)의 거부 규칙을 디버그 실행과 같게: 정지 응답 대기(`stopping`)이거나 두 번째 정지까지 받아들여졌으면(`SkippingCleanup`) `StopAlreadyRequested`, 그 밖에는 보낸다. 받아들인 답은 `stop`과 디버그 Stop 모두 `stop_accepted`를 거쳐 `phase`와 `stops`를 같은 자리에서 발행한다. 오류 답은 나아가지 않는다.
- `crates/hbs_runs/src/fixtures/mod.rs`: `stop_requested()`는 `Cleanup`, 새 `second_stop_requested()`는 `SkippingCleanup`.
- `crates/hbs_view_run/src/panel.rs`: 디버그가 아닌 실행의 Stop: `실행 중` 켜짐, `정지 요청됨`이고 `SkippingCleanup`이 아니면 켜짐(누르면 두 번째 정지), `SkippingCleanup`이면 `쓸 수 없음(정지가 이미 요청됨)`, 그 밖은 `쓸 수 없음(정지할 실행 없음)`. 디버그 띠가 있는 실행은 계약 54의 표 그대로.
- 시험: `hbs_runs`의 `second_stop_of_a_run_that_is_not_a_debug_run_reaches_the_engine_once`와 손 각본 `second-stop-run.peer`(S7-STOP2 시험과 `Replay` 도우미 공유, S7-STOP2 시험에 `stops` 단언 두 줄), fixture 갱신, `hbs_view_run`의 새 창 없는 패널 시험과 손 각본, 기존 `run_panel_keeps_the_simulation_source_frames_and_separate_stop_states`의 Stop 단언을 새 규칙으로.
- 문서: 계약 36(`hbs_runs.md`), 계약 58(`hbs_view_run.md`).

## 수용 기준별 근거

1. 재생 짝으로 디버그가 아닌 실행: `stop` → `requested` → `StopRequested`·`Cleanup` → 다시 `stop`이 `Ok`. 마스킹한 journal이 각본의 요청 줄과 같다(run.stop 세 줄: 받아들여진 첫 정지, 오류로 답한 둘째, 받아들여진 두 번째 정지). base 규칙으로 되돌리면 `second stop after the accepted first: StopAlreadyRequested`로 실패. 끝은 `EndCause::Stopped`, `ExitCode::Errored`.
2. 첫 `stop`과 같은 update 안의 `stop`과 두 번째 정지의 응답 전 `stop`은 거부. `SkippingCleanup` 뒤의 `stop`은 거부되고 엔진에 가지 않는다. 오류(`invalid_request`)로 답한 정지는 받아들여진 것이 아니다(`ControlError`, `stops`는 `Cleanup`, 다음 `stop`은 다시 간다).
3. `run::second_stop::stop_in_stop_requested_sends_the_second_stop_once_and_then_turns_off_with_its_reason`(창 없음, 실제 Station 세션과 재생 짝): 그린 Stop 단추로 첫 정지, `정지 요청됨`에서 `Enabled`(두 언어의 그린 글과 상태), 다시 누르면 두 번째 정지, 그 뒤 두 언어에서 `Unavailable("정지가 이미 요청됨" / "Stop already requested")`와 그린 글 `정지 · 쓸 수 없음(정지가 이미 요청됨)` / `Stop · Unavailable (Stop already requested)`. 세션을 닫으면 각본이 실행을 끝낸다(`정지 완료`). journal의 run.stop은 정확히 두 줄.
4. 계약 36: "같은 정지를 두 번 보내지 않는다: 첫 정지와 두 번째 정지는 각각 한 번 가고, 정지의 응답을 기다리는 동안에는 아무 정지도 보내지 않는다". `Ended(Stopped)`는 "엔진이 실행을 끝낸 뒤". 정지 규칙을 실행 종류를 가리지 않는 글로. 계약 58: 디버그가 아닌 실행의 Stop 가용성과 이유 셋.
5. 핵심 gate PASS.

| 변이 | 실패하는 단언 |
|---|---|
| M1 `stop()`이 받아들여진 정지 뒤 모두 거부(base 규칙) | `second stop after the accepted first`(hbs_runs), `notice before the accepted second stop`(hbs_view_run) |
| M2 패널이 `정지 요청됨`에서 Stop을 끔(base 패널) | `Korean Stop after the accepted first stop`, `run_panel_keeps_...` |
| M3 패널이 두 번째 정지 뒤에도 Stop을 켬 | `English Stop after the accepted second stop`, `run_panel_keeps_...` |
| M4 `stop()`의 응답 대기 거부를 없앰 | `stop while the first stop awaits its reply` |
| M5 `stop()`의 `SkippingCleanup` 거부를 없앰 | `stop after the second stop was accepted`, S7-STOP2 시험의 두 번째 정지 뒤 `stop()` |
| M6 오류 답에도 정지를 받아들인 것으로 셈 | `stops published while the refused second stop was answered` |
| M7 `RunView::stops`를 발행하지 않음 | 두 hbs_runs 시험의 `requested.stops == Cleanup` |

## 설계 결정과 이유

- 상태의 원본은 모델의 `Active::stops` 한 곳이다. 상태 낱말은 두 경우 모두 `정지 요청됨`이다(새 고정 낱말 없음).
- `stop()`의 규칙은 디버그 Stop과 같다(엔진이 run.stop과 디버그 Stop을 같은 정지 횟수로 센다). `phase` 검사를 뺐다.
- 꺼진 Stop의 이유는 `정지가 이미 요청됨`(모델의 `StopAlreadyRequested`와 같은 글).
- 오류 답의 각본 값은 실제 엔진이 run.stop에 낼 수 있는 `invalid_request`.
- 패널 시험은 fixture 발행이 아니라 재생 짝과 Station 세션을 쓴다. 실행의 끝은 Station `end_session`의 종료 요청에 건다(사건 촉발, sleep 없음).
- 패널 시험의 journal 대조: `*`가 없는 줄은 바이트로, 있으면 메서드로(`ControlMethod::ALL`의 철자).

## gate 출력

```text
test run::second_stop::stop_in_stop_requested_sends_the_second_stop_once_and_then_turns_off_with_its_reason ... ok
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 디버그 띠의 Stop(계약 54의 표)은 두 번째 정지가 받아들여진 뒤에도 켜져 있고, 누르면 「쓸 수 없음(정지가 이미 요청됨)」 알림이 뜬다(S7-STOP2 그대로).
- 첫 정지의 응답을 기다리는 동안 패널의 Stop은 켜져 있고, 누르면 모델이 거부한다(응답 대기는 스냅샷에 없다).
- 셸의 Stop 명령과 Shift-F5는 패널과 같은 규칙을 따른다. 조립 시험은 범위 밖이라 Stop을 한 번만 본다.
- 화면에서 Stop을 두 번 누르는 흐름과 꺼진 단추의 글은 소유자 확인 필요.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 두 번째 정지가 받아들여진 뒤 디버그 띠의 Stop도 이유와 함께 끌지 정해 주기 바란다.

REPORT S7-STOP3 292ae5bdca48ca88973e149f331c970edf7751d5 gate=PASS
