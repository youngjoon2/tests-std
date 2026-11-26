# FX-SAFE3 보고
- rev: 16 | package: FX-SAFE3 | status: done
- branch: pkg/FX-SAFE3 | commit: e96dcd7509b40d000fd27afbab7c993046e7bba1 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지시의 문제마다 한 일:

- **문제 1 설정 창의 [안전 상태로] 고침.**
  - 시험: `hbstudio` `fx_safe::settings::the_settings_window_makes_the_ledgers_channels_safe_as_the_status_bar_does`, `fx_safe::settings::an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`, `hbs_view_settings` `settings::safety::the_safety_button_is_drawn_by_the_status_bars_condition_and_asks`.
  - 변이: 조립에서 설정 창의 조건을 닫기 대상만으로 줄였다(고치기 전의 조건, 곧 설정 창이 벤치 상태 글이 있을 때만 그림을 되살린 것). 그러면 `hbstudio`의 두 시험이 `settings.rs:92`와 `:215`에서 `[true, false]`로 실패했다. 상태 표시줄에는 단추가 있고 설정 창에는 없다.
- **문제 2 읽지 못한 통전 기록부 고침.**
  - 시험: `hbstudio` `fx_safe::settings::an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`, `hbs_station` `bench::recovery::an_unread_ledger_offers_make_safe_off_with_the_ledgers_reason`.
  - 고치기 전 동작을 되살린 변이 셋에서 실패했다.
    - `safety_offered`가 `Failed`에 거짓이면(고치기 전의 `!ledger_channels().is_empty()`와 같다) `settings.rs:215`(`[false, false]`)와 `recovery.rs:230`에서 실패했다.
    - 이유의 실패 갈래를 빼면(고치기 전의 `safety_request_unavailable_in`) `recovery.rs:231`(`Disconnected`)과 `settings.rs:216`에서 실패했다.
    - 알림의 이유를 고치기 전의 함수로 되돌리면 `settings.rs:225`에서 실패했다. 그때 알림은 `안전 상태로 · 쓸 수 없음(연결 안 됨) · …`였다.

바꾼 것:

- **Station(`hbs_station/src/recovery.rs`).** 공개 함수 둘을 더했다(넓히기만).
  - `BenchSnapshot::safety_offered() -> bool`: 연결이 없어도 두 창이 그 단추를 그릴지다.
    - 마지막 읽기에 채널이 있거나, 기록부를 읽지 못했을 때(`LedgerReading::Failed`) 참이다.
    - 읽기 전과 채널 없는 읽기는 거짓이다.
  - `BenchSnapshot::make_safe_unavailable() -> Option<LocalizedText>`: 두 창의 단추와 Ctrl+Shift+F12가 지금 보내지 못하는 까닭이다.
    - `safety_request_unavailable_in`의 까닭을 그대로 쓴다.
    - 예외는 하나다. 살아 있는 연결이 없고 복구가 답을 기다리지 않는 동안 기록부를 읽지 못했으면, `recovery_unavailable`의 그 갈래(`Blocked::Failed`의 글, `통전 기록부를 읽지 못함: <글>`)다.
  - `safety_request_unavailable_in`(`bench.rs`, 범위 밖)은 바꾸지 않았다.
- **설정 창(`hbs_view_settings/src/view.rs`).** 새 공개 함수 `SettingsView::set_safety_drawn(bool, window, cx)`를 더했다.
  - 단추는 이 값이 참일 때 그린다.
  - 벤치 상태 글(`set_bench_status`)과는 따로다. 글만, 단추만, 둘 다 그릴 수 있다.
  - 모양과 이유는 전처럼 `set_safety_unavailable`이고, 누르면 `SettingsViewEvent::MakeSafe`다.
  - 단추가 사라질 때 그 단추에 있던 포커스는 검색 칸으로 간다(49.15의 12).
