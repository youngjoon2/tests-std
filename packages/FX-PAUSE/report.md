# FX-PAUSE 보고
- rev: 16 | package: FX-PAUSE | status: done
- branch: pkg/FX-PAUSE | commit: 723b46a4010d4541046b124759b0287d386e8577 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

목표마다 한 일:

| 목표 · 수용 기준 | 한 일 | 시험 | 고치기 전 코드에서 |
|---|---|---|---|
| 목표 1 · 수용 1 | **고침.** 기다림만 이어지는 구간의 일시 정지가 Paused로 서고, 정지가 받아들여지고, 기록이 완결된다. | `tests/fx_pause`의 `a_pause_among_waits_holds_the_run_where_the_simulator_is`, `src/session.rs`의 `deferred::a_pause_and_a_stop_under_an_advance_take_effect_at_its_end` | 돌려서 확인했다. 일시 정지 뒤 실행이 내부 오류로 끝나고, 다음 조작이 `debug_run_ended`로 거부된다. |
| 목표 2 · 수용 2 | **고침.** 일시 정지가 선 순간 엔진과 시뮬레이터의 시각이 같다. | 위 둘. 기록의 일시 정지·정지 줄과 끝 안전화 확인 읽기의 엔진 시각, 그리고 쌍둥이가 준 값의 시각을 대조한다. | 정지 시험에서 엔진은 0, 시뮬레이터는 1 ms였다(값의 `t` [1000000,1000000]). |
| 수용 3 | **고침.** 디버그 정지도 같은 규칙이다. 건너뛰기는 직접 시험하지 않았다(「남은 것」). | `tests/fx_pause`의 `a_stop_among_waits_stops_the_run_where_the_simulator_is`, `deferred::…`(일시 정지와 정지를 함께 준다) | 정지는 `sim.advance`가 걸린 채로 기다림의 시작(0)에 섰고, 시뮬레이터는 1 ms였다. |
| 목표 3 · 수용 4 | **지킴.** 실제 속도의 `pace_until`은 바꾸지 않았다. 기다림의 시작에 신호를 적용하는 몸만 `Drive::at_wait_start`로 옮겨 같이 쓴다. | `tests/fx_start` 여섯이 gate에서 그대로 통과한다. | 해당 없음 |
| 판단 2 | **확인.** 내부 오류의 끝은 지금 계약대로다(「설계 결정과 이유」). | 해당 없음 | 해당 없음 |

### 바꾼 것 (`crates/hbs_cli/src/session.rs`)

1. **`Drive::wait`.** `under`가 `Under::Advance`면 제어 신호를 꺼내지 않는다. 그동안 `next_or`의 신호 future는 늘 Pending이고, 답을 받은 뒤에도 남은 신호를 적용하지 않는다. 신호는 실행 다리의 줄에 남는다. 다른 교환(호출, 안전 계획, 안전화, 구독, 표시)은 지금과 같다.
2. **`Drive::advance`.** `sim.advance`를 보내기 전에 다리에 남은 신호를 기다리지 않고 꺼내(`SIGNALS_MAX`+1번까지) 들어온 차례로 적용한다.
   - 앞 기다림의 답이 `TimeReached`로 엔진에 간 뒤이므로, 그 순간은 앞 기다림의 끝(`to`)이다.
   - 신호가 기다림을 거두면(`waiting_until`이 그 시각이 아니면) 이 기다림은 보내지 않는다. 신호가 다음 교환을 주면 그것을 한다.
3. **`Drive::at_wait_start`(새 함수).** 기다림의 시작에 신호 하나를 적용한다. `pace_until`의 같은 몸을 옮겨 둘이 같이 쓴다(중복 없음).
4. `Driven::Effects`의 문서를 고쳤다.

### 계약 (`docs/interfaces/hbs_cli.md`)

- 「엔진 제어의 시작 … (FX-START)」 절의 「관찰(고치지 않음, FX-CREDIT 목표 4)」 항목을 「`sim.advance`를 보낸 뒤」 항목으로 바꿨다.
- 그 절 바로 아래에 하위 절 「기다림의 `sim.advance`가 걸린 동안 온 제어 신호 (FX-PAUSE, FX-CREDIT 목표 4)」를 두었다. 담은 것:
  - 규칙과 까닭
  - 적용하는 때
  - 잃지도 두 번 하지도 않음
  - 실제 속도
  - 고르지 않은 (가)
  - 내부 오류의 끝이 계약대로임
  - 시험
