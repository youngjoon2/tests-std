# UIX-B 보고

- rev: 20 | package: UIX-B | status: blocked
- branch: pkg/UIX-B | commit: 53f5d707d2f03873040d20d5d2afac3652d0137a | gate: FAIL
- base: ba45f7535aa3cb90cabfab565c0a041be97daf6b

## 변경 요약

프로젝트 트리, 슬롯, 다이어그램과 변환 CSV를 실제 선언·계획·변환 결과에 연결했다. 명령·실행·결과·장비·검토 패널에는 공용 키트의 구역과 조작을 적용했다. UIX의 키트 K를 0a27e38c에서 충돌 없이 병합했다. 단계별 커밋은 [진행 기록](status.md)에 있다.

## 수용 기준별 근거

1. 아래 표에 맡은 화면의 구현, 견본과의 차이, 창 없는 시험, 실물 사진을 대응시켰다. 장면명은 다음 표의 네 그림을 가리킨다.
2. 역할·출처·시각은 각각 문서와 모델이 제공한 값으로 시험했다. 다음 표 뒤에 새 시험과 보강한 시험이 잡는 변이를 적었다.
3. 영어와 한국어의 UI 글꼴을 14로 설정한 창 없는 시험은 실제 그린 글 폭, 행·단추·머리 위치, 선택 상태를 검사한다. 시험마다 검사한 항목은 아래에 적었다. V 장면은 언어와 테마만 지정하고 글자 크기는 K 시점 기본값을 사용한다. 사진만으로 모든 패널 폭·긴 동적 사유·칩이 UI 14에서 온전히 보인다고 판정할 수 없다.
4. 명령과 키는 기존 탐색·문서·장비·기록 경로를 쓴다. 변환 거부 줄 이동, 기록 내보내기, 중단점 이동·삭제, 승인·거절, 한국어 조합 입력을 창 없는 시험에서 확인했다. 벤치의 안전 조작과 실행 무장 상태는 모델의 판단을 따른다.
5. 기준 커밋 K에서 핵심 gate를 실행했다. 결과는 FAIL다.

