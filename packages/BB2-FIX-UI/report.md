# BB2-FIX-UI 보고

- rev: 21 | package: BB2-FIX-UI | status: done
- branch: pkg/BB2-FIX-UI | commit: 1ea95dff156ec284f778a59dc33a9dff1233707e | gate: PASS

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

- UI 구현 커밋 `07ed66dfee336996347e4edae8392c9bb27adad7`에 FN을 포함한 main `9965fd4b15ec21e27344701f59f05ae962d170d6`를 `--no-ff`로 병합했다. 충돌은 없었다. 두 가지가 함께 수정한 소스 5개와 문서 4개는 두 부모의 변경과 각각 대조했다. 팩의 로컬 표시·에이전트용 사실, 결과 머리·기록 조회, 문서 탭·파일 핸들에 대한 양쪽 변경이 모두 병합본에 있다.
- FN-F1, FN-F2, UI-F8의 마지막 교차 검토는 `f9b1ff17271dd97497283a1f00b5c8afaebaf96b`에서 PASS였다. 그 커밋은 이번 병합본의 조상이다. [FN 교차 검토](../BB2-FIX-FN/review.md)
- 수정 전 코드에서 회귀 시험 14개의 실패를 확인했다. 추가로 세로 스크롤 막대 연결을 각각 제거하면 검토 파일·팩·DUT 목록 시험 3개가 실패했다. 위 표에 이름을 적은 시험 21개는 모두 최종 gate 로그에서 통과를 확인했다. 긴 제안 파일명, 다량의 첨부, 화면 밖 행의 생성 수와 메뉴·키보드 상호작용은 동작 시험으로 확인했다. [기본 회귀 로그](../../../g1/target/bb2-fix-ui/red-core.log) · [패널 회귀 로그](../../../g1/target/bb2-fix-ui/red-docks.log) · [스크롤 막대 회귀 로그](../../../g1/target/bb2-fix-ui/red-scrollbars.log)
- 병합본의 개발용 장면 창에서 24개 장면을 영어·한국어, 밝은·어두운 테마로 찍었다. 기본 96장과 확대·축소 23장 모두 최종 촬영 로그에 한 번씩 기록됐다. 각 PNG가 촬영 시작 이후에 갱신됐는지 확인하고 파일 크기, 청크 CRC, SHA-256과 갤러리 연결을 검증했다. [최종 갤러리](../../../g1/target/uix/shots/index.html) · [촬영 로그](../../../g1/target/bb2-fix-ui/merged-capture.log) · [그림별 비교](../../../g1/target/bb2/fix-ui/merged/comparison.tsv)
- 한국어 CSV 표에서 선택한 첫 레코드의 상세에 `CSV 2행`과 `4줄`이 함께 보였다. 영어 DUT 폼은 `Profile fields` 머리에 `Current profile`을 한 번 표시했다. 영어 `View` 메뉴의 CSV 항목과 한국어 파일 메뉴의 새 프로젝트 비활성 사유도 확인했다. [CSV 상세](../../../g1/target/uix/shots/uc04-csv-table-ko-light.png) · [DUT 폼](../../../g1/target/uix/shots/uc09-dut-form-en-dark.png) · [보기 메뉴](../../../g1/target/uix/shots/uc02-menu-view-en-dark.png) · [파일 메뉴](../../../g1/target/uix/shots/uc02-menu-ko-dark.png)
- 한국어 문제 패널에는 `5:8`과 `풀리지 않음`이 보였다. 단계와 다이어그램은 같은 24줄과 3초 창을 가리켰다. 영어 확대 디버그에는 중단점 25줄과 가상 시계 840 ms가 보였다. 영어 결과 목록에는 `1 failed`, `2 passed`, `Stopped`가 각각 표시됐다. [문제](../../../g1/target/uix/shots/uc04-problems-ko-dark.png) · [단계](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) · [다이어그램](../../../g1/target/uix/shots/uc05-diagram-ko-dark.png) · [확대 디버그](../../../g1/target/uix/shots/uc07-debug-en-dark-zoom+4.png) · [결과](../../../g1/target/uix/shots/uc08-results-en-dark.png)
- 비교 기준은 병합 직전 UI 구현본이다. 119장 중 118장의 SHA-256이 일치했다. 영어 밝은 테마 프로젝트 장면 한 장은 중앙 편집기의 첫 가시 줄이 1줄에서 7줄로 바뀌었다. 차이 픽셀은 중앙 편집기 안에만 있었고, 선택한 테스트와 커서 위치는 두 그림 모두 `Boot banner and current`, 17줄 1열이었다. [병합 전](../../../g1/target/bb2/fix-ui/merged/premerge/uc03-project-en-light.png) · [병합 후](../../../g1/target/uix/shots/uc03-project-en-light.png)

## 설계 결정과 이유

- 메뉴 폭은 정의·언어·글꼴 변경 때 계산하고 메뉴 스크롤은 분리선이 포함된 실제 행 위치에 맞춘다. 모든 행을 담는 높이가 확보되면 물리 픽셀 반올림만으로 손잡이가 나타나지 않는다.
- 레일 시간 좌표가 같은 칸에 겹치면 끝점과 맨 위 구간의 설명을 보존한다. 대화 첨부는 폭을 백그라운드에서 준비해 화면이 사용할 수 있는 구간만 찾는다. 문제 파일 그룹과 각 뷰의 표시 자료는 변경 시점에 준비한다.
- CSV 형식 고르기와 형식 전환은 다른 동작이므로 명령을 구별했다. 원문 편집기의 선택과 클립보드는 동작을 실행할 때도 현재 값으로 확인한다.

## gate 출력

갱신된 `scope.txt`의 base `9965fd4b15ec21e27344701f59f05ae962d170d6`에서 변경 경로 65개가 허용 범위에 들었다. 기본 병렬 설정으로 핵심 gate를 실행했다. 시험 합계는 통과 3,197개, 실패 0개, 무시 0개다. [전체 gate 로그](../../../g1/target/bb2-fix-ui/merged-gate.log)

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

BB2-FIX-UI의 수용 기준에서 미해결 항목은 없다. FN 교차 검토의 비차단 문서 후속 한 건이 남아 있다. `docs/interfaces/hbstudio.md`는 실행 파일 판정에 `Path::is_file`을 쓴다고 설명하고, 실제 병합 코드는 `HeldPath::is_file`로 열린 핸들을 검사한다. [FN 검토의 후속](../BB2-FIX-FN/review.md#후속)

## 의존성과 lock 변경

없음. 갱신된 base와 비교해 `Cargo.toml`과 `Cargo.lock`에 변경이 없다.

## 리드에게 요청

없음.

REPORT BB2-FIX-UI 1ea95dff156ec284f778a59dc33a9dff1233707e gate=PASS
