# FX-SIMMON 검토
- reviewed_commit: ba4758d1ccb8eb8939943fdc32d3f9225d49632b | base: 4d7971969020029e61db6bf257e1ce0d3bf31c88 | verdict: 수정 필요

## 수행한 검증
- `AGENTS.md`(Rev 16), `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`를 읽었다.
- 꾸러미 worktree(`g2`, HEAD = 보고된 커밋, 작업 트리 깨끗함)에서 `git diff 4d797196...ba4758d1`(68개 파일, 커밋 하나)을 끝까지 읽었다.
- 변경을 이해하려고 주변 코드를 읽었다.
  - `hbs_cli`: `run_bridge.rs`의 `poll_output` 차례, `engine_control.rs`의 시작·확인 분기, `bench_connected` 거부, 실행 중 `Connect` 거부.
  - `hbs_link`: `session.rs`의 `report`·`Said::line`, `text.rs`의 `say`.
  - `hbs_simhost`: `serve.rs`의 `note`.
  - `hbs_engine_client`: `events.rs`.
  - `hbs_station`: `session.rs`의 사건 고리, `bench.rs`의 연결과 닫힘.
  - `hbs_view_monitor`: `station_changed`, `rebuild_form`.
  - `hbs_view_run`: `ended_status`와 아이콘 대응.
  - `docs/spec/ux.md` 3절, 설계 16장 UC-5.7·S5-OD-10.
- 범위를 대조했다. 바뀐 경로는 모두 `scope.txt`의 `path` 줄에 들고, 보호 경로는 `protected` 줄의 두 정책 파일뿐이다.
- `fixtures/s5/`에 바뀐 것이 없다. `fixtures/README.md`의 새 절 `s9/sim_monitor`는 `s9/sim_command` 뒤로, 사전 차례에 맞다.
- 계약 문서의 새 절은 어느 것도 파일 끝에 있지 않다.
- 지시대로 cargo와 gate는 돌리지 않았다. gate 결과는 보고에 붙은 출력이 근거다.

## 수용 기준 대조
- **공통 4절 1 (FR-GAP-22 고침).** 고침과 시험이 있다. 다만 판단 4가 한 상태에서 지켜지지 않고(F2), 새 콘솔 길에 결함이 있다(F1).
- **공통 4절 1 (FX-BRK 시험).** 고쳤다.
  - 실제 엔진 시험은 `LiveLineChanged` 사건을 기다린다.
  - 답 전의 대기는 재생 상대의 `! event before` 신호로 촉발한다. 동작은 바뀌지 않았다.
  - 지운 중단점에서 서지 않는 것은 실제 엔진 시험이 그대로 본다.
- **공통 4절 2 (계약 문서).** `hbs_wire.md`, `hbs_cli.md`, `hbs_engine_client.md`를 같은 커밋에서 고쳤다. 그 밖의 계약 문서도 고쳤다. 다만 `hbs_view_monitor.md`의 「끝난 뒤」가 코드와 다르다(F2).
- **공통 4절 4 (gate).** 보고상 `[gate] PASS (core: …)`다. 돌려 확인하지는 않았다.
- **지시 수용 1.** `crates/hbstudio/tests/fx_simmon/mod.rs`가 실제 `hbs.exe`와 `hbs-sim.exe`를 한도 있는 감독기 아래에서 돌린다.
  - 레벨 읽기(띠 포함)와 콘솔 역할의 줄을 원천 `시뮬레이션`, `가상 시계`와 함께 본다.
  - 정지 중의 값과, 끝난 뒤 머리의 `끝남`을 본다.
  - 나이는 뷰 시험이 본다.
- **지시 수용 2.** 뷰 시험이 두 언어의 이유를 본다. 꺼진 단추 넷의 `-unavailable:` 선택자와 누름의 무효도 본다. 조립 시험은 폼의 `simulation`과 이유를 본다.
- **지시 수용 3.** 벤치 손 대화록의 바이트는 그대로다. 새 손 대화록과 견주는 시험이 셋이다: 엔진 `hbs_cli` `fx_simmon`, 클라이언트 `hbs_engine_client` `run_monitor`, 본문 `hbs_wire` `control::monitor`.
- **지시 수용 4.** 기존 시험은 구독 없는 시작이라 그대로 돈다. 새 시험이 구독한 실행과 구독하지 않은 실행의 기록 줄을 견준다.
- **지시 수용 5.** 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다. ux 3절의 아이콘 표는 F4를 본다.
- **판단 1 (같은 투영).** `crate::monitor` 한 벌을 벤치와 실행이 함께 쓴다. 기록이 받은 사건만 비춘다.
- **판단 2 (통로).** 새 이름 `run.monitor`와 `run.monitor_credit`을 더했다. 구독은 시작의 `monitor` 필드로 한다. 구독하지 않은 시작에는 보내지 않는다.
- **판단 3 (두 세션).** 고르는 규칙을 계약에 적었다. 세션마다 스냅샷이 다르므로 띠가 이어지지 않는다. 지시의 전제가 엔진 동작과 다른 점은 「계약의 문제」 1에 적었다.
- **판단 4 (끝난 뒤).** 일부 미충족이다(F2).
- **판단 5 (기록은 그대로).** 충족한다.

