# BB2-FIX-UI 진행

- **UI 구현 완료.** 가지 `pkg/BB2-FIX-UI`, 기준 `66de98ec3643a2cb5a395f34b236bf008c437ae1`, 커밋 `07ed66dfee336996347e4edae8392c9bb27adad7`. 커밋 후 작업 트리는 깨끗하다.
- **FN 병합 전 핵심 gate PASS.** 기본 병렬 설정에서 시험 2,563개 통과, 실패 0, 무시 0. 전체 출력은 [gate4.log](../../../g1/target/bb2-fix-ui/gate4.log)에 있다.
- **장면 확인 완료.** 두 언어·두 테마의 기본 96장과 확대·축소 23장을 찍고 메뉴 경계 보완 후 해당 9장을 다시 찍었다. [장면 갤러리](../../../g1/target/uix/shots/index.html) · [검증 목록](../../../g1/target/bb2/fix-ui/captures.tsv)
- **주도 세션의 알림 기다림.** BB2-FIX-FN의 차단 셋(FN-F1, FN-F2, UI-F8)의 커밋을 받으면 그 차이만 별도 검토해 FN 꾸러미의 review.md에 기록한다. FN을 main에 병합했다는 알림을 받으면 main을 --no-ff로 합쳐 핵심 gate를 다시 실행하고 BB2-FIX-UI/report.md를 작성한다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 변경 요약

| 판정 | 고침과 근거 | 확인한 시험 또는 장면 |
|---|---|---|
| UI-F1 고침 | CSV 상세의 레코드 이름에 헤더를 포함한 실제 CSV 줄 번호를 넣고 대응하는 원문 줄을 함께 보인다. 표의 선택이 바뀌면 둘 다 갱신된다. | `csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`, uc04-csv-table |
| UI-F2 고침 | DUT 폼의 항목 머리에 ‘현재 프로필’을 한 번 보인다. 상속·변경 값은 기존 행의 출처를 유지한다. | `dut_form_headers_and_commands_fit_in_both_languages`, uc09-dut-form |
| UI-F3 고침 | 선택하지 않은 새 파일도 분석의 첫 표시를 목록에 붙인다. 분석이 낡으면 ‘낡음’을 우선하고 긴 경로를 먼저 줄인다. | `a_new_file_goes_through_the_review_and_is_written_new_on_accept` |
| UI-F4 고침 | 보기 → CSV는 원래 파일 형식으로 목적지를 정한다. 같은 메뉴를 거듭 골라도 CSV를 유지하며 Ctrl+Alt+V는 두 형식을 왕복한다. | `view_csv_selects_the_csv_subview_in_both_file_formats`, uc02-menu-view |
| UI-F5 고침 | 편집 메뉴·팔레트·문맥 메뉴가 현재 원문 편집기의 같은 선택·클립보드 판정을 쓴다. 읽기 전용 탭과 열린 문서가 없는 경우의 기존 거부 이유를 유지한다. | `clipboard_availability_matches_in_edit_menu_and_palette` |
| UI-F6 고침 | 트리는 현재 UI 크기의 실제 행 높이로 페이지 이동량을 구한다. 섹션 간격이 있는 목록은 뷰포트 안에 온전히 보이는 행을 센다. | `paging_uses_the_number_of_tree_rows_in_the_viewport`, `section_spacing_scales_and_a_far_selection_reveals_only_its_viewport` |
| UI-F7 고침 | 벤치 더 보기의 세로 목록, Run 머리의 가로 도구, 첨부 칩 줄, 검토 파일·팩·DUT 목록을 각각 자체 스크롤 핸들의 공통 막대에 연결했다. 모든 행이 들어가는 구분 메뉴에서는 막대를 숨긴다. | `sectioned_menu_shows_a_track_only_when_the_window_clips_it`, `overflowing_popup_track_reaches_later_entries`, `zoomed_toolbar_keeps_the_status_and_more_inside_its_own_dock`, `five_proposed_files_show_the_review_list_vertical_scrollbar`, `long_pack_list_shows_its_own_vertical_scrollbar`, `long_profile_fields_show_their_own_vertical_scrollbar`, UI-F13 시험 |
| UI-F9 고침 | 메뉴는 항목, 언어, UI 글꼴 크기가 바뀔 때 이름·사유·키의 폭을 준비한다. 팝업을 그릴 때는 준비된 폭을 사용한다. | `opening_a_large_menu_paints_only_visible_labels`, uc02-menu |
| UI-F10 고침 | Steps는 같은 좌표의 끝점을 모으고 겹친 관측·유지 구간을 스냅샷에서 정리한다. 그릴 때는 화면 해상도로 구분할 수 있는 열만 다룬다. | `the_lane_pane_builds_only_its_visible_rows`, `distinct_endpoints_cost_at_most_one_marker_per_screen_column`, `overlapping_windows_keep_their_ends_and_holds_keep_the_top_tooltips`, uc05-steps |
| UI-F11 고침 | 문제 패널은 파일 그룹 머리·세부·툴팁의 전체 문구를 한 번 준비한다. 행을 다시 그리거나 툴팁을 읽을 때 미저장 파일 이름을 다시 모으지 않는다. | `group_header_and_tooltip_reuse_the_saved_input_names`, uc04-problems |
| UI-F12 고침 | 원문 도구 줄의 팩·진단, 탐색기 표시, Steps 눈금, Run 시간·위치, 결과·벤치 사실의 키·값을 준비한 자료에서 그린다. R4의 한국어 다이어그램 Selected, Steps 레일 블록 머리도 스냅샷에서 덩이를 정한다. | `arbitrary_file_notes_do_not_choose_their_own_style`, `an_unknown_running_axis_keeps_its_whole_value_in_the_label`, uc04-source·uc05-steps·uc05-diagram·uc07-debug·uc08-results·uc09-bench |
| UI-F13 고침 | 대화 첨부의 글·폭·구간은 첨부나 언어·배율이 바뀔 때 준비한다. 가로 뷰포트와 교차하는 칩만 만들며 끝으로 이동하면 마지막 칩을 그린다. | `attachment_overflow_paints_a_horizontal_thumb_and_only_the_visible_chips` |

