# FX-LIVE 검토
- reviewed_commit: 9deff3fead17aea6b92d741936f45a49f8f2f099 | base: b5062299de6d62c36decf7805d4a84219572c372 | verdict: 수정 필요

## 수행한 검증
- 읽은 것: `AGENTS.md`(Rev 16), `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`, 지적 원문 `FR-C/review-GAP.md`의 FR-GAP-5와 `FR-C/review-UXB.md`의 FR-UXB-1, 설계 8장 "실시간 들여다보기", 16장 UC-5.4, 설계 3장의 `debugger@1` 행, `docs/spec/ux.md` 3절의 고정 어휘 표.
- `git diff b5062299...9deff3fe`(60개 파일)를 끝까지 읽었다: 계약 여덟, 손 fixture 다섯, 정책 둘, `hbs_wire`, `hbs_engine`, `hbs_cli`, `hbs_engine_client`, `hbs_runs`, `hbs_station`, `hbs_view_run`, `hbstudio`의 소스와 시험.
- diff 밖에서 따라간 것:
  - 엔진의 수동 읽기 기록 길: `manual.rs`의 `start_manual`(유휴 조건 62–63행), `run.rs`의 `record_answer`(수동 읽기가 `EventBody::Read`, `cause: Manual`), `engine.rs`의 `handle`(624행 `target_reads.note`), `bench_session`(`fit::bench`가 모든 역할을 맞춤), `select_bench_run`, `return_to_bench`.
  - 멈춤 동안의 수동 보유 변화: `run.rs` 1156행 `ended_holding`, `manual.rs` 169행 `Owner::Manual`, `walk.rs`의 `take_holding`, `debug.rs`의 `observe_debug`(토큰은 국면이 바뀔 때만 바뀜).
  - cli의 관찰 송신: `run_bridge/debug.rs` 139행 토큰 비교, `engine_control.rs`의 시작 갈래(벤치와 시뮬레이션이 같은 다리), `bench/drive/live.rs`의 수동 길.
  - 패널의 `show` 구독(`panel.rs` 78–135행: Station 사건마다 `show`).
  - `hbstudio` 시험이 쓰는 peer 대본(`fx_simmon/brk-replace.peer`)이 시작의 바이트를 견주지 않음.
  - 정책 `wire-keys.txt`에 주석이 말하는 일반 키가 이미 있음.
- 확인한 것: diff의 경로가 모두 범위 안이다. `Cargo.toml`과 lock의 변경이 없다. 기존 `fixtures/`(특히 `fixtures/s5/control/`)는 바뀌지 않았다. 새 fixture는 손으로 쓴 값이고 private 값이 없다.
- cargo와 gate는 돌리지 않았다(지시). gate 결과는 보고의 출력을 믿었다.

## 수용 기준 대조
- **공통 4절 1(지적마다 고침과 시험).** FR-GAP-5와 FR-UXB-1을 한 원인으로 고쳤다. 시험이 층마다 있다. 다만 F1, F2의 실패 방식이 남는다.
- **공통 4절 2.** 걸린 D-n이 없다. 제어 통로의 계약 변경(`hbs_wire.md`)과 새 손 대화록이 같은 커밋에 있다. 충족.
- **공통 4절 3.** 사람·장비가 필요한 확인은 "소유자 확인 필요"에 있다. 충족.
- **공통 4절 4.** 보고에 `[gate] PASS (core: …)`. 다시 돌리지 않았다.
- **지시 수용 1.** `hbstudio` `tests/fx_live`는 실제 `hbs.exe`와 `hbs-sim.exe`를 한도 있는 감독기 아래에서 쓴다. 실패 멈춤에서 보는 것:
  - 보유 셋과 그 줄
  - `watch never`와 구간 시작, 가상 시계
  - `타깃 상태 · 쓸 수 없음(이 실행에 디버거 역할 없음)`(Warning)
  - 역할 읽기 둘과 원천 `시뮬레이션`, `벤치 드라이버` 없음
  - 멈추기 전과 Shift+F5 뒤에 행 없음

  충족.
- **지시 수용 2.** `hbs_cli` `tests/fx_live`가 실제 엔진의 실패 멈춤 줄을 손 대화록의 줄과 바이트로 견준다(가림과 다이제스트 자리 표시 뒤). 그 밖의 관찰에는 들여다보기가 없다. 청하지 않은 시작은 앞의 꼴이고, 두 실행의 기록 줄이 같다. 충족.
- **지시 수용 3.** 새 라벨은 두 언어다. 상태 낱말은 고정 어휘(출처, 원천, `알 수 없음`, `쓸 수 없음(이유)`, 수동 조작 결과)다. 충족(낱말 하나의 물음은 "계약의 문제" 2).
- **판단 1(엔진이 아는 것만, 새로 읽지 않음).**
  - `Engine::inspection`은 `&self`이고 효과를 내지 않는다. 기록이 같음을 cli 시험이 본다. 충족.
  - 모르는 것은 모른다로 싣는다. 타깃 없음, 읽지 않음, 답 없음이 각각 다른 꼴로 실린다.
  - 다만 "이 실행이 읽은 것"의 경계가 유휴 읽기에서 깨진다: F1.
