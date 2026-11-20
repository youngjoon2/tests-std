# S1-G2 보고
- rev: 14 | package: S1-G2 | status: done
- branch: pkg/S1-G2 | commit: 24916140e07b606c3f95cc9af2fde3201bacb087 | gate: PASS

## 변경 요약
- **`crates/hbs_shell/src/shell.rs`**
  - 가운데 띠를 따로 둔 `TabBar` 하나(`center_strip`)로 만들었다. 등록 패널이 먼저 오고, 그 뒤에 문서 탭이 온다. 다른 영역의 띠는 그대로다.
  - 겹침 층을 `Option<Layer>` 하나로 둔다. 그 안에 팔레트나 확인, 층이 열릴 때의 포커스와 활성 항목, 부품의 구독이 함께 들어 있다.
  - render는 뿌리의 마지막 자식으로 키트 `overlay_layer`를 그리고, probe로 `ShellFrame::overlay`를 기록한다.
  - 일곱 새 키를 받는 곳(`TogglePalette`, `SaveTab`, `CloseTab`, `NextTab`, `PreviousTab`)을 더했다. 층이 떠 있는 동안 영역 키와 메뉴 키는 아무 일도 하지 않는다.
  - 문서 탭이 활성인 동안 `ShellFrame::active_panels`의 가운데 칸은 `None`이고, 가운데 본문에는 문서의 보기가 보인다.
- **`crates/hbs_shell/src/shell_tabs.rs`(새 파일).** `shell`의 자식 모듈이다(`#[path]`, 평평한 배치는 그대로). 담은 것은 다음과 같다.
  - 문서 탭의 공개 메서드 여섯과 접근자 다섯
  - 활성 이력과 포커스 표(46.4)
  - 층을 열고 닫기와 층이 닫힐 때의 포커스(46.6)
  - 닫기 확인(46.7)과 `impl EventEmitter<TabEvent>`
- **`crates/hbs_shell/src/shell_palette.rs`(새 파일).** 역시 자식 모듈이다. 담은 것은 다음과 같다.
  - `toggle_palette`, `run_command`
  - 목록(46.8의 차례)
  - 쓸 수 있는지를 묻기(열 때, 실행 바로 전)와 미룬 실행
  - 셸 명령 넷과 탭 키의 동작(46.5)
  - 목록 규칙의 소스 안 시험 여섯(fixture는 쓰지 않음)
- **`command.rs`, `document_tab.rs`.**
  - `ShellError::NotInThisStage`, `TabError::NotInThisStage`와 그 `Display` 갈래, `#[expect(dead_code)]` 넷을 지웠다.
  - `OneLine`에 crate 안의 함수 둘(`fixed`, `shared`)을 더했다. 공개 표면은 바뀌지 않았다.
- **`tests/tabs/mod.rs`, `tests/palette/mod.rs`.** 골격 시험 여덟을 동작 시험 스물일곱(탭 16, 팔레트 11)으로 바꿨다.

## 수용 기준별 근거

**1. 탭 칸**
- 열기, 활성, 제목과 저장 안 됨의 바뀜이 `frame()`/`tabs()`에 나타난다.
  - `tabs::opened_tabs_follow_the_panels_in_frame_and_tabs_and_the_last_one_is_active_and_focused`: 사건의 차례, 공유 조각(`Arc::ptr_eq`, 그려도 새로 만들지 않음), 띠의 저장 안 된 표시 수를 본다.
  - `tabs::title_and_dirty_changes_show_in_tabs_frame_and_strip_and_emit_no_event`
- 탭을 누르면 그 뷰에 포커스가 가고, 띠 안의 화살표는 띠에 남는다: `tabs::a_press_on_a_tab_focuses_its_view_and_the_arrow_keys_keep_the_strip`
- 넘김 컨트롤의 포커스: `tabs::the_paging_control_keeps_focus_when_it_activates_a_document_tab`. 넘김 뒤 `enter`가 다시 넘기는 것으로 본다.
- 뷰 안에서 `ctrl-pagedown`/`ctrl-pageup`, 끝에서 멈춤, 패널이면 가운데 영역으로 간다: `tabs::ctrl_pagedown_and_ctrl_pageup_switch_from_inside_a_view_and_stop_at_the_ends`
- 깨끗한 탭 닫기와 닫은 뒤의 활성 항목:
  - `tabs::a_closed_active_tab_gives_way_to_the_one_active_before_and_focus_follows`: 바로 전의 활성 항목이 된다(이웃이 아님). 지운 뷰에 포커스가 남지 않고, 닫은 보기를 붙들지 않는다(weak handle).
  - `tabs::closing_the_last_tab_of_an_empty_center_shows_no_panel`
