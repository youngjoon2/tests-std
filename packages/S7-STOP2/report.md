# S7-STOP2 보고
- rev: 16 | package: S7-STOP2 | status: done
- branch: pkg/S7-STOP2 | commit: 491d7e7a38a67751e66100c28e964107a3eaeb1c | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 그대로 옮겼다.)

## 변경 요약

- `crates/hbs_runs/src/control.rs`: `Active`의 `stop_acknowledged: bool`을 `stops: Stops`(`None`, `Cleanup`, `SkippingCleanup`)로 바꿨다. 엔진이 사람의 정지를 받아들일 때마다 한 칸 나아간다(`request_debug_control`과 `stop` 둘 다의 성공 답에서). `request_debug_control`의 거부 규칙:
  - `stopping`(정지 응답 대기): 모든 조작이 `StopAlreadyRequested`다. D-F4 그대로다.
  - `stops != None`이고 Stop이 아닌 조작: `StopAlreadyRequested`다. D-F4 그대로다.
  - `stops == SkippingCleanup`(두 번째 정지도 받아들여짐)에서의 Stop: `StopAlreadyRequested`다.
  - 그 밖의 Stop은 보낸다. 받아들여진 첫 정지 뒤의 Stop이 여기에 든다.
  - `finished()`의 `Stopped` 판단은 `stops != None`이다(사람의 정지가 받아들여졌다).
- `crates/hbs_runs/tests/runs/second_stop.rs`(새 시험)과 `crates/hbs_runs/tests/runs/second-stop.peer`(손 각본): 재생 짝 `hbs-peer.exe`를 상대로 한 디버그 실행. `runs/mod.rs`에 `mod second_stop;`.
- `docs/interfaces/hbs_runs.md`(계약 36) "정지 요청, 실행의 끝과 그 원인" 절에 디버그 실행의 정지 규칙 네 줄.

## 수용 기준별 근거

1. `runs::second_stop::second_stop_reaches_the_engine_once_after_the_first_was_accepted`: 디버그 시작, `running`(토큰 1), Stop → 엔진이 `requested`로 답하고 `stop-requested`(토큰 2) → `Phase::StopRequested`이고 표가 Stop을 내준다 → 다시 Stop을 요청하면 `Ok`이고, 엔진이 받은 줄(마스킹한 journal)이 각본의 요청 줄(토큰 2의 `run.debug_control` `stop`)과 같다. 지금의 거부 규칙으로 되돌린 변이에서 `second stop after the accepted first: StopAlreadyRequested`로 실패한다.
2. 같은 시험: 첫 Stop과 같은 update 안의 Stop·Continue는 `StopAlreadyRequested`(답 전, journal에 둘째 줄 없음). 받아들여진 뒤 현재 토큰으로 Continue, StepOver, StepIn, StepOut, Pause, KeepPaused, ReplaceBreakpoints가 모두 `StopAlreadyRequested`. 엔진이 두 번째 Stop을 `busy`로 거절하면 Continue는 여전히 거부되고 다음 Stop은 다시 간다. 두 번째 Stop의 응답 전 Stop은 거부. 두 번째 정지가 받아들여진 뒤(토큰 3)의 Stop·Continue와 `stop()`은 거부. 끝은 `EndCause::Stopped`, `ExitCode::Errored`.
3. 계약 36에 더한 글이 위 규칙과 같다(정지 응답 대기, 받아들여진 뒤의 다른 조작, 두 번째 Stop 한 번, 두 번째 뒤의 Stop, 오류로 답한 정지).
4. 핵심 gate PASS.

| 변이 | 실패하는 단언 |
|---|---|
| 받아들여진 뒤 모든 조작 거부(base의 D-F4 규칙) | `second stop after the accepted first` |
| 응답 대기 중에만 거부(D-F4 앞 `499ca9d`의 규칙) | `Continue after the accepted stop` |
| 두 번째 정지 뒤의 Stop도 보냄 | `Stop after the second stop was accepted` |
| 응답 대기 중의 거부를 없앰 | `Stop while the first stop awaits its reply` |
| 오류 답에도 `stops`를 나아가게 함 | `second stop after the refused one` |

## 설계 결정과 이유

- 두 번째 정지는 한 번 보낸다(계약 36 "같은 요청을 두 번 보내지 않는다"). 엔진은 셋째 정지도 받지만 더하는 일이 없다.
- 오류로 답한 정지는 받아들여진 것이 아니다(첫 정지와 같다). 바쁨이나 낡은 토큰으로 거절되면 다시 누를 수 있다.
- `stop()`(run.stop)이 받아들여지는 것도 첫 정지로 센다. 엔진이 run.stop과 디버그 Stop을 같은 정지 횟수로 세기 때문이다. `stop()` 자체의 거부 규칙은 바꾸지 않았다.
- 각본의 끝은 시험이 보내는 심박 한 줄의 답으로 `run.finished`를 내어 사건으로 촉발한다(AGENTS 12절).
- 첫 Stop 직후의 거부 단언은 같은 `update` 안에 두어 "응답 전"을 결정적으로 만들었다.
- 각본은 손으로 쓴 데이터 파일이다(경로와 run은 마스킹, digest는 가짜 값).

## gate 출력

```text
test runs::second_stop::second_stop_reaches_the_engine_once_after_the_first_was_accepted ... ok
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 화면(범위 밖): 디버그 Stop 단추는 계약 54 표대로 `stop-requested`에서 켜져 있다. 두 번째 정지가 받아들여진 뒤 다시 누르면 「쓸 수 없음(정지가 이미 요청됨)」이 알림으로 간다.
- 화면에서 Stop 두 번은 소유자 확인 필요.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 디버그가 아닌 실행의 두 번째 Stop: ux 7절과 설계 7장 76행은 실행 종류를 가리지 않는데, 디버그가 아닌 실행에서는 모델의 `stop()`이 `Phase::StopRequested`에서 거부하고 실행 패널(`hbs_view_run/src/panel.rs:170`)도 Stop을 끈다. 같은 규칙이 필요하면 `stop()`, 계약 36의 11행, 패널이 함께 바뀐다.

REPORT S7-STOP2 491d7e7a38a67751e66100c28e964107a3eaeb1c gate=PASS
