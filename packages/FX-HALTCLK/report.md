# FX-HALTCLK 보고
- rev: 16 | package: FX-HALTCLK | status: done
- branch: pkg/FX-HALTCLK | commit: 6a3327f77446e165525356925ce9bf6c7205c5a0 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적마다 한 일**

- **FX-LIVE 요청 2(시뮬레이션의 멈춤에서 레벨 watch가 가상 시계를 돌림) 고침.**
  - 시험: `hbs_engine` `tests/stage_three/fx_haltclk.rs`의 셋.
    - `a_simulated_halt_asks_no_wait_and_the_watch_samples_on_from_the_halted_instant`
    - `a_sample_of_the_halted_instant_is_read_and_nothing_after_it`
    - `a_rehearsal_halt_keeps_its_watch_sampling`
  - 고치기 전 코드에서(변이로 확인, 아래 표): 시뮬레이션 실행이 중단점(0 ns)에서 멈추면 엔진이 `WaitUntil(100 ms)`를 냈다. 쌍둥이가 답하자 멈춘 동안 watch가 100, 200, 300 ms에 읽었고, 계속한 뒤의 `wait 250 ms` 줄이 300 ms에서 시작해 550 ms에 끝났다. 멈추지 않은 같은 실행에서는 0 ms에 시작해 250 ms에 끝난다. 일시 정지(100 ms)에서는 기록의 `wait` 줄이 `late 150 ms`가 되었다. 사람이 계속할 때까지 멈춤이 가라앉지 않았다.

**층마다 바꾼 것**

- `hbs_engine` `src/walk.rs`의 `step`: 일시 정지가 걸린 실행(멈춤)에서 다음 watch 표본의 `wait_for`를 시계가 실제인 실행(`!cx.simulated()`: 벤치, 연습)에서만 부른다.
  - 시뮬레이션 실행은 걸린 교환 없이 쉰다. `advance`의 기존 갈래(`paused && Pending::Nothing`이면 돌아감)가 그대로 받는다.
  - `serve`는 그대로다. 그 주석에 시뮬레이션의 멈춤에서 읽는 것은 멈춘 순간에 이미 닿은 표본뿐이라고 적었다.
- 공개 표면, 기록 판, 기록 줄의 꼴, 설정은 바꾸지 않았다.
- 계약.
  - 설계 8장 「일시 정지」 항목: "`watch`는 계속 돈다."를 지시의 글로 바꿨다. 범위의 protected 줄이 그 파일을 적는다.
  - `hbs_engine.md`:
    - 16.7 T1에 한 문장.
    - 17.8의 "watch는 계속 감시한다"를 벤치·연습과 시뮬레이션으로 나눴다.
    - 새 하위 절 「17.8.2 FX-HALTCLK: 시뮬레이션 실행의 멈춤과 가상 시계」를 17.8.1(FX-ASK1의 사람의 기다림) 바로 뒤, 17.9 앞에 두었다. 파일 끝이 아니다.
    - 「FX-ENG1」 절의 FR-FNA-24 항목에 괄호 하나.
- 시험.
  - 새 파일 `tests/stage_three/fx_haltclk.rs`. `tests/stage_three/mod.rs`에 `mod fx_haltclk;`를 `mod fx_eng5;` 뒤에 더했다.
  - `tests/stage_three/fx_eng1.rs`:
    - `Drive::debug`(엔진의 `configure_debug`를 부르는 도우미)를 더했다.
    - 기존 시험 `a_paused_wait_until_does_not_read_while_the_watch_does`(FR-FNA-24)를 시뮬레이터에서 연습 세션(`Drive::rehearsal`)으로 옮겼다. 아래 「계약과 다른 점」을 본다. 기대는 그대로다.

## 수용 기준별 근거

