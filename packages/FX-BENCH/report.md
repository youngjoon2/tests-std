# FX-BENCH 보고
- rev: 16 | package: FX-BENCH | status: done
- branch: pkg/FX-BENCH | commit: cf59ee728c50428c798b21c5186d0968795382ef | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**수정 회차 1: `fix.md`의 결함마다 한 일.**

| 결함 | 한 일 | 시험 | 고치기 전 코드에서 실패함(돌려서 확인) |
|---|---|---|---|
| F1 [차단] | **고침.** 벤치 호스트(`hbs_cli/src/bench/drive.rs`)가 대기의 사본(`wait` 필드)을 지웠다. 걸린 대기는 언제나 엔진에서 읽는다. 새 공개 함수 `Engine::waiting_until() -> Option<Nanos>`가 걸린 교환이 대기일 때 그 `at`을 준다(더하기만 한 표면). 호스트는 이것으로 대기의 시각을 재고(지나면 `TimeReached`), 스트림 메시지 뒤의 이른 답도 이것이 `Some`일 때만 준다. 엔진은 정지, 일시 정지 요청, 재개, 안전화의 시작, 포트 상실에서 대기를 효과 없이 거둔다. 그 뒤에는 호스트가 답하지 않는다. 바뀌기 전 코드의 같은 뿌리 실패도 함께 없어진다. 사본의 시각이 정리 호출 중에 지나서 답하던 것이다. 엔진 계약에 이것을 적었다(`hbs_engine.md` 4.1의 "거둔 대기", 2절 표면). 엔진은 받지 않는 입력을 조용히 버리지 않는다. 지금처럼 `UnexpectedInput`이다 | `hbs_cli` `bench_run::interactive::fx_bench::a_message_after_a_stop_answers_no_withdrawn_wait`, `…::a_message_during_a_pause_answers_no_withdrawn_wait`(실제 `hbs.exe engine` 호스트, 실제 `hbs-driver-std.exe`, 루프백 재생 상대). `hbs_engine` `stage_three::fx_bench::a_stop_a_pause_and_a_resume_withdraw_the_wait`(연습 세션) | 첫 회차 호스트(273ff7eb의 `drive.rs`, `drive/live.rs`)로 바꿔 돌렸다. 정지: `Finished { exit_code: 4, complete: false }`. 일시 정지: 실행이 일시 정지 줄에서 끊기고, 메시지의 줄조차 쓰이지 않았다. 엔진 시험: 거둔 대기의 시각에 준 `TimeReached`가 `UnexpectedInput`이다. 바뀌기 전 호스트가 사본의 시각이 지나 준 바로 그 입력이다 |
| F2 (D-26) | 이 회차에 없음(판정: 계약 변경 꾸러미 FX-D26) | - | - |
| F3 [경미] | **고침.** `hbs_engine.md` 16.3에서 "벤치에서는 대기가 그 끝까지 간다 … 계약 32가 푼다"를 지웠다. 지금 동작 하나만 적었다: 벤치 호스트가 스트림 메시지 뒤에 엔진이 아직 가진 대기에 곧 답하고, 창이 사건의 순간에 끝난다 | 문서 | - |
| F4 [경미] | **고침(5.5절의 동작이 서게).** 앞당김을 "앞 표본을 물은 순간 + 0.75p"에서 "앞 표본의 순간 + 0.75p"로 바꿨다. 판단 5의 글자 그대로이고, 첫 순간에서 시작하는 한 격자다. 한 창에서 주기와 첫 순간이 같은 줄들이 모든 순간을 함께 갖는다. 그래서 실패한 순간의 남은 읽기가 다른 줄을 판정한다. 계약 5.3.2에 적었다 | `hbs_engine` `stage_three::fx_bench::a_failure_mid_window_reads_the_other_line_of_its_instant` | 첫 회차의 기준(물은 순간)으로 돌렸다: `expect`가 `미평가(앞의 실패)`였다(기대는 그 순간의 통과) |

- **F4로 바뀐 기대.** `stage_three::fx_bench::a_host_late_within_the_lead_lets_an_always_pass`의 표본 수가 10에서 13이 되었다.
  - 25 ms 늦는 호스트에서 순간은 0, 75, 150, …이다. 첫 표본 뒤에는 각 순간보다 25 ms 늦게 묻는다.
  - 그래서 첫 거리는 100 ms이고 나머지는 75 ms다. 손으로 셌고 주석에 적었다.
- **바뀌지 않은 기대.** 여유를 넘는 늦음(30 ms, 첫 거리 105 ms로 공백), 늦음 없음(15표본, 간격 75 ms), `fx_eng2` 연습 창(4/5)은 그대로다.
- **늦음 여유의 정확한 뜻(계약 5.3.2에 적음).**
  - 두 표본의 거리는 0.75p에 "이 표본이 제 순간보다 늦게 물린 만큼"을 더하고 "앞 표본의 그 늦음"을 뺀 것이다.
  - 첫 표본은 d에 곧바로 묻는다. 그래서 대기마다 p/4까지 늦게 답하는 호스트는 공백이 되지 않는다.
  - 첫 대기에서 p/4보다 늦거나, 늦음이 앞 대기보다 p/4 넘게 늘면 공백이다.

**시험 도구 변경.**
- `hbs_engine` `tests/stage_three/fx_eng1.rs`의 연습 `Drive`:
  - `peek` 훅을 더했다. 효과마다, `before`의 입력을 넣은 뒤에 엔진을 `&mut`로 받는다.
  - 기존 시험은 그 훅을 쓰지 않는다.
  - `Drive::rehearsal`을 `pub(super)`로 열었다.
