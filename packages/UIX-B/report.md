# UIX-B 보고

- rev: 20 | package: UIX-B | status: blocked
- branch: pkg/UIX-B | commit: 371cb5a9c521e2460a27233d8b3623718940c778 | gate: FAIL
- 검토 기준 82a541f18705ed173c94da54e8363be642b70226, 이번 수정의 시작 53f5d707d2f03873040d20d5d2afac3652d0137a, 범위 기준 ba45f7535aa3cb90cabfab565c0a041be97daf6b.

## 변경 요약

| review-2 | 판정과 근거 |
|---|---|
| F1 | 고침. 기본 Tests에 읽지 못한 폴더와 링크의 이유가 남는다. 해석에 실패한 DUT 프로필은 접혀 있어도 경고와 원인을 보인다. |
| F2 | 고침. 선택된 슬롯 밖에서도 건너뛴 테스트의 제목·계획 사유를 레일에서 읽을 수 있다. 풀리지 않은 카드에는 상태 낱말을 표시한다. |
| F3 | 고침. 다이어그램은 접기·펼치기 및 부모·첫 자식 이동을 지원한다. 두 뷰 모두 Enter·Space를 길게 누른 반복 입력으로 접기를 다시 뒤집지 않는다. 레일의 PageUp·PageDown은 실제 보이는 높이만큼 이동한다. |
| F4 | 고침. 창 없는 시험이 Power 카드의 원문 줄·수·미리보기, 동작 눈금, 서로 다른 창의 끝 위치, Rows의 범위, Details의 원문·위치, 실제 단추의 GoToLine 사건을 확인한다. 창이 없는 카드는 순서 안내를 그리는지도 확인한다. |
| F5 | 고침. 거부 표에서 한 번 눌러 선택한 뒤 Enter/두 번 누르기로 각각 9·3줄을 요청한다. 태그 필터는 읽지 못한 파일을 남긴다. 부모 프로필을 저장하면 자식의 상속 역할이 실제로 갱신된다. 마지막 시험은 Windows 정규 경로 비교가 빗나가던 오류를 발견했다. |
| F6 | 부분 고침·이의(키트 경계). 이 기준점의 Table은 행의 선택과 호버 및 칸 여백을 직접 칠하고, 뷰에는 칸의 안쪽만 위임한다. 선택된 행에서는 셀 띠를 지우고 나머지 띠를 반투명으로 그려 호버를 가리지 않게 했다. 행 전체 배경과 선택색 우선순위는 키트의 행 배경 입력이 필요하다. |
| F7 | 고침. 모르는 계획 길이는 원인과 함께 줄임·툴팁으로 표시한다. 대기 상한은 축 원점부터 점선으로 긋는다. 머리와 행의 안쪽 여백을 맞추고, 범례에 빗금·상한 표본과 Unknown length를 더했다. |
| F8 | 고침. 역할은 선택한 슬롯의 원문 순서이고, 역할별 막대와 끝 점선은 하나의 상대 축을 쓴다. Timeline·Rows는 독립 구역이다. 창의 긴 설명·칩은 Details에서 읽는다. |
| F9 | 고침. 탐색기 구역 셋이 처음부터 열리고 개수가 보인다. CSV Details에 CSV 행·대응 .hbt 줄 범위·슬롯 식별자를 보이고 within과 하위 원문을 함께 싣는다. 슬롯은 위치·행 수·해당 읽기를 보여 준다. 다이어그램은 짧은 표지 이름과 선택 안내를 갖는다. |
| F10 | 미해결·이의(변환기 경계). 공개 convert 결과는 문자열이나 거부 목록이다. 확정된 CSV 셀·원문 범위 및 지역화한 Reason을 변환기에서 노출하면 뷰의 해독·대응·낱말 표를 없앨 수 있다. hbs_plan은 이 꾸러미 범위 밖이다. |
| F11 | 고침. 쓰지 않던 rows_focus_handle을 없앴다. 장면용 expand_entry가 받는 경로와 동작은 탐색기 계약에 적었다. |
| F12 | 고침. 사슬의 선택 요청이 거부되면 자기 선택을 구별하는 표식을 지운다. 이후의 외부 선택 사건을 삼키지 않는다. |
| F13 | 고침. 저장된 group 선언의 줄 식별자를 색인한다. 편집 중인 파일의 그룹 행에는 저장본임을 알리고, 활성화하면 선언 줄로 간다. |

