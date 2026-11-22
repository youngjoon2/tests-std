# S3-GS 보고
- rev: 15 | package: S3-GS | status: done
- branch: pkg/S3-GS | commit: 0fb08e4f86ad62f8ee2021c42861ea31b7dc0fb6 | gate: PASS

(파일 쓰기 도구가 `D:\hbstudio-wt\coord\packages\S3-GS\report.md`를 막았다("subagent는 보고 파일을 쓰지 않는다"). 지시서대로 같은 내용을 여기에 싣는다. 주도 세션이 report.md로 옮겨 주기 바란다.)

## 변경 요약

### 본문

- **커밋.** `0fb08e4f86ad62f8ee2021c42861ea31b7dc0fb6`. base는 `9eb83ce7146ae1b8252150900e0321524ed8ca34`이고 행 a0 `877cc8d`를 담는다. 핵심 gate PASS. 작업 트리는 깨끗하다.
- **한 일**(`crates/hbs_shell/src/`)
  - **하위 보기**(55.4)
    - `DocumentTab`의 비공개 속을 `TabBody` 하나로 바꿨다. 보기 하나이거나 하위 보기 목록이다. 공개 표면은 그대로다.
    - `open_tab`은 `InvalidTitle` → `DuplicateId` → `DuplicateSubview` 차례로 본다.
    - 열린 탭은 `OpenBody`를 쥔다: 보기 하나이거나 `TabSubviews`다. `TabSubviews`는 하위 보기 전부를 탭이 닫힐 때까지 강한 handle로 쥐고, 단추마다 키트 `focus_handle(0)`(탭 정지점)을 쥐고, 보이는 하위 보기의 번호를 쥔다.
    - `set_subview`(`shell_subview.rs`)의 검사 차례는 `UnknownTab` → `UnknownSubview` → `OverlayOpen`이다. 활성이 아닌 탭은 먼저 `activate`한다(`Activated`). 그다음 번호를 바꾸고, `focus_active`로 46.4의 자리에 포커스를 옮기고, 바뀌었을 때만 `SubviewChanged`를 보낸다. `subview()`가 보이는 하위 보기를 돌려준다.
    - 가운데의 본문: 탭 본문 맨 위에 전환 띠가 있다. 하위 보기마다 키트 `Button` 하나이고 보이는 것이 `selected`다. 그 아래에는 보이는 하위 보기 하나만 그린다. 띠의 단추는 `set_subview`를 부른다.
  - **대화 상자**(55.5, `shell_dialog.rs`)
    - 여섯째 층 `LayerKind::Dialog { id, view }`를 더했다.
    - `open_dialog`: 다른 층이 떠 있으면 `OverlayOpen`이다. 아니면 `open_layer`로 연다(앱 메뉴를 닫고, 돌아갈 포커스와 항목을 기억하고, 보기에 포커스를 둔다).
    - 보기는 키트 `overlay_layer` 상자에 폭을 주지 않고 그대로 넣는다. 바깥 누르기는 아무것도 하지 않는다.
    - `close_dialog`: 그 id의 대화 상자일 때만 `close_layer`(46.6)이고, 아니면 `DialogNotShown`이다.
    - 층의 구독을 `Option<Subscription>`으로 바꿨다. 대화 상자에는 들을 것이 없다.
  - **패널 보이기**(55.6, `shell_panel.rs`)
    - 검사 차례는 `UnknownPanel` → `OverlayOpen`이다.
    - 영역을 연다. 가운데면 `enter_item`을 부르고(배치 상태 알림을 뺀 `make_active`, 이력의 끝) 띠를 고른다. 다른 영역이면 활성 번호와 배치 상태를 바꾸고 띠를 `TabBar::set_selected`로 고른다(사건 없음).
    - 배치 상태가 바뀌었으면 `LayoutChanged`를 하나 보낸다. `focus`이고 영역이 그려지면 그 영역에 포커스를 준다.
  - **그린 치수**(55.7)
    - render가 `metrics: Some(style.metrics)`를 적는다.
    - `ShellFrame::subview`: 가운데를 그린 render가 탭과 하위 보기를 적고, 탐침 `Probe::SubviewStrip`과 `Probe::SubviewBody`가 paint 때 `strip`과 `body`를 적는다.
  - **표지**
    - `ShellError::NotInThisStage`와 `TabError::NotInThisStage`를 그 글과 함께 지웠다. `subview.rs`의 `#[expect(dead_code)]`와 그 주석도 지웠다.
    - `git grep NotInThisStage -- crates/hbs_shell`이 빈다. gate도 "stage-stub marker NotInThisStage found 0 time(s)"다.
    - `hbstudio`는 두 오류를 `_`/`other` 갈래로 받으므로 고치지 않고 컴파일된다.
  - **시험**: 행 a0의 표지 시험 셋(`tests/subviews`, `tests/dialog`, `tests/panels`)을 55.10의 사례로 다시 썼고, `tests/keys3`를 채웠다. 소스 안 `shell_tests.rs`에 그린 치수 시험 하나를 더했다.
  - **문서**(판정 15의 1, `docs/interfaces/hbs_shell.md`). 셋만 고쳤다. 계약 규칙과 `ux.md`는 고치지 않았다.
    - 거짓이 된 표지·단계 문장: 55절 머리의 "상태", 55.1 표의 시험 칸, 55.2 코드 블록의 표지 갈래 두 줄, 55.8 끝의 "행 a0의 기록 필드" 문장, 55.9를 과거의 기록으로, 55.10의 시험 대상 표, 55.13의 6.
    - 이 꾸러미의 읽기: 55.13 "S3-GS의 읽기" 1~10.
    - 시험 목록: 55.10 "S3-GS의 시험".
