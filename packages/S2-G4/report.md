# S2-G4 보고
- rev: 14 | package: S2-G4 | status: done
- branch: pkg/S2-G4 | commit: 55fcfb92d9061b3204df2a919a63a086c10c3dcd | gate: PASS

## 변경 요약

이 꾸러미의 행은 하나다. 앞 에이전트가 brief의 일을 거의 다 해 두고 커밋하지 않은 채 끝났고, 마지막 핵심 gate는 clippy(all targets)에서 실패했다. 행 1이 그 작업 트리를 이어 받아 끝냈다. 커밋은 하나이고 꾸러미 전체를 담는다.

### 행 1

- **커밋.** `55fcfb92d9061b3204df2a919a63a086c10c3dcd`. base `ac50251884bb360f409b4bf77cfd75f8dbed1c5e`에서 11개 파일이 바뀌었다.
- **이어 받은 작업 트리를 확인한 것.** 소스와 시험을 끝까지 읽고 다음 문서에 대어 봤다: brief의 목표와 수용 기준, `hbs_shell.md` 48절(특히 48.3~48.9와 48.13~48.19), 계획 6.3~6.4, 결정 1~2절과 8~12절.
  - 앞 gate가 낸 clippy 실패는 셋이었다: `tests/finder`의 `type_complexity` 하나와 `cloned_ref_to_slice_refs` 둘.
  - 앞 에이전트가 gate 뒤에 이미 고쳐 두었다(`SeenEvent` 타입 별칭, `std::slice::from_ref`).
  - 고친 그대로 clippy(all targets)와 시험이 통과함을 확인했다.
- **찾아서 고친 결함: 백그라운드 실행이 막힘.** 자리는 `src/shell_finder.rs`의 `finder_ran`이다.
  - 실패 방식: 항목이 `FINDER_FOREGROUND_MAX`개를 넘는 찾기에서, 실행이 도는 동안 목록이 다시 `pending`이 되면 picker가 바뀐다(48.19 S2-G4 읽기 1). 그 실행이 끝날 때 `finder_ran`은 picker가 다르다며 곧바로 돌아갔고, 실행 중 자리(`running`)를 비우지 않았다. 그 뒤에 온 큰 목록은 검색어를 `waiting`에 넣기만 하고 아무것도 돌리지 않았다. 그래서 찾기가 `찾는 중`에 머물렀다. 48.4의 7과 8을 어긴다.
  - 고친 것: 끝난 실행은 언제나 그 자리를 비우고, 기다린 검색어를 돌린다. 줄은 세 조건이 모두 맞을 때만 준다: 지금 목록이다, `pending`이 아니다, 지금 picker다.
  - 실행은 여전히 한 번에 하나다. `running`은 하나뿐이고, 닫힌 찾기의 실행은 층과 함께 취소된다.
  - 소스 안 시험 `a_run_that_ends_after_its_picker_was_replaced_still_lets_the_next_list_run`은 고치기 전에 실패했다(실제 `(true, None, Searching)`, 기대 `(false, None, Searching)`). 고친 뒤에는 통과한다.
- **더한 시험.** `tests/window`의 `a_dirty_mark_set_again_changes_nothing_and_a_close_left_empty_is_confirmed`. 앞 작업 트리에 시험이 없던 두 읽기를 본다.
  - S2-G4 읽기 6의 앞 절: 이미 저장 안 됨인 탭에 `set_tab_dirty(true)`를 해도 걸린 닫기는 끝나지 않는다.
  - S2-G4 읽기 5: 묶음의 탭이 하나도 쓰이지 않은 채 모두 닫히면 닫기가 확정된다.