| 화면 | 구현 | 견본과의 차이·촬영 조건 | 창 없는 시험 | 실물 장면 |
|---|---|---|---|---|
| UC-3 프로젝트 | Tests의 테스트 파일·명령 그룹·DUT 프로필, Folders 전환, 태그 필터. 프로필을 펼치면 선언된 역할·타입·시뮬레이션을 표시한다. | 전용 장면은 이전 트리의 tests 폴더를 기다려 시간 초과. 다른 장면 왼쪽에서 세 구역을 확인했다. 현재 좁은 패널에서는 설명이 말줄임된다. | scripts_commands_and_profiles_come_from_the_index, selected_profile_expands_declared_role_types_and_simulation, both_mode_buttons_fit_at_ui14, bound_profile_follows_the_current_choice_and_later_changes | uc05-steps |
| UC-4 원문·보기 띠 | 원문과 읽기 전용 형식의 기존 편집·이동 경로를 유지한다. CSV 보기는 변환 결과와 현재 언어를 따른다. | 전용 원문 장면도 같은 폴더 준비 조건에서 시간 초과. 디버그 장면의 위쪽에서 원문을 확인했다. 형식 선택 띠는 UIX 조립 담당이다. | hbs_view_source/tests/part1, tests/part2/strip.rs | uc07-debug |
| UC-4 CSV·거부 | 여섯 CSV 필드와 대응 .hbt 줄을 정렬하고 TC#·Sequence별로 띠를 교대한다. 선택한 CSV와 소스 줄을 Details에 놓는다. 거부 표의 줄·이유·세부·원문에서 해당 줄을 연다. | 현재 장면 목록에 변환 성공·거부가 없다. 셀, 원문, 선택과 거부는 창 없는 시험에서 확인했다. | decoded_fields_slot_bands_and_details_follow_the_source, refusal_keeps_the_source_and_uses_the_translated_detail, csv_headers_fit_at_ui14_and_details_follow_the_painted_selection | 전용 장면 없음 |
| UC-5 슬롯 | 가상 카드에서 줄 번호와 개수·표식을 보이고, 선택에 맞추어 역할별 Timeline, Rows, 원문 Details와 줄로 가기를 갱신한다. | V 장면에서 카드 선택이 비어 있다. 원본 문서에 속한 카드만 카드 목록에 올리고 가져온 행은 Rows에 남긴다. 시간 정보가 없으면 사건 순서를 보인다. | the_chosen_card_draws_its_windows_as_lanes_on_one_axis | uc05-steps |
| UC-5 다이어그램 | 사슬과 계획 표식은 가상 행 하나에서 접고 스크롤한다. 축 머리·범례·Selected가 있고 조건 대기의 상한은 점선이다. | V 장면은 행을 고르지 않아 Selected의 값이 비어 있다. 표식 위치와 시간 상한은 선택된 창 없는 장면에서 확인했다. | a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule, conditional_wait_draws_its_timeout_without_a_known_completion | uc05-diagram |
| Command | 현재 문서 판의 실제 코드와 명령 도움말·매개변수·폼을 구분한다. 키워드는 값 폼과 원문을 보인다. | 장면에서 선택한 줄은 명령 줄이 아니어서 상세 폼을 담은 실물 사진이 없다. 폼의 원문과 도움말 순서는 시험으로 확인했다. | command_source_precedes_the_localized_help_at_ui14, all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments | uc05-steps |
| UC-6 실행 설정 | 테스트, 대상·프로필, 옵션을 가상 목록에 배치했다. 파일·프로필 체크, 대상 나뉜 고르기, 고정 확인 단추와 비활성 사유가 있다. | 프로젝트에 실제로 있는 테스트 파일을 모두 제시해 기본 장면에서 아래쪽 옵션은 스크롤로 접근한다. | run_settings_keeps_choices_and_footer_legible_at_ui14 | uc06-run-settings |
| UC-7 실행·디버그 | 실행 위치·검사·중단점을 나란히 둔다. 시계, 정지 이유, 계획 재생과 실제 실행 위치를 구분한다. | 실행 엔진이 발표한 관측과 역할을 표시한다. 장면의 빈 중단점 목록은 실제 정지 상태와 별개다. | the_list_shows_every_open_documents_breakpoints_with_place_text_and_state, backspace_and_delete_remove_and_enter_goes_to_the_line | uc07-debug |
| UC-8 실행 결과 | 실행 기록 목록과 고른 결과를 나누고 기존 세 가지 내보내기를 메뉴에 모았다. | 예제 기록에 있는 시계·이벤트·출처와 실제 실패 사유를 표시한다. 긴 행은 목록 너비에 맞춘다. | the_selected_record_is_exported_as_the_line_csv_of_hbs_export, the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export | uc08-results |
| UC-9 벤치 | 벤치 구성·장비·제어를 나누고 안전 조작의 짧은 단추와 비활성 사유를 따로 보인다. | 장면은 미연결 상태다. 200픽셀 폭의 창 없는 패널에서도 비활성 사유가 줄을 바꿔 온전히 들어가는지 확인했다. | make_safe_and_its_reason_remain_separate_at_ui14, hbs_view_bench/tests/panel | uc09-bench |
| UC-9 벤치 설정 | 다섯 단계의 나뉜 고르기와 현재 단계의 입력을 표시한다. 앞 단계를 마쳐야 하는 이유와 조작 키를 유지한다. | 미등록 장비의 포트·주소를 채우지 않는다. 실물 장면은 첫 단계다. | setup_step_labels_fit_at_ui14, a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn | uc09-setup |
| UC-10 모니터 | 읽기, 값·출처·원천, 시계·구간, 나이와 띠를 정렬한다. 선택한 측정의 전체 근거는 Details에 있다. | 값·출처·원천은 모델이 공개한 공통 표시 함수가 한 문자열로 제공해 한 열에 표시한다. 별도 세 열로 나누려면 모델의 구조화된 표시 API가 필요하다. | measurement_headers_and_selected_evidence_are_visible_in_both_languages, hbs_view_monitor/src/series.rs | uc10-monitor |
| UC-11 대화 | 대화 이력과 입력·제안 조작을 분리했다. 권한 요청과 승인 상태 및 원래의 키 동작을 유지한다. | 같은 장면의 오른쪽 패널이다. 장면의 대화와 권한 요청은 fixture로 구성한다. | korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit, the_history_fills_the_height_its_region_leaves | uc11-review |
| UC-11 검토 | 선택한 변경의 원본·제안 줄과 근거를 Details에 모았다. 개별 확인과 수락·거절 경로를 유지한다. | 같은 장면의 가운데 패널이다. 실제 제안에 있는 변경만 보여 준다. | risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk | uc11-review |
| UC-12 팩 관리자 | 팩 목록과 선택한 팩의 Details를 나누고 별도로 스크롤한다. 기존 허용·철회·설치 동작과 꺼진 이유를 유지한다. | V 장면은 팩을 고르지 않아 Details가 비어 있다. 팩을 골랐을 때의 상태 아이콘·검증 수준은 창 없는 시험으로 확인했다. | pack_list_details_and_action_labels_fit_at_ui14, a_chosen_pack_shows_its_detail_and_its_state_has_an_icon | uc12-packs |
| 문제 | 열린 문서·프로젝트를 나뉜 고르기로 표시하고 프로젝트 검사를 별도 단추로 둔다. | 슬롯 장면 아래 패널에 함께 보인다. 문서의 실제 진단·검사 상태와 개수를 쓴다. | scope_choices_and_check_project_stay_separate_at_ui14 | uc05-steps |
| DUT 폼 | 프로필 필드 구역과 실제 폼 조작을 분리했다. 읽기 전용 안전 항목과 값의 원천은 기존 계약을 따른다. | 현재 장면 목록에 DUT 폼이 없다. 창 없는 시험으로 두 언어의 제목과 단추를 확인했다. | dut_form_headers_and_commands_fit_in_both_languages, hbs_view_dut/tests/fields/limits.rs | 전용 장면 없음 |

