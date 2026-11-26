# FX-SAFE3 보고 (수정 회차 1)
- rev: 16 | package: FX-SAFE3 | status: done
- branch: pkg/FX-SAFE3 | commit: 6a812bbd957f9372e37a0badedbe4878603ecfce | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **F1을 고쳤다.** 연결이 없고 통전 기록부를 읽지 못했을 때, 다섯 곳이 같은 이유를 말한다: `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`. 다섯 곳은 상태 표시줄, 설정 창, Ctrl+Shift+F12의 알림, 벤치 패널의 [안전 상태로], 팔레트의 [벤치: 안전 상태로] 줄이다. 벤치 쪽도 같은 함수를 쓴다. 이유는 모두 `BenchSnapshot::make_safe_unavailable` 하나에서 온다.
  - 시험
    - `hbstudio` `fx_safe::settings::an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`: 벤치 패널의 단추와 팔레트 줄을 더 본다.
    - `hbstudio` `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`: 여섯째 상태 「읽지 못한 기록부」를 더했다.
    - `hbs_view_bench` `tests::ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible`: 패널이 읽기에 실패하면 단추의 라벨이 그 이유다.
    - `hbs_shell` `palette::a_pair_made_at_run_time_keeps_both_languages_and_is_one_line`.
  - 고치기 전의 판단을 되살린 변이에서 세 시험이 실패했다. 변이는 MakeSafe 갈래를 `safety_request_unavailable_in`으로 되돌린 것이다.
    - 패널 시험 `panel/mod.rs:56`: `안전 상태로 · 쓸 수 없음(연결 안 됨)`이 나왔다.
    - `fx_safe/settings.rs:250`: 벤치 패널의 이유가 `쓸 수 없음(연결 안 됨)`이었다.
    - `fx_wiz/reasons.rs:157`: 만난 이유에 `통전 기록부를 읽지 못함: 예시`가 없었다.

바꾼 것:

- **`hbs_view_bench`**
  - `BenchAction::unavailable`의 반환 꼴을 `Option<UiPhrase>`에서 `Option<ActionReason>`로 바꿨다.
    - `ActionReason`은 `english`, `korean`(`SharedString`)과 `text(UiLanguage) -> &str`을 가진다.
    - 다른 동작의 이유는 전과 같은 고정 글이다(`From<UiPhrase>`).
    - MakeSafe 갈래는 `s.make_safe_unavailable()`이다. 켜짐(`enabled`, 곧 `can_request_safety`)은 그대로다. `make_safe_unavailable`은 `safety_request_unavailable_in`이 없을 때 없으므로, 켜짐과 이유가 어긋나지 않는다.
  - 패널(`safe_label`, 꺼진 단추의 이유)과 벤치 쪽(`editor.rs`)은 `reason.text(lang)` 그대로라 고칠 곳이 없었다.
- **`hbs_shell`**: `OneLine`에 더하기만 했다.
  - 새 공개 함수 `OneLine::bilingual_shared(SharedString, SharedString) -> Option<OneLine>`: 실행 때 짓는 두 언어 짝이다. 두 쪽을 같은 한 줄 검사로 본다.
  - 영어 쪽을 쥐는 비공개 필드를 `Option<&'static str>`에서 `Option<SharedString>`으로 바꿨다.
  - `bilingual`, `pair`, `text_in`, `new`의 서명과 동작, 같음·해시(한국어 쪽)는 그대로다.
- **`hbstudio/src/assembly_register.rs`**: 팔레트의 벤치 줄이 `ActionReason`의 두 언어로 `OneLine::bilingual_shared`를 짓는다.
  - 줄바꿈은 기존 `status::one_line`으로 빈칸 하나가 된다. 팔레트 줄은 한 줄이어야 한다.
  - 짓지 못할 때 `fixed.pending`으로 가는 것은 같은 함수의 기존 `reason` 닫힘과 같은 꼴이다. 이유 글은 비지 않으므로 닿지 않는다.
