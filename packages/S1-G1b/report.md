# S1-G1b 보고
- rev: 14 | package: S1-G1b | status: done
- branch: pkg/S1-G1b | commit: b9cf88b8e912380f436d55a790e3b60136bedb8c | gate: PASS

(`D:\hbstudio-wt\coord\packages\S1-G1b\report.md`에 쓰는 것이 도구에서 막혔다. brief의 "파일 쓰기가 막히면" 규칙에 따라 같은 내용을 여기에 둔다. 리드가 이 글을 그 파일로 옮기면 된다.)

## 변경 요약

base `9e931326da2f483bbd9a86f9c013c8f4a90b1002` 위에 커밋 하나를 올렸다. 바꾼 파일은 15개이고 모두 `scope.txt`의 `path` 줄 안이다(gate `paths`: 15 changed path(s) authorized). 작업 트리는 깨끗하다.

- **`src/picker.rs`**
  - `set_items`는 세 단계다: 묶음 전체를 먼저 검사한다 → 지금 값의 답이 아니면 `Ok(false)` → 받는다.
  - 받은 묶음을 칸 값의 판에 묶는다(콤보박스와 같은 방식). 값이 바뀌면 `찾는 중`이 된다. 같은 update 안에서 답한 묶음은 그 뒤에 오는 `Changed` 사건이 지우지 않는다.
  - 묶음을 받을 때마다 쓸 수 있는 첫 항목이 활성이 된다. 쓸 수 있는 항목의 번호도 그때 준비한다.
  - `PICKER_KEYMAP`의 여섯 키는 capture 단계에서 칸보다 먼저 받는다. `tab`과 `shift-tab`은 소비한다. 조합 중의 `tab`은 키트의 포커스 이전 경로에 "더 할 일 없음"으로 넘기고 소비한다.
  - 가상 행(`uniform_list`)을 쓴다. 행을 누르면 `Confirmed`이고 포커스는 칸에 남는다.
  - 줄에는 제목(일치 범위는 색과 굵기), 설명, 꺼 둔 이유, 오른쪽 끝의 힌트가 있다. 그리기 기록이 있다.
  - `PickerError::NotInThisStage`를 지웠다.
- **`src/table.rs`**
  - 머리 행이 있고 제목은 키트가 말줄임한다. 열 너비는 `Rem`과 `Flex`다. 칸 콜백은 보이는 행에만 부른다.
  - 목록 키(`up` `down` `home` `end` `pageup` `pagedown`)가 선택을 옮긴다. `enter`와 두 번 누르기는 `Activated`, 누르기는 `Selected`다.
  - `set_row_count`, `select`, 그리기 기록이 있다.
  - 트리도 함께 쓰는 `pub(crate)` 도우미 둘을 두었다: `list_key_target`, `page_rows`.
  - `TableError::NotInThisStage`를 지웠다.
- **`src/tree.rs`**
  - `set_rows`는 행마다 깊이, 식별, 이름을 검사한다. 식별→행 표와 부모 표도 이때 준비한다. 선택은 식별로 남는다.
  - 키는 목록 키와 `right` `left` `enter` `space`다. 갈매기 표시를 누르면 펼침을 요청하고, 두 번 누르면 `Activated`다. 깊이마다 1rem 들여 쓴다. 그리기 기록이 있다.
  - `TreeError::NotInThisStage`를 지웠다.
- **`src/modal.rs`**
  - 상자에는 제목, 글, 덧붙임, 답 하나에서 셋이 있다. 포커스 handle은 하나이고, 답의 포커스 표시가 그 안에서 움직인다.
  - `tab`·`right`는 다음 답으로, `shift-tab`·`left`는 이전 답으로 가며 끝에서 돈다. `enter`·`space`는 표시된 답을, `escape`는 취소 답을 고른다. 답을 누르면 그 답을 고른다. 그리기 기록이 있다.
  - 겹침 층은 그대로다. `ModalError::NotInThisStage`를 지웠다.
