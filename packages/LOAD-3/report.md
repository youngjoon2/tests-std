# LOAD-3 보고
- rev: 23 | package: LOAD-3 | status: done
- branch: pkg/LOAD-3 | commit: f39c1da94ae885d98da6057707fc677925c5a782 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- **원인.** 갈래는 둘이다.
  - gpui 시험 스케줄러의 시계는 시험 스레드가 park할 때만 나아간다. 그런데 엔진의 3 s 임대는 실시간이다. 그래서 앱의 심장박동 타이머가 시험 스레드가 일하는 동안 멈췄다(`heartbeat_expired`). vendor의 15 s park 한도도 같은 구조에서 걸린다.
  - 시험의 시간 가정이 틀렸다: `fx_simmon`의 두 실행이 같은 실행 id를 쓴다.
- **고침.** 제품 계약, 상수, 끝 코드 표는 그대로다.
  - `hbs_station`: 심장박동 간격을 주입할 수 있게 했다(`heartbeat_every`). fixtures에 `time_heartbeat`를 더했다.
  - `hbstudio` 시험: 실시간 시계 스레드로 전경을 깨우는 `Lease`/`keep_lease`(0.5 s), 시험 시계의 1 s 맥박 `pulse`를 더했다.
  - `fx_simmon`의 `await_readings`는 `run_until_parked` 뒤에 행을 본다.
  - 임대가 판정을 정하는 넷은 `supervise_alone`으로 감독한다.
  - 문서: `hbs_station.md`, `hbstudio.md`, `hbs_testkit.md`.

## 수용 기준별 근거
- 부하는 트리 전체를 Idle로 띄웠고, burner 8개, 한 번 540 s 이하였다(J122).
- 새 코드 최종: 80/80 통과.
- 같은 시각 짝 실행: 옛 코드 6/50 실패, 새 코드 1/50 실패(`fx_simmon` 첫 멈춤의 `heartbeat_expired`).
- gate와 같은 조건(`hbstudio` 400개): 400/400 통과.
- 기제 재현 시험 둘(커밋하지 않음): 전경 4.5 s 정지, 악수 17 s 지연.
- 새 시험이 잡는 변이:
  - `a_given_interval_times_the_ready_sessions_heartbeat`: 픽스처가 타이머를 그대로 둠, 한 번에 0번이나 2번 보냄, `Ready` 전 시작.
  - `the_lease_clock_wakes_a_passed_due_and_keeps_a_later_one`: 기한이 한꺼번에 깨거나, 지나도 깨지 않음.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
`hbstudio` 시험 398개 통과(193.9 s).

## 남은 것
- 전경이 약 2.5 s 넘게 멈추면 임대가 끝난다(제품과 같은 한계). 4.5배 느린 부하에서 1/50이었다.
- 제품 결함 후보(`hbs_view_monitor`):
  - 상황: 같은 실행 id의 다음 실행으로 모니터가 넘어간다.
  - 관찰: 새 행이 지어질 때까지 다음 실행의 머리 아래에 끝난 실행의 값이 보인다.
  - 기대: 다음 실행의 머리 아래에는 그 실행의 값만 보인다.
- 같은 위험이 남은 시험: `fx_brk/debug`, `fx_live`, `fx_replay/run`, `fx_start`, `aic_f/facts`. `fx_ask2`는 따로 판단한다.

## 리드에게 요청
1. 시험 표면(`time_heartbeat`, `keep_lease`, `pulse`)을 받아 달라.
2. `supervise_alone` 넷을 받을지 정해 달라.
3. 시험 스레드 밖에서 보내는 심장박동(계약 33d 변경)을 낼지 정해 달라.
4. 모니터의 옛 행을 맡을 꾸러미를 정해 달라.
5. 남은 시험을 옮길 후속을 정해 달라.

REPORT LOAD-3 f39c1da94ae885d98da6057707fc677925c5a782 gate=PASS