## 결함
F1 [주요] `crates/hbs_cli/src/session.rs` 946행 `Lines::write`에서 `run_bridge.rs` 194행 `monitored_lines`로 가는 길. `hbs_wire.md` FX-SIMMON 절은 "`console`은 시뮬레이터 연결이 메시지 밖에 쓴 줄"이라고 적는다. 정직성 2절의 1(지어내지 않음)과 시험의 질에도 걸린다.
   실패 방식: 구독한 시뮬레이션 실행에서 시뮬레이터가 `log` 메시지 하나를 보낸다. 링크가 스스로 쓰는 알림 한 줄(알아듣지 못한 메시지, 읽지 못한 줄, 버린 수)도 같다.
   - 링크는 그 줄을 `hbs_link::text::say`(`writeln!(err, "{text}")`)로 쓴다. 이 호출은 `Lines::write`를 두 번 부른다. 한 번은 글이고, 한 번은 `"\n"`이다.
   - `monitored_lines`는 부름마다 배치를 짓는다. 그래서 모니터에 배치 둘이 온다. 하나는 그 줄을 싣고, 다른 하나는 `console: [""]`, 곧 아무도 쓰지 않은 빈 줄을 싣는다. 순번 하나와 대기열 한 칸도 더 쓴다.
   - 기대: 그 줄 하나를 실은 배치 하나.
   - 이 길을 지나는 시험이 없다. 손 대화록의 배치 다섯은 모두 `"console":[]`이다. `a_run_projects_its_reads_and_lines_with_the_hosts_source_and_clock`는 `diagnostic`에 한 줄을 통째로 준다. 뷰 시험의 `hbs-sim: a note`는 손으로 지은 배치다.
   - 보고는 "시뮬레이터의 진단 줄이 모니터 콘솔에 오는 것도 이 시험이 본다"고 적는다. 그 시험이 보는 것은 뷰의 그리기뿐이다.
   - 이것은 코드를 읽어 확인했다. std의 기본 `write_fmt`가 서식 조각마다 `write_all`을 부른다는 사실에 기댄다. 실행해 보지는 않았다.

F2 [주요] `crates/hbstudio/src/assembly_stage5.rs` 609행 `monitor_run`과 `crates/hbs_view_monitor/src/lib.rs` 134행 `set_run`, 147행 `facts_of`. 지시 판단 4("머리는 그 세션이 끝났음을 실행의 끝 낱말로 보인다", "다음 세션의 값이 올 때까지 남는다")와 `hbs_view_monitor.md` 75행 「끝난 뒤」("그 값과 머리가 남는다. 다른 세션의 첫 배치가 오면 그 세션으로 바뀐다")에 어긋난다.
   실패 방식:
   - 시뮬레이션 실행 A가 끝났다. 모니터 머리는 `시뮬레이션 실행 A · 끝남`이고 `main.current`에 띠가 있다.
   - 다음 시뮬레이션 실행 B를 디버그로 시작해, 첫 명령 줄(읽기 전)의 중단점에서 멈춘다.
   - B는 아직 배치를 보내지 않았다. 투영은 읽기와 스트림 사건에서만 배치를 짓는다. 그래서 station은 계속 A의 값을 보인다(`monitor_shown = Run`, `run_monitor` = A).
   - 그런데 B의 시작 답이 오면 조립이 `set_run`으로 사실을 B의 것으로 바꾼다. `facts_of`가 A에 대해 `None`이 된다.
   - 그 결과 머리가 `시뮬레이션 실행 A`가 되어 끝 낱말이 빠지고, A의 띠가 사라진다. 값의 행은 남는다.
   - B가 배치 없이 끝나면 이 상태는 다음 배치가 올 때까지 남는다.
   - 기대: 모니터가 B의 첫 배치로 B로 바뀔 때까지, A의 머리는 `… · 끝남`이고 A의 띠가 남는다.
   - `hbstudio.md` 892행("끝난 시뮬레이션 실행의 사실은 다음 시뮬레이션 실행의 사실이 올 때까지 그 값과 함께 남는다")은 지금 코드와 맞는다. 그래서 같은 꾸러미의 두 계약 문서가 서로 다르다.
   - 뷰 시험 `the_facts_of_another_run_do_not_apply`가 바로 이 상태(머리에 상태 없음, 띠 없음)를 기대값으로 박고 있다.

