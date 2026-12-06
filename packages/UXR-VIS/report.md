# UXR-VIS 보고
- rev: 24 | package: UXR-VIS | status: done
- branch: pkg/UXR-VIS | commit: eee343b006d567d1aa74518f76b90f6263b12c9b | gate: PASS

## 변경 요약

**수정 회차 1**(fix.md, reviewed_commit c97a41a47)

- **F1 고침.** 실행 패널 「더 보기」의 정지와 마지막 실행 다시가 머리 단추와 같은 가용성을 따른다.
  - 쓸 수 없는 동안 두 항목은 꺼져 있고, 단추와 같은 글을 보인다(`쓸 수 없음(이유)`, 상태를 모를 때는 `찾는 중`).
  - 두 항목의 상태는 실행 패널 프레임의 `stop`과 `rerun`에서 온다. 단추와 메뉴가 같은 글을 내도록 `hbs_view_run::action_reason`을 공개했다.
  - 조립의 `available()`도 고쳤다. 패널 더 보기의 꺼진 항목은 이제 모두 제목 메뉴의 꼴 `쓸 수 없음(이유)`로 이유를 보인다.
  - 결과 패널 `more_actions`의 넘친 동작은 처음부터 버튼과 같은 `action_reason`으로 꺼져 있었다. 이번에는 낱말 꼴만 단추·제목 메뉴와 같게 맞췄다.
  - 시험: `hbstudio/tests/lang/commands.rs`의 `the_run_more_menu_gives_stop_and_rerun_the_buttons_reasons`. 실행이 없을 때 머리 단추가 꺼져 있고(`run-stop-unavailable:{이유}`), 더 보기 안의 두 항목이 같은 이유(`menu-note:{이름}:{이유}`)를 보이는지 본다.
  - 계약 문서: `docs/interfaces/hbstudio.md`, `hbs_view_run.md`.

**처음 회차**

맡은 id마다 한 일, 근거, 확인한 시험이나 그림이다.

- **L3, L6, L15, 리뷰 A 3절(목표 1~3).** `hbs_ui::metrics`에 이름 붙은 단계를 두었다.
  - `Height`: Compact 20, Control 24, Bar 28, Wide 32 DIP.
  - `IconSize`: Small 12, Regular 14.
  - `Space`: Hair 2, Tight 4, Gap 8, Inset 12, Wide 16.
  - `KeyWidth`: Short 64, Narrow 88, Wide 128.
  - 값은 UI 14 기준이다. 다른 크기에서는 비례시킨 뒤 정수 DIP로 반올림한다.
  - 버튼, 입력란, 트리·메뉴·팔레트 행, 탭, 머리, 구역 행, 제목 표시줄, 상태 표시줄의 높이 함수는 모두 단계 하나를 가리킨다. 입력란은 버튼 높이다(L6).
  - 뷰 열여섯, 셸, 조립은 간격과 높이를 키트의 이름으로만 쓴다. 기계 검사 `hbs_ui::source_check`를 크레이트마다 단위 시험 `dimension_literals`가 돌린다.
- **L2, L25(목표 4).** 영역의 시작선은 `start_line`(12)이다.
  - 탭 글, 편집기 도구 줄의 경로, 패널 제목, 패널 탭, 빈 상태, 상태 줄, `panel_line`, 거르기 칸이 이 선에 선다.
  - 구역은 `section_stack`의 바깥 틈(4) 안에 둔다. 안쪽 여백 `section_text_inset`은 시작선에서 틈과 테를 뺀 값이라, 머리 글·키·코드가 시작선에 정확히 선다.
  - 트리는 깊이 0에서 펼침표 칸(8) 뒤의 아이콘이나 글이 시작선에 온다. 펼침 칸이 없는 목록은 글이 시작선에서 시작한다(L25).
  - 트리의 키보드 포커스 테는 겹쳐 그려서 자리를 차지하지 않는다.
