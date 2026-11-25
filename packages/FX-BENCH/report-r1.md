# FX-BENCH 보고
- rev: 16 | package: FX-BENCH | status: done
- branch: pkg/FX-BENCH | commit: 273ff7eb218c23c0c0922f3f6b18718e002957c6 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절). 고친 것 셋, 범위 밖이라 요청한 것 하나(D-26), 이의 없음.

| 지적 | 한 일 | 시험 | 잡는 변이(돌려서 확인) |
|---|---|---|---|
| D-26 (GEN-R-12, FX-ENG2 요청 2) | **요청(범위 밖).** 고치지 않았다. 판단대로 고치면 범위 밖 경로가 반드시 바뀐다(컴파일과 시험). 목록은 "리드에게 요청" 1 | - | - |
| D-2 (c) (FX-ENG2 요청 4) | **고침.** 벤치 호스트(`hbs_cli/src/bench/drive.rs`)가 대기 중에 받은 스트림 메시지를 `Input::Stream`으로 넘긴 뒤, 걸린 대기가 있으면 곧 `TimeReached { now }`(같은 지금)를 준다. 엔진은 그 순간까지 판정하고, 기다릴 것이 남으면 새 `WaitUntil`을 낸다(V5). 대화형 벤치 세션도 같은 구동 고리다 | `hbs_cli` `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`(실제 `hbs-driver-std.exe`, 루프백 재생 상대, 10분 창) | 그 줄만 끈 호스트: 실행이 대기 시각(10분 뒤)까지 기다려 감독기의 사례 한도 120 s에 끊겼다. 고친 뒤 0.7 s |
| 벤치 폴링 간격 (FX-ENG2 요청 5) | **고침.** 가상 시계가 아닌 실행(벤치, 연습)에서 폴링 줄(창의 줄, 감시, `wait until`, 창 안 `let`)의 다음 표본 순간을 "앞 표본을 물은 순간 + (p − p/4)", 늦어도 줄의 끝으로 잡는다. 간격 규칙(앞 표본에서 p보다 늦지 않게)은 그대로이고 허용 폭은 없다. 시뮬레이션(가상 시계)은 시간표 그대로다 | `hbs_engine` `stage_three::fx_bench::a_host_late_within_the_lead_lets_an_always_pass`, `a_host_later_than_the_lead_leaves_a_gap`, `a_host_on_time_samples_three_quarters_of_a_period_apart`. 바꾼 기대: `stage_three::fx_eng2::a_rehearsal_window_passes_an_always_and_fails_an_expect` | 앞당김을 끈 엔진(모든 줄이 시간표)에서 넷 다 실패했다: 25 ms 늦는 호스트의 `always`가 판정 불가(관측 공백, 간격 125 ms), 30 ms 늦음의 간격이 130 ms(기대 105), 늦음 없음의 간격이 100 ms(기대 75) |
| FX-DOC1의 16.7 (`SymbolTaken`의 글) | **고침.** 모호한 단위의 글(`hbs_catalog/src/forms.rs`)을 사실대로 바꿨다: en "Unit {symbol} is ambiguous: it is declared more than once (packs {packs}), so no declaration of it was taken" / ko "단위 `{symbol}`는 모호하다: 팩 {packs}에서 두 번 이상 선언되어 어느 선언도 받지 않았다". `Registry::ambiguous_unit`의 주석과 계약 16.7도 고쳤다 | `hbs_catalog` `build::a_symbol_declared_twice_with_one_meaning_is_ambiguous_in_true_words`(한 팩의 두 타입 파일이 뜻이 같은 `kPa`를 선언) | 옛 글("서로 다른 뜻으로 선언했다")이면 글 비교에서 실패한다 |

**바꾼 기존 시험과 fixture.**
- `hbs_engine` `tests/stage_three/fx_eng2.rs`: 연습 창의 표본 수를 3/4에서 4/5로 바꿨다. 앞당김으로 0, 75, 150, 225가 창 안이고 300은 끝에 걸친다. 손으로 다시 셌고 주석에 적었다.
- `hbs_cli` `tests/bench_run/mod.rs`: `Case`와 그 메서드를 `pub(crate)`로 열어 `fx_bench`가 쓴다. 동작은 바뀌지 않는다.
- `hbs_cli` `tests/hbs_cli.rs`: `mod fx_bench;`를 `mod fx_cli;` 바로 뒤에 두었다. rustfmt가 한 덩어리 안의 `mod`를 글자 차례로 바꾸므로(`fx_bench` < `fx_cli`) 빈 줄로 덩어리를 갈랐다.
- 시뮬레이션(점 시각)의 기준 기록과 루트 `fixtures/`는 바꾸지 않았다. 바이트 그대로다.

