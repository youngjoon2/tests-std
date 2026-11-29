# UIX-B 진행

- 가지 pkg/UIX-B
- 최종 커밋 53f5d707d2f03873040d20d5d2afac3652d0137a
- 기준 ba45f7535aa3cb90cabfab565c0a041be97daf6b
- 핵심 gate FAIL

## 단계와 커밋

- 157a3f89 UIX-B: Group project scripts, commands and DUT profiles in the explorer
- 4ce3a049 UIX-B: Display converted CSV cells, source lines and refusal details
- 3dbc429d UIX-B: Align diagram events and chain labels in a single virtual list
- 407d1ae3 UIX-B: Index DUT roles and bind the selected profile in the explorer
- e10bdb7f UIX-B: Organize slot cards, role timelines and source rows
- 7dfa6503 UIX-B: Group command, run and inspection panel content
- 0a27e38c UIX-B: Merge the shared screen component kit
- f0247b68 UIX-B: Show CSV details and group record exports in the shared kit
- 896032cb UIX-B: Apply kit sections to equipment, authoring and review panels
- 339f4cf1 UIX-B: Render virtual slot cards and distinguish timeline limits from durations
- e4f7e401 UIX-B: Show command source and verify explorer and CSV labels at UI 14
- 24c9d7b5 UIX-B: Size run choices and verify bilingual panel controls
- 2a5e28a0 UIX-B: Verify command and wizard labels and simplify run choice rendering
- c2b6830b UIX-B: Preserve keyboard navigation and wrap bench safety details
- 53f5d707 UIX-B: Supply both export menu titles to the shared menu

## 확인한 것

- 키트 병합은 0a27e38c에서 충돌 없이 끝났다. 탐색기의 공개 연결점은 ExplorerView::bind_context(&workspace_context, cx)다. 현재 프로필, 변경 및 해제를 창 없는 시험으로 확인했다.
- 담당 크레이트 15개의 시험과 Clippy를 실행했다. 실행 설정의 선택 키, CSV 표 전환 뒤 포커스, 벤치 안전 사유 표시와 결과 메뉴의 두 언어를 조립 시험으로도 확인했다.
- 영어·한국어 × One Dark·One Light, 1280×800의 실제 장면 10개, 40장을 g2/target/uix/shots에 두었다. 실행 설정과 벤치 장면 8장은 수정 뒤 다시 찍었다.

## 막힘

- 최종 핵심 gate에서 조립 시험 6개가 실패했다. 실패 위치·사유와 자료 경로는 [보고서](report.md)에 있다.
  - lang::panels::the_diagram_timeline_is_drawn_in_the_window_language
  - start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines
  - start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing
  - start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned
  - surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language
  - test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion
- UIX가 전용 프로젝트·원문·CSV 성공과 거부·DUT 폼, 선택이 들어간 슬롯·다이어그램·팩 장면과 프로필 연결, 형식 띠를 맡는다.
- 모니터의 값·출처·원천은 공통 표시 함수의 한 셀에 있다. 좁은 벤치 패널의 통전 기록부 상태 칩은 공용 부품의 폭을 넘는다.

## 다음

주도 세션은 이미 통합한 2a5e28a0 이후의 커밋을 포함해 UIX를 검증한다. 조립 담당자는 실패한 범위의 시험·장면을 새 화면과 맞춘 뒤 gate를 다시 실행한다. 공통 문서에 반영할 항목과 화면별 그림 파일은 [최종 보고서](report.md)에 있다.
