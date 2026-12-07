# GATE-FIX 검토
- reviewed_commit: 66447d3b2a970115df1df2d293996b17859ab6a8 | base: e835b468181bf36c26a18184130859b7e78a5f52 | verdict: PASS

## 수행한 검증
- 지시, 범위, 보고, 앞 검토 둘(GATE-SPAWN, GATE-TEST)을 읽고 base부터 커밋까지의 차이(9개 파일)를 끝까지 읽었다. cargo와 gate는 돌리지 않았다.
- 시험이 기대는 제품 쪽을 코드로 대조했다: `hbs_view_run`의 `direct_moved`·`fail_with`·`station_event`·`start_block_for`, `hbs_station`의 `end_session`·`observe_lifetime`·`bench_control_lost`, `hbs_runs`의 `start_with`, `hbs_rpc`의 `rpc-reap`·`reap_within`·`wait_until`, `hbs_link`의 `Worker::finish`.
- 남은 원자료를 읽었다: worktree의 `target\gate\fix\`(gate 출력, A의 변이 출력, `phase.log`), 실패한 gate의 로그 둘, B가 실패한 사례 폴더의 실행 기록.
- 범위: 9개 모두 `path` 안이고 보호 경로는 없다. 제품 코드는 주석만 바뀌었다. `#[test]` +1, 뺀 것 0, `#[ignore]`·`allow`·재시도·한도 늘림·private 값 없음. 작업 트리는 깨끗하다.

**초점: 안전 규칙의 위반과 진짜 고장을 여전히 잡는가**

| 고장 | 지금 잡는 자리 |
|---|---|
| 벤치 연결의 확인을 뺌 | 알림의 글이 다르다. 변이 출력에서 `중단점 또는 실행 대상이 바뀜`으로 실패(제품의 다음 방어가 막아 실행은 시작되지 않는다) |
| 입력의 확인을 뺌 | `ended_with_no_request`가 실행의 시작에서 바로 panic. 변이 출력과 같다 |
| 알림을 내고도 실행을 시작함 | 세션의 끝을 기다린 뒤의 `current_run == None`, `!started`. 기다린 뒤에 보므로 늦게 시작한 실행도 걸린다. 더 세졌다 |
| 자기가 연 세션을 끝내지 않음 | `no_session_is_open`이 사례 한도에서 실패. 앞에는 `Ready`로 남은 세션이 다음 시작을 막지 않아 이것만으로는 안 걸렸다. 더 세졌다 |
| 엔진이 0이 아닌 코드로 끝남, 띄우지 못함 | `no_session_is_open`의 단언. 새로 잡는다 |

- **기다림이 새는 틈.** `fail_with`는 `end_session`(상태 `Ending`)을 부른 뒤에 알림을 낸다. 그래서 알림 뒤에 보는 `Idle`이나 `Ended`는 지난 시작의 낡은 값이 아니다. 세션을 열기 전에 끝나는 디버그 사례만 앞의 `Ended`를 그대로 보며, 그때는 열린 세션이 없는 것이 맞다. 사건의 수가 아니라 상태를 보므로 사건을 놓쳐 멈추거나 일찍 풀리지 않는다.
- **15초 park 한도.** 두 시험 모두 `pulse`가 있어 늦은 종료가 교착으로 잡히지 않는다.
- **가짜 벤치 연결.** 세션이 다 끝난 뒤에 지운다. 앞에는 지운 뒤에 끝의 알림이 올 수 있었다.

**새 시험과 바뀐 시험이 잡을 변이**
- `a_program_a_write_or_a_stderr_wait_fails_is_still_held_…`: `abort`가 거두기 앞에서 stdin을 닫거나 stdout을 읽는다.
- `a_program_past_its_case_limit_is_still_held_…`: `end`나 `finish`가 같은 일을 한다.
- 두 시험 모두 `input`과 `stdout`의 상태와 프로그램의 답을 본다. `reap`을 거치지 않게 바꾸면 `seen`이 `None`이라 역시 실패한다. 시간의 창은 없다.
- 직행 시작의 시험 둘: 위의 표.

## 수용 기준 대조
1. 충족. 세션의 끝을 2초 늦춘 변이에서 새 시험 둘은 통과, 앞의 시험 둘은 main과 같은 거부로 실패한 출력이 있다. 안전 변이의 실패도 출력이 있다. 변이는 둘씩 묶여 돌았으나 코드로 보면 `uxr_fin2`의 시험은 벤치 연결, 입력 각각만으로 실패한다.
2. 충족(확인하지 못했다고 적고 배제한 것을 적음). 제품 결함의 길은 코드로 맞다: `reap_within`은 프로세스의 종료가 아니라 Job 정리와 IO worker 회수까지 기다린다. `phase.log`(35줄, 14+21)도 시뮬레이터가 끝난 뒤 Job의 다른 구성원을 기다린 시간이 대부분임을 보인다(최대 1.15 s). 실패한 사례의 기록은 보고와 같다(안전 처리 확인 뒤 `sim_not_exited` 하나).
3. 충족. 글 둘은 코드와 같다. 시험 둘은 위와 같다.
4. 충족.
5. 충족. `target\gate\fix\gate.txt`의 마지막 줄이 PASS이고(9개 경로, 같은 base) 고친 시험과 새 시험이 그 안에서 `ok`다.

## 결함
없음.

## 계약의 문제
- **`hbs_cli.md`와 `hbs_rpc.md`가 어긋난다.** `hbs_cli.md` 5절의 표와 186줄은 5초가 「시뮬레이터가 스스로 끝나기」와 「생존만」 본다고 적는다. `hbs_rpc.md` 307줄은 `reap_within`이 IO worker 회수까지 기다린다고 적고, 실제로는 Job 정리도 들어간다. 보고의 제품 결함이 이 어긋남이다. 범위 밖이고 옳게 보고되었다.
- **그 결함은 보고보다 넓다(주도 세션의 판단거리).** 벤치 드라이버도 같은 길(`Link::launch_endpoint`의 `SafeOnEof`, `EndpointHost::finish`)로 거둔다. 드라이버가 끝났어도 그 Job의 남은 구성원이 한도를 넘기면 `hbs_cli/src/bench/connection.rs`의 `finish`는 「아직 실행 중」으로 실패하고, `locks.release()`를 부르지 않고 돌아간다. `bench/discovery.rs`의 탐색도 `driver_still_running`으로 실패한다. 코드로만 보았다.

## 확인하지 못한 것
- B의 횟수 표(2,783 / 476 / 419 / 1,451회)와 91% 값, conhost를 붙잡은 실험의 출력, `unread.rs`의 변이 넷의 출력: 스크립트는 있으나 출력이 남아 있지 않다. `unread.rs`의 변이는 코드로 확인했다.
- B가 그때 왜 늦었는지. 보고도 확정하지 못했다고 적는다. B는 다시 날 수 있다.

REVIEW GATE-FIX 66447d3b2a970115df1df2d293996b17859ab6a8 verdict=PASS