## 수용 기준별 근거

- **공통 4절 1.** 위 표다.
  - 고친 셋의 시험은 핵심 gate의 선택에서 돈다: hbs_catalog, hbs_cli, hbs_engine, hbs_simhost, hbs_engine_client, hbs_bench.
  - 변이는 돌려서 확인했고 되돌렸다.
  - D-26은 요청이다.
- **공통 4절 2.** 계약 문서를 같은 커밋에서 고쳤다. 파일 끝이 아니라 다루는 절 곁이다.
  - `hbs_engine.md`: 5.3(시간표는 가상 시계의 것), 5.3.1(부재 통과, 줄이 모두 결정되면), 새 하위 절 5.3.2 「폴링 표본의 앞당김」, 16.3(벤치에서도 창이 사건의 순간에 끝난다).
  - `hbs_cli.md`: 「벤치 실행과 단독 명령」 아래 새 하위 절 「벤치 호스트의 대기와 스트림 메시지」.
  - `hbs_catalog.md`: 16.7의 `SymbolTaken` 문단.
- **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다. 벤치 호스트 시험은 루프백 재생 상대만 연다.
- **공통 4절 4.** 핵심 gate PASS(아래).
- **지시의 수용 기준 1, 2(D-26).** 충족하지 못했다. D-26을 요청했다.
  - 1: 같은 이름의 보통 그룹이 무장을 막지 않고, 다른 이름에 `protects`를 단 그룹이 보호로 다뤄진다.
  - 2: std `supply`의 무장 결과가 바뀌기 전과 같다.
- **지시의 수용 기준 3(재생하는 벤치 호스트).**
  - 사건이 줄을 정한 순간 창이 끝난다: `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`.
  - 여유 안의 늦음은 `always` 통과를 막지 않는다: `stage_three::fx_bench::a_host_late_within_the_lead_lets_an_always_pass`(경계값 25 ms).
  - 여유를 넘는 늦음은 관측 공백이다: `stage_three::fx_bench::a_host_later_than_the_lead_leaves_a_gap`(30 ms, 간격 105 ms).
  - 실제 드라이버와 루프백으로는 늦음을 정할 수 없다. 그래서 늦음 시험은 FX-ENG2가 쓴 재생하는 호스트를 쓴다. 엔진 시계와 무장을 가진 연습 세션이고, 대기의 답 시각을 정확히 정한다.

## 설계 결정과 이유

- **앞당김의 기준은 앞 표본을 물은 순간이다.** 다음 대기를 "물은 순간 + (p − p/4)"로 잡는다. 그러면 두 표본의 거리는 정확히 (p − p/4)에 그 대기의 늦음을 더한 것이다. 늦음이 쌓이지 않고, 여유가 대기마다 같다.
- **가상 시계에서는 앞당기지 않는다.**
  - 시뮬레이션 호스트는 `sim.advance { to_ns: at }`로 시각에 정확히 닿는다. 흡수할 늦음이 없다.
  - 앞당기면 표본만 늘고, 점 시각의 기준 기록이 모두 바뀐다. 그 기록을 읽는 시험은 범위 밖 크레이트에도 있다.
  - 그래서 `Cadence::{Timetable, Ahead}`를 두고 `cx.simulated()`로 고른다(무장하지 않는 실행이 가상 시계다). 연습은 엔진 시계라 `Ahead`다.
- **비율은 1/4이다.**
  - 주기 100 ms(std의 레벨 주기)에서 여유는 25 ms다. Windows 기본 타이머 틱(약 15.6 ms)과 같은 순간의 다른 줄 읽기를 덮는다.
  - 대가로 늦음이 없으면 0.75p마다 묻는다. 벤치 읽기가 약 33% 는다.
  - 상수는 크레이트 안의 `judge::POLL_LEAD_DIVISOR`다. `hbs_engine/src/lib.rs`는 범위 밖이라 공개하지 않았다. 첫 gate가 paths에서 이것을 잡아 되돌렸다.
