# S1-CGa 보고
- rev: 14 | package: S1-CGa | status: done
- branch: pkg/S1-CGa | commit: 41a412d737a67da254d6b2870907d477a703d732 | gate: PASS

이 파일은 주도 세션이 행마다의 마지막 메시지를 모은 것이다(에이전트의 파일 쓰기가 막혔다). 행의 순서대로다.


## 행 0

report.md 쓰기가 막혔다("Subagents should return findings as text"). 지시대로 같은 내용을 아래에 둔다. 주도 세션이 D:\hbstudio-wt\coord\packages\S1-CGa\report.md에 옮겨 주면 된다.

# S1-CGa 보고
- rev: 14 | package: S1-CGa | status: done (행 0만. 행 1a, 1b, 2는 남음)
- branch: pkg/S1-CGa | commit: 51c84816eb89ccf58e262a08672d4fb40b2cbfb2 | gate: PASS

## 변경 요약

### 행 0

- 커밋: `51c84816eb89ccf58e262a08672d4fb40b2cbfb2` (`S1-CGa: 행 0 (뼈대: 두 매니페스트의 fixtures 기능, fixture 모듈과 통합 시험 대상의 틀, gallery를 쪽으로 나눔, 새 모듈의 선언)`). 핵심 gate가 통과한 그대로 커밋했다. 작업 트리는 깨끗하다.
- 이어받은 것: 앞 에이전트가 남긴 작업 트리(커밋 없음)를 버리지 않고 끝까지 읽었다. 계획 6.1절 행 0의 항목은 모두 있었다. 빠진 것은 컴파일 오류 하나였다. `tests\support\mod.rs`의 `Harness::new`가 `outer_keys: &[&str]`를 받아 `KeyBinding::new`에 넘기는데, `KeyBinding::new`는 `'static` 문자열을 요구한다(E0521). 그래서 `&[&'static str]`로 고쳤다. `support\tests.rs`의 `probe`도 같이 고쳤다. 그 뒤 `cargo fmt --all`과 핵심 gate를 돌렸다.
- 한 일(계획 6.1절 행 0, 4.3절, 5장, 1.4절):
  - 매니페스트: `crates\hbs_ui\Cargo.toml`과 `crates\hbs_shell\Cargo.toml`에 `[features] fixtures = []`만 더했다. 의존성, dev 의존성, `[[example]] name = "gallery", test = true`는 그대로다.
  - fixture 틀:
    - `hbs_ui\src\fixtures\mod.rs`가 `cases`, `keys`, `picker`, `rows`, `text`를 선언한다. 각 파일에는 머리 주석만 있다.
    - `hbs_shell\src\fixtures\mod.rs`는 계획 4.1절대로 하위 모듈이 없고 머리 주석만 있다.
    - 두 `lib.rs`에 `#[cfg(feature = "fixtures")] pub mod fixtures;`를 넣었다.
  - 새 모듈의 선언: `hbs_ui\src\lib.rs`에 `pub mod editor; modal; picker; table; tree;`를 넣었다. 파일 `src\editor\mod.rs`, `src\modal.rs`, `src\picker.rs`, `src\table.rs`, `src\tree.rs`에는 머리 주석만 있다. `hbs_shell`은 계획 3.6절대로 평평한 배치를 유지하므로 새 모듈 파일은 행 2가 정한다.
  - 통합 시험 대상:
    - `tests\hbs_ui.rs`: 모듈 `support`, `surface`, `fixture`, `editor`, `picker`, `table`, `tree`, `modal`, `tabs`.
    - `tests\hbs_shell.rs`: 모듈 `support`, `surface`, `fixture`, `tabs`, `palette`.
    - 둘 다 `fixtures` 없이 빌드하면 `compile_error!`가 난다(선례 `hbs_text`). 모듈은 폴더와 `mod.rs`로 둔다.
    - `hbs_ui`의 `surface`와 `fixture`는 쓰는 사람별로 `editor.rs`(행 1a)와 `kit.rs`(행 1b)로 나눴다. 부품 모듈과 쓰는 사람별 파일에는 머리 주석만 있다.
  - 시험 지원 코드:
    - `hbs_ui\tests\support\mod.rs`의 `Harness`는 공개 API만 쓴다. 함수는 `new`, `draw`, `read`, `update`, `key`, `keys`, `mark`, `commit`, `unmark`, `click`, `double_click`, `drag`, `wheel`, `set_clipboard`, `clipboard`, `resize`, `fonts`, `mode`, `style`, `deactivate`, `activate`, `is_active`, `focus`, `is_focused`, `root_focus`, `bounds`다. 그 밖에 바깥 동작 계수기 `outer_actions`, 사건 기록기 `record`/`Recorder`, 명세 표 읽기 `spec_table`/`code_spans`가 있다.
    - `hbs_shell\tests\support\mod.rs`에는 같은 꼴의 `ShellHarness`(`frame`, `contains_focus` 추가), 초점을 받는 `TestView`, `record`, `spec_table`/`code_spans`가 있다.
    - 두 지원 모듈에는 자기 시험(`support\tests.rs`)이 있다.
      - 키·포인터·IME 도우미가 말한 사건을 보내는지 본다.
      - 창 크기, 글꼴, 테마, 활성, 클립보드가 바뀌는지 본다.
      - 표 읽기와 그 오류를 본다.
      - G-3의 근거 시험이 읽을 표(참고서 8.12, 9.9, 10.7절, `ux.md` 7.1절)의 머리 칸을 본다.
  - gallery:
    - `examples\gallery.rs`를 `examples\gallery\main.rs`로 옮겼다.
    - 맨 위에 kit `TabBar`로 만든 쪽 띠가 있다. 첫 쪽 `기본`은 계약 3의 gallery 그대로다.
    - 항목 파일은 여섯이다: `editor.rs`(문서 편집기), `picker.rs`(고르기 목록), `table.rs`(표), `tree.rs`(트리), `modal.rs`(확인 창), `tabs.rs`(탭).
    - 각 항목에 `pub(crate) const TITLE`과 `pub(crate) fn build(appearance, tab_base, window, cx) -> AnyView`가 있다. `main.rs`가 gallery를 만들 때 여섯을 모두 부른다. 항목 `i`는 탭 순서 `100 * (i + 1)`부터 백 개를 쓴다. `build`는 `이 단계에 없음`을 그리는 자리 view를 돌려준다.
    - 쪽 띠로 돌아가는 키는 `GalleryPage` 문맥에 묶었다. 쪽이 바뀌면 숨는 쪽의 초점을 `restore_hidden_focus`로 띠로 옮긴다.
    - `main.rs`의 `page_tests` 시험 셋:
      - 모든 쪽이 글꼴 12, 16, 24와 두 테마에서 창 안에 그려지고, 보이는 쪽만 그려진다.
      - 쪽 키가 모든 쪽에서 띠로 돌아가고, 입력 안에서도 동작하며, 조합 중에는 막힌다.
      - 쪽이 바뀌면 숨은 쪽의 초점이 띠로 간다.
    - 기존 gallery 시험 둘은 고치지 않았고 새 경로에서 통과했다.
- 계획과 달라진 곳과 이유:
  1. `crates\hbs_ui\NOTICE.md`를 고쳤다. 이 파일은 행 0의 경로 목록에는 없지만 꾸러미 `scope.txt`에는 있다(`path crates/hbs_ui/NOTICE.md`).
     - gallery를 옮기면 고지문이 없는 파일 `examples/gallery.rs`를 가리키게 된다. 그래서 표의 줄을 `examples/gallery/main.rs (moved from examples/gallery.rs)`로, T071 문단을 `examples/gallery.rs (now examples/gallery/main.rs)`로 고쳤다.
     - `tests/support/mod.rs`는 gpui `test_context.rs`와 `window.rs`의 창 없는 시험 방식을 따라 썼으므로 LC-3에 따라 줄을 더했다.
     - `hbs_shell\tests\support\mod.rs`도 같은 방식을 따랐다. 그러나 `hbs_shell\NOTICE.md`는 파일별 표 없이 그 출처(`window.rs`, `app/test_context.rs` 등)를 이미 적고 있고 범위 밖이라 고치지 않았다.
  2. `Harness::new`는 계획 4.3절의 `Harness::new(build)`보다 인자가 둘 많다. 시험 문맥 `cx`와 바깥 키 `outer_keys: &[&'static str]`다. 바깥 키는 kit의 키 보호를 설치하기 전에 `OuterAction`에 묶어야 한다. 계약 3의 호출자 의무 순서를 지키려면 하네스가 둘을 함께 받아야 한다.
  3. 셸 지원 코드에 계획 4.3절의 "`Shell` 메서드를 부르는 명령"이 없다. `Command`는 행 2가 만드는 표면이라 행 0에서는 쓸 수 없다. `TabEvent` 기록기 몫은 일반 `ShellHarness::record`가 맡는다. `TabEvent`가 생기면 그대로 쓰면 된다.
  4. gallery 자리 view의 주석이 `<부품>Error::NotInThisStage`라는 이름을 적는다. 그래서 scans가 표지를 6번 센다(`-StageEnd`가 아니면 통과한다). 자리 view가 남은 채로 단계 끝 검사를 지나지 못하게 하려는 것이다. 행 1a와 1b가 각 부품의 `NotInThisStage` 글을 그리는 골격으로 바꾼다.