- **L1(목표 5).** chrome의 코드 글은 본문 크기다.
  - 해당하는 곳: `TruncatedLabel::code()`(옛 `code_label`을 합침), 트리의 코드 라벨, `code_box`, CSV 표의 코드 칸과 그 폭 재기, 입력란(`InputTextStyle::Content` 삭제), 명령 값, 들여다보기 값, 출력 줄.
  - 내용 크기를 그대로 쓰는 「그에 준하는 큰 면」은 셋이다: 원문 편집기, 다이어그램 사슬 열, 변경 비교 줄.
  - 큰 면의 compact 행은 내용 한 줄이 더 높으면 그만큼 자란다.
- **L26(목표 6).** 글 단추의 좌우 안쪽 여백은 견본 `.b`의 0.75 rem(`button_padding`, UI 14에서 10.5)이다. 나뉜 고르기의 칸은 Gap, 상태 항목은 Tight다.
- **L4(목표 7).** 빈 상태는 `UiStyle::empty_state(words)` 한 꼴이다: 흐린 본문 글, 아이콘 없음, 위쪽 시작선.
  - 트리·목록·표의 빈 글, 탐색의 「열린 폴더 없음」「찾는 중」, 실행 패널의 출력과 들여다보기의 빈 글이 이 꼴이다.
  - 「열린 폴더 없음」 아래에 [폴더 열기…] 단추를 두었다. `ExplorerEvent::OpenFolderRequested`를 거쳐 조립의 폴더 고르기가 열린다.
- **L5(목표 7).** 구역은 닫힌 묶음 한 문법이다.
  - 상자로 그릴 때는 `section`, `section_with_hint`, `section_with_info`를 쓴다.
  - 가상 목록 안에서는 `section_list_row(content, first, last)`가 옆선, 첫 행의 윗선, 마지막 행의 아랫선을 그린다. 명령 패널의 목록과 팩 상세가 쓴다.
  - 팩 상세의 바깥 상자(구역 안의 구역)는 머리 띠로 바꿨다.
- **L9(목표 7).** 실행 요약 열을 정돈했다.
  - 구역은 `section_stack` 안에 둔다(견본의 안쪽 여백과 구역 사이 틈).
  - 아래 줄들은 `status_line`이다.
  - 같은 축의 위치는 키 하나에 값 줄을 쌓는다.
  - 키 칸은 Short, 열 폭은 견본의 39%다.
  - 들여다보기 표의 행 가로선을 빼서 두 열의 가로선이 엇갈리지 않는다.
- **L10(목표 7).** 결과 패널의 위쪽을 정리했다.
  - 머리에는 실패만 보기, 이전·다음 실패, 내보내기만 남겼다.
  - 기록 걷기 단추는 위치 글과 한 띠(`results-walk-band`)다.
  - 상태 줄 셋은 `status_line`으로 한 자리에 쌓인다.
  - `more_actions`가 머리의 동작 전부와 원본 줄, 삭제를 든다. 없앤 동작은 없다.
- **L16(목표 7).** `StatusTone::Neutral`(흐린 글 색)을 더했다. 실행 머리의 쉬는 상태 칩이 이 색이다. 낱말과 아이콘은 그대로다(ADR 0052 결정 5).
- **L14(목표 8).** 트리, 목록, 표의 선택 바탕은 늘 그린다. `border.focused` 선은 포커스를 가진 부품에서만 그린다.
- **L11(목표 9).** 패널 머리는 가로로 스크롤하지 않는다.
  - 셸의 도구 칸은 `overflow_hidden`이다. 키트 `header_tools()`는 Control 높이의 감기는 줄이라, 들지 않는 컨트롤은 숨은 둘째 줄로 통째로 넘어간다.
  - 도구 줄은 상태를 앞에, 동작을 뒤에 둔다. 실행 머리를 이 순서로 바꿨다.
  - 넘친 동작은 더 보기에도 있다. 결과는 `more_actions`, 실행은 디버그 메뉴의 명령(`header_menu`)과 정지·마지막 실행 다시다.
  - 상태 표시줄의 DUT·벤치·대상은 `Button::shrink_label()`로 이름을 먼저 줄인다(전체 이름은 툴팁). 스크롤은 마지막 수단이다. 「안전 상태로」는 첫 자리 그대로다.