- **`src/tabs.rs`**
  - `set_items`는 빈 이름이나 공백뿐인 이름이 있으면 묶음 전체를 거절한다. 선택과 포커스는 `set_tabs`의 규칙을 따른다(두 함수가 `replace` 하나를 쓴다).
  - `set_items`의 항목에는 자리가 둘 있다: 왼쪽에 저장 안 된 표시, 오른쪽에 닫기 표시. 탭의 hover 상태를 지킨다.
  - 탭마다 툴팁이 하나다(첫 줄, 저장 안 됐으면 `저장 안 됨` 줄). 닫기 표시는 툴팁 `닫기`를 갖고 `TabCloseRequested`를 보낸다.
  - 넘김 컨트롤에 저장 안 됨 표시와 툴팁 줄이 붙는다.
  - 탭 기록의 경계를 테두리 상자로 바꿨다(아래 "계약과 다른 점" 7).
  - `TabItemError::NotInThisStage`를 지웠다. 소스 안에 시험 모듈 `tooltip_tests`를 새로 두었다. 기존 `tests` 모듈은 그대로다.
- **시험 폴더**: `tests/picker/`(18), `tests/table/`(8), `tests/tree/`(11), `tests/modal/`(6), `tests/tabs/`(10). 골격 시험을 동작 시험으로 바꿨다.
- **견본**: `examples/gallery/{picker,table,tree,modal,tabs}.rs`. 계획 1.4의 다섯 쪽과 항목마다의 `#[cfg(test)]` 시험(모두 9개)이다.

## 수용 기준별 근거

1. **다섯 부품의 frame 기록(계획 1.3의 S1-G1b 칸)**
   - 5만 항목에서 만드는 행이 보기 영역으로 묶인다:
     - `picker::fifty_thousand_items_build_only_the_rows_of_the_viewport`
     - `table::fifty_thousand_rows_build_only_the_rows_of_the_viewport`(칸 콜백이 그린 행에만 불렸는지도 본다)
     - `tree::fifty_thousand_rows_build_only_the_rows_of_the_viewport`

     셋 다 만든 행 수가 그린 행 수 + 4 이하이고, 선택이나 활성 행이 보기 영역 안에 있다.
   - 활성·사용 불가: `picker::the_frame_records_the_active_and_the_disabled_rows`.
   - 선택: `table::the_list_keys_move_the_selection_and_enter_activates`, `tree::the_frame_records_depth_expansion_and_selection`.
   - 펼침: 같은 트리 시험이 깊이·펼침·선택을 행마다 대조한다.
   - 저장 안 됨·닫기 표시: `tabs::items_with_marks_record_their_dirty_marks_and_keep_their_width`, `tabs::the_close_mark_shows_while_the_pointer_is_over_a_closable_tab`.
   - 포인터가 올라간 저장 안 된 탭이 표시를 지킨다: `tabs::the_close_mark_shows_while_the_pointer_is_over_a_closable_tab`. 탭 1에 포인터가 있을 때 두 표시가 함께 기록되고 폭은 그대로다.
   - 보이지 않는 쪽의 저장 안 된 탭이 넘김 컨트롤에 표시된다:
     - `tabs::a_dirty_tab_beside_the_page_marks_that_paging_control`: 세 쪽에서 `dirty_before`·`dirty_after`와 그려진 표시를 본다.
     - 툴팁 줄은 `src/tabs.rs`의 `tooltip_tests::a_paging_control_with_a_dirty_tab_beside_it_adds_the_dirty_line`이 본다.
   - 모달이 포커스를 가둔다:
     - `modal::tab_and_the_arrows_move_between_answers_wrap_and_never_leave_the_box`: 앞뒤에 포커스를 받을 요소를 둔 호스트에서 키 열 번 뒤에도 포커스는 상자에 있다.
     - 바깥을 누른 뒤에도: `modal::a_press_on_an_answer_chooses_it_and_a_press_outside_chooses_nothing`.