- 계획 5장의 확인 문장 1~3:
  1. 성립한다. 지금의 dev 의존(hbs_ui: `gpui`의 `test-support`와 `gpui_platform`, hbs_shell: `gpui`의 `test-support`)만으로 `#[gpui::test]`를 쓰는 `tests\hbs_ui.rs`(시험 7개)와 `tests\hbs_shell.rs`(시험 4개)가 빌드되고 통과했다.
  2. 성립한다.
     - clippy 두 번(`--lib --bins --examples`, `--all-targets`)이 모듈 여섯을 가진 폴더 예제 `examples\gallery\main.rs`를 받았다.
     - tests 단계가 `unittests examples\gallery\main.rs`(기존 2개, 새 3개)를 돌렸다.
     - layers 단계가 G-2 배치로 통과했다. fixture 경로 검사 파일 61개, 크레이트마다 통합 시험 대상 하나다.
     - 다만 지금은 fixture 모듈이 비어 있어 `tests\`에서 fixture 경로를 실제로 부르는 곳이 없다. 그 경우를 gate가 받는지는 행 1과 2의 첫 사용에서 처음 확인된다.
  3. 성립한다. gate 뒤 `git diff --quiet HEAD -- Cargo.lock`에서 차이가 없었다. gate의 cargo는 모두 `--locked`로 돌았다.
- 주도 세션에 넘길 요청:
  1. gallery의 쪽 띠 키 `ctrl-alt-p`(문맥 `GalleryPage`, `main.rs`의 `PAGE_STRIP_KEY`)를 확인해 달라.
     - 이 키는 앞 에이전트가 고른 값이다. 계획 1.4절은 "자기 키 하나"라고만 하고 키를 정하지 않았다.
     - `ux.md` 7.1절, 참고서, 셸 `KEYMAP`, kit 표 어디에도 없는 키다. 개발자용 예제의 키지만 화면에 보이는 키다.
     - 바꾸려면 `main.rs`의 한 줄과 화면 안내 문구 `쪽 띠로: Ctrl+Alt+P`를 고친다. 파동 꾸러미는 `main.rs`를 고치지 못하므로 이 꾸러미 안에서 해야 한다.
  2. 행 2는 `crates\hbs_shell\tests\support\`에 "`Shell` 메서드를 부르는 명령" 도우미를 더해야 한다. S1-G2의 범위에는 `tests/support/**`가 없다.
  3. 이 꾸러미가 `crates\hbs_ui\NOTICE.md`를 고쳤다(위 1). S1-G1a에도 NOTICE.md가 범위로 주어진다. 두 꾸러미가 같은 때 돌지 않으므로 겹치지 않는다.

## 수용 기준별 근거
행 0이 닫는 기준은 다음과 같다. 나머지는 행 1과 2가 닫는다.
- 기준 1: 핵심 gate PASS.
- 기준 5: 기존 시험을 고치지 않고 통과했다(hbs_ui 단위 113개, hbs_shell 단위 11개, gallery 기존 2개).
- 기준 7: 확인 문장 1~3(위).
- 기준 9: scans 통과.

## 설계 결정과 이유
행 0: 위 "계획과 달라진 곳과 이유"를 본다.

## gate 출력

행 0: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt`. 돌린 작업 트리는 커밋 직전 상태이고 커밋 51c84816eb89ccf58e262a08672d4fb40b2cbfb2와 같다.

```text
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt base=24cae12df93d81fb5f2f09f8d4ddf1ef0437fc1e; 47 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 47 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 61 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 201 files outside legacy/ (201 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 6 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 182 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
행 0은 `docs\interfaces\hbs_ui.md`와 `hbs_shell.md`를 고치지 않았다(행 1과 2의 몫). 부품 표면, fixture 값, 부품 시험은 비어 있고 행 1a, 1b, 2가 채운다.

## 의존성과 lock 변경
없음. 두 매니페스트에 `fixtures` 기능만 더했다. `Cargo.lock`은 바뀌지 않았다.

## 리드에게 요청
행 0: "변경 요약 > 행 0 > 주도 세션에 넘길 요청"의 세 가지.


## 행 1

report.md에 쓰는 것이 막혀서("Subagents should return findings as text"), 넣을 내용을 아래에 그대로 둔다. D:\hbstudio-wt\coord\packages\S1-CGa\report.md는 아직 없다. 주도 세션이 아래를 그 파일에 넣어야 한다(AGENTS.md 8절 형식).

# S1-CGa 보고
- rev: 14 | package: S1-CGa | status: done (행 1까지. 행 1의 `hbs_ui.md` 문서 작업과 행 2는 남음)
- branch: pkg/S1-CGa | commit: 2500602477f73bfbd3419263edc2d8e0de635f2d | gate: PASS

## 변경 요약

### 행 0
- 커밋 51c8481. 행 0은 이 파일이 생기기 전에 닫혔고, 이 소절은 행 0을 닫은 에이전트가 쓴다.

### 행 1
- 커밋: `2500602477f73bfbd3419263edc2d8e0de635f2d` (부모 51c8481, 행 0)
  - 바뀐 파일은 27개이고 모두 1a·1b의 경로 안이다. 행을 닫으며 그 밖의 경로는 고치지 않았다.
  - 작업 트리는 깨끗하다.
- 핵심 gate: PASS
  - 처음 돌렸을 때는 시험 하나가 실패했다(아래 "행을 닫으며 고친 것" 1).
  - 고친 뒤 다시 돌려 통과했고, 통과한 상태 그대로 커밋했다.

#### 1a_editor가 한 일
- `src/editor/mod.rs`: 계획 3.1의 표면 전부
  - 동작하는 것: 상수, 값 타입, `EDITOR_KEYMAP`(56줄), `FIND_BAR_KEYMAP`(12줄), 고정 문구 상수, `EditorOptions::new`, `EditorError`의 Display, `Selection`, `DocumentEditor::new`와 접근자, `Focusable`, `find_count_text`
  - `S` 메서드 7개는 `Err(NotInThisStage)`를 돌려준다.
  - render는 그 글 하나만 그린다.
  - 입력 처리기는 G-1대로다. 질의는 `None`을 돌려주고, 바꾸는 두 메서드는 `Rejected(NotInThisStage)`를 낸다.
- `src/fixtures/text.rs`: `PlainText`, `split_lines`, `RecordingHost`, `HostCall`, `valid_offset`, `changed_range`, `BOM`
- `src/fixtures/cases.rs`: `editor_cases()` 193개(14묶음), `utf16_reject_cases()` 6개, 모듈 문서의 재생 절차
- `src/fixtures/keys.rs`: 두 키 표와 문구의 손 사본. 근거는 `Evidence::{Zed{action,context}, Ours}`.
- 시험
  - `tests/surface/editor.rs`: real 함수마다 하나, 확인할 문장 4의 탐침 둘
  - `tests/fixture/editor.rs`: G-3 사본 시험 셋, 근거 시험(참고서 8.12, `ux.md` 7.1), fixture의 표 시험, 사례끼리 맞는지
  - `tests/editor/mod.rs`: `S` 메서드마다 하나, 입력 처리기, 그리기의 자리표시 시험
- `examples/gallery/editor.rs`: 쪽 안의 `DocumentEditor`가 골격 글을 그린다. 견본 글은 파일 안에서 만든다.

#### 1b_kit이 한 일
- `src/picker.rs`: 계획 3.2의 표면
  - 동작하는 것: `PickerItem::new`, `PickerError`의 Display, `PICKER_KEYMAP`, `Picker::new`, `input`, `active_index`, `frame`, `Focusable`, 대조기 `match_label`
  - `set_items`와 render는 stub이다.
- `src/table.rs`, `src/tree.rs`
  - 동작하는 것: 값 검증 `TableColumns::new`, 생성자, 접근자, `frame`
  - `set_row_count`, `set_rows`, `select`, render는 stub이다.
- `src/modal.rs`
  - 동작하는 것: `ModalSpec::new`와 접근자, `Modal::new`, `spec`, `frame`, `overlay_layer`
  - render는 stub이다.
- `src/tabs.rs`(넓힘)
  - 더한 것: `TabItem`, `TabSelectCause`, `TabSelected.cause`, `TabCloseRequested`, `TabFrame`, `TabStripFrame`, `TabItemError`, 상수 둘, `items()`, `frame()`, `set_selected()`
  - 선택의 원인은 지금 정확히 나간다.
  - `set_items`는 stub이다.
- fixture
  - `src/fixtures/picker.rs`: 키 표 사본, `match_cases()` 21개, `order_cases()` 7개
  - `src/fixtures/rows.rs`: 트리 행, 표 열, 모달 내용, 탭 항목 12개, 문구
- 시험
  - `tests/fixture/kit.rs` 15개: G-3 사본과 근거. 참고서 10.7과 `ux.md` 2.1.1·2.1.2·3절을 읽는다.
  - `tests/surface/kit.rs` 22개
  - 부품 폴더 다섯의 stub 시험
- `examples/gallery/{picker,table,tree,modal,tabs}.rs`: 실제 부품을 만들고 stub 글을 그린다.

#### 행을 닫으며 고친 것
1. **`fixtures::rows::tree_rows_valid`의 행 순서 (1b)**
   - 문제: 함수 문서와 fixture 시험은 "두 단계 뒤로 물러나는 행"을 요구한다. 그런데 행의 깊이가 0,1,2,2,1,1,0,0이라 그런 곳이 없었다. 그래서 gate에서 `fixture::kit::the_valid_tree_rows_break_no_rule_and_show_every_kind_of_row`가 실패했다(`a step back of two levels`).
   - 고친 것: 같은 행들의 순서만 바꿨다. 새 순서는 `bench` → `bench/link` → `bench/readme` → `bench/power` → `voltage` → `limit` → `profiles` → `notes`다. 깊이는 0,1,1,1,2,2,0,0이 되어 2에서 0으로 물러나는 곳이 생긴다.
   - 바꾸지 않은 것: 행의 id, 이름, 펼침, 덧붙임. 이 fixture를 행 번호로 읽는 시험은 없다.
2. **단계 표지 `NotInThisStage`를 웨이브가 고칠 수 없는 파일에서 뺐다 (1a)**
   - 뺀 곳
     - `src/fixtures/keys.rs`: `EditorStrings.not_in_this_stage` 필드와 그 문서 주석
     - `tests/fixture/editor.rs`: 그 대조와, 그래서 쓰지 않게 된 `EditorError` import
     - `tests/surface/editor.rs`: 오류 목록의 항목과 `texts[10]` 단언
   - 이유: 계획 G-1과 6.2에서 S1-G1a는 `EditorError::NotInThisStage`를 지운다. 그런데 `src/fixtures/**`, `tests/surface/**`, `tests/fixture/**`는 S1-G1a의 범위 밖이다(4.3 "surface, fixture and support stay as they are").
     - 그대로 두면 S1-G1a가 변형을 지우는 순간 이 시험들이 컴파일되지 않는다. S1-G1a는 그 파일을 고칠 수도 없다(수용 8).
     - `-StageEnd` 검사도 이 파일들의 표지를 계속 잡는다.
   - 옮긴 것: "이 단계에 없음" 글의 시험을 웨이브가 바꾸는 `tests/editor/mod.rs`의 `set_source_is_not_in_this_stage`에 한 줄로 넣었다. picker, table, tree, modal, tabs의 stub 시험과 같은 방식이다.
   - 고친 뒤의 상태: 다음 파일에는 `NotInThisStage`도 "이 단계에 없음"도 없다. 1b는 처음부터 그렇게 썼다.
     - `src/fixtures`, `tests/surface`, `tests/fixture`, `tests/support`
     - `tests/hbs_ui.rs`, `examples/gallery/main.rs`
3. `cargo fmt --all`을 돌렸다.

#### 계획과 달라진 곳과 이유 (단위 보고에서)

1a
1. `EditorSource`에 기본 구현이 있는 `is_empty()`를 더했다. clippy의 `len_without_is_empty` 때문이다.
2. 문구 상수 14개와 `find_count_text(active, total, complete)`를 더했다. G-3은 보이는 문구마다 `pub const`를 요구하는데 3.1에는 그 이름이 없다.
3. `EditorCase`에 필드 다섯을 더했다: `clipboard`, `composition`, `finds`, `find_status`, `replaces`. 계획의 필드로는 잘라내기·복사, 조합, 찾기 사례를 적을 수 없다.
4. `Step`과 host를 넓혔다.
   - `Step`에 `Answer{ranges, complete}`와 `OwnerEdit{edits, kind, selection_after}`를 더했다.
   - 기대 호출의 타입은 `HostCall::{Edit, History}`다. 거부된 요청도 `applied:false`로 기록한다.
   - host에 `set_text`, `apply_edit`, `apply_history`, `source`, `bytes`를 더했다.
5. 재생 절차를 정했다(cases.rs 모듈 문서).
   - 사례마다 새 `TestAppContext`를 쓴다.
   - 포커스를 둔 뒤 `set_selection`을 부른다.
   - 단계마다 한 프레임을 그리고 `simulate_next_frame`을 부른다.
6. `DocumentEditor`의 `options`와 `host` 필드에 `#[expect(dead_code, reason=...)]`를 붙였다. 본문이 그 필드를 읽게 되면 expect가 채워지지 않으므로 S1-G1a가 이 줄을 지우게 된다.
7. 골격의 `caret_bounds`는 늘 `None`이다. "그리지 않은 줄은 None"이라는 계약과 맞다.
8. 1a가 정한 세부
   - `generation()`은 `new`에서 0이다.
   - `new`는 캐럿을 첫 자리에 둔다. BOM이 있으면 3이다.
   - `EditorOptions::new`는 들여쓰기 폭 1..=8을 받는다. 주석 글머리는 비지 않아야 하고 공백·제어 문자가 없어야 한다.
   - `EditorError`의 문구는 1a가 썼다.

1b
1. **넘김 컨트롤의 포커스를 바꿨다.** 계약 3의 동작을 바꾼 것이라 아래 요청 B1이다.
   - 계획 3.5는 "focus as today"라고 적는다. 그런데 지금 키트는 넘긴 뒤 포커스를 띠로 옮긴다.
   - 이것은 3.6의 포커스 표("Paging: stays on the paging control")와 맞지 않는다. 그래서 `Paging`이면 포커스를 옮기지 않게 했다.
   - 기존 탭 시험 셋은 통과한다(gate에서 확인).
2. `PICKER_SEARCHING = "찾는 중"`을 더했다(G-3).
3. Table과 Tree에 `EventEmitter`, `Focusable`, `Render` 구현을 더했다. 3.3의 코드 블록에는 빠져 있다.
4. 골격 필드에 `#[expect(dead_code, reason = …)]`를 붙였다. Tree에는 `rows` 필드를 두지 않았다.
5. 빈 글의 규칙(`EmptyTitle`, `EmptyLabel`, `EmptyText`)은 "비었거나 공백뿐"이다. 콤보박스의 `MissingDisabledReason`과 같은 규칙이다.
6. `match_label`의 Scattered는 이웃한 글자의 범위를 하나로 합친다.
7. `overlay_layer`의 모양
   - 상자: `elevated_surface.background`, 1 DIP 테두리
   - 자리: 위에서 2rem. 우리가 정한 값이다.
   - 호스트: `relative` 뿌리의 마지막 자식으로 둔다. `deferred`는 쓰지 않는다.
8. `TabFrame.bounds`는 테두리 1 DIP 안쪽 경계일 수 있다. 확인하지 않았다.
9. `Picker::new`의 자리표시가 줄바꿈을 가지면 `Rejected`를 낸다. 그런데 생성자 안이라 받을 구독자가 없다(요청 B2).
10. `TabCloseRequested`, `ModalChosen`, `TableEvent`에는 `Copy`가 없다. 계획의 기본 derive를 따랐다.

#### 주도 세션에 넘길 요청 (행 1)

1a
- A1. 편집 규칙이 하나로 정하지 않아 `editor_cases()`에 사례를 넣지 않은 곳이 13가지다. 정해 주면 사례를 더할 수 있다.
  1. 선택이 빈 `Tab`의 `EditKind`가 Typing인지 Indent인지
  2. `MoveLinesUp/Down` 요청의 edits 모양
  3. 더블클릭, `FindNext/Previous`, `SelectAll`의 선택 방향
  4. 비어 있지 않은 선택에서 `left`·`right`가 끝으로 접히는지
  5. 첫 줄의 up, 끝 줄의 down, 쪽 크기
  6. 바꿀 것이 없을 때 빈 edits 요청을 보내는지
  7. 공백뿐인 줄이 "빈 줄"인지
  8. 주인 호출이 `Err`일 때 `Rejected`도 내는지
  9. `set_find_matches`의 나쁜 범위가 어느 오류인지
  10. 편집 지점과 같은 선택 끝이 주석·내어쓰기에서 앞인지 뒤인지
  11. 줄 경계가 아닌 캐럿에서 낱말 지우기가 줄을 넘는지
  12. 글에서 누른 `ctrl-h`가 검색어를 채우는지
  13. 빈 검색어의 상태 문구
- A2. 사례 모양으로 적을 수 없어 S1-G1a의 `tests/editor`로 넘기는 것
  - 조합 중의 SelectionChanged
  - 바깥 동작 수
  - 후보 창 자리
  - 조합 넘김
  - `utf16_reject_cases`를 두 입력에 돌리는 표 시험
  - `TooManyMatches`와 늦은 답의 `Ok(false)`
- A3. 1a가 정한 세부의 승인: generation 0, 첫 캐럿, `EditorOptions` 규칙, `EditorError` 문구, 찾기 칸의 `tab_index`
- A4. decisions.md 4절의 정정: minimap, sticky scroll, 상대 줄 번호는 Zed에서도 기본으로 꺼져 있다.

1b
- B1. **[계약 3의 동작] 넘김 뒤 포커스.** 3.5("as today")와 3.6("stays on the paging control") 가운데 어느 것을 따를지 정해 달라. 지금 가지는 3.6을 따른다.
- B2. **[계약] `Picker::new`의 자리표시 인자.** 둘 중 하나를 정해 달라.
  - 인자를 빼고 호출자가 `input().set_placeholder`로 넣는다.
  - 지금처럼 두고 "한 줄" 의무를 문서에 적는다.
- B3. **[계약] 팔레트 순서의 "첫 일치가 시작하는 자리"의 단위.**
  - 바이트인지 스칼라인지 정해야 한다. S1-G2 전에 필요하다.
  - 지금 `order_cases`에는 두 읽기의 답이 같은 사례만 있다.
- B4. "바깥 누르기로 팔레트 닫기"(S1-G2)를 알릴 갈고리가 없다. `overlay_layer`는 아래를 막기만 한다.
- B5. NOTICE.md에 줄 하나: `| src/modal.rs | crates/gpui/src/elements/div.rs |`(겹침 층의 occlusion API)

공통
- C1. 근거 타입이 둘이다.
  - `fixtures::keys::Evidence`(1a)와 `fixtures::picker::Evidence`(1b). 모양은 같다(`Zed{action, context}`, `Ours`).
  - 합치는 일은 이 계약 꾸러미 안에서만 할 수 있다. 웨이브는 `src/fixtures`를 고치지 못한다.
  - 행을 닫으며 합치지 않았다. 둘 다 계획 밖의 이름이라 어느 쪽으로 합칠지는 주도 세션이 정한다.
- C2. 이 행의 `hbs_ui.md` 문서 작업(6.1의 "then `hbs_ui.md`")은 아직 하지 않았다. 문서에 적을 내용(보장, 가정하면 안 되는 것, 호출자의 의무, 고칠 기존 문장, Zed와 다른 점, [출발점])은 두 단위 보고에 있다.

## 수용 기준별 근거
- 1(핵심 gate): 행 1 커밋에서 PASS다(아래 "gate 출력").
- 4(키 표의 두 시험): gate에서 통과했다.
  - 편집기
    - `fixture::editor::the_editor_keymap_equals_its_hand_written_copy`
    - `the_find_bar_keymap_equals_its_hand_written_copy`
    - `the_editor_strings_equal_their_hand_written_copy`
    - `every_key_row_that_names_a_zed_binding_is_a_row_of_reference_8_12`
    - `no_editor_key_is_a_key_of_ux_7_1_except_the_tab_row_that_names_the_editor`
  - picker
    - `fixture::kit::the_picker_keymap_equals_its_hand_written_copy`
    - `every_picker_key_with_zed_evidence_is_that_row_of_reference_10_7`
- 5(기존 시험): `hbs_ui` lib 113개, `hbs_shell` lib 11개, gallery 5개가 통과했다.
  - 기존 탭 시험 `tabs::tests::*`도 여기에 들어 있다.
  - 행 1이 바꾼 기존 시험은 없다.
- 6(`NotInThisStage`의 자리)
  - 있는 곳: 부품 소스(`editor/mod.rs`, `picker.rs`, `table.rs`, `tree.rs`, `modal.rs`, `tabs.rs`), 부품 시험 폴더, gallery 항목 파일
  - 웨이브가 고칠 수 없는 파일에는 없다(위 "행을 닫으며 고친 것" 2).
- 7(확인할 문장)
  - 문장 4가 맞다는 것을 확인했다. 탐침 `surface::editor::a_capture_listener_around_a_text_input_sees_enter_first`와 `a_capture_listener_that_takes_enter_keeps_it_from_the_text_input`가 gate에서 통과했다. 캡처 단계 리스너가 `TextInput`보다 `enter`를 먼저 보고, 전파를 멈추면 키가 필드에 닿지 않는다.
  - 문장 1~3은 행 0의 몫이다.
  - 이 행은 `Cargo.lock`과 매니페스트를 바꾸지 않았다(`--locked` 통과).
- 9(scans): 통과했다.
- 2, 3, 8: 행 1의 `hbs_ui.md`와 행 2가 끝난 뒤에 판정한다.

## 설계 결정과 이유
- 위 "계획과 달라진 곳과 이유"와 "행을 닫으며 고친 것"에 있다.

## gate 출력

### 행 1
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt base=24cae12df93d81fb5f2f09f8d4ddf1ef0437fc1e; 48 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 48 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 61 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 201 files outside legacy/ (201 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 61 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 182 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
     Running unittests src\lib.rs (target\debug\deps\hbs_shell-310248d56738dff4.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
     Running tests\hbs_shell.rs (target\debug\deps\hbs_shell-2c2851988df65a63.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
     Running unittests src\lib.rs (target\debug\deps\hbs_ui-44c3a0d3b55c08bf.exe)
test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
     Running tests\hbs_ui.rs (target\debug\deps\hbs_ui-5ba37d738c067a85.exe)
test result: ok. 94 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running unittests examples\gallery\main.rs (target\debug\examples\gallery-741050f32080c929.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
   Doc-tests hbs_shell
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_ui
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 남은 일: 행 1의 `hbs_ui.md` 문서 작업, 행 2(셸)
- 확인하지 못한 것(소유자 확인 필요)
  - 실제 창의 모양
  - gallery 실행. 빌드와 창 없는 시험만 했다.
  - `TabFrame.bounds`가 padding box 기준인지
- 1a는 사례의 기대 선택값이 규칙에 맞는지를 손으로만 확인했다. 계획 6.1대로 검토자가 사례 표본을 규칙에서 다시 계산하기 바란다.

## 의존성과 lock 변경
- 없음. 행 1은 매니페스트와 `Cargo.lock`을 고치지 않았다.

## 리드에게 요청
- 위 "주도 세션에 넘길 요청 (행 1)"의 A1~A4, B1~B5, C1~C2


## 행 1 문서

I added contract 46's sections to `docs\interfaces\hbs_ui.md` and fixed the old sentences that plan 6.1 lists. The core gate passed and everything is committed as `e66926aa102eed43048755ec78278664d41099f9`. I could not write `D:\hbstudio-wt\coord\packages\S1-CGa\report.md`: the tool refused the file write, so the subsection follows below. That file did not exist, so there was no "행 1" subsection with the handover notes from the two row-1 units. I wrote the document from the committed skeleton, the fixtures, the plan and decisions.md.

### 행 1 문서 (report.md의 "변경 요약"에 넣을 소절)

- **커밋:** `e66926aa102eed43048755ec78278664d41099f9`. 부모는 `2500602`(행 1)다. 바꾼 파일은 `docs/interfaces/hbs_ui.md` 하나이고 코드는 고치지 않았다.

**한 일**

- **새 절.** 문서 끝에 "계약 46 추가: 문서 편집기와 키트 부품"(46.1~46.23절)을 더했다.
  - 편집기의 절이 먼저다(46.3~46.15). 표면, 글의 주인과 편집의 길, 줄과 위치, 두 키 표와 줄마다의 근거, 키 보호와 Tab, 편집 규칙, 마우스, 밖에서 온 글과 주인의 편집, IME와 하나의 입력 핵, 찾기와 바꾸기와 고정 문구, 그리기와 `EditorFrame`을 적었다. 이어서 보장, 호출자의 의무, 가정하면 안 되는 것, Zed의 본보기와 차이, 이 단계에 없는 것과 그것을 넓히는 계약을 적었다.
  - 그다음이 키트 부품이다: 46.16 picker, 46.17 표, 46.18 트리, 46.19 모달과 겹침 층, 46.20 탭 막대 넓힘. 부품마다 같은 다섯 항목을 적었다.
  - 그 밖의 절: 46.1 공통 규칙, 46.2 골격 표(동작하는 것과 "이 단계에 없음"을 돌려주는 것), 46.21 fixture·통합 시험 대상·견본, 46.22 접점 4.3 대조, 46.23 계획보다 더 정한 것과 정하지 않은 것.
- **계획 6.1절의 기존 문장 고침.**
  - 표면 표: 계약 46의 부품 줄 여섯을 더하고 `TabBar` 줄을 넓혔다.
  - 조합 키를 소비하지 않는다는 문장: 편집기와 찾기 막대의 예외를 더했다.
  - "이번 표면은 탭 닫기를 제공하지 않는다": 닫기 요청은 있고, 지우는 것은 호스트이고, 닫는 키는 키트에 없다고 고쳤다.
  - `input_buffer.rs`를 쓰는 부품: 편집기를 셋째로 더했다.
  - 견본 경로: `gallery.rs` 여섯 곳을 `examples/gallery/main.rs`의 쪽 `기본`으로 바꿨다.
- **Tab 줄 고침(GD-6).** 키보드 표의 창 내용 줄, `FocusRegion`의 순환 문장, 조합 중 Tab의 이전 경로를 고쳤다. 편집기와 picker에서 조합 중 Tab은 확정만 하고 포커스는 그대로다. `TextArea`의 Tab 줄은 `ux.md` 4.2대로 두었다.
- **decisions.md 4절.**
  - minimap, sticky scroll, 상대 줄 번호는 Zed에서도 기본으로 꺼져 있다고 적었다(46.14).
  - 빠진 키 묶음(`ctrl-shift-s`, `ctrl-k s`, `ctrl-k ctrl-shift-s`, `ctrl-shift-w`, `ctrl-q`, `ctrl-e`)은 셸의 것이라 46.20에서 `hbs_shell.md`와 `ux.md` 2.1.1을 가리켰다.
  - picker의 차이는 `ux.md` 2.1.2의 목록을 그대로 썼다(46.16).
  - 탭 띠의 예외는 결정의 낱말 그대로 적었다(46.20).
- **키 표 대조.** 46.6의 두 표와 46.16의 picker 키 표는 fixture 사본(`fixtures::keys`, `fixtures::picker`)의 줄과 근거에 맞췄다.

**계획과 달라진 곳과 이유**

문서가 계획의 글자 대신 골격을 따른 곳이 넷이다(46.23에 적었다).

1. **넘김 컨트롤의 포커스.** 탭의 넘김 컨트롤로 선택이 바뀌면 포커스가 그 컨트롤에 남는다. 계약 3에서는 막대로 갔으니 계약 3의 동작이 바뀐 것이다.
   - `tabs.rs`와 시험 `a_selection_names_its_cause_and_paging_keeps_its_focus`가 이렇게 하고, 계획 3.6의 포커스 표도 같다.
   - 계획 3.5는 "focus as today"라고 적는다.
2. **주석 글머리.** `EditorOptions::new`는 공백이나 제어 문자가 든 주석 글머리도 거절한다.
3. **"비었음".** 표의 제목, 트리의 이름, 모달의 글, 탭의 이름에서 공백뿐인 글도 비었다고 본다.
4. **계획에 없던 표면.** `EditorSource::is_empty`, `find_count_text`, `FIND_LOWER_BOUND_SUFFIX`, `PICKER_SEARCHING`.

또 계획 2.6의 "adds NoAction in HbsEditor for the other rows"를 표 1의 모든 줄로 읽었다(46.6). 그러면 막대가 없을 때 위젯이 소비하지 않는 `f3`, `shift-f3`, `alt-c`도 글에 포커스가 있는 동안 앱 바인딩에 닿지 않는다. 계획 3.1은 `escape`만 따로 이름을 든다.

**문서와 골격이 어긋나는 곳:** 위 넷 말고는 없다.

**주도 세션에 넘길 요청**

1. **46.23의 "정하지 않은 것" 여섯을 정해 주기 바란다.** 구현 꾸러미는 문서를 고칠 수 없다. 그래서 S1-G1a와 S1-G1b가 시작하기 전에 정해야 지어내지 않는다.
   - 찾기의 답과 위치 인자에서 결함마다 받는 오류 갈래. 정해진 것은 `Overlap`과 `TooManyMatches`뿐이다.
   - 주인의 `edit`가 거부됐을 때 `edit`가 돌려주는 값.
   - picker, 표, 트리의 행 높이와 여백.
   - 표의 행 누르기와 휠.
   - 모달의 `tab`과 화살표가 끝 답에서 처음으로 도는지.
   - 빈 선택 `Tab`이 보내는 요청의 `EditKind`와, 그 요청이 `continues`의 묶음에 드는지.
2. **위 "골격을 따른 곳" 넷을 확인해 주기 바란다.** 특히 1번은 계약 3의 동작을 바꾼다.
3. **`editor_cases()`의 빈 사례.** 계획 4.1과 1.3이 든 사례 가운데 다음이 없다.
   - 줄 옮기기(`alt-up`, `alt-down`, `MoveLines`): 사례가 하나도 없다.
   - 두 번 누르기(`DoubleClick`), 빈 선택의 `tab`, 조합 중 붙여넣기.
   - 편집기와 찾기 칸 사이의 조합 넘김, 맞지 않는 `Replaced` 쌍, 낡은 `edit`.

   `cases.rs`의 머리 문서는 "the contract report names each such gap"라고 적지만 그 보고가 없다. 행 1a의 의도인지, 사례를 더해야 하는지 판단이 필요하다. 줄 옮기기와 빈 선택 `tab`은 요청 1의 열린 점과 이어질 수 있다.
4. **행 0과 행 1의 기록.** `report.md`가 없어서 그 두 행의 gate 출력과 커밋, 계획 5장 "확인할 문장" 1~4의 확인 결과가 기록되어 있지 않다. 수용 기준 7을 보이려면 그것이 필요하다.

### gate 출력 (요약부 원문)

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 182 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌렸고 바뀐 것은 없었다.
- 의존성과 lock 변경: 없다(문서만 바꿨다).
- 남은 것: 행 2(`hbs_shell`의 표면, fixture, 시험, `hbs_shell.md`).


## 행 2

On "왤케오래걸려?" (why is it taking so long): row 2 is done. Most of the time went into reading the plan (175 KB), `ux.md` and the reference, and writing the palette cases by hand. The gpui gate itself took a few minutes and passed on the first run. It ran a second time only because I had to move one test so that S1-G2 can finish inside its own scope.

The file write to report.md was blocked ("Subagents should return findings as text"). So the report.md contents are below, as the instructions say. report.md did not exist yet, so this is written in the AGENTS.md section 8 format.

# S1-CGa 보고
- rev: 14 | package: S1-CGa | status: done (행 2) | blocked: 없음
- branch: pkg/S1-CGa | commit: 41a412d737a67da254d6b2870907d477a703d732 (행 2) | gate: PASS

행 0과 행 1의 커밋은 51c8481(행 0), 2500602와 e66926a(행 1)이다. 그 보고는 이 내용에 없다.

## 변경 요약

### 행 2

- **커밋:** `41a412d737a67da254d6b2870907d477a703d732`, `S1-CGa: 행 2 (계약 46의 hbs_shell 표면: 가운데 띠의 문서 탭, 닫기 확인, 명령 팔레트와 명령 등록, 키 열 줄)`.
  - 바꾼 경로는 `crates/hbs_shell/src/**`, `crates/hbs_shell/tests/**`, `docs/interfaces/hbs_shell.md`뿐이다.
  - `Cargo.lock`은 그대로다. 작업 트리는 깨끗하다.
- **키.**
  - `KEYMAP`이 10줄이 되었다(계획 3.6의 차례).
  - `ShellAction`과 gpui 동작에 `TogglePalette`, `SaveTab`, `CloseTab`, `NextTab`, `PreviousTab`을 더했다.
  - `install_keymap`은 열 키를 모두 문맥 `Shell`에 묶는다.
  - 바꾼 기존 시험은 하나다. `src/tests.rs`의 `fixed_keymap_cannot_bind_reserved_keys`가 단언하는 줄 수를 3에서 10으로 고쳤다.
- **명령**(`src/command.rs`, 새 파일).
  - `CommandContext`, `Availability`, `Command::new`, `available_when`, `ShellError`(`Display` 포함), `COMMAND_TAB_*` 넷, 고정 문구 상수를 더했다.
  - `Registry::add_command`(`src/registry.rs`): 빈 ID나 제목은 `EmptyName`이다. 이미 있는 ID와 셸의 명령 넷의 ID는 `DuplicateId`다.
- **문서 탭**(`src/document_tab.rs`, 새 파일).
  - `TabId`: 공백뿐이면 `None`이다.
  - `DocumentTab`: 만드는 값이다. 보기를 붙들고 포커스 handle을 받아 둔다.
  - `TabInfo`, `TabError`(`Display` 포함), `TabEvent`, 닫기 확인의 문구 상수와 `unsaved_confirm_message`를 더했다.
- **셸**(`src/shell.rs`).
  - `ShellOverlay`와 `EventEmitter<TabEvent>`를 더했다.
  - 실제로 동작하는 접근자: `tabs`(`Arc<[TabInfo]>`), `active_tab`, `overlay`, `palette`, `confirmation`.
  - 골격 메서드 여덟: 탭 메서드 여섯은 `Err(TabError::NotInThisStage)`, `toggle_palette`와 `run_command`는 `Err(ShellError::NotInThisStage)`를 돌려준다.
  - `ShellFrame`에 `tabs`, `active_tab`, `overlay`를 더했다. render는 handle만 복제한다.
  - `TabSelected` 처리기는 `let TabSelected { index, cause: _ } = *event;`로 새 필드를 읽는다.
  - 메뉴 콜백은 `window.defer`로 미뤄서 부른다(GD-30).
- **fixture**(`src/fixtures/`).
  - `expected_keymap()`: 열 줄. 근거는 `Evidence::Zed { section, action, context }` 또는 `Ours`다.
  - `expected_strings()`, `expected_unsaved_confirm(title)`.
  - `palette_cases()`: 손으로 계산한 10사례. 바이트 위치는 주석에 적었다.
- **시험**(`tests/`).
  - `fixture`: G-3 사본 대조, 참고서 §9.9·§10.7과의 근거 대조, `ux.md` 7.1에 키가 있고 근거 칸이 맞는지, 문구와 `ux.md` 2.1.1·2.1.2의 대조, 팔레트 사례의 성질. 성질은 시험 대상 코드 없이 시험 안의 작은 규칙으로 본다.
  - `surface`: 키맵 등록, 값 타입, 오류 문구, 명령 등록, 아무것도 열지 않은 셸, `DocumentTab`이 보기를 붙드는지, 미루는 메뉴 콜백. 메뉴 콜백 시험은 셸을 갱신하므로 미루지 않으면 panic한다.
  - `tabs`, `palette`: 골격 메서드마다 하나("이 단계에 없음"이고 아무것도 바뀌지 않는다).
  - `support`에 `ShellSlot`과 `shell_command`를 더했다.
- **문서**(`docs/interfaces/hbs_shell.md`).
  - 계획 6.1이 나열한 기존 문장을 고쳤다.
    - 표면 표.
    - 고정 키 표: 일곱 키를 더하고, `Tab / Shift+Tab` 줄에 `ux.md` 7.1과 같은 말로 예외를 적었다.
    - 배치 상태 값: 문서 탭은 들어가지 않고, `active_panel`은 마지막 등록 패널을 가리킨다.
    - 등록 통로의 문장: 그대로 두고 "탭과 명령은 조립부의 것"을 더했다.
    - "가정하면 안 되는 것".
  - 그 밖에 메뉴 콜백의 문장과 4.4 대조표의 두 줄을 고쳤다.
  - 끝에 "계약 46 추가" 절(46.1~46.15)을 더했다.
    - 등록하는 쪽의 의무(46.10)에 `ux.md` 2.1.1 머리의 문장을 적었다: "탭이 `저장 안 됨`인지 알리는 것과 저장하는 것은 탭을 등록한 쪽의 일".
    - 탭 띠의 예외는 decisions.md 4절의 4와 같은 말로 적었다.
    - Zed와의 차이(46.12)에는 decisions 4.2의 `ctrl-shift-s`, `ctrl-k s`, `ctrl-k ctrl-shift-s`, `ctrl-shift-w`, `ctrl-q`, `ctrl-e`와 4.3의 팔레트 키 목록을 넣었다.

#### 행 2에서 계획과 달라진 곳과 이유

1. **새 일곱 키는 골격에서 동작을 받는 곳이 없다.**
   - 키는 묶여 있지만 listener가 없어서 아무 일도 하지 않고 지나간다.
   - listener가 골격 메서드를 부르면 돌아온 `NotInThisStage`를 버릴 곳이 없어, 삼킨 오류가 된다.
   - listener는 S1-G2가 `src/shell.rs`(그 범위 안)에 더한다. 문서 46.1과 46.15의 5에 적었다.
2. **`TabSelected`의 까닭은 골격의 동작을 바꾸지 않는다.**
   - 계획 3.6의 포커스 표에서 등록 패널은 어느 까닭에서도 띠가 둔 곳에 포커스가 남는다. 골격의 띠에는 등록 패널만 있다.
   - 그래서 처리기는 까닭을 `cause: _`로 구조 분해해 읽기만 한다. 문서 탭의 갈래는 S1-G2가 쓴다.
3. **계획이 이름을 주지 않은 상수를 정했다.**
   - 이름: `SHELL_COMMANDS`(id, 제목, 키 힌트), `PALETTE_PLACEHOLDER`, `PALETTE_EMPTY`, `UNAVAILABLE_NO_DOCUMENT_TAB`, `UNAVAILABLE_NO_OTHER_TAB`, `UNSAVED_CONFIRM_TITLE`, `UNSAVED_CONFIRM_DETAIL`, `UNSAVED_CONFIRM_CHOICES`, `UNSAVED_CONFIRM_CANCEL`, `unsaved_confirm_message`.
   - 이유: G-3이 사용자에게 보이는 문구를 제품의 `pub const`로 두라고 한다.
4. **`add_command`는 셸의 명령 넷의 ID도 `DuplicateId`로 거절한다.** 그래야 `run_command(id)`가 명령 하나를 고를 수 있다.
5. **"비었음"에 공백뿐인 글이 든다.** 대상은 `TabId::new`, 명령의 ID와 제목, 탭의 제목이다. 계약 4의 등록, `hbs_ui.md` 46.23의 3과 같다.
6. **`tabs()`에는 문서 탭만 든다.** 등록 패널은 `TabId`가 없다.
7. **골격 필드에 `#[expect(dead_code, reason = ...)]`를 달았다.**
   - 대상: `Command`의 실행과 검사, `DocumentTab` 구조체 전체, `Shell::commands`. 행 1의 `Picker::empty_label`과 같은 방식이다.
   - S1-G2가 이 필드를 읽으면 `expect`가 채워지지 않아 경고가 되므로, 단계 끝에 남지 않는다.
8. **`support`에 `ShellSlot`과 `shell_command`를 더했다.**
   - 계획 4.3은 support에 "셸 메서드를 부르는 명령"이 있다고 적는데, 행 0의 support에는 없었다.
   - S1-G2는 support를 고칠 수 없다. 행 2의 경로(`tests/**`) 안이므로 행 2에서 더했다.
9. **`surface`에서 `NotInThisStage`를 뺐다.**
   - 처음에는 `surface`가 `TabError::NotInThisStage`와 `ShellError::NotInThisStage`의 `Display`를 단언했다.
   - 그러면 S1-G2가 그 갈래를 지울 때 `tests/surface`를 고쳐야 한다.
   - 그래서 그 단언을 `tabs`와 `palette` 모듈(S1-G2의 범위)로 옮기고 gate를 다시 돌렸다.

## 수용 기준별 근거

행 2에 걸린 것만 적는다.

1. **핵심 gate:** 커밋 트리에서 `[gate] PASS`다. 아래 "gate 출력"에 원문이 있다.
2. **`hbs_shell.md`:**
   - 표면(46.2), 보장과 가정하면 안 되는 것(46.11), 호출자의 의무(46.10), Zed와 `ux.md`의 차이(46.12), 이 단계에 없는 것과 넓히는 계약(46.13)을 담았다.
   - 계획 6.1이 나열한 기존 문장을 고쳤다.
3. **fixture와 시험 틀:** `hbs_shell::fixtures`의 넷과 `tests/hbs_shell.rs`의 다섯 모듈이 있다.
4. **키 표의 두 시험:** `the_keymap_equals_its_hand_written_copy`, `every_key_with_zed_evidence_is_that_row_of_reference_9_9_or_10_7`, `every_key_is_a_row_of_ux_7_1_with_its_source`가 통과한다.
5. **기존 시험:**
   - 소스 안의 셸 시험 11개가 통과한다. 바뀐 것은 줄 수의 단언 하나다.
   - gate의 시험 단계에서 `hbs_ui`와 gallery의 시험도 통과했다.
   - 통합 시험 대상(`tests/hbs_shell.rs`)의 35개가 통과한다.
6. **`NotInThisStage`의 자리:** 계획 3.6이 S로 적은 셸 메서드 여덟에만 있다. `Shell`은 새 엔티티가 아니어서 render에는 stub 글이 없다.
7. **계획 5장의 확인 문장:**
   - 1(`#[gpui::test]` 통합 대상이 빌드된다): `hbs_shell`에서 다시 확인했다.
   - 3(`Cargo.lock` 그대로): `git diff --quiet -- Cargo.lock`로 확인했다.
8. **S1-G2가 범위 밖을 고칠 일이 없다.**
   - `surface`, `fixture`, `support`는 `NotInThisStage`를 부르지 않고, 본문이 채워진 뒤에도 참인 것만 단언한다.
   - `expect(dead_code)`는 모두 `src/*.rs`에 있다.
   - 팔레트 사례는 공개 표면으로 볼 수 있다.
     - 목록의 차례: `Shell::palette()` → `Picker`의 `Confirmed { id }`.
     - 꺼진 항목: `frame().rows[i].disabled`.
     - 이유: `run_command`의 `Unavailable { reason }`.
9. **scans 통과:**
   - 이름과 글은 지어낸 것이다.
   - GPL인 Zed 소스는 열지 않았다.
   - gpui API 이름(`Window::defer`, 키맵의 `bindings`·`predicate`·`keystrokes`)만 고정 커밋의 Apache-2.0 소스에서 확인했다.

## 설계 결정과 이유

위 "행 2에서 계획과 달라진 곳과 이유"의 1~9다.

## gate 출력

행 2. 커밋 `41a412d737a67da254d6b2870907d477a703d732`의 트리에서 커밋 바로 전에 돌렸다.

```text
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt base=24cae12df93d81fb5f2f09f8d4ddf1ef0437fc1e; 59 changed path(s)
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 59 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 63 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 206 files outside legacy/ (206 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 192 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

위 1~9다. 남은 것은 S1-G2의 본문이다: 46.1의 "이 단계에 없음"을 채우는 일과 일곱 키의 listener.

## 의존성과 lock 변경

없음.

## 리드에게 요청

문서 46.15에 정하지 않은 채로 남긴 것이다. S1-G2를 시작하기 전에 답이 필요하다.

1. **고르기 목록이 거절할 항목.**
   - `add_command`와 검사는 줄바꿈이 든 명령 제목과, 이유가 비었거나 공백뿐인 `Unavailable`을 받는다.
   - 키트의 `Picker::set_items`는 그런 항목이 하나라도 있으면 묶음 전체를 거절한다(`Multiline`, `MissingDisabledReason`).
   - 등록에서 거절할지 정해야 한다. 거절하면 `RegistrationError`에 새 갈래가 필요하다. 아니면 팔레트가 무엇을 보일지 정해야 한다.
   - 줄바꿈이 든 탭 제목도 같다. 지금 오류는 `EmptyTitle`뿐이다.
2. **겹침 층이 닫힐 때의 포커스.**
   - 계획 3.6은 층이 떠 있는 동안 동작하는 탭 메서드에 대해 "층이 닫히면 포커스는 활성 항목으로"라고 적는다.
   - `저장`과 팔레트 닫기에 대해서는 "포커스는 있던 곳으로"라고 적는다.
   - 층이 떠 있는 동안 활성 항목이 바뀐 경우에 어느 쪽인지 정해야 한다.
3. **팔레트 줄의 설명.**
   - `ux.md` 2.1.2는 줄에 "제목, 설명, 키, 꺼진 항목의 이유"가 보인다고 적는다. `Command`에는 설명 칸이 없다.
   - 1단계 명령 줄에는 설명이 없는 것으로 둘지, 계약을 바꿔 칸을 더할지 정해야 한다.
4. **support에 더한 명령.** 계획 4.3이 support에 있다고 적은 "셸 메서드를 부르는 명령"(`ShellSlot`, `shell_command`)을 행 2에서 더했다. 행 0의 범위 판단과 맞는지 확인해 달라.

관련 파일:
- D:\hbstudio-wt\g1\crates\hbs_shell\src\command.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\document_tab.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\shell.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\keymap.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\registry.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\fixtures\ (mod.rs, keys.rs, palette.rs, strings.rs)
- D:\hbstudio-wt\g1\crates\hbs_shell\tests\ (fixture, surface, support, tabs, palette)
- D:\hbstudio-wt\g1\docs\interfaces\hbs_shell.md
- gate 로그 전체: D:\hbstudio-wt\g1\target\gate-row2.log

## 행 3 보완

행 3 보완이 끝났다. 핵심 gate가 통과했고, 통과한 트리 그대로 `17c35885d5801f764f828d049390c1a696781478`로 커밋했다. 작업 트리는 깨끗하다.

`D:\hbstudio-wt\coord\packages\S1-CGa\report.md`에는 쓰지 않았다. 이 실행의 규칙이 보고서 .md 파일을 쓰지 말라고 하기 때문이다. 지시의 대안대로 그 파일의 "행 2" 절 뒤에 넣을 `## 행 3 보완` 절을 아래에 그대로 둔다.

가장 급한 것: 편집기의 사례와 문서 가운데 일부는 주도 세션의 답에 없는 점을 내가 읽어서 정했다. 특히 둘이다. (1) `Err`를 돌려주는 호출은 `Rejected`를 보내지 않는다. (2) "거부를 값으로 알림"은 `edit`에만 넣었다. S1-G1a가 시작하기 전에 확인이 필요하다(아래 "주도 세션에 넘길 요청" 1).

---

## 행 3 보완

- rev: 14 | package: S1-CGa | status: done (행 3 보완)
- branch: pkg/S1-CGa | commit: 17c35885d5801f764f828d049390c1a696781478 | gate: PASS

주도 세션의 답(`packages\S1-CG\decisions.md` 5절)을 계약에 넣었다. 이제 골격, fixture, 시험, 두 설명 문서가 같은 것을 말한다. 부모 커밋은 `41a412d`(행 2)다.

### 행 3 보완

- **커밋:** `17c35885d5801f764f828d049390c1a696781478`, `S1-CGa: 행 3 보완 (주도 세션의 답 반영: 편집 규칙 열셋, 오류 갈래, 겹침 층의 바깥 누르기, 근거 타입 하나, 등록과 탭 제목의 검사, 이유 값 타입, 명령 설명, 층이 닫힐 때의 포커스, 빠진 편집기 사례)`.
  - 바꾼 경로는 모두 이 행의 경로 안이다. 매니페스트, `Cargo.lock`, gallery는 고치지 않았다.
  - 핵심 gate가 통과한 그대로 커밋했다. 작업 트리는 깨끗하다.

**바뀐 표면**

- `hbs_ui::editor`
  - `EditorError`에 `InvalidMatch { index: usize }`와 `PositionOutOfRange`를 더했다(A1.9). 둘의 `Display`도 더했다.
  - `Refused`는 `Rejected` 사건에만 나온다고 문서에 적었다.
  - `DocumentEditor::edit`는 이제 `Result<bool, EditorError>`를 돌려준다(A1.8). `Ok(true)`는 주인이 적용했다는 뜻이다. `Ok(false)`는 주인이 거부했다는 뜻이고, 그때 `Rejected(Refused)`가 나간다.
  - `set_selection`, `reveal`, `perform`, `commit_composition`, `set_find_matches`의 문서 주석에 검사와 거부의 규칙을 적었다. 본문은 그대로 `NotInThisStage`다.
- `hbs_ui::modal::overlay_layer(style, content, on_outside_press)`(B4)
  - 상자 밖을 누르면 어느 마우스 단추든 `on_outside_press(&MouseDownEvent, &mut Window, &mut App)`가 한 번 불린다.
  - 상자에 gpui의 `on_mouse_down_out`을 달았다. 키트 메뉴가 바깥 누르기로 닫히는 길과 같다.
  - 이 함수는 골격에서도 동작하고 시험이 있다.
- `hbs_ui::fixtures::Evidence` 하나(C1)
  - 모양은 `Zed { action, context: Option<&str> }`와 `Ours`다.
  - `fixtures::keys`와 `fixtures::picker`에 있던 두 타입을 지웠고, 두 모듈이 이것을 쓴다.
  - 편집기 줄의 문맥은 `Some(..)`이다. 고르기 목록의 `menu::Confirm`은 `None`(참고서 표의 `없음`)이다.
- `crates/hbs_ui/NOTICE.md`: `src/modal.rs`의 줄(`crates/gpui/src/elements/div.rs`)을 더했다(B5).
- `hbs_shell`
  - `RegistrationError::InvalidTitle`을 더했다. `add_command`는 다음 차례로 본다.
    1. ID가 비었으면 `EmptyName`
    2. 제목이 비었거나, 공백뿐이거나, CR이나 LF가 들었으면 `InvalidTitle`
    3. ID가 겹치면 `DuplicateId`
  - `OneLine`: `Unavailable`의 이유를 검사하는 값 타입이다.
    - `OneLine::new(text) -> Option<OneLine>`과 `as_str()`가 있다.
    - 빈 글, 공백뿐인 글, CR이나 LF가 든 글이면 `None`이다(G-7, `TabId::new`와 같은 모양).
  - `Availability::Unavailable(OneLine)`, `ShellError::Unavailable { id, reason: OneLine }`.
  - `Command::description(self, text: OneLine) -> Command`를 더했다.
    - 선택적인 한 줄 설명이고, 팔레트 줄은 그것을 고르기 목록의 `detail`로 보인다.
    - 골격 필드에는 다른 필드처럼 `#[expect(dead_code, reason = ...)]`를 달았다.
  - `TabError::InvalidTitle`이 `EmptyTitle`을 대신한다. `open_tab`과 `set_tab_title`의 문서 주석을 고쳤다.
  - `toggle_palette`의 문서 주석에 바깥 누르기와, 층이 닫힐 때의 포커스 규칙을 적었다.

**fixture와 시험**

- `editor_cases()`: 193개에서 277개가 되었다.
  - 새 묶음은 셋이다: `tab:`, `move up:`/`move down:`, `owner edit:`. 나머지는 기존 묶음에 더한 사례다.
  - 바이트와 선택은 모두 규칙에서 손으로 셌다.
- 답마다 더한 사례
  - A1.1 빈 선택 `tab`: 8개와 되돌리기 1개.
    - 들여쓰기 칸까지 빈칸을 넣는다. 스칼라로 센다. 탭 문자는 하나로 센다. BOM 뒤, 폭 2.
    - 친 글자의 묶음을 앞뒤로 잇는다. 되돌리기는 한 번이다.
  - A1.2 줄 옮기기: 11개.
    - 위와 아래, 줄바꿈 없는 마지막 줄, 섞인 줄바꿈의 차례, 두 줄, 선택이 따라감, BOM 뒤.
    - 첫 줄, 마지막 줄, 끝 줄 앞, 끝 줄에서는 아무 일도 없다.
  - A1.3 앞 방향 선택
    - 모두 고르기 2개
    - 두 번 누르기 4개(낱말, 문장 부호, 공백, 한글)
    - `f3`, `shift-f3`, 끝에서 돌기 3개
  - A1.4 선택의 접힘: 3개.
  - A1.5: 첫 줄의 `up`, 마지막 줄과 끝 줄의 `down` 4개.
  - A1.6과 A1.7
    - 들여쓰기와 주석은 빈칸뿐인 줄을 건너뛴다.
    - 빈 줄만 닿았거나 머리 공백이 없는 내어쓰기는 요청을 보내지 않는다.
    - 내어쓰기는 빈칸뿐인 줄도 깎는다.
  - A1.10: 주석의 넣는 자리와 같은 시작이나 끝 3개, 내어쓰기의 지운 범위 끝 1개.
  - A1.11: 줄을 넘지 않는 낱말 지우기 3개.
  - A1.12: `ctrl-h`의 검색어 채우기 2개.
  - A1.13: 검색어를 지우면 요청 없이 `EmptyQuery`가 되는 사례 1개.
  - A1.9
    - `set_selection`의 위치 오류 4개와 조합 중 1개
    - 주인 `edit`의 위치 오류 5개와 `Overlap` 2개
    - 찾기 답의 `InvalidMatch` 4개(빈 범위, 뒤집힌 범위, 글 밖, 문자를 나눔)와 `Overlap` 2개
  - A1.8과 낡은 `edit`
    - 주인이 거부한 `edit`: 값 `Ok(false)`와 `Rejected(Refused)`
    - 적용된 `edit` 둘, 빈 `edits`, 낡은 세대의 `edit`, 낡아진 바꾸기, 조합 중의 `edit`
  - 맞지 않는 `Replaced` 쌍 4개(길이, 글 밖, 문자 경계, 그 뒤의 `Reset`)
  - 거부된 쌍이 세대를 올리지 않아 일치가 남는 찾기 사례 1개
- `Step`의 모양
  - `SetSource`, `Answer`, `OwnerEdit`에 기대하는 돌려받는 값 `result`를 더했다.
  - `OwnerEdit`에 `generation: Option<u64>`를 더했다. `None`은 그때의 세대다.
  - 새 단계 `SetSelection { selection, result }`를 더했다.
  - `SetSource`가 거부되어도 주인(시험의 host)의 글은 새 글이 되고, 위젯은 이전 원본을 지킨다. 이것을 모듈 문서에 적었다.
- `order_cases()`: 바이트로 세면 차례가 바뀌는 사례 하나를 더했다(B3). `surface::kit`의 순서 시험이 첫 범위의 시작을 scalar로 센다.
- `palette_cases()`
  - `PaletteCase::described`(설명이 있는 등록 명령과 그 설명)를 더했다. 빈 검색어 사례 하나에 설명 둘을 줬다.
  - 바이트로 세면 차례가 바뀌는 사례 하나를 더했다(B3).
- 새 시험
  - `hbs_ui` `surface::editor`: 새 오류 갈래 둘의 문구.
  - `hbs_ui` `surface::kit`: 겹침 층이 상자 밖의 왼쪽과 오른쪽 누르기를 한 번씩 알리고, 상자 안의 누르기는 알리지 않고, 층 아래에는 아무것도 닿지 않는다.
  - `hbs_ui` `fixture::editor`
    - 근거 타입의 문맥이 `Option`이다.
    - 새 묶음이 있다.
    - 바이트 재생은 받아들인 원본만 본다.
    - 거부된 호출만 있는 사례는 처음 그대로 끝나고 아무것도 알리지 않는다.
    - 주인이 거부한 `edit`는 `RefuseNext` 뒤에 오고 `Rejected(Refused)`가 있다.
  - `hbs_shell` `surface`
    - `OneLine`의 거절과 보존
    - `add_command`의 검사 차례(`EmptyName`, `InvalidTitle`, `DuplicateId`)
    - `RegistrationError`의 문구 넷
    - 설명이 있는 명령을 등록해도 아무 닫힘도 불리지 않는다
  - `hbs_shell` `fixture`
    - 설명, 이유, 제목의 한 줄 규칙
    - 낱말 시작의 차례를 scalar로 세는 작은 규칙과, 바이트로 세면 차례가 다른 사례가 있다는 것
- 바뀐 기존 시험은 셋이고, 모두 이 꾸러미가 만든 시험이다. 계약 3·4의 기존 시험은 고치지 않았다.
  - `add_command_refuses_blank_names_and_every_id_that_is_taken`: 제목의 갈래가 `InvalidTitle`이 되어 이름도 바꿨다.
  - `every_error_has_its_own_message`: `EmptyTitle`을 `InvalidTitle`로, 이유를 `OneLine`으로.
  - `the_overlay_layer_occludes_centres_its_child_at_the_top_and_keeps_root_keys`: 층의 새 인자.

**두 설명 문서**

- `hbs_ui.md`
  - 계약 3의 탭 문단(넘김 뒤 포커스)과 46.20: 이것이 계약 3의 동작을 일부러 바꾼다고 적었다(B1).
  - 고친 절과 내용
    - 46.1: 겹침 층의 닫힘
    - 46.2: 골격 표
    - 46.3: 표면, 오류의 갈래, `Err`와 `Rejected`
    - 46.5: 빈 줄
    - 46.7: 규칙 표와 그 아래(A1.1~A1.7, A1.10, A1.11)
    - 46.8: 두 번 누르기
    - 46.9: `edit`의 검사 차례와 값, `set_selection`과 `reveal`의 오류, `perform`
    - 46.11: A1.3, A1.9, A1.12, A1.13
    - 46.13
    - 46.16: 행 치수, B2, B3
    - 46.17: 행 치수, 포인터
    - 46.18: 행 치수
    - 46.19: 모달의 돌기, `on_outside_press`
    - 46.21: `fixtures::Evidence`, 사례의 묶음
  - 46.23을 다시 썼다.
    - "정하지 않은 것" 여섯과 그 답
    - "골격을 따른 곳" 넷이 받아들여졌다는 것
    - 답에서 읽어 낸 것, 아직 정하지 않은 것, 사례로 적지 않은 것
- `hbs_shell.md`
  - 고친 절과 내용
    - 표면 표
    - 계약 46 머리: 계약 4의 `RegistrationError`가 넓어진다
    - 46.1, 46.2
    - 46.3: `InvalidTitle`
    - 46.6: 층이 닫힐 때의 포커스, 바깥 누르기
    - 46.7: 모달의 돌기, 포커스
    - 46.8: 바깥 누르기, scalar 셈, 줄의 설명, `InvalidTitle`, `OneLine`
    - 46.10, 46.14
  - 46.15를 다시 썼다: 정하지 않았던 셋의 답, 요청 4가 받아들여졌다는 것, 답에서 읽어 낸 것, 아직 정하지 않은 것.

**계획과 답에서 달라진 곳, 읽어 낸 곳과 이유**

답이 이름이나 세부를 주지 않은 곳이다. 모두 두 문서의 46.23과 46.15에 "읽어 낸 것"으로 적었다.

1. **`Err`를 돌려주는 호출은 `Rejected`를 보내지 않는다.**
   - A1.8을 사례로 적으려면 정해야 했다. 낡은 `edit`와 위치 오류의 사례가 `rejected` 칸을 적기 때문이다.
   - 근거: 계획 2.2절은 `Rejected`를 "거부된 입력"으로 적고, A1.8은 주인의 거부를 오류와 따로 둔다. 그래서 오류는 돌려받는 값에만 있다고 읽었다.
   - 키트의 한 줄 입력(T058 `set_value`)은 `Err`와 `Rejected`를 둘 다 낸다.
   - 다르게 정하면 `Err`를 기대하는 사례 26개의 `rejected` 칸과 문서 46.3의 한 단락이 바뀐다.
2. **A1.8의 "값으로 알림"은 `edit`에만 넣었다.**
   - `perform`과 `commit_composition`은 지금처럼 `Result<(), _>`다. 주인이 거부하면 키나 입력기처럼 `Rejected(Refused)`를 보내고 `Ok(())`다.
   - 이유: 지시가 "주인이 거부한 편집의 결과"를 적었고, 46.23의 열린 점이 `edit`의 돌려받는 값이었다.
   - 셋 모두 값으로 할지 정해 달라(요청 1).
3. **`PositionOutOfRange`의 넓이.**
   - 46.5의 캐럿 자리를 어긴 위치 전부로 읽었다. BOM의 앞이나 안, CRLF의 두 바이트 사이도 든다. 46.23의 물음이 "46.5의 자리를 어긴 위치"였기 때문이다.
   - 찾기 답의 뒤집힌 범위는 `Range::is_empty`이므로 `InvalidMatch`로 했다.
   - 끝이 시작보다 앞인 주인 편집의 범위는 `Overlap`으로 했다.
   - `set_source`의 맞지 않는 쌍은 계획과 문서가 이미 정한 `Input(InvalidRange)`로 두었다.
4. **늦은 찾기 답은 검사하지 않고 `Ok(false)`다.** 키트의 콤보박스는 늦은 묶음도 검사한다. 그러나 찾기 답의 범위는 위젯이 이제 쥐지 않은 글의 것이라, 지금 글로 검사하면 틀린 오류가 난다.
5. **빈 `edits`의 `edit`는 아무것도 보내지 않고 `Ok(true)`다.** A1.6(바꿀 것이 없으면 요청이 없음)에서 읽었다.
6. **"theme spacing tokens"** 를 키트 치수 표("치수와 글자" 절)의 좌우 여백과 간격(`UiMetrics::padding`, `space`)으로 읽었다. 행 높이는 `UiMetrics::row_height`(2rem)다.
7. **이유의 값 타입 이름 `OneLine`과 그 넓이.**
   - 답에 이름이 없어서 내가 정했다.
   - 설명도 한 줄이어야 고르기 목록이 받으므로(`Multiline`) 같은 타입으로 받는다. 그래서 새 오류 갈래 없이 설명도 검사된다.
   - `ShellError::Unavailable`의 이유도 같은 타입이다.
8. **`on_outside_press`의 모양.**
   - gpui 리스너의 모양(`&MouseDownEvent, &mut Window, &mut App`)이라 호스트가 `cx.listener`를 그대로 넘길 수 있다.
   - 필수 인자다. 닫기 확인은 아무것도 하지 않는 닫힘을 준다.
   - 어느 단추든 알린다. 키트 메뉴와 같다.
9. **사례의 `Step` 모양이 바뀌었다.** 주인의 호출마다 기대하는 값을 적어야 A1.8과 A1.9를 사례로 쓸 수 있다. S1-G1a의 `tests/editor` 재생은 모듈 문서의 절차를 따른다.
10. **내어쓰기는 빈칸뿐인 줄도 깎는다.** A1.7이 빈 줄을 건너뛰는 동작으로 주석과 들여쓰기만 들었기 때문이다. 사례 하나가 이것을 적는다.
11. **A1.5의 "마지막 줄"** 은 끝 줄이 있으면 끝 줄로 읽었다(위젯이 보이는 줄). 끝 줄은 닿은 줄이 아니므로(계획 3.1), 끝 줄에 캐럿이 있으면 줄 옮기기는 아무 일도 하지 않는다.

**사례로 적지 않은 것**

- 한 쪽 이동(`pageup`, `pagedown`): 보이는 줄 수가 창과 글꼴에 기대므로 바이트 사례로 쓸 수 없다. S1-G1a의 그리기 기록 시험이 본다.
- A2의 조합 사례: 결정대로 S1-G1a의 시험이다.
- `TooManyMatches`: 범위 10 001개는 손으로 쓸 사례가 아니다(A2).

**주도 세션에 넘길 요청**

1. 위 "읽어 낸 곳" 1~11을 확인해 달라. 특히 1(`Err`와 `Rejected`)과 2(`perform`과 `commit_composition`도 `Result<bool, _>`로 할지)다. S1-G1a가 시작하기 전에 필요하다.
2. 아직 정하지 않은 것이다(문서 46.23과 46.15). S1-G1a와 S1-G2가 지어내지 않으려면 답이 필요하다.
   - 빈 선택(캐럿 하나)이 `ToggleComment`의 넣는 자리에 있을 때, 캐럿이 넣은 글의 앞에 남는지 뒤로 가는지. A1.10은 선택의 시작과 끝을 따로 정한다.
   - `reveal`에 뒤집힌 범위가 왔을 때.
   - 같은 찾기 요청에 두 번째 답이 왔을 때.
   - 줄 옮기기에서, 닿지 않은 줄의 내용 시작에서 끝나는 선택의 끝이 옮기는 덩어리를 따라가는지.
   - `Err`로 끝난 주인의 호출 뒤에 친 글자의 묶음이 이어지는지.
   - `set_tab_title`과 `DocumentTab::tooltip`의 툴팁 첫 줄에 줄바꿈이 들었을 때.
3. `ux.md`에 넣을 것이다. 결정 2.5절대로 다음은 [출발점]이다: A1.1~A1.13, 표의 포인터, 모달의 돌기, 층이 닫힐 때의 포커스, 바깥 누르기로 팔레트 닫기, 명령의 설명. `ux.md` 4.3·4.4절, 2.1.1·2.1.2절, 소유자 화면 확인표(12절)에 들어가야 한다. 이 꾸러미는 `ux.md`를 고칠 수 없다.
4. 두 크레이트의 공개 표면이 바뀌었다: `edit`의 돌려받는 값, `overlay_layer`의 인자, `Availability`와 `ShellError`의 이유 타입, `RegistrationError`와 `TabError`의 갈래. 계약 46을 병합할 때 `interfaces.md` 4.3·4.4절의 기록에 반영해 달라.

### gate 출력 (행 3 보완)

커밋 `17c35885d5801f764f828d049390c1a696781478`의 트리에서 커밋 바로 전에 돌렸다. 그 전 한 번은 clippy의 `single_range_in_vec_init`로 실패했다. `cases.rs`의 범위 하나짜리 배열이 원인이었다. 그 사례의 답을 범위 둘로 고치고 `cargo fmt --all`을 다시 돌린 뒤 이 gate가 통과했다.

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt base=24cae12df93d81fb5f2f09f8d4ddf1ef0437fc1e; 59 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 59 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 63 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 206 files outside legacy/ (206 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 192 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
     Running unittests src\lib.rs (target\debug\deps\hbs_shell-310248d56738dff4.exe)
running 11 tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
     Running tests\hbs_shell.rs (target\debug\deps\hbs_shell-2c2851988df65a63.exe)
running 37 tests
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running unittests src\lib.rs (target\debug\deps\hbs_ui-44c3a0d3b55c08bf.exe)
running 113 tests
test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
     Running tests\hbs_ui.rs (target\debug\deps\hbs_ui-5ba37d738c067a85.exe)
running 97 tests
test result: ok. 97 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running unittests examples\gallery\main.rs (target\debug\examples\gallery-741050f32080c929.exe)
running 5 tests
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### 의존성과 lock 변경 (행 3 보완)

없음. 매니페스트와 `Cargo.lock`은 바뀌지 않았다. 커밋 전에 `git diff --cached --quiet -- Cargo.lock`에서 차이가 없었고, gate의 cargo는 `--locked`로 돌았다.

---

관련 파일:
- D:\hbstudio-wt\g1\crates\hbs_ui\src\editor\mod.rs
- D:\hbstudio-wt\g1\crates\hbs_ui\src\modal.rs
- D:\hbstudio-wt\g1\crates\hbs_ui\src\fixtures\mod.rs, cases.rs, keys.rs, picker.rs
- D:\hbstudio-wt\g1\crates\hbs_ui\NOTICE.md
- D:\hbstudio-wt\g1\crates\hbs_ui\tests\fixture\editor.rs, fixture\kit.rs, surface\editor.rs, surface\kit.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\command.rs, registry.rs, document_tab.rs, shell.rs, lib.rs, fixtures\palette.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\tests\fixture\mod.rs, surface\mod.rs
- D:\hbstudio-wt\g1\docs\interfaces\hbs_ui.md, hbs_shell.md
- gate 로그 전체: D:\hbstudio-wt\g1\target\gate-row3.log

## 행 3 마무리

행 3 마무리가 끝났습니다. 핵심 gate가 통과했고, 통과한 트리 그대로 `88b3ef0600a268f7d26937b65444baf82059b0e2`로 커밋했습니다(부모는 `17c3588`). 작업 트리는 깨끗합니다.

`D:\hbstudio-wt\coord\packages\S1-CGa\report.md`에는 쓰지 않았습니다. 이 실행의 규칙이 보고서 .md 파일 쓰기를 막아서, 지시의 대안대로 그 파일의 `## 행 3 보완` 절 뒤에 넣을 절을 아래에 그대로 둡니다. 행 3 보완 때와 같은 방식입니다.

**먼저 확인할 것:** 답 b와 c를 문서와 사례에 적으려고, 답에 없는 세부를 셋 정했습니다. S1-G1a가 시작하기 전에 확인해 주십시오(아래 "주도 세션에 넘길 요청" 1).
1. 뒤집힌 `reveal`은 `Input(InvalidRange)` 갈래로 적었습니다.
2. "이미 답한 요청"에는 `complete: false` 답도 듭니다.
3. `Err`로 거부된 답은 답한 것으로 치지 않습니다.

---

## 행 3 마무리

- rev: 14 | package: S1-CGa | status: done (행 3 마무리)
- branch: pkg/S1-CGa | commit: 88b3ef0600a268f7d26937b65444baf82059b0e2 | gate: PASS

주도 세션의 답(`packages\S1-CG\decisions.md` 6절)을 계약에 넣었습니다. 부모 커밋은 `17c3588`(행 3 보완)입니다.

### 행 3 마무리

- **커밋:** `88b3ef0600a268f7d26937b65444baf82059b0e2`, `S1-CGa: 행 3 마무리 (주도 세션의 답 6절 반영: 빈 선택의 주석 토글, 뒤집힌 reveal, 두 번째 찾기 답, 줄 옮기기의 선택 끝, Err 뒤의 입력 묶음, 툴팁 첫 줄)`
  - 바꾼 파일은 여덟이고 모두 이 행의 경로 안입니다.
  - 매니페스트, `Cargo.lock`, gallery, NOTICE는 고치지 않았습니다.
  - 본문이 필요한 곳은 그대로 `NotInThisStage`이고, 그 표시는 84곳 그대로입니다.
  - 표면(시그니처, 갈래)은 바뀌지 않았습니다. 바뀐 것은 문서 주석, `TabError::InvalidTitle`의 문구, 사례와 시험입니다.

**요청 1 (읽기 열하나가 받아들여짐)**

- `hbs_ui.md` 46.23의 "이 문서가 답에서 읽어 낸 것" 일곱을 "일곱 모두 받아들여졌다"로 고쳤습니다(결정 6절, 요청 1).
  - 1번과 2번은 답의 말로 다시 썼습니다.
  - 3번에서 "A1.9가 바꾸지 않는다고 읽었다"는 문장을 지웠습니다.
- 열하나 가운데 46.23의 일곱에 들지 않는 넷도 받아들여졌다고 적고, 문서의 자리를 붙였습니다.
  - 간격 토큰과 행 높이
  - `on_outside_press`의 모양
  - `Step`의 모양
  - 내어쓰기가 빈칸뿐인 줄도 깎는 것
- 46.3의 "`Err`와 `Rejected`"와 46.9의 `perform`·`commit_composition` 문단에 "주도 세션이 받아들였다"와 그 근거를 더했습니다.
- `hbs_shell.md` 46.15: 읽기 1, 3, 4(`OneLine`, `Unavailable`의 이유, 바깥 누르기)가 열하나에 들어 받아들여졌다고 적었습니다. 읽기 2(`add_command`의 검사 차례)는 열하나에 따로 없어서 "확인이 필요하다"로 남겼습니다(요청 2).

**요청 2의 여섯과 바뀐 곳**

- **a. 빈 선택의 주석 토글**
  - 문서: 46.7 "편집 뒤의 선택". 넣는 자리의 캐럿은 넣은 글 뒤로, 줄의 내용과 함께 갑니다. A1.10은 비지 않은 선택의 규칙입니다. 표의 `ToggleComment` 줄에서 이 문단을 가리킵니다.
  - 사례 넷(`comment:`):
    - 넣는 자리의 캐럿: `"ab"` c(0) → `"# ab"` c(2)
    - 들여쓴 줄: `"  ab"` c(2) → c(4)
    - BOM 뒤: c(3) → c(5)
    - 넣는 자리 앞의 캐럿: `"  ab"` c(1) → c(1). 앞에 있으면 그대로라는 규칙입니다.
- **b. 뒤집힌 `reveal`**
  - 문서:
    - 46.3 오류의 갈래에 `Input(InvalidRange)` 줄을 더했습니다.
    - 46.9에 `reveal`의 범위 문단을 더했습니다. 두 끝을 먼저 보고(`PositionOutOfRange`), 뒤집힌 범위는 `Err(Input(InvalidRange))`이고 넘기지 않습니다. 빈 범위는 그 캐럿 자리를 드러냅니다.
    - `editor/mod.rs`의 `reveal`과 `EditorError::Input` 문서 주석도 고쳤습니다.
  - 새 갈래는 없습니다.
  - 사례는 없습니다. `reveal`은 바이트가 아니라 스크롤을 바꾸고, `Step`에 그 호출이 없습니다.
- **c. 두 번째 찾기 답**
  - 문서: 46.11 "두 번째 답"과 `set_find_matches`의 문서 주석.
  - 사례 넷(`find:`):
    - 답한 요청에 빈 완결 답이 오면 `Ok(false)`이고 `Matches`가 그대로입니다.
    - 나쁜 범위의 두 번째 답도 검사 없이 `Ok(false)`입니다.
    - `complete: false` 답 뒤의 두 번째 답은 `Ok(false)`이고 하한 개수가 그대로입니다.
    - `InvalidMatch`로 거부된 답 뒤의 올바른 답은 `Ok(true)`입니다.
  - 사례 사이에 범위 하나짜리 배열은 없습니다(clippy `single_range_in_vec_init`를 피했습니다).
- **d. 줄 옮기기의 선택 끝**
  - 문서: 46.7 "줄 옮기기의 선택". 표의 `MoveLines` 줄에서 이 문단을 가리킵니다.
  - 사례 다섯(`move up:`/`move down:`). 네 줄 글은 `ab\ncd\nef\ngh`입니다.
    - 아래로 s(3,6) → s(6,9), 편집 (3,8,`ef\ncd`)
    - 위로 s(3,6) → s(0,3), 편집 (0,5,`cd\nab`). 이 끝은 편집 범위 밖입니다.
    - 뒤집힌 선택 s(6,3) → s(3,0)
    - 두 줄 s(3,9) → s(0,6), 편집 (0,8,`cd\nef\nab`). 끝이 편집 범위 밖입니다.
    - CRLF: `ab\r\ncd\nef`에서 s(0,4) → `cd\r\nab\nef` s(4,7)
- **e. `Err` 뒤의 입력 묶음**
  - 문서:
    - 46.3에 "`Err` 뒤의 위젯은 그대로다"를 더했습니다. 친 글자의 묶음도 그대로입니다. 주인이 거부한 요청은 보낸 것이라 묶음을 끊는다는 차이도 적었습니다.
    - 46.7의 `continues` 문단에 더했습니다.
    - `EditorError` 타입의 문서 주석과 사례 모듈 문서도 고쳤습니다.
  - 사례 셋(`typing:`). 친 글자 x, 오류로 끝난 호출, 친 글자 y의 차례이고, y의 요청은 `continues: true`입니다.
    - 주인 `edit`의 `PositionOutOfRange`
    - 주인 `edit`의 `Stale`
    - `set_selection`의 `PositionOutOfRange`
- **f. 툴팁 첫 줄**
  - `hbs_shell` 소스:
    - `DocumentTab::tooltip`: 검사는 `open_tab`이 하고 이 함수는 검사하지 않는다고 적었습니다.
    - `TabError::InvalidTitle`의 문서 주석과 `Display`를 고쳤습니다. 문구는 `탭의 제목이나 툴팁 첫 줄이 비었거나 줄바꿈이 있습니다`입니다.
    - `Shell::open_tab`, `set_tab_title`의 문서 주석을 고쳤습니다. `None`이면 툴팁은 제목으로 시작합니다.
  - `hbs_shell.md`:
    - 46.2 표면의 `tooltip` 줄에 주석을 달았습니다.
    - 46.3에 "툴팁의 첫 줄" 문단을 더했고 `set_tab_title`을 고쳤습니다.
    - 46.10 "연다"와 46.14 `surface` 줄을 고쳤습니다.
    - 46.15에서 "아직 정하지 않은 것"을 "정하지 않았던 것과 그 답"으로 바꿨습니다.
  - 표면 시험 `the_title_error_names_the_tooltip_line_as_well`: 오류 글이 `제목`과 `툴팁 첫 줄`을 함께 말하는지 봅니다. 잡는 변이는 툴팁을 말하지 않는 문구로 되돌아가는 것입니다.

**fixture와 시험**

- `editor_cases()`: 277개에서 293개가 되었습니다(a 4, c 4, d 5, e 3). 바이트, 선택, 요청은 모두 규칙에서 손으로 셌습니다.
- 새 fixture 성질 시험 둘을 `tests/fixture/editor.rs`에 더했습니다.
  - `text_typed_after_a_call_that_ended_with_an_error_continues_the_run`
    - 친 글자, `Err`를 기대하는 주인 호출, 친 글자가 이어지는 사례를 봅니다. 마지막 두 `Typing` 요청의 `continues`가 거짓, 참인지 봅니다. 그런 사례가 적어도 셋이어야 합니다.
    - 잡는 변이: `Err` 뒤의 사례에 `continues: false`를 적는 것.
  - `a_second_answer_to_an_answered_request_expects_a_late_answer`
    - 이어지는 두 `Answer`에서, 앞이 `Ok(true)`이면 뒤는 `Ok(false)`, 앞이 `Err`이면 뒤는 `Ok(false)`가 아니어야 합니다. 그런 쌍이 적어도 넷이어야 합니다.
    - 잡는 변이: 두 번째 답을 받는 사례.
- 시험 수: `hbs_ui` 통합 97 → 99, `hbs_shell` 통합 37 → 38. 소스 안의 시험은 113과 11 그대로이고 gallery는 5입니다.
- 기존 시험은 하나도 고치지 않았고 모두 통과합니다. `every_error_has_its_own_message`는 문구가 달라도 그대로 통과합니다.

**계획과 답에서 달라진 곳, 읽어 낸 곳과 이유**

1. **답 b의 갈래는 `Input(InvalidRange)`로 골랐습니다.** 검사 차례는 두 끝의 `PositionOutOfRange`가 먼저입니다. 이유는 다음과 같습니다.
   - 그 오류의 글("입력 범위가 뒤집혔거나 값 밖에 있습니다")이 뒤집힌 범위를 말합니다.
   - `set_source`의 맞지 않는 바이트 쌍이 이미 이 갈래입니다.
   - `PositionOutOfRange`의 글은 자리를 말하는데, 뒤집힌 범위의 두 끝은 자리일 수 있습니다.
   - `Overlap`의 글은 "편집 범위"를 말합니다.
   - 차례는 주인 `edit`(자리 다음에 차례)와 맞췄습니다.
2. **답 c의 "이미 답한 요청"은 `Ok(true)`를 돌려준 답이 있는 지금의 요청으로 읽었습니다.**
   - 그 답이 `complete: false`였어도 그렇습니다. 그래서 한 요청의 답은 나눠 보낼 수 없습니다.
   - `Err`로 거부된 답은 아무것도 바꾸지 않았으므로(요청 1의 1, 답 e) 요청은 아직 답을 기다립니다.
   - 사례 둘이 이 읽기를 적습니다: `complete: false` 뒤의 답, `Err` 뒤의 답.
3. **답 e의 "`Err`로 끝난 호출"에는 `Err`를 돌려줄 수 있는 호출이 모두 듭니다**(`edit`, `set_selection`, `set_source`, `reveal`, `set_find_matches`, `perform`).
   - 사례는 `edit`과 `set_selection`뿐입니다.
   - 거부된 `set_source` 뒤의 사례는 쓰지 않았습니다. 사례의 주인은 거부된 뒤에도 새 글을 쥐므로(`Step::SetSource`), 뒤에 친 글자의 범위를 위젯의 글과 주인의 글이 다르게 읽습니다.
4. **답 f의 검사 자리.** 검사하는 곳은 `open_tab`과 `set_tab_title`입니다. 만드는 함수 `DocumentTab::tooltip`은 실패하지 않는 만드는 함수라 그대로 두었습니다. 그래서 오류의 글이 제목과 툴팁 첫 줄을 함께 말하게 고쳤습니다. 표면 시험은 골격에서 동작하는 이 글만 봅니다. 거절 자체는 S1-G2의 `tests/tabs`가 봅니다.
5. **결정 6절의 요약 하나가 보고서와 다릅니다.** 요청 1의 10번 요약이 "blank rows in comment toggle"인데, 보고서의 10번은 "내어쓰기는 빈칸뿐인 줄도 깎는다"입니다. "accepted as written"으로 읽고 46.7의 내어쓰기 규칙과 그 사례를 그대로 두었습니다.

**주도 세션에 넘길 요청**

1. 위 1~3을 확인해 주십시오. S1-G1a가 지어내지 않으려면 시작하기 전에 필요합니다.
   - 1: 뒤집힌 `reveal`의 갈래와 검사 차례
   - 2: `complete: false`와 `Err` 뒤의 두 번째 답
   - 3: `Err` 뒤 묶음 규칙이 닿는 범위
2. `hbs_shell.md` 46.15의 읽기 2(`add_command`의 검사 차례: `EmptyName`, `InvalidTitle`, `DuplicateId`)는 지난번 읽기 열하나에 들지 않아 아직 확인되지 않았습니다. 지금 표면 시험이 그 차례를 단언합니다. S1-G2 전에 확인해 주십시오.
3. (참고) 툴팁 첫 줄의 거절은 셸에만 있습니다. 키트의 `TabItem::tooltip`은 줄바꿈을 거절하지 않습니다(`TabItemError`에 그런 갈래가 없습니다). 답 f가 셸의 것이라 키트는 고치지 않았습니다. 키트도 같은 규칙이어야 하면 S1-G1b 전에 정해 주십시오.
4. `ux.md`에 [출발점]으로 더할 것(결정 6절 요청 3의 꾸러미 몫)에 답 a, c, d, e의 규칙을 넣어 주십시오: 넣는 자리의 캐럿, 두 번째 답, 줄 옮기기의 선택 끝, `Err` 뒤의 묶음.

### gate 출력 (행 3 마무리)

커밋 `88b3ef0600a268f7d26937b65444baf82059b0e2`의 트리에서 커밋 바로 전에 돌렸습니다. 그 전 한 번도 통과했습니다(`target\gate-row3b.log`). 그러나 그 실행 중과 뒤에 두 문서의 줄바꿈과 문장을 고쳤으므로, `cargo fmt --all` 뒤에 이 gate를 다시 돌렸습니다. 이 실행 뒤로는 아무것도 고치지 않았습니다. 앞의 줄이 `[gate] START inputs`인 것은 지난 행의 로그와 같습니다.

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-CGa\scope.txt base=24cae12df93d81fb5f2f09f8d4ddf1ef0437fc1e; 59 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 59 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 63 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 206 files outside legacy/ (206 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 192 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
     Running unittests src\lib.rs (target\debug\deps\hbs_shell-310248d56738dff4.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
     Running tests\hbs_shell.rs (target\debug\deps\hbs_shell-2c2851988df65a63.exe)
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running unittests src\lib.rs (target\debug\deps\hbs_ui-44c3a0d3b55c08bf.exe)
test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
     Running tests\hbs_ui.rs (target\debug\deps\hbs_ui-5ba37d738c067a85.exe)
test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running unittests examples\gallery\main.rs (target\debug\examples\gallery-741050f32080c929.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.58s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### 의존성과 lock 변경 (행 3 마무리)

없음. 매니페스트와 `Cargo.lock`은 바뀌지 않았습니다. 커밋 전에 `git diff --cached --quiet -- Cargo.lock`이 차이 없음(0)이었고, gate의 cargo는 `--locked`로 돌았습니다.

---

관련 파일:
- D:\hbstudio-wt\g1\crates\hbs_ui\src\fixtures\cases.rs
- D:\hbstudio-wt\g1\crates\hbs_ui\src\editor\mod.rs
- D:\hbstudio-wt\g1\crates\hbs_ui\tests\fixture\editor.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\document_tab.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\src\shell.rs
- D:\hbstudio-wt\g1\crates\hbs_shell\tests\surface\mod.rs
- D:\hbstudio-wt\g1\docs\interfaces\hbs_ui.md (46.3, 46.7, 46.9, 46.11, 46.21, 46.23)
- D:\hbstudio-wt\g1\docs\interfaces\hbs_shell.md (46.2, 46.3, 46.10, 46.14, 46.15)
- gate 로그 전체: D:\hbstudio-wt\g1\target\gate-row3-final.log
