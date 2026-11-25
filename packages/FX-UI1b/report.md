# FX-UI1b 보고
- rev: 16 | package: FX-UI1b | status: done
- branch: pkg/FX-UI1b | commit: e36e7a0641d91cc0bd436db380a0faa69f8adaa8 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

### 수정 회차 1

**F1** 고침(커밋 `e36e7a06`).
- `docs/interfaces/hbs_view_bench.md`의 「꾸러미 FX-UI1b」 절을 파일 끝에서 옮겼다. 새 자리는 38.3 「벤치 문서」의 편집 문단(「편집은 그 판의 값 하나를 바꾸는 패치다…」) 바로 뒤다. 이 절이 다루는 설정 항목 보기의 편집이 그 문단에 있다.
- 절은 굵은 머리 문단으로 바꿨다. `##` 머리를 그 자리에 두면 뒤의 38.3 문단들이 이 절 아래에 드는 것처럼 읽히기 때문이다. 내용은 그대로다.
- 이제 파일 끝은 base(`7a4738e`)와 같다. main이 끝에 붙인 「FX-UI2b」·「FX-UI2c」 절과 이 꾸러미의 변경은 20줄 넘게 떨어져 있다.
- 다른 계약 문서도 확인했다. 이 꾸러미가 고친 `docs/interfaces/`의 나머지 12개 문서와 `docs/spec/ux.md`를 main `3efe2ca`는 base 뒤로 바꾸지 않았다. 문서마다 `git diff --numstat 7a4738e main`이 비었다. 그래서 옮길 곳은 이 파일 하나다.
- 확인 방법: `git merge-tree --write-tree --name-only HEAD main`.
  - 고치기 전 `1d569b2f`: `CONFLICT (content): Merge conflict in docs/interfaces/hbs_view_bench.md`, exit 1.
  - 새 커밋 `e36e7a06`: 충돌 없이 exit 0, 트리 `7c0980e1`.
  - `crates/hbstudio/tests/hbstudio.rs`는 두 번 다 자동으로 합쳐졌다. 합친 트리의 모듈 줄은 `mod fx_ui2; mod fx_ui2b; mod fx_ui2c; … mod fx_ui1; mod fx_ui1b;`다.
- 이 명령은 가지와 작업 트리를 바꾸지 않는다. 다른 가지를 합치거나 가져오지 않았다.

### 앞 회차(커밋 `1d569b2f`까지)

지적마다 한 일이다. 괄호 안은 고치기 전 코드에서 그 시험이 어떻게 실패하는지다. 크레이트는 `crates/` 아래, `fx_ui1b::…`는 `hbstudio`의 `tests/fx_ui1b/`다.

**FR-UXA-16** 고침. 원문이 아닌 하위 보기가 앞에 있으면, 편집기 명령과 범위로 가는 탐색이 원문 보기로 바꾼 뒤에 돈다.
- 시험: `fx_ui1b::views::editor_commands_and_places_show_the_source`
- 전에는: 하위 보기가 그대로 앞에 남았다.

**FR-UXA-17** 고침. 읽기 전용 탭에서도 「보기: 원문」이 꺼지지 않는다.
- 시험: `fx_ui1b::views::view_source_leads_back_from_the_csv_view`
- 전에는: `쓸 수 없음(이 탭에 해당 보기가 없음)`이었다.

**FR-UXA-18** 고침. 다음이 `쓸 수 없음(이유)`로 꺼진 모양이 되고, 누르면 이유를 말한다: 환영 단추, 앱 메뉴 항목, DUT·벤치 설정 항목 보기의 단추. 물려받은 행과 고칠 값이 없는 행을 고르면 이유를 말한다.
- 시험: `fx_ui1b::welcome::the_welcome_actions_say_when_they_cannot_be_used`, `fx_ui1b::chrome::the_menus_save_is_disabled_without_a_document_tab`, `fx_ui1b::fields::the_dut_fields_say_why_and_keep_their_rows`, `fx_ui1b::fields::the_bench_fields_follow_the_language_and_say_why`, `hbs_shell` `fx_ui1b::a_menu_entry_is_disabled_with_the_reason_of_its_command`
- 기대를 바꾼 시험: `start::commands`의 둘(`a_menu_entry_runs_its_command_and_a_refusal_is_a_notice`, `the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window`)
- 전에는: 단추가 보통 모양, 메뉴 항목이 켜진 모양이었고, 꺼질 때도 이유가 없었다. 물려받은 행에서는 아무 일도 없었다.

