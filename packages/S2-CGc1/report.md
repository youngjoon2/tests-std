# S2-CGc1 보고
- rev: 14 | package: S2-CGc1 | status: done
- branch: pkg/S2-CGc1 | commit: 22c9615edac5a5f074bb4ecdecc1ba1645ce698a | gate: PASS

## 변경 요약

이 꾸러미는 행 셋으로 나뉘어 한 가지에 차례로 커밋되었다.
- 행 1 `18216881db3f96adffeead5a93dca2c0f75391e3`: 네 크레이트를 작업공간에 들임, 확인할 것 1.
- 행 2 `f0a7af29e90f092dbac0e61ee4b3c1cbcb357350`: 세 뷰의 1부 표면.
- 행 3 `22c9615edac5a5f074bb4ecdecc1ba1645ce698a`: 아래.

행 1과 2의 소절은 그 행이 쓴다.

### 행 3

- **커밋.** `22c9615edac5a5f074bb4ecdecc1ba1645ce698a` (`S2-CGc1: 행 3 (hbstudio 1부: 조립의 표면, fixture, 시험 틀, hbstudio.md, 확인할 것 3)`). 고친 경로는 `crates/hbstudio/src/**`, `crates/hbstudio/tests/**`, `docs/interfaces/hbstudio.md`뿐이다. 매니페스트, lock, 정책, 다른 크레이트는 고치지 않았다. 작업 트리는 깨끗하다.
- **한 일.**
  - `src/inputs.rs`: `AppInputs`. 비공개 필드, `new`, `folders`가 있다. 행 c2가 `with_pack_places`를 더한다.
  - `src/assembly.rs`:
    - `Assembly`는 엔티티이고 `EventEmitter<AssemblyEvent>`다.
    - `StartError { Keymap, Registration, Window, NotInThisStage }`와 그 글, `AssemblyEvent { WindowFailed, Quit }`.
    - `Models`: 비공개 필드와 접근자 여섯.
    - 접근자: `models`, `shell`, `main_window`, `explorer`, `settings_window`, `settings_view`, `tab_of`, `source_view`, `status`, `notices`.
    - `open_folder`는 프로젝트에 묻는다.
    - 단계 표지 둘: `open_document`는 아무것도 하지 않고, `start`는 `Err(StartError::NotInThisStage)`를 돌려준다.
    - 작업공간, 셸, 뷰의 `NotInThisStage` 갈래는 하나도 부르지 않는다. 그래서 그것을 지우는 S2-G2~G6이 `hbstudio`를 깨지 않는다.
  - `src/commands.rs`:
    - `COMMANDS` 아홉. id 일곱은 `hbstudio.` 접두어이고, 둘은 셸의 `FILE_FINDER`와 `SETTINGS_OPEN`이다.
    - `MENU` 다섯: (이름, 돌리는 명령 id).
    - 쓸 수 없음의 이유 넷.
  - `src/status.rs`: 본문까지 썼다.
    - 상태 항목의 id 셋과 `STATUS_ITEMS`, 낱말 일곱.
    - `StatusKind`(아이콘과 색조), `StatusLine`, `StatusFrame`.
    - 순수 함수 `document_status`, `settings_status`, `more_text`.
  - `src/notices.rs`: `NOTICES_MAX`, `NoticeLevel`, `Notice`, `NoticeLog`. 본문까지 썼다.
  - `src/text.rs`:
    - 디스크에서 바뀐 파일의 물음: 상수, `changed_on_disk_message`, `changed_on_disk_prompt`.
    - 작업공간과 셸의 실패 값을 보이는 글로 옮기는 순수 함수 열여덟. 작업공간의 실패 값에는 `Display`가 없다(`hbs_workspace.md` 27.2).
  - `src/main.rs`: 단계 표지. `windows_subsystem = "windows"`이고 0이 아닌 코드로 곧바로 끝난다. 앱 폴더가 행 a2에서 오므로 S2-G7이 실제 시작을 쓴다.
  - `src/fixtures/part1.rs`:
    - `expected_commands`, `expected_menu`, `expected_status_items`, `expected_changed_on_disk`, `expected_status_words`.
    - `expected_explorer_after_open`: 손으로 쓴 행 셋(`drafts` 0, `tests` 1, `README.md` 5). 테스트 색인과 N 차선 파일에 기대지 않는다.
  - `tests/`: 시험 40개가 통과한다.
    - `support`: `ScratchApp`, `AppHarness`, `WindowDriver`, 기록기, 문서 읽기와 그 시험 여덟.
    - `fixture`: 사본 시험 다섯, 근거 시험 여섯, 탐색 행의 성질 하나.
    - `surface`: 동작하는 것과 확인할 것 3의 탐침.
    - 빈 모듈 `start`, `finder`(S2-G7), `scenario`(S2-G10).
  - `docs/interfaces/hbstudio.md`(49.1~49.19): 표면, 시작의 차례와 유일한 조용한 실패, 탭·저장·물음·창 닫기·끝내는 차례, 상태 항목과 알림 기록, 모양, 세션, 명령·메뉴·경로 창, 파일 찾기 목록, 둘째 창과 안전 키, 문구의 표, 보장·의무·가정하면 안 되는 것, fixture·시험 대상·S2-G7의 사례 목록, 단계 표지의 자리, 확인할 것 1과 3, 계획과 다른 곳.
- **확인할 것 3: 그렇다.**
  - 근거 시험은 `surface/probe.rs`의 `probe_check_3_a_second_window_opens_and_is_driven_beside_the_main_window`이고 통과했다.
  - 주 창(셸, 준비한 배치의 창 선택지)과, 앱의 갱신에서 `App::open_window`로 연 둘째 창(제 모양, 키트 `TextInput`)이 함께 있다. 둘째 창은 제 포커스, 입력기의 글, 키를 받는다.
  - 한 창의 키는 다른 창에 닿지 않는다. 셸의 `ctrl-shift-p`는 둘째 창에서는 팔레트를 열지 않고 주 창에서는 연다.
  - 앱이 둘째 창을 닫으면 주 창과 셸이 남는다.
  - 그래서 OD-17은 (a)다. 설정 창의 뿌리는 S2-G6까지 단계 표지라 탐침에는 키트의 칸을 썼다.