F3 [경미] `crates/hbstudio/src/assembly_stage5.rs` 25행 `run_state`. AGENTS 10절("중복 구현을 남기지 않는다")에 걸린다.
   실패 방식:
   - 실행 상태 낱말과 아이콘의 대응을 실행 패널(`hbs_view_run`의 `ended_status`, `panel.rs` 673행 아이콘 match)과 따로 한 벌 더 두었다.
   - 실행 패널의 대응이 바뀌면, 같은 실행에 대해 실행 패널과 모니터 머리가 다른 낱말이나 아이콘을 보인다.
   - 이미 한 갈래가 다르다. 끝났는데 `outcome`이 없는 실행에서 모니터는 `Warning`을, 실행 패널은 `Info`를 쓴다. 지금은 `hbs_runs`가 끝에 언제나 `outcome`을 채우므로 이 갈래에 닿지 않는다.
   - 보고와 `hbs_view_monitor.md`는 "실행 패널과 같다"고 적는다.
   - `hbs_view_run`은 이 꾸러미의 범위 밖이다.

F4 [경미] `docs/spec/ux.md` 3절 「라벨의 아이콘」 표. ux 3절 511행("라벨의 아이콘 모양은 라벨을 처음 쓰는 화면의 꾸러미가 … 이 절에 적는다")에 걸린다.
   실패 방식: 모니터 머리는 새 화면의 새 상태 라벨(아이콘 + 문구)이다. 그 아이콘(`Info`, `Warning`, `Error`)은 `hbs_view_monitor.md`에만 적혀 있다. ux 3절의 표에는 모니터 머리의 행이 없다. ux.md는 범위 안이다.

## 계약의 문제
1. 지시 판단 3은 "벤치 연결과 시뮬레이션 실행이 같이 있을 수 있다"고 적는다. 엔진은 둘이 함께 있게 두지 않는다.
   - 벤치가 연결되어 있으면 시뮬레이션 시작을 `Busy`·`bench_connected`로 거부한다(`engine_control.rs`).
   - 실행 중에는 `Connect`를 `Busy`로 거부한다.
   - 그래서 두 세션의 배치가 함께 오는 일은 없다. 고르는 규칙은 차례로 이어지는 세션만 다룬다.
   - 구현은 이 사실을 `hbs_station.md`에 적었다. 보고의 「계약과 다른 점」에는 없다. 지시의 전제를 고칠지는 주도 세션이 정한다.
2. 벤치 연결이 닫혀도 모니터 머리는 `벤치 연결 <n>`이다. Info 아이콘이고 상태가 없다. 모니터 스냅샷은 그 연결의 세션과 배치를 그대로 가진다.
   - 시뮬레이션 실행의 머리에는 끝 낱말이 붙는데, 닫힌 벤치 연결의 머리는 끝났음을 말하지 않는다.
   - 지시는 끝 낱말을 시뮬레이션 세션에만 요구하므로 결함으로 두지 않았다. 벤치 쪽을 맞출지는 주도 세션이 정한다.
3. FX-BRK 시험의 재생 상대 `brk-replace.peer`가 `tests/fx_simmon/` 아래에 있다. 범위가 `fx_brk/`에서 `debug.rs` 하나만 허용했기 때문이다. 동작에는 문제가 없다. 자리만 시험과 떨어져 있다.

## 확인하지 못한 것
- cargo, gate, 시험 실행(지시대로 돌리지 않음). 특히 F1의 두 번 쓰기는 실행으로 확인하지 않았다.
- 손 대화록 `run-monitor.transcript`와 손 프로젝트가 정말 손으로 쓰였는지(바이트의 출처). 값은 모델(300 ms, 250 mA)과 맞는다.
- 모니터 머리의 아이콘과 글, 꺼진 단추의 툴팁이 실제 창에서 읽기 좋은지(소유자 확인 필요, 보고와 같음).
- 클라이언트의 `run.monitor` 거부 가운데 "다른 실행", "끝난 뒤", "순번 0" 갈래는 시험이 없다. "구독하지 않은 시작"만 시험이 있다. 결함으로 두지는 않았다.
- 조립 시험의 "정지에서 값이 지워짐" 변이는 시점에 따라 잡힌다. `poll_output`이 디버그 사건을 모니터 배치보다 먼저 보내므로, 정지 전에 받은 배치가 정지 보고 뒤에 올 수 있다. 다른 변이는 그 시험이 확정적으로 잡는다.

REVIEW FX-SIMMON ba4758d1ccb8eb8939943fdc32d3f9225d49632b verdict=수정 필요
