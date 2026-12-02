# MON-FIX 보고
- rev: 24 | package: MON-FIX | status: done
- branch: pkg/MON-FIX | commit: 9895a1c72ac9ebff73aa47cfb4967fc3935d5792 | gate: PASS

## 변경 요약
- **재개 확인.** 멈춤 뒤에 트리를 점검했다. station의 변이 시험이 남긴 되돌림(`same`에서 `!m.monitor.finished`가 빠짐)이 작업 트리에 있었다. 되살린 뒤 변이 시험을 try/finally로 다시 돌렸다. 커밋한 코드는 의도한 고침 그대로다.
- **원인.** 실행 id는 실행 폴더마다 `00000001`부터 매긴다(`hbs_cli` `create_folder`). 폴더 이름의 초가 다르면 다음 실행도 `00000001`이다. 벤치 연결 번호는 엔진 세션마다 1부터다. 패널은 행을 `MonitorSnapshot::session`이 바뀔 때만 비웠는데, 그 값이 두 실행에서 같다(`Run("00000001")`). 그래서 다음 실행의 첫 배치가 머리를 바꾼 뒤에도 새 행이 백그라운드에서 지어질 때까지 끝난 실행의 행이 보였다(LOAD-3의 관찰).
  - 한 엔진 세션 안에서는 더 나빴다. 프로필 여럿이나 묶음 같은 연달은 실행이 그렇다. station이 다음 실행의 배치를 버렸다: 그 배치의 순번 1이 앞 실행의 마지막 순번보다 크지 않아서다. 그래서 끝난 실행의 값이 다음 실행 내내 남았다.
- **`hbs_station`.**
  - `MonitorSnapshot`에 필드 둘을 더했다(더하기만). `opened`는 station이 연 실행 모니터의 번호이고 1, 2, … 순으로 늘기만 한다. `finished`는 그 실행의 `run.finished`를 받았음을 적는다.
  - `ClientEvent::Finished`가 지금 가진 실행 모니터의 실행(같은 엔진 세션, 같은 id)을 말하면 `finished`를 단다(`run_finished`).
  - 끝난 실행 모니터는 배치를 더 받지 않는다. 같은 id의 배치는 다음 실행의 새 모니터를 연다.
- **`hbs_view_monitor`.**
  - 행이 누구의 값인지를 `Whose`(엔진 세션, 세션 이름, `opened`)로 둔다.
  - 셋 중 하나가 바뀌면 머리를 바꾸는 갱신 안에서 행을 비우고 목록의 수를 0으로 한다. 백그라운드에서 다 지은 행도 같은 `Whose`의 것일 때만 쓴다.
  - 화면 글과 공개 표면은 그대로다. `set_snapshot`은 지금 엔진 세션을 쓴다.
- **문서.** `hbs_station.md`(새 「MON-FIX」 절, 「띠」 줄 고침), `hbs_view_monitor.md`(새 「MON-FIX」 절), `functional-spec.md`(모니터 항목), `code-map/app.md`(주의 한 줄, 모듈 표, 줄 수).

## 수용 기준별 근거
1. **다음 실행의 머리 아래에 앞 실행의 값이 없다.**
   - `tests/session/mod.rs`의 `the_next_run_of_the_same_id_never_shows_the_ended_runs_rows`가 LOAD-3의 경우를 본다: 다른 엔진 세션의 같은 id.
     - 첫 배치를 발행한 갱신 직후, 아무 작업도 돌기 전(gpui 시험 실행기, sleep 없음)에 확인한다.
     - 그때 머리는 `시뮬레이션 실행 00000001 · 실행 중`이다.
     - 패널이 가진 행과 창에 그린 값 칸(`text:3`)에 끝난 실행의 값이 없다.
     - `run_until_parked` 뒤에는 다음 실행의 값 `7`이 보인다.
   - 같은 꼴의 시험이 둘 더 있다.
     - `the_next_run_of_the_id_in_the_same_engine_session_takes_the_rows_off`: 같은 엔진 세션의 번호 2 모니터.
     - `a_connection_of_the_same_number_in_the_next_engine_session_takes_the_rows_off`: 패널이 숨은 동안 새 엔진 세션이 같은 번호로 연결함.
   - station 시험 `tests/monitor/runs.rs`의 `a_batch_of_a_finished_runs_id_is_the_next_runs_own_monitor`가 station 쪽을 본다.
     - 끝나기 전에는 같은 순번의 배치를 버린다.
     - 다른 실행이나 다른 세션의 끝은 아무것도 달지 않는다.
     - 끝난 뒤 같은 id의 배치는 번호 2의 새 모니터를 열고 그 배치만 가진다.
     - 다른 세션의 같은 id는 번호 3이다.
   - **고침을 되돌린 변이 확인(커밋하지 않음).**
     - 패널의 비움 조건을 세션 이름만 보던 옛 조건으로 돌리면 새 패널 시험 셋이 모두 실패했다.
     - station의 `!m.monitor.finished`를 빼면 station 시험이 실패했다(`observe_monitor(... "two a")`).
