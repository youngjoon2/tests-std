# UIX 보고

- rev: 20 | package: UIX | status: done
- branch: pkg/UIX | commit: 82a541f18705ed173c94da54e8363be642b70226 | gate: PASS
- 범위 기준은 V 커밋 `3ebc42f49f23ed0c419aec8b32c3f38ae6230d09`이다.
- UIX-B 끝 커밋 `53f5d707d2f03873040d20d5d2afac3652d0137a`은 `ffeea78910e05f9eedd97de33f70c501de724231`에 병합했다.

## 변경 요약

- V에서 실제 앱을 격리한 fixture로 띄우는 개발용 장면 창과 촬영 명령을 만들었다. V 기준 그림은 16개 장면 × 네 조합, 최종 장면은 CSV 성공·거부와 DUT 폼을 더한 19개 × 네 조합이다. [기준 그림](../../../g1/target/uix/shots/baseline/index.html) · [최종 그림](../../../g1/target/uix/shots/index.html)
- K `ba45f753`, T `7b160d83`, D `11006761`, 설정 `edd72bf9`, 환영 `52587163` 순으로 키트, 일곱 메뉴, 패널과 상태 표시줄, 설정 12와 기본값, 시작 화면을 적용했다. 중간 병합 뒤 `ca5ca612`에서 DUT 선택과 세 장면의 대표 항목을 연결했다. `a3246b51`에서 조립 시험을 보강했고 `c4138313`에서 공통 문서를 갱신했다.
- UIX-B는 프로젝트·원문·CSV·슬롯·다이어그램과 실행·결과·벤치·모니터·DUT·팩·대화·검토·문제 화면을 공용 부품으로 구성했다. 추가 6에서 실제 키보드 선택과 포커스 복원, 모니터의 독립 열, 좁은 벤치 패널의 긴 상태 문구를 조립된 앱에서 검증했다. `5657f41b`에서 기본 창 너비 1280px의 시계 구간과 나이 열을 조정했다. 영어와 한국어의 800000000..840000000 ns 예제가 두 테마에서 각 열에 들어가는지 실제 글자 폭으로 검사한다.

- 최종 그림 검수에서 두 곳을 추가로 고쳤다. `7787aa0c`는 팩 목록·상세 양쪽에 전체 다이제스트를 읽을 수 있는 툴팁을 제공한다. `82a541f1`은 UC-8의 이력·상세를 같은 기록에 연결하고 원본 입력 네 개를 복원했다. 장면 창은 이력 UTC·실행 ID·폴더와 화면의 결과가 일치하고 실패한 원본 줄에 근거가 있을 때 찍는다.

## 수용 기준별 근거

### 1. UC-1~14와 UIX-B 화면

각 행의 마지막 네 칸은 해당 장면의 실제 PNG다. 명령·문제 패널은 UC-4, 대화와 검토는 UC-11에 함께 담겼다. 시험 이름은 저장소에서 검색할 수 있다.