### 실제 촬영 파일

모두 g2의 target/uix/shots에 있다. 한 개의 장면 창에서 모의 프로젝트를 열고 시뮬레이션 상태를 앱 내부 명령으로 준비했다. 실행 설정 목록과 벤치 안전 조작을 수정한 뒤 해당 장면을 다시 촬영했다. 10개 장면의 네 조합, 총 40장을 확인했다.

| 장면 | 영어 One Dark | 영어 One Light | 한국어 One Dark | 한국어 One Light |
|---|---|---|---|---|
| uc05-diagram | [uc05-diagram-en-dark.png](../../../g2/target/uix/shots/uc05-diagram-en-dark.png) | [uc05-diagram-en-light.png](../../../g2/target/uix/shots/uc05-diagram-en-light.png) | [uc05-diagram-ko-dark.png](../../../g2/target/uix/shots/uc05-diagram-ko-dark.png) | [uc05-diagram-ko-light.png](../../../g2/target/uix/shots/uc05-diagram-ko-light.png) |
| uc05-steps | [uc05-steps-en-dark.png](../../../g2/target/uix/shots/uc05-steps-en-dark.png) | [uc05-steps-en-light.png](../../../g2/target/uix/shots/uc05-steps-en-light.png) | [uc05-steps-ko-dark.png](../../../g2/target/uix/shots/uc05-steps-ko-dark.png) | [uc05-steps-ko-light.png](../../../g2/target/uix/shots/uc05-steps-ko-light.png) |
| uc06-run-settings | [uc06-run-settings-en-dark.png](../../../g2/target/uix/shots/uc06-run-settings-en-dark.png) | [uc06-run-settings-en-light.png](../../../g2/target/uix/shots/uc06-run-settings-en-light.png) | [uc06-run-settings-ko-dark.png](../../../g2/target/uix/shots/uc06-run-settings-ko-dark.png) | [uc06-run-settings-ko-light.png](../../../g2/target/uix/shots/uc06-run-settings-ko-light.png) |
| uc07-debug | [uc07-debug-en-dark.png](../../../g2/target/uix/shots/uc07-debug-en-dark.png) | [uc07-debug-en-light.png](../../../g2/target/uix/shots/uc07-debug-en-light.png) | [uc07-debug-ko-dark.png](../../../g2/target/uix/shots/uc07-debug-ko-dark.png) | [uc07-debug-ko-light.png](../../../g2/target/uix/shots/uc07-debug-ko-light.png) |
| uc08-results | [uc08-results-en-dark.png](../../../g2/target/uix/shots/uc08-results-en-dark.png) | [uc08-results-en-light.png](../../../g2/target/uix/shots/uc08-results-en-light.png) | [uc08-results-ko-dark.png](../../../g2/target/uix/shots/uc08-results-ko-dark.png) | [uc08-results-ko-light.png](../../../g2/target/uix/shots/uc08-results-ko-light.png) |
| uc09-bench | [uc09-bench-en-dark.png](../../../g2/target/uix/shots/uc09-bench-en-dark.png) | [uc09-bench-en-light.png](../../../g2/target/uix/shots/uc09-bench-en-light.png) | [uc09-bench-ko-dark.png](../../../g2/target/uix/shots/uc09-bench-ko-dark.png) | [uc09-bench-ko-light.png](../../../g2/target/uix/shots/uc09-bench-ko-light.png) |
| uc09-setup | [uc09-setup-en-dark.png](../../../g2/target/uix/shots/uc09-setup-en-dark.png) | [uc09-setup-en-light.png](../../../g2/target/uix/shots/uc09-setup-en-light.png) | [uc09-setup-ko-dark.png](../../../g2/target/uix/shots/uc09-setup-ko-dark.png) | [uc09-setup-ko-light.png](../../../g2/target/uix/shots/uc09-setup-ko-light.png) |
| uc10-monitor | [uc10-monitor-en-dark.png](../../../g2/target/uix/shots/uc10-monitor-en-dark.png) | [uc10-monitor-en-light.png](../../../g2/target/uix/shots/uc10-monitor-en-light.png) | [uc10-monitor-ko-dark.png](../../../g2/target/uix/shots/uc10-monitor-ko-dark.png) | [uc10-monitor-ko-light.png](../../../g2/target/uix/shots/uc10-monitor-ko-light.png) |
| uc11-review | [uc11-review-en-dark.png](../../../g2/target/uix/shots/uc11-review-en-dark.png) | [uc11-review-en-light.png](../../../g2/target/uix/shots/uc11-review-en-light.png) | [uc11-review-ko-dark.png](../../../g2/target/uix/shots/uc11-review-ko-dark.png) | [uc11-review-ko-light.png](../../../g2/target/uix/shots/uc11-review-ko-light.png) |
| uc12-packs | [uc12-packs-en-dark.png](../../../g2/target/uix/shots/uc12-packs-en-dark.png) | [uc12-packs-en-light.png](../../../g2/target/uix/shots/uc12-packs-en-light.png) | [uc12-packs-ko-dark.png](../../../g2/target/uix/shots/uc12-packs-ko-dark.png) | [uc12-packs-ko-light.png](../../../g2/target/uix/shots/uc12-packs-ko-light.png) |