**FR-UXA-19** 고침. 고른 카드가 없으면 옮기기 단추가 `쓸 수 없음(고른 카드 없음)`이고, 누르면 그 알림이 뜬다.
- 시험: `hbs_view_steps` `steps::fx_ui1b::without_a_chosen_card_the_move_buttons_say_why`
- 전에는: 알림이 없었다.

**FR-UXA-20** 고침. `StepsFrame.card`와 띠의 `카드: {글}`을 더했다. 단계 보기의 「시나리오: 구조 편집」도 그 카드의 줄로 연다.
- 시험: `steps::fx_ui1b::a_row_inside_a_step_chooses_the_step`
- 전에는: `card`가 없었다.
- 조립 쪽(`author_focus_line`)은 시험이 직접 보지 않는다.

**FR-UXA-21** 고침. 목록 칸의 [다음]이 강조한 항목을 받는다.
- 시험: `fx_ui1b::author::next_on_a_list_field_takes_the_highlighted_item`
- 전에는: `값을 입력하세요`가 떴다.

**FR-UXA-22** 고침. 트리 행에서 이름이 먼저 폭을 갖는다(보조 글이 있으면 60%까지). 보조 글은 끝을 줄이고 툴팁에 전문을 둔다.
- 시험: `hbs_ui` `tree::fx_ui1b::a_long_detail_does_not_push_the_label_out`
- 전에는: 긴 보조 글이 이름의 폭을 줄였다.

**FR-UXA-23** 고침. 트리에 늘 세로 스크롤 막대가 있다.
- 시험: `tree::fx_ui1b::a_tree_longer_than_its_view_shows_a_scroll_bar`

**FR-UXB-13** 고침(키트 몫). 트리에서 Ctrl+C는 고른 행의 글을 복사한다. 목록에서는 `set_copy_text`로 주인이 준 글을 복사한다.
- 시험: `tree::fx_ui1b::ctrl_c_copies_the_selected_row`, `list::tests::ctrl_c_copies_the_text_the_owner_gives_for_the_selected_row`
- 전에는: 클립보드가 그대로였다.

**FR-UXA-24, FR-UXB-10의 셸 몫** 고침. 상태 표시줄과 설정 창의 벤치 상태, 진단 띠의 중단점 메모를 `StatusLabel`(아이콘 + 글)로 그린다. 찾기 막대 몫은 이의(아래).
- 시험: `hbs_shell` `fx_ui1b::the_bench_state_in_the_status_bar_has_its_icon`, `fx_ui1b::chrome::the_safety_button_and_the_bench_state_say_what_holds`, `hbs_view_source` `part2::fx_ui1b::the_breakpoints_note_is_a_label_in_the_windows_language`

**FR-UXA-26** 고침. 세 곳의 낱말을 맞췄다.
- 잘린 훑기의 영어 글을 하나로 맞췄다.
- 레지스트리 미준비는 `쓸 수 없음(레지스트리 준비 중)`이다.
- 구조 편집의 할 일 이유는 `쓸 수 없음(선택한 줄 없음)`이다.
- 시험: `hbs_view_explorer` `explorer::rows::a_truncated_scan_says_so_in_its_first_row`(늘림), `fx_ui1b::author::the_operations_without_a_line_say_so_in_the_availability_form`

**FR-UXA-25** 고침. 중단점 메모와 벤치 설정 항목 보기가 언어가 바뀌면 다시 짓는다. 배선·선택 거절 알림 둘은 `translated_notice`로 바꿨다.
- 시험: `part2::fx_ui1b::the_breakpoints_note_is_a_label_in_the_windows_language`, `fx_ui1b::fields::the_bench_fields_follow_the_language_and_say_why`
- 전에는: 한국어가 남았다.
- 알림 둘은 시험하지 않았다.