- 파일 끝에 붙이지 않았다(공통 규칙 3절).

### 변이 확인 (편집 도구로 넣고 되돌렸다)

| 변이 | `deferred::…` | `fx_pause` 둘 |
|---|---|---|
| 고치기 전 코드 | 돌리지 않았다(아래 M1이 그 `wait`의 동작이다) | 둘 다 실패(위 표) |
| M1: `wait`가 `sim.advance` 동안에도 신호를 적용 | 실패. `wait` 줄이 없고, 일시 정지와 정지가 0이다 | 일시 정지 시험만 실패했다. 정지 시험은 그 실행에서 통과했다(신호가 오는 순간은 PC가 정한다) |
| M2: 보내기 전의 적용을 뺌 | 실패. 둘째 `sim.advance`가 일지에 있다 | 둘 다 실패. 미룬 디버그 조작의 답이 오지 않아 `Elapsed`가 난다(60 s 뒤) |
| M3: `sim.advance`의 답을 받은 뒤 남은 신호를 답보다 먼저 적용 | 실패. 일시 정지와 정지가 0이다 | 돌리지 않았다 |

## 수용 기준별 근거

- **공통 4절 1.** 지시의 목표 1·2·3은 모두 고쳤다. 시험과 변이는 위 표에 있다. 건너뛰기는 수용 3의 "둘 중 하나 이상"에 따라 정지로 보았다.
- **공통 4절 2.** 걸린 D-* 판단은 없다. 주도 세션의 판단 1·2대로 계약 글을 고쳤다(위).
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 확인은 없다. 프로세스 시험은 응답, 알림, 종료 같은 사건으로 촉발한다. 단위 시험은 재생 상대가 쓴 준비 표시로 촉발한다.
- **공통 4절 4.** 핵심 gate PASS(아래).
- **수용 1.** `a_pause_among_waits_holds_the_run_where_the_simulator_is`. 실제 `hbs.exe engine`과 `hbs-sim.exe`, 재현 시험과 같은 사본 `fixtures/s8/multi_profile`, 같은 `tests/waits.hbt`, 같은 디버그 시작을 쓴다.
  - 일시 정지가 `Paused`로 선다. 마지막 틀은 `Hold`다.
  - [계속] 뒤 `Running`을 거쳐 둘째 일시 정지도 `Paused`로 선다.
  - 정지가 받아들여진다.
  - `run.finished`가 `complete`이고 종료 2다.
  - 기록에 꼬리가 있다.
  - 기록의 일시 정지 줄은 정확히 셋이다: 일시 정지 P1, 재개 P1, 일시 정지 P2. 정지 줄은 P2 하나다.
- **수용 2.** 위 시험과 `a_stop_among_waits_stops_the_run_where_the_simulator_is`가 끝 안전화의 확인 읽기를 본다. 엔진 구간은 [P,P], 쌍둥이 값의 `t`도 [P,P]다.
  - 정지 뒤에는 가상 시간이 가지 않는다. 호출, 안전화, 확인은 시간을 쓰지 않는다.
  - 그래서 그 값의 시각이 실행이 선 순간의 시뮬레이터 시각이다.
  - 단위 시험은 더 곧게 본다: 첫 기다림의 `wait` 줄이 [0, 1 ms], 일시 정지와 정지가 1 ms, 확인 읽기가 엔진과 값 모두 1 ms다.
- **수용 3.** `a_stop_among_waits_stops_the_run_where_the_simulator_is`(일시 정지 없는 디버그 정지)와 `deferred::…`(같은 `sim.advance` 아래에서 디버그 일시 정지와 `Signal::Stop`을 준다).
- **수용 4.** gate 출력에서 `fx_start::*` 여섯이 ok다(`a_pause_at_real_speed_lands_inside_a_long_wait`, `a_wait_paused_at_real_speed_is_waited_whole_after_it` 포함).
- **더 돌린 것(gate 밖).** `hbs_engine_client`의 `real::*` 넷과 `bench::reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close`가 이 판의 `hbs.exe`로 통과한다.
- **장비 안전.** 실제 시뮬레이터와 재생 상대만 썼다. 실장비, 포트, 바깥 네트워크는 열지 않았다.