문서 네 쟁점도 판정과 맞췄다. FS-DUT-10과 설계 10장의 벤치 행은 본문 동작과 머리 메뉴를 구분한다. FS-DUT-6과 설명서는 마법사의 실제 검사에 따라 사용자 입력 TCP 주소와 다른 전송의 탐색 결과를 구분한다. UX §2.1.2의 명령 제목은 선택한 화면 언어로 안내하고, 설명서는 성공한 CSV 표의 여덟 열과 반대 방향의 줄 목록을 따로 설명한다.


## 수용 기준별 근거

- 위 표의 이름은 실제 실행한 시험 또는 촬영한 장면이다. 고치기 전 판정 코드에 회귀 시험을 적용해 실패를 확인한 출력은 `target/bb2-fix-ui/red-core.log`, `red-docks.log`, 추가 세로 막대를 떼었을 때 해당 시험들이 실패한 출력은 `red-scrollbars.log`에 있다.
- 장면 도구로 한국어·영어, 어두움·밝음의 기본 96장과 확대·축소 23장을 새로 찍었다. 그 뒤 메뉴 수정분으로 파일·보기 메뉴 전 조건 9장을 다시 찍었다. 최종 갤러리는 `target/uix/shots/index.html`이다. 개별 시각, 크기, PNG 청크 검사값, SHA-256과 갤러리 연결을 확인했다. 목록은 `target/bb2/fix-ui/captures.tsv`에 있다.
- CSV 상세는 영어·한국어 모두 헤더 다음의 첫 레코드를 2로 표시하며 원문의 4줄과 나란히 보인다. DUT는 두 언어·두 테마 모두 값 목록의 머리에서 현재 프로필임을 읽을 수 있다. 파일 메뉴 다섯 그림은 최종 재촬영 후 기준 그림과 같다. 보기 메뉴에서는 CSV 줄의 왕복 키가 사라지고 마지막 항목까지 읽힌다.
- Steps·다이어그램·문제 패널의 기본 및 확대 중앙 영역, 원문·탐색기, Run·결과·벤치에서 대표 그림을 이전과 대조했다. 프로젝트 장면 두 장(영어 밝음, 한국어 어두움)의 중앙 원문은 같은 17줄 선택을 유지한 채 첫 가시 행이 달랐고, 왼쪽 프로젝트 표시는 같았다. 편집 중 재구성, 모든 행이 창에 들어가는 경계, 긴 제안 파일명, 다량의 첨부와 창 밖 요소 수는 동작 시험으로 확인했다.

## 설계 결정과 이유

- 메뉴 폭은 정의·언어·글꼴 변경 때 계산하고 메뉴 스크롤은 분리선이 포함된 실제 행 위치에 맞춘다. 모든 행을 담는 높이가 확보되면 물리 픽셀 반올림만으로 손잡이가 나타나지 않는다.
- 레일 시간 좌표가 같은 칸에 겹치면 끝점과 맨 위 구간의 설명을 보존한다. 대화 첨부는 폭을 백그라운드에서 준비해 화면이 사용할 수 있는 구간만 찾는다. 문제 파일 그룹과 각 뷰의 표시 자료는 변경 시점에 준비한다.
- CSV 형식 고르기와 형식 전환은 다른 동작이므로 명령을 구별했다. 원문 편집기의 선택과 클립보드는 동작을 실행할 때도 현재 값으로 확인한다.

## 의존성과 lock 변경

없음.
