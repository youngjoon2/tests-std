# FU-GA 보고
- rev: 19 | package: FU-GA | status: done
- branch: pkg/FU-GA | commit: 83f1adb26a42ef64a16d3c932d79b09ea99fbebc | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약
1. **F1 (계약 59 5절).** `docs/interfaces/hbs_control_mcp.md` 5절 「대화의 끝」 밑에 `바로잡음:` 하위 항목을 더했다. 원글과 절 제목은 그대로 두었다(공통 규칙 4). 내용: 닫을 때 넘긴 답 가운데 아직 쓰이지 않은 것이 하나라도 있으면, 서버가 읽든 말든 닫는 이로 채널을 닫는다. 쓰던 답은 잘리고, 차례를 기다리던 답은 한 바이트도 가지 않고, 그 뒤의 답과 마지막 답도 가지 않는다. 원글의 「서버를 기다리면」은 그 가운데 한 경우다. 이 동작은 main `01eb4ec`부터 코드(`close_with`)와 `hbs_assist.md`에 있었다.
2. **F2 (채널 스레드의 패닉).** `crates/hbs_assist/src/operate/link.rs`. 스레드 본문을 `hold`(감싸기)와 `serve`(주문 처리)로 나눴다. `hold`는 `serve`를 `catch_unwind`로 부른다. 패닉하면 `Report::Stopped(패닉의 글)`을 보낸 뒤에 채널을 드롭한다. 일은 그것을 `Delivery::Event(Ended(ChannelEnd::Io(글)))`로 넘기고, 그 뒤 사건과 답을 받지 않는다(holder, event, asked를 비움). 보고가 끝나는 `None` 갈래는 이제 끝내기만 한다. 전에는 holder가 있으면 `Ended(Closed)`를 넘겼다. 글은 `panic_text`가 짓는다: `&str`와 `String`은 그대로, 그 밖은 `Debug` 철자다. 시험 이음새는 비공개 `drive_with(.., serve: Serve)`다. 제품의 `drive`는 `serve`를 넘긴다.
3. **F3.** 새 시험 `a_task_the_executor_drops_closes_its_channel`. 서버가 읽지 않는 긴 답을 쓰는 동안 일(`gpui::Task`)을 버린다. 그러면 파이프의 끝이 오고, 손님이 읽은 것에 온전한 줄이 없다.
4. **F4.** `answers_taken_are_written_without_the_tasks_next_turn`을 `hbs_testkit::supervise`(60 s / 10 s) 안에서 돌린다. 본문은 그대로다. `crates/hbs_assist/Cargo.toml`에 dev 의존 `hbs_testkit`을 더했다(brief가 승인).
5. **견본 창.** 새 쪽 `crates/hbs_ui/examples/gallery/toggle.rs`(제목 `토글`)를 `main.rs`의 `ENTRIES` 아홉째에 넣었다. 키트 `Toggle` 넷: 켤 수 있는 꺼짐·켜짐, 꺼진(쓸 수 없는) 토글을 두 상태로 하나씩. 그 곁에 꺼 둔 이유의 줄과 마지막으로 받은 청의 줄이 있다. 상태는 쪽이 지닌다. 창은 띄우지 않았다.
6. **단계 보기의 층.** 새 `crates/hbs_view_steps/tests/steps/layer.rs`(시험 둘)를 `steps/mod.rs`에 등록했다. 언어를 바꾸려고 `tests/support/mod.rs`의 `Harness`에 `appearance` 필드를 더했다.
7. **주석 둘.**
   - `crates/hbs_view_settings/src/text.rs`: `[fault_text]`를 `[fault_text_in]`으로 고쳤다.
   - `crates/hbs_view_problems/Cargo.toml`의 `fixtures` 설명을 실제대로 썼다. 이 기능은 의존들의 fixtures를 켜서 통합 시험과 조립 dev 시험에 줄 뿐이다. 이 크레이트에는 자기 fixture 값이 없다. `src/fixtures/`는 `#[cfg(test)]` 단위 시험 하나이고, 이 기능이 그것을 켜지 않는다.
8. **문서(범위 안).**
   - `hbs_assist.md` 「통로의 답」에 `뒤에 바뀜(꾸러미 FU-GA)`. 「닫기는 서버를 기다리지 않는다」에 시험 하위 항목.
   - `hbs_view_conversation.md` 「머리 아래 줄」에 `뒤에 바뀜`.
   - `hbs_view_steps.md` 2절에 시험 한 줄.
   - `hbs_view_conversation`의 `end_text` 주석에 패닉의 경우를 더했다. 동작은 그대로다.