- **시험 손질**: 반환 꼴이 바뀌어 `hbs_view_bench/tests/panel/mod.rs`의 임시값 빌림 하나와 `hbstudio/tests/fx_safe/status_bar.rs`의 `p.korean` 비교 하나를 고쳤다.
- **계약**: 모두 다루는 절 안에서 고쳤다.
  - `hbs_view_bench.md`: FX-WIZ2 「한 함수」에 「FX-SAFE3 · 이유의 꼴」을 더하고 시험 설명을 여섯 상태·일곱 이유로 고쳤다. FX-SAFE 「[안전 상태로]」 항목을 고쳤다.
  - `hbs_shell.md`: 「한 줄 글」에 `bilingual_shared`를 더했다.
  - `hbs_station.md`: 「두 창의 [안전 상태로]」에 다섯 곳을 적었다.
  - `hbstudio.md`: 「보낼 수 없는 안전 상태로」의 이유 문장을 고쳤다. FX-SAFE3 항목의 「벤치 패널」 줄은 「다섯 곳」으로 바꾸고 시험 설명을 고쳤다.

회차 0(e96dcd75)의 변경은 그대로다. 설정 창은 상태 표시줄과 같은 조건(연결된 벤치 또는 `safety_offered`)으로 그린다. 읽지 못한 기록부는 두 창에 꺼진 단추로 남는다.

## 수용 기준별 근거

- **F1: 다섯 곳이 한 판단의 이유를 말한다.**
  - 시험 `fx_safe::settings::an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`가 같은 상태에서 다섯 곳을 모두 본다. 그 상태는 임시 폴더의 손으로 쓴 깨진 기록부, 연결 없음, 손 장벽이다.
  - 기대하는 이유는 시험이 저장소를 따로 읽어 짓는다: `쓸 수 없음(통전 기록부를 읽지 못함: <저장소의 글>)`.
  - 다섯 곳에서 보는 것:
    - 상태 표시줄과 설정 창: 그 이유의 꺼진 단추(`bench-safe-unavailable:…`, `settings-bench-safe-unavailable:…`).
    - `BenchAction::MakeSafe.unavailable`: 같은 이유를 낸다.
    - 벤치 패널: 보이게 한 패널에 `text:안전 상태로 · <이유>`가 그려진다.
    - 팔레트: `벤치: 안전 상태로` 줄의 `disabled_reason`이 같은 글이다.
    - Ctrl+Shift+F12: 세 누르기(상태 표시줄, 설정 창, Ctrl+Shift+F12)가 같은 이유를 세 번 알리고, 장벽에는 호출이 없다.
  - `fx_wiz::reasons`의 「읽지 못한 기록부」 상태(연결 없음, `LedgerReading::Failed("EXAMPLE"/"예시")`)는 세 가지를 본다:
    - 팔레트의 벤치 아홉 줄의 이유가 패널 함수의 글과 같다.
    - 패널 단추와 벤치 쪽 단추가 그 글을 그린다.
    - 함수의 이유 집합에 `쓸 수 없음(통전 기록부를 읽지 못함: 예시)`가 든다.
  - 셸 시험이 보는 것:
    - 실행 때 지은 짝이 두 언어 모두 제 글을 낸다.
    - 어느 쪽이든 줄바꿈이 있거나 비면 `None`이다.
    - 기존 `bilingual`은 그대로다.
- **변이로 확인한 것**(편집 도구로 바꿨다가 되돌림)

  | 변이 | 실패한 곳 |
  |---|---|
  | `BenchAction`의 MakeSafe 갈래를 옛 판단으로 | `hbs_view_bench/tests/panel/mod.rs:56`, `hbstudio/tests/fx_safe/settings.rs:250`, `fx_wiz/reasons.rs:157` |
  | 팔레트가 한국어 쪽에 영어를 씀(팔레트만 다른 글) | `fx_safe/settings.rs:261`, `fx_wiz/reasons.rs:134` |
  | `bilingual_shared`가 영어 쪽을 버림 | `hbs_shell/tests/palette/mod.rs:867` |

- **회차 0의 기준 1~4**는 그 시험들이 그대로 통과한다(gate).
- **새 상태 낱말과 새 화면 라벨은 없다.** 이유 글은 Station이 이미 내는 것이다.
- **핵심 gate PASS**(아래).

## 설계 결정과 이유