| review-3 | 판정과 근거 |
|---|---|
| F1 | 고침. 실행 설정의 일반 행은 한 번 누르면 선택되고 Enter 또는 두 번 누르기로 한 번 적용된다. |
| F2 | 고침. 포인터로 Simulation을 실제 선택하고, 연결 없는 Bench를 눌러 사유와 유지된 대상을 확인한다. 디버그 행의 한 번·두 번 누르기는 서로 다른 결과를 단언한다. |
| F3 | 고침. 대상 선택은 Simulation·Bench 두 칸을 가진 한 행에 있다. |
| F4 | 고침. 체크 상태는 키트의 Success·Square 아이콘으로 그린다. |
| F5 | 고침. 구역 이름을 Halt inspection / 멈춤 들여다보기로 맞췄다. |
| F6 | 고침. Command 원문은 고정 높이 행에 공용 TruncatedLabel로 표시하고 툴팁에 원문 전체를 둔다. |
| F7 | 고침. 같은 원문 식별자를 가진 다른 판의 문서로 답을 그리면 원문 행이 나오지 않는 시험을 추가했다. |
| F8 | 고침. 새 목록의 같은 인덱스가 다른 측정 식별자를 가리키면 선택을 해제한다. 먼저 정렬되는 계열을 삽입해 관찰했다. |
| F9 | 고침. 벤치의 안전화·설정·기록부 및 실행 설정의 취소·실행 단추 순서에 Tab 순서를 맞췄다. |
| F10 | 고침. 팩 상세에서 Pack·Drivers 구역 머리를 따로 그리고, 폴더 검사 상세에 능력별 드라이버 검증 수준과 Files를 표시한다. 선언 목록에 검증 자료가 없을 때는 폴더 검사를 안내한다. |
| F11 | 고침. Export 메뉴에서 세 항목이 각각 형식을 명시하는 같은 동사 꼴을 쓴다. |
| F12 | 고침. Tests 구역 머리가 생겨 첫 범위는 Home→Down이고, 실제 속도가 Options로 옮겨가 DUT 행은 End에서 위로 세 번이다. 선택 목록에서 다음 Tab은 취소다. 행 주석과 실행·결과 계약을 맞췄다. |


## 수용 기준별 근거