## 수용 기준별 근거
1. **F1~F4를 고쳤고, 시험마다 잡는 변이를 넣어 돌려 봤다.** 변이는 worktree의 `target\fu-ga\`에 사본을 두고 넣었다가 되돌렸고, 해시로 원본을 확인했다.

| 시험 | 잡는 변이 | 확인 |
|---|---|---|
| `a_panic_of_the_channels_thread_is_the_channels_end_with_its_text` (F2) | 예전 동작: `catch_unwind`가 없고, 보고가 끝날 때 holder가 있으면 `Ended(Closed)` | 돌림. 실패: 넘긴 것이 `[Event(Ended(Closed)), Event(Ended(Closed))]` |
| `a_panic_is_told_by_its_message_or_by_the_spelling_of_what_it_gave` (F2의 글) | `String` 갈래가 빠짐(`panic!`에 인자가 있으면 `Any { .. }`가 됨), 또는 따옴표가 붙은 `Debug` 글 | 코드로만 확인 |
| `a_task_the_executor_drops_closes_its_channel` (F3) | `Closing::drop`이 닫지 않음 | 돌림. 이 시험만 실패(`a whole line after the task was dropped (205304 bytes)`). 나머지 link 시험 일곱은 통과해서, 검토의 관찰이 맞음도 확인 |
| `answers_taken_are_written_without_the_tasks_next_turn` (F4) | 둘째 답이 오지 않을 일의 다음 차례를 기다림. 그 변이로 `drive`가 첫 답만 주문하고 나머지를 미룬다 | 돌림. 감독기가 사례 한도에서 실패: `the case limit passed before the worker exited`, `case: the worker was still running at the case limit after 60.0038362s`, `reap: the owned tree was reaped`. 전체 66 s. 감독기가 없을 때는 끝나지 않던 판이다 |

2. **견본이 빌드된다.** `.\tools\cargo.ps1 build -p hbs_ui --example gallery`가 `Finished`다. `.\tools\cargo.ps1 test -p hbs_ui --all-features --example gallery`는 24 통과다. 거기에 새 쪽의 시험 둘과, 새 쪽을 포함한 `main.rs`의 `every_page_draws_inside_the_window_at_three_font_sizes_in_both_themes`가 든다.
   - `the_toggles_draw_the_states_the_page_keeps_in_both_themes`: light와 dark에서 네 토글이 꺼짐·켜짐·꺼짐·켜짐으로 그려지고 이유의 줄이 칠해졌는가. 잡는 변이: 쪽이 지닌 것과 다른 상태나 다른 토글을 그림.
   - `an_enabled_toggle_asks_the_page_and_a_disabled_one_asks_nothing`: 누르기, Space, Enter가 켤 수 있는 둘을 뒤집는다. 꺼진 둘은 그대로이고 쪽의 줄도 그대로다. 잡는 변이: 쪽이 청을 받지 않음, 꺼진 토글이 청함. 넣어 돌림(`.disabled(false)`): 실패 `left: [false, true, true, false]`.
3. **층의 시험이 있다.** `tests/steps/layer.rs`.
   - `the_bench_layer_that_did_not_run_is_the_frames_layer_in_the_views_language`: 셋째 층만 돌지 않으면 상태는 `현재`이고 카드가 그려진다. `layer`는 손으로 쓴 글 `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)`이고 같은 글의 경고 라벨(`status:triangle-alert.svg:…`)이 칠해진다. 창의 언어를 영어로 바꾸면 영어 글과 라벨이 되고, 층이 모두 돈 분석이면 `None`이다. 잡는 변이: `layer`를 채우지 않음, 언어가 바뀐 뒤 글을 다시 짓지 않음, 앞 분석의 글을 남김.
   - `no_layer_line_without_the_earlier_layers_or_an_analysis`: 앞의 층(레지스트리, 텍스트)이 돌지 않았으면 `None`이고 상태는 그 층의 이유다. 분석이 없어도 `None`이다. 잡는 변이: 앞 두 층을 보지 않음. 넣어 돌림(`if true || …`): 실패 `left: Some("DUT 프로필과 벤치: …") right: None`.
4. **핵심 gate PASS.** 아래 출력.

## 설계 결정과 이유
1. **F2의 끝 값은 `ChannelEnd::Io(패닉의 글)`이다.** 화면에는 `AI 조작 · 쓸 수 없음(통로가 닫힘: <패닉의 글>)`으로 보인다.
   - 계약 59의 끝 값은 넷이다(`Closed`, `TicketRefused`, `Protocol`, `Io`). ux.md 3절의 고정 어휘에서 통로의 끝은 `통로가 닫힘`, `통로가 닫힘: {시스템의 글}`, `통로 인증 실패`, `통로 규약 오류 {이름}`이다. 정상 닫힘과 구별되면서 원인의 글을 실을 수 있는 것은 `Io`뿐이다. 새 값이나 낱말은 만들지 않았다.
   - 선례가 둘 있다. 같은 통로의 `hbs_control_mcp::host`는 읽는 스레드의 패닉을 `Io("the channel's reader stopped by a panic")`로 낸다. 스레드를 만들지 못한 끝은 이미 `Io(그 실패의 Debug 철자)`다.
   - 글은 패닉이 준 글 그대로이고 앱의 낱말을 두르지 않는다(`system_text`와 같은 원칙). 전문(스레드 이름과 자리)은 그대로 패닉 처리기가 쓴다.
2. **알리는 차례.** 채널을 `catch_unwind` 밖에 둔다. 스레드는 패닉의 보고를 먼저 보내고 그 뒤에 채널을 드롭한다.
   - 일은 보고를 사건보다 먼저 본다(`select_biased!`). 그래서 닫기가 사건에 주는 `Ended(Closed)`가 그 앞에 넘어가지 않는다. 고치기 전의 판은 `Closed`를 두 번 넘겼다.
   - 드롭의 닫기 실패는 알리지 않는다. `CloseFailed`를 보내면 모델이 그 글로 패닉의 글을 덮는다. 보인 끝은 패닉이다. 주석에 이유를 적었다.
3. **`None` 갈래에 대신 세우는 값이 없다.** 주문은 holder와 함께만 끝나고(모델의 닫기나 일이 버려짐), `serve`의 패닉은 먼저 알려진다. 그래서 holder가 있는데 보고가 끝나는 길은 없다. `catch_unwind` 밖에서 나는 패닉은 다음 둘뿐이고 모두 알려진 끝 뒤다: 주문이 끝난 뒤의 `close`, 이미 알린 뒤의 드롭.
4. **시험 이음새는 함수 포인터다.** 제품 열거에 `#[cfg(test)]` 갈래를 두지 않으려고 `drive_with(.., serve)`를 썼다. 시험의 `stops_at_the_first_answer`는 사건의 future를 주다가 첫 답에서 패닉한다. 패닉하는 스레드를 실제 `Channel`로 만들 길은 따로 없다.
5. **F4는 감독기로 했다(다른 길을 쓰지 않은 이유).** 읽기를 다른 스레드로 옮기고 await하면 gpui의 15초 한도가 생긴다. 그러나 await하는 동안 시험 스케줄러가 일에 차례를 준다. 그러면 이 시험이 잡으려는 변이(일의 다음 차례를 기다리는 답)가 통과한다. 시험 스레드를 막아 둔 것이 이 시험의 요점이라서 brief가 승인한 `hbs_testkit` 감독기를 썼다. 한도는 `hbs_control_mcp`의 host 시험과 같다(60 s / 10 s).
6. **F3에서 일을 버리는 법.** `std::mem::replace(&mut started.task, gpui::Task::ready(()))`로 버린 뒤 `run_until_parked`한다. gpui `Task`의 드롭은 async_task의 취소이고, 실행기가 그 일을 다시 돌릴 때 future를 버린다.
7. **견본의 두 테마.**
   - 쪽은 다른 쪽처럼 견본의 `UiAppearance`를 따른다(계약 46의 항목 접점 그대로). 두 테마는 툴바의 `light`와 `dark`로 본다. `main.rs`의 시험이 모든 쪽을 두 테마와 글꼴 셋으로 그리고, 쪽 자체 시험도 두 테마에서 그린다.
   - 두 테마를 한 쪽에 나란히 그리지는 않았다. 그러려면 고정 테마의 모양을 따로 둘 지어야 해서 다른 쪽들의 꼴과 달라진다. 원하면 알려 달라.
   - 꺼진 토글을 두 상태로 하나씩 둔 것은 꺼진 토글도 모양으로 상태를 지킨다는 것(`hbs_ui.md`)을 보이려는 것이다.