| 화면 | 구현 | 견본과 다른 점·촬영 조건 | 창 없는 시험 | 영어 One Dark | 영어 One Light | 한국어 One Dark | 한국어 One Light |
|---|---|---|---|---|---|---|---|
| UC-1 환영 | 제품 이름·소개, 시작 작업 네 행, 최근 폴더의 이름·경로를 그린다. | 장비 없이 시작하는 기본 화면이다. 경로가 긴 최근 폴더는 행의 툴팁에서 전체 경로를 읽는다. | `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | [uc01-welcome-en-dark.png](../../../g1/target/uix/shots/uc01-welcome-en-dark.png) | [uc01-welcome-en-light.png](../../../g1/target/uix/shots/uc01-welcome-en-light.png) | [uc01-welcome-ko-dark.png](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | [uc01-welcome-ko-light.png](../../../g1/target/uix/shots/uc01-welcome-ko-light.png) |
| UC-2 메뉴 | hb 옆 일곱 메뉴, 등록된 키와 거부 이유, 최근 폴더와 기록 내보내기 하위 메뉴, 앱 안의 키 목록과 정보를 연결했다. | 사진은 파일 메뉴를 연 상태다. 다른 메뉴의 분류, 항목 연결, 키와 언어별 거부 이유는 시험에서 검증한다. | `menu_groups_and_their_rows_match_the_confirmed_design`<br>`edit_and_file_reuse_their_commands_and_run_offers_export_choices`<br>`the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window`<br>`the_seven_menus_fit_and_help_opens_in_the_current_window` | [uc02-menu-en-dark.png](../../../g1/target/uix/shots/uc02-menu-en-dark.png) | [uc02-menu-en-light.png](../../../g1/target/uix/shots/uc02-menu-en-light.png) | [uc02-menu-ko-dark.png](../../../g1/target/uix/shots/uc02-menu-ko-dark.png) | [uc02-menu-ko-light.png](../../../g1/target/uix/shots/uc02-menu-ko-light.png) |
| UC-3 프로젝트 | 테스트 스크립트·명령·DUT 프로필을 인덱스에서 만들고 폴더 전환·태그 필터를 유지했다. 선택한 프로필을 펼치면 역할·타입·모델을 본다. | 저장된 선언과 프로젝트 상대 경로를 사용한다. 장면에서 tests/boot.hbt를 펼쳤고 이전에 고른 DUT와 선택기에서 변경한 DUT도 시험한다. | `scripts_commands_and_profiles_come_from_the_index`<br>`selected_profile_expands_declared_role_types_and_simulation`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker`<br>`enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | [uc03-project-en-dark.png](../../../g1/target/uix/shots/uc03-project-en-dark.png) | [uc03-project-en-light.png](../../../g1/target/uix/shots/uc03-project-en-light.png) | [uc03-project-ko-dark.png](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | [uc03-project-ko-light.png](../../../g1/target/uix/shots/uc03-project-ko-light.png) |
| UC-4 원문·명령·문제 | 파일 탭과 보기 띠 아래에 원문을 열고 고른 줄의 명령 도움말과 진단 패널을 함께 둔다. 상태 표시줄은 실제 캐럿의 줄·열과 진단 수를 읽는다. | boot.hbt의 expect uart.line 위치를 원문에서 선택한다. 키워드·선언한 명령의 도움말과 인자 폼은 해당 줄에 따라 달라진다. | `studio_tab_titles_are_painted_in_full_at_the_default_ui_size`<br>`the_status_bar_tracks_line_and_unicode_column_of_the_source_caret`<br>`command_source_precedes_the_localized_help_at_ui14`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | [uc04-source-en-dark.png](../../../g1/target/uix/shots/uc04-source-en-dark.png) | [uc04-source-en-light.png](../../../g1/target/uix/shots/uc04-source-en-light.png) | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | [uc04-source-ko-light.png](../../../g1/target/uix/shots/uc04-source-ko-light.png) |
| UC-4 CSV 성공 | TC#, Sequence, Command, Params, WindowTime, Description과 대응 .hbt 줄을 그리고 슬롯 변화에 따라 띠를 바꾼다. 행 상세에는 레코드와 원문이 있다. | 공식 fixture의 action-event.hbt·pulse 타입과 장면용 Send/Receive 대응표로 네 데이터 행을 만든다. | `decoded_fields_slot_bands_and_details_follow_the_source`<br>`csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | [uc04-csv-table-en-dark.png](../../../g1/target/uix/shots/uc04-csv-table-en-dark.png) | [uc04-csv-table-en-light.png](../../../g1/target/uix/shots/uc04-csv-table-en-light.png) | [uc04-csv-table-ko-dark.png](../../../g1/target/uix/shots/uc04-csv-table-ko-dark.png) | [uc04-csv-table-ko-light.png](../../../g1/target/uix/shots/uc04-csv-table-ko-light.png) |
| UC-4 CSV 거부 | 줄·이유·세부·원문을 표로 보이고 거부 행을 실행하면 해당 원문 줄을 연다. | boot.hbt를 현재 팩으로 변환해 실제 거부를 받는다. 옮길 수 없는 행을 지우거나 성공 결과에 섞지 않는다. | `refusal_keeps_the_source_and_uses_the_translated_detail`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`<br>`view_source_leads_back_from_the_csv_view` | [uc04-csv-refused-en-dark.png](../../../g1/target/uix/shots/uc04-csv-refused-en-dark.png) | [uc04-csv-refused-en-light.png](../../../g1/target/uix/shots/uc04-csv-refused-en-light.png) | [uc04-csv-refused-ko-dark.png](../../../g1/target/uix/shots/uc04-csv-refused-ko-dark.png) | [uc04-csv-refused-ko-light.png](../../../g1/target/uix/shots/uc04-csv-refused-ko-light.png) |
| UC-5 슬롯 | 가상 슬롯 카드의 원문 줄·종류별 수, 역할별 Timeline, 선택 카드의 Rows, 선택 행의 Details 및 줄로 가기. | boot.hbt의 24줄 within 3 s를 골랐다. 시간 창이 없는 경우에는 사건 순서를 보여 준다. | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis` | [uc05-steps-en-dark.png](../../../g1/target/uix/shots/uc05-steps-en-dark.png) | [uc05-steps-en-light.png](../../../g1/target/uix/shots/uc05-steps-en-light.png) | [uc05-steps-ko-dark.png](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) | [uc05-steps-ko-light.png](../../../g1/target/uix/shots/uc05-steps-ko-light.png) |
| UC-5 다이어그램 | 사슬과 계획 표지의 행·접기·스크롤을 공유하고 선택한 줄의 기준·지연·길이를 나타낸다. | 같은 24줄을 골랐다. 상대 시계, 모르는 지령–응답 구간, 조건 대기 상한을 구분하며 실행 중 측정을 겹치지 않는다. | `a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule`<br>`conditional_wait_draws_its_timeout_without_a_known_completion`<br>`the_diagram_timeline_is_drawn_in_the_window_language` | [uc05-diagram-en-dark.png](../../../g1/target/uix/shots/uc05-diagram-en-dark.png) | [uc05-diagram-en-light.png](../../../g1/target/uix/shots/uc05-diagram-en-light.png) | [uc05-diagram-ko-dark.png](../../../g1/target/uix/shots/uc05-diagram-ko-dark.png) | [uc05-diagram-ko-light.png](../../../g1/target/uix/shots/uc05-diagram-ko-light.png) |
| UC-6 실행 설정 | 테스트, 실행 대상과 프로필, 옵션을 구분하고 체크·대상 선택·고정 확인 단추·쓸 수 없는 이유를 연결했다. | 실제 파일·프로필 목록의 높이에 따라 아래 옵션은 스크롤해 본다. 시뮬레이션 또는 벤치 시작 메뉴로 열어도 사용자가 확인한다. | `four_scope_choices_follow_the_current_outline_and_stay_in_one_file`<br>`run_settings_keeps_choices_and_footer_legible_at_ui14`<br>`while_a_bench_is_connected_the_image_window_opens_after_the_warning` | [uc06-run-settings-en-dark.png](../../../g1/target/uix/shots/uc06-run-settings-en-dark.png) | [uc06-run-settings-en-light.png](../../../g1/target/uix/shots/uc06-run-settings-en-light.png) | [uc06-run-settings-ko-dark.png](../../../g1/target/uix/shots/uc06-run-settings-ko-dark.png) | [uc06-run-settings-ko-light.png](../../../g1/target/uix/shots/uc06-run-settings-ko-light.png) |
| UC-7 실행·디버그 | 실행 위치·검사 값·중단점을 구역별로 그린다. 정지·계속·단계·중단점 명령은 기존 실행 위치를 따른다. | 저장된 예제 원문에 대응하는 시뮬레이션 정지를 공급했다. 벤치에서 실제로 멈췄다는 증거가 아니다. | `the_list_shows_every_open_documents_breakpoints_with_place_text_and_state`<br>`paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress`<br>`halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | [uc07-debug-en-dark.png](../../../g1/target/uix/shots/uc07-debug-en-dark.png) | [uc07-debug-en-light.png](../../../g1/target/uix/shots/uc07-debug-en-light.png) | [uc07-debug-ko-dark.png](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | [uc07-debug-ko-light.png](../../../g1/target/uix/shots/uc07-debug-ko-light.png) |
| UC-8 결과 | 실행 기록과 고른 결과를 나란히 그리고 JUnit XML, CSV, 줄 단위 CSV 내보내기를 같은 메뉴에 모았다. | 손으로 만든 시뮬레이션 기록에 장면용 UTC와 ID를 지정했다. 이력과 상세가 같은 실행을 보여 주고, 기록 원본 네 개의 SHA-256이 선언과 일치한다. | `the_selected_record_is_exported_as_the_line_csv_of_hbs_export`<br>`the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export` | [uc08-results-en-dark.png](../../../g1/target/uix/shots/uc08-results-en-dark.png) | [uc08-results-en-light.png](../../../g1/target/uix/shots/uc08-results-en-light.png) | [uc08-results-ko-dark.png](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | [uc08-results-ko-light.png](../../../g1/target/uix/shots/uc08-results-ko-light.png) |
| UC-9 벤치 | 구성·연결·무장·장비를 나누고 안전 단추와 이유를 독립적으로 그린다. 긴 기록부 칩은 아이콘 옆에서 감긴다. | 연결 전의 장면이다. 기록부·안전 제어는 실제 저장소 읽기와 모델 판단을 따른다. 영어 장면에서 기록부의 마지막 조회 문구가 두 줄에 들어간다. 한국어 장면은 같은 상태가 한 줄이며 긴 문구는 좁은 폭의 배치 시험에서도 확인한다. | `make_safe_and_its_reason_remain_separate_at_ui14`<br>`the_panel_state_lines_have_the_icon_of_their_state`<br>`status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel` | [uc09-bench-en-dark.png](../../../g1/target/uix/shots/uc09-bench-en-dark.png) | [uc09-bench-en-light.png](../../../g1/target/uix/shots/uc09-bench-en-light.png) | [uc09-bench-ko-dark.png](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | [uc09-bench-ko-light.png](../../../g1/target/uix/shots/uc09-bench-ko-light.png) |
| UC-9 벤치 설정 | 다섯 단계와 현재 입력, 진행 조건 및 이유를 표시한다. | 첫 단계의 장면이다. 실제 포트·주소, 연결·무장 또는 신원 확인을 꾸며 넣지 않았다. | `setup_step_labels_fit_at_ui14`<br>`an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes`<br>`a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn` | [uc09-setup-en-dark.png](../../../g1/target/uix/shots/uc09-setup-en-dark.png) | [uc09-setup-en-light.png](../../../g1/target/uix/shots/uc09-setup-en-light.png) | [uc09-setup-ko-dark.png](../../../g1/target/uix/shots/uc09-setup-ko-dark.png) | [uc09-setup-ko-light.png](../../../g1/target/uix/shots/uc09-setup-ko-light.png) |
| UC-9 DUT 폼 | 선택한 DUT 프로필의 문서 동작·설정 항목을 나누어 읽기 전용과 로컬 편집을 구분한다. | 격리 예제의 duts/ecu_a.dut.toml을 설정 항목 하위 보기로 연다. 편집 가능성과 거부 사유는 해당 항목에서 결정한다. | `dut_form_headers_and_commands_fit_in_both_languages`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | [uc09-dut-form-en-dark.png](../../../g1/target/uix/shots/uc09-dut-form-en-dark.png) | [uc09-dut-form-en-light.png](../../../g1/target/uix/shots/uc09-dut-form-en-light.png) | [uc09-dut-form-ko-dark.png](../../../g1/target/uix/shots/uc09-dut-form-ko-dark.png) | [uc09-dut-form-ko-light.png](../../../g1/target/uix/shots/uc09-dut-form-ko-light.png) |
| UC-10 모니터 | 읽기·값·출처·원천·시계와 구간·나이·띠를 독립 열에 둔다. 고른 값의 상세에 검증 수준과 보관 제한을 보인다. | 저장된 테스트 줄과 대응하는 모의 시뮬레이션 관측이다. 실제 벤치 접속이나 수동 장비 조작을 하지 않았다. 모르는 원문과 목록 안의 구분자는 그 필드에 남긴다. | `measurement_headers_align_with_cells_and_details_show_full_evidence`<br>`separators_in_evidence_stay_in_their_own_localized_part`<br>`a_rows_words_are_the_run_panels_words_with_its_own_capabilitys_level` | [uc10-monitor-en-dark.png](../../../g1/target/uix/shots/uc10-monitor-en-dark.png) | [uc10-monitor-en-light.png](../../../g1/target/uix/shots/uc10-monitor-en-light.png) | [uc10-monitor-ko-dark.png](../../../g1/target/uix/shots/uc10-monitor-ko-dark.png) | [uc10-monitor-ko-light.png](../../../g1/target/uix/shots/uc10-monitor-ko-light.png) |
| UC-11 대화·검토 | 오른쪽 대화의 이력·입력·권한과 가운데 검토의 변경 목록·선택한 원본/제안·분석 상태를 함께 그린다. | 권한 대기와 차이는 모의 대화가 공급한다. 실제 AI 프로세스나 서비스는 이용하지 않았다. 선택 전의 원본 파일과 개별 확인·거부는 시험한다. | `korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit`<br>`risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk`<br>`the_right_dock_switches_to_conversation_beside_the_center_review`<br>`review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged` | [uc11-review-en-dark.png](../../../g1/target/uix/shots/uc11-review-en-dark.png) | [uc11-review-en-light.png](../../../g1/target/uix/shots/uc11-review-en-light.png) | [uc11-review-ko-dark.png](../../../g1/target/uix/shots/uc11-review-ko-dark.png) | [uc11-review-ko-light.png](../../../g1/target/uix/shots/uc11-review-ko-light.png) |
| UC-12 팩 관리자 | 왼쪽 팩 목록과 오른쪽 선택 상세를 각각 스크롤하고 설치·허용·거두기와 사유를 표시한다. | 제품 팩 std 0.7.1을 골랐다. 긴 목록 문구는 말줄임표로 표시한다. 목록과 상세의 전체 문구는 툴팁과 Ctrl+C로 확인한다. | `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`<br>`pack_list_details_and_action_labels_fit_at_ui14`<br>`narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest` | [uc12-packs-en-dark.png](../../../g1/target/uix/shots/uc12-packs-en-dark.png) | [uc12-packs-en-light.png](../../../g1/target/uix/shots/uc12-packs-en-light.png) | [uc12-packs-ko-dark.png](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | [uc12-packs-ko-light.png](../../../g1/target/uix/shots/uc12-packs-ko-light.png) |
| UC-13 설정 | 설정 창의 언어·테마·입체감·글자 크기·에이전트 항목과 모르는 값·파일 오류를 유지한다. 테마와 입체감은 나뉜 고르기다. | 언어와 테마 조합을 지정해 실제 설정 창을 별도로 촬영한다. 파일 키 변경·기본 복원·잘못된 원문과 두 창의 반영은 시험에서 확인한다. | `depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines`<br>`button_depth_reaches_both_windows_and_invalid_raw_is_preserved`<br>`the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default` | [uc13-settings-en-dark.png](../../../g1/target/uix/shots/uc13-settings-en-dark.png) | [uc13-settings-en-light.png](../../../g1/target/uix/shots/uc13-settings-en-light.png) | [uc13-settings-ko-dark.png](../../../g1/target/uix/shots/uc13-settings-ko-dark.png) | [uc13-settings-ko-light.png](../../../g1/target/uix/shots/uc13-settings-ko-light.png) |
| UC-14 명령 팔레트 | 등록 명령의 검색과 키·꺼진 이유를 키트 목록으로 그린다. 팔레트와 메뉴가 같은 실행·가용성 경로를 사용한다. | 영어 Run, 한국어 실행으로 검색했다. 보이는 명령과 이유는 활성 문서·벤치 상태를 따른다. | `the_part2_commands_and_part1_are_every_registered_command`<br>`the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`<br>`ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back` | [uc14-palette-en-dark.png](../../../g1/target/uix/shots/uc14-palette-en-dark.png) | [uc14-palette-en-light.png](../../../g1/target/uix/shots/uc14-palette-en-light.png) | [uc14-palette-ko-dark.png](../../../g1/target/uix/shots/uc14-palette-ko-dark.png) | [uc14-palette-ko-light.png](../../../g1/target/uix/shots/uc14-palette-ko-light.png) |

### 2·3·5. 공통 모양, 상호작용, 잘림과 검증

- UI 기본 14px 기준에서 텍스트·주·아이콘·나뉜 선택 단추를 구분한다. 평평·베벨·은은한 그림자·그라데이션은 동일한 상태 규칙과 테마 토큰을 공유한다. 포인터·누름·선택·꺼짐, 메뉴와 팝업의 테마별 면과 그림자를 확인한다. 모서리는 ADR 0046·0050에 따른다.
- 주 창은 파일 이름·닫기·저장 표시에 필요한 너비를 실제 글자 폭으로 정한다. 목록과 트리의 긴 값은 줄임과 전체 내용 툴팁을 함께 제공한다. 긴 상태 칩은 원문을 보존해 여러 줄로 표시한다. 두 언어의 제목·메뉴·설정·환영·패널·CSV 열은 헤드리스 배치 시험과 아래 사진으로 대조한다.
- 기존 문서 저장·닫기, 기본 키, 팔레트의 가용성·거부 원인, 저장된 옛 대화 배치와 영역 포커스를 확인한다. 안전 단추와 Ctrl+Shift+F12는 기존 연결·기록부·운영체제 경로 창 규칙을 따른다. 연결·무장·계획·측정·기록의 의미와 검증 수준은 각각의 모델에서 읽는다.
- UIX-B 최종 보고의 여섯 실패는 언어별 다이어그램의 선택 행, 파일 행 활성화·폴더 선택·프로젝트 스캔의 세 조립 시험, 화면 언어 검사, CSV 가져오기·내보내기였다. 프로젝트 시험은 기본 Tests 세 구역과 상대 경로, 실제 키보드 활성화를 검사한다. 다이어그램은 선택한 행의 시간 설명, CSV는 행·셀과 실제 원문/변환 바이트를 검사한다. 글꼴 설치 오류는 원래 진단과 두 언어의 안내를 유지한다. [UIX-B 끝 보고](../UIX-B/report.md)

### 새 시험과 바뀐 시험이 잡는 변이

`3ebc42f4` 직전부터 장면의 시뮬레이션과 권한 시나리오를 검증했다. 문서 바이트·키보드·포커스·안전 조건을 확인하던 시험은 바뀐 화면 경로와 실제 컨트롤을 사용한다. 아래 표는 코드나 기대를 조정한 시험, V와 추가 통합에서 다시 확인한 시험을 파일별로 묶었다.

| 시험 파일 | 시험 | 잡는 변이 |
|---|---|---|
| `crates/hbs_shell/src/shell_tests.rs` | `region_keys_recover_hidden_focus_and_reveal_status_items` | 숨긴 영역에 포커스가 남아 다음 영역 키나 상태 항목에 도달하지 못한다. |
| 〃 | `restored_closed_center_starts_with_visible_focus` | 닫힌 가운데 영역을 복원한 뒤 보이지 않는 자식에 포커스가 간다. |
| 〃 | `separators_drag_preferences_and_reopen_without_losing_them` | 영역을 다시 열 때 드래그로 정한 폭이나 높이가 초기화된다. |
| 〃 | `tab_goes_through_the_status_bar_in_its_drawn_order` | Tab이 화면 순서와 달리 DUT 선택을 건너뛰거나 뒤쪽 패널 아이콘으로 가지 않는다. |
| 〃 | `tabs_registration_notifications_and_state_roundtrip` | 패널·문서 선택이나 저장된 배치가 왕복하면서 달라진다. |
| 〃 | `the_connected_safety_button_stays_before_the_scrolling_status_items` | 좁은 창에서 안전 단추가 상태 표시줄의 스크롤과 함께 화면 밖으로 밀린다. |
| 〃 | `the_frame_records_the_theme_the_render_drew_with` | 렌더한 프레임과 모델이 정한 테마가 다르다. |
| 〃 | `the_safety_button_offered_without_a_connection_is_drawn_and_asks` | 통전 기록이 있는데 미연결 상태라는 이유로 안전 단추가 사라지거나 다른 동작을 요청한다. |
| `crates/hbs_shell/tests/dialog/mod.rs` | `a_press_outside_the_dialog_does_nothing_and_reaches_nothing_beneath` | 대화상자 바깥 클릭이 그 아래의 도구나 탭을 작동시킨다. |
| `crates/hbs_shell/tests/panels/mod.rs` | `a_panel_of_a_closed_region_opens_it_becomes_active_and_takes_focus` | 접힌 영역의 패널 열기가 영역만 열고 요청한 패널이나 포커스를 선택하지 않는다. |
| 〃 | `each_status_icon_selects_its_panel_and_repeating_it_closes_the_region` | 상태 아이콘을 다시 눌러도 해당 영역이 접히지 않는다. |
| 〃 | `replacing_the_focused_panel_releases_its_hidden_focus` | 패널을 전환해도 화면에서 사라진 패널이 키를 받는다. |
| `crates/hbs_shell/tests/tabs/mod.rs` | `the_paging_control_keeps_focus_when_it_activates_a_document_tab` | 탭 페이지를 넘겼을 때 포커스가 넘김 단추를 떠난다. |
| `crates/hbs_station/tests/monitor/words.rs` | `a_values_words_are_its_value_origin_and_source_with_the_level_of_its_capability` | 관측에 다른 능력의 검증 수준이나 다른 출처·원천을 붙인다. |
| 〃 | `separators_in_evidence_stay_in_their_own_localized_part` | 값이나 미지 원문 안에 들어 있는 구분자를 열 경계로 쓴다. |
| `crates/hbs_ui/src/button.rs` | `status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel` | 긴 영문·한글·공백 없는 값을 자르거나 아이콘을 줄이고 짧은 칩의 높이를 바꾼다. |
| `crates/hbs_ui/src/combobox_tests.rs` | `pages_move_a_visible_page_and_skip_a_disabled_destination` | 페이지 이동이 보이는 행 수를 무시하거나 꺼진 항목에 멈춘다. |
| 〃 | `painted_rows_include_detail_reason_and_non_color_match_decoration` | 필터 결과 행에서 이유나 일치 표시를 지우거나 색으로만 구별한다. |
| `crates/hbs_ui/src/fonts.rs` | `font_failure_keeps_the_native_diagnostic_in_both_languages` | 글꼴 설치 실패 때 원래 진단을 버리거나 한국어 창에 영어 안내만 보인다. |
| 〃 | `ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family` | 영어 또는 한국어의 실제 글리프를 묶은 UI·편집기 글꼴 외의 글꼴로 그린다. |
| `crates/hbs_ui/src/icons.rs` | `all_lucide_bytes_match_the_pinned_upstream_release` | 핀으로 고정한 SVG 자산을 다른 바이트로 교체한다. |
| `crates/hbs_ui/src/menu.rs` | `menu_dismissal_restores_focus_and_paints_above_a_later_sibling` | 메뉴가 이웃 패널 뒤에 그려지거나 닫을 때 포커스를 돌려주지 않는다. |
| 〃 | `popup_resize_keeps_its_last_row_wholly_inside_a_small_window` | 창 높이가 작아졌을 때 메뉴의 마지막 행 일부가 창 밖으로 잘린다. |
| `crates/hbs_ui/src/metrics.rs` | `rem_dimensions_scale_at_bounds_and_default_but_lines_do_not` | UI 크기를 바꿔도 단추·행이 같은 크기로 남거나 1픽셀 선 두께까지 늘어난다. |
| `crates/hbs_ui/src/surface.rs` | `chosen_segment_and_popup_follow_all_four_depths_in_both_themes` | 입체감이나 테마 변경이 선택한 칸·떠 있는 면에 반영되지 않는다. |
| `crates/hbs_ui/src/tabs.rs` | `studio_tab_titles_are_painted_in_full_at_the_default_ui_size` | 닫기와 저장 표시 공간이 남아야 하는 파일 탭의 이름을 여유 폭에서도 줄인다. |
| `crates/hbs_ui/src/theme.rs` | `explicit_modes_ignore_os_and_system_tracks_all_appearances` | 명시적 다크·라이트가 OS 변경에 따라 바뀌거나 시스템 모드가 변화를 무시한다. |
| `crates/hbs_ui/tests/tree/mod.rs` | `a_frame_of_fifty_thousand_rows_asks_and_builds_only_the_rows_of_the_viewport` | 5만 행 트리에서 보이지 않는 행까지 모두 요청한다. |
| 〃 | `each_faulty_row_is_drawn_in_its_place_with_its_fault` | 읽기 실패나 구조가 잘못된 행을 그 자리에서 조용히 생략한다. |
| 〃 | `the_frame_records_depth_expansion_selection_and_no_fault` | 트리 그리기에서 들여쓰기·선택·펼침 중 하나를 잃는다. |
| 〃 | `the_rows_follow_the_font` | 글꼴 크기가 바뀌어도 트리의 행 높이가 이전 값에 머문다. |
| `crates/hbs_view_bench/tests/panel/mod.rs` | `make_safe_and_its_reason_remain_separate_at_ui14` | 좁은 벤치 패널에서 안전 단추와 쓸 수 없는 이유가 겹치거나 잘린다. |
| 〃 | `the_bench_page_asks_for_the_panels_actions_and_shows_identities_and_discovery` | 벤치 문서의 단추가 기존 벤치 요청 경로 또는 실제 신원·탐색 결과를 잃는다. |
| 〃 | `the_panel_state_lines_have_the_icon_of_their_state` | 좁은 실제 벤치 패널에서 기록부 아이콘이 틀리거나 긴 기록부 문구가 한 줄로 잘린다. |
| `crates/hbs_view_bench/tests/setup/mod.rs` | `an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes` | 기존 벤치가 있을 때 마법사가 두 파일 중 하나를 써 버린다. |
| 〃 | `setup_step_labels_fit_at_ui14` | 영어·한국어 마법사 단계 이름을 실제 글자보다 좁게 배치한다. |
| `crates/hbs_view_command/tests/form/values.rs` | `command_source_precedes_the_localized_help_at_ui14` | 다른 문서 판의 코드를 보이거나 원문 구역을 명령 도움말 뒤에 놓는다. |
| `crates/hbs_view_conversation/src/tests.rs` | `korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit` | 대화 이력과 입력 경계를 없애거나 한글 조합 확정용 Enter를 송신으로 처리한다. |
| `crates/hbs_view_diagram/tests/diagram/fx_lane.rs` | `a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule` | 서로 다른 계획 길이를 같은 길이로 그리거나 사슬과 시간 표지의 행을 어긋나게 한다. |
| 〃 | `conditional_wait_draws_its_timeout_without_a_known_completion` | 조건 대기의 한계를 확정된 완료 시각으로 그린다. |
| 〃 | `every_known_length_of_a_document_stands_on_its_one_axis` | 같은 문서의 알려진 길이를 표지마다 다른 축으로 그린다. |
| `crates/hbs_view_dut/tests/fields/layout.rs` | `dut_form_headers_and_commands_fit_in_both_languages` | 언어에 따라 DUT 폼 제목과 실제 편집 단추가 겹치거나 잘린다. |
| `crates/hbs_view_explorer/tests/explorer/rows.rs` | `a_name_that_is_not_unicode_is_read_with_the_replacement_character` | 유니코드로 읽을 수 없는 이름 때문에 해당 파일 행이 사라진다. |
| 〃 | `both_mode_buttons_fit_at_ui14` | 프로젝트 패널의 테스트·폴더 선택 글이 한 언어에서 잘린다. |
| 〃 | `bound_profile_follows_the_current_choice_and_later_changes` | 시작 전에 선택한 DUT를 놓치거나 변경·해제 뒤에도 이전 표시가 남는다. |
| 〃 | `scripts_commands_and_profiles_come_from_the_index` | 그룹만 선언한 파일을 테스트에 넣거나 그룹을 선언한 파일을 잃는다. |
| 〃 | `selected_profile_expands_declared_role_types_and_simulation` | DUT 역할·타입·모델을 파일 이름에서 추측하거나 실제 선언을 가린다. |
| `crates/hbs_view_explorer/tests/explorer/states.rs` | `a_new_explorer_shows_a_project_that_is_already_ready` | 색인이 이미 준비된 뒤 만든 탐색기에 파일이 나타나지 않는다. |
| `crates/hbs_view_monitor/src/series.rs` | `a_rows_words_are_the_run_panels_words_with_its_own_capabilitys_level` | 모니터와 실행 패널이 같은 능력·증거에 서로 다른 값을 표시한다. |
| `crates/hbs_view_monitor/tests/session/mod.rs` | `a_closed_bench_connections_head_says_it_is_disconnected` | 벤치 연결을 닫았는데 모니터 머리가 연결된 상태를 계속 표시한다. |
| 〃 | `measurement_headers_align_with_cells_and_details_show_full_evidence` | 측정 열과 머리가 어긋나거나 선택 행 상세에서 수집 구간·검증 근거가 빠진다. |
| `crates/hbs_view_packs/src/manager/tests.rs` | `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon` | 다른 팩을 골라도 첫 팩의 상세나 상태 아이콘이 남는다. |
| 〃 | `pack_list_details_and_action_labels_fit_at_ui14` | 영어·한국어에서 팩 목록·상세가 겹치거나 조작 이름이 잘린다. |
| `crates/hbs_view_problems/tests/problems/mod.rs` | `scope_choices_and_check_project_stay_separate_at_ui14` | 진단 범위를 바꾸는 컨트롤과 프로젝트 검사 단추가 겹친다. |
| 〃 | `ten_thousand_findings_preserve_every_result_and_construct_only_visible_rows` | 만 개 진단의 일부를 버리거나 보이지 않는 만 개 행을 모두 그린다. |
| `crates/hbs_view_results/tests/results/fx_meas2.rs` | `the_selected_record_is_exported_as_the_line_csv_of_hbs_export` | 줄 단위 CSV 내보내기가 다른 형식이나 다른 실행 기록을 쓴다. |
| `crates/hbs_view_review/src/tests.rs` | `risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk` | 개별 확인이 필요한 위험 변경을 일괄 수락하거나 거부한 줄을 다시 일괄 처리한다. |
| `crates/hbs_view_run/tests/run/fx_brk.rs` | `the_list_shows_every_open_documents_breakpoints_with_place_text_and_state` | 열려 있는 다른 문서의 중단점이나 줄·상태가 목록에서 빠진다. |
| `crates/hbs_view_run/tests/run/mod.rs` | `a_missing_document_explains_the_unavailable_scope_and_its_confirm_action` | 테스트 문서가 없는데 실행 설정이 확인을 허용하거나 사유를 비운다. |
| 〃 | `four_scope_choices_follow_the_current_outline_and_stay_in_one_file` | 파일·단일 테스트·태그·커서 범위 중 하나가 잘못된 문서의 분석을 쓴다. |
| 〃 | `paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress` | 일시 정지 위치에 이전 진행 사건의 프레임·시계를 표시한다. |
| 〃 | `run_settings_keeps_choices_and_footer_legible_at_ui14` | 실행 설정의 확인 단추와 선택 목록이 겹치거나 선택 목록이 높이 0이 된다. |
| `crates/hbs_view_settings/src/view.rs` | `each_language_candidate_has_its_name` | 언어 선택지의 언어 이름이 빠져 코드만 보인다. |
| `crates/hbs_view_settings/tests/settings/approval.rs` | `setting_11_is_the_last_agent_item_with_its_state_and_lines` | 승인 없이 진행 설정의 위치나 켜짐·꺼짐 상태가 뒤바뀐다. |
| 〃 | `the_appearance_check_gives_the_reason_the_field_gives` | 설정 값 검사의 거부 이유가 실제 입력 칸의 이유와 달라진다. |
| `crates/hbs_view_settings/tests/settings/files.rs` | `a_missing_file_shows_every_setting_empty` | 설정 파일이 없을 때 저장된 값이 있는 것처럼 항목을 채운다. |
| 〃 | `before_the_first_read_nothing_is_shown_and_every_control_is_off` | 첫 설정 읽기 전인데 컨트롤이 켜지거나 임의 값이 나타난다. |
| 〃 | `each_fixture_text_is_drawn_after_its_read` | 설정 읽기가 끝났는데 화면이 해당 fixture의 값과 원문을 그리지 않는다. |
| `crates/hbs_view_settings/tests/settings/keys.rs` | `ctrl_f_searches_and_escape_and_ctrl_w_ask_to_close` | 검색 포커스나 창을 닫는 키가 목록 제어에 잘못 전달된다. |
| 〃 | `escape_with_the_language_list_open_closes_only_the_list` | 언어 목록이 열려 있는데 Escape가 설정 창까지 닫는다. |
| `crates/hbs_view_settings/tests/settings/kit.rs` | `a_failed_paint_of_each_kind_of_field_is_a_notice_with_the_fields_name` | 입력 그리기 실패를 알림에서 숨기거나 어느 칸에서 실패했는지 잃는다. |
| 〃 | `a_refused_paste_in_each_kind_of_field_is_a_notice_with_the_fields_name` | 거절한 붙여넣기에 해당 입력 칸 이름·원인을 알리지 않는다. |
| `crates/hbs_view_settings/tests/settings/search.rs` | `a_hangul_composition_does_not_filter_until_it_is_committed` | 한글을 조합 중인데 설정 찾기의 결과를 확정한 검색어처럼 바꾼다. |
| 〃 | `the_search_shows_the_items_whose_name_or_description_match` | 설정 검색이 두 언어의 이름·설명 중 일부를 누락한다. |
| `crates/hbs_view_settings/tests/settings/writes.rs` | `a_key_written_as_a_table_is_not_stored_and_says_why` | 표로 저장된 잘못된 스칼라 설정을 정상 값으로 받아들인다. |
| 〃 | `a_refused_value_stays_in_the_field_with_its_reason_and_nothing_is_written` | 칸이 거부한 값을 그대로 저장하거나 원인 표시를 지운다. |
| 〃 | `depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines` | 입체감 네 값 중 하나를 다른 철자로 쓰거나 초기화하며 다른 키·줄끝을 바꾼다. |
| 〃 | `every_write_case_through_its_control_gives_the_bytes_of_the_case` | 설정 컨트롤에서 편집한 뒤 영향 없는 파일 바이트까지 달라진다. |
| 〃 | `language_picker_changes_only_its_root_key_and_default_keeps_invalid_raw_text` | 언어 기본값으로 복원하는 동안 다른 루트 키나 잘못된 원문까지 바꾼다. |
| 〃 | `the_window_appearance_is_not_changed_by_the_view` | 설정 뷰가 모델을 통하지 않고 자체적으로 창 모양을 변경한다. |
| `crates/hbs_view_settings/tests/surface/items.rs` | `every_note_says_what_quality_rules_2_says_when_the_setting_is_empty` | 값이 비었을 때의 화면 안내가 품질 규칙의 기본과 달라진다. |
| 〃 | `every_setting_has_one_item_with_the_control_of_its_kind` | 같은 설정에 두 컨트롤이 생기거나 설정에 맞지 않는 컨트롤로 바뀐다. |
| 〃 | `the_ai_setting_contract_exposes_only_its_four_appearance_settings` | 새 사람용 입체감 설정이 기존 AI 변경 범위 네 개 안으로 들어간다. |
| 〃 | `the_toggle_of_setting_11_has_the_words_of_ux_11` | AI 승인 설정의 안내·경고 글이 고정 UX 어휘와 달라진다. |
| `crates/hbs_view_source/src/csv_grid.rs` | `decoded_fields_slot_bands_and_details_follow_the_source` | 인용된 쉼표를 새 필드로 나누거나 띠·근거 소스 줄을 한 행씩 어긋나게 한다. |
| 〃 | `refusal_keeps_the_source_and_uses_the_translated_detail` | 거부 표에서 원문이나 번역된 세부 사유가 빠진다. |
| `crates/hbs_view_source/tests/part2/csv_grid.rs` | `csv_headers_fit_at_ui14_and_details_follow_the_painted_selection` | CSV 머리의 끝이 잘리거나 행을 바꿔도 상세가 첫 행에 머문다. |
| `crates/hbs_view_steps/tests/steps/fx_lane.rs` | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis` | 선택한 슬롯의 창을 다른 축에 놓거나 슬롯·타임라인·행·상세의 연결을 잃는다. |
| `crates/hbs_view_welcome/src/lib.rs` | `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | 시작 동작이 한국어에서 잘리거나 최근 폴더 이름과 경로가 겹친다. |
| `crates/hbs_workspace/tests/surface/contract27/settings.rs` | `a_new_settings_service_has_read_nothing` | 읽기 전 상태에서 기본값을 저장된 값으로 분류한다. |
| 〃 | `setting_keys_are_the_eleven_settings_in_row_order` | 현재 설정 키 열한 개의 번호·순서를 바꾸거나 하나를 누락한다. |
| 〃 | `setting_keys_are_the_rows_of_the_quality_rules_table` | 품질 규칙의 설정 표와 모델에 서로 다른 키가 들어간다. |
| 〃 | `the_font_bounds_and_defaults_are_the_kits` | workspace의 글꼴 범위·기본과 실제 키트 치수가 달라진다. |
| 〃 | `the_mode_words_are_system_light_and_dark` | 설정 파일의 시스템·밝음·어두움 철자를 바꾼다. |
| 〃 | `the_settings_types_are_comparable_values` | 같은 설정 상태의 비교가 값이나 종류의 차이를 놓친다. |
| `crates/hbstudio/tests/fixture/mod.rs` | `edit_and_file_reuse_their_commands_and_run_offers_export_choices` | 파일·편집 항목이 기존 명령에서 이탈하거나 실행 기록 내보내기 형식이 빠진다. |
| 〃 | `every_command_title_stands_in_its_document` | 등록된 명령의 두 언어 제목 중 하나를 명령 문서에서 빠뜨린다. |
| 〃 | `every_string_stands_in_the_table_of_hbstudio_md` | 조립이 그리는 고정 글이 계약 문서의 두 언어 표와 달라진다. |
| 〃 | `menu_groups_and_their_rows_match_the_confirmed_design` | 메뉴 하나를 빼거나 확정한 메뉴 항목의 위치·명령을 바꾼다. |
| 〃 | `the_commands_are_the_fixture` | 실제 등록한 명령 집합이 조립 fixture의 공개 명령 집합과 달라진다. |
| 〃 | `the_explorer_rows_group_the_scripts_of_the_contract_27_snapshot` | 기본 프로젝트 트리에서 테스트 묶음과 실제 프로젝트 파일의 관계를 잃는다. |
| `crates/hbstudio/tests/fx_ai/attach.rs` | `a_step_range_and_an_unopened_file_go_to_the_agent_as_copies` | 고른 범위나 열지 않은 파일을 첨부할 때 기존 사본과 다른 내용을 전달한다. |
| `crates/hbstudio/tests/fx_ai/place.rs` | `a_layout_saved_with_the_conversation_in_the_auxiliary_dock_opens_it_there` | 보조 영역에 대화를 둔 저장 배치를 복원할 때 기본 오른쪽으로 강제로 옮긴다. |
| 〃 | `the_right_dock_switches_to_conversation_beside_the_center_review` | 오른쪽의 대화를 열면서 가운데의 검토 화면도 교체한다. |
| `crates/hbstudio/tests/fx_ai2/mod.rs` | `the_next_request_works_on_the_copy_the_earlier_turn_left` | 지난 턴이 남긴 사본을 버려 다음 요청이 다른 입력을 본다. |
| `crates/hbstudio/tests/fx_safe/settings.rs` | `an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels` | 읽지 못한 기록부가 있는데 주 창 또는 설정 창의 안전 단추를 잘못 활성화한다. |
| `crates/hbstudio/tests/fx_start/mod.rs` | `an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it` | 실행 설정이 고른 이미지 경로 또는 핀에 따른 거부를 무시한다. |
| 〃 | `while_a_bench_is_connected_the_image_window_opens_after_the_warning` | 벤치 연결 중 시스템 경로 창을 안전 경고 전에 연다. |
| `crates/hbstudio/tests/fx_ui1b/chrome.rs` | `the_menus_save_is_disabled_without_a_document_tab` | 열린 문서 없이 파일 메뉴의 저장을 활성화한다. |
| `crates/hbstudio/tests/fx_ui3/review.rs` | `the_conversation_and_the_review_are_seen_together_on_a_first_start` | 첫 배치에서 대화가 가운데 검토와 함께 보이지 않는다. |
| `crates/hbstudio/tests/fx_wiz/reasons.rs` | `the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | 벤치 상태가 같은데 메뉴·팔레트·패널의 쓸 수 없는 이유가 서로 다르다. |
| `crates/hbstudio/tests/lang/panels.rs` | `the_diagram_timeline_is_drawn_in_the_window_language` | 다이어그램의 선택·시간 설명을 바꾼 화면 언어로 다시 그리지 않는다. |
| `crates/hbstudio/tests/scenario/commands.rs` | `the_part2_commands_and_part1_are_every_registered_command` | 명령 팔레트의 수와 목록에서 실제 등록된 명령 일부가 빠진다. |
| `crates/hbstudio/tests/stage3/edits.rs` | `a_font_write_from_the_settings_window_is_painted_by_both_windows` | 설정 창에서 쓴 글꼴 크기가 주 창이나 설정 창 한쪽에만 보인다. |
| `crates/hbstudio/tests/start/commands.rs` | `a_menu_entry_runs_its_command_and_a_refusal_is_a_notice` | 메뉴가 다른 명령을 부르거나 거부 원인을 알림으로 전달하지 않는다. |
| 〃 | `the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window` | 활성 문서 없는 저장 사유가 창의 언어를 바꿔도 이전 언어로 남는다. |
| 〃 | `the_seven_menus_fit_and_help_opens_in_the_current_window` | 일곱 메뉴가 충돌하거나 도움말의 키 목록·앱 정보가 별도 앱으로 열린다. |
| `crates/hbstudio/tests/start/documents.rs` | `enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | 프로젝트 파일 행에서 Enter를 눌러도 파일이 열리지 않거나 첫 원문을 잃는다. |
| 〃 | `the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | 조립이 기존 DUT 선택이나 실제 DUT 선택기의 다음 선택을 탐색기에 연결하지 않는다. |
| `crates/hbstudio/tests/start/launch.rs` | `a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit` | 복원할 수 없는 배치 원인 알림을 반복하거나 종료 중 그 배치 원문을 덮어쓴다. |
| 〃 | `a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice` | 유효하지 않은 UI 상태 파일 때문에 기본 주 창까지 열지 못하거나 오류가 반복된다. |
| 〃 | `the_status_bar_tracks_line_and_unicode_column_of_the_source_caret` | 같은 줄 안에서 한글 열만 옮겼는데 상태 표시줄의 줄·열이 갱신되지 않는다. |
| 〃 | `the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned` | 폴더 색인이 끝날 때까지 주 창 그리기를 막거나 색인 뒤 프로젝트 파일을 빠뜨린다. |
| 〃 | `unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable` | 앱 저장 자리 오류를 빈 설정으로 바꾸거나 설정 항목을 잘못 활성화한다. |
| `crates/hbstudio/tests/start/paths.rs` | `the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 폴더 선택에서 취소했는데 프로젝트를 바꾸거나 선택한 폴더의 트리를 표시하지 않는다. |
| `crates/hbstudio/tests/start/settings.rs` | `button_depth_reaches_both_windows_and_invalid_raw_is_preserved` | 입체감이 두 창 중 하나에만 반영되거나 유효하지 않은 저장 원문이 사라진다. |
| 〃 | `the_settings_font_sizes_reach_the_window_and_invalid_ones_draw_the_default` | 글꼴 크기를 잘못 적었을 때 공통 기본 크기로 표시하지 않는다. |
| 〃 | `the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default` | 설정한 테마가 두 창에 일치하지 않거나 잘못된 값에서 명시한 기본 테마를 잃는다. |
| `crates/hbstudio/tests/surface/facts.rs` | `the_settings_font_range_and_defaults_are_the_kits` | 키트와 설정 창 글꼴의 허용 범위 또는 기본값이 다르다. |
| `crates/hbstudio/tests/surface/one_language.rs` | `a_menu_title_needs_english_on_its_own_menu` | 다른 메뉴에 적힌 영어 제목을 재사용해 이 메뉴의 번역 누락을 놓친다. |
| 〃 | `the_screen_crates_show_no_text_in_korean_only` | 화면 문자열의 영어 짝이 빠져 있어도 언어 검사가 지나간다. |
| `crates/hbstudio/tests/test_formats/mod.rs` | `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | 형식 전환이 문서를 편집하거나 파일 대화상자와 읽기 전용 표가 다른 변환을 쓴다. |
| `crates/hbstudio/tests/uix/mod.rs` | `halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | 모니터와 멈춘 위치에 서로 다른 실행 ID·소스 줄·시계를 사용한다. |
| 〃 | `review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged` | 대기 중인 권한이나 실제 차이가 빠지거나 검토 전 파일을 변경한다. |
| `crates/hbstudio/tests/fx_ui1b/views.rs` | `view_source_leads_back_from_the_csv_view` | CSV 표를 그린 뒤 팔레트 키가 끊기거나 원문으로 돌아가지 못한다. |
| `crates/hbstudio/tests/surface/one_language.rs` | `the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language` | 보여 줄 언어를 결정하기 전에 설치 오류를 한 언어의 문자열로 고정한다. |
| `crates/hbstudio/examples/studio_measure/main.rs` | `sample_reports_all_views_and_each_latency_boundary` | 단계 카드의 입력 이벤트가 실제 선택 행을 옮기지 않았는데도 화면 응답 시간으로 기록한다. |
| `crates/hbs_view_packs/src/manager/tests.rs` | `narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest` | 좁은 목록이나 상세에서 긴 해시가 열을 넘거나 전체 문구가 툴팁·복사에서 빠지는 변경 |

### 4. 실제 글꼴과 실행 파일 크기

기본 UI는 14px, 본문은 15px이다. IBM Plex Sans KR Regular·SemiBold는 화면 글에, 합자를 쓰지 않는 D2Coding Regular는 소스와 고정폭 내용에 적용했다. `ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family`는 영어와 한국어를 Windows DirectWrite로 배치한 결과에서 실제 선택된 글꼴을 읽는다. 같은 dev 프로필로 지은 V와 K의 `hbstudio.exe`는 66,715,136바이트와 75,885,568바이트로, 글꼴·키트 적용 전후 차이는 **+9,170,432바이트**다. 측정 대상은 dev 실행 파일이다. [측정 전](../../../g1/target/uix/base-size.txt) · [측정 후](../../../g1/target/uix/K-size.txt)

| 묶은 파일 | 공식 원본과 판 | 바이트 | SHA-256 | 라이선스 본문 |
|---|---|---:|---|---|
| IBMPlexSansKR-Regular.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,533,776 | `193af4c0c4f979251edd13708ea4c3eb4d0d07f9352b3d2a58b43b042767183b` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| IBMPlexSansKR-SemiBold.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,481,868 | `c1640995dae522401987918ac5caf90c2d7ecc90552216b653c97754fa941eb3` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| D2Coding.ttf | [NAVER D2Coding VER1.4.0](https://github.com/naver/d2-coding-font/releases/tag/VER1.4.0) | 4,119,796 | `d5f2b6bf5b1826cfbf3734c70582f0cd42ea2e1d6c2636ae681b612bc9c5682f` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-D2Coding.txt) |

### 6. 촬영 재현

g1의 Windows PowerShell에서 아래 명령 하나로 개발용 장면 창과 엔진을 빌드하고 전체 PNG와 HTML 색인을 다시 만든다. 최종 전체 촬영에 걸린 시간은 **113.6초**이다. [촬영 코드](../../../g1/crates/hbstudio/examples/uix/capture.ps1) · [19개 장면 갤러리](../../../g1/target/uix/shots/index.html)

```powershell
.\crates\hbstudio\examples\uix\capture.ps1
```

각 실행의 설정·배치·최근 폴더·통전 기록부는 `target/uix` 아래에서 격리한다. 프로젝트와 팩은 예제 사본을 쓴다. 창을 활성화하거나 데스크톱 입력을 합성하지 않고 앱 안의 명령·선택과 등록된 모델 상태로 장면을 만든다. 사진은 이 장면 창이 그린 프레임에서 저장한다. 실장비·외부 네트워크·실제 AI 프로세스를 열지 않는다.

### 7. 문서와 설명서 사진

화면 경로, 고정 낱말, 공용 부품, 영역과 포커스, 문서 뷰, 설정 12, 장비 관측의 필드, 사용자 설명을 갱신했다. README와 문서 목차에서 사용 경로를 찾을 수 있다. 개발용 장면의 촬영 명령은 위 6절에 적었다. [설계 10장](../../../g1/docs/design/10-ui.md) · [화면 기준](../../../g1/docs/spec/ux.md) · [품질 규칙](../../../g1/docs/architecture/quality-rules.md) · [계약 문서](../../../g1/docs/interfaces/hbstudio.md) · [사용자 설명서](../../../g1/docs/manual/README.md) · [기능 사양서](../../../g1/docs/spec/functional-spec.md) · [코드 지도](../../../g1/docs/architecture/code-map/app.md) · [의존성과 라이선스](../../../g1/docs/architecture/dependencies.md)

아래 후보는 설명서 원래 사진의 이름과 자리에 대응하는 한국어 One Dark 화면이다. `docs/manual/images`의 5단계 사진은 소유자 검토 전 판으로 보관했다. 예제 이름, 선택한 DUT·기록·팩, 실행의 유무가 달라진 후보를 채택하면 그 사진의 설명도 함께 고쳐야 한다.

| 기존 사진 | 설명서의 자리 | 새 장면과 범위 | 후보 파일 |
|---|---|---|---|
| `example-source.png` | 빠른 시작 / 예제 열기 | uc04-source 전체. boot.hbt, 명령·문제 패널 | [example-source.png](../../../g1/target/uix/manual/example-source.png) |
| `welcome.png` | 화면 둘러보기 / 영역 다섯 | uc01-welcome 전체. 시작 작업과 최근 폴더 | [welcome.png](../../../g1/target/uix/manual/welcome.png) |
| `statusbar.png` | 상태 표시줄 / 차례 | uc04-source 하단. 선택한 DUT와 실행 대상 | [statusbar.png](../../../g1/target/uix/manual/statusbar.png) |
| `explorer.png` | 탐색과 파일 찾기 / 탐색 패널 | uc03-project 왼쪽. Tests와 프로젝트 상대 경로 | [explorer.png](../../../g1/target/uix/manual/explorer.png) |
| `problems.png` | 문제 패널 | uc04-source 아래. 문서와 진단 요약 | [problems.png](../../../g1/target/uix/manual/problems.png) |
| `run-panel.png` | 실행·디버그 패널 | uc07-debug 아래. 정지한 시뮬레이션 | [run-panel.png](../../../g1/target/uix/manual/run-panel.png) |
| `results.png` | 결과 보기 | uc08-results 아래. 선택한 기록과 상세 | [results.png](../../../g1/target/uix/manual/results.png) |
| `bench.png` | 벤치 패널 | uc09-bench 왼쪽. 연결 전 상태 | [bench.png](../../../g1/target/uix/manual/bench.png) |
| `pack-manager.png` | 팩 관리자 | uc12-packs 가운데. 선택한 std와 상세 | [pack-manager.png](../../../g1/target/uix/manual/pack-manager.png) |

### 8. 핵심 gate

최종 커밋에서 핵심 gate를 통과했다. 범위, 형식, 링크, 계층·정책, 의존성, clippy와 시험을 실행했다. 시험 2,556개가 통과했다. 실패 0개, 무시 0개였다. [전체 gate 출력](../../../g1/target/uix/gate-final.log)

## 설계 결정과 이유

- 메뉴·키·팔레트·패널 머리는 기존 등록 명령과 가용성 검사를 함께 사용한다. 파일 메뉴의 최근 폴더와 환영 화면은 동일한 목록을 읽는다. 도움말의 키 목록과 정보는 앱 안에서 열고, 외부 브라우저가 필요한 사용자 설명서 항목은 소유자 판단 2에 따라 생략했다.
- 일반 패널은 한 영역에서 하나만 열고 가운데는 문서 탭을 유지한다. 상태 표시줄로 패널을 전환해도 안전 단추에 접근할 수 있다. 이전 배치에 대화·검토가 기록돼 있으면 그 자리를 복원한다. 캐럿과 진단 수는 실제 값이 생긴 뒤에 표시한다.
- Tests 트리는 선언 인덱스, CSV 표는 변환 결과와 근거가 있는 소스 줄, 슬롯·다이어그램은 계획 축과 해당 선택에서 구성한다. 진단·해석 오류·모르는 원문을 가리거나 새 뜻을 추측하지 않는다. 모니터 모델은 열 값을 처음부터 따로 제공해 값 내부 구분자가 출처나 원천을 바꾸지 않게 한다.
- 견본의 입체감과 선택 상태를 두 테마에서 일관되게 표현하기 위해 키트의 `theme.rs`에 조작 면·포인터·주 동작·명암·그림자·그라데이션 색을 모았다. 컨트롤 높이·아이콘·행 밀도와 글자 단계는 UI 글꼴의 배수이며 가는 경계는 고정한다. 기본 테마는 `dark`, 입체감은 `soft_shadow`, 언어는 `en`이다. 파일에 쓴 `system`·`light`와 다른 세 입체감은 그대로 선택할 수 있다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 장면별로 선택한 항목과 데이터 범위는 UC 표에 적었다. 기록·시뮬레이션·직접 구성한 AI 권한 대기는 서로 다른 검증 대상이다. 실장비 연결·무장·안전 지령과 실제 AI 실행은 미검증이다.
- 기본 글꼴 크기의 두 언어·두 테마 장면과 특정 좁은 폭의 실측 시험을 검증 근거로 삼는다. 사용자가 가진 모든 문서·팩·디스플레이 배율·임의 창 크기의 가독성을 일반화하지 않는다.
- 저장소가 추적하는 소스에 생성한 PNG를 넣지 않았다. 기준·최종 갤러리와 설명서 후보는 이 작업 트리 `target/uix`에 있다. 다른 PC에서는 같은 명령으로 최종 갤러리를 다시 만든다.

## 의존성과 lock 변경

- 현재 범위 기준 V 이후 Cargo.toml과 Cargo.lock 변경은 없다. V를 처음 만들 때 허용된 기존 Windows API와 개발용 gpui_platform의 test-support를 장면 실행 파일에 연결했다. lock 차이는 기존 패키지의 선택된 의존 목록에 `gpui_wgpu`와 `image`가 추가된 것이다. 제품의 장비 통신 경로나 별도 런타임을 추가하지 않았다.
- IBM·NAVER의 수정하지 않은 TTF 셋과 각 OFL 1.1 본문을 `crates/hbs_ui/assets/fonts/`에 두었다. 키트 고지에 원본과 SHA-256이 있다. [고지](../../../g1/crates/hbs_ui/NOTICE.md)

## 리드에게 요청

소유자 끝 리뷰에서 최종 갤러리의 영어·한국어와 One Dark·One Light를 확정 견본에 대조해 주시기 바란다. 메뉴와 상태 표시줄의 밀도, 좁은 패널의 줄바꿈과 선택, 계획·측정·검토 상세의 가독성, 설정의 네 입체감, 설명서의 아홉 사진 후보와 설명 교체 여부가 확인 대상이다.

REPORT UIX 82a541f18705ed173c94da54e8363be642b70226 gate=PASS
