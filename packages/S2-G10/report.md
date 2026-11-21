# S2-G10 보고
- rev: 14 | package: S2-G10 | status: done
- branch: pkg/S2-G10 | commit: 0e93188318d7ce305e1ca4ee9f3e76106a27700c | gate: PASS

## 변경 요약

### 본문

- **커밋**
  - `0e93188318d7ce305e1ca4ee9f3e76106a27700c`, 메시지 `S2-G10: G 물결 3(마지막), hbstudio 조립 2부 (개요 패널, 편집기 명령 넷, 레지스트리와 분석의 연결, 이은 시나리오)`.
  - base는 `c2b666265d236c667d9cfb1a9830b23f9500f94c`이고, 이 행은 혼자 했다.
  - 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌았고 통과했다. 작업 트리는 깨끗하다.

- **한 일: 조립 2부의 본문** (`crates/hbstudio/src/`, `hbstudio.md` 49.20~49.23)
  - `assembly.rs`
    - `start`가 모델을 지은 뒤 원문 서비스(`SourceServices`)를 하나만 짓는다. 분석이 있으면 `with_analysis(분석)`이고, 없으면 1부의 서비스다.
    - 모든 원문 뷰와 개요 패널이 그 복제를 받는다(49.23의 1).
    - 접근자 `Assembly::outline()`을 더했다(아래 "달라진 곳" 1).
  - `assembly_register.rs`
    - 패널 `개요`(`OUTLINE_TITLE`, id `hbstudio.panel.outline`)는 분석이 있을 때만 왼쪽에 `탐색` 다음으로 등록한다. 공장은 `OutlineView::new(그 서비스, 주 창의 UiAppearance, 0)`이다.
    - 명령은 `COMMANDS`를 먼저, 그 뒤에 `COMMANDS_PART2`를 그 차례로 등록한다. 분석이 없는 조립에서도 등록한다.
    - 넷은 활성 문서 탭이 없으면 `쓸 수 없음(열린 문서 탭 없음)`이다.
  - `assembly_commands.rs`
    - 넷은 활성 탭 뷰에 `perform`을 부른다: `ShowCompletions`, `ShowQuickFixes`, `NextDiagnostic`, `PreviousDiagnostic`.
    - 알림에 쓰는 명령 제목은 두 표에서 찾는다.
    - 뷰가 거절했을 때의 수준은 "달라진 곳" 2에 있다.
  - `assembly_window.rs`
    - 주 창이 열리면 개요 패널의 `OutlineEvent::Refused`를 `Warning` 알림으로 받는다.
    - 패널에서 행을 고르면 패널이 `Navigator::go_to`를 부른다. 조립은 그 `Requested`를 1부와 같은 길로 처리한다(문서를 열거나 탭을 활성으로 하고 `reveal`). 새 길은 없다.
  - `assembly_tabs.rs`
    - 뷰를 지을 때 그 서비스를 준다.
    - 뷰 알림의 수준: `Rejected`, `CompletionUnavailable`, `FixStale`은 `Warning`이다. 그 밖(`FixRefused`, `TargetGone`, `RenderFailed`)은 `Error`다(결정 30절의 3, 49.23의 2).
  - `main.rs`
    - `app_places(실행 파일)`의 `product_packs`로 `PackPlaceInputs::new`를 지어 `with_pack_places`로 넘긴다(S2-CGc2 보고의 7).
    - 사용자 팩 자리는 읽지 않는다.
  - `lib.rs`, `commands_part2.rs`: "S2-G10이 쓴다"라는 단계 문장을 고쳤다.
  - 크레이트에 단계 표지가 없다: `crates/hbstudio`에 `NotInThisStage`도 `이 단계에 없음`도 없다.

