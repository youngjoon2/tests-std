# FX-SAFE2 보고
- rev: 16 | package: FX-SAFE2 | status: done
- branch: pkg/FX-SAFE2 | commit: a2848a1e528679c424c5f563f3490ca850f78424 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FX-DOC2의 「계약과 다른 점」 2(판정 「FX-DOC2의 요청에 대한 판정」 3) 고침.**
  - 시험: `hbstudio` `fx_safe::status_bar::without_a_connection_the_status_bar_makes_the_ledgers_channels_safe`, `fx_safe::status_bar::without_channels_there_is_no_button_and_while_a_recovery_waits_it_is_off`, `hbs_shell` `shell::tests::the_safety_button_offered_without_a_connection_is_drawn_and_asks`.
  - 고치기 전 코드(base `b29ffa50`)에서 `hbstudio`의 두 시험이 실패했다. 첫째는 `status_bar.rs:73`의 `no button at start`, 둘째는 `status_bar.rs:169`(패널의 읽기가 채널을 찾은 뒤 단추가 없음)다.

바꾼 것:

- **셸(`hbs_shell`).** 새 공개 함수 `Shell::set_safety_offered(bool, window, cx)`를 더했다. 연결된 세대가 없어도(`set_connected_bench(None)`) 상태 표시줄의 고정 첫 단추 [안전 상태로]를 그릴지다.
  - 그리는 조건은 `safety_drawn()`(연결된 세대가 있거나 offered)이다.
  - 단추는 같은 것이다. 모양과 이유는 `set_safety_unavailable`의 것이고 누르면 `MakeSafe`다.
  - 연결로 치지 않는다. 그래서 창 닫기는 벤치 물음을 띄우지 않는다.
  - 단추를 더 그리지 않게 되면 그 단추에 있던 포커스는 상태 표시줄 영역으로 간다(46.4, 키트 `restore_hidden_focus`).
  - `set_connected_bench`와 그 닫기 흐름은 바꾸지 않았다.
- **조립(`hbstudio`).** `sync_bench_chrome`은 Station이 바뀔 때마다, 그리고 창이 열릴 때 불린다. 거기서 `set_safety_offered(!bench.ledger_channels().is_empty(), …)`를 준다.
  - 이유는 전처럼 `safety_request_unavailable_in`이다. 벤치 패널의 [안전 상태로](`BenchAction::unavailable`)와 Ctrl+Shift+F12(`make_safe`)도 이 함수의 답을 쓴다.
  - 누르기는 FX-SAFE의 `make_safe`를 그대로 탄다. 연결이 없고 `recovery_available()`이면 `make_ledger_safe(None)`, 곧 `bench.recover`다.
  - 새 안전 길이나 우회로는 없다.
- **계약.**
  - `hbs_shell.md` 「4단계 안전 제어」의 `set_connected_bench` 항목 바로 뒤에 「연결 없이 그리는 안전 단추」 항목을 더했다.
  - `hbstudio.md` 「연결 없이 안전 상태로」의 「누르기」 항목 뒤에 「상태 표시줄의 [안전 상태로]」 항목을 더했다.
  - 둘 다 파일 끝이 아니라 다루는 절 안이다.

## 수용 기준별 근거

- **1. 채널이 남은 PC 상태로 시작하면 연결 없이 단추가 있고, 누르면 손 대화록과 같은 `bench.recover`다.** 시험은 `without_a_connection_the_status_bar_makes_the_ledgers_channels_safe`이다. 한도 있는 감독기 아래 재생 상대 `hbs-peer.exe`와 `fixtures/s9/safe/recover.transcript`, 임시 폴더의 기록부 `energize.json`을 쓴다. 보는 것:
  - 시작 직후 물음이 떠 있는 동안 연결은 `None`이고 `window_close_target()`도 `None`이다. 기록부는 `desk3 1`, `desk3 2`이고 `shell-safe-first`가 그려져 있다.
  - 프로젝트를 연 뒤에도 그려져 있고 켜져 있다. `쓸 수 없음(연결 안 됨)`과 `쓸 수 없음(엔진 응답 대기)`의 모양이 없다.
  - 그 단추를 누르면(`simulate_click`) 답이 `Answered`다. 물은 채널은 `desk3`의 1·2이고 벤치 파일은 `benches/desk3.bench.toml`이다.
  - 결과 알림은 FX-SAFE와 같은 글이다. 연결과 관찰은 그대로 없다.
  - 재생 상대의 수신 일지가 손 대화록과 같다(`check_journal`).