- **최소 읽기 간격의 선언은 없다.**
  - 타입 파일은 `poll_period`만 선언한다.
  - 기술 파일의 `command_interval`은 한 연결의 모든 명령 사이 간격이다. 드라이버가 스스로 지키고 엔진에 오지 않는다. 한 줄의 표본 간격도 아니다.
  - 그래서 판단 5의 "그런 선언이 없으면 비율만 쓴다"를 따랐다. 쓰지 않는 하한 경로는 만들지 않았다.
- **D-2 (c)의 자리.** 스트림 메시지를 넘긴 바로 그 자리에서, `self.wait.take()`가 값을 줄 때만 `TimeReached`를 준다. 구동 고리는 사건을 기다리기 전에 효과 대기열을 모두 비운다. 그래서 메시지가 올 때 `self.wait`는 엔진의 걸린 대기와 같다.
- **D-26을 하지 않은 까닭.** 판단은 "`DeviceType`에 필드, std `supply` 판 올림"이다. 이대로 하면 두 가지가 반드시 바뀐다.
  - (가) `hbs_wire`가 `cat::DeviceType`을 구조체 글자로 짓는다. 필드를 더하면 `hbs_wire`가 컴파일되지 않고, 그래서 `hbs_cli`도 컴파일되지 않는다. FX-ENG2 보고의 "구조체 글자는 모두 `hbs_catalog` 안"은 사실이 아니었다.
  - (나) `supply.type.toml`의 바이트가 바뀐다. 그 다이제스트와 거기서 나온 다이제스트를 범위 밖 파일들이 지닌다.
  - 엔진만 바꾸면 std의 보호가 무장에서 빠진다. 안전 퇴행이다.
  - 레지스트리 옆 표 같은 우회는 판단(모델 `DeviceType`의 그룹)과 달라서 짓지 않았다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1640 file(s) from 39 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 570 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate를 돌린 작업 트리는 커밋 273ff7eb와 같은 상태다. 그대로 커밋했고, 작업 트리는 깨끗하다.
- 전체 로그: `D:\hbstudio-wt\n3\target\fxbench-gate2.log`.

## 계약과 다른 점, 남은 것

1. **D-26 전부가 남았다.** 지시의 수용 기준 1·2다. "리드에게 요청" 1을 본다.
2. **벤치에서 사건 `expect`는 통과하지 못한다.**
   - D-2 (c) 시험에서 알람이 창 안 `expect`의 줄을 정했지만, 판정은 판정 불가(가장자리에 걸침)였다.
   - 까닭은 `hbs_engine.md` 16.4의 E3와 이름 붙은 예외다. 벤치에서 항목 증거의 이른 쪽은 장벽의 끝이고, 그 시각은 동작을 보내기 전이다. 그래서 지연 없는 창에서는 항목이 언제나 `js`에 걸친다.
   - 결과: 공통 계수기가 검증되지 않은 벤치에서는 사건 `expect`가 통과할 수 없다.
   - 이 꾸러미의 일이 아니라 고치지 않았다. 시험은 그 판정을 그대로 적고, 까닭을 주석에 남겼다.
3. **계획 쪽 진단에도 같은 틀린 글이 있다.** `hbs_plan/src/message.rs`의 "declare it with different meanings" / "서로 다른 뜻으로 선언했다"다. 범위 밖이다("리드에게 요청" 2).
4. **늦음 시험의 자리.** 늦음 시험은 범위 안의 `hbs_engine/tests/stage_three/fx_bench.rs`에 있다. 지시가 정한 `hbs_cli/tests/fx_bench/`에는 벤치 호스트(D-2 (c)) 시험만 있다.
5. **워치독 되읽기도 이름에 기댄다.** `arming.rs`는 워치독 상태를 필드 이름 `state`와 낱말 `armed`로 본다. D-26과 같은 종류(이름에서 뜻을 읽음)지만, 판단에 없어 바꾸지 않았다.
6. **절차 사고를 바로잡았다.**
   - PowerShell `[IO.File]`에 상대 경로를 주어 `D:\hbstudio\crates\hbs_engine\src\walk.rs`를 한 번 고쳤다. 프로세스의 현재 폴더가 `D:\hbstudio`였다.
   - 곧 알아채고 그 파일 하나만 `git checkout --`으로 되돌렸다. 대화 시작 때 main은 깨끗했고, diff는 내 네 줄뿐이었다.
   - 그 뒤 `git status`가 비어 있음을 두 번 확인했다. 커밋, stash, 다른 파일 변경은 없다.
   - 그 뒤로는 절대 경로와 worktree 안의 셸만 썼다.