- **조립(`hbstudio`).**
  - `sync_bench_chrome`
    - 두 창의 이유는 `make_safe_unavailable`(창의 언어)이다.
    - 셸의 `set_safety_offered`는 `safety_offered()`다.
  - 새 `sync_settings_safety`(`assembly_bench.rs`)
    - 설정 창에 `닫기 대상 있음 || safety_offered()`를 준다. 닫기 대상은 셸의 `set_connected_bench`에 준 것이다.
    - 곧 셸의 그리는 규칙(연결된 세대 또는 offered)을, 셸에 준 두 입력으로 그대로 센다.
    - `sync_bench_chrome`과 `publish_bench_status`의 끝에서 부른다.
  - `make_safe` 알림의 이유는 `make_safe_unavailable`이다. 그래서 기록부를 읽지 못했을 때 누르면 알림이 `안전 상태로 · 쓸 수 없음(통전 기록부를 읽지 못함: <글>) · 요청을 보내지 않음: 장비를 직접 확인하세요`다.
  - 셸(`hbs_shell`)의 코드는 바꾸지 않았다. 셸은 이미 offered이고 이유가 있으면 꺼진 채 그린다.
- **계약.** 모두 다루는 절 안에 두었고 파일 끝에 붙이지 않았다.
  - `hbs_station.md`: 「FX-SAFE · 연결 없이 안전 상태로」의 「안전 상태로의 가용성」 뒤에 「두 창의 [안전 상태로](꾸러미 FX-SAFE3)」를 더했다.
  - `hbs_view_settings.md`: 49.10 「호출자(조립)의 의무」에 「안전 단추를 그릴지」를 더했다.
  - `hbs_shell.md`: 「4단계 안전 제어」의 「연결 없이 그리는 안전 단추」 문장을 고쳤다. 등록자가 참을 주는 때에 읽지 못한 기록부를 더했고, 설정 창도 그 규칙으로 그린다고 적었다.
  - `hbstudio.md`
    - 「보낼 수 없는 안전 상태로」의 이유 문장을 고쳤다.
    - FX-SAFE2 항목의 낡은 두 문장(읽지 못한 읽기, 설정 창)을 고쳤다.
    - 그 바로 뒤에 새 항목 「설정 창의 [안전 상태로]와 읽지 못한 기록부(꾸러미 FX-SAFE3)」를 더했다.
- **시험 도우미.**
  - `tests/fx_safe/status_bar.rs`의 `cleared()`를 `pub(super)`로 했다. 새 모듈 `tests/fx_safe/settings.rs`가 같이 쓴다.
  - `tests/fx_safe/mod.rs`에 `mod settings;`와 목록 줄을 더했다.
  - `hbs_view_settings`의 `tests/settings/mod.rs`에 `mod safety;`와 목록 줄을 더했다.

## 수용 기준별 근거

- **1. 채널만 남은 기록부로 시작해 설정 창을 열면 켜진 [안전 상태로]가 있고, 누르면 상태 표시줄의 것과 같은 `bench.recover`가 간다(손 대화록).**
  - 시험은 `the_settings_window_makes_the_ledgers_channels_safe_as_the_status_bar_does`다.
  - 쓰는 것: 한도 있는 감독기 아래의 재생 상대 `hbs-peer.exe`, `fixtures/s9/safe/recover.transcript`, 임시 폴더의 `energize.json`.
  - 시작 상태에는 연결도, 닫기 대상도, 낡음·바뀐 선택·걸린 요청도 없다. 곧 고치기 전에 설정 창이 단추를 그리던 상태 글이 없다.
  - `ctrl-,`로 연 설정 창과 상태 표시줄 두 곳에 단추가 있다. 두 창 모두 `쓸 수 없음(연결 안 됨)`이나 `쓸 수 없음(엔진 응답 대기)`의 모양이 없다.
  - 설정 창의 단추를 누르면(`simulate_click`):
    - 답이 `Answered`다.
    - 물은 채널은 `desk3`의 1·2이고, 벤치 파일은 `benches/desk3.bench.toml`이다.
    - 결과 알림은 상태 표시줄의 것과 같은 글이다.
  - 재생 상대의 수신 일지가 손 대화록과 같다(`check_journal`). 곧 FX-SAFE2의 `without_a_connection_the_status_bar_makes_the_ledgers_channels_safe`와 같은 요청이다.