- **문서.** `hbs_shell.md` 48.1 표의 "소스 안 시험" 칸에 위의 새 소스 안 시험을 적었다.
- **꾸러미 전체가 한 것**(앞 에이전트의 작업과 행 1을 합친 것).
  - `shell_finder.rs`
    - 메서드: `open_finder`, `set_finder_items`, `finder()`.
    - 닫기와 고르기: `Ctrl+P`로 닫기, 바깥 누르기와 `escape`의 `Dismissed`, 고르기의 `Confirmed`(층이 닫히고 포커스가 돌아간 뒤).
    - 찾기 검색 칸의 `ShellNotice` 둘.
    - 줄은 순수 함수 `finder_rows`가 만든다: 순위, 상한과 `더 있음`/`외 {n}개`, `incomplete`의 줄.
    - 항목이 2 000개 이하면 검색어 처리기에서 거른다. 넘으면 백그라운드에서 한 번에 하나씩 돌리고, 그동안 온 검색어는 가장 새 것 하나만 기다린다.
  - `shell_window.rs`
    - should-close 콜백: `Shell::new`에서 등록하고, 언제나 "지금은 닫지 않음"으로 답한다.
    - `request_close_window`, 창 닫기 확인과 그 세 답.
    - 걸린 닫기(`PendingClose`)와 `report_saved`, `report_save_failed`.
    - 탭이 저장 안 됨이 될 때(`set_tab_dirty`, 저장 안 됨으로 연 탭)와 탭이 닫힐 때의 처리.
  - `shell_prompt.rs`: `open_prompt`, 그리고 층이 닫히고 포커스가 돌아간 뒤에 오는 `Answered`.
  - `shell.rs`, `shell_tabs.rs`
    - 새 층의 갈래 셋(`Finder`, `CloseWindow`, `Prompt`)과 `overlay()`.
    - `confirmation()`이 물음 층 셋의 `Modal`을 준다.
    - 바깥 누르기는 고르기 층과 물음 층에서 다르게 동작한다.
    - 찾기 상자는 팔레트 상자와 같은 너비로 그린다.
  - `shell_palette.rs`
    - `toggle_palette`는 팔레트가 아닌 층이 떠 있으면 `OverlayOpen`이다(48.3).
    - 48.13: 다음·이전 탭은 활성 항목이 있어야 쓸 수 있다.
    - `offer`를 찾기와 함께 쓴다.
  - `command.rs`: `ShellError::NotInThisStage`와 그 글을 지웠다.
  - 시험
    - `tests/finder`, `tests/window`, `tests/prompt`의 단계 표지 시험을 새 동작의 시험으로 다시 썼다(결정 9절).
    - 소스 안 시험: `shell_finder.rs`에 줄 시험 여덟과 백그라운드 시험 둘, `shell_palette.rs`에 48.13 시험 둘.
  - `hbs_shell.md`
    - 끝낸 표지와 단계의 문장: 48절 머리의 "상태", 48.1 표, 48.2의 `ShellError` 줄, 48.8, 48.13, 48.15, 48.16.
    - 48.13을 고친 결과로 46.8 표의 다음·이전 탭 두 줄과 46.13의 한계 문장.
    - 48.19의 "S2-G4의 읽기" 1~6.

## 수용 기준별 근거

1. **표지 자리가 모두 본문을 갖고 `NotInThisStage`가 없다.**
   - 본문을 갖는 것(48.16 표의 S2-G4 칸):
     - 메서드: `open_finder`, `set_finder_items`, `finder()`, `open_prompt`, `request_close_window`.
     - should-close 콜백.
     - `report_saved`와 `report_save_failed`의 걸린 닫기.
     - `confirmation()`의 물음 층 셋.
     - 새 층에서의 `toggle_palette`, 바깥 누르기, `overlay()`.
     - 다음·이전 탭의 쓸 수 있음.
   - `crates/hbs_shell/` 안에는 `NotInThisStage`도 `이 단계에 없음`도 없다. 남은 것은 `hbs_shell.md`의 기록 문장뿐이다.