- **2. 채널도 연결도 없으면 단추가 없고, 복구 요청이 걸린 동안에는 같은 이유로 꺼진다.** 시험은 `without_channels_there_is_no_button_and_while_a_recovery_waits_it_is_off`이다. 손 장벽 `BenchBarrier`(`attach_bench`)를 쓰고 프로세스는 없다. 보는 것:
  - 빈 기록부로 시작하면 단추가 없고, 프로젝트를 연 뒤에도 없다.
  - 패널의 [통전 기록부 다시 읽기]가 채널을 찾으면 단추가 켜져 그려진다.
  - 누르면 `BenchCall::Recover` 하나가 가고 `pending == Recover`다.
  - 같은 판단의 확인: `recovery_unavailable(None)`의 한국어가 `엔진 응답 대기`이고, 벤치 패널의 `BenchAction::MakeSafe.unavailable`도 `엔진 응답 대기`다. 상태 표시줄 단추는 `bench-safe-unavailable:쓸 수 없음(엔진 응답 대기)`로 그려진다.
  - 그 단추를 다시 누르거나 Ctrl+Shift+F12를 누르면 알림 `안전 상태로 · 쓸 수 없음(엔진 응답 대기)`가 두 번 나오고, 둘째 복구는 가지 않는다.
  - 기록부 파일을 지우고 장벽이 두 채널을 확인·정산한 답을 주면, 답 뒤의 다시 읽기가 빈 기록부이고 단추가 사라진다.
- **셸.** 시험은 `the_safety_button_offered_without_a_connection_is_drawn_and_asks`이다. 보는 것:
  - offered이면 연결 없이 고정 첫 단추가 상태 표시줄 스크롤 영역 왼쪽에 그려진다.
  - 누르면 `MakeSafe`이고, 이유가 있어 꺼진 모양일 때도 `MakeSafe`다.
  - 창 닫기 요청은 층 없이 끝난다(벤치 물음 없음).
  - offered를 거두면 단추가 없고 포커스가 상태 표시줄 영역으로 간다.
  - 연결된 세대가 있으면 offered를 거두어도 단추와 포커스가 남는다.
- **변이로 확인한 것**(편집 도구로 바꿨다가 되돌림):
  - 셸 `safety_drawn()`을 `connected_bench.is_some()`만으로: 셸 시험이 `shell_tests.rs:679`에서 실패한다.
  - 셸 포커스 되돌림을 끔: `shell_tests.rs:705`에서 실패한다.
  - 셸 offered가 `connected_bench`를 세움: 창 닫기에 벤치 물음 층이 생겨 `shell_tests.rs:701`에서 실패한다.
  - 조립 offered를 `recovery_available()`로: 기다리는 동안 단추가 사라져 `status_bar.rs:197`에서 실패한다.
  - 조립 `set_safety_offered` 없음(고치기 전 코드): `status_bar.rs:73`과 `:169`에서 실패한다.
- **3. 새 화면 라벨과 새 상태 낱말은 없다.** 단추 글은 기존 `Make safe` / `안전 상태로`이고, 이유 글은 기존 `safety_request_unavailable_in`의 것이다.
- **4. 핵심 gate PASS**(아래).

## 설계 결정과 이유

- **새 셸 입력을 두고 `set_connected_bench`는 쓰지 않는다.** `connected_bench`는 단추만이 아니라 창 닫기의 「벤치를 안전 상태로 만들고 닫을까요?」 물음과 `BenchCloseRequest`의 세대도 정한다. 가짜 세대를 주면 연결 없는 창 닫기가 벤치 닫기를 묻게 된다. 그래서 더하기만 하는 공개 함수 `set_safety_offered`를 두었다(공통 규칙 3절).
- **그리는 조건은 「마지막 읽기에 채널이 있음」이다.** 지시 목표 1과 ux 2.2의 행(「연결이 없어도 통전 기록부의 마지막 읽기에 채널이 있으면, 상태 표시줄의 단추…」)을 따랐다.
  - `recovery_available()`로 하면 복구가 기다리는 동안 단추가 사라진다. 그러면 목표 2의 「같은 이유로 꺼진다」를 보일 수 없다(위 변이).
  - 읽기 전과 읽지 못한 읽기는 `ledger_channels()`가 비어서 그리지 않는다(목표 3). 읽지 못하면 시작 알림이 `통전 기록부 · 쓸 수 없음(<이유>)`로 이미 말한다.
