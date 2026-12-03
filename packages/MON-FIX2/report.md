# MON-FIX2 보고
- rev: 24 | package: MON-FIX2 | status: done
- branch: pkg/MON-FIX2 | commit: b71ced3b39e85ae633ab551ced6e022345ccd5dc | gate: PASS

## 변경 요약
- **원인.** 한 엔진 세션 안에서 같은 id의 다음 실행이 첫 배치를 보내기 전에는 station이 끝난 실행의 모니터를 그대로 가진다. 모니터는 엔진 세션과 id가 같다. 엔진 세션과 id만으로 찾으면 그 모니터가 다음 실행의 것으로 잡혔다. 그래서 두 가지가 일어났다.
  - 모니터 머리가 끝난 실행의 값 위에 다음 실행의 상태 `실행 중`을 달았다.
  - 들여다보기와 출력 탭이 끝난 실행의 값을 다음 실행의 것으로 보였다.
- **고침: 실행이 시작할 때의 station 번호를 가진다.**
  - `hbs_station`: 새 함수 둘을 더했다.
    - `StationSnapshot::next_run_monitor()`: 지금 가진 실행 모니터 번호 + 1이다. 없으면 1이다.
    - `RunMonitor::is_of(generation, run, from)`: 엔진 세션과 id가 같고 `opened >= from`일 때 참이다.
    - `MonitorOf::Run`에 `from`을 더했다.
  - `hbs_runs`: `start`, `start_debug`, `start_with`의 첫 인자가 `StartSession { generation, monitor_from }`이 되었다. `RunView::monitor_from`을 더했다. 보내는 바이트는 바뀌지 않는다.
  - `hbs_view_run`: launch의 두 시작 자리(`start_now`, `SessionReady`)가 시작을 청하기 바로 앞에 `next_run_monitor`를 읽는다. `inspection::monitor_of`는 `from`까지 맞는 모니터만 찾는다. 이 함수를 들여다보기와 출력 탭이 함께 쓴다.
  - `hbs_view_monitor`:
    - `RunFacts::monitor_from`을 더했다. 사실은 `is_of`가 참인 모니터에만 쓴다.
    - 패널이 남겨 두는 앞 실행의 사실(`kept`)은 그때 보이던 모니터 번호와 함께 두고, 그 번호의 모니터에만 쓴다.
  - `hbstudio` `monitor_run`:
    - `monitor_from`을 넘긴다.
    - 계획 역할 캐시의 열쇠를 `(generation, engine_run)`에서 `RunId`로 바꿨다.
    - 엔진 id가 아직 없는 시뮬레이션 실행에는 `set_run(None)`을 준다.
- **문서.**
  - 「MON-FIX2」 절을 새로 쓰거나 기존 줄에 「뒤에 바뀜」 메모를 달았다: `hbs_station.md`, `hbs_runs.md`, `hbs_view_monitor.md`(MON-FIX 「남은 것」에 연결), `hbs_view_run.md`, `hbstudio.md`.
  - `functional-spec.md`: 모니터 항목의 「남은 한계」를 고친 동작으로 바꿨고, 시험 목록을 고쳤다.
  - `code-map/app.md`: 해당 행 다섯 개를 고쳤다.

## 수용 기준별 근거
1. **첫 배치 전 프레임에 앞 실행의 값이 다음 실행의 것으로 보이지 않는다.** 모두 사건(상태 발행)으로 촉발하고 sleep은 없다.
   - 모니터: `hbs_view_monitor` `tests/session/mod.rs`의 `the_next_run_of_the_id_in_the_same_engine_session_heads_only_its_own_values`.
     - 번호 2로 청한 다음 실행의 사실이 오면, 그 갱신 직후와 작업이 다 돈 뒤 모두 머리·행·띠가 끝난 실행의 것이다(`… · 끝남`).
     - 다음 실행의 첫 배치(번호 2)가 오면 머리는 `실행 중`이 되고, 행이 지어지기 전에 끝난 실행의 행과 값이 그려지지 않는다.
   - 실행 패널: `hbs_view_run` `tests/run/fx_live.rs`의 `the_next_run_of_an_id_shows_none_of_the_ended_runs_values`.
     - 첫 줄 중단점 같은 멈춤에서 역할 읽기는 `역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)`이고, 출력 탭에 끝난 실행의 콘솔 줄이 없다.
     - 번호 2의 첫 배치가 오면 그 값과 줄이 보인다.
   - station: `the_next_run_of_an_id_finds_no_monitor_of_the_run_before_it`.
   - 조립: `hbstudio` `tests/uix/mod.rs`의 `the_next_run_of_an_id_in_one_engine_session_gets_its_own_head_and_plan`(손 값으로 조립 전체를 지난다).
   - 사실이 오기 전에 첫 배치가 처리된 경우: `the_ended_runs_facts_stay_with_its_own_run_monitor`. 머리는 상태 없이 실행 id뿐이고, 끝난 실행의 띠가 붙지 않는다.
   - **변이 확인(커밋 안 함).**
     - `is_of`가 `from`을 무시하게 하면 station, 모니터, 실행 패널, 조립의 새 시험 넷이 모두 실패했다.
     - `kept`의 번호 확인을 빼면 `the_ended_runs_facts_stay_with_its_own_run_monitor`가 실패했다.