- **2. 읽지 못하는 기록부(임시 폴더의 깨진 파일)면 두 창의 [안전 상태로]가 `쓸 수 없음(<이유>)`로 꺼져 있고, 누르면 알림이 그 이유를 말하며 요청이 가지 않는다.**
  - 시험은 `an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`다. 손 장벽 `BenchBarrier`를 쓰고 프로세스는 없다.
  - 깨진 파일은 손으로 쓴 잘린 바이트 `{"store_revision":1,"intentions":[`다.
  - 기대하는 이유는 시험이 따로 짓는다.
    - 같은 저장소 뿌리를 `hbs_workspace::energize_channels`로 읽어, 그 오류의 한국어 글로 `쓸 수 없음(통전 기록부를 읽지 못함: <파일> · <해석기의 글>)`을 만든다.
    - Station의 `recovery_unavailable(None)`이 같은 글이다.
  - 상태 표시줄(`bench-safe-unavailable:…`)과 설정 창(`settings-bench-safe-unavailable:…`) 두 곳에 그 이유로 꺼진 단추가 있다.
  - 상태 표시줄의 단추, 설정 창의 단추, Ctrl+Shift+F12를 한 번씩 누르면 같은 알림이 세 번 나온다: `안전 상태로 · 쓸 수 없음(통전 기록부를 읽지 못함: …) · 요청을 보내지 않음: 장비를 직접 확인하세요`. 장벽에는 아무 호출도 없다.
  - Station 시험은 두 언어로 본다.
    - 읽지 못하면 `the energization ledger could not be read: EXAMPLE` / `통전 기록부를 읽지 못함: 예시`이고, `Disconnected`가 아니다.
    - 복구가 기다리는 동안 읽기가 실패하면 `엔진 응답 대기`다.
    - 살아 있는 연결이면 이유가 없다(`bench.safe`가 간다).
    - 엔진이 끝난 연결이면 다시 기록부의 이유다.
- **3. 다시 읽어 채널을 찾으면 켜지고, 빈 기록부면 사라진다.** 같은 시험의 뒤쪽이다.
  - 파일을 `fixtures/s9/safe/energize.json`으로 바꾸고 패널의 [통전 기록부 다시 읽기]를 하면, 두 창의 단추가 이유 없이 그려진다.
  - 그때 설정 창의 누르기는 `BenchCall::Recover` 하나(desk3 파일)를 보낸다.
  - 파일을 지우고 장벽이 두 채널을 확인·정산한 답을 주면, 답 뒤의 다시 읽기가 빈 기록부다. 두 창에서 단추가 사라진다.
  - 그때 설정 창의 포커스는 검색 칸으로 간다.
  - 셸의 다른 입력인 연결도 본다. 연결된 벤치(무장됨)를 놓으면 두 창이 함께 그리고, 걷으면 함께 사라진다.
  - 목표 3(읽기 전이고 연결이 없으면 그리지 않음)은 두 시험이 본다.
    - Station 시험의 처음: `safety_offered()`가 거짓이다.
    - FX-SAFE2의 `without_channels_there_is_no_button_and_while_a_recovery_waits_it_is_off`: 그대로 통과한다.
- **설정 창 뷰 단위 시험** `the_safety_button_is_drawn_by_the_status_bars_condition_and_asks`가 보는 것:
  - 상태 글 없이 `set_safety_drawn(true)`이면 단추가 있고, 누르면 `MakeSafe`다.
  - 이유가 있으면 꺼진 모양이고, 누르면 그래도 `MakeSafe`다.
  - 거두면 단추가 사라지고 포커스가 검색 칸으로 간다.
  - 상태 글만으로는 단추가 없다.