- **확인할 것 1: 그렇다.** 행 1이 `gpui_platform`을 `hbstudio`의 일반 의존으로 넣었고, 이 행의 핵심 gate에서도 `layers` 단계가 통과했다. `layers.json`은 고치지 않았다. `main.rs`는 아직 `gpui_platform`을 부르지 않는다(단계 표지).
- **계획과 달라진 곳과 이유**(`hbstudio.md` 49.19의 1~9).
  1. `start`는 `Result<Entity<Assembly>, StartError>`이고 `Assembly`는 엔티티다. 계획은 `Result<Assembly, …>`와 `&self` 메서드였다. 바뀌는 상태(탭의 지도, 알림, UI 상태가 답한 뒤에 생기는 창)를 쥐고 사건을 내는 것은 gpui에서 엔티티의 일이다(AGENTS 11, G-10).
  2. `StartError`에 `Keymap`과 `Registration`을 더했다. `Window`는 사건 `AssemblyEvent::WindowFailed`로 온다. 창은 UI 상태가 답한 뒤에 열리므로 `start`가 돌아올 때는 그 실패를 모른다.
  3. `AssemblyEvent::Quit`을 더했다. 시험 플랫폼의 `quit`은 아무것도 하지 않는다. 그래서 "UI 상태 쓰기의 답 전에는 끝나지 않는다"를 시험이 볼 길은 사건뿐이다.
  4. `MENU`는 (이름, 명령 id)의 짝이다. 메뉴가 팔레트의 명령을 id로 돌리므로 쓸 수 있는 때와 동작이 팔레트와 같다.
  5. 명령 id 일곱, 이유 넷, 그리고 `설정: 설정 파일 열기`가 꺼지는 때(폴더를 모름, 아직 읽지 않음, 파일 없음)를 정했다.
  6. 상태 줄의 값과 함수, 문구 함수 열여덟을 본문까지 썼다. 보이는 글을 물결 꾸러미가 지어내지 않도록 함수로 고정하고 표로 시험했다.
  7. `NoticeLog`의 본문과 표 시험을 행 c1이 썼다. 계획은 표 시험을 S2-G7에 두었다. 순수 값이고 규칙이 계획에 다 있어, 물결 꾸러미가 고칠 수 없는 `surface`에서 고정된다.
  8. 설정 항목의 낱말:
     - 넷째 문제(`changed_on_disk`)는 `디스크의 설정 파일이 바뀜`이다. 설정 창의 같은 거절의 글을 따랐다.
     - `{키}`는 설정 창의 항목 이름이다.
     - 저장하지 못한 값은 `설정이 저장되지 않음: {이름}`이다.
     - 계획은 문제 넷에 낱말 셋만 적었다.
  9. `save`가 곧바로 돌려준 `Err`는 문서 항목이 아니라 메시지 항목의 알림이다. 그 `Err`는 스냅샷을 바꾸지 않기 때문이다.
  - 그 밖에:
    - 시작에서 모델을 등록보다 먼저 만든다. 패널의 공장이 모델을 쥔다(49.19의 읽기 7).
    - `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX`의 사실 시험(계획 7.4의 8)은 그 이름이 행 b에서 오므로 이 행에 없다.
- **시험 틀의 `allow` 하나.** `tests/support/mod.rs`의 `AppHarness`와 그 `impl`에 `#[allow(dead_code, reason = …)]`를 달았다.
  - 행 c1에서는 `Assembly::start`가 단계 표지라 부를 곳이 없다. 단계 표지를 보는 시험은 그것을 지우는 꾸러미에만 둔다(결정 9절).
  - S2-G7과 S2-G10이 이것을 쓰지만 이 파일은 고칠 수 없다.
  - `expect`로 하면 S2-G7이 쓰기 시작할 때 그 빌드가 깨진다.

## 수용 기준별 근거

꾸러미 전체(행 1~3)를 대조한다. 행 1과 2는 그 커밋의 차이와 이 행의 gate로 확인한 것만 적는다.

1. **네 크레이트가 있고, `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, 시험과 G-3이 갖춰져 있다.**
   - 행 1:
     - 뿌리 `Cargo.toml`: `members`에 넷, `[workspace.dependencies]`에 넷과 `hbs_ui`, `hbs_shell`(계획 9의 표 그대로).
     - 네 매니페스트: `hbs_view_source`에 `fixtures = ["dep:hbs_plan","hbs_plan/fixtures"]`와 S2-GM의 `[[example]] measure`, `hbstudio`에 `[lib]`과 `[[bin]]`, 그리고 `gpui_platform` 일반 의존.
     - `Cargo.lock`: 네 크레이트의 `[[package]]` 항목만 더해졌다.
   - 컴파일:
     - 핵심 gate의 clippy 두 번(모든 기능)이 네 크레이트에서 통과했다.
     - 기능 없이 `.\tools\cargo.ps1 check -p hbstudio`가 통과했다.
     - 두 뷰(`hbs_view_explorer`, `hbs_view_settings`)에는 `fixtures` 기능이 없다(계획 8.1).
   - `hbstudio`에서 동작하는 것과 그 시험:

     | 동작하는 것 | 시험 |
     |---|---|
     | `AppInputs` | `surface/inputs.rs` |
     | `StartError`의 글, `AssemblyEvent` | `surface/values.rs` |
     | `NoticeLog` | `surface/notices.rs`(걸음 표, 찬 기록) |
     | 상태 줄의 함수와 종류 | `surface/status.rs` |
     | 문구 함수와 물음 | `surface/text.rs` |

   - fixture 여섯마다 사본 시험과 근거 시험이 있다. 근거는 `ux.md` 1, 2.1.1~2.1.3, 3, 4.7, 11, `hbs_shell.md`, `hbs_view_source.md`, `hbstudio.md` 49.14다. 탐색 행 fixture는 계약 27의 `snapshot_small()`의 깊이 0 항목과 같은지 본다.
   - 시험되지 않는 real 코드: `Assembly`와 `Models`의 접근자, `open_folder`. 그 값은 단계 표지 뒤에만 생긴다.
   - 세 뷰(행 2): 각 문서의 시험 대상 표가 있고, 이 gate에서 시험 33, 34, 20개가 통과했다.
2. **확인할 것 1과 3.** `hbstudio.md` 49.18과 위 "행 3"에 있다. 둘 다 "그렇다"이고 OD-17은 (a)다.
3. **네 설명 문서.**
   - `hbstudio.md`:
     - 49.2: 표면.
     - 49.15: 보장, 의무, 가정하면 안 되는 것.
     - 49.16: fixture, 시험 대상, 사례 목록.
     - 49.1과 각 절: 출처.
   - 세 뷰의 문서는 행 2가 썼다: `hbs_view_explorer.md` 49.1~49.13, `hbs_view_settings.md` 49.1~49.14, `hbs_view_source.md` 1~9절.
4. **뒤의 범위가 매니페스트, lock, 정책, fixture, 시험 틀, 문서를 고칠 필요가 없다.**
   - 매니페스트:
     - `hbstudio`는 `gpui_platform`, 세 뷰, `hbs_text`, 시험용 `hbs_plan` `fixtures`를 이미 선언한다.
     - S2-G7이 쓸 앱 폴더는 `hbs_workspace`(행 a2)를 거쳐 오므로 `hbs_files`가 필요 없다.
     - `hbs_view_source`는 2부의 의존을 이미 선언한다.
   - 시험 모듈과 틀:
     - `tests/hbstudio.rs`가 `start`, `finder`, `scenario`를 이미 선언한다.
     - `AppHarness`는 다시 시작(둘째 앱, `cx_a`와 `cx_b`)까지 다룬다.
   - 문서: `hbstudio.md`가 S2-G7의 본문 규칙(49.3~49.13)과 사례 목록(49.16)을 적는다.
   - 정책: 고치지 않았다.
   - 시험 플랫폼의 한계 하나: `simulate_close`는 콜백의 답만 주고 창을 닫지 않는다. 틀과 시험에 적었다.
5. **1단계와 앞 계약의 시험.**
   - 다른 크레이트의 소스와 시험은 바뀌지 않았다.
   - 핵심 gate는 네 크레이트만 시험했다(Selection 줄).
   - 뿌리 `Cargo.toml`과 `Cargo.lock`이 바뀌었으므로 나머지 크레이트는 병합 뒤 전체 gate가 본다(Note 줄).
6. **핵심 gate.** PASS. 출력은 아래에 있다.

## 설계 결정과 이유

- **조립은 엔티티이고 창의 실패는 사건이다**(49.19의 1~3). 창이 UI 상태 읽기 뒤에 연다는 계획 7.4의 1을 지키면서, `main`이 0이 아닌 코드를 낼 길과 시험이 끝내는 차례를 볼 길을 만들었다.
- **다른 크레이트의 단계 표지를 부르지 않는다.**
  - `SaveError`, `CreateError`, `ProjectError`, `OpenError`, `CreateFailure`, `FolderError`, `ShellError`는 `#[non_exhaustive]`다.
  - 모르는 갈래는 `_` 갈래가 `이 버전이 모르는 값 {Debug}`로 보인다(FB-2).
  - 셸의 글이 필요한 곳은 셸의 `Display`를 쓴다.