2. **48.15의 S2-G4 사례마다 창 없는 시험이 있다.**
   - 찾기
     - 순위와 활성 항목(등급, `detail`에만 맞은 항목은 뒤, scalar로 센 첫 일치가 바이트 순서와 다른 차례를 냄, 길이, 등록한 쪽의 차례):
       - `finder::typed_text_ranks_by_rank_start_in_scalars_length_and_order_with_details_last`
       - 소스 안 `rank_then_start_then_length_then_order_and_detail_matches_come_last`
       - 소스 안 `the_start_counted_in_scalars_can_reverse_the_byte_order`
       - 소스 안 `the_label_length_counts_scalars_also_for_detail_matches`
     - 빈 검색어와 대소문자:
       - `the_finder_opens_over_the_content_with_focus_in_its_field_and_the_registrants_order`
       - 위의 `typed_text_...`(`BoOt`)
       - 소스 안 `an_empty_query_keeps_the_registrants_order_with_details_and_no_ranges`
       - 소스 안 `case_does_not_matter_and_no_match_gives_no_row`
     - 맞는 것 없음(`spec.empty`), `incomplete`(맞은 것이 없어도 마지막 줄), 두 마지막 줄이 함께:
       - `no_match_shows_the_empty_text_and_a_cut_list_shows_its_last_row_instead`
       - `more_matches_than_the_bound_give_two_hundred_rows_then_the_last_row`의 끝
       - 소스 안 `a_cut_list_has_its_last_row_whatever_matched_and_after_the_count`
     - `FINDER_RESULTS_MAX`보다 많이 맞음(빈 검색어도 포함, 200줄과 `더 있음`, 이유 `외 {n}개`):
       - `more_matches_than_the_bound_give_two_hundred_rows_then_the_last_row`
       - 소스 안 `more_matches_than_the_cap_give_the_first_rows_and_a_last_row_with_the_count`
       - 소스 안 `a_capped_query_keeps_the_best_rows_by_the_rule_wherever_they_are_listed`
     - `FINDER_FOREGROUND_MAX` 위에서 백그라운드가 끝나기 전에 친 두 검색어, 늦은 묶음을 버림:
       - `above_the_foreground_bound_only_the_current_querys_rows_are_shown`
       - 소스 안 `above_the_foreground_bound_one_run_goes_at_a_time_and_only_the_newest_query_waits`
       - 소스 안 `a_run_that_ends_after_its_picker_was_replaced_still_lets_the_next_list_run`
     - `pending` 다음 항목: `a_pending_list_says_searching_whatever_the_query_until_the_list_comes`
     - 떠 있지 않은 찾기의 `set_finder_items`(`FinderNotShown`): `new_items_for_a_finder_that_is_not_shown_change_nothing`
     - 다른 층 위의 `open_finder`: `a_finder_while_another_overlay_is_shown_is_overlay_open`
     - `enter`와 누르기: `enter_and_a_press_choose_after_the_finder_closed_and_focus_went_back`
     - `escape`, 바깥 누르기, `Ctrl+P`의 닫기:
       - `escape_a_press_outside_and_ctrl_p_close_the_file_finder_with_dismissed`
       - `ctrl_p_runs_the_registrants_command_which_opens_the_finder_and_ctrl_p_closes_it`(팔레트 위의 `Ctrl+P`도 본다)
     - 찾기 위의 `Ctrl+Shift+P`와 탭·영역·메뉴 키: `while_the_finder_is_shown_the_palette_tab_region_and_menu_keys_do_nothing`
     - 검색 칸의 거절: `a_refused_query_of_the_finder_is_a_notice`
     - 50 000개 항목: `fifty_thousand_items_are_ranked_in_the_background_and_a_frame_builds_the_visible_rows`
   - 창 닫기
     - 저장 안 된 탭 없음(콜백의 길과 `request_close_window`): `with_no_dirty_tab_the_close_button_and_the_request_confirm_at_once`
     - 확인(제목, fixture의 글 셋, 포커스는 `취소`): `with_dirty_tabs_the_close_asks_once_with_their_titles_in_strip_order`
     - `취소`와 `escape`: `cancel_and_escape_end_the_close_and_focus_goes_back`
     - `저장 안 함`: `discard_confirms_the_close_and_keeps_every_tab_open`
     - `모두 저장`(띠의 차례, `then_close: false`), 모든 `report_saved` 뒤에만 확정, 걸린 닫기 동안의 둘째 요청(두 길 모두 `ClosePending`, 확인 없음), 걸린 닫기는 층이 아님: `save_all_asks_each_dirty_tab_in_strip_order_and_confirms_only_after_every_report`
     - `report_save_failed`, 끝난 닫기 뒤의 요청은 다시 물음: `a_failed_save_ends_the_close_and_a_later_close_asks_again`
     - 아직 저장 안 됨인 탭의 `report_saved`: `a_report_for_a_tab_still_dirty_ends_the_close_as_edited`
     - 깨끗한 탭이 저장 안 됨이 됨(묶음 밖의 탭, 쓰인 묶음의 탭, 저장 안 됨으로 연 탭): `a_tab_that_becomes_dirty_ends_the_close_as_edited`
     - 알림 없이 깨끗해진 탭: `a_tab_that_becomes_clean_without_a_report_confirms_nothing`
     - 묶음의 탭이 닫힘:
       - `a_tab_of_the_close_that_closes_leaves_it`
       - `the_last_unwritten_tab_of_the_close_that_closes_confirms_it`
       - `a_dirty_mark_set_again_changes_nothing_and_a_close_left_empty_is_confirmed`
     - 답한 때 저장 안 된 탭이 없음: `with_no_dirty_tab_left_at_the_answer_save_all_confirms_at_once`
     - 확인이 떠 있을 때의 둘째 요청: `a_second_request_while_the_confirmation_is_shown_is_overlay_open`
     - 저장 안 된 탭이 모두 없어진 뒤의 요청(S2-G4 읽기 4): `a_request_after_the_dirty_tabs_were_saved_confirms_and_closes_the_shown_confirmation`
     - 저장 안 된 탭과 다른 층, 저장 안 된 탭 없이 다른 층: `dirty_tabs_with_another_overlay_refuse_the_request_and_clean_ones_confirm_it`
     - 걸린 닫기 밖과 묶음 밖의 알림: `reports_outside_the_close_change_nothing`. 행 2의 `surface::contract48::the_reports_change_nothing_outside_a_pending_close`도 본다.
   - 물음
     - 답마다 `Answered`(닫힘과 포커스 뒤): `each_answer_comes_with_the_id_after_the_question_closed_and_focus_went_back`
     - `escape`는 취소 답, 바깥 누르기는 아무 일 없음: `escape_chooses_the_cancel_answer_of_the_spec_and_a_press_outside_chooses_nothing`
     - 겹창 하나 규칙: `a_question_while_another_overlay_is_shown_is_overlay_open`
     - 물음 위의 팔레트 키와 `Ctrl+P`: `while_a_question_is_shown_the_palette_keys_ctrl_p_and_the_tab_keys_do_nothing`
     - 창이 먼저 닫힘: `a_window_closed_while_a_question_is_shown_gives_no_answer`
   - 다음·이전 탭(48.13): 소스 안 `next_and_previous_cannot_run_while_a_restored_state_leaves_nothing_active`, `next_and_previous_can_run_with_two_entries_and_one_active`.