- `hbs_cli` `tests/bench_run/interactive.rs`: `mod fx_bench;`를 더했다. 그 모듈은 `bench_run::interactive`의 비공개 `Client`를 쓰기 때문에 `interactive/fx_bench.rs`에 두었다.
- 시험은 기록의 멤버 이름(`"k"` 등)을 문자열로 쓰지 않는다. gate의 wire 이름 규칙 때문이고, 값(`cooler.start`, `done`, `overspeed`)으로만 기다린다.

**첫 회차의 변경**(273ff7eb, 첫 보고 `report-r1.md`)은 그대로다: D-2 (c), 벤치 폴링의 앞당김, 16.7의 글. D-26은 요청이다.

## 수용 기준별 근거

- **fix.md F1의 기대.**
  - 엔진이 거둔 대기에 호스트가 `TimeReached`를 보내지 않는다. 호스트에 대기의 사본이 없다.
  - 정지와 스트림 메시지가 겹쳐도 실행은 끝까지 기록된다: 정지 줄, 정리의 읽기와 판정(통과), 메시지의 줄, 끝 안전화, 확인됨 끝 상태, 꼬리. `complete`이고 종료 0이다.
  - 일시 정지와 메시지가 겹쳐도 같다: 일시 정지, 메시지 줄, 재개, 확인됨 끝 상태, 꼬리.
  - 바뀌기 전 코드의 같은 뿌리(거둔 대기의 시각에 준 답)는 엔진 시험이 그 입력을 재현해 거부됨을 보인다. 호스트는 그 대기를 읽지 않으므로 그 입력을 만들 수 없다.
  - 장치는 루프백 재생 상대뿐이다(AGENTS 3절).
- **F3.** 16.3이 한 가지만 말한다.
- **F4.** 5.5절의 동작이 앞당김에서도 선다. 그것을 박는 시험이 있다.
- **공통 4절 4.** 핵심 gate PASS(아래).
- **계약.** `hbs_engine.md`:
  - 2절 표면: `waiting_until`.
  - 4.1: "거둔 대기".
  - 5.3.2: 순간의 격자, 여유의 뜻, 같은 순간의 읽기.
  - 16.3: 고침.

  `hbs_cli.md`: 「벤치 호스트의 대기와 스트림 메시지」에 사본을 두지 않는 규칙과 시험을 더했다.

## 설계 결정과 이유

- **호스트가 사본을 두지 않고 엔진에 묻는다.**
  - 대기를 거둘 때 효과를 하나 더 내는 길(엔진이 호스트에 알림)도 있었다. 그러나 `Effect`에 갈래를 더하면 범위 밖 호스트에 새 갈래가 생긴다. `hbs_cli`의 시뮬레이션 호스트(`session.rs`)와 `hbs_engine_client`다.
  - 엔진은 대기를 이미 상태로 가진다. 그래서 같은 사실을 두 곳에 두지 않는 쪽을 골랐다.
  - 호스트가 안전화·연결 실패·기록 실패·한 회차 끝에 사본을 지우던 다섯 자리도 없어졌다. 그때 엔진은 이미 대기를 거둔다(사다리가 걸린 교환을 `Nothing`으로 바꾼다). 그래서 동작이 같다.
- **앞당김의 기준은 표본 순간의 격자다.** 판단 5의 글자("앞 표본의 순간 + p보다 비율만큼 일찍")와 5.5절(같은 순간의 읽기)이 함께 선다. 대가는 있다: 첫 대기의 늦음만큼은 여유가 한 번에 쓰인다.
- 시뮬레이션(가상 시계)은 여전히 시간표 그대로이고, 점 시각 기준 기록은 바이트 그대로다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1641 file(s) from 39 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 570 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 cf59ee72와 같은 작업 트리로 돌렸고, 그대로 커밋했다. 작업 트리는 깨끗하다.
- 전체 로그: `D:\hbstudio-wt\n3\target\fxbench-gate3.log`.
- 이 회차 중간의 gate 두 번은 실패했고 고쳤다.
  - scans: 시험 문자열의 wire 키.
  - clippy: `type_complexity`.

## 계약과 다른 점, 남은 것

1. D-26(F2)은 FX-D26의 몫이다.
2. 검토가 따로 짚은 "계약의 문제 1"에는 이 차이 밖의 관찰이 있다. 권한 대기(엔진 `pending`이 `Nothing`) 동안 온 `Stream`은 엔진 오류(`lost_place`, run.rs 1384)다. 같은 뿌리(호스트의 대기 사본)가 아니라 손대지 않았다. 일시 정지 요청은 걸린 교환이 없으면 같은 처리에서 곧 `paused`가 된다(`control_boundary`). 그래서 일시 정지 중 메시지는 이 오류에 닿지 않는다. 시험이 그것을 보인다.
3. 시뮬레이션 호스트(`hbs_cli/src/session.rs`, 범위 밖)는 대기마다 `sim.advance`를 곧바로 기다리고, 끼어든 제어는 `Waited::Interrupted`로 받는다. 사본을 들고 기다리지 않으므로 바꾸지 않았다. 코드 읽기로만 확인했다.
4. 소유자 확인 필요: 없음.

## 의존성과 lock 변경

없음. 보호 경로는 바꾸지 않았다.

## 리드에게 요청

1. 위 "남은 것" 2(권한 대기 중 `Stream`의 엔진 오류)를 따로 볼지 판단해 달라.

REPORT FX-BENCH cf59ee728c50428c798b21c5186d0968795382ef gate=PASS