- **계획과 달라진 곳과 이유**
  - 지시서 "보고"는 `hbs_shell.md`의 거짓이 된 줄을 "위치만 적는다"였다. 주도 세션의 결정(판정 15의 1)이 앞서므로 그 줄들을 고쳤다. 위치는 위 "문서"에 있다.
  - `ux.md` 7.1절 끝의 표는 하지 않았다(판정 15의 2: S3-D). 그래서 수용 7은 이 꾸러미에서 닫히지 않는다.
  - 비공개 구조 둘을 바꿨다.
    - `DocumentTab`: 하위 보기를 단 탭에서 `view`와 `focus`가 첫 하위 보기의 사본으로 겹쳐 있었다. 쓰지 않는 중복이다(AGENTS 10).
    - `Layer::_events`: 대화 상자 층에는 구독할 부품이 없다.

## 수용 기준별 근거

1. **키**(`keys3`)
   - `the_four_keys_do_nothing_under_a_dialog_though_their_commands_can_run`
   - `a_key_runs_its_command_once_after_its_check_turns_available`
   - `the_apps_root_keys_reach_from_a_kit_input_in_a_dialog`: 대화 상자 안의 키트 `TextInput`에 포커스가 있다. 앱이 `Shell` 문맥에 묶은 키(`ctrl-alt-s`)의 앱 동작이 돈다. 네 키는 셸 뿌리에서 받히고 아무것도 하지 않는다. 입력 칸의 글은 그대로다.
   - `the_unmodified_reserved_keys_run_nothing_beside_a_dialog_or_a_subview`
   - 대화 상자가 없는 경우는 행 a0의 `surface::contract55`가 본다.
2. **하위 보기**(`subviews`, 시험 17): 연 탭(첫째만 paint, 기록의 자리, 포커스, 사건 `Opened`·`Activated`만, 고른 단추 모양), 포인터와 키보드(`shift-tab`, `enter`, `space`), `set_subview`(구독이 그 순간의 포커스를 보아 "포커스가 옮겨진 뒤 `SubviewChanged`"를 확인), 숨은 하위 보기의 입력 글과 스크롤, 다시 고름, 활성이 아닌 탭, 층, 두 거절 차례, 하나인 탭, 제목·저장 안 됨·닫기 확인, 닫으면 약한 handle이 죽음, 다른 탭에 갔다 옴, 패널이 활성일 때와 가운데를 그리지 않을 때 기록 `None`, 가운데가 닫힌 동안의 `set_subview`. 하위 보기가 없는 탭의 1·2단계 시험은 고치지 않고 통과한다.
3. **대화 상자**(`dialog`, 시험 9): 열기(상자 안, 폭은 보기 폭과 테두리), 셸 키 열여섯이 뿌리에 닿아 받히고 아무것도 하지 않음과 앱의 뿌리 키, 층을 여는 메서드 넷의 `OverlayOpen`, 바깥 누르기 셋, `escape`·`enter`·`space`가 번짐과 탭 메서드가 포커스를 빼앗지 않음, 다른 층 위의 `open_dialog`, `close_dialog` 뒤의 포커스 다섯 경우, `DialogNotShown` 셋, 창 닫기(48.6의 2).
4. **패널**(`panels`, 시험 7): 55.10의 사례 전부.
5. **그린 치수**: `shell::tests::the_frame_records_the_dimensions_the_render_drew_with`. 창이 root를 그리기 전에는 `None`, 그 뒤 기본값, 글꼴 셋마다 크기와 rem이 기록되고 `window.rem_size()`와 같다.
6. **표지**: 위 "표지".
7. **`ux.md` 7.1절**: 하지 않았다(판정 15의 2).
8. **기존 시험과 하류**: 범위 밖의 시험과 기존 시험은 고치지 않고 통과한다. `hbs_shell`은 lib 33개와 통합 186개다. `hbstudio`는 109개이고 gate의 "crate entries [hbstudio]"로 돌았다.