**FR-UXA-34** 고침. 편집기 거절의 글을 알기 쉬운 말로 바꿨다. 문서 서비스의 모든 거절이 그 까닭(`EditRefused`)을 단다.
- 시험: `hbs_ui` `editor::frame::the_stale_and_refused_edits_are_said_in_plain_words`
- 기대를 바꾼 시험: `hbs_view_source`의 `part1::editing::an_edit_the_service_refuses_is_a_notice_and_changes_nothing`, `part1::notices::the_widget_refusals_are_notices_in_their_order`, `part1::outside::after_the_document_closes_the_view_keeps_its_text_and_refuses_edits`
- 전에는: `Rejected(Refused)`, `지난 글에 대해…`였다.

**FR-UXA-27, FR-ALL-22, FR-UXB-29** 고침. 팔레트 줄에 키를 보인다. 등록자가 `Command::key`로 준 키가 먼저이고, 없으면 셸이 묶은 키다.
- 시험: `hbs_shell` `fx_ui1b::palette_rows_show_the_keys_of_their_commands`, `hbs_ui` `key_label::tests::keys_are_written_as_the_palette_writes_them`, `fx_ui1b::chrome::the_palette_shows_the_keys_of_the_assemblys_commands`

**FR-UXA-56, FR-GAP-17** 고침(기록 삭제와 걷기는 요청). 팔레트에 명령 21개(`COMMANDS_WAVE2`)를 더했다.
- 패널 여섯을 여는 명령, 최근 폴더 열기
- 벤치 파일과 대상 고르기, 문서 정리
- 벤치 패널 단추 아홉, 대화의 첨부와 닫기
- 꺼진 명령은 해당 단추와 같은 이유를 보인다.
- 시험: `fx_ui1b::palette::the_palette_reaches_panels_choices_and_the_bench_panels_buttons`
- 행 수 기대를 바꾼 시험: `scenario::commands::the_part2_commands_and_part1_are_every_registered_command`

**FR-UXA-35** 고침. 상태 표시줄의 Tab 차례가 그린 차례와 같다.
- 시험: `hbs_shell` `shell::tests::tab_goes_through_the_status_bar_in_its_drawn_order`

**FR-UXA-28** 고침. 명시적 완성에 항목이 없고 이유(`problem`)가 있으면 `완성: 쓸 수 없음({이유})`를 알린다.
- 같은 팩 그룹을 두 파일이 선언한 레지스트리는 창 시험에서 만들지 못했다. 그 갈래는 FR-UXA-52 시험이 지나는 같은 `!asked.typed` 자리로만 덮인다(아래 남은 것).

**FR-UXA-52** 고침. 명시적 요청에 후보가 없으면 `완성: 후보 없음`. 글자를 칠 때의 요청은 말이 없다.
- 시험: `part2::fx_ui1b::an_explicit_request_with_no_candidate_says_so`

**FR-UXA-29** 고침. 멤버·인자·낱말 항목이 그 이름을 선언한 타입의 팩을 단다.
- 시험: `hbs_workspace` `analysis::complete::each_item_carries_the_pack_of_its_declaration`(바꿈·늘림), `hbs_view_source` `part2::completion::the_items_carry_their_pack_notes`(바꿈)
- 전에는: `NotNamed`, `팩: 알 수 없음`이었다.

**FR-UXA-30** 고침. 이 파일 종류에 없는 층은 띠에서 빠지고, 적용되는 층이 다 돌면 0을 보인다. 적용되는 층이 없으면 `검사: 쓸 수 없음(이 파일 종류에는 없음)` 하나만 보인다.
- 시험: `surface::part2::the_strip_shows_its_items_in_order`(바꿈)
- 전에는: 같은 이유가 세 층에 나란히 섰다.

**FR-UXA-31** 고침. gutter 표시가 편집만큼 옮겨 그려진다.
- 시험: `hbs_ui` `editor::frame::gutter_marks_move_with_typed_text`

**FR-UXA-32** 고침.
- 메시지 띠가 캐럿 아래 다른 진단의 수(`외 진단 {n}건`)를 보이고 툴팁에 그 진단들을 둔다. `외 {n}줄`에도 툴팁이 있다.
- 문제 패널은 메시지의 모든 줄을 ` / `로 잇는다.
- 시험: `decorations::a_second_mark_under_the_caret_is_counted_in_the_strip`, `hbs_view_problems` `problems::fx_ui1b::a_message_of_two_lines_is_read_whole`

