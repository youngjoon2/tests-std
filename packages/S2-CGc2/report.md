# S2-CGc2 보고
- rev: 14 | package: S2-CGc2 | status: done
- branch: pkg/S2-CGc2 | commit: 74ecfb77d20a427064e079a80321378b1e4a65e8 | gate: PASS

## 변경 요약

### 본문

- **커밋**
  - `74ecfb77d20a427064e079a80321378b1e4a65e8`, 메시지 `S2-CGc2: G 계약 28 뷰 몫 2부와 49 2부 (원문 뷰의 분석 연결과 개요, 조립 2부의 표면)`.
  - base는 `e0bfce4e937ccb17bd62bc4fb9f1c3c5e80ccb03`이고, 이 행은 혼자 했다.

- **한 일: `hbs_view_source` 2부의 표면** (`hbs_view_source.md` 9절)
  - `SourceServices::with_analysis` (진짜).
  - `src/tables.rs` (진짜, 순수)
    - `token_kind`, `mark_style`, `SEVERITY_LABELS`, `severity_label`
    - `QUICK_FIX_TITLES`, `quick_fix_title`, `HELP_NOT_GIVEN`
    - `offers_fix`, `finding_mark`, `completion_menu_item`, `quick_fix_menu_item`
  - `src/strip.rs` (진짜, 순수)
    - `StripItem`, `StripKind`, 규칙 `strip_items`
    - 글 함수: `layer_name`, `layer_reason_text`, `count_text`, `unavailable_text`, `stale_text`, `pack_state_word`, `pack_note_text`, `item_note`, `unsaved_inputs_text`
    - 상수: `STRIP_PENDING`, `NO_ANALYSIS`, `UNKNOWN_VALUE`, `ITEM_PACK_UNKNOWN`, `SAVED_BYTES`, `LAYER_NAMES`
  - 알림
    - `SourceNotice`에 갈래 셋: `CompletionUnavailable(CompletionUnavailable)`, `FixRefused(FixRefusal)`, `FixStale`
    - `#[non_exhaustive] CompletionUnavailable { NoAnalysis, Refused(AnalysisError) }`과 그 `Display`
  - `SourceViewFrame`에 2부 접근자 넷: `strip`, `analysis`, `freshness`, `pending_reveal`. 행 c2의 뷰는 빈 값을 준다.
  - `src/outline.rs`
    - `OutlineView`는 단계 표지다: 표지의 글을 그리고, 기록은 `OutlineState::NotInThisStage`다.
    - `OutlineFrame`, `OutlineRow`, `OutlineState`, `OutlineEvent`, `OUTLINE_*` 문구 여섯, `outline_rows` (진짜).
  - fixture `src/fixtures/scenario.rs`
    - 시나리오의 프로젝트 폴더와 제품 자리(std 팩) 파일. 바이트는 `hbs_script::fixtures`와 `hbs_catalog::fixtures`의 글이다.
    - 사례 둘(`boot`, `completion`)과 걸음 `ScenarioStep`, 손으로 쓴 끝 바이트.
    - 완성 이름표는 `hbs_plan::fixtures::completion_cases()`에서 이름으로 가져온다(베끼지 않는다).
    - 표 넷의 둘째 사본.
  - fixture `src/fixtures/widget.rs`: 시험 전용 이음매 `editor_of` (요청 3).
  - 시험 틀
    - 조합 도우미 `Harness::mark`, `commit`, `unmark`, `SourceHarness::widget` (결정 15절).
    - `support::scenario::ScenarioHarness`: 스크래치 파일, 서비스 여섯, 개요 패널이 있는 창. 조립처럼 `Opened`의 갱신 안에서 뷰를 짓고 드러낸다. 그때의 기록이 `frame_at_open`이다.
  - 시험
    - `tests/part2/`: 남은 단계 표지 넷.
    - `tests/surface/part2.rs`: 진짜인 것 전부.
    - `tests/fixture/part2.rs`: 표의 사본과 근거, 9.9의 글의 근거, 시나리오의 성질. 걸음마다의 기대를 계약 22의 병합된 함수로 다시 걷고, 완성 걸음을 계약 25의 그 경우와 견준다.
    - `tests/support/tests.rs`: 새 도우미의 시험.
  - `tests/hbs_view_source.rs`: 머리 주석을 고치고 `part2` 모듈을 더했다.

- **한 일: `hbstudio` 2부의 표면** (`hbstudio.md` 49.20~49.28)
  - `AppInputs::with_pack_places`와 `pack_places`.
  - `Models::registries()`, `analysis()`는 `Option`이다. 입력에 팩 자리가 있으면 `start`가 두 서비스를 짓는다 (진짜).
  - `src/commands_part2.rs`: `COMMANDS_PART2`와 id 넷. 등록은 S2-G10의 몫이다.
  - fixture `src/fixtures/part2.rs`: `expected_commands_part2()`.
  - 시험 틀
    - `ScratchApp::write_scenario`, `product_place`, `inputs_with_packs`.
    - `AppHarness`의 `allow(dead_code)`와 낡은 주석을 지웠다 (결정 26절).
  - 시험
    - `surface/facts.rs`: `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX`.
    - `surface/inputs.rs`, `surface/part2.rs`(모델).
    - `fixture/part2.rs`: 사본, id, `ux.md` 4.8의 제목.
    - `support/tests.rs`.