| 화면 | 구현 | 견본과의 차이·촬영 조건 | 창 없는 시험 | 실물 장면 |
| --- | --- | --- | --- | --- |
| UC-3 프로젝트 | 펼친 세 구역에서 파일·그룹·프로필 개수를 보인다. 읽기 오류와 링크, 변경 전 선언의 출처, 선택한 DUT가 보인다. | 전용 장면이 이전 폴더 행을 기다린다. 슬롯 장면 왼쪽에서 실제 기본 트리를 확인했다. | tests_filter_keeps_unknown_files_and_reveals_matching_tests, saving_a_parent_profile_refreshes_the_inherited_roles | uc05-steps |
| UC-4 원문·보기 띠 | 원문과 읽기 전용 형식의 기존 편집·이동 경로를 유지한다. CSV 보기는 변환 결과와 현재 언어를 따른다. | 전용 원문 장면도 같은 폴더 준비 조건에서 시간 초과. 디버그 장면의 위쪽에서 원문을 확인했다. 형식 선택 띠는 UIX 조립 담당이다. | hbs_view_source/tests/part1, tests/part2/strip.rs | uc07-debug |
| UC-4 CSV·거부 | CSV 행·슬롯·원문 줄 범위와 within의 전체 원문. 한 번 눌러 행을 고르고 거부 행을 활성화하면 원문으로 이동한다. | 표시·선택·활성은 창 없는 시험으로 확인했다. 행 바탕과 변환기 공용 API는 R2-F6·F10을 따른다. | refusal_activation_emits_the_original_line_for_keyboard_and_double_click, a_windowed_record_keeps_the_slot_and_both_source_lines | 전용 장면 없음 |
| UC-5 슬롯 | 테두리와 바탕이 있는 카드, Timeline의 역할별 동작·창·끝, 간결한 Rows와 상세 근거. 건너뜀·미해결 기록을 보존한다. | 가지의 장면은 카드 선택을 만들지 않는다. 선택된 슬롯의 수치와 점선 좌표, 상세 근거·원문 이동은 창 없는 시험으로 확인했다. | the_chosen_card_draws_its_windows_as_lanes_on_one_axis, a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named | uc05-steps |
| UC-5 다이어그램 | 사슬과 짧은 표지·상대 축·조건 상한을 한 가상 행에 그린다. Selected에 시간 근거, 범례에 빗금·상한·모르는 길이를 표시한다. | 가지의 장면은 선택 안내와 0 s~5 s 축을 그린다. 선택과 부모·자식 이동은 시험으로 확인했다. | outside_selection_reveals_the_fold_and_self_selection_emits_once, conditional_wait_draws_its_timeout_without_a_known_completion | uc05-diagram |
| Command | 답의 원문 판만 고정 높이 한 줄과 툴팁에 표시한다. | 장면에서 선택한 줄은 명령 줄이 아니어서 상세 폼을 담은 실물 사진이 없다. 폼의 원문과 도움말 순서는 시험으로 확인했다. | source_preview_requires_the_answers_document_revision | uc05-steps |
| UC-6 실행 설정 | 한 번 눌러 선택, Enter·두 번 누르기로 적용. 대상 한 행, 키트 체크 아이콘, 오른쪽 취소·주 실행 단추. 파일마다 반복되던 미선택 글을 뺐다. | 연결 없는 벤치의 거부를 사용했다. 실제 연결이나 실행은 시험하지 않았다. | mouse_target_buttons_and_option_activation_follow_the_drawn_choices, four_scope_choices_follow_the_current_outline_and_stay_in_one_file | uc06-run-settings |
| UC-7 실행·디버그 | 실행 중 위치, 멈춤 들여다보기, 중단점의 구역을 나눈다. | 실행 엔진이 발표한 관측과 역할을 표시한다. 장면의 빈 중단점 목록은 실제 정지 상태와 별개다. | the_list_shows_every_open_documents_breakpoints_with_place_text_and_state, backspace_and_delete_remove_and_enter_goes_to_the_line | uc07-debug |
| UC-8 실행 결과 | 실행 기록 목록과 고른 결과를 나누고 기존 세 가지 내보내기를 메뉴에 모았다. | 예제 기록에 있는 시계·이벤트·출처와 실제 실패 사유를 표시한다. 긴 행은 목록 너비에 맞춘다. | the_selected_record_is_exported_as_the_line_csv_of_hbs_export, the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export | uc08-results |
| UC-9 벤치 | 벤치 구성·장비·제어를 나누고 안전 조작의 짧은 단추와 비활성 사유를 따로 보인다. | 장면은 미연결 상태다. 200픽셀 폭의 창 없는 패널에서도 비활성 사유가 줄을 바꿔 온전히 들어가는지 확인했다. | make_safe_and_its_reason_remain_separate_at_ui14, hbs_view_bench/tests/panel | uc09-bench |
| UC-9 벤치 설정 | 다섯 단계의 나뉜 고르기와 현재 단계의 입력을 표시한다. 앞 단계를 마쳐야 하는 이유와 조작 키를 유지한다. | 미등록 장비의 포트·주소를 채우지 않는다. 실물 장면은 첫 단계다. | setup_step_labels_fit_at_ui14, a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn | uc09-setup |
| UC-10 모니터 | 측정과 근거를 보여 준다. 같은 위치의 계열이 바뀌면 상세 선택이 해제된다. | 값·출처·원천은 모델이 공개한 공통 표시 함수가 한 문자열로 제공해 한 열에 표시한다. 별도 세 열로 나누려면 모델의 구조화된 표시 API가 필요하다. | inserting_an_earlier_series_clears_the_previous_measurement_selection | uc10-monitor |
| UC-11 대화 | 대화 이력과 입력·제안 조작을 분리했다. 권한 요청과 승인 상태 및 원래의 키 동작을 유지한다. | 같은 장면의 오른쪽 패널이다. 장면의 대화와 권한 요청은 fixture로 구성한다. | korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit, the_history_fills_the_height_its_region_leaves | uc11-review |
| UC-11 검토 | 선택한 변경의 원본·제안 줄과 근거를 Details에 모았다. 개별 확인과 수락·거절 경로를 유지한다. | 같은 장면의 가운데 패널이다. 실제 제안에 있는 변경만 보여 준다. | risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk | uc11-review |
| UC-12 팩 관리자 | Pack·Drivers 구역을 구분한다. 검사한 폴더에서는 능력별 검증과 파일을 읽을 수 있다. | 이 장면은 팩을 선택하지 않는다. 상세와 검증 낱말은 창 없는 시험에서 확인했다. | pack_list_details_and_action_labels_fit_at_ui14, a_chosen_pack_shows_its_detail_and_its_state_has_an_icon | uc12-packs |
| 문제 | 열린 문서·프로젝트를 나뉜 고르기로 표시하고 프로젝트 검사를 별도 단추로 둔다. | 슬롯 장면 아래 패널에 함께 보인다. 문서의 실제 진단·검사 상태와 개수를 쓴다. | scope_choices_and_check_project_stay_separate_at_ui14 | uc05-steps |
| DUT 폼 | 프로필 필드 구역과 실제 폼 조작을 분리했다. 읽기 전용 안전 항목과 값의 원천은 기존 계약을 따른다. | 현재 장면 목록에 DUT 폼이 없다. 창 없는 시험으로 두 언어의 제목과 단추를 확인했다. | dut_form_headers_and_commands_fit_in_both_languages, hbs_view_dut/tests/fields/limits.rs | 전용 장면 없음 |