- **보이는 글은 모두 이 계약의 상수와 함수다**(49.14). `쓸 수 없음(이유)`는 설정 창의 `unavailable`을 다시 쓴다.
- **상태 줄은 `StatusKind`를 함께 싣는다**(ER-1). `StatusTone`은 `PartialEq`가 없어 줄에 두지 않고, 종류의 함수로 준다.
- **탐색 행 fixture는 깊이 0의 셋만 담는다**(G-16). 펼친 테스트 파일의 행은 행 a2의 색인을 읽는다.
- **다시 시작은 둘째 앱이다.** 키 바인딩이 앱마다 한 번만 들기 때문이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-CGc1\scope.txt base=3fbfdeab5aedc87fd115b203398758b3d5aec1e1; 77 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 77 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 238 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 184 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 830 files outside legacy/ (830 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 83 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_explorer, hbs_view_settings, hbs_view_source, hbstudio]; crate entries []; readers of changed files [hbs_view_explorer (docs/interfaces/hbs_view_explorer.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 404 file(s) from 27 dep-info file(s); none under legacy/, every .rs file scanned; 77 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌렸다. gate는 커밋 `22c9615`과 같은 작업 트리에서 돌았고, 그 뒤에 고친 것은 없다. 전체 로그는 `D:\hbstudio-wt\g2\target\gate-row3.log`에 있다.

## 계약과 다른 점, 남은 것

- 계획과 다른 곳은 위 1~9와 `hbstudio.md` 49.19에 있다.
- 남은 단계 표지 셋은 S2-G7이 지운다(49.17):
  - `StartError::NotInThisStage`
  - `open_document`의 빈 본문
  - `main.rs`가 곧바로 끝나는 것
- 시험하지 못한 것:
  - `Assembly`와 `Models`의 접근자, `open_folder`.
  - `create_failed_text`의 `AlreadyOpen`. 그 `DocumentId`에 공개 생성자가 없다.
  - 실제 Windows의 두 창. 소유자 화면 확인표로 간다.
- `COMPLETION_ITEMS_MAX`의 사실 시험은 행 c2의 몫이다.

## 의존성과 lock 변경

- 행 3: 없음.
- 꾸러미 전체(행 1): `Cargo.lock`에 `[[package]]` 넷(`hbs_view_explorer`, `hbs_view_settings`, `hbs_view_source`, `hbstudio`)이 더해졌다. 새 외부 크레이트는 없다. 새 사용자는 `gpui`(네 크레이트)와 `gpui_platform`(`hbstudio`)이다. 장부 정리는 주도 세션의 몫이다.

## 리드에게 요청

1. **`ux.md`에 적을 것.**
   - 49.14의 [출발점] 글 전부.
   - `외 {n}건`과 `버린 알림 {d}건`의 꼴.
   - 설정 항목의 넷째 낱말과 `: {이름}`, `설정 파일 없음`.
   - 상태 항목의 아이콘과 색조(49.7의 4), `NOTICES_MAX = 100`.
   - `ux.md` 1의 메시지 항목에 "메뉴가 돌리지 못한 명령"과 "곧바로 거절된 저장"을 더할지.
2. **판정.** 계획과 다른 곳 1~9. 특히 1(엔티티), 2와 3(사건), 7(`NoticeLog`), 9(곧바로 거절된 저장).
3. **판정.** 49.19의 읽기 1~7.
4. **소유자 화면 확인표 1차에 더할 것.** 상태 항목 셋의 모양과 툴팁, 알림의 활성, 디스크에서 바뀐 파일의 물음, 설정 창(둘째 창)의 열기·닫기·활성 전환, 경로 창, 세션 복원, 창이 뜨기까지.
5. **행 c2(S2-CGc2)에 더할 것.**
   - `surface/facts.rs`에 `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX`.
   - fixtures의 자기 파일에 `expected_commands_part2()`.
6. **4단계 계약에 넘길 기록.** 설정 창과 시스템 경로 창에는 "안전 상태로" 키가 닿지 않는다(49.13).
7. **행 1과 2의 소절.** 이 보고에는 그 행의 소절이 없다. 주도 세션이 받아 둔 그 보고를 더해 주기 바란다. 이 보고를 report.md로 저장하는 것도 주도 세션에 부탁한다.

ROW 행 3 22c9615edac5a5f074bb4ecdecc1ba1645ce698a gate=PASS

## 부록 A: 행 1을 닫은 에이전트의 보고

행 1은 끝났다. 네 크레이트를 작업공간에 들였고 핵심 gate가 PASS다. 커밋은 `18216881db3f96adffeead5a93dca2c0f75391e3`, 작업 트리는 깨끗하다. `D:\hbstudio-wt\coord\packages\S2-CGc1\report.md` 쓰기가 막혀서 보고서 전체를 아래에 넣는다. 주도 세션이 그 파일에 옮겨 주기 바란다.

# S2-CGc1 보고
- rev: 14 | package: S2-CGc1 | status: done (행 1까지. 다음 행은 각자 이 파일에 소절을 더한다)
- branch: pkg/S2-CGc1 | commit: 18216881db3f96adffeead5a93dca2c0f75391e3 (행 1) | gate: PASS (행 1)

## 변경 요약

### 행 1

- 커밋: `18216881db3f96adffeead5a93dca2c0f75391e3` (base `3fbfdeab5aedc87fd115b203398758b3d5aec1e1` 위의 커밋 하나).
- 한 일 (`tools\README.md`의 "Adding a crate" 순서):
  1. **계층 정책은 확인만 했다.** `tools\policy\layers.json`은 고치지 않았다. 네 크레이트가 이미 다 맞게 적혀 있다.
     - 뷰 셋(`hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`): `layer: ui`, gpui는 `all`, 의존은 `hbs_ui, @model, @pure_data`. `sets.views`에 셋이 다 있다.
     - `hbstudio`: `layer: exe, gpui: all`, 의존은 `@pure_data, @model, @ui`.
     - 아래 매니페스트의 간선은 모두 이 안에 든다. `hbs_testkit`은 `devOnly`라 dev로만 쓴다. reach 규칙에 걸리는 경로는 없다.
  2. **뿌리 `Cargo.toml`:** `members`에 네 크레이트를 넣었다. `[workspace.dependencies]`에 경로 항목 여섯을 넣었다: `hbs_ui`, `hbs_shell`, `hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio`(계획 9절).
  3. **네 매니페스트:** 계획 9절의 표대로 쓰고, 2부(행 c2, S2-G9, S2-G10)가 쓸 의존까지 선언했다. 넷 다 `[lints] workspace = true`다. 내용은 아래 "의존성과 lock 변경"에 있다.
  4. **`Cargo.lock`:** `.\tools\cargo.ps1 metadata --format-version 1`로 바꿨다. `--locked`도 `update`도 쓰지 않았다. 바뀐 것은 네 크레이트의 `[[package]]` 항목 넷(+52줄)뿐이고, 다른 항목은 그대로다.
  5. **더하지 않은 것:**
     - `clippy.toml`: 네 크레이트 모두 순수 크레이트도 `@spawn`도 아니다.
     - `testBins.map`: 네 크레이트의 시험은 다른 패키지의 실행 파일을 쓰지 않는다. `hbstudio`의 bin은 cargo가 자기 시험을 위해 짓는다.
  6. **시험 대상:** 크레이트마다 통합 시험 대상 하나(`tests\<크레이트>.rs`)를 두었다. 머리 주석에 모듈은 폴더로 나눈다고 적었다. 자기 `fixtures`를 읽는 `hbs_view_source`와 `hbstudio`에는 `hbs_shell`과 같은 `compile_error!` 가드를 넣었다.
  7. **컴파일되는 빈 골격:**
     - `hbs_view_source`: `src\lib.rs`, `src\fixtures\mod.rs`(머리 주석만), `examples\measure\main.rs`(S2-GM이 쓸 자리, `fn main() {}`).
     - `hbs_view_explorer`, `hbs_view_settings`: `src\lib.rs`(머리 주석만).
     - `hbstudio`: `src\lib.rs`, `src\fixtures\mod.rs`(머리 주석만), `src\main.rs`(`fn main() {}`).
     - 표면, 단계 표지, 설명 문서는 다음 행들의 몫이라 넣지 않았다.
  8. **S2-GM의 `[[example]]`:** `hbs_view_source`에 `name = "measure"`, `path = "examples/measure/main.rs"`, `test = true`로 두었다.
     - `hbs_ui` gallery와 같은 방식이다. `cargo test`가 예제를 시험 모드로 짓고, S2-GM이 쓸 창 없는 시험을 돌린다.
     - 계획 10.2절의 S2-GM 범위 `crates/hbs_view_source/examples/measure/**`가 이 자리를 덮는다.
- 확인 (모두 `--locked`):
  - `cargo check -p <네 크레이트> --all-targets --all-features`: 통과.
  - 기능 없이 `cargo check -p <네 크레이트> --lib --bins --examples`: 통과. 수용 기준 1의 "fixtures 기능이 있을 때와 없을 때" 가운데 골격의 몫이다. 시험 대상은 가드 때문에 `--all-features`로만 짓는다. 기존 크레이트와 같다.
  - 핵심 gate: PASS.
- **확인할 것 1의 답: 통과한다.** 물음은 `gpui_platform`이 `layer: exe, gpui: all` 크레이트의 normal 의존일 때 `layers` 단계를 통과하는가였다.
  - 근거 1, gate: `hbstudio`의 `[dependencies]`에 `gpui_platform.workspace = true`가 있다. 이 매니페스트로 핵심 gate의 `layers` 단계가 통과했다: `[gate] Layers: 23 workspace crate(s) checked against the policy; ...`, 마지막 줄 `[gate] PASS (core: ...)`.
  - 근거 2, `cargo metadata`: `hbstudio -> gpui_platform` 간선이 `kind: null`(normal), `optional: false`로 나온다.
  - 근거 3, 정책 코드: `tools\gate.ps1`의 `Test-Layers`는 `gpuiMode`가 `all`이 아닐 때만 `gpui_platform`을 거부한다. `hbstudio`의 항목은 `gpui: all`을 직접 적고 있다.
  - 근거 4, 빌드: clippy(`--bins` 포함)와 시험 빌드에서 `gpui_platform`이 `hbstudio`의 의존으로 함께 지어졌다.
  - 핵심 gate는 "기능 없는 실행 파일" 단계를 돌리지 않는다. 그것은 병합 뒤 전체 gate가 본다.
  - 이 답을 `hbstudio.md`에 적는 것은 그 문서를 쓰는 행의 몫이다(이 행의 경로 밖).
- 계획과 달라진 곳과 이유:
  1. **`hbs_view_source`의 `hbs_plan`:** 계획 9절에는 dev 의존(`fixtures`)만 있다. 그것에 더해 optional normal 의존으로도 선언했다. 크레이트 자신의 `fixtures`만 이것을 켠다: `fixtures = ["dep:hbs_plan", "hbs_plan/fixtures"]`.
     - 이유: 행 c2의 `scenario_cases()`는 기대 완성 라벨을 계약 25의 표 `hbs_plan::fixtures::completion_cases()`에서 "참조로" 가져온다(계획 5.4, S2-C 계획 8절: G의 fixture는 완성 표를 따로 쓰지 않는다). 그런데 `src\fixtures\`의 코드는 normal 의존만 부를 수 있고, 행 c2는 매니페스트를 고치지 않는다.
     - gate 규칙: gate의 `fixtures` 경로 규칙은 "자신의 `fixtures`만 켜는 optional 의존"을 허용하고, `layers`도 통과했다. 기본 빌드에서는 꺼져 있다. 같은 간선이 dev로 이미 있어서 lock에는 더해지는 것이 없다.
     - 쓰이지 않게 될 때: 행 c2가 표를 id로 가리키고 시험에서 찾기로 하면 이 optional 의존은 쓰이지 않는다. 그러면 지워도 된다.
  2. **`hbstudio`의 dev 의존:** 계획의 "fixtures features"를 넷으로 정했다. 모두 `fixtures`를 켠다.
     - `hbs_workspace`: `PROJECT_FILES`(S2-G7).
     - `hbs_shell`: `expected_keymap()`, `expected_close_window()`, `layout_text_v1()`(계획 8.1의 S2-G7 줄).
     - `hbs_view_source`: `scenario_cases()`(S2-G10).
     - `hbs_plan`: 합친 시나리오의 완성 표(계획 1.2 wave 3).
     - `hbs_ui`의 `fixtures`는 넣지 않았다. 계획 8.1에서 `hbstudio`가 읽는 `hbs_ui` fixture는 없다.
     - `hbstudio` 자신의 기능은 `fixtures = []`다. c1의 fixture는 손으로 쓴 표라서 다른 크레이트의 fixture가 필요 없다.
  3. **두 뷰에는 `fixtures` 기능이 없다:** `hbs_view_explorer`와 `hbs_view_settings`는 계획 8.1대로 계약 fixture가 없고, 사례를 계약 27의 fixture 위에 쓴다. dev는 계획 9절의 "as above"대로다: `gpui` test-support, `hbs_ui`와 `hbs_workspace`의 `fixtures`, `hbs_testkit`.
     - 부록 G8의 "explorer also `hbs_text` if it names `LineId`"는 따르지 않았다. 최종 계획 7.2의 활성화는 `Start`와 `Test(key)`만 쓰고, 최종 계획 9절의 표에도 `hbs_text`가 없다.
  4. **`hbstudio`의 대상 이름:** `[lib] path = "src/lib.rs"`를 적고 `[[bin]] name = "hbstudio"`를 두었다(계획 7.4). lib, bin, 통합 시험 대상이 모두 `hbstudio`라는 이름을 쓴다. 시험 실행 파일은 해시가 붙어 서로 다르고, 시험 빌드에서 충돌 경고는 없었다.
- 주도 세션에 넘길 요청:
  1. 위 다른 점 1(`hbs_plan`을 optional normal 의존으로 둔 것)을 받을지 정해 주기 바란다.
  2. **S2-GM의 측정 플랫폼:** 고정된 Zed 커밋의 `gpui_platform`에는 `headless()`가 있다. 창 없이 실제 Windows 플랫폼(실제 글자 체계)으로 앱을 만든다.
     - 계획 10.2와 OD-25 (a)는 시험 플랫폼의 글자 체계로 잰다고 적는다. 그래서 dev 의존에 `gpui_platform`을 넣지 않았다.
     - S2-GM이 headless로도 재기를 바란다면 `hbs_view_source`의 dev 의존에 `gpui_platform` 한 줄이 필요하다. S2-GM 범위에는 매니페스트가 없으므로 이 결정은 이 꾸러미 안에서 해야 한다.
  3. 뿌리 `Cargo.toml`과 `Cargo.lock`이 바뀌었지만 핵심 gate는 선택된 네 크레이트만 봤다. 병합 뒤 전체 gate(`--locked`, 기능 없는 실행 파일 빌드 포함)를 돌려 주기 바란다.
  4. 원장: 새 외부 크레이트는 없다. 새 사용처는 `gpui`(네 크레이트)와 `gpui_platform`(`hbstudio`의 normal 의존)이다.

## 수용 기준별 근거

행 1의 몫만 적는다.

1. 네 크레이트가 작업공간에 있고, 기능을 켜도 꺼도 컴파일된다. 근거는 위의 두 `cargo check`, 핵심 gate의 clippy 두 번(`--all-features`), 시험 빌드다. 표면, fixture, 시험은 다음 행들의 몫이다.
2. 확인할 것 1은 위 "확인할 것 1의 답"에 있다. 확인할 것 3은 이 행의 몫이 아니다.
4. 매니페스트와 lock에 계획 9절의 의존을 모두 선언했다. 2부(행 c2, S2-G9, S2-G10)와 S2-GM이 쓸 간선도 들어 있다. 정책은 고치지 않아도 맞는다.
5. 1단계와 앞 계약의 크레이트는 고치지 않았다. lock에서 바뀐 것은 새 항목 넷뿐이다.
6. 핵심 gate PASS (아래).

## 설계 결정과 이유

위 "계획과 달라진 곳과 이유" 1~4.

## gate 출력

행 1, 커밋 `18216881db3f96adffeead5a93dca2c0f75391e3`의 작업 트리(커밋 직전, 같은 내용):

```text
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 220 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 171 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 771 files outside legacy/ (771 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 54 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files [hbs_view_explorer, hbs_view_settings, hbs_view_source, hbstudio]; crate entries []; readers of changed files []; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 317 file(s) from 27 dep-info file(s); none under legacy/, every .rs file scanned; 65 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 행 1이 계획과 다른 곳은 위 "계획과 달라진 곳과 이유"에 있다.
- 남은 것은 다음 행들의 몫이다: 표면, fixture, 시험 틀, 설명 문서 넷, 확인할 것 3.

## 의존성과 lock 변경

- `crates\hbs_view_source\Cargo.toml`
  - normal: `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_plan`(optional, `fixtures`만 켠다).
  - dev: `gpui`(test-support), `hbs_ui`(fixtures), `hbs_workspace`(fixtures), `hbs_plan`(fixtures), `hbs_testkit`.
  - 기능: `fixtures = ["dep:hbs_plan", "hbs_plan/fixtures"]`.
  - `[[example]] measure` (`test = true`).
- `crates\hbs_view_explorer\Cargo.toml`, `crates\hbs_view_settings\Cargo.toml`
  - normal: `gpui`, `hbs_ui`, `hbs_workspace`.
  - dev: `gpui`(test-support), `hbs_ui`(fixtures), `hbs_workspace`(fixtures), `hbs_testkit`.
- `crates\hbstudio\Cargo.toml`
  - `[lib]`, `[[bin]] hbstudio`.
  - normal: `gpui`, `gpui_platform`, `hbs_ui`, `hbs_shell`, `hbs_workspace`, `hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbs_text`.
  - dev: `gpui`(test-support), `hbs_workspace`, `hbs_shell`, `hbs_view_source`, `hbs_plan`(모두 fixtures), `hbs_testkit`.
  - 기능: `fixtures = []`.
- 뿌리 `Cargo.toml`: members 넷, workspace 의존 경로 항목 여섯.
- `Cargo.lock`: 새 `[[package]]` 항목 넷(`hbs_view_explorer`, `hbs_view_settings`, `hbs_view_source`, `hbstudio`). 다른 변경과 새 외부 크레이트는 없다.

## 리드에게 요청

- 행 1: 위 "주도 세션에 넘길 요청" 1~4.

파일 (worktree `D:\hbstudio-wt\g2`):
- 매니페스트와 lock: `D:\hbstudio-wt\g2\Cargo.toml`, `D:\hbstudio-wt\g2\Cargo.lock`, `D:\hbstudio-wt\g2\crates\hbs_view_source\Cargo.toml`, `D:\hbstudio-wt\g2\crates\hbs_view_explorer\Cargo.toml`, `D:\hbstudio-wt\g2\crates\hbs_view_settings\Cargo.toml`, `D:\hbstudio-wt\g2\crates\hbstudio\Cargo.toml`
- 골격과 시험 대상: 각 크레이트 폴더의 `src\lib.rs`, `tests\<크레이트>.rs`. 그 밖에 `D:\hbstudio-wt\g2\crates\hbs_view_source\src\fixtures\mod.rs`, `D:\hbstudio-wt\g2\crates\hbs_view_source\examples\measure\main.rs`, `D:\hbstudio-wt\g2\crates\hbstudio\src\fixtures\mod.rs`, `D:\hbstudio-wt\g2\crates\hbstudio\src\main.rs`
- gate 전체 출력: `D:\hbstudio-wt\g2\target\c1-gate.txt`

ROW 행 1 18216881db3f96adffeead5a93dca2c0f75391e3 gate=PASS

## 부록 B: 행 2를 닫은 에이전트의 보고

report.md 쓰기가 막혔다(도구가 "Subagents should return findings as text, not write report files"로 거절했다). 그래서 brief.md의 "보고"대로, 그 파일에 넣을 내용을 아래에 전부 싣는다. 파일이 아직 없으므로 AGENTS.md 8절의 형식으로 썼다. 주도 세션이 D:\hbstudio-wt\coord\packages\S2-CGc1\report.md에 옮겨 주기 바란다.

===== report.md 내용 시작 =====
# S2-CGc1 보고
- rev: 14 | package: S2-CGc1 | status: done (행 2까지. 남은 행은 그 행을 닫는 에이전트가 이 파일에 더한다)
- branch: pkg/S2-CGc1 | commit: f0a7af29e90f092dbac0e61ee4b3c1cbcb357350 | gate: PASS

## 변경 요약

### 행 2

- 커밋: `f0a7af29e90f092dbac0e61ee4b3c1cbcb357350`. 행 1 `18216881db3f96adffeead5a93dca2c0f75391e3` 위이고, base는 `3fbfdeab5aedc87fd115b203398758b3d5aec1e1`이다.
- 행을 닫으며 한 일:
  - `git status --porcelain`으로 바뀐 경로 44개를 보았다. 모두 세 단위의 경로 안이다(`crates/hbs_view_{source,explorer,settings}/{src,tests}/**`, `docs/interfaces/hbs_view_{source,explorer,settings}.md`). 밖은 바뀌지 않았다.
  - `.\tools\cargo.ps1 fmt --all`을 돌렸다. 핵심 gate는 첫 번에 통과했다. 손으로 고친 것은 없다.
  - gate 뒤에 `.\tools\cargo.ps1 check -p hbs_view_source -p hbs_view_explorer -p hbs_view_settings --lib --examples --locked`를 기능 없이 돌렸다. 통과했다. 수용 기준 1의 "`fixtures` 없이"에 대한 근거다.
  - 통과한 그대로 커밋했다. 작업 트리는 깨끗하다.

#### 단위: hbs_view_source 1부
- `src/lib.rs`(고침): 상수 셋(`SOURCE_INDENT_DEFAULT = 2`, `SOURCE_COMMENT_PREFIX = "#"`, `SOURCE_DEFAULT_LINE_BREAK = LineBreak::Lf`)과 다시 내보내기.
- `src/notice.rs`(새):
  - `SourceViewError`, `SourceNotice`, `SourceViewEvent`, 그리고 두 열거의 `Display`. 두 열거는 `#[non_exhaustive]`다.
  - 문구 상수 `NOTICE_TARGET_GONE`, `ERROR_UNKNOWN_DOCUMENT`.
- `src/services.rs`(새): `SourceServices::new(documents, navigator)`. 필드는 비공개이고 `Clone`이다.
- `src/view.rs`(새): `SourceView`(단계 표지)와 `SourceViewFrame`.
  - `new`는 받은 것을 쥐고 포커스 핸들을 만들고 단계 표지의 글을 그린다.
  - `document()`는 동작한다. `perform`과 `reveal`은 `Err(NotInThisStage)`를 돌려준다.
  - `SourceViewFrame`은 비공개 필드와 접근자 여섯(`document`, `revision`, `text`, `generation`, `selection`, `editor`)을 둔다.
- `src/fixtures/mod.rs`(고침)와 `src/fixtures/part1.rs`(새): `expected_part1_values()`, `part1_quotes()`(설계 6.2, `ux.md` 4.2와 4.8의 문장), `expected_message_rows()`.
- `tests/`(시험 20개):
  - `fixture`: 사본 시험과 근거 시험. 설계 06, `ux.md`, 이 문서 4절의 표를 `include_str!`로 읽는다.
  - `part1`: 단계 표지를 보는 시험 하나. S2-G2가 다시 쓴다(결정 9절).
  - `support`: 시험 틀 `Harness<V>`, `Recorder<E>`, `SourceHarness`, `Scratch`와 틀 자체의 시험.
  - `surface`: 키트가 옵션 셋을 받는가, 알림과 오류의 글, trait, 뷰마다 자기 문서를 쥐는가, 포커스.
- `docs/interfaces/hbs_view_source.md`(새): 근거, 표면, 1부의 동작(3.1~3.8, S2-G2가 따를 규칙), 알림과 오류의 글, 호출자의 의무, 가정하면 안 되는 것, 단계의 자리, fixture와 시험 대상과 틀과 사례 목록, 측정 예, Zed와 다른 점과 출처, 계획과 다른 곳(11절).

#### 단위: hbs_view_explorer
- `src/lib.rs`(고침).
- `src/strings.rs`(새): 상수 18개와 메모 함수 셋(`failure_note`, `issue_note`, `open_error_note`).
- `src/rows.rs`(새): `ExplorerRowKind`, `ExplorerRow`, `ExpandedSet`, `TagFilter`, 그리고 단계 표지인 `visible_rows`.
- `src/source.rs`(새): 키트의 `TreeSource`를 구현하는 `ExplorerSource`.
  - 트리 식별은 세대, 항목 번호, 테스트 번호로 짓고 경로의 글은 쓰지 않는다.
  - 식별의 표와 부모의 표는 한 번만 짓는다. 복제는 `Arc` 하나다.
- `src/view.rs`(새): `ExplorerServices`, `ExplorerState`, `ExplorerFrame`, `ExplorerError::NotInThisStage`, `ExplorerEvent`, `ExplorerView`, `create_explorer`.
  - 뷰의 메서드: `new`, `set_tag_filter`, `set_project_state`, `frame`, `filter_focus_handle`, `Focusable`, 그리고 단계 표지인 `render`.
- 단계 표지는 `visible_rows`와 `render` 두 곳뿐이다.
- `tests/`(시험 33개):
  - `support`: `ExplorerHarness`(진짜 `Documents`, `Project`, `Navigator` 위에 연 탐색 창), `TreeHarness`, `Recorder`, `Scratch`, `write_project`, 디스크 없이 5만 항목까지 짓는 `wide_snapshot`, 문서를 읽는 `section`, `spec_table`, `code_spans`.
  - `surface/{strings,values,source,view}`: 동작하는 것마다의 시험, 문구의 사본 시험과 근거 시험(문서의 표와 `ux.md` 2.1, 2.1.3, 3, 4.7).
  - `explorer`: 빈 모듈. S2-G5가 채운다.
- `docs/interfaces/hbs_view_explorer.md`(새, 49.1~49.13): 표면, 행 규칙, 문구 표, 메모 함수와 아이콘 표, 거르기, 행 원천과 비용, 상태와 기록과 사건, 키와 활성, 단계의 자리, 보장과 의무와 가정하면 안 되는 것, Zed와 다른 점, 사례 목록, 계획과 다른 곳과 읽기.

#### 단위: hbs_view_settings
- `src/lib.rs`(다시 씀).
- `src/items.rs`: 범주, 컨트롤, `SETTINGS_ITEMS`, `settings_item`.
- `src/keymap.rs`: 동작 `FocusSearch`와 `Close`, `SETTINGS_CONTEXT = "HbsSettings"`, `SETTINGS_SEARCH_KEYMAP`, `install_keymap`.
- `src/text.rs`: 고정 문구 16개, `FieldRefusal`, 문구 함수 14개.
- `src/frame.rs`: `SettingsFrame`과 그 부분, 종류마다의 `icon()`.
- `src/view.rs`: `SettingsServices`, `SettingsViewEvent`, `SettingsView`. `new`와 `frame`은 동작하고 render는 단계 표지다.
- `tests/`(시험 34개):
  - `support`: 시험 틀 `SettingsHarness`(스크래치 앱 폴더, 폴더 없는 틀, `draw_now`와 `draw`, 키, 기록기)와 문서를 읽는 `section`, `spec_table`, `code_spans`.
  - `surface/{items,keys,text,view}`: G-3의 사본 시험과 근거 시험, 문구 함수의 표, 키 등록, 생성자.
  - `settings`: 빈 모듈. S2-G6이 채운다. 단계 표지를 보는 시험은 결정 9절대로 여기에만 들어간다.
- `docs/interfaces/hbs_view_settings.md`(새): 표면, 동작, 문구표, 보장, 의무, 가정하면 안 되는 것, Zed와 다른 점, 사례 목록, 단계의 자리, 출처, 계획과 다른 곳(49.14).

## 수용 기준별 근거
행 2가 닿는 기준만 적는다.
1. 세 뷰 크레이트는 `fixtures`를 켠 상태와 끈 상태 모두에서 컴파일된다.
   - 켠 상태: 핵심 gate의 clippy와 시험(`--all-features`).
   - 끈 상태: `cargo check ... --lib --examples --locked`.
   - 고정 표와 문구는 G-3의 사본 시험과 근거 시험이 본다: 원문 뷰는 `tests/fixture/`, 탐색은 `tests/surface/strings.rs`, 설정은 `tests/surface/{items,keys,text}.rs`.
3. 세 설명 문서(`hbs_view_source.md`, `hbs_view_explorer.md`, `hbs_view_settings.md`)가 표면, 보장, 가정하면 안 되는 것, 호출자의 의무, 사례 목록, 출처를 적는다. `hbstudio.md`는 행 2의 몫이 아니다.
4. 단계 표지를 보는 시험은 그 표지를 지울 물결 꾸러미의 시험 폴더에만 있다:
   - `hbs_view_source/tests/part1/`(S2-G2)
   - `hbs_view_explorer/tests/explorer/`(S2-G5, 지금은 빈 모듈)
   - `hbs_view_settings/tests/settings/`(S2-G6, 지금은 빈 모듈)
   - 행 2는 매니페스트, lock, 정책을 고치지 않았다.
5와 6. 핵심 gate가 통과했다(아래). 1단계와 앞 계약의 시험은 핵심 gate의 선택(바뀐 파일의 주인인 네 크레이트)에 들지 않는다. 병합 뒤 주도 세션이 전체 gate로 본다.

## 설계 결정과 이유
행 2: 단위들이 정한 것은 "계약과 다른 점, 남은 것"의 행 2 목록에 있다. 행을 닫으며 새로 정한 것은 없다.

## gate 출력

### 행 2
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-CGc1\scope.txt base=3fbfdeab5aedc87fd115b203398758b3d5aec1e1; 55 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 55 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 232 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 180 include_str!/include_bytes! call(s) in 13 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 808 files outside legacy/ (808 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 78 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_explorer, hbs_view_settings, hbs_view_source, hbstudio]; crate entries []; readers of changed files [hbs_view_explorer (docs/interfaces/hbs_view_explorer.md), hbs_view_source (docs/interfaces/hbs_view_source.md)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 372 file(s) from 27 dep-info file(s); none under legacy/, every .rs file scanned; 73 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
시험 단계: `hbs_view_explorer` 33개, `hbs_view_settings` 34개, `hbs_view_source` 20개가 통과했고 실패는 0이다. `hbstudio`와 측정 예는 시험이 0개다(행 2의 몫이 아님).

## 계약과 다른 점, 남은 것

### 행 2

**hbs_view_source 1부**(문서 11절에도 있다)
1. **`SourceNotice::RenderFailed(SharedString)`를 더했다.** 계획 5.3의 5는 위젯의 `RenderFailed`를 알림으로 다시 내라고 하지만, 계획의 표면에 그 갈래가 없었다.
2. **`TargetNotInThisStage`를 `SourceNotice::NotInThisStage`로 바꿨다.**
   - `Test` 대상을 드러낼 때와, 1부에서 완성을 보이는 키(`CompletionRequested { typed: false }`)에 함께 쓴다.
   - 이유: 그러지 않으면 S2-G1 뒤의 `ctrl-space`가 1부에서 아무것도 보이지 않는다(G-1).
   - 계획 5.5와 10.2의 "S2-G9가 `SourceNotice::TargetNotInThisStage`를 지운다"는 이 이름으로 읽어야 한다.
3. **`CompletionUnavailable`과 `FixRefused`는 넣지 않았다.** 값의 타입(계약 27 행 b, 계약 22의 `FixRefusal`)이 base에 없다. 열거를 `#[non_exhaustive]`로 두었으니 행 c2가 더한다.
4. **두 열거에 `Display`를 두었다**(G-8, 부록 G4.3). 조립이 갈래를 하나하나 짜 맞추지 않으므로, 행 c2가 갈래를 더해도 `hbstudio`가 깨지지 않는다(G-14).
5. **`SourceViewFrame`의 1부 기록을 정했다.** 계획은 "editor's frame plus (part 2)"만 적었다. 1부의 사례(밖에서 온 변경 뒤의 캐럿, 배경 결과가 오기 전의 글)는 위젯의 선택과 글을 보아야 하는데, 뷰는 위젯을 내주지 않는다.
6. **계획이 정하지 않아 문서에 적은 읽기:**
   - 원인이 `Reload`이고 `span.old`가 쥔 글 전체이면 `Reset`이다.
   - 위젯이 쥔 판이 `before`가 아니거나 위젯이 `Replaced` 쌍을 거부하면 `Reset`이다.
   - 다른 판의 `Range`는 `TargetGone`이다.
   - `reveal`은 포커스를 옮기지 않는다.
   - 찾기는 BOM 뒤부터 한다. 모두 바꾸기는 `FIND_MATCHES_MAX`에 묶이지 않는다. 바꾸기가 `Stale`로 거부되면 알림을 낸다.
   - 1부의 `perform(ShowCompletions)`은 `Err(NotInThisStage)`다. S2-G9가 지우는 `SourceViewError::NotInThisStage`의 자리다.

**hbs_view_explorer**(문서 49.13에도 있다)
1. **`File(FileKind)` 대신 `File { expanded: Option<bool> }`로 했다.**
   - `FileKind`, `FileIndex`, `Tags`, `TestEntry`, `ProjectSnapshot::kind`/`index`/`unsaved`는 행 a2(S2-CGb2)가 들이는데, 그 행은 c1 뒤다.
   - 뷰는 `hbs_files`에 의존할 수 없다(`layers.json`).
   - 계획의 스케치에는 테스트 파일의 펼침이 들 자리도 없었다. 파일 종류는 `entry`로 스냅샷에 묻는다.
2. **계획이 "real"이라 한 `visible_rows`를 단계 표지로 두었다.** 규칙의 반(테스트 행, 거르기, 저장 안 됨, 색인의 메모)이 행 a2의 색인을 읽는다. 행 a만으로 쓴 본문은 a2 뒤에 결과가 바뀌어 G-16을 어긴다. 규칙은 문서 49.3~49.5에 다 적었고, 본문과 표 시험은 S2-G5가 쓴다.
3. **표면을 더했다:**
   - `ExplorerEvent { FilterRejected, RenderFailed }`: 거르기 칸의 거절을 보인다(ER-4).
   - `set_project_state`: 디스크 없이 지은 5만 항목 스냅샷을 뷰에 주는 길이다(사례 목록 7.2의 6).
   - 공개 `ExplorerSource`, `create_explorer`(G-8), `Focusable`, `filter_focus_handle`, `ExplorerState`.
   - 기록의 칸 `message`, `generation`, `builds`, `dropped`, `tree: Option<TreeFrame>`.
4. **`ExplorerRow`를 넓혔다.** `entry`는 `Option<u32>`다(잘림과 실패한 뿌리의 행은 항목이 아니다). `icon` 칸을 더했다.
5. **실패한 뿌리는 `Issue` 행 하나로 보인다.** 계획은 "with the root"만 적었다.
6. **[출발점]으로 정한 것**(brief의 "추측 금지"와 걸린다):
   - 문구: `보일 항목 없음`, `절대 경로가 아님`, `링크`, `깊이 한도를 넘음`, 메모 사이의 ` · `.
   - 메모의 꼴: `쓸 수 없음(이유: 자세히)`와 `{bytes}바이트, 한도 {limit}바이트`.
   - 아이콘 표. `NotIndexed`의 메모는 `찾는 중`이다.
   - 거르는 동안: 문제가 있는 폴더와 링크는 남는다. 펼침 요청은 아무것도 바꾸지 않으므로 `left`가 부모로 가지 않는다.
   - 테스트가 있는 테스트 파일은 키트 규칙으로 `enter`가 펼친다. 키보드로 그 파일을 바로 여는 길은 없고, 테스트 행으로 연다.
   - 링크를 활성으로 하면 그 경로의 `Start`로 간다. 테스트가 없는 테스트 파일은 잎이다.
   - 거르기의 이름은 유니코드 공백 모두에서 나눈다.
   - 배치는 칸, 상태 줄, 트리의 차례다. `NoFolder`와 처음 `Scanning`에서는 트리를 그리지 않는다.
7. **시험하지 않은 것:**
   - `open_error_note`의 "이 판이 모르는 갈래". `#[non_exhaustive]`라 시험에서 그 값을 지을 수 없다.
   - 시험 틀의 `keys`는 c1의 시험이 쓰지 않는다. S2-G5가 쓰므로 `#[allow(dead_code, reason = ...)]`를 달았다.
   - `open_folder` 도우미는 상대 경로가 거절되는 것만 본다.

**hbs_view_settings**(문서 49.14에도 있다)
1. **키는 앱의 키 묶음이다.** 문맥은 `HbsSettings`이고 `install_keymap`을 공개했다.
   - 조립은 시작 차례에서 셸의 `install_keymap` 뒤, `hbs_ui::install_text_input_keymap` 앞에 이것을 부른다. 계획 7.4의 1은 둘만 적었다.
   - 이유: `hbs_ui.md` T058이 문맥 있는 묶음을 보호 앞에 등록하라고 한다. 그래야 조합 보호가 이 키에도 걸린다.
   - 결과: 키 묶음이 키트 리스너보다 먼저 돈다. 그래서 테마 후보 목록이 열린 때의 `escape`는 뷰가 목록만 닫는다고 적었다.
2. **표의 꼴을 바꿨다.**
   - `SETTINGS_CATEGORIES`는 `[(SettingsCategory, &str); 2]`다.
   - `SETTINGS_ITEMS`는 범주와 컨트롤을 함께 가진 `[SettingsItem; 8]`이다.
   - "note"는 ST 표의 "비었을 때"를 옮긴 설명이다. 경로 항목의 메모 `다음에 띄우는 에이전트부터 적용`은 상수 `SETTINGS_NEXT_AGENT` 하나로 두었다.
3. **기록의 꼴을 정했다:** `SettingsFrame`과 그 부분(배너, 칸, 줄, 단추, 모르는 키 목록). 계획에는 항목 이름만 있었다.
4. **단계 표지는 비공개다.** `SettingsViewError::NotInThisStage`는 render에만 있다. 결과를 돌려주는 공개 메서드가 없어서이고, S2-G6이 지워도 공개 표면은 그대로다.
5. **`FieldRefusal`을 두었다.** 행 a2의 `SettingsError`가 아직 없다. S2-G6이 작업공간의 답을 이 값으로 옮긴다.
6. **[출발점]으로 정한 동작:**
   - 글 칸은 `Enter`를 누를 때와 포커스가 나갈 때 보낸다. 빈 칸을 보내면 `reset`이다.
   - `기본값으로`는 값이 `Unset`이면 꺼진다.
   - 검색은 순위 없이 표의 차례다. 범주를 누르면 검색이 비워진다.
   - 아이콘 표.
7. **다시 읽기와 첫 포커스.** 창을 열 때의 `Settings::reload`는 뷰의 `new`가 부른다(G-9: 규칙은 조립에 두지 않는다). 첫 포커스는 검색 칸에 준다.
8. **행 a2의 표면과 닿는 문장.** `Settings::set`과 `reset`, `SettingsError`, `BrokenFile`의 발췌는 아직 없다. 그래서 49.5와 49.6에서 이것과 닿는 문장은 계획 4.2와 4.3 그대로 적었다.

**행을 닫으며 본 것**
- 세 단위 사이에 이름이 어긋난 곳은 없었다. 세 크레이트는 서로를 부르지 않는다. gate가 처음에 통과해 고친 것이 없다.
- **설정 문서의 표는 시험이 읽지 않는다.** gate의 "readers of changed files"에 `hbs_view_settings.md`가 없다.
  - 설정 뷰의 근거 시험은 `ux.md`, 참고서, `quality-rules.md`만 `include_str!`로 읽는다.
  - 원문 뷰와 탐색은 자기 설명 문서의 표도 읽는다.
  - 그래서 `hbs_view_settings.md`의 문구표가 상수와 어긋나도 시험이 잡지 않는다.
- 확인할 것 1과 3, `hbstudio`, S2-GM의 `[[example]]`은 행 2의 몫이 아니다.
- 실제 창의 모양(세 뷰의 배치, 아이콘, 상태 줄)은 확인할 수 없다. 소유자 화면 확인표로 간다.

## 의존성과 lock 변경
행 2: 없음. 매니페스트, lock, 정책을 고치지 않았다.

## 리드에게 요청

### 행 2
1. **[출발점] 문구와 동작의 승인.** `ux.md`(3절, 11절)에 넣을지, 소유자 화면 확인표 1차에 올릴지 정해 달라.
   - 원문 뷰: `가려는 자리가 글에 없습니다`(`TargetGone`), `문서가 열려 있지 않습니다`(`UnknownDocument`).
   - 탐색: 위 "hbs_view_explorer" 6의 목록.
   - 설정, 글:
     - 검색: 검색 칸의 자리 문구 `설정 찾기`, `일치하는 설정 없음`.
     - 항목과 이유: 항목 설명 8개, 경로의 이유(`파일 없음`, `파일이 아님`, `확인하지 못함: …`), 값의 이유 4개, `잘못된 값 …`, `받지 않는 값: …`.
     - 배너: 배너의 글들, `디스크의 설정 파일이 바뀜`.
     - 그 밖: `가장 작은 크기`와 `가장 큰 크기`, `{key} = {raw}`.
   - 설정, 동작: 위 "hbs_view_settings" 6의 동작.
2. **모르는 값의 글을 하나로 맞추기.** 둘 다 `ux.md` 3과 FB-2를 따르지만 꼴이 다르다. 꼴을 하나로 정해 달라.
   - 탐색: `이 버전이 모르는 값: {Debug}`
   - 설정 뷰: `이 버전이 모르는 값 {spelling}`
3. **행 a2(S2-CGb2)와의 접점.**
   - `FileKind`를 `hbs_workspace`에서 부를 수 있게 넘겨주는지 확인해 달라(계획 4.2의 re-export). 탐색은 그 이름과 `FileIndex`, `Tags`, `TestEntry`, `kind`, `index`, `unsaved`를 문서 49.3에 적은 대로 읽는다.
   - 설정 뷰는 `Settings::set`/`reset`, `SettingsError`, `BrokenFile`의 발췌를 49.5와 49.6대로 읽는다.
4. **행 3(`hbstudio`)과 `hbstudio.md`에 전할 것.**
   - 시작 차례: `hbs_view_settings::install_keymap`이 셸의 `install_keymap` 뒤, `install_text_input_keymap` 앞에 든다.
   - 설정 창: 창을 연 뒤 `SettingsView`의 handle로 포커스를 준다. `CloseRequested`와 `OpenFileRequested`를 처리한다.
   - 탐색: `create_explorer`나 `ExplorerView::new`로 만들고, `ExplorerEvent`를 구독해 알림으로 보인다. `expected_explorer_after_open()`은 이 크레이트의 `ExplorerRow` 꼴(`entry: Option<u32>`, `icon`, `File { expanded }`)을 따른다.
   - 원문 뷰: `SourceViewEvent::Notice(n)`과 `perform`/`reveal`의 `Err`를 `to_string()`으로 보이면 된다(`hbs_view_source.md` 4절).
   - G-8의 `create…` 함수는 탐색에만 있다.
5. **행 c2(S2-CGc2)와의 접점.**
   - S2-G2 뒤에도 남는 1부 단계 표지(3.5의 3, 3.6의 3, 3.7의 6)를 보는 시험은 행 c2가 `hbs_view_source/tests/part2/`에 둔다(문서 7절).
   - 행 c2는 `src/fixtures/scenario.rs`를 만들고 `fixtures/mod.rs`에 `pub mod scenario;` 한 줄을 더한다.
   - `SourceNotice`에 `CompletionUnavailable`과 `FixRefused`를 더하는 것도 행 c2다.
6. **S2-D2가 `ux.md`에 적을 차이.**
   - 4.4: 찾기의 맞춤 규칙(스칼라 하나로 소문자화, BOM 제외)과 모두 바꾸기의 범위.
   - 11: 설정 창 안의 `ctrl-,`(지금 파일의 JSON 열기)는 가져오지 않는다. 글 칸은 `Enter`와 포커스가 나갈 때 쓴다. 빈 칸은 `기본값으로`와 같다.
7. **`저장 중`의 뜻.** `ux.md` 3은 이 낱말을 문서의 축으로 정의하는데, 계획 7.3의 3이 설정 항목에도 쓴다. 뜻을 넓힐지, 다른 낱말을 둘지 정해 달라.
8. **키트에 `plus` 아이콘이 없다.** 그래서 설정의 `-`와 `+`를 글 단추로 했다. OD-24에 따라 자산 주문 여부를 정해 달라.
9. **NOTICE 줄.** `hbs_view_source`에는 `NOTICE.md`가 없고, 만드는 것은 범위 밖이다. 시험 틀은 gpui 시험 API로 직접 썼고 Zed 소스를 옮기지 않았다. 다만 `hbs_ui`/`hbs_shell`의 틀과 모양이 비슷하다. 출처 줄이 필요하다고 보면 그 파일이 필요하다.
10. **설정 문서의 근거 시험.** `hbs_view_settings.md`의 표를 읽는 시험이 없다("행을 닫으며 본 것"의 둘째 항목). 행 3에 둘지 S2-G6에 둘지 정해 달라.
===== report.md 내용 끝 =====

관련 경로:
- worktree: D:\hbstudio-wt\g2 (가지 pkg/S2-CGc1, 작업 트리 깨끗함)
- gate 기록: D:\hbstudio-wt\g2\target\row2\gate1.log
- 보고 파일(쓰지 못함): D:\hbstudio-wt\coord\packages\S2-CGc1\report.md

ROW 행 2 f0a7af29e90f092dbac0e61ee4b3c1cbcb357350 gate=PASS