- 탭의 닫기 표시: `tabs::the_close_mark_of_a_tab_requests_its_close`
- 저장 안 된 탭의 확인과 세 답:
  - `tabs::a_dirty_tab_asks_and_each_of_the_three_answers_has_its_outcome`(`fixtures::expected_unsaved_confirm`와 견준다)
  - `tabs::discarding_the_active_tab_from_its_confirmation_focuses_the_entry_active_before`
- 확인이 떠 있는 동안의 키, 확인은 하나만, 바깥 누르기, 묻던 탭이 닫히면 확인도 닫힌다: `tabs::while_the_confirmation_is_shown_the_tab_region_and_menu_keys_do_nothing`
- `저장` 뒤의 두 번째 닫기 요청: `tabs::after_save_a_second_close_request_closes_a_clean_tab_and_asks_again_for_a_dirty_one`
- `ctrl-w`, `ctrl-f4`, `ctrl-s` 키 사건. 다른 영역에 포커스가 있어도 동작하고, 패널이 활성이면 아무 일도 없다: `tabs::ctrl_s_ctrl_w_and_ctrl_f4_act_on_the_active_document_tab_from_any_region`
- 등록 패널이 문서 탭 곁에서 동작한다: `tabs::registered_center_panels_work_beside_document_tabs`
- 배치 상태 판 1의 왕복에 문서 탭 id가 없다: `tabs::the_layout_state_stays_version_1_and_holds_no_document_tab_id`. 상태 값, 보낸 `LayoutChanged`, `PreparedLayout::prepare` 왕복, 그 값으로 새로 연 셸을 본다.

**2. 팔레트 칸**
- `ctrl-shift-p`/`f1`로 열고 닫기, `escape`, 바깥 누르기, 닫힌 뒤의 포커스: `palette::ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back`
- 입력 처리기로 친 글이 거르고, `enter`는 닫히고 포커스가 돌아온 뒤 실행한다: `palette::typed_text_filters_and_enter_runs_after_the_palette_closed_and_focus_is_back`. 명령이 실행되는 순간의 `overlay()`와 포커스를 직접 기록한다.
- `Shell` 메서드를 부르는 명령이 panic 없이 실행된다(팔레트와 `run_command`): `palette::a_command_that_calls_a_shell_method_runs_without_a_panic`
- 쓸 수 없는 명령은 이유와 함께 보이고 실행되지 않는다. 실행 바로 전에 쓸 수 없게 되면 목록을 새로 만든다: `palette::an_unavailable_command_is_listed_with_its_reason_and_does_not_run`
- 검사가 활성 탭을 받는다: `palette::the_checks_get_the_active_tab_when_the_palette_opens_and_before_the_run`
- 한글 조합이 키를 막는다: `palette::hangul_composition_in_the_query_blocks_the_palette_keys`
- 층의 키와 `tab` 소비: `palette::while_the_palette_is_shown_the_tab_region_and_menu_keys_do_nothing`
- 층이 닫힐 때의 포커스: `palette::focus_after_the_palette_follows_the_active_entry`
- 셸 명령 넷: `palette::the_shell_commands_of_the_palette_do_what_their_keys_do`
- `KEYMAP`의 G-3 두 시험은 계약이 `fixture` 모듈에 둔 것이다. 고치지 않았고 통과한다.
  - `the_keymap_equals_its_hand_written_copy`
  - `every_key_with_zed_evidence_is_that_row_of_reference_9_9_or_10_7`
  - `every_key_is_a_row_of_ux_7_1_with_its_source`
  - 더해서 손 사본(`expected_keymap()`)의 줄마다 그 키가 동작하는지 보는 `palette::every_row_of_the_key_table_does_its_action`을 썼다.
- `palette_cases()`의 차례: `palette::every_palette_case_lists_its_commands_in_order`. 사례마다 새 앱에서 공개 표면으로 다음을 본다.
  - 그린 줄 수와 꺼진 줄의 자리(`Picker::frame`)
  - 꺼진 명령의 이유(`run_command`의 `Unavailable`)
  - 켜진 자리의 id(`down`과 `enter`의 `Confirmed { index, id }`, 그리고 실행 기록)

**3. 한 줄 규칙과 검사 차례**
- `tabs::a_title_and_a_first_tooltip_line_must_be_one_line`이 `open_tab`과 `set_tab_title`을 본다.
  - 거절: 빈 글, 공백뿐, U+3000, CR, LF, CRLF
  - 받음: 줄 안의 탭 글자
- `add_command`의 차례(결정 7절)는 계약의 `surface::add_command_refuses_a_blank_id_a_title_that_is_not_one_line_and_every_id_that_is_taken`이 본다. 고치지 않았고 통과한다.

**4. 기존 시험**
- 소스 안 셸 시험 11개와 통합 대상의 `fixture` 13, `surface` 13, `support` 4는 고치지 않았고 통과한다.
- 전체로는 lib 17(기존 11과 새 6), 통합 57(기존 30과 새 27)이다.