7. **소유자 확인 필요.** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 바꾸지 않았다.

## 리드에게 요청

1. **D-26에 필요한 범위.** 기점 1903d2fb에서 grep으로 확인했다.
   - **컴파일:** `crates/hbs_wire/src/knowledge/static_input/device.rs` 389행의 `Device::restore`가 `cat::DeviceType`을 구조체 글자로 짓는다. `protects`를 지식 정적 입력에 실을지(형식 변경), 버릴지도 정해야 한다.
   - **`supply` 파일 다이제스트(`7bab472f…`)를 지닌 범위 밖 파일:**
     - `crates/hbs_wire/tests/stage_two_transcripts/data.rs`의 `TYPE_FILES_ECU_A`, `TYPE_FILES_RIG_A`
     - `crates/hbstudio/tests/run/stop.run.jsonl`
   - **거기서 나온 타입 묶음 다이제스트를 지닌 범위 밖 파일:**
     - `bf010071…`: `crates/hbs_cli/src/session.rs`의 단위 시험 `PAIR_MANIFEST`, 같은 `data.rs`, `docs/interfaces/hbs_wire.md`
     - `1f711e6b…`: 같은 `data.rs`, `hbs_wire.md`, `docs/interfaces/demo-pack.md`
   - **레지스트리 내용 다이제스트를 지닌 범위 밖 파일:** `crates/hbs_record/src/fixtures/stage3.rs`(`3ae433b5…`).
   - **범위 안이지만 함께 손으로 다시 계산할 것:**
     - `fixtures/s2/runs/*.run.jsonl`(머리의 타입 `in`, `registry`, `input_digest`), `fixtures/s2/demo/runs`, `fixtures/s3/demo/runs`, `fixtures/s3/runs`
     - `fixtures/s2/digests/{registry,runs,std}.txt`, `fixtures/s2/demo/transcripts/demo_fan.transcript`, `fixtures/s7/csv/std.digests`
     - `hbs_catalog/src/fixtures/std_pack.rs`, `hbs_files/src/product.rs`, `hbs_files/tests/product_check`
     - `hbs_cli/tests/bench_run/interactive*`의 `0.5.0`, `hbs_files.md`, `hbs_catalog.md`
   - **다이제스트 계산법:** 팩 다이제스트는 `hbs_files.md` 20절대로 Git Bash `sha256sum`으로 손 계산된다. 지금 값 `1fd7237f…`을 그 방법으로 재현했다.
   - **이미 범위 안인 코드 자리:**
     - 엔진: `arming.rs` 164~166행, `guard.rs` 752~755행, `session.rs` 634행의 `has_group(…, "watchdog")`
     - 벤치 호스트: `execute.rs` 786행, `observation.rs` 562~566행
     - `observation::opened`에는 `interactive.rs`에서 레지스트리를 넘겨야 한다.
2. **`hbs_plan/src/message.rs` 180·183행의 모호한 단위 글.** 카탈로그와 같은 사실의 글로 바꿀 꾸러미가 필요하다. `hbs_plan/tests/scenarios/binding/fx_gen/mod.rs` 622행의 시험 주석도 같다.
3. **"남은 것" 2의 판단.** 벤치에서 사건 `expect`가 늘 가장자리에 걸치는 것을 이름 붙은 한계 2로 둘지, 장벽 끝 대신 동작을 보낸 순간을 증거의 이른 쪽으로 쓸지 정해 주기를 바란다.

REPORT FX-BENCH 273ff7eb218c23c0c0922f3f6b18718e002957c6 gate=PASS