- **한 일: 시험** (`tests/scenario/`, 12개, 49.26의 사례 목록)
  - `joined`: `scenario_cases()`의 두 사례를 조립을 거쳐 걸음마다 돌린다.
    - 분석 전의 드러내기. 조립이 뷰를 짓는 그 `Opened`의 처리 안에서 기록을 잡는다: 기다리는 `Test` 목표가 있고, 띠는 `찾는 중`이고, 분석은 없다. 정착 뒤에는 캐럿이 그 줄의 처음에 있고 알림이 없다.
    - 정착(레지스트리 `Ready`, 지금 판의 분석이 발행되고 그려짐)과 텍스트 층의 표시.
    - 개요: 등록한 패널의 행(이름표, 깊이, 줄)과 `enter`. 캐럿이 조립을 거쳐 그 줄로 가고, 탭은 그대로 하나다.
    - 줄 옮기기의 id와 한 걸음, 붙여넣은 오류의 표시.
    - 팔레트의 `편집기: 다음 진단`과 `편집기: 이전 진단`이 캐럿을 그 표시로 옮긴다.
    - 팔레트의 `편집기: 빠른 수정`: 메뉴, 받은 수정의 한 걸음, 정착 전의 낡음, 정착 뒤 표시의 사라짐.
    - 완성: 한 글자씩 친 뒤의 이름표가 계약 25의 표와 같다. `escape` 뒤 팔레트의 `편집기: 완성 보이기`도 같은 이름표를 보인다. 받은 항목은 한 걸음이고 캐럿은 넣은 글 뒤에 있다.
    - `ctrl-s`가 쓴 바이트가 `BOOT_FINAL`, `COMPLETE_FINAL`이다.
  - `window`: UI 상태의 답을 처리하는 그 사건 안에서 주 창이 열리고, 그때 레지스트리는 아직 읽는 중이다("달라진 곳" 3).
  - `commands`
    - 넷이 그 제목으로 등록되었다: 팔레트에 제목을 치면 `Confirmed`의 id가 그 명령이다.
    - 빈 질의의 팔레트 행 수는 `COMMANDS` + `COMMANDS_PART2` + 셸의 넷이다(합, G-16).
    - 활성 문서 탭이 없으면 넷이 `쓸 수 없음(열린 문서 탭 없음)`이다.
    - 분석이 없는 조립에서도 넷이 돈다. 알림 둘은 `Warning`이다(`완성: 쓸 수 없음(분석이 이어지지 않음)`, 위젯이 거절한 빠른 수정).
    - 표시가 둘인 글에서 다음과 이전 진단의 방향, 끝에서 처음으로 도는 것.
  - `panels`
    - 배치가 패널을 적지 않으면 왼쪽은 먼저 등록된 `탐색`이다.
    - `개요`는 분석과 함께 지어졌다: `열린 문서 없음`이지 `쓸 수 없음(분석이 이어지지 않음)`이 아니다.
    - 배치가 `개요`를 적으면 왼쪽에 `개요`가 있다.
    - 팩 자리 없이 시작하면 `개요`가 없다.
  - `notices`
    - 낡은 분석에서 빠른 수정(`ctrl-.`)을 부르면 `Warning` 알림이고 글은 그대로다.
    - 키트 트리가 깊이를 거절하면 개요 패널의 `Refused`가 키트의 글로 `Warning` 알림이 된다. 손으로 지은 분석은 결정 29절의 6대로 분석 엔티티의 갱신에서 낸다.

- **한 일: 문서** (`hbstudio.md`, 결정 17절)
  - 단계 문장을 고쳤다: 머리의 상태, 49.2의 접근자 줄, 행 c2 절의 머리와 상태, 49.20의 2, 49.27의 끝, 49.28의 4.
  - 새 49.29를 더했다: 구현, 시험 표, 읽기 1~6, 시험하지 못한 것, 묻는 것 셋.