**FR-UXA-43** 고침. 문제 패널의 파일 행에 `저장된 내용 기준: {이름}`을 보인다.
- 시험: `problems::fx_ui1b::the_bench_layer_names_its_profile_and_saved_bytes_are_said`

**FR-UXA-44** 고침(`ProjectFile`은 요청). 새 `layer_reason_with_cause_in`이 프로필 이유에 ` · {원인}`을 붙인다.
- 원인은 셋 가운데 하나다: 파일과 운영체제 원문, UTF-8 위치, 또는 첫 오류의 `파일:줄: 메시지`와 ` 외 n건`.
- 진단 띠, 완성 거절, 문제 패널이 이 함수를 쓴다.
- 시험: `hbs_workspace` `derived::layers::a_context_profile_that_cannot_be_used_is_said_so`(늘림), `hbs_view_source` `surface::part2::a_profile_that_cannot_be_used_reads_by_its_cause`, `fixture::part2::every_text_of_part_2_is_stated_in_the_contract_table`, `part2::strip::each_variant_of_the_example_gives_its_strip`, `hbs_view_problems` `surface::tables::each_label_and_reason_has_its_contract_source`

**FR-UXA-49** 고침. 문제 패널이 새 행을 짓는 동안 보이던 행을 그대로 둔다.
- 시험: `problems::a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts`(바꿈)
- 전에는: 행이 비었다.

**FR-GAP-11** 고침. `편집기: 문서 정리`는 `hbs fmt`와 같은 표준형으로 바꾸고, 되돌리기 한 걸음이다.
- 시험: `fx_ui1b::palette::format_document_writes_the_standard_form_as_one_step`

**GEN-X-06** 고침. `CompletionList.context`를 더했다. 다른 문맥 세대의 목록과 확정은 버린다.
- 시험: `part2::fx_ui1b::a_list_made_for_another_dut_profile_is_dropped`

**GEN-R-7** 고침.
- 문제 패널의 층 요약이 `DUT 프로필과 벤치 · {프로필 파일}`이다.
- 완성의 `$dut.` 값과 `dut.` 절차 행의 보조 글에 그 값이 온 프로필 이름(`CompletionList.profile`)을 단다.
- 목록 프로필의 절차를 읽는 몫은 FX-GEN이다(판단 D-19).
- 시험: `problems::fx_ui1b::the_bench_layer_names_its_profile_and_saved_bytes_are_said`, `part2::fx_ui1b::the_dut_values_name_the_profile_they_come_from`

**GEN-X-07** 고침. 허용되지 않은 팩의 선언형 그룹은 고를 수 있고, `note`에 팩 상태를 단다. 코드 명령은 그대로 꺼져 있다.
- 시험: `derived::the_authoring_list_keeps_an_unpermitted_code_command_its_role_argument_and_bilingual_reason`(늘림)

**FR-UXA-36, FR-GAP-16** 고침. 환영 쪽에 최근 폴더 목록을, 팔레트에 `프로젝트: 최근 폴더 열기`를 더했다.
- 시험: `fx_ui1b::palette::recent_folders_are_offered_in_the_palette_and_the_welcome_page`

**FR-UXA-39** 고침. 알림 줄의 수(`외 n건 · 버린 알림 d건`)는 잘리지 않는 꼬리이고 툴팁에도 있다.
- 기대를 바꾼 시험: `start::status::pressing_the_message_item_marks_its_notice_seen_and_shows_the_next`, `surface::notices`의 두 시험

**FR-UXA-40** 고침. 주 창 제목은 `hbstudio` 또는 `{제목} — hbstudio`, 설정 창은 `설정 — hbstudio`이고 OS 창 제목에도 들어간다.
- 시험: `hbs_shell` `fx_ui1b::the_window_title_names_the_app`, `fx_ui1b::chrome::the_windows_are_named`

**FR-UXA-41** 고침(문서). `ux.md` 2.1.1의 "Zed와 다른 점"과 §17.4 행에 환영 쪽과 최근 폴더의 차이를 적었다.