**5. `NotInThisStage`**
- `crates/hbs_shell/` 안에 0번 나온다.
- 골격 시험은 모두 동작 시험으로 바뀌었다.

**6. 핵심 gate PASS**(아래).

**시험이 잡는 변이.** product 코드를 잠시 고쳐 돌렸고, 되돌린 다음 커밋했다.
- 띠 항목의 `dirty`를 늘 false로 → 탭 시험 둘 실패
- 첫 일치의 자리를 바이트로 셈 → 소스 안 시험과 `palette_cases` 재생 실패
- 닫은 뒤 이력 대신 이웃을 활성으로 → 실패
- `Pointer` 대신 `Keyboard`일 때 포커스 이동 → 실패
- 층이 닫힐 때 늘 활성 항목으로 → 실패
- 층이 떠 있어도 탭 키 동작 → 둘 실패
- 실행 바로 전 재확인 생략 → 둘 실패

## 설계 결정과 이유

1. **가운데 띠는 처음부터 `TabBar::set_items`로 채운다.** 패널만 있어도 그렇다. 그래서 패널 탭도 두 자리를 잡고, 문서 탭이 처음 열려도 모양이 바뀌지 않는다. 계약 4 시절 패널 탭과 겉모양이 다를 수 있다. 소유자 화면 확인 대상이다.
2. **활성 이력.** 중복 없이 마지막이 최근이다. 활성 탭이 닫히면 이력의 마지막이 활성이 된다(참고서 §9.2 `history`). 바뀔 때만 계산하고 render에서는 하지 않는다.
3. **닫은 뒤의 사건 차례.** `Closed`가 먼저 오고, 그다음에 새로 활성인 문서 탭의 `Activated`가 온다. 새로 활성인 것이 패널이면 `Activated`는 없다.
4. **문서 탭이 활성인 동안 `ShellFrame::active_panels`의 가운데 칸은 `None`이다.** 그 프레임에 그린 패널이 없어서다. 배치 상태는 46.3대로 마지막 패널을 유지한다.
5. **검사 차례.**
   - `open_tab`은 `InvalidTitle`(제목, 툴팁 첫 줄)을 먼저, `DuplicateId`를 나중에 본다. `add_command`의 차례를 따랐다.
   - `set_tab_title`은 `UnknownTab`을 먼저, `InvalidTitle`을 나중에 본다.
   - 오류면 아무것도 바뀌지 않는다.
6. **`activate_tab`은 이미 활성인 탭에도 `Activated`를 보낸다.** 46.3의 글자 그대로다.
7. **층을 하나의 값(`Layer`)으로 둔다.** 그래서 `overlay()`, `palette()`, `confirmation()`이 어긋날 수 없다. 닫히면 구독과 부품이 함께 사라진다.
8. **층이 닫힐 때의 포커스.** 열릴 때의 활성 항목이 그대로이면 그때 포커스가 있던 handle로 돌아간다. 열릴 때 포커스가 없었거나 활성 항목이 바뀌었으면 다음으로 간다.
   - 문서 탭이면 그 보기
   - 패널이거나 비었으면 가운데 영역
   - 가운데가 숨었으면 상태 표시줄
9. **층을 열 때 앱 메뉴를 닫는다.** 메뉴의 띄운 목록이 `deferred(..).priority(1)`로 어느 층보다 위에 그려지기 때문이다.
10. **쓸 수 있는지는 팔레트를 열 때 모두 묻는다.** 글자를 칠 때는 그 답으로 거르기만 한다. 고른 명령은 실행 바로 전에 다시 묻는다. 그때 `Unavailable`이면, "목록을 새로 만든다"를 모든 검사에 다시 묻고 지금 검색어로 다시 짓는 것으로 읽었다.
11. **셸 명령 넷도 미뤄서 돈다.** 동작은 같은 키와 같다. 그래서 층이 떠 있으면 아무 일도 없다.
12. **`run_command`는 층을 보지 않는다.** 오류는 모르는 id와 쓸 수 없는 명령뿐이다.
13. **창을 받지 않는 `set_tab_title`과 `set_tab_dirty`의 띠 갱신.** 키트의 `set_items`가 창을 요구한다. 그래서 띠 항목은 저장해 둔 `AnyWindowHandle`로 그 갱신이 끝난 뒤에 다시 준다(`sync_strip_later`). `tabs()`의 조각은 곧바로 다시 만든다.
14. **팔레트 상자의 폭은 32rem이다(우리가 정했다).** 견본의 고르기 목록 쪽과 같은 값이고, 소유자 화면 확인 대상이다.
15. **가운데에서 문서 보기가 복원 오류 문구보다 앞선다.** 그렇지 않으면 열린 문서 보기에 포커스를 둔다는 46.4를 지킬 수 없다. 문서 탭이 활성이 아니면 지금처럼 오류 문구가 보인다.
16. **내부 불변식이 깨지면 panic한다.** 키트가 셸이 이미 검사한 값을 거절하는 경우다. 기존 `panic!("validated initial tab: ..")`, `extent()`의 선례를 따랐다.
17. **목록 규칙의 소스 안 시험.** 꺼진 줄끼리의 차례, 설명, 키 힌트, 일치 범위는 공개 표면으로 볼 수 없다. 그래서 `shell_palette.rs`의 `#[cfg(test)]`에서 손으로 쓴 행으로 본다. fixture는 쓰지 않는다.