- **변이로 확인한 것.** 편집 도구로 바꿨다가 되돌렸다.

  | 변이 | 실패한 곳 |
  |---|---|
  | 설정 창 조건을 닫기 대상만으로 | `hbstudio/tests/fx_safe/settings.rs:92`, `:215` |
  | 설정 창 조건을 offered만으로 | `:252` |
  | 알림 이유를 `safety_request_unavailable_in`으로 | `:225` |
  | Station의 실패 갈래 없음 | `hbs_station/tests/bench/recovery.rs:231`, `settings.rs:216` |
  | `safety_offered`가 `Failed`에 거짓 | `recovery.rs:230`, `settings.rs:215` |
  | 뷰의 포커스 옮김 끔 | `hbs_view_settings/tests/settings/safety.rs:52`, `hbstudio/tests/fx_safe/settings.rs:249` |

- **4. 새 상태 낱말이 없고, 새 화면 라벨도 없다.**
  - 단추 글: 기존 `Make safe` / `안전 상태로`.
  - 꺼진 모양: 기존 `Unavailable ({reason})` / `쓸 수 없음({reason})`.
  - 이유 글: Station이 이미 내는 `the energization ledger could not be read: <글>` / `통전 기록부를 읽지 못함: <글>`.
  - 알림: 기존 `make_safe`의 꼴.
- **공통 규칙 4절의 4.** 핵심 gate가 PASS다(아래).

## 설계 결정과 이유

- **설정 창의 조건은 셸에 준 두 입력으로 센다.**
  - 처음에는 셸의 `safety_drawn()`을 공개해 그 답을 읽으려 했다. 그러나 설정 창을 여는 길(`ctrl-,`)은 주 창의 갱신 안에서 돌아서, `in_main_window`가 셸을 읽지 못했다(시험에서 실패했다).
  - 그래서 셸은 바꾸지 않고, 조립이 셸에 준 두 입력으로 셸의 규칙(`hbs_shell.md`: 연결된 세대 또는 offered)을 그대로 센다.
    - 하나는 닫기 대상이다. `publish_bench_status`가 `set_connected_bench`에 준 `self.bench.close_target`이다.
    - 다른 하나는 `safety_offered()`다.
  - 두 입력을 줄 때마다 부른다. 그래서 Station 사건의 두 처리기(`sync_bench_chrome`, `bench_changed`)가 어느 차례로 돌아도 끝 상태가 같다.
- **설정 창의 단추와 상태 글을 나눈다.** 목표 1이 「상태 표시줄과 같은 조건」이기 때문이다.
  - 그래서 연결 없이 낡음이나 바뀐 선택만 있을 때(닫기 대상도 offered도 없음) 설정 창은 이제 상태 글만 그린다. 상태 표시줄도 그때 단추가 없다.
  - 전에는 그 경우에 설정 창만 단추를 그렸다. 눌러도 `쓸 수 없음(연결 안 됨)` 알림뿐이었다.
- **이유는 새 함수 하나(`make_safe_unavailable`)에서 온다.**
  - `safety_request_unavailable_in`은 `&'static str`을 낸다. 그래서 `<글>`이 든 실패 갈래를 실을 수 없다. 이 함수는 `bench.rs`(범위 밖)에 있고, 벤치 패널(`hbs_view_bench`, 범위 밖)도 쓴다.
  - 그래서 `recovery.rs`에 함수를 하나 더했다. 그 함수의 까닭을 그대로 쓰되, 실패 갈래만 `Blocked::Failed`로 바꾼다.
  - 실패 갈래는 `recovery_blocked(None)`이 `Failed`일 때만 선다. 곧 살아 있는 연결이 없고 복구가 기다리지 않을 때다. 연결 중이나 복구 대기 중의 `엔진 응답 대기`는 그대로다.
  - 한국어 몫은 `Language::ALL`로 짓는다. `|_, korean| korean` 꼴은 한 언어 탐지기의 둘째 규칙에 걸리기 때문이다.
- **읽기 전과 읽지 못함은 다르게 그린다.** 목표 2·3대로다.
  - 읽기 전에는 그리지 않는다. 시작의 읽기가 곧 온다.
  - 읽지 못했으면 그린다. 앞 세션이 전원을 남겼는지 모르는 상태이기 때문이다(정직성 2절 2). 꺼진 단추가 그 자리에 남는다.