2. **키 시험**
   - 고르기 목록:
     - `every_row_of_the_picker_keymap_performs_its_action`: `expected_picker_keymap()`의 줄마다 그 동작을 본다.
     - `the_arrows_move_over_enabled_items_and_stop_at_the_ends`
     - `the_keys_do_nothing_without_an_active_item_and_typing_confirms_nothing`: `home`·`end`는 칸의 캐럿 키다.
     - 조합 없는 `tab`: `tab_and_shift_tab_are_taken_and_focus_stays_in_the_field`
     - 조합 중의 `tab`: `tab_during_a_composition_commits_it_and_focus_stays`
     - 조합 중의 다른 키: `no_picker_key_acts_during_a_composition`
   - 표: `the_list_keys_move_the_selection_and_enter_activates`.
   - 트리: `the_list_keys_move_the_selection`, `right_and_left_request_toggles_or_move_to_a_child_and_a_parent`, `enter_and_space_toggle_a_row_that_can_expand_and_activate_a_leaf`.
   - 모달: `tab_and_the_arrows_move_between_answers_wrap_and_never_leave_the_box`, `enter_and_space_choose_the_marked_answer_and_escape_the_cancel_answer`.
   - `PICKER_KEYMAP`의 G-3 두 시험이 고치지 않은 채 통과한다: `fixture::kit::the_picker_keymap_equals_its_hand_written_copy`, `every_picker_key_with_zed_evidence_is_that_row_of_reference_10_7`. 함께 있는 `every_picker_key_of_ours_is_written_in_ux_2_1_2`도 통과한다.
   - 대조기 표:
     - `surface::kit::match_label_answers_every_case_of_the_matcher_table`과 `the_caller_order_of_every_order_case_follows_from_the_matcher`가 고치지 않은 채 통과한다.
     - 더한 시험: `picker::every_matcher_answer_is_accepted_as_item_matches`(맞추기의 범위가 그대로 `matches`로 받아진다), `picker::the_order_cases_are_shown_in_the_order_the_caller_gives`.
3. **견본 다섯 항목**
   - `고르기 목록`: 지어낸 명령 제목 10개를 `match_label`과 46.16의 순서 규칙으로 거른다. 꺼 둔 항목 둘, 힌트 둘.
   - `표`: 50 000행, 열 셋. 칸은 `TruncatedLabel`이다.
   - `트리`: 지어낸 폴더와 파일. 펼침과 접힘은 쪽이 갖고, 파일 2 000개가 든 폴더가 하나 있다.
   - `확인 창`: 단추가 겹침 층에 상자를 띄우고 고른 답을 글로 보인다. 닫힌 뒤 포커스는 단추로 돌아간다.
   - `탭`: 저장 안 된 항목과 닫을 수 있는 항목. 닫기 표시와 쪽의 키 `Ctrl+W`가 항목을 지운다.

   항목 파일의 시험 수: picker 2, table 1, tree 2, modal 2, tabs 2. `main.rs`의 세 글꼴·두 테마 시험은 고치지 않은 채 통과한다.
4. **기존 탭 시험이 고치지 않은 채 통과한다**: `src/tabs.rs`의 `tests` 셋, `tests/surface/kit.rs`의 탭 시험 넷. 결정 B1(넘김 뒤 포커스가 넘김 컨트롤에 남음)은 `surface::kit::a_selection_names_its_cause_and_paging_keeps_its_focus`와 `tabs::paging_through_marked_tabs_keeps_the_focus_on_the_paging_control`이 본다.
5. **다섯 부품에 `NotInThisStage`가 없다.** 소스, 시험, 견본 항목을 grep으로 확인했다. 남은 것은 S1-G1a의 편집기와 S1-G2의 셸뿐이다. 다섯 시험 폴더의 골격 시험은 모두 동작 시험으로 바뀌었다.
6. **핵심 gate가 통과했다.** `crate hbs_shell`의 시험(소스 11, 통합 38)도 함께 돌았다.

