# FX-SIMMON 보고 (수정 회차 1)
- rev: 16 | package: FX-SIMMON | status: done
- branch: pkg/FX-SIMMON | commit: dd3e20492677153c23b3b4e8d27d1c5aa4377514 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- 이 회차의 커밋 셋:
  - `476e435b1c3fe5217b6108d7820f5023381a4aa1`: F5, main `d8515c2e`를 합침
  - `463d9f97a6e75dd9da3f5b2a98a95c0423b6bffd`: F1~F4
  - `dd3e20492677153c23b3b4e8d27d1c5aa4377514`: F6, main `034b6ed0`을 합침
- 보고한 커밋(`ba4758d1`, `463d9f97`)은 다시 쓰지 않았다.

## 변경 요약

**fix.md 결함마다 한 일**

- **F1 고침.** 콘솔에 아무도 쓰지 않은 빈 줄이 생기던 결함이다.
  - 실행 다리(`crates/hbs_cli/src/run_bridge.rs`)가 시뮬레이터 연결이 쓴 바이트를 줄바꿈까지 모은다(`RunMonitor.partial`). 배치에는 온전한 줄만 싣는다.
    - 줄을 끝내지 않은 조각은 배치를 짓지 않는다.
    - 한 번의 쓰기가 끝낸 줄들은 배치 하나다.
    - 쓰기 사이에 나뉜 CR LF는 한 줄을 끝낸다.
  - 줄바꿈 없이 남은 마지막 줄은 실행이 끝날 때 `run.finished` 전에 그대로 간다. 시각은 그 줄의 마지막 바이트의 것이다.
  - 줄바꿈 없는 긴 줄은 `CONSOLE_LINE_BYTES_MAX`(4096 바이트, 코드 상수 [출발점]) 조각으로 간다. 버퍼에 한도를 두기 위해서다.
  - 투영 함수는 다리 상태 위의 함수 `project(state, clock, make)`로 옮겼다. 끝에서 같은 잠금 안에서 부르기 위해서다.
  - 시험: `crates/hbs_cli/src/session.rs`의 `monitor_lines` 셋. 모두 실제 경로 `Lines` → 다리 → `poll_output`을 지난다.
    - `a_said_line_is_one_batch_of_that_line`: `hbs_link::text::say`가 쓴 한 줄이 배치 하나다. 앞 코드에서는 배치가 둘이고 둘째가 `[""]`라서 실패한다.
    - `a_line_in_pieces_is_one_batch_at_its_line_feed`: 여러 호출과 쓰기에 나뉜 줄, 쓰기 사이에 나뉜 CR LF. 앞 코드에서는 조각마다 배치가 생겨 실패한다.
    - `an_unended_line_goes_at_the_end_and_a_long_one_in_pieces`: 끝에 남은 줄이 `Finished` 앞에 오고, 긴 줄은 한도 크기로 간다.
  - 계약: `hbs_cli.md`의 「엔진 제어의 시뮬레이션 실행 모니터」, `hbs_wire.md` FX-SIMMON 절의 `console` 문장.

- **F2 고침.** 다음 실행이 시작되면 끝난 실행의 머리에서 끝 낱말과 띠가 사라지던 결함이다.
  - 동작:
    - 모니터 패널(`crates/hbs_view_monitor/src/lib.rs`)이 보이는 실행의 마지막 사실을 따로 둔다(`kept`). 다른 실행의 사실이 오면(`set_run`) 그때 보이던 실행의 사실을 남긴다.
    - `facts_of`는 새 사실과 남긴 사실 가운데 보이는 실행의 것을 쓴다.
    - 모니터가 다른 세션을 보이면(그 세션의 첫 배치) 남긴 사실을 버린다.
    - 그래서 다음 실행이 배치를 보내기 전까지 끝난 실행의 머리는 `… · 끝남`이고 띠가 남는다.
    - 보인 적 없는 실행의 사실은 여전히 쓰지 않는다. 조립(`monitor_run`)은 그대로다.
  - 시험:
    - 뷰 `an_ended_runs_head_and_strips_stay_until_the_next_runs_first_batch`(새 시험). A의 사실 뒤에 B의 사실이 와도 머리와 띠는 A의 것이다. B의 첫 배치 뒤에는 B의 머리이고 A의 행이 없다. 앞 코드에서는 첫 단언에서 실패한다.
    - `the_facts_of_another_run_do_not_apply`는 그대로 두고 설명만 고쳤다(보인 적 없는 실행의 사실). 이 시험이 박은 상태는 새 기대에서도 맞다.
    - 조립 `crates/hbstudio/tests/fx_simmon/mod.rs`(실제 엔진)를 늘렸다.
      - 실행 A가 끝난 뒤 6줄(첫 읽기 전)에 F9를 두고 다음 디버그 실행 B를 시작한다.
      - 멈춘 동안 B의 시작 답이 왔어도 머리는 `시뮬레이션 실행 <A> · 끝남`이고 띠 0.25가 남는다. 이때 station도 아직 A의 값을 보인다.
      - F5로 11줄까지 가 B의 배치가 오면 머리가 `시뮬레이션 실행 <B> · 실행 중`이고 A의 값이 없다.
      - 앞 코드에서는 B가 멈춘 자리의 머리 단언에서 실패한다.
  - 시험에서 드러난 사실 둘:
    - 새 엔진 세션은 실행 id를 다시 `00000001`부터 쓴다. 두 실행은 세대와 id의 짝으로 가른다.
    - 디버그 시작이 아래 도크의 실행 패널을 앞으로 낸다. 그동안 모니터 패널은 보이지 않아 머리를 다시 짓지 않는다(앞과 같은 동작). 그래서 시험은 읽기 전에 모니터를 다시 보인다.
  - 계약: `hbs_view_monitor.md`의 「실행의 사실」·「끝난 뒤」·시험 줄, `hbstudio.md`의 「실행의 사실」과 시험 문장. 두 문서가 이제 같은 말을 한다.