## 설계 결정과 이유

- **미루는 신호는 모두다.** 사람의 정지, `run.stop`, 디버그 조작, 제어 상실, 콘솔·절전 신호가 다 미뤄진다.
  - 모두 기다림을 거둘 수 있다(일시 정지·정지, 안전화의 시작). 그러면 같은 길(거둔 기다림의 `TimeReached`)로 가거나, 답을 버리고 교환을 겹쳐 보낸다.
  - 늦음은 많아야 `sim.advance` 하나다. 그 답은 `sim_reply`가 한도를 짓는다. 시뮬레이션이라 장비가 없다.
  - 제어 상실·콘솔 신호도 이제 그만큼 늦게 적용된다. 동작이 바뀐 곳이다.
- **적용하는 자리는 "다음 기다림의 시작"이고, 그 밖은 지금의 자리다.**
  - `TimeReached`를 준 직후 늘 적용하는 길은 고르지 않았다. 그때 엔진은 이미 다음 끝 효과를 냈다. 그것이 기다림이면 `waiting_until`로 거둠을 알 수 있지만, `Person`(시뮬레이션에서 `waiting_until`이 `None`)은 거둠을 알 길이 없다.
  - 다음 교환이 호출 같은 기다림이 아닌 교환이면, 지금처럼 그 교환이 걸린 동안 적용한다. 엔진은 기다림만 거두므로(`hbs_engine.md` 4.1) 결과가 같다. 시뮬레이션의 호출은 가상 시간을 쓰지 않으므로 같은 순간이다.
  - 교환 사이(일시 정지 중, 코드 명령)도 지금처럼 `next_effect`가 받는다.
  - 엔진이 끝나면 적용하지 않는다. 남은 디버그 조작은 `RunBridge::finished`가 `debug_run_ended`로 답한다(지금과 같다).
- **실제 속도.** `pace_until`은 그대로다. 그 뒤 `advance`의 보내기 전 적용은 `pace_until`이 마지막으로 본 뒤에 온 신호만 받는다. 같은 순간(기다림의 시작)이다.
- **판단 2: 엔진이 호스트 입력을 거부한 끝은 계약대로다.**
  - `hbs_cli.md` 6.1절 표의 12번: `Engine` 실패면 실행을 멈추고 기록에 더 쓰지 않아 미완이다.
  - 6.2절: `Engine`은 4다.
  - 8.4절: `hbs: internal error: engine refused host input: {detail}` 줄과 그다음 미완 줄(`hbs: 기록이 미완이다: <실행 폴더>`, 영어 `Incomplete record`).
  - `hbs_record.md` 7절: 꼬리가 없으면 `complete` 거짓, 종료 4.
  - `hbs_wire.md`: `run.finished`의 `complete`는 기록이 온전하다는 값이다.
  - 다른 점은 없다. 이 꾸러미는 그 끝을 바꾸지 않았다.
- **결정적인 단위 시험을 더한 까닭.** 실제 시뮬레이터에서는 두 `sim.advance` 사이에 기록 줄 쓰기가 시간의 큰 몫을 쓴다. 남긴 사례 폴더에서 첫 일시 정지는 첫 `sim.advance`를 보내기 전에 왔다.
  - 그래서 프로세스 시험만으로는 "`wait` 안의 미룸"을 빼는 변이(M1)를 운으로만 잡는다.
  - 고치기 전 코드는 늘 잡는다. 그 구간에서 신호를 받는 곳이 `sim.advance` 안뿐이었기 때문이다.
  - `session::deferred`는 재생 상대가 첫 `sim.advance`의 답 앞에 준비 표시(`log` 줄)를 쓰고, 호스트의 `err`가 그 줄을 받는 순간 신호를 준다(`console::tests::flow`의 방식). 그래서 신호는 늘 그 `sim.advance`가 걸린 동안 온다.