- **한 일: 문서**
  - `hbs_view_source.md`
    - 머리, 2절의 주석, 7절, 8절, 새 9절.
    - 3.3의 2: 판의 차례로 다시 썼다 (결정 15절).
    - 3.6의 3: 옛 132행을 지웠다 (결정 17절).
  - `hbstudio.md`
    - 머리, 49.1, 49.2, 49.3의 1, 49.11, 49.16, 49.19의 4.
    - 새 49.20~49.28.

- **계획과 달라진 곳과 이유** (전부는 `hbs_view_source.md` 9.13과 `hbstudio.md` 49.28에 있다)
  1. **표 넷 밖의 진짜 함수.** 띠의 규칙과 글, 표시, 메뉴의 행, 개요의 행이다. 보이는 글과 띠의 차례를 S2-G9가 지어내지 않도록 계약에 고정하고 표로 시험했다. 행 c1의 문구 함수와 같은 까닭이다.
  2. **계획이 동작만 적은 자리의 값.** `FixStale`, `CompletionUnavailable`의 모양, `OutlineState::NoAnalysis`와 그 문구, `OutlineFrame`/`OutlineRow`/`OutlineEvent`.
  3. **`has_fix`는 `FixState::Refused`에도 참이다** (`offers_fix`). 그래야 계획 5.3의 10의 `FixRefused` 알림이 나온다.
  4. **시험의 이음매 `fixtures::widget::editor_of`.**
     - 결정 15절의 도우미는 키트 틀처럼 입력 처리기의 엔티티를 부른다.
     - 그런데 뷰는 위젯을 내주지 않고(G-8), gpui 시험 플랫폼에는 공개된 입력기 입구가 없다.
     - 그래서 기능 `fixtures` 뒤의 함수 하나로 위젯을 시험 틀에 준다. "Fixture paths" 규칙상 시험만 이 이름을 부를 수 있다.
  5. **N 차선 파일의 목록.**
     - 계획 8.2의 `include_bytes!` 목록을 쓰지 않았다. 두 크레이트는 `hbs_files`(`product_place()`, `example_project()`)에 의존하지 않고, 옮겨 둔 경로를 글로 쓰면 `fixtures/README.md` 덧붙임 1에 어긋난다.
     - 대신 바이트를 주인 크레이트의 fixture 글에서 받는다.
     - `hbs_bench`도 의존에 없어 `hbstudio.toml`과 프로젝트 팩은 없다. 프로젝트 파일은 `NotFound`이고, 텍스트 층과 프로필 없는 완성에는 그것으로 족하다.
  6. **시나리오의 걸음.**
     - 계약 25의 표에 프로필 없는 `main.` 경우가 없고, S2-G11 전의 완성은 프로필 없이 묻는다. 그래서 완성은 `roles_without_a_profile`의 자리에서 친다.
     - 6.9절의 오류(`window-not-attached`)는 붙여넣는다. 한 글자씩 치면 메뉴가 뜬 동안의 `enter`가 항목을 받는다.
     - "표시가 사라짐"은 빠른 수정 뒤의 정착에서 본다.
     - `uses` 걸음은 없다 (요청 2).
  7. **조립의 두 서비스.**
     - `Models`의 두 접근자는 `Option`이다. 팩 자리가 있을 때 두 서비스를 짓는 일을 이 행이 썼다.
     - `main`은 아직 팩 자리를 주지 않는다. 그 연결은 S2-G10이 한다.
  8. **[출발점]으로 정한 값.** 9.9의 글, `QUICK_FIX_TITLES`, `Unresolved`의 모양(`Error`), 층 이름 셋, 명령 id 넷, 패널 id `hbstudio.panel.outline`, 2부 알림의 수준.

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **골격이 기능과 함께, 없이 컴파일되고 진짜인 것마다 시험이 있다.**
   - `cargo check -p hbs_view_source`가 기능 없이도, `--all-features`로도 통과했고, gate의 clippy와 tests 단계도 통과했다.
   - 진짜인 함수의 시험은 `surface/part2.rs`(두 크레이트)와 `surface/inputs.rs`, `surface/facts.rs`다.
   - fixture의 시험은 두 크레이트의 `fixture/part2.rs`다.
   - 단계 표지는 `tests/part2/`의 넷이 본다 (결정 9절).
2. **문서가 행 c2를 적고 넘어온 것이 들어 있다.**
   - `hbs_view_source.md` 9.1~9.13과 `hbstudio.md` 49.20~49.28이 근거, 표면, 동작, 글, 보장·의무·가정하면 안 되는 것, 사례 목록, 단계의 자리, 다른 곳과 묻는 것을 적는다.
   - 넘어온 것은 모두 반영했다. 예외는 `hbs_view_explorer`의 `allow`로, 범위 밖이다 (요청 5).