각 장면 이름 뒤에 -en-dark.png, -en-light.png, -ko-dark.png, -ko-light.png를 붙인다.

| 장면 | 영어 One Dark | 영어 One Light | 한국어 One Dark | 한국어 One Light |
| --- | --- | --- | --- | --- |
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


담당 15개 크레이트를 한 번에 실행한 시험 910개가 통과했다. 이후 슬롯의 초기 Rows·CSV·탐색기의 표시를 바꾸고 세 크레이트 시험 226개를 통과했다. 최종 커밋의 핵심 gate에서 범위·형식·문서 링크·계층·정책·의존성·Clippy가 통과했고, 시험 실패는 hbstudio 조립에만 있다. 자체 작업 트리는 깨끗하다. [전체 시험](../../../g2/target/uix-b-fix-all-final.log), [마지막 세 뷰의 시험](../../../g2/target/uix-b-fix-preflight.log), [담당 크레이트 Clippy](../../../g2/target/uix-b-fix-clippy.log), [최종 핵심 gate](../../../g2/target/uix-b-fix-core-final.log), [촬영 로그](../../../g2/target/uix-b-fix-capture-final.log)

최종 촬영은 1280×800, 영어·한국어와 One Dark·One Light의 열 장면 40장이다. 다시 찍은 슬롯 장면에서 같은 너비의 카드, 왼쪽 파일의 테스트 개수, 선택 전 Rows에서 긴 계획 문구가 빠진 것을 확인했다. 실행 설정의 취소·실행과 다이어그램의 축 양 끝도 확인했다. 전용 장면이 없는 CSV·DUT 폼, 선택 후 나타나는 슬롯·팩·다이어그램 상세는 별도 창 없는 시험 근거를 썼다.

## 설계 결정과 이유

- W1. 역할을 처음 만난 순서대로 준비한다. 동작과 창을 소유하거나 그 창에서 읽는 역할은 분석 시점의 줄로 연결한다. 알려진 창의 지연과 끝은 키트의 LaneShape를 그대로 그린다. 시간 근거가 없는 슬롯은 순서를 표시한다. 선택 전 Rows에서도 계획 구간을 생략하고, 선택 뒤 Details에서 원문·줄·기준·시간을 읽는다.
- W2 및 J7. 사슬의 원문에서 대기 상한을 중복하지 않는다. 간결한 표지는 계획의 길이 표시 함수를, 긴 낱말은 원래 계획 근거를 쓴다. 상한 점선의 시작은 지령-응답 빗금 오른쪽의 상대 원점이다. 축 머리에 실제 범위의 양 끝이 붙는다.
- W3. 구역의 개수와 파일의 테스트 개수를 값으로 표시한다. 도움말은 화면에 그려진 구역 행의 Info 아이콘 위에서 키트 툴팁으로 읽는다. 오류·저장본·선택 상태는 기존 낱말을 쓴다.
- W4. 실행 설정의 취소와 실행은 오른쪽에 모으고 실행에는 Primary를 적용했다. 파일은 체크 상태로 구별한다.
- J1. 뷰는 키트의 UI·본문·보조 글 단계와 간격을 쓴다. 최종 글꼴 크기 및 버튼 입체감은 UIX의 키트 판에서 비교할 사항이다.
- J3. CSV 표는 읽기 전용이다. 시험은 within과 관측 문장의 줄을 따로 가진 변환 결과, 거부 줄의 활성화, 원문과 슬롯의 대응을 검사한다.
- 기존 시험의 변경. 이전에는 선택 전 Rows의 긴 시간 설명을 찾았다. 이제 같은 데이터를 선택한 뒤 실제 Details에 나타나는 계획 근거로 확인한다. 실행 설정 키 순서 변경은 review-3 F12에 적었다.


## gate 출력

```text
failures:
    fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers
    fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer
    fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run
    fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values
    fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation
    fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys
    fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end
    lang::panels::the_diagram_timeline_is_drawn_in_the_window_language
    run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion
    run::close::closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app
    run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes
    run::real::welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result
    run::stage_five::breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame
    run::stage_five::deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes
    run::stage_five::focused_live_keys_send_the_declared_operation_and_observation_token
    run::stage_five::losing_control_at_a_breakpoint_preserves_the_recorded_cause
    stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario
    start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines
    start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned
    start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing
    surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language
    test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion

test result: FAILED. 339 passed; 22 failed; 0 ignored; 0 measured; 0 filtered out; finished in 78.09s

[gate] FAIL [tests]: cargo test failed (exit 101)
```