- **F3 고침.** 실행 상태 낱말과 아이콘의 대응이 두 벌이던 결함이다.
  - `hbs_runs`에 `RunView::state_words(lang)`, `RunView::state_tone()`, `RunTone { Info, Warning, Error }`를 더했다. 이 하나를 셋이 쓴다.
    - 실행 패널의 상태 줄과 아이콘(`hbs_view_run`의 `panel.rs`)
    - 디버그 띠의 끝 낱말(`debug_controls.rs`)
    - 모니터 머리: 조립의 `run_state`는 `RunTone`을 `hbs_station::Severity`로 옮기기만 한다.
  - 지운 것: `hbs_view_run`의 `ended_status`, 그리고 쓰는 곳이 없어진 공개 상수 `hbs_view_run::OUTCOME_UNKNOWN_ICON`. 트리 안에 쓰는 곳이 없고 계약 문서에도 없다. 공개 표면을 좁힌 것이라 적는다.
  - 결과 없이 끝난 실행(`끝남 · 결과 불명`)의 아이콘이 둘로 갈려 있었다(실행 패널 `Info`, 모니터 `Warning`). `Warning`으로 하나로 정했다. 낱말이 결과 불명이고 `OutcomeUnknown` 원인과 같아야 하기 때문이다. 지금은 `hbs_runs`가 끝에 늘 `outcome`을 채우므로 닿지 않는 갈래다.
  - 시험: `crates/hbs_runs/tests/runs/state_words.rs`의 `every_run_state_has_its_words_and_one_icon_level`(모든 단계와 끝 원인, 두 언어, 손 기대). `hbs_view_run`의 기존 시험과 조립 시험은 그대로 통과한다.
  - 계약: `hbs_runs.md`, `hbs_view_monitor.md`, `hbstudio.md`.

- **F4 고침.** ux 3절 「라벨의 아이콘」 표에 `모니터의 머리` 행을 더했다.
  - 벤치 연결은 `Info`다. 시뮬레이션 실행은 `RunView::state_tone`의 대응이다. 상태를 모르면 `Info`다.
  - 「실행 패널·설정」 행에는 대응이 하나이고 모니터 머리와 같다는 문장을 붙였다.

- **F5 고침.** main `d8515c2e`를 `git merge`로 합쳤다(`476e435b`).
  - `fixtures/README.md`의 충돌은 두 쪽의 절을 모두 남겨 풀었다.
  - `s9/sim_monitor`는 사전 차례 자리, 곧 `s9/sim_command`와 `s9/twin` 사이에 두었다. 앞뒤 절은 고치지 않았다.

- **F6 고침.** 463d9f97 뒤에 main에 들어온 FX-STD7 `034b6ed0879a9ce595b0d7aaff0a80c5428607d8`을 같은 worktree와 가지에서 `git merge`로 합쳤다(`dd3e2049`).
  - 충돌은 `fixtures/README.md` 하나였다. main이 `s9/twin` 절의 머리(`… GEN-V-12. FX-STD7`)와 본문을 바꾼 자리와, 이 가지가 그 바로 앞에 더한 `s9/sim_monitor` 절이 겹쳤다.
  - 두 쪽을 모두 남겼다. `s9/sim_monitor` 절은 제자리이고, `s9/twin`의 머리와 본문은 main의 것이다.
  - `git diff 034b6ed0 -- fixtures/README.md`는 `s9/sim_monitor` 절의 더하기뿐이다.
  - 그 밖의 파일(`hbs_cli`의 `tests/bench_run/interactive.rs`·`interactive/safety.rs`·`tests/hbs_cli.rs`)은 자동으로 합쳐졌다. 다른 것은 바꾸지 않았다.
  - main이 std 팩 `supply`를 0.7.0으로 바꿨지만, 합친 트리에서 이 꾸러미의 손 대화록 시험은 그대로 통과한다(`hbs_cli` `fx_simmon` 둘, `hbstudio` `fx_simmon`, 핵심 gate).
  - `git merge-tree --write-tree 034b6ed0 HEAD`는 충돌 없이 끝난다(종료 0).