- **포커스.** 설정 창의 단추가 사라질 때 그 단추에 있던 포커스는 검색 칸으로 간다. 49.15의 12(사라진 배너 단추)와 같은 규칙이다. 마우스로 누르면 단추가 포커스를 받으므로, 답 뒤에 기록부가 비면 이 일이 실제로 생긴다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-SAFE3\scope.txt base=ba225d82fa13f7ba9471ca2958b026b763a1e3d2; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 801 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1360 include_str!/include_bytes! call(s) in 42 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3117 files (3105 text, 12 binary and not read, 0 unreadable); 14 banned terms; 135 wire field names and 287 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 821 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_station, hbs_view_settings, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1570 file(s) from 51 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 414 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **벤치 패널과 팔레트의 [안전 상태로] 이유가 두 창과 다르다.**
  - 연결이 없고 기록부를 읽지 못했을 때, 벤치 패널의 단추와 팔레트의 줄은 전처럼 `쓸 수 없음(연결 안 됨)`이다. `hbs_view_bench::BenchAction::unavailable`이 `safety_request_unavailable_in`을 쓰기 때문이다.
  - 같은 경우에 두 창과 Ctrl+Shift+F12는 `통전 기록부를 읽지 못함: <글>`이다.
  - 둘 다 참인 사실이지만 같은 경우에 다른 이유를 말한다. `hbs_view_bench`는 범위 밖이라 고치지 않았다(요청 1). `hbstudio.md` 새 항목의 「벤치 패널」 줄에 이를 적었다.
- **설정 창이 단추를 그리지 않게 된 경우가 있다.**
  - 연결 없이 낡음이나 바뀐 선택만 있으면, 설정 창은 이제 상태 글만 그리고 단추가 없다. 목표 1(상태 표시줄과 같은 조건)의 결과다.
  - 그때의 길은 Ctrl+Shift+F12다. 알림은 전과 같은 `쓸 수 없음(연결 안 됨)`이다.
- **소유자 확인 필요**
  - 설정 창 아래에 상태 글 없이 단추만 있는 모양.
  - 읽지 못한 기록부의 긴 이유(파일 경로와 해석기의 글)가 두 창의 꺼진 단추 툴팁에 보이는 모양.
- **실장비 미검증.** 연결 없는 안전 도달은 재생 상대와 손 장벽으로만 확인했다.
- **fixture.** 새 fixture 폴더는 없다. 깨진 기록부는 시험이 손으로 쓴 바이트를 임시 폴더에 쓴다. `fixtures/README.md`는 고치지 않았다.
- **절차**
  - 파일은 편집 도구(Edit/Write)로만 고쳤다. 변이 확인도 편집 도구로 바꾸고 되돌렸다.
  - `hbs_shell`은 한때 `safety_drawn`을 공개하고 시험을 바꿨다. 위 까닭으로 편집 도구로 되돌렸고, 지금 기준과 차이가 없다.
  - cargo와 fmt는 `tools\cargo.ps1`로만 돌렸다.
  - 시험은 `target\testkit` 아래 임시 폴더만 쓴다.
  - 하위 에이전트는 띄우지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **벤치 패널의 이유.** 벤치 패널의 [안전 상태로]와 팔레트의 줄도 같은 한 판단(`BenchSnapshot::make_safe_unavailable`)을 쓰게 할지 판정을 바란다.
   - 그렇게 하면 연결 없이 읽지 못한 기록부에서 세 곳이 같은 이유를 말한다.
   - 그러려면 `hbs_view_bench/src/lib.rs`의 `BenchAction::unavailable`(MakeSafe 갈래)이 범위에 들어야 한다. 지금은 `UiPhrase`(정적 글)를 내므로, 그 갈래의 꼴도 바꿔야 한다.
2. **설명서.** 설정 창의 [안전 상태로]가 이제 상태 글과 따로 그려진다. 읽지 못한 기록부에서는 두 창에 꺼진 단추가 남는다.
   - 문서 2차에서 `docs/manual/README.md`(범위 밖, 보지 않음)에 맞출 곳이 있는지 봐야 한다.

REPORT FX-SAFE3 e96dcd7509b40d000fd27afbab7c993046e7bba1 gate=PASS