2. **LOAD-3이 든 다섯 자리.** 같은 결함(실행 id로 고른 값이 다음 실행의 것으로 보임)이 있는지 보았다.
   - `fx_simmon`의 모니터 패널: 위에서 고쳤다.
   - `fx_live`, 실행 패널의 멈춤 들여다보기와 출력(`hbs_view_run` `inspection::monitor_of`): station의 `monitor_of(Run{generation, run})`으로 찾고 매 갱신마다 바로 짓는다.
     - 다른 엔진 세션이면 결함이 없다.
     - 한 엔진 세션의 같은 id 다음 실행이면 결함이 있다. 다음 실행이 첫 배치를 보내기 전 멈춤(첫 줄 중단점 같은 때)에는 끝난 실행의 모니터를 찾아, 그 역할 읽기와 콘솔을 다음 실행의 것으로 보인다.
     - 이번 station 고침 전에는 다음 실행의 배치가 버려졌으므로 그 실행 내내 그랬다. 지금은 첫 배치까지만이다.
     - 남은 몫을 고치려면 `RunView`가 자기 실행 모니터를 가르는 값을 가져야 한다. 범위 밖(`hbs_view_run`과 조립)이라 고치지 않았다.
   - `fx_brk/debug`, 중단점 목록(`hbs_view_run/src/breakpoints.rs`): 같은 결함이 아니다.
     - 행은 열린 문서의 중단점과 작업공간의 지금 실행 집합(`live_breakpoints`)으로 짓는다.
     - 엔진 실행 id로 고르지 않고 실행의 머리도 없다.
     - 백그라운드로 짓는 지연은 있지만 그 시험이 이미 사건으로 기다린다.
   - `fx_replay/run`(재생과 실행 위치)과 `fx_start`(실행 설정, 기록 비교): 실행 모니터를 읽지 않는다. `hbs_runs`의 `RunId`와 현재 실행으로 고른다. 같은 결함이 아니다.
     - 다만 `fx_start`의 프로필 둘은 한 엔진 세션의 연달은 실행이다. 바로 위에서 말한 같은 세션 같은 id의 경우가 실제로 일어나는 자리다.
   - `aic_f/facts`(`get_run` 등): `hbs_runs` 스냅샷에서 짓고 `engine_run`은 글로만 낸다. 실행 모니터를 읽지 않으므로 같은 결함이 아니다.
3. 계약 문서와 기능 사양서를 고쳤다. 핵심 gate PASS.

## 설계 결정과 이유
- **누구의 값인지 가르는 값.** `RunMonitor`와 `StationSnapshot`에는 필드를 더하지 않고 `MonitorSnapshot`에만 더했다. 앞의 둘은 범위 밖 크레이트(`hbs_view_run` 시험, `hbstudio` 시험)가 `..` 없는 구조체 글로 짓는다. `MonitorSnapshot`은 어디서나 `..Default::default()`로 짓는다.
- **번호를 매기는 방법.** 전역 카운터 없이 "앞에 가졌던 실행 모니터의 번호 + 1"로 매긴다. station은 실행 모니터를 비우지 않으므로 번호는 늘기만 한다.
- **벤치 연결의 값.** 엔진 세션(station `generation`)과 연결 번호로 가른다. 벤치 모니터는 새 엔진 세션에서 비워지므로 번호가 필요 없다.
- **끝남의 근거.** `hbs_engine_client`는 한 실행의 배치를 모두 그 `run.finished` 앞에 보낸다. 그래서 `finished`는 그 실행의 마지막 사건 뒤에만 선다.
- **그대로 둔 규칙.** 다음 실행이 배치를 보내기 전에 끝난 실행의 머리와 값이 남는 규칙(FX-SIMMON 수정 F2)과 `monitor_of`는 바꾸지 않았다.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
(앞의 두 번은 셸에 env를 싣지 않아서, 다음은 rustfmt 때문에 FAIL이었다. `cargo fmt`를 돌린 뒤 통과했다.)

## 계약과 다른 점, 남은 것
- **남은 결함(범위 밖, 조립).** 한 엔진 세션에서 같은 id의 다음 실행이 시작해 첫 배치를 보내기 전에는, 조립이 주는 `RunFacts`(generation, run)가 끝난 실행의 것과 같아 패널이 둘을 가를 수 없다.
  - 그동안 머리는 다음 실행의 상태(`실행 중`)를 끝난 실행의 값 위에 단다.
  - 고치려면 `RunFacts`에 실행을 가르는 값이 있어야 한다(예: `hbs_runs` `RunId`). 패널은 실행 모니터가 처음 보일 때 그 값을 번호에 묶으면 된다. `RunFacts`에 필드를 더하면 `crates/hbstudio/src/assembly_stage5.rs`의 구조체 글이 깨지므로 이 꾸러미에서 하지 않았다.
  - 같은 자리 `Assembly::monitor_run`의 계획 역할 캐시도 `(generation, engine_run)`이 키다. 그래서 그 경우 앞 실행의 계획 타입(띠)을 다시 쓸 수 있다.
- **남은 결함(범위 밖, `hbs_view_run`).** 실행 패널의 멈춤 들여다보기(`inspection::monitor_of`)도 같은 경우, 다음 실행의 첫 배치 전까지 끝난 실행의 값을 보인다(위 2절).
- 다른 엔진 세션의 경우(LOAD-3, `fx_simmon`)에는 머리와 행 모두 남은 것이 없다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 조립에서 `RunFacts`(그리고 `monitor_run`의 역할 캐시)에 실행을 가르는 값을 넣는 후속 꾸러미를 정해 달라. 위 「남은 것」의 첫째다.
2. `hbs_view_run`의 `inspection::monitor_of`가 실행 모니터를 실행별로 가르게 하는 후속을 정해 달라. 같은 엔진 세션의 같은 id에서 필요하다.

REPORT MON-FIX 9895a1c72ac9ebff73aa47cfb4967fc3935d5792 gate=PASS
