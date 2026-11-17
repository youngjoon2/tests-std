# T049 r1 리뷰
- task: T049-gpui-root | round: 1 | reviewed_commit: fedb10e1068ba560d396c5b0b33730826d8c4d33
- main_at_review: b94f03ad3cd3631ef4287bd880d1be98f61db251 | merge_tree: 6a385cff27c9487f6ea12293f9024d88273c29ab | conflict: 없음
- gate_on_merge: PASS(후보 사본) / main 사본은 기대대로 FAIL | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 e6740db 위의 커밋 하나(fedb10e).
  - 지시서는 매니저가 reviewer-hbstudio-1의 메모에서 옮긴 것이다. 내가 멈춘 초안(`notes\drafts\T049-gpui-root-brief-reviewer2-unused.md`)과 같은 줄은 머리줄·검증 명령·보고 줄의 틀뿐이다(줄 단위 대조).
  - gate와 정책 파일을 고치는 작업이라 main의 gate 사본과 후보 커밋의 사본 둘로 봤다(`reviewer.md` 3절).
- 보고서의 `status: blocked`는 dev-b의 임시 폴더 정리 하나 때문이다. 매니저가 이번 회차의 요구에서 뺐다. 이 리뷰는 그것을 결함으로 보지 않는다.

## 수행한 검증