## 계약과 다른 점, 남은 것

- review-2 F6은 행 안쪽의 교대 띠와 선택 우선순위까지 반영했다. 여백을 포함하는 행 전체의 띠는 Table 소유다. F10은 변환기 공개 표면 변경이 필요하다.
- 이 가지의 전용 UC-3·UC-4 장면은 옛 폴더 항목을 기다린다. 통합 장면과 글꼴·버튼의 최종 키트 그림은 UIX가 담당한다.
- 핵심 gate에서 실패한 조립 시험 22개의 관찰 결과는 아래와 같다.

- 창 없는 작업자가 실행 이후 사건을 기다리다 15초를 넘겼다. 이 가지의 조립 실행 도우미는 첫 Tab으로 확인에 도달한다고 가정한다. 개별 시간 초과에서 엔진 내부 실패는 관찰되지 않았다.
  - fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers
  - fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer
  - fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run
  - fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values
  - fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation
  - fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys
  - fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end
  - run::stage_five::breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame
  - run::stage_five::focused_live_keys_send_the_declared_operation_and_observation_token
  - run::stage_five::losing_control_at_a_breakpoint_preserves_the_recorded_cause
  - stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario

- 선택하지 않은 다이어그램에서 긴 Wait 표지의 전체 문장이 그려졌는지 찾는다. 전체 근거는 고른 행의 Selected에 있고 기본 행에는 짧은 이름과 길이가 있다.
  - lang::panels::the_diagram_timeline_is_drawn_in_the_window_language

- 실행 설정에서 Tab 한 번 뒤 Enter를 눌러 확인을 기대한다. 새 시각 순서에서는 취소가 실행되어 세션 세대가 오르지 않았다.
  - run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion
  - run::close::closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app
  - run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes
  - run::real::welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result
  - run::stage_five::deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes

- 기본 트리에 폴더 행이 있다고 가정한다. Tests 기본 화면은 테스트 스크립트·명령·프로필 구역을 만들어 다른 행을 돌려준다.
  - start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines
  - start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned
  - start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing

- 조립의 글꼴 오류가 assembly.rs에서 e.to_string()을 화면 문구로 사용한다는 탐지 결과다.
  - surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language

- 기존 원문 트리 프레임의 첫 행 1을 기다리다 Loading을 읽었다. 변환 결과는 독립 CSV Table 프레임에서 갱신된다.
  - test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion

## 의존성과 lock 변경

없음. 새 외부 코드와 의존성을 들이지 않았다.

## 문서 몫


| 공통 문서 위치 | 반영할 내용 |
|---|---|
| UX·기능 사양의 프로젝트 | Tests의 구역과 개수, Info 도움말, 읽지 못한 하위 경로, 저장된 group 원문으로 이동, 부모 프로필 저장 뒤 상속 역할 갱신. |
| UX의 작성·계획·형식 보기 | 슬롯 카드와 역할별 계획 축, 창 끝·순서 표시, Rows와 Details의 정보량, 다이어그램의 상대 원점·대기 상한·모름 사유. CSV는 읽기 전용이며 CSV 행과 within의 원문 줄 범위가 대응한다. |
| 기능 사양의 실행·장비·기록 | 실행 설정의 선택과 적용, 취소→실행 초점, Halt inspection, 측정 계열의 선택 해제, 팩·드라이버 검증 구역, 결과 내보내기 메뉴의 세 항목명. |
| 코드 지도 | 프로젝트의 저장본 group 이름·줄과 DUT 상속 다시 읽기, 각 뷰의 배경 요약과 가상 목록, 장면용 탐색기 expand_entry. |

## 리드에게 요청

1. UIX 쪽에서 Table의 행 배경을 선택·호버보다 아래에 지정하는 입력을 제공하고, CSV 뷰에 연결해 달라.
2. 변환기 담당 범위에서 성공한 행의 여섯 필드, CSV 원문, 원본 줄 범위 및 거부 이유 낱말을 같은 결과로 노출해 달라. 뷰의 중복 해독·위치 대응은 그 결과로 교체할 수 있다.
3. 이번 수정 커밋을 통합한 뒤 조립의 실행 설정 키 순서·기본 탐색기·선택된 다이어그램·CSV 프레임 시험을 맞추고, 장면의 전용 데이터 및 공통 문서 몫을 확인해 달라.

REPORT UIX-B 371cb5a9c521e2460a27233d8b3623718940c778 gate=FAIL