3. **S2-G9, S2-G10이 매니페스트, lock, 정책, fixture, 시험 틀, 문서를 고칠 필요가 없다.** 이 행은 매니페스트와 lock을 고치지 않았다. 예외는 `uses` 걸음이다 (요청 2).
4. **1부의 시험이 고치지 않은 채 통과하고 핵심 gate가 통과한다.**
   - 1부의 시험 파일은 고치지 않았다. 고친 것은 시험 틀(`support/**`)과 모듈 목록뿐이다.
   - `hbs_view_source` 71개, `hbstudio` 91개가 통과했다.
   - gate는 PASS다.

## 설계 결정과 이유

- **띠의 0.** 0은 세 층이 모두 돌았을 때만 보인다. 수는 심각도마다라서, 한 층이라도 돌지 않으면 0이 그 층을 대신 말하게 된다.
- **`now`를 모를 때.** 세 층을 낡음으로 준다.
- **완성의 포커스 (결정 17 (c)).** 글자로 띄운 요청은 위젯에 포커스가 있을 때만 답한다. 명시적 요청은 포커스와 상관없이 답한다.
- **빈 완성 목록.** 메뉴도 알림도 없다 [출발점].
- **분석 서비스 없는 뷰.** 1부의 뷰와 같고 띠도 없다. 같은 서비스로 지은 개요 패널은 `쓸 수 없음(분석이 이어지지 않음)`이다.
- **지우지 않는 표지.** S2-G8과 S2-G11이 지우는 `NotInThisStage` 갈래는 이름 부르지 않는다. 그래서 어느 쪽이 먼저 병합되어도 컴파일된다. 그 대가로 "모르는 값" 갈래는 시험하지 않았다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-CGc2\scope.txt base=e0bfce4e937ccb17bd62bc4fb9f1c3c5e80ccb03; 35 changed path(s)
[gate] Paths: 35 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 319 file(s) outside tests/ and src/fixtures/
[gate] Scans: 1437 files outside legacy/ (1435 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 134 time(s)
[gate] Selection: owners of changed files [hbs_view_source, hbstudio]; crate entries []; readers of changed files [hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers []
test result: ok. 91 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 위 "계획과 달라진 곳" 1~8.
- 시험하지 않은 것
  - "모르는 값" 갈래 둘(`layer_reason_text`, `CompletionUnavailable`).
  - `FixRefusal::NotOfThisDocument`가 실제로 나오는 길.
  - 분석이 있는 뷰와 개요 패널의 동작. 이것은 S2-G9의 본문이다.

## 의존성과 lock 변경

없음. 새 외부 크레이트도 가져온 코드도 없다.

## 리드에게 요청

1. **[출발점]의 글과 값.** 9.9의 글, `QUICK_FIX_TITLES`, `Unresolved`의 오류 모양, 층 이름 셋, `팩: 알 수 없음`, 명령과 패널의 id, 2부 알림의 수준을 `ux.md`에 적을지, 소유자 화면 확인표 1차에 올릴지.
2. **`uses` 줄을 함께 넣는 완성 걸음** (계획 1.2 물결 3, S2-G10 지시의 수용 기준 1).
   - 이 후보는 DUT 프로필에서만 나온다. 계약 25의 `a_role_without_uses`는 `EcuA`다.
   - S2-G8의 완성은 프로필 없이 묻고, 그 프로필의 바이트(`hbs_bench::fixtures`)는 두 크레이트의 의존에 없다.
   - 가능한 길:
     - (a) S2-G11 뒤의 계약 행이 프로필 사례 하나와 그 바이트를 받을 길을 더한다.
     - (b) 이 걸음을 S2-G11의 사례로 옮긴다.
     - (c) S2-G10의 수용 기준에서 뺀다.
3. **시험 이음매 `fixtures::widget::editor_of`를 받아들일지.** 받아들이지 않으면 조합 사례(결정 15절)를 원문 뷰의 수준에서 시험할 길이 없다.
4. **시나리오에 `hbstudio.toml`과 프로젝트 팩이 없다.** 레지스트리 층과 벤치 층까지 이은 시나리오가 필요하면, 두 크레이트가 예제 프로젝트를 받을 길을 다음 계약 행이 정해야 한다.
5. **`hbs_view_explorer/tests/support`의 `allow(dead_code)`** (결정 23절의 3)는 범위 밖이라 그대로 두었다.
6. **S2-G9 지시에 알릴 것.**
   - 손으로 지은 분석은 분석 엔티티의 갱신에서 사건을 내어 뷰에 준다. 이때 키와 줄 id는 연 문서의 것으로 바꾼다.
   - 단계 표지 넷의 시험이 `tests/part2/`에 있다.

---

파일
- `D:\hbstudio-wt\g2\docs\interfaces\hbs_view_source.md`
- `D:\hbstudio-wt\g2\docs\interfaces\hbstudio.md`
- `D:\hbstudio-wt\g2\crates\hbs_view_source\src\` (`tables.rs`, `strip.rs`, `outline.rs`, `fixtures\scenario.rs`, `fixtures\widget.rs`)
- `D:\hbstudio-wt\g2\crates\hbstudio\src\commands_part2.rs`
- gate 로그: `D:\hbstudio-wt\g2\target\c2\gate1.log`