3. **1단계와 계약 48의 기존 시험이 고치지 않은 채 통과한다.**
   - base 이후 바뀐 파일:
     - `src/`의 일곱: `command.rs`, `shell.rs`, `shell_finder.rs`, `shell_palette.rs`, `shell_prompt.rs`, `shell_tabs.rs`, `shell_window.rs`.
     - 범위의 시험 폴더 셋(`tests/finder`, `tests/window`, `tests/prompt`).
     - `hbs_shell.md`.
   - 그대로인 것: `src/fixtures/**`, `tests/surface/**`, `tests/fixture/**`, `tests/support/**`, `tests/tabs/**`, `tests/palette/**`, `tests/hbs_shell.rs`, `src/shell_tests.rs`, `src/tests.rs`.
   - 시험은 모두 통과한다: 소스 안 31개, 통합 128개.
4. **핵심 gate가 통과한다.** 아래 "gate 출력"의 마지막 줄이 PASS다.

## 설계 결정과 이유

- **찾기의 줄은 순수 함수 하나가 만든다**(`finder_rows(items, query, incomplete)`).
  - 검색어 처리기와 백그라운드가 같은 함수를 불러서 결과가 같다.
  - picker는 줄의 id와 글을 돌려주지 않는다. 그래서 소스 안 시험이 이 함수를 직접 부른다.
  - 정렬 열쇠는 `(묶음, 등급, 첫 일치의 scalar 자리, label의 scalar 길이, 등록 차례)`다. 등록 차례가 들어 있어 열쇠가 모두 다르다.
  - 그래서 상한을 넘으면 `select_nth_unstable`로 앞 200개만 고르고 그것만 정렬한다. 비용은 맞은 수에 비례한다.
- **셸은 항목을 복사하지 않는다.** `FinderLayer`가 등록한 쪽의 `Arc<[FinderItem]>`을 쥐고, 백그라운드에도 그 `Arc`를 넘긴다(48.4의 1).
- **백그라운드 실행은 한 번에 하나다.**
  - 필드 셋을 둔다: `running`(돌고 있는 task 하나), `waiting`(가장 새 검색어 하나), `list`(목록 번호).
  - 끝난 실행은 자리를 비운다. 지금 목록이고, `pending`이 아니고, 지금 picker일 때만 줄을 준다.
  - 지난 검색어의 결과는 picker의 `set_items`가 버린다(46.16).
  - 닫힌 찾기의 실행은 층의 task와 함께 취소된다.