## 설계 결정과 이유

- **고르기 목록의 키는 capture 단계에서 받는다.**
  - 이유: `enter`와 `escape`는 칸(`TextInput`)이 bubble 단계에서 소비한다. 여섯 줄을 모두 `PICKER_KEYMAP` 하나에서 찾으려면 칸보다 먼저 받아야 한다. capture 리스너가 칸보다 먼저 `enter`를 본다는 것은 계획 5절의 확인 문장 4이고 S1-CGa가 확인했다.
  - 결과: 칸은 `Confirmed`·`Cancelled`를 내지 않는다.
  - 조합 중이거나 포커스 이전을 기다리는 동안에는 `tab` 말고 아무 키도 받지 않는다. 그래서 native 경로는 그대로다.
- **받은 묶음을 값의 판에 묶는다.** 콤보박스와 같다. 같은 문자열로 돌아와도 예전 묶음은 되살아나지 않는다. 같은 update 안에서 값을 바꾸고 답한 묶음은 남는다(`a_value_answered_in_the_same_update_keeps_its_set`).
- **쪽 이동과 끝에서 멈춤은 콤보박스의 계산을 그대로 쓴다.** 한 쪽은 마지막 그리기의 목록 높이를 행 높이로 나눈 것이다. 그리기 전에는 `PICKER_MAX_ROWS`다.
- **목록 높이.**
  - 묶음의 행 수와 `PICKER_MAX_ROWS` 가운데 작은 것만큼의 행이다. `찾는 중`과 빈 묶음의 문구는 한 행이다.
  - 부모가 높이를 줄이면 줄어든다(`flex_shrink`). 너비는 부모가 준다.
- **바뀐 묶음에서는 누르기가 고르지 않는다.** 묶음을 받을 때마다 번호를 올리고 그 번호를 가상 목록의 id에 넣는다. 그래서 바뀌기 전 묶음의 행에서 누르고 새 묶음에서 놓아도 고르지 않는다. 콤보박스와 같은 보장이고 시험이 있다.
- **표와 트리는 키트 목록처럼 `uniform_list`를 직접 쓴다.**
  - 이유: `VirtualList`를 감싸면 행의 누르기·두 번 누르기와 트리의 키를 덧대야 한다.
  - 두 부품이 같은 목록 키 규칙을 쓰도록 `list_key_target`과 `page_rows`를 `table.rs`에 하나만 두고 트리가 부른다. 새 모듈 파일은 범위 밖이다.
- **트리의 부모와 식별은 `set_rows`에서 준비한다.** 깊이를 쌓는 한 번의 순회로 검사와 부모 표를 함께 만든다(O(n), 받을 때 한 번). 키와 `select`는 표만 본다.
- **모달의 포커스 handle은 하나다.**
  - 답마다 handle을 두지 않고 상자 handle 하나 안에서 표시를 옮긴다.
  - 그래서 호스트는 `Focusable`로 받은 handle 하나로 `restore_hidden_focus`를 쓸 수 있고, 가둠은 상자의 키 처리 하나로 선다.
  - 답의 모양은 키트 단추와 같은 토큰을 쓴다.
- **탭의 두 자리는 `set_items`의 항목에만 있다.**
  - 계획 3.5의 두 문장을 따랐다: "Marks of an item given by `set_items`", "`TabBar::new`와 `set_tabs`의 이름은 ... 지금처럼 그려진다".
  - 마지막 교체가 `set_items`였는지는 필드 `marked`가 지킨다.
  - 그런 탭의 이름은 툴팁 없는 말줄임 글이고, 툴팁은 탭에 하나다.
  - 닫기 표시는 자식 요소의 툴팁이다. 포인터가 그 위에 있으면 gpui는 나중에 요청된 `닫기`를 보인다. 소스 안 시험이 렌더된 툴팁의 글을 대조한다.