0. **판정의 시험 병합과 gate**(main b94f03a. T056 병합 뒤 매니저 안내에 따라)
   - `switch --detach b94f03a`, `merge --no-ff --no-edit fedb10e`. 충돌은 없다. 시험 병합 커밋은 `08581dd`, 트리는 `6a385cff`다. 바뀐 경로는 아래 4와 같은 13개다.
   - 실행 맥락: PowerShell 직접 실행. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`이 `hbstudio env OK`(1.98.1, msvc)를 냈다. `-ChangeBase b94f03a…`
   - main의 사본(`D:\hbstudio\tools\gate.ps1`. blob f5b5519가 main 커밋의 것과 같음)
     - clippy와 시험(통과 508개)을 지나 `[gate] FAIL [dependencies]: Unclassified workspace module 'hbstudio'; approve its layer in the gate policy.`
     - exit 1, 12:50:25 시작, 106.5초, 최소 여유 commit 8.3 GiB
     - 명령 줄에 `-j`가 없다.
   - 후보의 사본(`tools\gate.ps1`, blob a06ad12): `[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)`
     - exit 0, 통과 508개, 89.0초, 최소 여유 13.0 GiB(12:53:41 끝)
     - clippy와 시험의 명령 줄에 `-j 4`가 있다.
   - 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개였다. 0xC0000409는 이 리뷰의 어느 실행에서도 보지 못했다.
   - 지시서 수용 기준 12의 괄호("R2 또는 라이선스·출처")와 달리 main 사본의 첫 실패는 분류 검사다. 보고서의 설명(분류를 의존 검사보다 먼저 함)과 같다.

1. **24a91c9 위의 시험 병합**(먼저 한 것. 탐침과 test-gate의 기준)
   - review worktree는 깨끗했다. 시작 전 여유 commit은 13.1 GiB였다.
   - `switch --detach 24a91c9`, `merge --no-ff --no-edit fedb10e`. 충돌은 없다. 시험 병합 커밋은 `de6e3ff`, 트리는 `f957a88a`다.
2. **gpui가 든 첫 빌드**(물은 것 6. 기억 여유 commit은 5초마다 잰 최솟값)
   - gate의 clippy·시험 명령을 그대로 `-j 4`로 미리 돌렸다(11:41:27~11:43:35). main의 gate 사본은 `-j`를 넘기지 않으므로, 차갑게 시작하면 gpui 그래프를 기본 병렬 수로 빌드하게 되어 먼저 막아 둔 것이다.
     - clippy: 57초, 새로 컴파일한 단위 16개, 최소 여유 9.8 GiB
     - 시험 빌드(`--no-run`): 70초, 단위 14개, 최소 여유 8.9 GiB
   - **차가운 빌드가 아니다.** review-2의 `target\`에 이미 gpui 그래프의 산출물이 있었다(시작 때 13.9 GiB). 처음부터의 빌드 시간과 기억은 재지 못했다.
   - release(`cargo build --release -p hbstudio -j 4`): 10초, 단위 1개(의존은 이미 빌드돼 있었다), 최소 여유 13.3 GiB
3. **두 gate 사본**(24a91c9 위, `-ChangeBase 24a91c9…`, `env.ps1`과 같은 호출)
   - main의 사본(`D:\hbstudio\tools\gate.ps1`. 그 파일의 blob이 main 커밋의 것과 같음을 확인)
     - clippy·시험(486개)을 지나 dependencies에서 `[gate] FAIL [dependencies]: Unclassified workspace module 'hbstudio'`
     - 117초, 최소 여유 10.8 GiB. 명령 줄에 `-j`가 없다.
   - 후보의 사본(`tools\gate.ps1`, blob a06ad12)
     - `Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS`
     - `Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features`
     - `[gate] PASS`. 시험 486개, 89초, 최소 여유 12.9 GiB
     - clippy와 시험 명령 줄에 `-j 4`가 보인다(물은 것 6, 수용 기준 13).
4. **바뀐 경로**: 13개(+6907 −324). 루트 `Cargo.toml`·`Cargo.lock`, 기존 매니페스트 넷, `crates/hbstudio/` 넷, `deny.toml`, `tools/` 둘이다. `.ps1` 둘은 ASCII이고 LF다(gate의 형식 단계가 본다).

## 물은 것에 대한 확인

1. **Windows 대상 한정이 Windows 그래프 안의 검사를 약하게 하지 않는다.**
   - `deny.toml`
     - 바뀐 것: `[graph] targets = ["x86_64-pc-windows-msvc"]`와 주석
     - 그대로인 것: `include-dev = true`, 허용 라이선스 목록, 출처 규칙(crates.io와 `zed-industries/zed`, `required-git-spec = "rev"`)
   - gate: `cargo deny`에 `--target x86_64-pc-windows-msvc`가 더해졌다. publish 제한을 정확한 Cargo ID로 푸는 처리는 그대로다.
   - test-gate의 새 사례 아홉과 출처 사례(아래 5)가 통과했다. 일반·build·dev 각각에서 조건 없음과 `cfg(windows)`는 거절, `cfg(target_os = "macos")`만인 것은 통과다.
   - 리뷰어 탐침 셋(후보 gate 전체, 임시 변경)
     - 방법: test-gate와 같은 꼴의 사설 GPL 경로 크레이트를 `target\` 아래에 두고 루트 `exclude`에 넣는다. lock은 `cargo metadata --offline`으로 그 항목만 더한다(바뀐 줄 5).

     | 탐침 | 대상 조건 | 기대 | 결과 |
     |---|---|---|---|
     | 일반 의존 | `cfg(all(windows, target_env = "msvc"))` | 거절 | dependencies에서 `error[rejected]` GPL-3.0-only |
     | dev 의존 | `cfg(not(unix))` | 거절 | 같음 |
     | build 의존 | `x86_64-pc-windows-gnu`(triple) | 통과 | gate PASS |

   - lock에만 있고 어떤 그래프에도 닿지 않는 패키지는 검사되지 않는다(관찰 2).
2. **구조 검사가 매니저 결정 3·13·14와 같다.**
   - 표
     - `hbs_ui` = 없음, `hbs_shell` = `hbs_ui`
     - `hbs_view_<이름>`(`^hbs_view_.+$`) = 순수 넷 + `hbs_project`·`hbs_ui`·`hbs_shell`
     - `hbstudio` = 순수 넷 + `hbs_project`·`hbs_ui`·`hbs_shell` + 뷰
   - R2: 이름이 `^gpui(_|$)`인 외부 의존은 UI와 `hbs_project`만 받는다. `gpui_platform`은 UI만 받는다. 대역은 모든 종류에서 거절한다(개발 전용 규칙 4).
   - Zed 출처
     - 직접 의존은 gpui·gpui_platform만 받는다. 출처 URL로 판정한다.
     - lock 전체의 Zed 출처는 40자리 resolved 커밋 하나여야 한다. 해시를 적어 두지 않는다.
   - 기존 행과 규칙
     - 기존 모듈의 행은 그대로다(diff에서 바뀐 것은 주석 두 줄).
     - 개발 전용 규칙 1~4와 R1의 뜻은 그대로다. 함수 `Check-WorkspaceDependency`로 옮겨 선언과 resolve 간선 양쪽에 쓴다.
   - 보고서의 구조 사례 43개(실제 metadata와 실제 gate 함수)와 같은 결과를 코드에서 확인했다. 받는 것과 거절하는 것이 수용 기준 9·10의 목록과 맞는다.
   - 다른 커밋의 Zed lock 사례는 오프라인으로 만들 수 없어 실행하지 않았다(보고서와 같음). 해당 코드(`$zedCommits`)를 읽었다.
3. **futures와 serde_json**(결정 11·12)
   - 기존 매니페스트에서 바뀐 줄은 11줄뿐이다(diff).
     - futures 6줄은 `=0.3.31` → `=0.3.34`이고 기능은 그대로다.
     - serde_json 5줄은 판이 그대로이고 기능이 `preserve_order`, `raw_value`다. `=0.3.31`은 더 남아 있지 않다.
   - serde_json의 켜진 기능(`cargo tree -e features -i serde_json`)은 다음 넷이 모두 같다: 워크스페이스, `-p hbs_rpc`, `-p hbs_hilbench`, `-p hbs_agent`
     - 기능: `alloc, default, indexmap, preserve_order, raw_value, std`
   - 기존 시험은 고치지 않은 채 통과한다(위 3).
   - futures의 하위 크레이트(util, executor, channel 등)는 기준 lock에서도 0.3.34였다. 바뀐 것은 겉 크레이트 하나다.
4. **lock**
   - 59 → 646개. 더해진 588, 빠진 1(`futures 0.3.31`)이다.
   - 기존 이름의 판은 바뀌지 않았다. bitflags, getrandom, rand, windows 계열 등에 다른 판이 함께 들어왔다.
   - 출처
     - crates.io 598, Zed 21(커밋 e8bc16a 하나)
     - gfx-rs/wgpu 13, zed-industries의 oo7·wasm_thread·font-kit·scap 각 1
     - Zed 밖의 git 출처는 Windows 그래프에 없다(후보 gate의 sources ok, 출처 탐침 사례).
   - `windows` 판
     - Windows 그래프(일반·build·dev)에는 0.62.2 하나다.
     - lock의 0.57.0과 0.61.3은 `sysinfo 0.31.4`와 `windows-capture`·`zed-scap`이 가리킨다. `cargo tree --target all`(모든 간선, 모든 기능)로도 워크스페이스에서 닿지 않는다.
   - test-support가 더한 40개의 라이선스는 보고서의 표대로 허용 목록 안이다. 그것들은 `hbstudio`의 dev 의존 그래프라 후보 gate(Windows, dev 포함)의 검사 대상이고 통과했다.
5. **`hbstudio`의 창 없는 시험이 잡는다**(변이, `cargo test -p hbstudio -j 4`)

   | 변이 | 결과 |
   |---|---|
   | 제목을 `hbstudio-x`로 | 잡힘(`opens_one_named_empty_window…`) |
   | 마지막 창 닫힘에 종료 요청을 잇지 않음 | 잡힘(둘 다) |
   | 어느 창이 닫혀도 종료 요청 | 잡힘(`closing_a_window_keeps_the_app_running…`) |
   | 창을 둘 엶 | 잡힘(둘 다) |

   - 원본은 앞뒤 두 번 통과했다.
   - 시험은 종료 콜백을 주입한다. 그래서 `main()`이 그 콜백으로 `cx.quit()`을 넘기는 줄 자체는 시험이 보지 않는다(시험 플랫폼의 quit는 아무것도 안 함. 보고서 설계 결정). 실제 종료는 "사용자 확인 필요"다.
   - release exe의 PE(후보 커밋에서 내가 빌드한 것, 9,998,848바이트, 보고서와 같은 크기)
     - `e_lfanew`는 240(0xf0), 서명은 `50-45-00-00`, OptionalHeader magic은 0x20b
     - 서브시스템 자리 332(0x14c)의 값은 **2**(GUI)다.
     - 소스는 `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`라 dev는 콘솔이다.
   - 고지(LC-3): `main.rs` 머리 주석, `NOTICE.md`, `LICENSE-GPUI-APACHE`에 저장소·커밋·파일·라이선스가 있다. 옮긴 예제는 gpui 크레이트(Apache-2.0)의 것이다(LC-2).
6. **-j 4와 시간·기억**: 위 "수행한 검증" 2·3과 아래 test-gate. 이 PC에서 gpui가 든 워크스페이스는 산출물이 있을 때 gate 한 번이 90~120초였다. 내가 잰 가장 낮은 여유 commit은 시험 빌드 중의 8.9 GiB다.

## test-gate

- 후보 커밋 fedb10e를 detached로 꺼내 그 커밋의 `tools\test-gate.ps1 -Brief <T049 지시서>`를 돌렸다.
  - 시험 병합 트리에서는 돌리지 않았다. test-gate는 `-ChangeBase`를 넘기지 않아 지시서의 기준(e6740db)을 쓰는데, 병합 트리에서는 그 diff에 T041·T045의 경로가 들어와 baseline 사례가 경로 단계에서 실패하기 때문이다.
- **두 번째 실행**: 12:14:07~12:49:50(2142초, 최소 여유 commit 11.5 GiB). 26개 사례가 모두 기대대로다(`[test-gate] PASS all 26 cases; original source and lock bytes restored`).
  - 새 사례: `target-license-{normal,build,dev}-{unconditional,windows,macos}` 아홉과 `windows-forbidden-git-source`
  - 기존 16개의 이름, 순서, 기대는 그대로다.
  - 끝난 뒤 `git status --porcelain`이 비었고 남은 프로세스는 0개다.
- **첫 실행**(11:58:28 시작)은 12번째 사례 `private-transitive-license`에서 멈췄다(12:12:20, 관찰 5).
  - 기대한 dependencies 거절 전에 tests 단계에서 기존 시험 하나가 실패했다.
  - 그 전 11개 사례는 기대대로였다.

## 결함

없음.

## 관찰

1. **gpui 규칙은 이름으로 본다.**
   - R2와 대역 규칙은 이름(`^gpui(_|$)`)으로 본다. Zed 출처 검사는 출처 URL로 본다.
   - 그래서 Zed 저장소가 아닌 출처의 `gpui`(예: crates.io에 올라온 같은 이름의 크레이트)를 UI 모듈이 직접 쓰면 R2와 Zed 검사를 지나고, crates.io라 출처 검사도 지난다.
   - 매니저 결정 13은 "Zed 출처의 직접 의존은 gpui·gpui_platform뿐"이고 gpui가 반드시 Zed 출처여야 한다고 하지 않으므로 결함으로 두지 않는다.
2. **lock에만 있는 패키지는 검사하지 않는다**(ADR 0010의 뜻대로). 예: `sysinfo`, `zed-scap`, 다른 판의 `windows`, 다른 OS의 MPL-2.0 셋. 뒤에 gpui의 기능을 켜서 Windows 그래프로 들어오면 그때 검사된다.
3. **`preserve_order` 때문에 내보내는 JSON의 키 순서가 바뀐다.**
   - 이제 워크스페이스 빌드에서도 `-p` 빌드에서도, `json!`으로 만든 객체는 넣은 순서로 직렬화된다. 전에는 정렬 순서였다.
   - 해당하는 제품 코드
     - `hbs_rpc`: MCP `initialize`의 params, 오류 답
     - `hbs_agent`: ACP `initialize`, `session/new`, 오류 객체, 권한 결과
   - JSON의 뜻은 같고, 키 순서를 약속하는 접점 문서는 찾지 못했다. 시험도 모두 통과한다.
   - `hbs_hilbench`의 도구 인자는 `BTreeMap`이라 바뀌지 않는다.
4. **dev-b의 보고서에 0xC0000409가 한 번 더 있다.** 회귀 첫 시도의 `job_tests::saved_ids_reconnect_to_same_workspace_without_restart` 작업자 종료다(시각은 보고서에 없다). T056의 대상과 같은 종류다.
5. **이 리뷰의 test-gate 첫 실행에서 기존 시험 하나가 한 번 실패했다**(T060의 재료)
   - 시각: 12:12 무렵. 사례 `private-transitive-license`의 gate 시험 단계이고, 그 사례의 기록 파일은 12:12:20에 쓰였다.
   - 시험: `hbs_hilbench`의 `inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`(T027)
     - 작업자가 582ms에 종료 코드 101로 끝났다. panic 문구는 남았다(0xC0000409나 문구 없는 101과 다르다).
     - 실패한 단정: `inspect_tests.rs:348`의 `events.iter().any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))`
   - 재현 조건(코드에서 읽은 것)
     - `drive`(`inspect_tests.rs:120~139`)는 매번 응답 future를 먼저 poll하고, 준비되면 바로 끝난다. 모은 사건은 그때까지의 것뿐이다.
     - 가짜 상대는 ping을 보내고, 그 답을 받은 뒤 inspect의 응답을 보낸다.
     - `McpEvent::ServerRequest`는 ping 답의 쓰기 결과(`reply`)가 정해진 뒤에 나온다.
     - 그래서 ping 답이 써지고 상대가 inspect 응답까지 보낸 뒤, `drive`가 그 사건을 꺼내기 전에 응답 future가 먼저 준비되면 사건이 `events`에 없다.
   - 관측: 같은 시험 실행 파일로 이 시험 하나를 혼자 40번 돌렸을 때(12:13 무렵, 후보 커밋) 실패는 0번이었다. 첫 실행은 test-gate의 한 사례 안에서 워크스페이스 시험 전체가 함께 도는 중이었다.
   - T049와의 관계
     - futures는 겉 크레이트(0.3.31 → 0.3.34)만 바뀌었다. util, executor, channel 같은 하위 크레이트는 기준 lock에서도 0.3.34였다.
     - ping 답은 `json!({})`라 `preserve_order`와 무관하다.
     - T049가 바꾼 것 가운데 이 경합에 닿는 것은 찾지 못했다.