## gate 출력
커밋 뒤의 트리에서 돌렸다(커밋 전에도 PASS).
```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S1-G2\scope.txt base=324c76514b74ec6d376e2c5e13193fabda54ab81; 7 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 7 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 155 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 594 files outside legacy/ (594 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 112 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 93 file(s) from 4 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
`NotInThisStage` 112번은 다른 크레이트의 것이고, `crates/hbs_shell/`에는 없다.

## 계약과 다른 점, 남은 것
공개 표면은 계약 그대로이고 `NotInThisStage` 두 갈래만 없앴다. 계약이 정하지 않아 읽은 것은 설계 결정 3, 4, 5, 6, 8, 9, 10, 11, 12, 15다.

1. **이미 활성인 문서 탭을 다시 누를 때 포커스가 보기로 가지 않는다.** 키트의 `TabSelected`는 선택이 바뀔 때만 오므로(계약 3) 셸이 이 누르기를 알 수 없고, 포커스는 키트가 둔 띠에 남는다. 46.4의 표는 활성 항목이 바뀐 경우만 적는다. 반면 계획 1.3은 "a click on a tab focuses its view"라고 적는다. 정해지지 않은 동작이라 지어내지 않았고, 시험으로 고정하지도 않았다.
2. **팔레트 검색 칸의 `Rejected`(줄바꿈이 든 붙여넣기)와 `RenderFailed`는 어디에도 보이지 않는다.** 계약에 셸이 그것을 보일 자리가 없어서, 받기만 하고 아무것도 하지 않는다(소스에 주석).
3. **떠 있는 닫기 확인의 글은 뜰 때의 제목이다.** 키트 `Modal`에 내용을 바꾸는 메서드가 없어서다.
4. **복원된 상태가 없는 패널 id를 가리켜 가운데에 활성 항목이 없을 때.** `탭: 다음 탭`/`이전 탭`은 항목 수만 보므로 쓸 수 있음으로 보이지만, 아무것도 하지 않는다.
5. **층이 떠 있는 동안 포커스가 있던 영역이 숨는 경우.** 층이 닫힐 때 포커스가 그 숨은 영역의 handle로 돌아갈 수 있다. 드문 경우라 남긴다.
6. **소유자 화면 확인(확인하지 않았다).**
   - 팔레트 상자의 폭과 자리
   - 가운데 띠의 패널 탭에도 잡힌 두 자리
   - 닫기 확인의 모양과 낱말
   - 저장 안 된 표시
   - 긴 띠의 쪽 넘김
7. **`docs/interfaces/hbs_shell.md`(범위 밖)는 아직 골격을 적고 있다.** 46.1 표, 46.14의 `tabs`/`palette` 줄, 46.15 끝의 "확인이 필요하다"가 그것이다.

## 의존성과 lock 변경
없음. 매니페스트, `Cargo.lock`, 정책 파일, `NOTICE.md`는 그대로다. 새 파일이 쓰는 gpui API는 `NOTICE.md`가 이미 나열한 소스(`window.rs`, `app/context.rs`, `app/test_context.rs`, `elements/div.rs`)의 것이다.

## 리드에게 요청
1. **"남은 것" 1을 정해 달라.** 활성 탭을 다시 누를 때 보기로 포커스를 줄지다. 키트가 바뀌지 않은 선택에도 `Pointer`의 `TabSelected`를 내게 하는 `hbs_ui` 계약 변경과, 지금대로 두고 소유자 확인표에 올리는 것 가운데 하나다.
2. **설계 결정의 읽기 3, 4, 5, 6, 8, 9, 10, 11, 12, 15를 확인해 달라.** 특히 4(`active_panels`의 가운데 칸이 `None`)와 15(문서 보기가 복원 오류보다 앞선다)다. 받아들이면 `hbs_shell.md`에 적어야 한다.
3. **팔레트 검색 칸의 거절과 그리기 실패를 보일 자리를 정해 달라.** 1단계에 둘지, 2단계 조립에 둘지다.
4. **`hbs_shell.md` 46.1 표와 46.14의 `tabs`/`palette` 줄을 본문이 채워진 지금에 맞게 고쳐 달라.**