**판정만 받은 것**
- 엔진은 벤치 연결과 시뮬레이션 실행을 함께 두지 않는다.
  - 연결 중의 시뮬레이션 시작은 `Busy`·`bench_connected`로 거부된다. 실행 중의 `Connect`는 `Busy`로 거부된다.
  - 그래서 지시 판단 3의 공존은 일어나지 않는다. 고르는 규칙(첫 배치가 가장 늦은 세션)은 차례로 이어지는 세션만 다룬다(`hbs_station.md`).
- 닫힌 벤치 연결의 머리: 보류(경미), 고치지 않았다.
- FX-BRK 재생 상대의 자리(`tests/fx_simmon/brk-replace.peer`): 그대로다.

## 수용 기준별 근거

첫 회차의 근거(`report-r1.md`)는 그대로다. 이 회차가 더한 것:
1. **지시 수용 1 / 판단 4.** 조립 시험이 실제 `hbs.exe`와 `hbs-sim.exe`로 본다: 다음 실행이 시작된 뒤에도 끝 낱말과 띠가 남고, 그 실행의 첫 배치로 바뀐다(F2).
2. **콘솔 줄(정직성 2절, 지어내지 않음).** 시뮬레이터 연결의 줄은 온전한 줄 하나로 간다. 빈 줄 배치는 없다(F1 시험 셋).
3. **지시 수용 3.** `fixtures/s5/control/`의 바이트는 그대로다. 새 손 대화록과 견주는 엔진·클라이언트·본문 시험이 두 번 합친 트리에서 그대로 통과한다.
4. **지시 수용 5.** 새 화면 라벨과 새 상태 낱말은 없다.
5. **공통 4절 4.** 마지막으로 합친 트리(`dd3e2049`)에서 핵심 gate가 PASS다.

## 설계 결정과 이유

- **F1: 줄은 실행 다리가 모은다.** `Lines`는 링크 호출마다 새로 생기고, 시뮬레이터 stderr의 줄은 호출 사이에 나뉠 수 있다. 벤치의 투영은 바꾸지 않았다. 벤치 손 대화록의 바이트를 지키기 위해서다.
- **F2: 보이는 실행의 마지막 사실은 패널이 하나 둔다.** 조립이 다음 실행의 사실을 미루는 방법도 있었다. 그러면 다음 실행의 첫 배치 때 그 실행의 사실이 늦는다.
- **F3: 대응은 모델 `hbs_runs`에 둔다.** 뷰끼리는 의존하지 않는다(AGENTS 5절의 2). `hbs_runs`는 `hbs_station`에 의존하지 않으므로 자기 타입 `RunTone`을 둔다.
- **F5·F6: 충돌 풀이.** 두 쪽의 절을 그대로 남겼다. 새 절의 자리는 바꾸지 않았다.

## gate 출력

```
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_runs, hbs_station, hbs_view_monitor, hbs_view_run, hbs_wire, hbstudio]; crate entries [hbstudio, hbs_simhost]; readers of changed files [hbs_cli (fixtures/s9/sim_monitor/run-monitor.transcript), hbs_engine_client (fixtures/s9/sim_monitor/run-monitor.transcript), hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_wire (fixtures/s9/sim_monitor/run-monitor.transcript), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 16 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3024 file(s) from 96 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 768 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋한 트리 `dd3e2049` 그대로에서 돌았다. 작업 트리는 깨끗했고, 그 뒤에 고친 것은 없다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 이 회차의 계약 변경은 모두 같은 커밋 `463d9f97`에 있고, 어느 것도 파일 끝에 붙이지 않았다.
  - F1: `hbs_cli.md`, `hbs_wire.md`
  - F2·F3: `hbs_view_monitor.md`, `hbstudio.md`
  - F3: `hbs_runs.md`
  - F4: `docs/spec/ux.md`
  - F5·F6의 병합 커밋은 `fixtures/README.md`의 충돌만 풀었다.
- 공개 표면을 좁힌 것 하나: `hbs_view_run::OUTCOME_UNKNOWN_ICON`(쓰는 곳 없음).
- 소유자 확인 필요: 모니터 머리의 아이콘과 글, 꺼진 단추의 툴팁이 실제 창에서 읽기 좋은지.
- 이 회차의 파일 수정은 모두 편집 도구로 했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT FX-SIMMON dd3e20492677153c23b3b4e8d27d1c5aa4377514 gate=PASS