### 새 시험과 잡는 변이

| 시험 | 실패해야 하는 변경 |
|---|---|
| `scripts_commands_and_profiles_come_from_the_index` | 테스트가 없는 그룹 파일을 Test scripts에도 놓거나 그룹의 호출 파일을 잃는 변경 |
| `selected_profile_expands_declared_role_types_and_simulation` | 고른 프로필의 표시·역할 타입·모델을 누락하거나 파일명에서 역할을 추측하는 변경 |
| `bound_profile_follows_the_current_choice_and_later_changes` | bind_context가 최초 선택만 읽거나 선택 해제 뒤에 옛 프로필 표시를 남기는 변경 |
| `both_mode_buttons_fit_at_ui14` | Tests 또는 Folders의 글 폭을 언어별 도형 폭보다 좁게 고정하는 변경 |
| `decoded_fields_slot_bands_and_details_follow_the_source` | 인용 부호 안 쉼표를 열 경계로 쓰거나 슬롯 전환·원문 대응 줄을 한 행씩 미는 변경 |
| `refusal_keeps_the_source_and_uses_the_translated_detail` | 거부된 소스 줄이나 한국어 세부 사유를 잃는 변경 |
| `csv_headers_fit_at_ui14_and_details_follow_the_painted_selection` | 표 머리를 잘라내거나 다른 행을 골라도 Details에 첫 행을 남기는 변경 |
| `the_chosen_card_draws_its_windows_as_lanes_on_one_axis (보강)` | 선택한 카드의 공용 축 또는 Slots·Timeline·Rows·Details를 누락하거나 영어·한국어 조작 글을 좁히는 변경 |
| `a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule (보강)` | 왼쪽 사슬 행과 계획 표식의 Y 좌표가 어긋나거나 축에서 상대 길이를 잃는 변경 |
| `conditional_wait_draws_its_timeout_without_a_known_completion` | 조건 대기의 한계를 완료 시각으로 그리거나 상한의 점선을 지우는 변경 |
| `command_source_precedes_the_localized_help_at_ui14` | 현재 명령 원문이나 선택한 언어의 명령 도움말 머리를 그리지 않는 변경 |
| `run_settings_keeps_choices_and_footer_legible_at_ui14` | 선택 목록이 높이 0으로 접히거나 확인 단추가 목록과 겹치는 변경 |
| `the_selected_record_is_exported_as_the_line_csv_of_hbs_export (보강)` | 내보내기 메뉴에서 줄 CSV 키를 다른 형식에 연결하는 변경 |
| `measurement_headers_and_selected_evidence_are_visible_in_both_languages` | 열이 서로 겹치거나 선택한 측정의 전체 근거가 상세에서 빠지는 변경 |
| `make_safe_and_its_reason_remain_separate_at_ui14` | 200픽셀 폭에서 안전 단추와 사유가 겹치거나 전체 사유가 오른쪽으로 잘리는 변경 |
| `setup_step_labels_fit_at_ui14` | 다섯 단계의 번호·제목 중 하나가 할당된 폭을 넘기는 변경 |
| `pack_list_details_and_action_labels_fit_at_ui14` | 팩 목록과 상세의 순서를 바꾸거나 팩 조작 단추를 글자보다 좁히는 변경 |
| `scope_choices_and_check_project_stay_separate_at_ui14` | 진단 범위 선택과 프로젝트 검사 단추가 서로 겹치는 변경 |
| `dut_form_headers_and_commands_fit_in_both_languages` | DUT 동작 단추가 잘리거나 해당 머리 아래로 밀리는 변경 |
| `korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit (보강)` | 이력·입력 경계가 사라지거나 입력 조합 중 Enter가 제출되는 변경 |
| `risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk (보강)` | 선택한 변경의 상세 제목 또는 개별 위험 확인 경로가 사라지는 변경 |

