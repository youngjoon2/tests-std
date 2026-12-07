# SIM-REAP 보고
- rev: 25 | package: SIM-REAP | status: done
- branch: pkg/SIM-REAP | commit: 43c59433fd7d4641219a5352c8c45f99be317188 | gate: PASS

## 변경 요약

- `hbs_rpc`의 `Reaped`에 `Unsettled { exit, failure }`를 더했다. 프로세스 자신은 끝났고, Job의 남은 구성원이나 파이프의 끝은 확인되지 않았다는 뜻이다. `StillRunning`과 `Failed`는 이제 프로세스의 종료를 보지 못한 때만 나온다. 기다리는 것과 한도는 그대로이고, 다 기다린 뒤 종료를 한 번 더 볼 뿐이다.
- 시뮬레이션: `Unsettled`는 기록하지 않고 종료 코드도 바꾸지 않는다. 확인하지 못한 것은 콘솔 한 줄로 말한다.
- 벤치: `Unsettled`는 앞처럼 실패이고 잠금을 풀지 않는다. 글만 바뀌었다.
- 탐색: `Unsettled`는 앞처럼 실패다. `driver_still_running` 대신 호스트의 거부와 두 언어의 이유를 준다.
- `hbs_testkit`에 시험 도구 `hold_member`를 더했다. 어떤 프로세스의 Job에 구성원을 하나 더하고 그 끝을 시험이 쥔다.

## 수용 기준별 근거

| 기준 | 시험 |
|---|---|
| 1 | `session::reap_tests::a_simulator_that_exited_before_its_job_is_empty_is_no_fault`: `hbs run` 전체. 기록이 `pass` 그대로이고 종료 0 |
| 2 | `session::reap_tests::a_simulator_that_does_not_exit_is_still_sim_not_exited_and_runs_on`: `sim_not_exited`, 종료 2, 시뮬레이터는 살아 있다 |
| 3 | `bench::reap`의 둘(`tests/bench_run/reap.rs`): 구성원이 남으면 실패하고 잠금이 남는다. 도는 드라이버의 글은 앞과 같다 |
| 3(탐색) | `bench::discovery::tests::a_discovery_driver_is_said_to_run_only_when_it_was_not_seen_to_exit` |
| 4 | `hbs_rpc.md`의 「한도 있는 회수」, `hbs_cli.md` 5·6.6·8.5절과 「꾸러미 SIM-REAP」, `hbs_link.md`의 「꾸러미 SIM-REAP」 |
| 5 | 아래 gate 출력 |

기준 1~3의 시험은 프로세스의 종료를 먼저 보고 한도 0으로 기다리므로 시간에 기대지 않는다.

변이를 넣어 돌린 결과(모두 되돌림). 벤치 시험을 `bench/connection.rs`에서 `tests/bench_run/reap.rs`로 옮기기 전에 돌렸다. 옮기며 본문은 그대로다.

| 변이 | 실패한 시험 |
|---|---|
| 끝난 프로세스를 `StillRunning`으로 | rpc 단위, 기준 1, 기준 3 |
| 프로세스의 종료만으로 `Exited`(잠금이 풀림) | rpc 단위, 기준 1, 기준 3 |
| 벤치가 `Unsettled`에서 잠금을 풂 | 기준 3 |
| 도는 프로세스를 끝난 것으로 | rpc 단위, 기준 2, 기준 3 |

## 설계 결정과 이유

- **정리 오류도 같이 다뤘다.** 시뮬레이터가 끝난 뒤의 정리가 오류면 앞에는 `sim_not_exited`(`reap`)였다. 목표 1에 따라 이것도 고장이 아니고 콘솔에만 말한다. 종료를 못 본 오류는 앞과 같다.
- **탐색에 새 철자를 만들지 않았다.** 그래서 이 경우의 오류 종류가 `io`에서 `invalid_request / bench_request_refused`로 바뀐다. 철자 없는 호스트 거부의 기존 꼴이다.
- **마지막 글.** 기다림의 길이와 사건을 비우는 양은 앞과 같다. `handshake_failed` 등의 `detail.text`는 다 읽지 못했을 수 있다. 기록에 표지를 더하면 새 낱말이라, 계약에 「그때까지 읽은 것」이라고 적고 콘솔 줄로 말한다.
- **`hold_member`의 방법.** 부모를 지정해 Job에 넣고 디버그 대상으로 띄운다. 코드를 한 줄도 돌리지 않고, 놓아줄 때까지 끝나지 않는다. 손대는 것은 자기가 만든 프로세스뿐이다.

## gate 출력

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

첫 번째 gate는 `layers`에서 실패했다(`src/bench/connection.rs`의 시험이 fixture를 씀). 시험을 `tests/bench_run/reap.rs`로 옮겼다.

## 계약과 다른 점, 남은 것

- 시험이 없는 것: 링크 작업자가 거두기를 10초 넘게 시작하지 못한 길(`hbs_link`의 `Worker::finish`). 프로세스의 종료를 봤으면 `Unsettled`, 아니면 앞처럼 `StillRunning`이다.
- 벤치 실행 전체를 구성원이 남은 채 돌린 시험은 없다. 모든 길이 지나는 `DriverHost::finish`에서 봤다. 그 실패를 미완 실행으로 바꾸는 `run_bound`는 고치지 않았다.
- 한도를 넘은 재시작 시도는 앞처럼 「아직 실행 중」이다. 그 시도의 프로세스가 있는지는 모른다(`hbs_link.md`에 적음).
- main의 gate를 실패시킨 것이 이 길이었는지는 여전히 모른다. 시뮬레이터 자신이 5초를 넘기면 같은 실패가 다시 난다.

## 의존성과 lock 변경

없음

## 리드에게 요청

없음