- **L12(목표 10).** 저장한 배치가 없으면 왼쪽만 열린다.
  - 오른쪽, 아래, 보조는 닫히고, 활성 패널과 크기는 기억한다.
  - 실행이 시작되면 아래가 실행·디버그로 열린다(기존 `show_run_panel`).
  - 저장한 배치는 그대로 되살린다.
  - `ux.md` 1절은 고치지 않았다(UXR-C1의 몫).
- **L28(목표 11).** 환영 열을 페이지의 세로·가로 가운데에 놓았다.
  - 동작 행 끝에 유효 키 표(사용자 키 파일 반영)의 키를 보인다(`WelcomeView::set_keys`, 조립의 `show_keys`).
  - 예제 열기는 명령이 없어 키 칸이 빈다.
- **L8(목표 12).** 진단을 자기 층 요약 아래(깊이 2)에 넣었다.
  - 이 쪽을 고른 까닭: 층 요약을 파일 행 한 줄로 올리면 세 층의 「쓸 수 없음(이유)」가 한 줄에 겹쳐, 좁은 패널에서 이유가 줄임표 뒤로 숨는다. 자기 층 아래에 두면 층마다 이유가 제 줄에 온전히 남는다.
  - 0건인 층도 그대로 보인다. 진단 행은 모두 같은 깊이와 같은 위치 칸이라 글 시작선이 한 줄이다. 행 id는 그대로다.
- **L13.** 들여다보기 표는 고정 열이다: 읽기 128, 출처 80, 원천 88, 시계 88 DIP. 값 열이 남는 폭(최소 64)을 갖는다. 값을 재지 않으므로 그리기 안의 글 재기도 없어졌다.
- **L17.** 창 닫기는 포인터가 올라가면 `error` 바탕과 대비 그림이 된다. 그림은 작은 아이콘 단계, 폭은 40이다.
- **L18.** 고정 탭 뒤의 첫 문서 탭 시작에 `border` 색 선을 긋는다.
- **L19.** 상태 표시줄에서 아래 패널 무리와 오른쪽·보조 패널 무리 사이에 무리 구분선과 틈을 두었다.
- **L20.** 패널 머리 제목은 글 색(`text`)의 굵은 보조 단계, 부제는 흐린 색이다. 대문자가 없는 한국어에서도 제목이 부제보다 약하지 않다.
- **L21.** 정보 표시 (i)의 자리는 하나다: 구역 머리 글 뒤 `section_info_gap` 거리, 머리 줄의 세로 가운데(`section_with_info`, `info_mark`). 벤치가 이 자리를 쓰고, CSV 상세의 슬롯은 머리 끝의 힌트 자리로 옮겼다.
- **L22.** 스크롤 막대의 잡는 폭은 12, 막대는 8이다. 막대는 잡는 폭의 가운데라 가장자리에서 2 DIP 떨어져 구분선과 겹치지 않는다.
- **L23.** 깊이마다 16 DIP를 들여 쓴다(참고서 2.7의 1.25 rem을 4 DIP 격자에 맞춘 값). 깊이 d인 행은 조상 펼침표 아래에 안내선 d개를 긋는다.

## 수용 기준별 근거
1. **단계와 리터럴 검사.**
   - 단계 시험: `hbs_ui/src/metrics.rs`의 `heights_are_four_whole_steps_at_least_four_dip_apart`, `icons_are_two_whole_steps`, `spacing_is_five_steps_of_one_grid`. 단계 수, UI 12~24의 정수 DIP, 이웃 높이 차 4 이상, 역할마다 단계임을 본다.
   - 리터럴 검사: 뷰 열여섯, 셸, 조립의 단위 시험 `dimension_literals`가 핵심 gate의 시험 단계에서 돈다. 검사 자체의 시험은 `hbs_ui/src/source_check.rs`의 `literal_dimensions_are_found_and_names_pass`다.
   - 변이 확인: `hbs_view_welcome`의 `.p(style.metrics.gap(Space::Wide))`를 `.p(style.metrics.scaled_px(16.))`로 되돌리니 `the_welcome_page_writes_no_spacing_or_height_of_its_own`이 `Finding { file: "src/lib.rs", line: 334, text: "scaled_px(16.)" }`로 실패했다. 원래대로 되돌렸다.
   - 예외는 각 시험의 목록에 이유와 함께 있다(아래 「설계 결정과 이유」의 표).