- **계획과 달라진 곳과 이유** (모두 `hbstudio.md` 49.29에 적었다)
  1. **접근자 `Assembly::outline() -> Option<Entity<OutlineView>>`를 더했다** (표면을 넓힘).
     - 49.26은 "개요의 행은 등록한 개요 패널에서 보고"라고 적었다. 이것을 공개 표면만으로 시험하려면 패널의 뷰에 닿아야 한다.
     - 셸은 등록한 패널을 내주지 않는다. 그래서 `explorer()`와 같은 꼴로 더했다.
     - 주 창이 열리기 전과 분석이 없는 조립에서는 `None`이다.
     - 행 c2의 표면에 없던 것이라 판단을 청한다(요청 1).
  2. **2부 명령의 거절 수준.** 뷰가 `perform`을 거절하면 알림 `{명령 제목}: {원인}`을 낸다.
     - 위젯의 거절(`SourceViewError::Editor(_)`, 예: 캐럿 아래에 고칠 진단이 없음)은 `Warning`이다. 같은 거절을 키는 뷰의 `Rejected`로 알리고 그것이 `Warning`이기 때문이다(49.8).
     - `UnknownDocument`는 `Error`다.
     - 1부의 `편집기: 찾기`, `편집기: 바꾸기`는 S2-G7의 읽기 17대로 `Error`로 남겼다(요청 2).
  3. **창이 먼저다의 시험 방법.**
     - 두 배경 읽기(UI 상태, 레지스트리) 중 어느 것이 먼저 끝나는지는 gpui 시험 스케줄러가 씨앗마다 정한다.
     - 처음 쓴 시험은 씨앗 0에서 통과했고, 레지스트리가 먼저 끝난 씨앗 1에서 실패했다.
     - 그래서 시험은 창이 열리기 전에 레지스트리가 `Ready`가 되면 `Registries::reload`로 다시 읽게 한다(8번까지). UI 상태 읽기보다 느린 레지스트리를 흉내 낸 것이다.
     - 이제 어느 씨앗에서도 같은 결과다. `scenario` 12개를 gpui 시험 틀의 `ITERATIONS=40`(씨앗 0~39)으로 돌려 모두 통과했다. 이 확인은 커밋에 없다.
  4. **`FixRefused`의 수준은 시험하지 못했다.**
     - 그 값(`hbs_script::FixRefusal`)을 `hbstudio`의 의존으로 지을 수 없다. `hbs_script`가 의존이 아니고, 매니페스트는 범위 밖이다.
     - 진짜 분석은 내부의 어긋남에서만 수정을 거절한다.
     - 해당 코드는 `source_notice`의 한 줄(`_ => Error`)이다.
  5. **`uses` 줄을 함께 넣는 완성 걸음은 없다**(결정 29절의 2). 시나리오는 텍스트 층과 프로필 없는 완성까지만 다룬다(결정 29절의 4).
  6. **시험에서 개요를 왼쪽 패널로 띄우는 방법.**
     - 이은 시나리오는 왼쪽의 활성 패널을 `개요`로 적은 UI 상태 파일로 시작한다(`layout_to_text`, `ui_state_to_text`). 앞 실행이 개요를 보이고 끝난 배치다.
     - 왼쪽 띠에서 패널을 바꾸는 것은 셸의 일이라 보지 않았다.

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **계획 1.2 물결 3의 이은 시나리오가 그 단계마다 시험이다.** 시험은 `scenario::joined`의 `the_boot_case_runs_through_the_assembly`와 `the_completion_case_runs_through_the_assembly`다.
   - **테스트 목표로 가기**: `reveal_before_analysis`.
   - **문자마다의 완성**: `complete`.
     - 한 글자씩 키로 친다.
     - 이름표는 `scenario_cases()`가 계약 25의 `completion_cases()`에서 참조로 얻은 것이다(OD-3).
     - 명령 `편집기: 완성 보이기`로도 본다.
   - **한 걸음에 두 줄을 넣는 `uses`**: 결정 29절의 2대로 S2-G11로 옮겼다. 그렇다고 49.29와 시험 머리에 적었다.
   - **진단의 표시, 사라짐, 낡음**: `text_marks`, `stale_before_settle`.
   - **빠른 수정**: `quick_fix`는 명령 `편집기: 빠른 수정`으로 보고, 키 `ctrl-.`는 `notices`에서 본다.
   - **개요 행과 `enter`**: `outline_rows`. 등록한 패널을 쓰고, 조립을 거친다.
   - **옮긴 줄의 id**: `move_line`.
   - **저장한 바이트**: `save`(`ctrl-s`).
   - **창이 먼저다**: `scenario::window`.
   - **변이 19개를 넣었고 모두 시험이 잡았다.** 도구와 기록은 `D:\hbstudio-wt\g1\target\s2g10\mutation\`에 있다(`summary.txt`). 원본은 되돌렸고 커밋에 없다.
     - 뷰에 분석을 주지 않음: 서비스 전체, 뷰만, 패널만.
     - 개요를 등록하지 않음, 오른쪽에 등록함, 분석 없이도 등록함.
     - 2부 명령을 등록하지 않음, 탭이 없어도 쓸 수 있게 함.
     - 다음과 이전 진단을 바꿈, 빠른 수정 명령이 완성을 부름, 완성 명령이 아무것도 하지 않음.
     - `FixStale`과 `CompletionUnavailable`을 `Error`로 둠.
     - 개요의 `Refused`를 구독하지 않음, `Error`로 둠.
     - 2부 명령의 거절을 `Error`로 둠, 명령 제목을 1부 표에서만 찾음.
     - 내비게이터의 `Requested`를 처리하지 않음.
     - 창이 레지스트리의 `Ready`를 기다림.
2. **2부의 명령 넷과 개요 패널이 등록되고 `expected_commands_part2()`와 같다.**
   - `commands::the_part2_commands_and_part1_are_every_registered_command`: fixture의 제목마다 팔레트가 그 id를 확정한다. 빈 질의의 행 수가 두 fixture 표와 셸의 넷을 합한 수다.
   - `panels`의 셋: `탐색`과 `개요`가 왼쪽에 그 차례로 있다. 팩 자리 없이 시작하면 `개요`가 없다.
3. **크레이트에 단계 표지가 없고 핵심 gate가 통과한다.**
   - `crates/hbstudio`의 `.rs`에 `NotInThisStage`와 `이 단계에 없음`이 없다.
   - gate는 PASS다. `hbstudio`의 시험 103개가 통과했다. S2-G7의 시험도 포함하며, 고치지 않았다.
4. **소유자 화면 확인표에 처음 오르는 것.** 실행 파일의 앱이 이제 2부의 앱이다. S2-G9가 그렸지만 앱에서 보이지 않던 것이 이제 보인다.
   - **왼쪽 영역**: 두 패널 `탐색`과 `개요`, 그 띠, 패널 바꾸기.
   - **개요 패널**
     - 상태 줄(`열린 문서 없음`, `찾는 중`, `개요 없음`)과 `낡음` 라벨.
     - 행의 깊이, 트리의 선택으로 보이는 캐럿의 행.
     - `enter`나 두 번 누르기로 그 줄에 가기.
   - **원문 뷰 맨 위의 진단 띠**
     - 자리, 바탕과 선, 줄 넘김, 항목마다의 아이콘과 색조, 0인 수의 색조.
     - `텍스트: 낡음`, 층마다의 `쓸 수 없음(이유)`, `std: 제품 자리(미검증)`.
   - **편집기 안의 그림**
     - 실제 분석으로 칠한 토큰 색(`.hbt`와 TOML).
     - 표시의 밑줄과 메시지 띠의 낱말(`문제`, `경고`, `풀리지 않음`, `힌트`), 편집 뒤의 낡은 표시.
   - **완성 메뉴**: 실제 항목, 메모, 옆 도움말 `제공 안 됨`. 빈 목록이 오면 앞 메뉴가 닫힌다.
   - **빠른 수정 메뉴**: 제목과 자리.
   - **들여쓰기 단위**: 4칸 파일의 `tab`, TOML의 2칸.
   - **팔레트의 명령 넷과 실제 Windows의 키**: `편집기: 완성 보이기`(`ctrl-space`), `편집기: 빠른 수정`(`ctrl-.`), `편집기: 다음 진단`(`f8`), `편집기: 이전 진단`(`shift-f8`).
   - **메시지 항목의 2부 알림과 그 `Warning` 아이콘**
     - `완성: 쓸 수 없음(…)`
     - `빠른 수정: 쓸 수 없음(분석이 낡음)`
     - `편집기: 빠른 수정: 캐럿 아래에 고칠 수 있는 진단이 없습니다`
   - **탐색에서 테스트 열기**: 첫 분석 뒤 그 테스트의 줄로 간다. 전에는 문서의 처음으로 가고 `가려는 자리가 글에 없습니다`가 떴다.
   - **설치 폴더 옆 `packs`(제품 자리)에서 읽은 레지스트리**: 그 폴더가 없을 때 띠와 완성이 보이는 모습.

## 설계 결정과 이유

- **원문 서비스는 `start`에서 한 번 짓는다.**
  - 49.23의 1("한 실행의 모든 뷰와 개요 패널에 같은 서비스")이 짓는 차례만으로 지켜진다.
  - 뷰를 지을 때마다 새로 짓는 길이 없다.
- **개요 패널은 분석이 있을 때만 등록한다.**
  - 팩 자리가 없는 조립은 1부의 조립이다(49.20의 3).
  - 등록 여부는 모델이 정하고, 따로 규칙을 두지 않는다(G-9).
- **개요의 활성에 새 길을 두지 않았다.**
  - 패널은 `Navigator::go_to`를 부른다. 기존 `NavigatorEvent::Requested` 구독이 1부처럼 문서를 열고 드러낸다(49.22의 2).
  - 그래서 문서 하나에 탭 하나라는 규칙이 그대로다.
- **2부 명령의 거절 수준은 명령 id로 가른다**(`refusal_level`). 1부의 읽기를 바꾸지 않으려는 것이다.
- **시험은 공개 표면과 시험 틀만 쓴다.** 위젯에는 행 c2가 받아들인 시험 이음매 `fixtures::widget::editor_of`로만 닿는다(메뉴를 읽을 때).
- **시험의 기다림은 `settle`과 `draw`다.**
  - 분석 전의 모습을 봐야 하는 걸음은 키만 보내고 아무것도 돌리지 않는다(`press`, `draw_now`).
  - sleep은 쓰지 않는다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G10\scope.txt base=c2b666265d236c667d9cfb1a9830b23f9500f94c; 15 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 324 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 602 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1467 files outside legacy/ (1465 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 71 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbstudio]; crate entries []; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 697 file(s) from 19 dep-info file(s); none under legacy/, every .rs file scanned; 318 compile-time read(s) of files outside their crate, each named in its source
test result: ok. 103 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.04s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 전체 기록은 `D:\hbstudio-wt\g1\target\s2g10\gate1.log`에 있다.
- `103 passed`는 `hbstudio`의 통합 시험 대상이고, 그중 12개가 이 꾸러미의 `scenario`다.
- 남은 `NotInThisStage` 71개는 다른 크레이트(작업공간의 `LayerReason` 등, S2-G11의 몫)의 것이다. `hbstudio`에는 없다.

## 계약과 다른 점, 남은 것

- **다른 점**: 위 "계획과 달라진 곳" 1~6이다.
  - 계약 문서는 결정 17절대로 단계 문장과 읽기(49.29)만 고쳤다.
  - 49.2의 표면 목록에는 접근자 줄 하나를 주석으로 더했다.
  - fixture, 시험 틀, `tests/hbstudio.rs`, 범위 밖 시험은 고치지 않았다.
- **시험하지 못한 것**
  - `FixRefused`의 `Error` 수준("달라진 곳" 4).
  - 실행 파일이 제품 팩 자리를 넘기는 것. 빌드만 한다(49.15).
  - 실제 창의 그림과 키(수용 기준 4의 목록). 소유자 확인이 필요하다.
- **남은 것**
  - `uses` 줄 걸음: S2-G11의 몫이다.
  - 레지스트리 층과 벤치 층까지 이은 앱 시나리오: 3단계 G 계약의 몫이다(결정 29절의 2, 4).

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`을 고치지 않았고, 새 외부 크레이트도 가져온 코드도 없다.