**새 시험마다 잡는 변이.** 40개 모두 잡혔다(CAUGHT). 도구와 기록은 `D:\hbstudio-wt\g1\target\s3gs-mut\`에 있다: `mutations.json`, `run.ps1`, `results-all.txt`, 변이마다 `.log`. 시험 이름의 모듈 접두어는 뺐다.

- `subviews`
  - `a_tab_of_three…`: M9(숨은 하위 보기까지 그림), M10(기록 `subview` None)
  - `a_button_of_the_strip_pressed…`: M1(단추가 `set_subview`를 부르지 않음)
  - `the_keyboard_goes_to_a_button…`: M14(단추가 탭 정지점이 아님)
  - `set_subview_shows…`: M2(`SubviewChanged`가 미룬 포커스보다 먼저), M15(고른 모양 없음)
  - `a_hidden_subview_keeps…`, `another_tab_and_back…`, `the_title_the_dirty_flag…`: M18(보이는 하위 보기가 늘 첫째)
  - `choosing_the_shown…`: M3(고를 때마다 사건)
  - `set_subview_on_a_tab_that_is_not_active…`: M4(먼저 활성으로 하지 않음)
  - `while_a_layer_is_shown…`: M5(층 검사 없음)
  - `the_refusals_of_set_subview…`: M6(`OverlayOpen`이 먼저)
  - `open_tab_checks…`: M7(뒤에서 겹친 id를 듦: `[a,b,b,a]`에서 `a`)
  - `a_tab_of_one_subview…`: M19(띠가 둘 이상일 때만)
  - `a_closed_tab_lets_go…`: M12(닫힌 탭이 새어 남음)
  - `no_subview_is_recorded_while_a_registered_panel…`: M17(마지막 문서를 기록)
  - `set_subview_while_the_center_is_closed…`: M16(하위 보기 보기에 곧바로 포커스)
  - `no_subview_is_recorded_while_the_center_is_not_drawn`: M11(가운데를 그렸는지 보지 않음)
- `dialog`
  - `open_dialog_shows…`: D2(상자에 팔레트 폭)
  - `the_shells_keys_do_nothing…`: K1(`command_key`의 층 검사 없음)
  - `the_methods_that_open_a_layer…`, `open_dialog_while_another_layer…`: D1(`open_dialog`의 층 검사 없음)
  - `a_press_outside…`: D3(바깥 누르기가 닫음)
  - `the_shell_takes_no_escape…`: D6(대화 상자 틀이 키를 삼킴), D7(`activate`가 층에서 포커스를 빼앗음)
  - `close_dialog_gives_focus_back…`: D5(늘 활성 항목으로)
  - `close_dialog_of_a_dialog_not_shown…`: D4(다른 id도 닫음)
  - `closing_the_window_under_a_dialog…`: D8(창 닫기가 어느 층이든 닫음)
- `keys3`
  - `the_four_keys…`: K1
  - `a_key_runs…`: K2(명령의 검사를 무시)
  - `the_apps_root_keys…`: K3(층을 `Shell` 키 문맥 요소 밖에 그림)
  - `the_unmodified_reserved_keys…`: K4(`f5`를 `RunStart`에 묶음)
- `panels`
  - `a_panel_of_a_closed_region…`: P1(영역을 열지 않음), P2(`LayoutChanged` 둘)
  - `another_panel…strip_follows`: P3(띠가 따라가지 않음)
  - `the_active_panel_again…`: P9(늘 알림)
  - `without_focus…`: P8(`focus`와 상관없이 포커스를 옮김)
  - `a_center_panel_over_a_document_tab…`: P4(이력의 끝이 아님), P7(그리지 않게 된 탭에 포커스가 남음)
  - `a_region_without_room…`: P5(숨은 영역에 포커스)
  - `an_unknown_id_and_a_shown_layer…`: P6(층 검사가 먼저)
- 소스 안 `shell_tests`
  - `the_frame_records_the_dimensions…`: X1(늘 기본 치수를 기록), X2(그리기 전에 기록)

## 설계 결정과 이유

- **`OpenBody`와 `shown_focus()`.** `activate_tab`, `Ctrl+PageDown`, 닫힌 뒤의 활성, 층이 닫힐 때의 포커스가 고치지 않고도 보이는 하위 보기로 간다.
- **`set_subview`의 포커스는 `focus_active`.** 46.4 그대로이고, 가운데가 숨었으면 상태 표시줄로 간다.
- **기록.** render가 그릴 하위 보기를 적고 paint가 경계를 적는다. 복제는 handle 둘뿐이다(PF-1).
- **단추의 포커스 handle.** 탭을 열 때 만든다. render에서 만들지 않는다.
- **`activate_panel`의 알림 하나.** `make_active`를 `enter_item`과 알림으로 나눠, 영역 열기와 활성 패널 바꿈을 `LayoutChanged` 하나로 보낸다.
- **[출발점]**(소유자 화면 확인표 2차, 부록 V 4.11)
  - 하위 보기: 띠의 자리(탭 본문 맨 위, 가운데 띠 아래), 꼴(2 rem 높이, `toolbar.background`, 키트 단추, 고른 단추는 키트의 선택 모양), 하위 보기 하나인 탭의 띠, 바꿀 때와 다시 고를 때 포커스가 하위 보기로 감, 단추에 가는 키(`Tab`/`Shift+Tab`).
  - 실행 설정 화면: 대화 상자의 자리(키트 층의 위 가운데)와 크기(보기의 것), 바깥 누르기와 `escape`.
  - 키: 대화 상자가 떠 있을 때 네 키가 아무것도 하지 않음.
  - **이 꾸러미로 앱에서 처음 볼 수 있게 된 것: 없음.** 조립이 아직 이 표면을 쓰지 않는다(행 b2, S3-G5a).

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S3-GS\scope.txt base=9eb83ce7146ae1b8252150900e0321524ed8ca34; 18 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 360 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1582 files outside legacy/ (1580 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 352 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbs_shell.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 889 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 345 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌았다. 그 트리를 그대로 커밋했다. 전체 기록은 `D:\hbstudio-wt\g1\target\gate-s3gs.log`에 있다.

## 계약과 다른 점, 남은 것

- 계약과 다른 동작은 없다. 55절이 정하지 않아 이 꾸러미가 정한 것은 `hbs_shell.md` 55.13 "S3-GS의 읽기" 1~10이다.
- `ux.md` 7.1절 끝: 넣은 줄도, 그 근거 문서도 없다. 3단계 키 표에서 가져오지 않는 키의 목록은 S3-D의 몫이다(판정 15의 2). 셸의 몫은 55.3의 네 키뿐이고 7.1절 표에 이미 있다.
- 남은 것: 조립이 이 표면을 쓰는 일(행 b2, S3-G5a, 조립 4부).
- 보지 않은 것: 한글을 조합하는 동안 대화 상자 안의 키(V-3과 같다). 실제 창에서의 모양은 소유자 확인이 필요하다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, `tools/policy/`, `hbs_ui`를 고치지 않았고 새 외부 크레이트도 없다.

## 리드에게 요청

1. **읽기 6의 인수.** 55.6의 3과 46.4가 맞부딪는 곳이다.
   - 상황: `activate_panel(가운데 패널, focus: false)`가 활성 문서 탭을 가린다.
   - 정한 것: 그 탭의 보기나 띠 단추에 있던 포커스를 가운데 영역으로 옮겼다. 55.6의 3은 "포커스 그대로", 46.4와 55.4의 7은 "그리지 않는 보기에 포커스를 남기지 않는다"인데, 둘 다 지킬 수 없어 뒤의 것을 따랐다.
   - 다르게 정하면 바뀌는 곳: `shell_panel.rs`의 `release_focus` 한 줄과, 시험 `panels::a_center_panel_over_a_document_tab_becomes_the_entry_and_the_end_of_the_history`의 끝 넷 줄.
2. **읽기 1~5, 7~10의 인수**(`hbs_shell.md` 55.13). 특히 셋을 봐 주기 바란다.
   - 1: `DuplicateSubview`는 띠의 차례에서 앞의 것과 겹친 첫 id를 든다. `[a,b,b,a]`이면 `b`다.
   - 2: 가운데를 그리지 않으면 기록의 `subview`는 `None`이다.
   - 3: 가운데가 숨은 동안의 `set_subview`는 포커스를 상태 표시줄로 보낸다.
3. **범위 밖의 낡은 글**(고치지 않았다): `crates/hbs_shell/tests/surface/contract55.rs`의 8~10행("The stubs themselves are seen in … which S3-GS rewrites")과 103~104행("The stage marker is left out: package S3-GS removes it …"). 이제 표지가 없다.
4. **소유자 화면 확인표 2차**: 위 [출발점]을 부록 V 4.11의 "하위 보기", "실행 설정 화면", "키" 칸에 올려 주기 바란다.