**FR-UXA-47** 고침. 이미 열린 파일을 `Start`로 다시 고르면 캐럿을 그대로 둔다.
- 시험: `fx_ui1b::files::an_open_file_chosen_again_keeps_its_caret`

**FR-UXA-48** 거절 글과 경고는 고침, 대문자 확장자를 알아보는 것은 이의(아래).
- 시험: `fx_ui1b::files::a_test_name_in_other_letter_case_is_told`

**FR-UXA-51** 고침. 언어 후보에 이름(영어, 한국어)을 달고, 설정 검색이 두 언어 어느 쪽에도 맞춘다.
- 시험: `hbs_view_settings` `view::tests::each_language_candidate_has_its_name`, `prepare::tests::a_query_in_either_language_finds_the_item`, `settings::search`(기대 바꿈)

**FR-UXA-55** 고침. 구조 편집의 미리 보기가 자리를 `[줄:칸]`으로 보인다.
- 시험: `derived::structural_authoring_checks_selected_dut_limits_group_ranges_and_reading_types`(늘림)

**FR-UXA-57** 고침. 변환 보기의 거절 행을 누르면 원문 보기의 그 줄로 간다.
- 시험: `fx_ui1b::views::a_refused_row_of_the_converted_view_leads_to_its_line`

**FR-UXA-58(이름·확장자 몫)** 고침. 경로 창에 `new.hbt`를 채우고, 확장자 없는 이름에는 `.hbt`를 붙인다.
- 시험: `fx_ui1b::palette::a_new_document_without_an_extension_is_a_test`

**FR-ALL-20, FR-GAP-20의 (2)** 고침. 옮긴 뒤 `소속 바뀜: 4줄`, `들여쓰기만 바뀜: 7줄, 8줄`처럼 줄 번호를 보인다.
- 시험: `steps::moves::leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`(바꿈)

**FR-ALL-25** 고침. 분석 중에 부른 구조 편집이 분석이 발행되면 스스로 열린다.
- 시험: `fx_ui1b::author::an_editor_asked_for_during_the_analysis_opens_when_it_is_done`

**FR-UXA-42** 고침. DUT·벤치 설정 항목 보기가 값을 쓸 때 행과 고른 항목을 그대로 두고, 행을 고르면 입력 칸이 포커스를 받는다.
- 시험: `fx_ui1b::fields::the_dut_fields_say_why_and_keep_their_rows`

**FX-UI2 요청 4** 고침. [안전 상태로]가 보낼 수 없으면 꺼진 모양과 이유를 보이고, 누르면 FX-UI2의 알림이 뜬다.
- 시험: `hbs_shell` `fx_ui1b::the_safety_button_is_disabled_with_its_reason_and_still_asks`, `fx_ui1b::chrome::the_safety_button_and_the_bench_state_say_what_holds`

**FR-FNB-26** 고침. 예제에 `.gitignore`(`.hbstudio/runs/`)를 넣었다. `stage4/mod.rs`의 파일 수 기대는 5다.
- 시험: `hbs_workspace` `example::tests::the_example_keeps_its_run_records_out_of_git`

**장치** 고침. `surface/one_language.rs`에 셋째 규칙을 더했다. 이 규칙은 두 꼴을 찾는다: 짝의 반쪽(`.korean` 등)을 혼자 읽는 자리, 다른 크레이트의 `Display`를 `{e}`나 `to_string()`으로 화면 글에 넣는 자리.
- 범위 안에서 찾은 자리를 고쳤다: `RegistrationError::text_in`, `NoUsableDisplay::text_in`, 명령 등록의 짝.
- 시스템 글(OS, std, gpui)은 이유와 함께 `SYSTEM_TEXT`와 `SYSTEM_TEXT_ASSEMBLY`에 적었다.
- 범위 밖 파일의 자리는 `LEFT_TO_OTHERS`에 적었다(요청 3). 적힌 자리가 없어지면 시험이 알린다.
- 시험: `surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language`, `the_detector_reads_halves_and_displays`, `surface::values::a_start_error_says_what_failed_with_the_text_it_carries`(바꿈)

## 수용 기준별 근거