2. **계획 역할 캐시.** 위의 uix 시험이 본다. 다음 실행의 바이트는 열린 문서와 다르므로 계획이 없고 띠도 없어야 한다. 캐시가 앞 실행의 역할을 다시 쓰게 하는 변이를 넣으면 띠 단언(`Some(true)` ≠ `Some(false)`)에서 실패했다.
3. **다른 엔진 세션(MON-FIX)은 그대로 통과.** 다음 시험이 통과했다.
   - `hbs_view_monitor`: `the_next_run_of_the_same_id_never_shows_the_ended_runs_rows`, `…same_engine_session_takes_the_rows_off`, `a_connection_of_the_same_number…`.
   - station: `a_batch_of_a_finished_runs_id_is_the_next_runs_own_monitor`.
   - 실제 엔진을 쓰는 `hbstudio` `fx_simmon`, `fx_live`.
4. 계약 문서, 기능 사양서, 코드 지도를 고쳤다. 핵심 gate PASS.

## 설계 결정과 이유
- **가르는 값은 시작할 때의 station 번호다.** 엔진 세션과 id는 두 실행에서 같다. `RunId`는 station이 모른다. 번호는 station이 사는 동안 늘기만 하고, 시작 요청 전에는 그 실행의 배치가 있을 수 없다. 그래서 「시작 전 다음 번호 이상」이 그 실행의 모니터다. 시작의 답이 첫 배치보다 늦게 처리되어도 맞다(`Runs`가 답 전 사건을 `waiting`에 두는 경우).
- **`StartSession` 구조체로 넘긴다.** 인자를 하나 더 붙이면 `too_many_arguments`의 `allow`가 필요했다. 그래서 세대와 번호를 한 값으로 묶었다.
- **`>=` 비교의 한계를 다루는 법.** 「from 이상」이므로 같은 id의 더 뒤 실행 모니터도 맞는다. 그래도 문제가 없는 이유는 둘이다.
  - 실행 패널은 늘 가장 뒤 실행(`current`)만 본다.
  - 모니터 패널은 새 사실(`run`)을 먼저 보고, 남겨 둔 사실은 정확한 번호에 묶는다.
- **id 없는 시뮬레이션 실행에 `set_run(None)`을 준다.** 다음 실행의 첫 배치가 시작 답보다 먼저 처리되면, 앞 실행의 사실이 `>=`로 새 모니터에 맞을 수 있다. `None`을 주면 앞 실행의 사실이 번호에 묶인 `kept`로 옮겨 가서 이 틈이 닫힌다.
- **손 값의 번호는 0이다.** `hbs_runs` fixtures의 `monitor_from: 0`은 손 화면이 내는 번호 0의 모니터와 맞는다. 그래서 기존 손 화면 시험이 그대로 통과한다. 실제 경로는 늘 1 이상이다.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 공개 표면이 바뀌었다(모두 범위 안이고 문서에 적었다).
  - `Runs::start`, `start_debug`, `start_with`의 첫 인자.
  - `MonitorOf::Run`에 `from`.
  - `RunFacts`에 `monitor_from`.
  - `RunView`에 `monitor_from`.
- 남은 것 없음.

## 의존성과 lock 변경
없음.

## 리드에게 요청
없음.

REPORT MON-FIX2 b71ced3b39e85ae633ab551ced6e022345ccd5dc gate=PASS

## main 합침 (주도 세션 기록)
- main 2619a051을 합침(4d6b150e, 충돌은 hbs_view_run.md 끝의 두 절, 둘 다 남김). 범위 파일 base를 2619a051로 옮김. 자기 gate PASS.
- REPORT MON-FIX2 4d6b150eaf3b661ad69ec6e2abdc665d099a7823 gate=PASS
