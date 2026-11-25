# FX-SIMMON 시뮬레이션 세션의 모니터

## 문제

FR-GAP-22(`packages/FR-C/review-GAP.md`): 장비 없이 시작하는 사용자는 쌍둥이의 레벨 읽기, 띠 그래프, 콘솔 줄을 볼 수 없다. 모니터 패널은 벤치 연결 전에는 `쓸 수 없음(현재 연결 없음)`이다. 소유자가 넣기로 했다(판정 97, ADR 0039, 설계 16장 UC-5.7과 S5-OD-10).

지금의 길:
- 엔진은 벤치 연결 세션에서만 모니터 배치(`bench.monitor`)를 보낸다. 투영은 `crates/hbs_cli/src/bench/monitor.rs`가 한다.
- `hbs_engine_client`는 그 통지를 대상이 `Bench`인 세션에서만 받는다(`events.rs`).
- `hbs_station`은 벤치 연결의 세대와 같은 세션의 배치만 받는다(`monitor.rs`의 `observe_monitor`).
- 앱의 시뮬레이션 실행은 엔진 모드 세션 하나다(설계 16장, ADR 0032의 J).

## 목표

1. 시뮬레이션 실행 중과 그 디버그 정지 중에 모니터가 그 실행의 쌍둥이 값을 보인다.
   - 레벨 읽기와 띠 그래프, 콘솔 줄이다.
   - 값마다 원천 `시뮬레이션`, 출처, 시계 이름(가상 시계), 나이를 보인다.
2. 모니터의 머리가 지금 보이는 값이 어느 세션의 것인지 말한다: 벤치 연결, 또는 시뮬레이션 실행(실행 id).
3. 시뮬레이션 세션에서 수동 조작(읽기와 변경)의 컨트롤은 이유와 함께 꺼진다. 이유는 화면 라벨 「시뮬레이션 세션에는 수동 조작이 없음」 / "No manual operation in a simulation session"이다. 시뮬레이션의 수동 조작은 열린 채다(S5-OD-10).

## 판단 (주도 세션)

1. **같은 투영.** 시뮬레이션 실행의 값은 벤치 세션과 같은 투영으로 만든다. 받은 증거만 비추고, 읽기를 새로 일정에 넣지 않는다. 투영 코드를 두 벌 두지 않는다.
2. **통로.**
   - 통지와 확인(credit)의 꼴과 이름은 네가 정한다: 지금 것을 시뮬레이션 세션에 여는 것도, 새 이름도 된다.
   - 그것은 제어 통로의 계약 변경이다. `hbs_wire.md`, `hbs_cli.md`, `hbs_engine_client.md`를 같은 커밋에서 고친다. 새 손 대화록을 `fixtures/s9/sim_monitor/`에 손으로 쓴다(공통 규칙 2.5).
   - 지금 벤치 쪽 손 대화록(`fixtures/s5/control/`)의 바이트는 그대로다.
   - 클라이언트가 구독하지 않은 세션에는 통지를 보내지 않는다(지금 규칙).
3. **두 세션.**
   - 벤치 연결과 시뮬레이션 실행이 같이 있을 수 있다. 모니터는 한 번에 한 세션의 값만 보이고 머리에 그 세션을 적는다.
   - 두 세션의 배치를 한 띠에 잇지 않는다. 세션이 다르면 띠가 끊긴다(지금 규칙: 원천·시계가 달라지면 잇지 않는다).
   - 어느 세션을 보일지 고르는 규칙은 네가 정하고 보고에 적는다.
4. **끝난 뒤.**
   - 시뮬레이션 실행이 끝나도 그 배치는 다음 세션의 값이 올 때까지 남는다.
   - 머리는 그 세션이 끝났음을 실행의 끝 낱말(`hbs_runs`·ux 3절의 고정 어휘)로 보인다.
   - 새 상태 낱말은 짓지 않는다. 필요하면 요청한다.
5. **기록은 그대로다.** 시뮬레이션 실행의 기록 바이트, 종료 코드, 결과는 바뀌지 않는다. 모니터 통로는 기록과 무관하다.

## 함께 고칠 결함 하나 (시험의 질)

FX-BRK의 시험 `crates/hbstudio/tests/fx_brk/debug.rs`의 `a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run`이 때에 기댄다.
- 실패 방식: main 15469034의 `--no-fail-fast` 시험에서 이 시험이 "the list never showed the group file's breakpoint awaiting the engine"로 실패했다. 바로 뒤의 전체 gate에서는 통과했다.
- 원인: 시험은 엔진이 답하기 전의 `중단점 확인 대기` 행을 본 목록 안에서 찾는다. 엔진이 먼저 답하면 그 행을 놓친다.
- 기대: 같은 동작(답 전의 대기, 답 뒤의 사라짐)을 사건으로 촉발해 늘 같은 결과를 내는 시험이다(AGENTS 12절). 동작을 바꾸지 않는다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. PowerShell의 .NET 호출은 현재 폴더가 main일 수 있다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `docs/design/16-stages-3-to-7.md`(UC-5.7, S5-OD-10, 계약 표의 모니터 행), `docs/adr/0039-full-review-owner-bundles.md`
- `docs/interfaces/hbs_wire.md`(묶음 C의 `bench.observe`·`bench.monitor`·`bench.monitor_credit`), `hbs_cli.md`(엔진 모드), `hbs_engine_client.md`, `hbs_station.md`(5단계 모니터), `hbs_view_monitor.md`, `hbstudio.md`
- `docs/spec/ux.md`(2.1 모니터 행, 3절 고정 어휘, 띠 그래프)
- `packages/FX-MON/report.md`

## 범위

- 범위 파일의 경로다.
- `hbstudio`의 새 시험은 `tests/fx_simmon/` 아래에 둔다. `mod fx_simmon;` 줄은 `tests/hbstudio.rs`의 `mod fx_lane;` 줄 바로 뒤에 둔다.
- 같은 때 다른 꾸러미가 화면을 고칠 수 있다. 이 꾸러미는 모니터와 그 통로만 고친다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 실제 `hbs.exe`와 `hbs-sim.exe`를 거치는 창 없는 시험이 다음을 본다.
   - 시뮬레이션 실행을 시작하면 모니터가 그 실행의 레벨 읽기와 콘솔 줄을 원천 `시뮬레이션`과 가상 시계 이름으로 보인다.
   - 디버그 정지 중에도 받은 값이 남는다.
   - 실행이 끝나면 머리가 끝 낱말을 보인다.
2. 수동 조작 컨트롤이 위 이유로 꺼진다는 것을 시험이 본다.
3. 벤치 세션의 지금 손 대화록 시험이 그대로 통과한다. 새 손 대화록과 견주는 시험이 엔진과 클라이언트 양쪽에 있다.
4. 시뮬레이션 실행의 기록이 지금 손 기준과 바이트로 같다(기존 시험이 그대로 돈다).
5. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-SIMMON\report.md`