2. **창 없는 시험(치수와 좌표).**
   - 시작선: `hbs_ui/src/surface.rs`의 `panel_parts_start_on_the_start_line_at_every_size`, 셸 머리 시험(제목 12), 벤치·명령·설정·결과 이력·트리 시험.
   - 같은 줄의 입력란과 단추 높이, chrome 코드 글 크기: `a_field_and_its_button_share_a_height_and_chrome_code_is_body_size`.
   - 포커스 없는 패널에 포커스 선 없음: `hbs_ui/src/tree.rs`의 `only_the_focused_tree_draws_the_focus_line_of_its_selection`.
   - 문제 트리의 깊이: `hbs_view_problems/tests/problems/fu3.rs`, `tests/problems/mod.rs`.
   - 들여다보기 열: `hbs_view_run/tests/run/fx_live.rs`의 `the_readings_columns_stay_put_when_a_value_grows`.
   - 창 닫기의 포인터: `hbs_shell/src/shell_tests.rs`의 `the_close_button_shows_the_pointer_in_the_error_colour`.
   - 탭 경계: `hbs_ui/tests/tabs/mod.rs`의 `a_line_parts_the_fixed_tabs_from_the_documents`.
   - 안내선: `hbs_ui/src/tree.rs`의 `deep_rows_draw_one_guide_per_ancestor`.
3. **화면 문법 셋.**
   - 탐색의 빈 상태와 폴더 열기: `hbstudio/tests/start/launch.rs`의 `the_empty_explorer_offers_to_open_a_folder`(시스템 폴더 창이 열린다).
   - 구역 묶음: `hbs_ui/src/surface.rs`의 `a_section_in_a_list_closes_its_sides_and_its_ends`.
   - 결과의 걷기 띠: `hbs_view_results/tests/results/fx_ui3.rs`.
   - 벤치의 (i) 자리: `hbs_view_bench/tests/panel/mod.rs`.
   - 명령, 들여다보기, 출력, 실행 요약, 팩 상세가 키트 부품을 쓰는 것은 코드에만 있고 화면마다 보는 시험은 없다(아래 「확인하지 못한 것」).
4. **넘침.** `hbs_shell`의 `zoomed_toolbar_keeps_the_status_and_more_inside_its_own_dock`가 UI 12와 18에서 본다.
   - 머리에 스크롤 손잡이가 없다(구조에서 지웠다).
   - 상태는 머리 시작에 남는다.
   - 넘친 동작은 숨은 둘째 줄에 있고 눌리지 않는다.
   - 더 보기 항목은 결과·실행 모두 코드로 보탰다. 「안전 상태로」는 기존 시험이 본다.
   - 가장 좁은 패널 × +4 × 두 언어를 패널마다 도는 시험은 없다.
5. **처음 화면의 세 시험.**
   - 배치 없는 창과 되살림: `hbstudio/tests/start/launch.rs`의 `a_first_window_opens_the_left_only_and_a_saved_layout_comes_back_whole`. 같은 파일의 시작 시험 셋도 새 기본 배치(`studio_default_layout`)로 고쳤다.
   - 실행이 아래를 엶: `hbstudio/tests/fx_newprj/mod.rs`. 실행 전 아래가 닫혀 있고, 실행 뒤 열리며 실행 패널이 활성이다.