- **단위 시험의 대본.** 손 대화록 `fixtures/s3/control/stop_safe_sim.script`와 `fixtures/s2/transcripts/a_pass.transcript`의 줄을 골라 번호, 호출 이름, 시각을 바꿔 짓는다.
  - `hbs_cli`의 Rust 글자에는 전송 필드 이름을 쓸 수 없기 때문이다(`wire-fields.txt`, `wire-keys.txt`).
  - 시험 대상 코드가 만든 바이트가 아니다.
  - 테스트 파일 `tests/waits.hbt`(`main.off`, `wait 1 ms` 둘, `expect`)는 시험 안에 손으로 썼다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1464 file(s) from 32 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 551 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋한 트리는 이 gate가 통과한 작업 트리 그대로다.
- 첫 gate는 `[gate] FAIL [clippy]`였다. 시험의 튜플 타입이 `type_complexity`에 걸렸다. 작은 구조체로 바꾼 뒤 다시 돌렸다.
- 로그는 `D:\hbstudio-wt\n2\target\fx-pause-gate.txt`(첫 회)와 `D:\hbstudio-wt\n2\target\fx-pause-gate2.txt`(통과)다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점.** 없다.
- **재현 시험.** `packages/FX-PAUSE/repro.rs`를 그대로 커밋하지 않았다.
  - 그 감독 이름이 `fx_credit::…`라 `fx_pause` 모듈에서는 감독기가 다른 시험을 찾는다.
  - 같은 배치(사본, `waits.hbt`, 디버그 시작, 일시 정지 → Paused → 정지 → 끝)를 `fx_pause::a_pause_among_waits_holds_the_run_where_the_simulator_is`에 옮기고 단언을 더했다.
  - 바뀐 것은 셋이다: 끝의 완결·종료·꼬리·시각 단언, [계속]과 둘째 일시 정지, 상태를 기다리는 한도(60 s).
- **시험하지 않은 것.**
  - 디버그 건너뛰기가 `sim.advance` 동안 오는 경우. 건너뛰기는 멈춘 실행에만 받아들여지고(`hbs_engine`의 `DebugPhase` 허용 규칙), 멈춘 실행은 이 꼴에서 기다림을 갖지 않는다. 미룸은 신호의 종류를 가리지 않으므로 같은 규칙이다.
  - 제어 상실·콘솔 신호가 `sim.advance` 동안 오는 경우(같은 코드 길).
- **동작이 바뀐 곳.**
  - `sim.advance` 동안 온 정지·제어 상실·안전화는 이제 그 기다림의 끝에서 적용된다. 앞에는 기다림의 시작에서, 그 `sim.advance`가 걸린 채로 다음 교환을 보냈다.
  - 공개 표면은 바뀌지 않았다.
  - 벤치 호스트(`bench/drive.rs`)는 건드리지 않았다.
- **fixture.** 새 fixture 폴더도, 바꾼 기존 fixture도 없다. `fixtures/README.md`는 고치지 않았다.
- **범위에만 들어온 것.** `run_bridge.rs`, `run_bridge/**`, `pace.rs`, `hbs_simhost`는 고치지 않았다(필요 없었다).
- **엔진 stderr의 경고.** `waits.hbt`(`repeat 1000000`)는 사전 점검 경고 `record-lines-exceeded`를 낸다. 재현 시험의 것을 그대로 두었고 실행은 돈다.
- **절차.**
  - 변이는 편집 도구로 넣고 되돌렸다.
  - 사례 폴더를 남기려고 시험 끝에 잠시 넣은 `panic!`도 편집 도구로 지웠다.
  - `git checkout`, `Copy-Item`, `Move-Item`으로 파일을 바꾸지 않았다.
  - 하위 에이전트를 띄우지 않았다.
- **소유자 확인 필요.** 없다.

## 의존성과 lock 변경

없다.

## 리드에게 요청

1. G 차선 시험(`hbstudio`의 `run::*`)은 이 꾸러미의 gate가 고르지 않았고, N 차선이라 짓지 않았다. 앱이 기다림 중에 일시 정지·정지하는 시험이 있으면 병합 전 전체 gate에서 함께 보아 주기 바란다. 그 시험들이 기다림 안 일시 정지의 순간(기다림의 시작인지 끝인지)을 단언한다면 이 변경으로 바뀐다.

REPORT FX-PAUSE 723b46a4010d4541046b124759b0287d386e8577 gate=PASS