- **목록이 다시 `pending`이 되면 picker를 바꾼다**(S2-G4 읽기 1).
  - 키트 고르기 목록은 새 검색어가 와야만 `찾는 중`으로 돌아간다. 그래서 줄을 보이던 picker를 같은 검색어를 가진 새 picker로 바꾼다.
  - `set_finder_items`에는 창이 없으므로 바꾸는 일을 셸의 갱신 뒤로 미룬다(`cx.defer`).
  - 검색 칸이 조합 중이면 바꾸지 않는다.
- **마지막 줄 둘의 id**는 `shell.finder.more`와 `shell.finder.incomplete`다. 두 줄은 고를 수 없으므로 등록한 쪽에 알려지지 않는다.
- **찾기 상자는 팔레트 상자와 같다.** 상수 이름을 `PALETTE_WIDTH_REM`에서 `PICKER_BOX_WIDTH_REM`으로 바꿨다. 값은 32 rem 그대로다(`ux.md` 2.1.2 "팔레트처럼").
- **걸린 닫기는 층이 아니라 셸의 필드다**(`pending_close: Option<PendingClose>`). 탭마다 `report_saved`가 왔는지를 적는다.
  - 확정하는 곳은 `confirm_if_saved` 하나뿐이다: 묶음의 모든 탭에 알림이 왔고 어느 탭도 저장 안 됨이 아닐 때.
- **창 닫기 확인의 `ModalSpec`은 고정 상수로 만든다.** 그래서 만들기가 실패하면 `panic!`이다. 1단계의 저장 안 된 변경 확인과 같은 방식이다.
- **should-close 콜백**은 셸 entity의 약한 참조로 `request_close_window`를 부르고 언제나 거짓을 돌려준다. 이 길의 거절(`ClosePending`, `OverlayOpen`)은 아무에게도 알리지 않는다(48.6의 2).

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G4\scope.txt base=ac50251884bb360f409b4bf77cfd75f8dbed1c5e; 11 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 11 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 247 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 310 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 963 files outside legacy/ (963 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 60 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbs_shell.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 487 file(s) from 21 dep-info file(s); none under legacy/, every .rs file scanned; 168 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌았고, 커밋은 그 작업 트리를 바꾸지 않고 담았다. 로그 전체는 D:\hbstudio-wt\g1\target\gate-s2g4-row1.log다. "NotInThisStage found 60 time(s)"는 작업공간 전체의 수이고, `hbs_shell`의 소스에는 없다.

## 계약과 다른 점, 남은 것

- **46.8 표의 두 줄과 46.13의 한 문장을 고쳤다.**
  - brief는 `hbs_shell.md`에서 고칠 곳을 셋으로 묶었다: 이 꾸러미가 끝내는 표지의 문장, 단계의 문장, 계약이 고를 자리로 남긴 곳의 읽기.
  - 48.13을 고치면 46.8 표의 "띠의 항목이 둘보다 적으면"이 틀린 글이 된다. 그래서 두 줄을 "적거나 활성 항목이 없으면(48.13)"으로 고쳤다.
  - 46.13의 한계 문장은 "꾸러미 S2-G4가 고쳤다(48.13)"로 바꿨다.
  - 이 고침은 주도 세션이 받아들이거나 되돌린다.
- **시험이 없는 것.**
  - 검색 칸이 조합 중일 때 picker를 바꾸지 않는 갈래(S2-G4 읽기 1의 끝).
  - 찾기 길의 `ShellNotice::RenderFailed`. 키트가 그 사건을 내게 하는 입력을 이 행에서 찾지 않았다. 팔레트 길의 `RenderFailed`도 크레이트에 시험이 없다.
- **소유자 화면 확인 필요.** 창을 띄우지 않았으므로 아래는 보지 못했다(결정 8절이 확인표 1차로 넘긴 것).
  - 실제 창의 닫기 단추와 시스템 닫기(48.17).
  - 찾기의 모양과 두 마지막 줄.
  - 창 닫기 확인의 모양과 글.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `hbs_shell.md` 48.19의 "S2-G4의 읽기" 1~6을 받아들이거나 고친다.
2. 46.8 표 두 줄과 46.13 문장의 고침을 받아들이거나 되돌린다.
3. report.md를 쓰지 못했다. 이 메시지의 보고를 D:\hbstudio-wt\coord\packages\S2-G4\report.md로 저장한다.

ROW 행 1 55fcfb92d9061b3204df2a919a63a086c10c3dcd gate=PASS