1. **공통 4절의 1.** 지적(FX-LIVE 요청 2)을 고쳤다. 시험과 변이는 아래 표다.
2. **공통 4절의 2.** 지시의 판단 1~3대로 설계 8장과 `hbs_engine.md`를 같은 커밋(3fc11606)에서 고쳤다. 계약이 지금 동작을 박아 둔 시험(FR-FNA-24) 하나를 바꿨다.
3. **공통 4절의 3.** 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰는 확인은 없다. 순수 엔진, 쌍둥이 상대, 주입한 시계뿐이다.
4. **공통 4절의 4.** 핵심 gate PASS(아래).
5. **지시 수용 1(시뮬레이션의 멈춤).** `a_simulated_halt_asks_no_wait_and_the_watch_samples_on_from_the_halted_instant`. 테스트는 `watch always main.voltage < 15V`(주기 100 ms), `main.set`, `wait 250 ms`, `expect`다.
   - 멈춤 셋을 본다. 중단점(`wait` 줄, 0 ns), 일시 정지(100 ms), 실패에서 멈추기(`expect … > 15V`, 250 ms).
   - 멈춤마다 이렇다.
     - 드라이브가 답할 것이 없어 한 번 쉬고, 그때 `waiting_until()`이 `None`이다. 멈춤이 낸 효과마다 본 `waiting_until()`도 모두 `None`이다.
     - 멈춘 동안 장비 호출이 없다.
     - 기록의 `pause` 줄은 `[paused at, resumed at]`이고 둘 사이에 줄이 없다.
     - 다음 입력은 시험의 사람이 낸 디버그 `Continue`다.
   - 계속한 뒤:
     - watch가 멈춘 시각에서 시간표대로 다시 읽는다. 중단점은 100, 200 ms와 닫을 때의 250 ms, 일시 정지는 200, 250 ms, 실패는 250 ms다.
     - 기록의 시각(동작, 읽기, 대기와 `late`, 판정의 창·표본 수·간격, 범위를 떠난 순간)이 멈추지 않은 같은 실행과 줄마다 같다. 멈춘 시간만큼 건너뛰지 않는다.
   - 더해서 `a_sample_of_the_halted_instant_is_read_and_nothing_after_it`가 계약 17.8.2의 문장 하나를 박는다. 같은 순간(100 ms)의 두 watch 가운데 앞의 읽기가 걸린 동안 일시 정지가 오면:
     - 뒤의 watch는 그 순간의 표본을 멈춤 안에서 읽는다(시계를 옮기지 않는다).
     - 그다음 기다림 없이 쉬고, 기록 시각은 멈추지 않은 실행과 같다.
6. **지시 수용 2(벤치 꼴은 그대로).** `a_rehearsal_halt_keeps_its_watch_sampling`. 같은 테스트를 연습 세션(시계가 실제인 실행, 벤치 꼴)에서 돌려 중단점과 일시 정지에서 멈춘다.
   - 멈춘 동안 watch가 주기 안마다(연습의 앞당긴 격자, 5.3.2절) 세 번 읽는다.
   - 엔진의 `waiting_until()`이 `Some`이고 실행은 쉬지 않는다.
   - 기록의 멈춤과 재개 사이에 그 세 읽기가 있다.
   - 기존 `a_paused_wait_until_does_not_read_while_the_watch_does`(FR-FNA-24)도 연습 세션에서 그대로 통과한다.
7. **지시 수용 3(기존 시험과 기준 대화록).**
   - `hbs_engine` 시험 전부가 통과한다. 통합 403, 단위 7, 문서 시험 9이고 gate의 tests 단계에서도 돈다.
   - 기준 대화록을 실제 엔진과 견주는 `hbs_cli` 시험은 gate가 고르지 않으므로 따로 돌렸다(`cargo test -p hbs_cli --all-features`). 라이브러리 153, 실행 파일 5, 통합 434가 모두 통과한다.
     - 첫 회에는 통합 68개가 실패했다. 모두 이 worktree에 `hbs-driver-std.exe`, `hbs-adapter-rig.exe`가 지어지지 않아서였다(`built()`의 "missing beside hbs.exe" 단언).
     - 드라이버와 `hbs_adapter`의 실행 파일을 지은 뒤 그 묶음(`bench_run`, `fx_bench`, `fx_conf`, `gate::crash`, `pack_commands`)을 다시 돌려 모두 통과했다.
   - G 차선(`hbstudio`, gpui)의 시험은 짓지 않았다(N 차선).

**시험마다 잡는 변이**

| 시험 | 잡는 변이(확인한 것) |
|---|---|
| `fx_haltclk::a_simulated_halt_asks_no_wait_and_the_watch_samples_on_from_the_halted_instant` | 고치기 전 코드(`step`의 조건을 `true`로): 쉼이 없음, 멈춘 동안 watch 읽기, `wait` 줄이 300 ms에서 시작함으로 실패(실행함). 그 밖에: 멈춤에 대기를 남김, 계속한 뒤의 표본을 건너뜀, 시각이 멈춤만큼 뜀 |
| `fx_haltclk::a_sample_of_the_halted_instant_is_read_and_nothing_after_it` | 고치기 전 코드: 멈춘 동안 200, 300, 400 ms를 읽고 `wait` 줄이 `late 150 ms`가 되어 실패(실행함). 멈춘 순간의 표본을 재개 뒤로 미룸(`serve`에서 멈춘 시뮬레이션의 watch를 뺌): 그 읽기가 재개 뒤에 서서 실패(실행함). 그 표본을 버림 |
| `fx_haltclk::a_rehearsal_halt_keeps_its_watch_sampling` | 규칙을 시계가 실제인 실행에도 씀(`step`의 조건을 `false`로): 연습의 멈춤이 쉬어 실패(실행함). 같은 변이에 `fx_eng1::a_paused_wait_until_does_not_read_while_the_watch_does`도 실패한다(일시 정지 한계 만료로 끝남, 실행함) |