6. **환영의 키.** `hbstudio/tests/key_g1/welcome.rs`의 `the_welcome_rows_end_in_the_keys_of_the_table_in_force`. 기본 표에서는 Ctrl+K Ctrl+O이고, 키 파일로 Ctrl+Alt+O로 옮기면 행의 키도 바뀐다.
7. **정직성.** 지운 낱말, 이유, 출처·원천·시계 표시는 없다. 자리를 옮긴 것은 아래이고, 각각 본 시험을 함께 적는다.
   - 결과의 걷기 단추를 띠로: `fx_ui3.rs`.
   - 실행 머리의 상태를 앞으로: 실행 패널 시험 전부.
   - 문제의 진단을 층 아래로: 문제 시험 둘.
   - 상태 표시줄 고르기 이름의 줄임(전체는 툴팁): 셸 시험.
   - 들여다보기 값의 줄임(전체는 툴팁): `fx_live.rs`.
   - CSV 슬롯을 머리 끝으로: `hbs_view_source` 시험.
   - 낱말과 이유를 보는 기존 시험이 모두 통과한다(gate).
8. **그림.** 찍지 못했다. 장면 도구(`capture.ps1`)가 고치기 전(base)과 고친 뒤 모두 `Capture requires a Size { 1400px × 860px } viewport, got Size { 644px × 492px }`로 멈췄다. 이 PC의 화면이 그 크기의 창을 주지 않는다. 띄운 창은 남지 않았고 `target\uix\shots\`에 그림이 없다. 그 몫은 위 2~6의 창 없는 시험이 맡는다.
9. **핵심 gate.** PASS(아래).

## 설계 결정과 이유
- **높이 20/24/28/32.** 4 DIP 격자다(ux.md 9절의 공개 Zed 원칙). 옛 값 18.9~33.6이 가장 가까운 단계로 모이고, 탭·목록 행 28(2 rem)과 맞는다. 트리 행은 22.4에서 24가 됐다.
- **간격 2/4/8/12/16.** 4 DIP 격자와 그 반 칸이다. 2는 메뉴 막대 항목 간격(요구)과 붙은 항목 사이에 쓴다.
- **글 단추 여백 0.75 rem.** 목표 6이 견본 값을 요구해서 격자 밖의 유일한 값으로 두었다. 나뉜 고르기는 Gap으로 두었는데, 설정의 깊이 선택이 +4에서 한 줄에 들게 하려는 것이다.
- **시작선 12.** 가운데 탭의 요구 12, 견본 도구 줄 12와 같다. 구역 안쪽 여백은 시작선에서 틈과 테를 빼서 정한다.
- **펼침표 칸 8.** 12 DIP 그림을 칸 가운데에 두고(잉크가 좁아 칸 밖으로 보이지 않는다), 행 간격 4 뒤에서 아이콘이 시작선에 선다.
- **머리의 넘침.** 셸은 패널이 준 도구 뷰의 속을 모른다. 그래서 키트의 감기는 줄로 들지 않는 컨트롤을 통째로 숨기고, 동작은 더 보기에 두는 쪽을 골랐다. 상태가 앞이라 숨는 것은 늘 동작이다.
- **처음 화면.** 조립이 정하는 Studio 배치만 바꿨다. 셸의 `LayoutState::default()`는 그대로다.
- **패널 머리의 제목–부제 간격.** 4로 두었다. 기본 왼쪽 도크(270)에 프로젝트 부제가 다 드는 기존 시험 때문이다.

남은 이름 붙은 치수(검사의 예외이고, 간격이나 행 높이가 아니다):

| 크레이트 | 이름 | 무엇 |
|---|---|---|
| hbs_shell | WINDOW_BUTTON_WIDTH, CLIP_TOLERANCE | 창 단추 폭(견본 `.wctl`), 상태 표시줄 스크롤의 반올림 허용치 |
| hbs_view_welcome | WELCOME_WIDTH, WELCOME_TITLE_REM | 열의 최대 폭(견본), 제목 글자 크기 1.6 rem |
| hbs_view_bench | APPROVAL_LIST_HEIGHT, CONNECTION_LIST_HEIGHT_REM, SETUP_WIDTH, SETUP_HEIGHT_REM | 목록 높이, 설정 창의 폭과 최대 높이 |
| hbs_view_diagram | DASH, DASH_PITCH, END_TICK, SAMPLE_WIDTH, SAMPLE_HEIGHT, WINDOW_BAR, LEGEND_BASIS, DETAIL_WIDTH_REM, SECTION_BASIS | 표지의 모양, 감기는 폭, 상세 열 폭 |
| hbs_view_dut | MEASURE_SLACK | 잰 키 칸의 반올림 여유 1 DIP |
| hbs_view_monitor | FIELD_MIN_WIDTH, FIELD_MAX_WIDTH, TABLE_MIN_WIDTH_REM | 수동 칸 폭, 읽기 표의 최소 폭 |
| hbs_view_packs | LIST_BASIS, LIST_MIN_HEIGHT, DETAILS_BASIS, DETAILS_MIN_HEIGHT, ID_FIELD_BASIS, ID_FIELD_MIN_WIDTH | 감기는 폭과 최소 높이, id 칸 폭 |
| hbs_view_results | HISTORY_WIDTH | 이력 열 폭(견본 330) |
| hbs_view_run | PROFILE_NAME_MIN_WIDTH, SUMMARY_MIN_WIDTH, SUMMARY_MAX_WIDTH_REM, LIST_HEIGHT, DIALOG_WIDTH_REM, DIALOG_HEIGHT_REM, DIALOG_CHROME_REM, READING_WIDTH, ORIGIN_WIDTH, SOURCE_WIDTH, CLOCK_WIDTH, VALUE_MIN_WIDTH | 열·칸 폭, 목록·대화상자 크기, 들여다보기 고정 열 |
| hbs_view_settings | LANGUAGE_CODE_INSET_REM, FONT_SIZE_FIELD_REM, LANGUAGE_FIELD_WIDTH, PATH_FIELD_MIN_REM, PATH_ACTIONS_MIN_REM, LEFT_COLUMN_WIDTH, RECORDER_WIDTH_REM | 칸 폭, 분류 열 폭, 키 기록 창 폭 |
| hbs_view_source | NOTE_BASIS_REM, PATH_LEAST_REM, SCOPE_LEAST_REM, INITIAL_REM, PACK_NAME_MOST_REM, INDICATOR_MOST_REM, PATH_LINE_REM | 도구 줄의 글 폭(J86)과 경로 줄 상자 |
| hbs_view_steps | CARD_HEIGHT_REM, CHIP_REM, VALUE_BASIS, PREVIEW_TRACK_REM, WAIT_INSET_X, WAIT_INSET_Y, DASH, DASH_PITCH, TICK_START, TICK_PITCH, TICK_WIDTH, READING_RISE, READING_BAR, HOLD_TICK, WATCH_RISE, WATCH_BAR, INSIDE_BAR, TICK_RISE, CURSOR_BAR, LIMIT_BOX, END_MARK, END_READ_WIDTH | 카드 높이, 칩 폭, 값 폭, 미리보기와 Timeline 표지의 모양 |

키트 안에 남은 요구 값은 넷이다: 메뉴 막대 머리의 좌우 9 DIP(ux.md 9절 요구), 문서 탭 안쪽 여백 12/10(요구), 콤보박스의 세 줄 후보 행, 토글 스위치.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_shell, hbs_ui, hbs_view_bench, hbs_view_command, hbs_view_conversation, hbs_view_diagram, hbs_view_dut, hbs_view_explorer, hbs_view_monitor, hbs_view_packs, hbs_view_problems, hbs_view_results, hbs_view_review, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_view_welcome, hbstudio]; crate entries []; readers of changed files [hbs_view_explorer (docs/interfaces/hbs_view_explorer.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md), hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbs_workspace (docs/interfaces/hbs_ui.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 19 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2695 file(s) from 86 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 553 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **문제 패널의 프로젝트 전체 행(`project_rows.rs`).** 층 요약과 진단이 여전히 형제다. 리뷰 L8의 사진은 열린 문서의 트리라 그쪽만 바꿨다.
- **명령 패널의 「선택 없음」「명령 줄 아님」.** 아이콘 붙은 상태 표시(`StatusLabel`)로 두었다. 빈 상태 꼴(아이콘 없음)로 바꾸면 상태 아이콘이 사라진다.
- **기록 재생 중의 머리 동작.** 디버그 메뉴에 없을 수 있다.
- **넘침 시험의 범위.** 셸의 견본 도구로 UI 12와 18만 본다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/spec/ux.md` 9절 「간격과 모양」의 [출발점] 문단**을 다음으로 바꾼다:
  > 간격은 4 DIP 격자의 이름 붙은 다섯 단계다: 2, 4, 8, 12, 16 DIP(UI 14). 행과 컨트롤의 높이는 네 단계 20, 24, 28, 32 DIP이고 이웃 단계는 4 DIP 떨어진다(입력란과 버튼은 24, 탭·패널 머리·구역 머리·목록 행은 28, 제목 표시줄·구역의 키·값 행은 32, 상태 표시줄의 항목은 20). 아이콘은 12(글 옆)와 14(아이콘 단추) 둘이다. 키 칸 폭은 64, 88, 128이다. 영역의 시작선은 12 DIP이고 탭 글, 경로, 패널 제목, 구역 글, 빈 상태 글이 그 선에 선다. 글 단추의 좌우 안쪽 여백은 견본의 0.75 rem이다. 단계는 UI 크기에 비례하고 정수 DIP로 반올림한다. 선은 1 DIP다. 들여쓰기는 깊이마다 16 DIP이고 깊이마다 안내선이 있다.