8. **뒤에 바뀜의 커밋.** 병합 전이라 main 커밋을 모른다. 그래서 `뒤에 바뀜(꾸러미 FU-GA)`로 적었다.
9. **Markdown 링크 확인.** 더한 상대 링크 셋(`hbs_control_mcp.md`에서 `hbs_assist.md`, `hbs_assist.md`에서 `hbs_view_conversation.md`, 그 역)의 대상을 `Test-Path`로 확인했다. 「」로 가리킨 절(「통로의 답」, 「닫기는 서버를 기다리지 않는다」, 「머리 아래 줄」)은 grep으로 대상 파일의 굵은 항목 이름을 찾아 확인했다. 앵커 링크는 쓰지 않았다.

## gate 출력
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FU-GA\scope.txt base=692a7ad5c3853de08d273015890ec96449b8726a; 16 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 16 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 845 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3320 files (3308 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 864 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_assist, hbs_ui, hbs_view_conversation, hbs_view_problems, hbs_view_settings, hbs_view_steps]; crate entries []; readers of changed files [hbs_view_conversation (docs/interfaces/hbs_assist.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1323 file(s) from 37 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 369 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
첫 회는 `[gate] FAIL [format]`이었다(rustfmt 줄 바꿈만). `cargo fmt`로 손본 뒤 다시 돌린 위 판을 그대로 커밋했다(`83f1adb`). 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
1. **ux.md 3절 「통로가 닫힘」 행(범위 밖).** 그 행은 낱말 뒤의 글을 「파이프가 실패했으면 … 시스템의 글(OS의 글 그대로)」이라고 적는다. 이제 `Io`는 채널 스레드가 패닉한 글도 싣는다. 같은 통로의 선례도 이미 그렇다: 읽는 스레드의 패닉, 스레드를 만들지 못한 경우의 Debug 철자. 행의 글을 넓힐지는 FU-DOC가 판단할 몫이다.
2. **범위 밖이라 고치지 않은, 이제 낡은 글.**
   - `docs/architecture/code-map/app.md`:
     - hbs_assist의 「시험은 프로세스를 띄우지 않는다(`hbs_testkit`이 없다)」(399행 근처): 이제 감독기가 시험 실행 파일을 작업자로 띄운다.
     - 같은 절의 의존 줄 「시험만: 없음」: 이제 `hbs_testkit`이 있다.
   - `crates/hbs_ui/NOTICE.md` 85행: `examples/gallery/{editor,…,completion}.rs` 목록에 `toggle`이 빠졌다. 새 쪽도 같은 출처(`test_context.rs`, Apache-2.0)의 창 없는 시험 꼴을 쓰고, 파일 머리에 출처 줄이 있다.
   - `docs/interfaces/hbs_ui.md` 「견본」 두 곳(46의 여섯 쪽, 28.14의 둘): 쪽 `토글`(`toggle.rs`)이 없다.
   - `docs/architecture/code-map/README.md` 287행: 「견본 창은 그때 고치지 않았다(열린 후속 후보)」.
   - `docs/process/handover.md` 3.4의 다음 행들이 이제 닫혔다: 견본 창의 토글(123), 대화 닫기 검토 F1~F4(125~128), `StepsFrame::layer` 시험(180).
3. **`crates/hbs_assist/tests/operate.rs`의 다른 시험들**(인사, 거부, `busy`)도 시험 스레드에서 막히는 읽기를 쓴다(검토 F4의 덧말). F4의 대상이 아니라 그대로 두었다. 이제 dev 의존에 감독기가 있으니 같은 방식으로 감쌀 수 있다.
4. **`fault_text_in`의 문서 주석(`text.rs` 74행)**이 이유 `en, ko 가운데 하나가 아님`(`UnknownLanguage`)을 빠뜨린다. brief의 두 주석 밖이라 고치지 않았다.
5. **패닉 시험의 출력.** 패닉 시험이 돌면 패닉 처리기가 시험의 갈무리된 출력에 `thread 'hbs_assist operation channel' panicked at … EXAMPLE stop of the channel's thread`를 남긴다. 시험 실패가 아니다.
6. **소유자 확인 필요.** 견본 창 쪽 `토글`의 실제 모양(두 테마, 꺼진 토글의 색). 창은 띄우지 않았다.

## 의존성과 lock 변경
- `crates/hbs_assist/Cargo.toml`: `[dev-dependencies]`에 `hbs_testkit.workspace = true`(작업공간 크레이트, 개발 전용, brief가 승인). 외부 크레이트는 없다.
- `Cargo.lock`: `hbs_assist` 항목의 `dependencies`에 `"hbs_testkit"` 한 줄만 더해졌다.
- `crates/hbs_view_problems/Cargo.toml`: 주석만 바꿨다.

## 리드에게 요청
1. F2의 끝 값(`ChannelEnd::Io(패닉의 글)`, 설계 결정 1)과 드롭의 닫기 실패를 알리지 않는 선택(설계 결정 2)을 판정해 달라.
2. FU-DOC에 넘길 것: 위 「남은 것」 1·2의 문서 맞춤. 그리고 `hbs_assist.md`, `hbs_view_conversation.md`의 `뒤에 바뀜(꾸러미 FU-GA)`에 병합 뒤 main 커밋을 덧붙이는 일.
3. 견본 창에 두 테마를 한 쪽에 나란히 그리기를 원하면 알려 달라(설계 결정 7).
4. 이 보고를 `D:\hbstudio-wt\coord\packages\FU-GA\report.md`에 옮겨 달라. 실행 환경이 조율 폴더 쓰기를 막았다.

REPORT FU-GA 83f1adb26a42ef64a16d3c932d79b09ea99fbebc gate=PASS