## 설계 결정과 이유

- 테스트와 명령의 인덱스는 같은 저장본의 구문 트리를 읽는다. 프로필은 기존 상속 해석기에 맡기고 파일 읽기·해석 실패는 탐색기에 사유로 남긴다. 문서 저장 시 프로필 인덱스를 갱신한다. 탐색기에서 선택 표시를 갱신하는 공개 접점은 ExplorerView::bind_context(&workspace_context, cx)다. 최초 선택, 다른 프로필 선택, 선택 해제를 실물 뷰의 창 없는 시험으로 확인했다.
- 슬롯과 다이어그램은 문서 크기에 비례하는 자료를 렌더 함수 밖에서 준비하고 보이는 행을 가상화한다. 카드 목록과 소스의 위치, 계획 시간의 기준·길이, 완료를 알 수 없는 조건 대기의 상한을 각각 표시한다.
- CSV 표는 기존 변환기를 한 번 호출한 결과를 해석한다. 인용한 CSV 필드와 원래 레코드를 함께 보존한다. 대응 줄이 없으면 알 수 없음으로 표시한다. 새 변환 규칙·파일 형식은 도입하지 않았다.
- 실행 설정은 높이를 모달의 가용 공간에 맞추고, 스크롤 가능한 고정 행과 확인 단추를 나눴다. 안전 조작의 제목과 비활성 설명은 좁은 벤치 패널에서도 구별된다. 내보내기 메뉴는 기존 기록 쓰기 기능을 호출한다.