- **hover 상태.** 탭의 `on_hover`로 지킨다. 그 탭이 그 프레임의 쪽에 없으면 지운다. 그려지지 않은 탭은 포인터가 떠난 것을 알릴 수 없기 때문이다.
- **저장 안 된 번호.** 기존 골격대로 항목이 바뀔 때 오름차순으로 준비하고, 프레임에서는 처음과 끝만 본다.
- **견본 `탭` 쪽의 키 `Ctrl+W`는 키 리스너다.**
  - 이유: `main.rs`가 `install_text_input_keymap`를 부른 뒤에 항목을 만든다. 그때 바인딩을 더하면 계약 3의 호출자 의무를 어긴다.
  - 그래서 쪽의 `on_key_down`이 키를 받는다. 탭 막대는 조합 키를 소비하지 않으므로 키가 쪽에 닿는다.

## gate 출력

```text
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S1-G1b\scope.txt base=9e931326da2f483bbd9a86f9c013c8f4a90b1002; 15 changed path(s)
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 124 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 461 files outside legacy/ (461 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 48 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 192 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 수는 모두 통과했다: hbs_shell 소스 11, hbs_shell 통합 38, hbs_ui 소스 115, hbs_ui 통합 144, 견본 14. gate는 커밋 직전의 작업 트리에서 돌렸고, 그 뒤 파일을 고치지 않고 그대로 커밋했다.

## 계약과 다른 점, 남은 것

1~9는 계약 문서가 정하지 않아 읽어 낸 것이다. 주도 세션의 확인이 필요하다.

1. **고르기 목록의 `hint`도 `Multiline` 검사에 든다.** 46.16은 "글자의 줄바꿈(`Multiline`)"이라고만 적고, 콤보박스는 제목·설명·이유를 본다. 고르기 목록의 항목에는 힌트가 더 있어서 넷을 모두 본다.
2. **묶음을 먼저 검사하고, 그다음에 늦은 답인지 본다.** "묶음은 먼저 전부 검사하고"와 콤보박스의 차례를 따랐다. 그래서 결함이 있는 늦은 묶음은 `Ok(false)`가 아니라 `Err`다.
3. **칸이 꺼진(`set_disabled`) 고르기 목록은 아무 키도 받지 않고, 행을 눌러도 고르지 않는다.** 콤보박스와 같다. 46.16은 꺼진 칸을 말하지 않는다. 이때 `tab`은 고르기 목록이 받지 않으므로 영역 순환으로 간다.
4. **꺼 둔 항목의 이유는 준 글 그대로 보인다.** `쓸 수 없음(이유)` 꼴로 만드는 것은 부르는 쪽이다(`hbs_shell.md`는 셸의 `Availability`가 그 꼴로 보인다고 적는다). 키트가 한 번 더 감싸면 두 번 감싸질 수 있다.
5. **표와 트리의 `select`는 선택이 바뀔 때 `Selected`를 낸다.** 키트 목록의 `select`와 같다. 사라진 선택(`set_row_count`, `set_rows`)에는 사건이 없다. `set_row_count`는 언제나 `Ok(())`다(서명은 계약 그대로).
6. **트리.**
   - 갈매기 표시를 누르면 펼침만 요청하고 선택하지 않는다(탭의 닫기 표시와 같다).
   - 선택이 있을 때 다음 키는 아무 일도 하지 않지만 소비한다: 자식이 없는 펼친 행의 `right`, 부모가 없는 깊이 0 행의 `left`, 잎의 `right`.
   - 선택이 없으면 `right` `left` `enter` `space`를 소비하지 않는다.
   - 두 번 누르기는 펼칠 수 있는 행에서도 `Activated`다(46.18: "두 번 누르면 `Activated`다").
7. **탭 기록의 경계를 탭의 테두리 상자로 바꿨다.**
   - 골격의 기록 캔버스는 1 DIP 테두리의 안쪽을 기록해, 탭이 폭 158 × 높이 30으로 보였다. 이제 160 × 32(10rem × 2rem)다.
   - 기존 시험은 차례와 크기가 같은지만 보므로 고치지 않은 채 통과한다. 셸은 이 경계를 읽지 않는다.
   - 모달의 답 경계도 같은 방식으로 테두리 상자를 기록한다.
   - 표의 머리 행 아래 선은 본문 위의 선으로 옮겼다. 그래서 머리 행은 정확히 한 행 높이다.
8. **모달.**
   - 답을 누르면 그 답을 고른다. 46.19는 키와 바깥 누르기만 적는다.
   - `frame().focused`는 상자가 포커스를 가진 동안만 `Some`이다.
   - 상자 폭은 24rem이다(키트 툴팁의 최대 폭, 우리가 정함). 창이 좁으면 층이 줄인다.
9. **표와 트리에는 스크롤 막대가 없다.** 키트 목록의 기본과 같다. `pageup`·`pagedown`은 언제나 받는다(46.17·46.18의 키 목록에 있다). 키트 목록은 스크롤 막대가 있을 때만 받는다.
10. **소유자 화면 확인표에 올릴 것.** 창 없는 시험으로는 볼 수 없다. 실제 창의 글꼴·색·위치는 확인하지 않았다.
    - 일치 범위의 색(`text.accent`)과 굵기
    - 고르기 목록 행 안의 제목·설명·이유·힌트 배치
    - 표 머리 행의 바탕(`panel.background`)과 그 아래 선
    - 트리 갈매기 표시의 모양과 들여쓰기
    - 모달의 모양: 제목의 굵기, 덧붙임의 `text.muted`, 답의 포커스 테두리
    - 저장 안 된 동그라미(0.5rem, `icon` 토큰), 닫기 표시(`x` 아이콘), 넘김 컨트롤 위 동그라미의 자리(오른쪽 위)
    - 두 줄 툴팁의 줄바꿈
11. **낡게 된 문서 자리.** 범위 밖이라 고치지 않았다.
    - `hbs_ui.md` 46.2 표에서 고르기 목록·표·트리·모달·탭 줄의 "이 단계에 없음" 칸과, 표 위의 "상태: 계약을 병합할 때는 골격이다"
    - 46.21의 시험 모듈 표에 있는 "골격에서는 '이 단계에 없음'을 확인한다"
    - 각 부품 절에 아직 없는 위 1~9의 읽기

## 의존성과 lock 변경

없다. 매니페스트, `Cargo.lock`, 정책 파일을 고치지 않았다.

## 리드에게 요청

1. **NOTICE.md(S1-G1a의 범위)에 넣을 줄.** 모두 `https://github.com/zed-industries/zed`, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0이다. 쓴 것은 API의 사용 형태뿐이고 옮긴 코드는 없다. GPL 소스는 열지 않았다. gpui 소스는 API 이름과 호출 차례를 보려고만 읽었다.

   | 파일 | upstream |
   |---|---|
   | `src/picker.rs` (계약 46) | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/text.rs`, `crates/gpui/src/elements/canvas.rs` |
   | `src/table.rs`, `src/tree.rs` (계약 46) | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/canvas.rs` |
   | `src/modal.rs` (계약 46: 상자) | 기존 줄에 `crates/gpui/src/elements/canvas.rs`를 더함 |
   | `src/tabs.rs` (계약 46: 표시, hover, 겹친 툴팁) | 기존 줄에 `crates/gpui/src/elements/div.rs`를 더함 |
   | `examples/gallery/{picker,table,tree,modal,tabs}.rs` | `crates/gpui/src/app/test_context.rs` |

2. 위 "계약과 다른 점"의 1~9를 확인해 달라. 받아들이면 `hbs_ui.md`(46.2, 46.16~46.21)에 적어 달라.
3. 견본 `탭` 쪽의 키 `Ctrl+W`(키 리스너, 견본 전용)를 `ctrl-alt-p`처럼 견본의 키로 기록해 달라.