1. 지적마다 고침, 이의, 요청 가운데 하나다(위). 고친 것은 핵심 gate에서 도는 자동 시험이 있다.
2. 계약 문서를 고쳤다.
   - 다음 문서에 "꾸러미 FX-UI1b" 절을 더했다. `docs/interfaces/`의 `hbs_ui`, `hbs_shell`, `hbs_workspace`, `hbs_view_source`(9.9의 표 행 포함), `hbs_view_steps`, `hbs_view_command`, `hbs_view_explorer`, `hbs_view_problems`, `hbs_view_settings`, `hbs_view_welcome`, `hbs_view_dut`, `hbs_view_bench`, `hbstudio`.
   - `hbs_view_bench`의 절은 파일 끝이 아니라 38.3의 편집 문단 뒤에 있다(F1).
   - 본문을 고친 곳: `hbs_ui` 46.18의 "트리에는 스크롤 막대가 없다", `hbs_view_problems`의 "기존 행을 걷고".
   - `docs/spec/ux.md`: 2.1.1의 환영 쪽 행, §17.4 행의 최근 폴더, 1절 알림 줄의 수.
3. 눈으로 확인할 것은 아래 "소유자 확인 필요"에 있다.
4. 핵심 gate가 `e36e7a06`에서 통과했다. main `3efe2ca`와 충돌 없이 합쳐진다(F1의 `merge-tree` 확인).

## 설계 결정과 이유

- **F1의 자리.** 이 절은 설정 항목 보기(`src/editor.rs`)의 계약이다. 그래서 같은 편집을 말하는 38.3의 편집 문단 뒤에 두었다. 굵은 머리 문단으로 바꾼 것은 뒤의 38.3 본문이 이 절 아래로 들지 않게 하려는 것이다. 다른 꾸러미가 파일 끝에 절을 더 붙여도 이 자리와는 겹치지 않는다.
- **`Button::unavailable(이유)`.** 단추를 꺼진 모양으로 그리고 툴팁에 이유를 두되, 누르면 여전히 주인을 부른다. `ux.md` 3의 "이유와 함께 꺼 둔다"와 누를 때 알림을 띄우는 흐름을 함께 지키기 위해서다. `disabled`는 그대로 둔다.
- **메뉴 항목의 가용성은 명령의 가용성을 그대로 묻는다**(`add_command_menu`). 묻는 때는 메뉴를 열 때와 탭이 바뀌거나 닫힐 때다. 폴링은 없다.
- **원인 붙은 층 이유는 별도 함수다**(`layer_reason_with_cause_in`).
  - `layer_reason_text_in` 자체를 바꾸면 범위 밖 뷰와 범위 밖 시험(`stage3::views`)의 글까지 바뀐다.
  - 처음에는 바꿨다가 gate가 범위 밖 파일 변경으로 막아서 이렇게 나눴다.
  - 명령 패널, 다이어그램, 실행 패널은 짧은 글 그대로다.
- **완성 항목의 팩은 이름으로 찾는다.** 계약 25의 후보에 타입이 없고 `hbs_plan`은 고치지 않는다. 그래서 그 이름을 선언한 타입들의 팩을 찾고, 팩이 갈리면 `NotNamed`로 둔다.
- **gutter 표시는 위젯이 편집만큼 옮긴다.** 정확한 위치는 다음 배경 계산이 다시 준다.
- **문서 정리.** 표준형은 배경 실행기에서 짓고, 시작할 때의 판(revision)으로만 편집한다.
- **분석 중에 부른 구조 편집.** (문서, 줄)을 기억했다가 그 문서의 분석 발행 사건에 연다. 그 사이 문서가 닫히거나 다른 편집이 열렸으면 잊는다.

## gate 출력

수정 회차 1(`e36e7a06`의 작업 트리, 커밋 직전)의 마지막 요약부다.

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2021 file(s) from 78 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 414 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 출력은 `D:\hbstudio-wt\g1\target\gate5.txt`에 있다. gate가 지나간 뒤 바꾼 것은 없고, 그 작업 트리를 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