- **반환 꼴을 바꾸고 함수는 하나로 둔다.**
  - `UiPhrase`는 `&'static str` 둘이라 `<글>`이 든 이유를 실을 수 없다.
  - 그래서 `BenchAction::unavailable` 하나가 소유한 두 언어를 내게 했다. 패널, 벤치 쪽, 팔레트가 계속 이 한 함수를 부른다(FX-WIZ2의 규칙).
  - 다른 함수를 곁에 두는 길은 같은 판단을 두 벌로 만들어서 택하지 않았다.
- **`ActionReason`에 `text(UiLanguage)`을 두었다.** 부르는 곳(`lib.rs`, `editor.rs`, `fx_wiz/reasons.rs`)이 `reason.text(lang)` 그대로 빌드된다.
- **`OneLine`은 더하기만 한다.**
  - 영어 쪽 필드를 `SharedString`으로 바꾼 것은 비공개 몫이다. `&'static str`에서 오는 `SharedString`은 할당이 없다.
  - 같음과 해시는 전처럼 한국어 쪽만 본다.
- **팔레트 줄의 줄바꿈.** 팔레트(키트의 고르기 목록)는 한 줄만 받는다. 저장소의 글에 줄바꿈이 있으면 `status::one_line`으로 빈칸 하나로 바꾼다. 셸의 닫기 이유도 같은 함수를 쓴다(`finish_bench_close`). 낱말은 지우지 않는다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-SAFE3\scope.txt base=ba225d82fa13f7ba9471ca2958b026b763a1e3d2; 21 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 21 changed path(s) authorized (committed since base, index, working tree, untracked)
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
[gate] Selection: owners of changed files [hbs_shell, hbs_station, hbs_view_bench, hbs_view_settings, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1669 file(s) from 54 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 439 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **공개 표면이 바뀌었다.** `hbs_view_bench::BenchAction::unavailable`의 반환 꼴이 `Option<UiPhrase>`에서 `Option<ActionReason>`이 되었다. 공통 규칙 3절의 「바꿔야 했으면 보고에 적는다」에 따라 적는다.
  - 저장소 안에서 부르는 곳은 다섯이다: 이 크레이트의 `lib.rs`, `editor.rs`, 패널 시험, `hbstudio`의 `assembly_register.rs`와 시험 둘. 모두 이 꾸러미 범위 안에서 맞췄다.
  - 같은 물결의 다른 꾸러미가 이 함수를 새로 부른다면 병합할 때 꼴을 맞춰야 한다. 대개 `.text(lang)`이면 그대로 빌드된다.
- **소유자 확인 필요**
  - 회차 0의 두 항목(설정 창에서 상태 글 없이 단추만 있는 모양, 긴 이유의 툴팁)은 그대로 남았다.
  - 더해서: 벤치 패널의 [안전 상태로] 라벨과 팔레트 줄에 긴 이유(파일 경로와 해석기의 글)가 들어간 모양.
- **실장비 미검증.** 연결 없는 안전 도달은 재생 상대와 손 장벽으로만 확인했다.
- **fixture.** 새 fixture 폴더는 없다. `fixtures/README.md`는 고치지 않았다.
- **절차**
  - 파일은 편집 도구(Edit/Write)로만 고쳤다.
  - 변이 확인도 편집 도구로 바꾸고 되돌렸다. 셸 변이의 첫 편집은 빌드되지 않는 글이어서 곧바로 편집 도구로 고쳐 썼고, 그 상태로는 아무것도 돌리지 않았다.
  - cargo와 fmt는 `tools\cargo.ps1`로만 돌렸다.
  - 시험은 `target\testkit` 아래 임시 폴더만 쓴다.
  - 하위 에이전트는 띄우지 않았다.
  - 범위 밖 파일은 고치지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **설명서(회차 0의 요청 2와 같다).** `docs/manual/README.md`(범위 밖)를 문서 2차에서 맞춰야 할 수 있다. 맞출 내용은 둘이다: 벤치 패널과 팔레트가 읽지 못한 기록부에서 `통전 기록부를 읽지 못함: <글>`을 말하는 것, 설정 창의 단추가 상태 글과 따로 그려지는 것.

REPORT FX-SAFE3 6a812bbd957f9372e37a0badedbe4878603ecfce gate=PASS