- **켜짐·이유는 새로 짓지 않는다.** 셸에 주는 이유는 전처럼 `safety_request_unavailable_in` 하나다. 이 함수는 벤치 패널 단추(`BenchAction::unavailable`)와 Ctrl+Shift+F12의 알림이 쓰는 함수다. 연결이 없을 때는 `recovery_available()`(곧 `recovery_unavailable(None)`)과 복구 대기를 본다.
  - 연결이 없고 채널이 있는 상태에서 이 함수가 내는 값은 `None`이나 `엔진 응답 대기`뿐이다. 이것은 `recovery_unavailable(None)`이 내는 값과 같다.
  - 두 함수를 한 판단으로 합치는 일(`hbs_station`)은 범위 밖이다. 시험이 그 셋이 같은 글임을 본다.
- **포커스.** offered를 거두어 단추가 그려지지 않게 되면, 그 단추에 있던 포커스를 상태 표시줄 영역으로 옮긴다. 이유는 셸의 규칙 「더 이상 그리지 않는 보기에 포커스를 남기지 않는다」(46.4)다. 마우스로 누르면 단추가 포커스를 받는다. 그래서 답 뒤에 기록부가 비면 이 경우가 실제로 생긴다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-SAFE2\scope.txt base=b29ffa506bf89acb8d33c8ab10d9a95b2121c6b0; 8 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 8 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 801 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1357 include_str!/include_bytes! call(s) in 42 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3113 files (3101 text, 12 binary and not read, 0 unreadable); 14 banned terms; 135 wire field names and 287 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 821 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1566 file(s) from 49 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 404 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **설정 창의 [안전 상태로]는 바꾸지 않았다.** 설정 창(`hbs_view_settings`)은 그 단추를 벤치 상태 글이 있을 때만 그린다. 그 글은 연결, 확인하지 못한 지난 연결, 낡음, 바뀐 선택, 복구 대기가 있을 때다(`publish_bench_status`). 그래서 연결 없이 기록부에만 채널이 있으면 설정 창에는 단추가 없고, 길은 Ctrl+Shift+F12다. 지시는 상태 표시줄만 적었고 `hbs_view_settings`는 범위 밖이다.
- **`set_connected_bench(None)`의 포커스.** 연결이 끝나 단추가 사라질 때 그 단추에 있던 포커스를 옮기지 않는 것은 그대로다(기존 동작). 이번에 옮기는 것은 offered를 거둘 때뿐이다.
- **소유자 확인 필요:** 연결 없이 켜진 상태 표시줄 [안전 상태로]의 모양과, 복구 대기 중 꺼진 모양·툴팁. 판정 「FX-SAFE의 요청에 대한 판정」의 소유자 확인 항목과 같다.
- **실장비 미검증:** 연결 없는 안전 도달은 재생 상대와 손 장벽뿐이다. 실제 엔진의 길은 `hbs_cli`의 `bench_run::interactive::recovery`가 본다.
- 새 fixture 폴더는 없다. `fixtures/README.md`는 고치지 않았다.
- 절차: 파일은 편집 도구(Edit/Write)로만 고쳤다. 변이 확인도 편집 도구로 바꾸고 되돌렸다. cargo와 fmt는 `tools\cargo.ps1`로만 돌렸다. 시험은 `target\testkit` 아래 임시 폴더만 쓴다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **설정 창의 단추.** 설정 창의 [안전 상태로]도 연결 없이 기록부에 채널이 있을 때 그릴지 판정을 바란다. 그리려면 `hbs_view_settings`(단추를 그리는 조건)가 범위에 들어야 한다. 위 「남은 것」 1이다.
2. **설명서.** FX-DOC2가 설명서에 상태 표시줄 단추를 「(보일 때)」로 적었다. 이제 연결 없이 기록부에 채널이 있으면 보인다. 문서 2차에서 맞출 일이다(`docs/manual/README.md`는 범위 밖).
3. **읽지 못한 기록부.** 기록부를 읽지 못했을 때는 단추를 그리지 않는다. 이것은 목표 3과 ux 2.2를 「채널이 있을 때만」으로 읽은 것이다. 읽지 못한 동안에도 꺼진 단추(`쓸 수 없음(통전 기록부를 읽지 못함: <글>)`)를 보이기를 원하면 판정을 바란다.

REPORT FX-SAFE2 a2848a1e528679c424c5f563f3490ca850f78424 gate=PASS