**이의**
- **FR-UXA-24의 찾기 막대.** `찾는 중`, `일치 없음`, `쓸 수 없음(일치 없음)`은 찾기 막대 수 칸의 메시지다. `ux.md` 4절이 그렇게 적었고 상태 라벨 표에는 없다. 그래서 고치지 않았다. 리드가 상태 라벨로 판정하면 키트의 `FindStatus`를 그리는 곳만 바꾸면 된다.
- **FR-UXA-48의 대문자 확장자 인식.** 파일 종류는 `hbs_files::kind_of`의 정확한 대소문자 규칙이고, `hbs_files`는 이 꾸러미가 고치지 않는다. 명령줄과 엔진도 같은 규칙이다. 앱만 `.CSV`를 테스트로 보면 두 길이 갈린다. 대신 파일을 열 때 경고하고, 가져오기 거절이 원인을 말한다.

**남은 것**
- FR-UXA-28의 같은 그룹 충돌 레지스트리는 창 시험에서 만들지 못했다. 검증된 제품 팩의 다이제스트를 바꾸거나 데모 팩을 깔아야 한다.
- FR-UXA-25의 알림 둘은 시험하지 않았다.

**수정 회차 1의 절차 메모**
- 병합 확인의 임시 파일을 만들 때 `cmd /c "git show … > target\…"` 리디렉션을 썼다. 4절의 셸 문자열 조립에 닿는다.
- 그 임시 파일은 `target\` 아래에 두었다가 지웠다. 남긴 것도 커밋한 것도 없다.
- 마지막 확인은 `git merge-tree`로 했다.

**소유자 확인 필요**
- 트리 행의 60% 나눔과 보조 글의 잘림
- 트리 스크롤 막대
- 꺼진 단추의 툴팁
- 메뉴의 꺼진 항목 `{라벨} — 쓸 수 없음({이유})`
- 알림 줄의 꼬리
- 환영 쪽의 최근 폴더
- 단계 보기의 `카드: {글}`
- 완성 행의 프로필 이름
- OS 창 제목(작업 표시줄, Alt+Tab)

**새 화면 글(영어 · 한국어)**

수정 회차 1은 새 화면 글을 더하지 않았다.

키트
- `{n} more diagnostics here` · `외 진단 {n}건`
- `The text changed before this was done; nothing changed` · `글이 그사이 바뀌어 아무것도 바꾸지 않았습니다`
- `The document did not take the edit` · `문서가 이 편집을 받지 않았습니다`

셸
- `{label} — Unavailable ({reason})` · `{label} — 쓸 수 없음({reason})`
- `hbstudio`, `{title} — hbstudio`
- `RegistrationError::text_in`의 네 짝:
  - `registration names must not be empty` · `등록 이름이 비어 있으면 안 됨`
  - `duplicate registration ID: {id}` · `등록 식별이 겹침: {id}`
  - `status row accepts at most 16 registered items` · `상태 표시줄에는 등록 항목을 16개까지 둘 수 있음`
  - `command titles must be one line that is not empty or blank` · `명령 제목은 비지 않은 한 줄이어야 함`
- `no display can contain the native minimum window size` · `창의 최소 크기가 들어갈 화면이 없음`

작업공간
- `Not a test file: the extension {found} is not lowercase .hbt or .csv` · `테스트 파일이 아님: 확장자 {found}는 소문자 .hbt나 .csv가 아님`
- `Two command files declare {name}` · `명령 파일 두 개가 {name}를 선언함`
- `{path}: Invalid UTF-8 at byte {n}` · `{path}: {n}바이트에서 올바르지 않은 UTF-8`
- `{found} and {more} more` · `{found} 외 {more}건`
- `Nothing to undo` · `되돌릴 편집 없음`
- `Nothing to redo` · `다시 할 편집 없음`
- `No change to save` · `저장할 변경 없음`

원문 뷰
- `Completion: No candidates` · `완성: 후보 없음`
- `Checks: Unavailable ({reason})` · `검사: 쓸 수 없음({reason})`

단계 보기
- `No card chosen` · `고른 카드 없음`
- `Card: {words}` · `카드: {words}`
- `line {n}` · `{n}줄`
- `{count} lines` · `{count}개 줄`

탐색(영어만 바뀜)
- `Too many entries; only some are shown`

문제 패널
- `Based on saved content: {names}` · `저장된 내용 기준: {names}`

설정 창
- `English` · `영어`
- `Korean` · `한국어`

환영 쪽
- `Recent folders` · `최근 폴더`

DUT·벤치 설정 항목 보기
- `Unavailable (this file does not hold this value)` · `쓸 수 없음(이 파일이 가진 값이 아님)`
- `Unavailable (this row holds no value to change)` · `쓸 수 없음(고칠 값이 없는 행)`
- `Unavailable (registry not ready)` · `쓸 수 없음(레지스트리 준비 중)`

조립
- 명령 제목 21개(`hbstudio.md`의 FX-UI1b 절 4)
- `Choose a recent folder` · `최근 폴더 고르기`
- `No matching folders` · `일치하는 폴더 없음`
- `No recent folder` · `최근 폴더 없음`
- `No open agent session` · `열린 에이전트 세션 없음`
- `Closing agent session` · `에이전트 세션 닫는 중`
- `Unavailable (the text has a syntax or structure error)` · `쓸 수 없음(글에 문법이나 구조 오류가 있음)`
- `bench connected or run in progress` · `벤치 연결 또는 실행 중`
- `A bench is connected` · `벤치가 연결되어 있음`
- `Disconnected` · `연결 안 됨`
- `Not possible in the current bench state` · `현재 벤치 상태에서는 할 수 없음`
- `Settings — hbstudio` · `설정 — hbstudio`

새 상태 낱말은 없다.

## 의존성과 lock 변경

없음. `Cargo.toml`, `Cargo.lock`, 루트 `fixtures/`를 바꾸지 않았다. 수정 회차 1은 `docs/interfaces/hbs_view_bench.md` 하나만 바꿨다.

## 리드에게 요청

1. **기록 삭제와 걷기의 팔레트 명령**(FR-GAP-17의 몫). `hbs_view_results`가 범위 밖이고, 조립이 부를 공개 표면이 없다.
2. **`LayerReason::ProjectFile`의 원인**(FR-UXA-44의 남은 몫). 이 값은 원인을 싣지 않는다. 원인을 보이려면 공개 열거를 바꾸는 계약 변경이 필요하다.
3. **장치가 범위 밖에서 찾은 자리**(`LEFT_TO_OTHERS`). 그 파일을 고치는 꾸러미가 목록에서도 지워야 시험이 통과한다.
   - `hbs_assist/src/display.rs`: `self.korean`을 혼자 읽음, `error.to_string()`
   - `hbs_assist/src/peer.rs`: `e.to_string()`
   - `hbs_runs/src/load.rs`: `{error}` 두 곳
   - `hbs_runs/src/reviewed_input.rs`: `to_string()` 두 곳
   - `hbs_view_monitor/src/form/direct.rs`: `{e}` 두 곳
   - `hbs_view_monitor/src/form.rs`: `{e}`
   - `hbstudio/src/assembly_assist.rs`: `e.to_string()`
4. **FR-UXB-13의 뷰 몫**: 결과, 대화, 팩 상세, 근거 트리에서 무엇을 복사할지(FX-UI2b).
5. **FR-UXA-24 찾기 막대의 판정**(위 이의).
6. **병합한 트리에서 `surface::one_language`를 돌려 볼 것.** main `3efe2ca`는 base 뒤로 요청 3의 파일 넷을 바꿨다: `hbs_assist/src/display.rs`, `hbs_runs/src/load.rs`, `hbs_view_monitor/src/form.rs`, `hbstudio/src/assembly_assist.rs`.
   - 손으로 본 것(읽기만):
     - main의 그 파일들에 목록의 열한 자리가 모두 그대로 있다.
     - main이 base 뒤로 23개 화면 크레이트의 `src/`에 더한 줄에 셋째 규칙의 꼴이 없다. 찾은 꼴은 혼자 읽은 `.korean`, `{e}`·`{err}`·`{error}`, `e`·`err`·`error`의 `.to_string()`이다.
   - 이 회차는 main을 가져오지 않으므로 병합한 트리에서 시험을 돌려 보지는 않았다.

REPORT FX-UI1b e36e7a0641d91cc0bd436db380a0faa69f8adaa8 gate=PASS