- **판단 2(동결).** 두 멤버는 선택이고, `None`이면 쓰지 않는다. `without_the_request_no_member_is_written`이 그것을 본다. 기존 손 대화록을 읽는 시험들이 `inspect: None`, `inspection: None`으로 기대를 바꾸지 않고 통과한다(보고). 충족.
- **판단 3(상한).** 엔진 64개와 넘친 수, wire의 거절, 패널 종류마다 8행과 `그 밖에 n개`(엔진이 센 수 포함). 충족(F3, F4는 시험과 상수의 경미).
- **목표 2(벤치도 같은 모양, 원천).** 코드 길은 같다. 자동 시험은 시뮬레이션만 거친다(F5).
- **목표 3(멈춘 자리의 것만).** 엔진, wire, 패널이 멈춤이 아닌 상태에서 들여다보기를 내지 않는다. 충족. 다만 멈춘 동안의 수동 조작 뒤에는 낡은 것이 지금 것으로 보인다: F2.

## 결함
F1 [주요] `crates/hbs_engine/src/inspect.rs` 127–150행(`TargetReads::note`), `crates/hbs_engine/src/engine.rs` 624행과 `select_bench_run`(257–296행). 계약 `hbs_engine.md` FX-LIVE 절("`TargetEntry::last`는 이 실행이 … 마지막으로 읽은 것 … 읽지 않았으면 `None`(모른다)")과 `hbs_wire.md`("`outcome`이 없으면 이 실행이 그 역할의 `state`를 읽지 않았다")를 어긴다.
   - 원인: `note`는 `Engine::handle`이 낸 모든 `read` 기록 줄을 원인(`cause`)과 무관하게 적는다. 유휴의 수동 읽기도 같은 길(`Input::Manual`, 답의 `record_answer`가 `EventBody::Read`, `cause: Manual`)로 들어온다. 적어 둔 것을 지우는 곳은 `return_to_bench`뿐이고, `select_bench_run`과 실행의 시작은 그대로 둔다.
   - 실패 방식: 벤치 세션에서 `debugger@1` 역할(예: `probe`)이 있다. 사람이 유휴에서 `bench.manual`로 `probe.state`를 읽는다(첫 실행 전, 또는 `return_to_bench` 뒤 다음 선택 전). 그 뒤 디버그 실행이 그 역할의 `state`를 읽기 전에 중단점이나 실패에서 멈춘다.
     - 관찰되는 것: 멈춤 관찰의 `targets`에 `{"role":"probe","outcome":"done","state":{…}}`가 실린다. 패널은 `타깃 상태 · probe · halted · 측정 · 벤치 드라이버 · …`를 보인다. 그 읽기는 이 실행의 기록에 없고 유휴 출력 뿌리의 기록에 있다.
     - 기대되는 것: `{"role":"probe"}`(outcome 없음)와 `타깃 상태 · probe · 알 수 없음 · 이 실행에서 읽지 않음`.
   - 덧붙임: 보고의 "남은 것"은 "수동 읽기(`bench.manual`)의 `state`는 타깃의 마지막 읽기로 세지 않는다. 기록의 `read` 줄만 센다"라고 적는다. 그러나 수동 읽기는 `cause: Manual`인 `read` 기록 줄이고 `note`가 센다(유휴와 멈춤 모두). 보고의 설명이 코드와 다르다. 이 경로를 잡는 시험이 없다(엔진 시험은 모두 시뮬레이션 일회 실행이다).

F2 [주요] `crates/hbs_cli/src/run_bridge/debug.rs` 139–152행(토큰이 같으면 관찰도 들여다보기도 다시 짓지 않음). 계약 `hbs_cli.md` FX-LIVE 절의 「멈춤의 토큰」. 정직성 2절 6과 지시 목표 1("멈춘 자리의 넷을 보인다"), 판단 1("엔진이 이미 쥔 상태를 싣는다")을 어긴다.
   - 원인: 디버그 토큰은 국면이 바뀔 때만 바뀐다(`debug.rs`의 `observe_debug`). UC-5.4 흐름 3의 수동 조작은 같은 멈춤 안에서 엔진의 보유와 타깃 읽기를 바꾼다(`run.rs` 1156행 `ended_holding`, `Owner::Manual`의 `take_holding`, 수동 읽기의 `note`).
   - 실패 방식: 벤치 디버그 실행이 실패에서 멈춘다. 패널이 `잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · …`를 보인다. 사람이 그 멈춤에서 수동으로 `main.off`를 보내고 응답 확인을 받는다. 엔진의 `inspection()`에서는 그 보유가 빠졌다.
     - 관찰되는 것: 다음 국면 변화(계속이나 정지)까지 패널이 같은 행을 그대로 지금의 보유로 보인다. 그 행에는 시각도 `낡음`도 없다. 같은 멈춤에서 수동으로 `probe.state`를 읽어도 `타깃 상태 · probe · 알 수 없음 · 이 실행에서 읽지 않음`이 남는다. 수동으로 잡은 보유(`수동 조작`)는 그 멈춤 동안 나오지 않는다.
     - 기대되는 것: 멈춘 자리에서 보이는 보유와 타깃 상태가 엔진이 지금 쥔 것이다. 아니면 지금 것이 아니라고 보인다.
   - 덧붙임: 보고가 이것을 "남은 것(고치지 않음)"으로 적었고, 계약 `hbs_cli.md`도 그 동작을 적었다("계약의 문제" 1).