변이는 편집 도구로 넣고 같은 도구로 되돌렸다. 되돌린 뒤 `walk.rs`는 커밋과 바이트가 같다(`git status` 깨끗).

## 설계 결정과 이유

- **기다림만 거둔다(`step`).** 지시의 판단 1은 "엔진은 멈춤 동안 watch의 표본을 위한 기다림을 내지 않는다"이다.
  - 그래서 멈춘 시뮬레이션 실행의 `step`이 `wait_for`를 부르지 않게 했다. 시간이 가지 않으니 새 표본 순간이 오지 않고, 실행은 걸린 교환 없이 쉰다.
  - `serve`는 그대로다. 멈춘 순간에 이미 닿은 표본(같은 순간의 다른 읽기가 걸린 동안 일시 정지가 온 때)은 그 순간의 것이라 멈춤 안에서 읽는다. 가상 시계를 옮기지 않고 증거를 버리거나 미루지도 않는다.
  - `serve`에서 watch를 통째로 빼면 같은 순간에 기다리는 멈춤(`stopping`)이 그 순간의 watch 읽기 없이 돌 수 있다. 그러면 같은 순간의 위반이 흐름을 정하는 규칙(16.7 T2)이 바뀐다. 그래서 고르지 않았다.
- **가르는 기준은 시계.** 기준은 `Context::simulated()`(= 무장하지 않는 실행 = 가상 시계)이다. 기존에 가상 시계의 예외(E3, B16, 5.3.2 앞당김)를 가르는 함수와 같다. 연습 세션은 시계가 실제(엔진 시계)이므로 벤치와 같이 watch가 계속 돈다. 설계 8장의 문장은 "벤치"라고 하고, 계약은 "시계가 실제인 실행(벤치, 연습)"이라고 적었다.
- **멈춤의 종류를 가리지 않는다.** 일시 정지, 중단점, 단계의 끝, 실패에서 멈추기는 엔진 안에서 모두 `control.paused`다. 한 자리에서 고치면 넷이 같다. 시험은 셋을 본다(단계의 끝은 중단점과 같은 길).
- **시험의 자리.** `hbs_engine.rs`의 모듈 목록에는 FX-LIVE가 `mod live;`를 더하므로 손대지 않았다. 새 시험은 `tests/stage_three/` 아래에 두고 그 `mod.rs`에 한 줄을 더했다. 연습 세션과 쌍둥이 상대를 모는 `fx_eng1::Drive`를 다시 쓰려고 그 안에 `debug` 도우미 하나를 더했다.
- **시험의 사람.** 드라이브가 답할 것이 없을 때만 `idle`이 불린다. 그 순간 엔진의 위치가 멈춤이면 사람이 `Continue`를 낸다. 쉰 기록이 곧 "다음 효과가 사람의 조작을 기다린다"의 근거다. 연습에서는 멈춘 동안의 watch 셋째 읽기 뒤 대기에서 사람이 계속한다.

## gate 출력