- **같은 절 토큰 대응의 「키보드 포커스」 행:**
  > 고른 행은 선택 바탕을 쓰고, 1px `border.focused` 선은 포커스를 가진 부품에서만 그린다.
- **같은 절 「글자」에 덧붙임:**
  > 패널·구역·표·코드 상자·입력란의 코드 글은 본문 크기다. 내용 크기는 원문 편집기, 다이어그램 사슬, 변경 비교 줄에만 쓴다. 쉬는 상태와 없음 상태는 흐린 글 색이다.
- **`docs/spec/ux.md` 1절의 처음 화면 [출발점].** UXR-C1의 몫이다: 왼쪽만 열리고, 실행을 시작하면 아래가 열린다.
- **`docs/spec/functional-spec.md`에 더할 기능:** 탐색 빈 상태의 [폴더 열기…], 환영 행의 키, 처음 화면, 문제 트리의 층 아래 진단, 결과의 걷기 띠와 더 보기, 들여다보기 고정 열, 창 닫기의 포인터 상태, 상태 표시줄 이름 줄임.
- **`docs/architecture/code-map/app.md`에 더할 것:** `hbs_ui/src/source_check.rs`, `metrics.rs`의 단계 열거, `surface.rs`의 새 부품(`empty_state`, `status_line`, `section_stack`, `section_list_row`, `section_with_info`, `info_mark`, `header_tools`).
- **`tools/README.md` 또는 `quality-rules.md`:** 뷰·셸의 리터럴 검사가 gate 정책이 아니라 크레이트의 단위 시험이라는 사실을 적는다. 정책 단계로 옮길지는 주도 세션이 판단한다.

## 리드에게 요청
- 손대지 않은 물결 2의 몫: 보조 글 10.92 px(리뷰 A 3절), L7, L24, L27.
- 탐색 빈 상태의 단추에 환영의 「폴더 열기…」/「Open folder…」를 그대로 썼다. 같은 낱말이 맞는지 언어 꾸러미가 봐 주면 좋다.
- 문제 패널의 프로젝트 행과 명령 패널의 상태 표시를 같은 문법으로 맞출지 판단해 주길 바란다.
- 장면 그림은 화면이 1400×860 창을 주는 PC에서 찍거나 소유자 확인으로 넘겨야 한다.

## 확인하지 못한 것
- **그림.** 위 수용 기준 8대로 고치기 전과 뒤 모두 찍지 못했다.
- **L20.** 제목과 부제의 무게를 보는 시험이 없다. 코드의 색과 굵기만 있다.
- **화면마다 키트 부품을 쓰는지.** 명령, 들여다보기, 출력, 실행 요약, 팩 상세는 하나하나 보는 시험이 없다.
- **넘침.** 가장 좁은 너비 × +4 × 두 언어를 실제 패널마다 도는 확인은 하지 않았다.