F3 [경미] `crates/hbs_wire/tests/control/live.rs`의 `the_inspection_refuses_what_it_cannot_mean`. 시험 설명은 "read and written … a list past the bound"이지만, 넘친 목록의 거절은 쓰기(`encode`)만 시험한다.
   - 실패 방식: `Inspection::read`의 `check_entries`(`bodies/debug_control.rs` 263행)를 지우면 65개 원소의 `held`·`targets`·`observers`를 지닌 `run.debug_changed`를 읽기가 받아들인다. 그래도 어떤 시험도 실패하지 않는다. 기대: 읽기 쪽 상한 거절이 깨지면 시험이 실패한다.

F4 [경미] `crates/hbs_wire/src/control/debug.rs` 55행과 `crates/hbs_engine/src/inspect.rs` 12행. 같은 상한 `INSPECTION_ENTRIES_MAX = 64`가 두 크레이트에 따로 있다(AGENTS 10절의 중복). 둘을 묶는 시험이나 단언이 없다.
   - 실패 방식: 엔진 쪽만 64보다 크게 바꾸면, 65개 이상을 쥔 멈춤에서 다리가 지은 `DebugChanged`를 wire 쓰기가 "too many inspection entries"로 거절한다. 그래도 시험은 통과한다. 기대: 두 값이 갈라지면 시험이 실패한다.

F5 [경미] 벤치 대상의 들여다보기를 자동 시험이 거치지 않는다(목표 2).
   - 실패 방식: `inspect.rs`의 `source: cx.config.target.source()`를 `Source::Simulated`로 고정해도 모든 시험이 통과한다. 엔진 시험은 시뮬레이션만, cli와 `hbstudio` 시험도 시뮬레이션만 거친다. wire와 패널은 손 값이다.
   - 그러면 벤치 실행의 타깃 `state`가 원천 `시뮬레이션`으로 실려 보인다(정직성 2절 5). `bench/drive.rs`의 `send_debug_position` 변경도 시험되지 않는다. 기대: 벤치 실행의 멈춤 들여다보기가 원천 `bench`를 지니는지 잡는 시험이 있다. 장비 없는 벤치 대화형 시험의 틀(`tests/bench_run/interactive`)은 이미 있다.

## 계약의 문제
1. `hbs_cli.md` FX-LIVE 절의 「멈춤의 토큰」은 "멈춘 동안 사람의 수동 조작이 보유를 바꾸면 들여다보기는 그 멈춤의 처음 것으로 남는다"를 계약으로 적는다. 이 절이 F2의 동작을 박아 둔다.
   - 묶음 D의 토큰 규칙이 걸린다. 클라이언트는 같은 토큰이나 더 작은 토큰의 관찰을 프로토콜 끝으로 받는다(`events.rs`).
   - 그래서 고치려면 동결의 판단이 필요할 수 있다(지시의 판단 2: "동결을 바꿔야 하면 멈추고 보고한다"). 주도 세션이 판단할 몫이다.
2. 관측자 행의 `창이 열리기 전`(`window not yet open`, `crates/hbs_view_run/src/inspection.rs` 290행)은 ux 3절 "그 밖에 고정해 쓰는 문구"의 `창 이전`(`Before window`, 장벽보다 먼저 온 사건)과 가까운 낱말을 다른 뜻에 쓴다. 상태 낱말인지 라벨인지 ux 3절이 정하지 않는다. 판단은 주도 세션의 몫이다.
3. 지시 목표 1은 관측자의 "무장 시각"을 말한다. 계약은 판정 구간의 시작(`from_ns`)을 싣는다. `watch`에서는 둘이 같지만, 창 전에 무장한 사건 줄은 무장 시각 없이 `창이 열리기 전`만 보인다. 엔진의 `EventLine`이 무장 시각을 지니지 않기 때문이다. 이 차이를 받아들일지는 주도 세션이 정한다.

## 확인하지 못한 것
- cargo와 gate를 돌리지 않았다. 시험이 통과한다는 것과, 보고가 적은 "고치기 전 코드에서 실패"는 확인하지 않았다.
- F1과 F2는 코드를 읽어 따라간 것이다. 벤치 대화형 실행으로 재현하지 않았다.
- 실행 패널의 들여다보기 행이 실제 창에서 읽기 좋은지(행 수, 잘림, 아이콘). 소유자 확인 필요.
- 실장비 벤치에서의 같은 꼴. 소유자 확인 필요.
- 보고의 "리드에게 요청" 2(시뮬레이션 멈춤에서 레벨 watch가 가상 시계를 돌림)는 이 꾸러미 전의 동작이다. 결함으로 다루지 않았다.

REVIEW FX-LIVE 9deff3fead17aea6b92d741936f45a49f8f2f099 verdict=수정 필요