```
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_engine]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 858 file(s) from 13 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 353 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋한 트리 `6a3327f7` 그대로에서 돌았다. 작업 트리는 깨끗했다.

- 앞선 커밋 `3fc11606`의 gate는 clippy `type_complexity`(시험의 묶음 타입)로 실패했다.
- `abfbe5e7`에서 이름을 붙여 통과했다.
- `6a3327f7`은 시험 하나의 문서 주석(잡는 변이)만 고친 커밋이고, 그 위에서 다시 통과했다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점은 없다.** 계약은 지시대로 바꿨다(설계 8장, `hbs_engine.md`). 기록 판, 기준 파일, fixture, `fixtures/README.md`는 바꾸지 않았다.
- **기존 시험 하나의 대상을 바꿨다.** `fx_eng1::a_paused_wait_until_does_not_read_while_the_watch_does`(FR-FNA-24)는 시뮬레이터에서 "일시 정지 중 watch가 읽는다"를 박아 두고 있었다. 새 판단에서는 시뮬레이션의 멈춤에서 watch가 읽지 않으므로, 그 시험을 같은 글과 같은 기대로 연습 세션에서 돌린다(공통 2절 4의 "계약이 지금 동작을 박아 둔 시험도 바꾼다"). 시뮬레이션 쪽은 새 시험이 본다.
- **FX-LIVE(가지 `pkg/FX-LIVE`, 9deff3fe)와 같은 줄은 고치지 않았다.** 병합 기준에서 본 FX-LIVE의 몫은 아래와 같고, 이 꾸러미가 고친 곳과 겹치지 않는다.

  | 파일 | FX-LIVE가 고친 곳 | 이 꾸러미가 고친 곳 |
  |---|---|---|
  | `walk.rs` | `Held`의 필드와 `inspected`, `Walk::observers`와 그 도우미, `started`, `take_holding` | `step`의 멈춤 갈래와 `serve`의 주석 |
  | `hbs_engine.md` | 「계약 39의 디버그·수동·코드 명령 제어」 표 뒤, 「FX-ENG1」 제목 앞에 절 하나 | 16.7 T1, 17.8, 새 17.8.2, 「FX-ENG1」 절의 FR-FNA-24 항목(그 제목에서 넷째 줄 아래, 사이에 바뀌지 않은 줄이 있다) |
  | `tests/hbs_engine.rs` | 모듈 목록에 `mod live;` | 고치지 않음 |
  | `fx_eng1.rs`, `stage_three/mod.rs` | 고치지 않음 | 위의 시험 변경 |

  - FX-LIVE의 들여다보기 시험은 사건 watch를 쓰므로 이 변경과 상관없다. 병합 뒤 레벨 watch가 무장된 시뮬레이션의 멈춤도 들여다볼 수 있다(멈춤이 가라앉는다).
- **엔진만으로 막을 수 없는 길은 찾지 못했다.** `hbs_cli` `session.rs`는 읽기만 했다.
  - 디버그 신호는 호스트의 가상 지금(`self.now`, 마지막 `TimeReached`의 시각)에 넣는다(`signal.apply(self.now, …)`).
  - 실시간 속도(`pace`)의 대기 길이는 벽시계의 시작에 묶이지 않는다(`Pacer::length`는 뒤처진 몫만 뺀다). 멈춤 뒤에 가상 시간을 따라잡으려 서두르지 않는다.
  - 시뮬레이션의 스트림 메시지는 `sim.advance` 아래에서만 온다.
  - 엔진 쪽의 남은 조건: `Input::Debug`의 `now`가 엔진의 지금보다 늦으면 `debug_request`가 그 시각을 지금으로 받는다(시계가 그만큼 간다). 지금의 호스트는 그런 `now`를 주지 않는다.
- **남은 것(고치지 않음).**
  - 디버그가 아닌 `SessionControl::Pause`로 멈춘 시뮬레이션 실행이 쉬는 동안 `PortLost { outstanding: None }`이 오면 엔진이 거부한다(`port_lost`는 쉬는 멈춤을 디버그 실행에서만 받는다). 레벨 watch가 없는 멈춤에서는 전에도 그랬다. 제품 코드에서 `Pause`를 내는 것은 디버그(`debug.rs`)뿐이라 닿는 길은 없다.
  - 일시 정지에 걸친 창은 시뮬레이션에서도 전과 같이 판정 불가(창 안에서 일시 정지)로 닫힌다. 설계 8장의 그 문장은 바꾸지 않았다. 아래 요청 2다.
- **소유자 확인 필요.** 앱에서 레벨 watch가 있는 시뮬레이션 실행을 디버그로 멈췄을 때, 실행 패널·모니터의 시각과 읽기 줄이 멈춘 동안 늘지 않는지. 이 판은 순수 엔진 시험과 `hbs_cli` 시험으로만 확인했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **G 차선 확인.** `hbstudio`의 시험(예: `tests/fx_live`, 디버그 띠와 실행 패널 시험) 가운데 레벨 watch가 있는 시뮬레이션 실행의 멈춤에 기대는 것이 있으면, 이 변경으로 그 동안의 읽기가 없어진다. N 차선이라 짓지 않았다. 병합 전에 G 차선의 gate로 확인해 주기 바란다.
2. **시뮬레이션 멈춤에 걸친 창.** 가상 시계가 서므로, 시뮬레이션에서는 일시 정지에 걸친 창을 판정 불가로 닫지 않고 계속한 뒤 이어 판정할 수도 있다(그동안 시간이 가지 않았다). 지시가 이것을 다루지 않아 설계 8장의 "정지에 걸친 창은 판정 불가"를 그대로 두었다. 바꿀지는 판단이 필요하다.

REPORT FX-HALTCLK 6a3327f77446e165525356925ce9bf6c7205c5a0 gate=PASS