## 리드에게 요청

1. **접근자 `Assembly::outline()`을 계약 49의 표면으로 받아들일지 정해 달라**("달라진 곳" 1, `hbstudio.md` 49.29의 읽기 1).
   - 받아들이지 않으면 "개요의 행은 등록한 개요 패널에서 보고"를 공개 표면으로 볼 다른 길이 필요하다.
   - 예: 셸이 등록한 패널을 내주는 접근자.
2. **1부 편집기 명령의 위젯 거절도 `Warning`으로 맞출지 정해 달라.**
   - 대상은 `편집기: 찾기`, `편집기: 바꾸기`다.
   - 지금은 S2-G7의 읽기 17대로 `Error`이고, 2부의 넷만 `Warning`이다.
3. **[출발점]을 `ux.md`에 적을지 정해 달라.** 결정 29절의 1과 같은 묶음이다.
   - 대상: 패널 id `hbstudio.panel.outline`, 2부 알림의 수준, 2부 명령 거절의 수준.
   - 소유자 화면 확인표 1차에 수용 기준 4의 목록을 올릴지도 함께 정해 달라.
4. **`FixRefused`를 조립 수준에서 시험할 길이 필요하면 다음 계약 행에서 정해 달라.**
   - 하나: `hbs_script`를 `hbstudio`의 dev 의존에 더한다.
   - 다른 하나: `hbs_workspace`가 `FixRefusal`을 넘겨주게 계약을 바꾼다.
5. **시험 스케줄러의 씨앗.**
   - `#[gpui::test]`는 기본 씨앗 하나로 돈다. 두 배경 일의 차례에 기대는 시험은 다른 씨앗에서 깨질 수 있다.
   - 이 꾸러미의 `scenario`는 씨앗 0~39에서 확인했다.
   - 단계 끝의 전체 검사에 `ITERATIONS`를 넣을지 정해 달라.

---

파일
- `D:\hbstudio-wt\g1\crates\hbstudio\src\`: `assembly.rs`, `assembly_register.rs`, `assembly_commands.rs`, `assembly_window.rs`, `assembly_tabs.rs`, `main.rs`, `lib.rs`, `commands_part2.rs`
- `D:\hbstudio-wt\g1\crates\hbstudio\tests\scenario\`: `mod.rs`, `joined.rs`, `window.rs`, `commands.rs`, `panels.rs`, `notices.rs`
- `D:\hbstudio-wt\g1\docs\interfaces\hbstudio.md`
- gate 로그: `D:\hbstudio-wt\g1\target\s2g10\gate1.log`
- 변이 기록: `D:\hbstudio-wt\g1\target\s2g10\mutation\summary.txt`