## gate 출력

```text
failures:
    lang::panels::the_diagram_timeline_is_drawn_in_the_window_language
    start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines
    start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned
    start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing
    surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language
    test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion

test result: FAILED. 355 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.22s

error: test failed, to rerun pass `-p hbstudio --test hbstudio`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

전체 출력은 [핵심 gate 로그](../../../g2/target/uix-b-core-final.log)에 있다. 담당 15개 크레이트를 한 번에 실행한 [902개 시험](../../../g2/target/uix-b-verified-tests.log)과 이후 추가한 [선택 연결 시험](../../../g2/target/uix-b-bound-profile.log), [전체 대상 Clippy](../../../g2/target/uix-b-final-clippy.log)도 별도로 확인했다. 수정한 여섯 뷰의 [352개 재시험](../../../g2/target/uix-b-controls-final.log)과 [내보내기 메뉴의 조립 언어 검사](../../../g2/target/uix-b-menu-language.log)도 통과했다.

## 계약과 다른 점, 남은 것

- 추가 2·3으로 전용 프로젝트와 원문 장면, CSV 성공·거부, DUT 폼, 슬롯·다이어그램·팩의 대표 항목 선택, 형식 띠, 탐색기 프로필 연결을 UIX가 맡는다. g2에서 전용 프로젝트·원문 촬영은 이전 tests 폴더를 기다리다가 각각 시간 초과했다. 네 언어·테마 조합의 그림을 만들어 낸 장면만 표에 넣었다.
- 조립 크레이트의 기존 형식 전환 시험을 별도로 실행했다. test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion이 tests/test_formats/mod.rs의 text_rows에서 줄 번호 1 대신 Loading을 받았다. 해당 시험은 모든 읽기 전용 뷰를 트리로 읽는다. 바뀐 .hbt → CSV 보기는 실제 표를 그리고, TestFormatView::csv_frame은 그 프레임·행·셀을 제공한다. 조립 시험에서 표시 종류별로 읽을 접점을 구분해야 한다. [해당 실행 로그](../../../g2/target/uix-b-format-integration.log)
- 모니터는 reading_text_in이 만든 값·출처·원천을 한 열에 둔다. 목록형 값과 이 버전이 모르는 원문에도 구분 기호가 들어갈 수 있어 표시 문자열을 셋으로 분해하지 않았다.
- 긴 표시와 임의의 패널 폭을 모두 포괄하는 잘림 검증은 남아 있다. 좁은 기본 탐색기에서는 긴 설명이 말줄임된다. 벤치의 안전 사유는 좁은 패널에서도 여러 줄로 읽도록 고쳤다. 영어 실물 화면에서 긴 통전 기록부 상태 문구 끝은 현재 공용 상태 부품 너비를 넘는다. CSV·DUT 폼과 선택 상세의 최종 실물 확인은 UIX 장면과 합친 뒤 가능하다.

### 최종 조립 시험 실패

| 시험 | 관찰한 차이 |
|---|---|
| `lang::panels::the_diagram_timeline_is_drawn_in_the_window_language` | 다이어그램의 전체 시간 설명을 선택 전부터 표시하길 기대한다. 새 화면에서 그 설명은 선택된 행의 Selected에 있다. |
| `start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | 기본 Tests의 실제 세 구역·상대경로 행을 옛 폴더 트리의 전 행과 비교한다. |
| `start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 폴더 열기 결과를 이전 기본 폴더 트리의 행 목록과 비교한다. |
| `start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned` | 프로젝트 스캔이 끝난 상태를 이전 기본 폴더 트리로 판정한다. |
| `surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language` | 키트 K가 가져온 hbstudio/src/assembly.rs에서 글꼴 설치 오류를 e.to_string()으로 바꾸는 부분을 조립의 언어 검사가 지적한다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | 변환된 표를 옛 원문 트리로 읽어 줄 번호 1 대신 Loading을 받는다. |

## 의존성과 lock 변경

없음. UIX-B가 새로 가져온 외부 코드나 글꼴은 없다. K에서 가져온 공용 글꼴과 라이선스는 UIX 키트 이력에 있다.

## 문서 몫

| 공통 문서·설명서 자리 | 반영할 화면과 낱말 |
|---|---|
| 사용자 설명서 프로젝트 탐색, UX 2절, 설계 10장 탐색기 | 기본 Tests와 Folders 전환. Test scripts는 테스트, Commands는 최상위 group과 파일, DUT profiles는 고른 프로필과 선언된 역할·타입·시뮬레이션·오류를 보여 준다. 벤치는 벤치 패널에서, 기타 파일은 Folders에서 찾는다. |
| 설명서 형식으로 보기, 기능 사양서 변환 | .hbt 탭의 CSV는 여섯 원래 열과 소스 줄, TC#/Sequence 띠와 Details로 읽는다. 거부 목록은 줄·이유·세부·원문이다. Enter 또는 두 번 누르기로 거부 원문을 연다. 읽기 전용 원문과 편집 가능한 .hbt의 경계는 그대로다. |
| 단계·다이어그램, UX 2·9절 | Slots → Timeline·Rows → Details. 카드 아래 원문 위치·개수, 시간 근거 없는 사건의 순서, 줄로 가기. 다이어그램은 사슬·표식을 한 행에서 접고 고르며 Selected와 범례에서 계획 기준·길이·조건 상한을 읽는다. |
| 명령·실행 설정과 디버그, 기록·결과 | Command의 원문·도움말·폼, 실행 설정의 선택·대상·옵션, 디버그의 위치·검사·중단점, 기록의 내보내기 메뉴(JUnit XML·CSV·줄 CSV). 기존 실행·키·장비 조건을 유지한다. |
| 벤치 설정·모니터·DUT·팩 | 안전 조작과 꺼진 이유, 마법사의 다섯 단계, 측정 행 선택과 시계·출처·원천·전체 근거, DUT 프로필 항목, 팩 목록과 선택 상세. |
| AI 대화·검토, 문제, 코드 지도 | 대화 이력과 입력, 변경 원본·제안 줄 및 개별 확인, 열린 문서·프로젝트 범위와 검사. 각 뷰의 계약과 작업공간 인덱스 설명은 이 가지의 docs/interfaces에 있다. |

## 리드에게 요청

추가 3에서 가져간 2a5e28a0 이후의 수정 커밋도 통합해 달라. 전용 장면과 선택 장면을 다시 찍고, 조립 시험을 새 기본 트리·선택된 다이어그램·실제 CSV 표 프레임에 맞춰 달라. K에서 들어온 글꼴 오류의 언어 처리도 조립에서 확인해 달라. 모니터에 독립적인 값·출처·원천 열이 필요하면 hbs_station의 공통 표기 함수를 구성 요소별로 공개해 달라. 통전 기록부처럼 긴 상태 칩에는 공용 StatusLabel이 패널 안에서 여러 줄을 쓸 수 있도록 해 달라. 공통 문서에는 위 문서 몫을 반영해 달라.

REPORT UIX-B 53f5d707d2f03873040d20d5d2afac3652d0137a gate=FAIL
