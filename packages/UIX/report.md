# UIX 보고

- rev: 20 | package: UIX | status: done
- branch: pkg/UIX | commit: f3ccf398e38606d93f81f42dda9feaa55ab43d5d | gate: PASS

## 변경 요약

### 소유자 검토 비교표 189줄

| 비교 줄 | 판정 | 반영 내용 | 구현·시험 근거 |
|---|---|---|---|
| A1 | 고침 | 꺼진 메뉴 이름과 오른쪽 사유를 분리하고 사유가 키 자리를 쓴다. | [hbs_ui/src/menu.rs](../../../g1/crates/hbs_ui/src/menu.rs) · `MenuEntry::right_text` |
| A2 | 고침 | 팝업 위아래 여백과 행 사이의 독립 구분선을 그린다. | [hbs_ui/src/menu.rs](../../../g1/crates/hbs_ui/src/menu.rs) · `67c0e5c5` |
| A3 | 고침 | 포인터로 펼친 메뉴의 첫 행을 자동 강조하지 않고 키보드 이동에는 선택을 표시한다. | [hbs_ui/src/menu.rs](../../../g1/crates/hbs_ui/src/menu.rs) · `67c0e5c5` |
| A4 | 고침 | 영역 토글 다섯은 팔레트에 보존하고 View 메뉴에는 확대·축소·원래 크기를 둔다. | [hbstudio/src/assembly_menu.rs](../../../g1/crates/hbstudio/src/assembly_menu.rs) · [tests/start/zoom.rs](../../../g1/crates/hbstudio/tests/start/zoom.rs) |
| A5 | 판정 유지(J30) | Help에는 키 목록과 앱 정보 두 명령을 둔다. | `owner-review J30` · [hbstudio/src/assembly_menu.rs](../../../g1/crates/hbstudio/src/assembly_menu.rs) |
| A6 | 고침 | 창 제목에서 프로젝트와 열린 문서를 긴 대시(—)로 잇는다. | [hbs_shell/src/shell.rs](../../../g1/crates/hbs_shell/src/shell.rs) · [hbstudio/tests/fx_ui1b/chrome.rs](../../../g1/crates/hbstudio/tests/fx_ui1b/chrome.rs) |
| A7 | 고침 | 제목 막대 높이 2.15rem, 창 단추 폭 2.9rem과 흐린 아이콘 색을 적용한다. | [hbs_shell/src/layout.rs](../../../g1/crates/hbs_shell/src/layout.rs) · [shell.rs](../../../g1/crates/hbs_shell/src/shell.rs) |
| A8 | 고침 | 활성 여부에 관계없이 제목 막대에 테마의 TitleBarBackground를 쓴다. | [hbs_shell/src/shell.rs](../../../g1/crates/hbs_shell/src/shell.rs) · `ShellFrame::title_token` |
| A9 | 고침 | 패널 머리에 자간을 둔 제목·대상 부제·도구·더 보기를 한 줄로 조립한다. | [hbs_shell/tests/panels/mod.rs](../../../g1/crates/hbs_shell/tests/panels/mod.rs) · [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) |
| A10 | 고침 | Tests/Folders는 Project 머리에 두고 태그 거르기는 Folders에서만 노출한다. | `ExplorerView::header_tools` · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| A11 | 고침 | 트리 머리는 꺾쇠·보조 굵은 제목·설명 아이콘·오른쪽 개수·위아래 선을 함께 그린다. | [hbs_ui/src/tree.rs](../../../g1/crates/hbs_ui/src/tree.rs) · `section_count_and_file_badge_paint_with_their_declared_text_roles` |
| A12 | 고침 | 가운데 문서 탭에 세로 경계를 두고 활성 탭은 편집기 바탕, 비활성 글은 흐린 색으로 표시한다. | [hbs_ui/src/tabs.rs](../../../g1/crates/hbs_ui/src/tabs.rs) · `67c0e5c5` |
| A13 | 고침 | 키보드 포커스 이동으로 선택한 영역에만 포커스 테를 그린다. | [hbs_ui/src/focus.rs](../../../g1/crates/hbs_ui/src/focus.rs) · `last_input_was_keyboard` |
| A14 | 고침 | 영역 사이에 1 DIP 선을 쓰고 레이아웃·드래그 치수를 그 위치에 맞춘다. | [hbs_shell/src/layout.rs](../../../g1/crates/hbs_shell/src/layout.rs) · [shell_tests.rs](../../../g1/crates/hbs_shell/src/shell_tests.rs) |
| A15 | 고침 | 경로·캐럿의 테스트, 진단·팩, 보기 전환과 실행(F4)을 문서 도구 줄에 연결한다. | [hbstudio/src/assembly_tabs.rs](../../../g1/crates/hbstudio/src/assembly_tabs.rs) · [hbs_shell/tests/subviews/mod.rs](../../../g1/crates/hbs_shell/tests/subviews/mod.rs) |
| A16 | 고침 | 심각도별 수와 팩 상태는 테 없는 표시를 쓰고 긴 상태와 설명은 도구 설명에 보존한다. | [hbs_view_source/src/view.rs](../../../g1/crates/hbs_view_source/src/view.rs) · `01bc6042` |
| A17 | 고침 | 나뉜 고르기는 1.55rem 높이와 세로 구분선을 쓰고 고른 글과 바탕을 구별한다. | [hbs_ui/src/surface.rs](../../../g1/crates/hbs_ui/src/surface.rs) · [metrics.rs](../../../g1/crates/hbs_ui/src/metrics.rs) |
| A18 | 고침 | 오류·경고 SVG에 심각도 색을 직접 지정해 수와 아이콘을 함께 그린다. | `Icon::draw_status` · `status_diagnostic_svgs_supply_an_explicit_severity_color_at_the_compact_size` |
| A19 | 고침 | 상태 표시줄 Bench가 Lucide monitor.svg를 사용한다. 아이콘 원본과 지문을 맞췄다. | [hbs_ui/src/icons.rs](../../../g1/crates/hbs_ui/src/icons.rs) · `67c0e5c5` |
| A20 | 고침 | Outline·Results·오류에 각각 list, clipboard-check, circle-x SVG를 쓴다. | [hbs_ui/src/icons.rs](../../../g1/crates/hbs_ui/src/icons.rs) · `Lucide 자산 시험` |
| A21 | 고침 | 패널 상태 단추의 선택은 작은 아이콘의 강조색으로 보이고 포커스·누르기는 그대로 동작한다. | [hbs_shell/src/shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) · [hbs_ui/src/button.rs](../../../g1/crates/hbs_ui/src/button.rs) |
| A22 | 고침 | 상태 표시줄을 1.75rem로 줄이고 동작 무리 사이에 세로 구분선을 둔다. | [hbs_shell/src/layout.rs](../../../g1/crates/hbs_shell/src/layout.rs) · [shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) |
| A23 | 고침 | 실행 중에도 DUT·Bench·Target 선택값은 짧게 보이고 잠긴 이유는 툴팁에 둔다. | [hbs_shell/src/shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) · [hbstudio/tests/fx_safe/status_bar.rs](../../../g1/crates/hbstudio/tests/fx_safe/status_bar.rs) |
| A24 | 고침 | 대화상자·팔레트는 탭 줄 아래에서 열리고 뒤에 불투명도 0.28의 막을 그린다. | [hbs_ui/src/modal.rs](../../../g1/crates/hbs_ui/src/modal.rs) · [tests/modal/mod.rs](../../../g1/crates/hbs_ui/tests/modal/mod.rs) |
| A25 | 고침 | 팔레트 질의 칸에 돋보기를 두고 입력 사각 테를 아래 구분선으로 바꿨다. | [hbs_ui/src/picker.rs](../../../g1/crates/hbs_ui/src/picker.rs) · `TextInput::as_picker_query` |
| A26 | 고침 | 팔레트에서 꺼진 명령은 키 대신 오른쪽에 보조 크기로 이유를 표시한다. | [hbs_ui/src/picker.rs](../../../g1/crates/hbs_ui/src/picker.rs) · [tests/picker/mod.rs](../../../g1/crates/hbs_ui/tests/picker/mod.rs) |
| A27 | 고침 | 연속 일치 결과는 등록 순서를 유지하며 연속 일치가 없을 때 흩어진 글자 일치를 표시한다. | [hbs_shell/src/shell_palette.rs](../../../g1/crates/hbs_shell/src/shell_palette.rs) · `contiguous_matches_keep_registration_order_and_scattered_matches_fill_an_empty_search` |
| A28 | 고침 | 팔레트 기본 폭은 UI 14에서 620 DIP, 행은 25 DIP이며 좁은 창에서는 폭을 제한한다. | [hbs_shell/src/shell_palette.rs](../../../g1/crates/hbs_shell/src/shell_palette.rs) · [hbs_ui/src/metrics.rs](../../../g1/crates/hbs_ui/src/metrics.rs) |
| A29 | 고침 | 실행·벤치 설정과 팩 설치는 머리·닫기/Esc·내용·상태/동작 바닥을 가진 공통 대화상자를 쓴다. | [hbs_ui/tests/modal/mod.rs](../../../g1/crates/hbs_ui/tests/modal/mod.rs) · [hbs_view_bench/src/setup.rs](../../../g1/crates/hbs_view_bench/src/setup.rs) |
| A30 | 고침 | 독립 설정 창은 기준 820×520으로 열며 제목·닫기와 실제 벤치 상태·기본값 바닥을 그린다. | [hbstudio/src/assembly_window.rs](../../../g1/crates/hbstudio/src/assembly_window.rs) · [hbs_view_settings/tests/settings/writes.rs](../../../g1/crates/hbs_view_settings/tests/settings/writes.rs) |
| A31 | 고침 | 찾기에 돋보기, 범주에 왼쪽 정렬과 선택 배경·테를 적용했다. | [hbs_view_settings/src/view.rs](../../../g1/crates/hbs_view_settings/src/view.rs) · `7f44e5ad` |
| A32 | 고침 | 설정 언어는 170 DIP 콤보에 언어 이름·코드를 표시한다. 키트 꺾쇠를 눌러 목록을 열고 닫는다. | [hbs_view_settings/src/view.rs](../../../g1/crates/hbs_view_settings/src/view.rs) · [hbs_ui/src/combobox_tests.rs](../../../g1/crates/hbs_ui/src/combobox_tests.rs) |
| A33 | 고침 | 글자 크기 행의 −·값·+는 유효 범위에서만 바뀌고 직접 입력·키보드 이동도 유지한다. | [hbs_view_settings/tests/settings/writes.rs](../../../g1/crates/hbs_view_settings/tests/settings/writes.rs) · `font_size_tab_order_decrements_edits_increments_and_resets` |
| A34 | 고침 | Reset은 저장값도 유효 기본값이면 꺼지고 잘못된 원문은 지워 복구할 수 있다. | [hbs_view_settings/tests/settings/writes.rs](../../../g1/crates/hbs_view_settings/tests/settings/writes.rs) · `a_stored_default_disables_reset_while_a_corrupt_value_stays_repairable` |
| A35 | 고정 어휘 유지 | 항목 이름과 도움말은 설정 계약 11절의 영어·한국어 문구를 사용한다. | [hbs_view_settings/src/text.rs](../../../g1/crates/hbs_view_settings/src/text.rs) · [tests/surface/text.rs](../../../g1/crates/hbs_view_settings/tests/surface/text.rs) |
| A36 | 고침 | 환영 화면의 네 실행 항목에 실행·폴더·벤치 모니터·폴더 아이콘을 대응한다. | [hbs_view_welcome/src/lib.rs](../../../g1/crates/hbs_view_welcome/src/lib.rs) · `d2e53c86` |
| A37 | 고침 | 새 프로젝트·벤치 설정·폴더 열기에 메뉴와 같은 말줄임표를 붙인다. | [hbs_view_welcome/src/lib.rs](../../../g1/crates/hbs_view_welcome/src/lib.rs) · `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` |
| A38 | 고침 | START·RECENT FOLDERS 머리에 공통 semibold와 0.06em 자간을 쓴다. | [hbs_view_welcome/src/lib.rs](../../../g1/crates/hbs_view_welcome/src/lib.rs) · [hbs_ui/src/label_text.rs](../../../g1/crates/hbs_ui/src/label_text.rs) |
| A39 | 고침 | 패널 본문 줄에 좌우 10 DIP를 두고 키·값 상세에서 이름 열과 값의 시작점을 맞췄다. | `UiStyle::panel_line` · `section_rows_keep_the_requested_label_width_and_room_for_narrow_values` |
| A40 | 고침 | 패널의 가상 목록이 영역의 PanelBackground를 사용한다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · [hbs_shell/src/shell.rs](../../../g1/crates/hbs_shell/src/shell.rs) |
| A41 | 고침 | 선택 행·카드에 어두운 #2c3a52, 밝은 #dfe3fa와 1 DIP 테를 적용하고 호버 때 유지한다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · `selected_band_and_outline_survive_pointer_hover_in_both_themes` |
| A42 | 고침 | 공통 글·아이콘 단추 높이는 1.7rem이다. 크기 설정을 바꾸어도 같은 비율을 적용한다. | `UiMetrics::button_height` · [hbs_ui/src/metrics.rs](../../../g1/crates/hbs_ui/src/metrics.rs) |
| A43 | 고침 | 편집기 번호 칸에 최소 56 DIP와 번호·코드 사이 14 DIP를 두고 중단점 레인은 보존한다. | [hbs_ui/src/editor/element.rs](../../../g1/crates/hbs_ui/src/editor/element.rs) · [tests/editor/frame.rs](../../../g1/crates/hbs_ui/tests/editor/frame.rs) |
| A44 | 이의 수용 | ADR 0053 결정 2와 ADR 0054 결정 5에 따라 설정 8의 코드 글꼴 기본값 15를 유지한다. | [hbs_workspace/src/settings.rs](../../../g1/crates/hbs_workspace/src/settings.rs) · [hbs_ui/tests/editor/frame.rs](../../../g1/crates/hbs_ui/tests/editor/frame.rs) |
| A45 | 고침 | 행 본문은 UI 0.875rem, 메모·개수는 0.78rem이며 설정 8을 바꿔도 목록 본문은 그대로다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · `row_words_follow_the_body_scale_independently_of_content_font_extremes` |
| A46 | 고침 | 상태 표시줄의 문서·벤치 상태 라벨도 보조 글 크기와 작은 아이콘을 쓴다. | `StatusLabel::render` · [hbs_shell/src/shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) |
| A47 | 고침 | 결과 머리는 아이콘 동작을 쓰고 벤치 기록부는 짧은 값과 전체 툴팁으로 나눠 영어 긴 줄을 줄였다. | [hbs_view_results/src/view/actions.rs](../../../g1/crates/hbs_view_results/src/view/actions.rs) · [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) |
| B1 | 고침 | 좌우 머리에 현재 대상 부제·도구·더 보기를 등록해 본문 위 한 줄에 배치한다. | [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) · `PanelHeader` |
| B2 | 고침 | Project 머리에서 Tests/Folders를 전환한다. | [hbs_view_explorer/src/view.rs](../../../g1/crates/hbs_view_explorer/src/view.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B3 | 고침 | 태그 필터는 Folders에서 입력과 선택을 유지하며 Tests 보기의 행을 숨기지 않는다. | [hbs_view_explorer/src/view.rs](../../../g1/crates/hbs_view_explorer/src/view.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B4 | 고침 | 테스트 스크립트·명령·DUT 프로필에 공통 구역 머리와 구분선을 사용한다. | [hbs_view_explorer/src/view.rs](../../../g1/crates/hbs_view_explorer/src/view.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B5 | 고침 | 트리 이름은 본문, 개수와 메모는 보조 글로 그린다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B6 | 고침 | 구역·파일별 실제 개수를 오른쪽 부가 값에 표시한다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B7 | 고침 | 파일·테스트·명령·DUT·역할·모델의 선언 종류를 서로 다른 아이콘과 색으로 구별한다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B8 | 고침 | 화면의 경로 구분자는 /를 쓰고 문서 열기는 원래 경로로 보낸다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B9 | 고침 | 선택한 DUT 프로필 오른쪽에 강조색 Selected를 표시한다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B10 | 고침 | 구역 아래 첫 파일을 왼쪽에 맞추고 하위 테스트부터 들여쓴다. 부모 키 탐색은 논리 깊이를 사용한다. | [hbs_view_explorer/src/source.rs](../../../g1/crates/hbs_view_explorer/src/source.rs) · [tests/explorer/rows.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/rows.rs) |
| B11 | 고침 | 열린 문서와 캐럿의 실제 테스트가 바뀌면 Project 선택 행이 따라간다. | `ExplorerView::bind_documents` · [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) |
| B12 | 고침 | DUT 아래에 역할과 시뮬레이션 모델을 나눠 선언된 이름·설명을 표시한다. | [hbs_view_explorer/src/rows.rs](../../../g1/crates/hbs_view_explorer/src/rows.rs) · [tests/explorer/mod.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/mod.rs) |
| B13 | 고침 | 구역 설명 아이콘과 툴팁에 테스트·명령·DUT 역할의 뜻을 둔다. | [hbs_view_explorer/src/rows.rs](../../../g1/crates/hbs_view_explorer/src/rows.rs) · [tests/explorer/mod.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/mod.rs) |
| B14 | 고침 | Folders 뿌리를 접고 편 뒤에도 파일을 고르면 해당 경로가 열린다. | [hbs_view_explorer/src/rows.rs](../../../g1/crates/hbs_view_explorer/src/rows.rs) · [tests/explorer/mod.rs](../../../g1/crates/hbs_view_explorer/tests/explorer/mod.rs) |
| B15 | 고침 | Outline은 파일 부제·아이콘·줄 정보를 제공하고 테스트 접기, 현재 줄 추적과 원문 이동을 지원한다. | [hbs_view_source/src/outline.rs](../../../g1/crates/hbs_view_source/src/outline.rs) · `7b213d38` |
| B16 | 고침 | Project의 모드 도구와 별도로 셸의 더 보기에서 현재 패널을 닫을 수 있다. | [hbs_shell/tests/panels/mod.rs](../../../g1/crates/hbs_shell/tests/panels/mod.rs) · [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) |
| B17 | 고침 | 벤치 파일·상태·통전 기록부에 같은 이름 열과 안쪽 여백을 쓴다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B18 | 고침 | 선택한 벤치 파일, 연결 상태와 통전 기록부를 별도 행으로 표시한다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B19 | 고침 | Discover·Connect·Arm…를 나란히 두고 Make safe는 다음 줄에 놓는다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B20 | 고침 | 넓은 안전 상태 단추에 방패와 단축키를 표시하고 비활성 이유는 그 아래 한 번 보인다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B21 | 고침 | 통전 기록부는 짧은 요약을 보여 주며 자세한 상태를 읽을 수 있다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B22 | 고침 | 벤치 설정 아래에 장치와 역할을 독립 구역으로 배치한다. | [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) · [tests/panel/mod.rs](../../../g1/crates/hbs_view_bench/tests/panel/mod.rs) |
| B23 | 고침 | 선택한 벤치가 선언한 장치·역할은 연결 전에도 보이며 관측 상태와 구별한다. | `BenchPanel::bind_context` · `selected_file_shows_the_saved_wires_before_discovery_and_clears_them_when_it_changes` |
| B24 | 고침 | Arm…와 벤치 파일 선택·설정·페이지·사전 점검·기록부 다시 읽기를 Bench 메뉴와 머리에서 제공한다. | [hbstudio/src/assembly_menu.rs](../../../g1/crates/hbstudio/src/assembly_menu.rs) · [tests/fx_ui1b/chrome.rs](../../../g1/crates/hbstudio/tests/fx_ui1b/chrome.rs) |
| B25 | 고침 | 상태 표시줄의 Bench에는 모니터, 안전 상태로에는 방패 아이콘을 쓴다. | [hbs_ui/src/icons.rs](../../../g1/crates/hbs_ui/src/icons.rs) · [hbs_view_bench/src/lib.rs](../../../g1/crates/hbs_view_bench/src/lib.rs) |
| B26 | 고침 | 벤치 설정은 공통 대화상자 머리와 막을 사용하며 ×와 Esc로 닫힌다. | [hbs_view_bench/src/setup.rs](../../../g1/crates/hbs_view_bench/src/setup.rs) · `7be9804d` |
| B27 | 고침 | 벤치 마법사의 왼쪽 세로 단계에서 선택하면 오른쪽에 해당 필드가 열린다. | [hbs_view_bench/src/setup.rs](../../../g1/crates/hbs_view_bench/src/setup.rs) · `7be9804d` |
| B28 | 고침 | 바닥 왼쪽은 진행 상태, 오른쪽은 단계 동작이며 다음·저장을 주 단추로 구별한다. | [hbs_view_bench/src/setup.rs](../../../g1/crates/hbs_view_bench/src/setup.rs) · `7be9804d` |
| B29 | 고침 | 선택 단계의 필드 이름과 값을 별도 열에 표시한다. | [hbs_view_bench/src/setup.rs](../../../g1/crates/hbs_view_bench/src/setup.rs) · `7be9804d` |
| B30 | 고침 | DUT 문서 머리에 문서 이름·편집 동작을 모으고 보기 전환은 편집기 도구 줄에 둔다. | [hbs_view_dut/src/comparison.rs](../../../g1/crates/hbs_view_dut/src/comparison.rs) · `6c4a4876` |
| B31 | 고침 | 프로필의 가상 행에 값·구분선을 표시하고 Enter와 두 번 누르기가 같은 편집을 연다. | [hbs_view_dut/src/comparison.rs](../../../g1/crates/hbs_view_dut/src/comparison.rs) · `6c4a4876` |
| B32 | 고침 | 현재 프로필 출처는 머리에 한 번 표시하고 상속·변경·읽기 오류는 각 값에 남긴다. | [hbs_view_dut/src/comparison.rs](../../../g1/crates/hbs_view_dut/src/comparison.rs) · `6c4a4876` |
| B33 | 고침 | 정상 분석의 Current 띠를 정리하고 Command 요약을 보여 준다. 낡음과 분석 실패는 표시한다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/state.rs](../../../g1/crates/hbs_view_command/tests/form/state.rs) |
| B34 | 고침 | Command 머리의 현재 대상과 본문 키워드·종류·원문 줄이 캐럿을 따라 바뀐다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/state.rs](../../../g1/crates/hbs_view_command/tests/form/state.rs) |
| B35 | 고침 | 키워드 설명은 카탈로그가 선언한 도움말에서 가져온다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/state.rs](../../../g1/crates/hbs_view_command/tests/form/state.rs) |
| B36 | 이의 수용 | J17에 따라 선언한 폼 자료가 있을 때 Form을 제공한다. | [hbs_view_command/src/rows.rs](../../../g1/crates/hbs_view_command/src/rows.rs) · `판정 J17` |
| B37 | 고침 | 해석한 인자는 이름과 실제 값을 나란히 표시한다. | [hbs_view_command/src/rows.rs](../../../g1/crates/hbs_view_command/src/rows.rs) · [tests/form/mod.rs](../../../g1/crates/hbs_view_command/tests/form/mod.rs) |
| B38 | 이의 수용 | J17에 따라 선언한 예제가 있을 때 Example을 제공한다. | [hbs_view_command/src/rows.rs](../../../g1/crates/hbs_view_command/src/rows.rs) · `판정 J17` |
| B39 | 고침 | Open argument form이 기존 인자 입력·검증·확정 경로를 연다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/mod.rs](../../../g1/crates/hbs_view_command/tests/form/mod.rs) |
| B40 | 고침 | 종류·설명·인자·팩 정보에는 키트의 구역·키/값 줄과 안쪽 여백을 쓴다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/mod.rs](../../../g1/crates/hbs_view_command/tests/form/mod.rs) |
| B41 | 고침 | 제목·보조 메모·코드에 각각 해당 글자 단계와 설정을 적용한다. | [hbs_view_command/src/view.rs](../../../g1/crates/hbs_view_command/src/view.rs) · [tests/form/mod.rs](../../../g1/crates/hbs_view_command/tests/form/mod.rs) |
| B42 | 고침 | 조립 기본 오른쪽 폭은 UI 14에서 290 DIP이며 셸·가상 목록이 패널 바탕을 쓴다. | [hbstudio/src/assembly_window.rs](../../../g1/crates/hbstudio/src/assembly_window.rs) · [tests/start/launch.rs](../../../g1/crates/hbstudio/tests/start/launch.rs) |
| B43 | 고침 | 팩 명령의 효과·범위·한계는 선언대로 보이고 제공하지 않은 정보도 표시한다. | [hbs_view_command/src/rows.rs](../../../g1/crates/hbs_view_command/src/rows.rs) · [tests/form/state.rs](../../../g1/crates/hbs_view_command/tests/form/state.rs) |
| B44 | 고침 | 대화 머리에서 제공자 선택·새 대화·더 보기를 열며 진행 중 제한을 지킨다. | [hbs_view_conversation/src/header.rs](../../../g1/crates/hbs_view_conversation/src/header.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| B45 | 고침 | 첨부 이름, 복사한 턴, 기준 판과 가린 범위를 이력 위에 표시한다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B46 | 고침 | 발화 머리는 보조 굵은 글, 본문은 가용 폭에 따라 줄바꿈하고 복사는 전체 원문을 쓴다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B47 | 고침 | 제공자가 보낸 권한 선택지를 카드 안에 두고 첫 선택지를 주 단추로 보인다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B48 | 고침 | 세션 옵션·첨부·닫기는 Conversation 더 보기에서 실행한다. | [hbs_view_conversation/src/header.rs](../../../g1/crates/hbs_view_conversation/src/header.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| B49 | 고침 | 실제 제안의 파일 수와 변경 줄을 입력 위에 표시하고 검토 열기를 연결한다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B50 | 고침 | 입력 자리글과 Send를 두고 빈 입력 및 턴 진행 중 전송을 막는다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B51 | 고침 | 사용량을 알 수 없을 때 대상 이름을 붙여 Usage · Unknown으로 표시한다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B52 | 고침 | 짧은 대화는 위에서 시작하며 끝에 있을 때만 새 발화를 따라간다. | [hbs_view_conversation/src/lib.rs](../../../g1/crates/hbs_view_conversation/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_conversation/src/tests.rs) |
| B53 | 고침 | 저장 배치가 없으면 아래 Run and debug를 열고 저장된 활성 패널이 사라졌으면 영역의 첫 패널을 선택한다. | [hbstudio/src/assembly_window.rs](../../../g1/crates/hbstudio/src/assembly_window.rs) · [hbs_shell/src/shell_tests.rs](../../../g1/crates/hbs_shell/src/shell_tests.rs) |
| C1 | 고침 | 문서 도구 줄은 경로·현재 위치·진단·팩을 한 줄에 묶고 단계·다이어그램의 정상 Current 띠를 생략한다. | [hbstudio/src/assembly_tabs.rs](../../../g1/crates/hbstudio/src/assembly_tabs.rs) · [hbs_view_source/src/view.rs](../../../g1/crates/hbs_view_source/src/view.rs) |
| C2 | 고침 | 상세의 키와 값·원문을 분리했다. 이름 열은 CSV 90 DIP, 슬롯 64 DIP, 공통 기본 130 DIP이다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · [hbs_ui/src/surface.rs](../../../g1/crates/hbs_ui/src/surface.rs) |
| C3 | 고침 | 가상 목록의 이름은 본문, 보조 정보는 작은 글, 비교 줄과 코드 값은 내용 글꼴을 사용한다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · [hbs_ui/src/tree.rs](../../../g1/crates/hbs_ui/src/tree.rs) · `67c0e5c5` |
| C4 | 고침 | CSV·슬롯·목록에 같은 선택색과 포커스 테를 쓰고 선택 후의 호버에도 선택 표시가 남는다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · [hbs_ui/src/tree.rs](../../../g1/crates/hbs_ui/src/tree.rs) · `67c0e5c5` |
| C5 | 고침 | 이력·트리·팩의 이름은 본문 크기를, 시간·개수·메모는 보조 글 크기를 사용한다. | [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · [hbs_ui/src/tree.rs](../../../g1/crates/hbs_ui/src/tree.rs) · `67c0e5c5` |
| C6 | 고침 | 편집기 진단을 테 없는 아이콘과 수로 줄이고 자세한 상태와 팩 설명은 툴팁에 남긴다. | [hbs_view_source/src/view.rs](../../../g1/crates/hbs_view_source/src/view.rs) · `01bc6042` |
| C7 | 이의 수용 | ADR 0053 결정 2와 ADR 0054 결정 5의 설정 8을 적용한다. 기본 코드 글꼴 크기는 15다. | `ADR 0053 결정 2` · [hbs_ui/tests/editor/frame.rs](../../../g1/crates/hbs_ui/tests/editor/frame.rs) |
| C8 | 고침 | 줄 번호를 오른쪽에 맞추고 최소 56 DIP의 번호 칸 및 번호·코드 사이 14 DIP를 확보한다. | [hbs_ui/src/editor/element.rs](../../../g1/crates/hbs_ui/src/editor/element.rs) · [tests/editor/frame.rs](../../../g1/crates/hbs_ui/tests/editor/frame.rs) |
| C9 | 이의 수용 | 구문 색은 명세 9절의 토큰 종류를 따른다. 역할명 철자만으로 분류를 바꾸지 않는다. | `hbs_view_source 계약 9.3` · `ux.md 9절` |
| C10 | 고침 | CSV 위에 변환 상태·행과 슬롯 수를 표시하고 내보내기는 File 메뉴와 같은 명령을 실행한다. | [hbs_view_source/src/test_format.rs](../../../g1/crates/hbs_view_source/src/test_format.rs) · [hbstudio/tests/test_formats/mod.rs](../../../g1/crates/hbstudio/tests/test_formats/mod.rs) |
| C11 | 고침 | #에는 물리 자료 줄을 표시하고 단위는 선언한 열에만 붙인다. 빈 필드는 빈 칸으로 둔다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C12 | 고침 | 행 번호·숫자·명령·인자·원문을 열의 의미에 맞게 정렬하고 코드 글꼴로 표시한다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C13 | 고침 | 고정된 표 머리와 행 구분선, 각 열의 폭을 공통 표가 그린다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C14 | 고침 | CSV 선택 행의 TC·Sequence, 원문과 대응 .hbt 줄을 상세에 표시한다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C15 | 고침 | 거부 띠에는 변환할 수 없는 물리 줄 수와 전체 변환 조건을 표시한다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C16 | 고침 | 거부 원인은 오류색으로 구별하고 원문 자료와 설명은 코드·본문 글꼴로 나눈다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C17 | 고침 | 거부 표 아래에 원문 이동을 안내하며 Enter와 두 번 누르기가 해당 물리 줄을 연다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C18 | 고침 | 좁은 원문·거부 설명은 말줄임 후에도 전체 글을 읽을 수 있다. | [hbs_view_source/src/csv_grid.rs](../../../g1/crates/hbs_view_source/src/csv_grid.rs) · [tests/part2/csv_grid.rs](../../../g1/crates/hbs_view_source/tests/part2/csv_grid.rs) |
| C19 | 고침 | 선택 슬롯 이름과 편집·올리기·내리기를 타임라인 위에 두고 이동은 아이콘 단추를 쓴다. | [hbs_view_steps/src/cards.rs](../../../g1/crates/hbs_view_steps/src/cards.rs) · [src/slots.rs](../../../g1/crates/hbs_view_steps/src/slots.rs) · `d2ba0777` |
| C20 | 고침 | J15의 계획 슬롯별 카드를 setup·테스트·teardown 아래에 모아 역할을 붙인 이름을 보인다. | [hbs_view_steps/src/cards.rs](../../../g1/crates/hbs_view_steps/src/cards.rs) · [src/slots.rs](../../../g1/crates/hbs_view_steps/src/slots.rs) · `d2ba0777` |
| C21 | 고침 | 카드에 이름·위치·종류별 수·계획 길이를 표시하고, 알려진 시간창은 축소해 그린다. | [hbs_view_steps/src/cards.rs](../../../g1/crates/hbs_view_steps/src/cards.rs) · [src/slots.rs](../../../g1/crates/hbs_view_steps/src/slots.rs) · `d2ba0777` |
| C22 | 고침 | 선택 카드는 공통 선택색과 1 DIP 포커스 테를 사용한다. | [hbs_view_steps/src/cards.rs](../../../g1/crates/hbs_view_steps/src/cards.rs) · [src/slots.rs](../../../g1/crates/hbs_view_steps/src/slots.rs) · `d2ba0777` |
| C23 | 고침 | 타임라인은 선택한 슬롯의 상대축·초 눈금을 사용하며 긴 축에서는 눈금 수를 제한한다. | [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · [tests/steps/fx_lane.rs](../../../g1/crates/hbs_view_steps/tests/steps/fx_lane.rs) |
| C24 | 고침 | 레인은 역할별 지령·읽기·시간창을 같은 기준으로 그리며 장비 타입은 uses 선언에서 얻는다. | [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · [tests/steps/fx_lane.rs](../../../g1/crates/hbs_view_steps/tests/steps/fx_lane.rs) |
| C25 | 고침 | Rows의 종류 아이콘·행 요약에서 물리 줄 위치를 오른쪽 보조 칸으로 분리한다. | [hbs_view_steps/src/rows.rs](../../../g1/crates/hbs_view_steps/src/rows.rs) · [tests/steps/fx_ui1b.rs](../../../g1/crates/hbs_view_steps/tests/steps/fx_ui1b.rs) |
| C26 | 고침 | Details에 선택 원문과 줄 이동·시간 근거를 놓고 슬롯 위치와 행 수는 별도로 묶는다. | [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · `d2ba0777` |
| C27 | 고침 | 슬롯과 다이어그램은 같은 계획 기준·길이 설명과 지령부터 응답까지의 범위를 사용한다. | [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · [hbs_view_diagram/src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · `plan_interval_text_in` |
| C28 | 고침 | 레인은 Timeline에서 그리고 Details에는 선택한 값과 원문 이동을 둔다. | [hbs_view_steps/src/view.rs](../../../g1/crates/hbs_view_steps/src/view.rs) · [tests/steps/fx_lane.rs](../../../g1/crates/hbs_view_steps/tests/steps/fx_lane.rs) |
| C29 | 고침 | 다이어그램 머리에 Plan·모두 접기/펴기를 두고 초 기준 눈금과 격자를 그린다. | [hbs_view_diagram/src/drawing.rs](../../../g1/crates/hbs_view_diagram/src/drawing.rs) · [src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C30 | 고침 | 실제 setup·teardown을 사슬의 부모 줄로 만들어 선택과 접힘에 반영한다. | [hbs_view_diagram/src/drawing.rs](../../../g1/crates/hbs_view_diagram/src/drawing.rs) · [src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C31 | 고침 | 사슬의 코드는 종류 색을 쓰며 원문 줄 번호는 오른쪽 보조 칸에 표시한다. | [hbs_view_diagram/src/drawing.rs](../../../g1/crates/hbs_view_diagram/src/drawing.rs) · [src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C32 | 고침 | 표지와 짧은 이름표를 같은 행 가운데에 맞춰 그린다. | [hbs_view_diagram/src/drawing.rs](../../../g1/crates/hbs_view_diagram/src/drawing.rs) · [src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C33 | 고침 | 지령·시간창·조건 등의 표지는 모양과 색으로 나누며 미확인 위치·길이는 모르는 값으로 남긴다. | [hbs_view_diagram/src/drawing.rs](../../../g1/crates/hbs_view_diagram/src/drawing.rs) · [src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C34 | 고침 | 선택 원문·물리 줄과 시간 근거를 상세에 표시하고 범례와 모르는 이유를 보존한다. | [hbs_view_diagram/src/view.rs](../../../g1/crates/hbs_view_diagram/src/view.rs) · [tests/diagram/mod.rs](../../../g1/crates/hbs_view_diagram/tests/diagram/mod.rs) |
| C35 | 고침 | 제안 당시 알려진 에이전트·턴을 모델에 저장해 변경 수와 함께 머리에 표시한다. 출처가 없는 제안은 ‘모름(제안 출처 없음)’으로 보인다. | `ReviewSnapshot::origin` · [hbs_assist/src/review_state.rs](../../../g1/crates/hbs_assist/src/review_state.rs) · [hbs_view_review/src/tests.rs](../../../g1/crates/hbs_view_review/src/tests.rs) |
| C36 | 고침 | 줄 비교가 가운데 폭을 쓰며 추가·삭제의 부호와 배경을 구분한다. 조각별 동작과 전체 동작을 분리했다. | [hbs_view_review/src/lib.rs](../../../g1/crates/hbs_view_review/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_review/src/tests.rs) |
| C37 | 고침 | 관측 약화 경고는 조각 머리에 한 번 보이고 서로 다른 원문 근거를 툴팁에 모은다. | [hbs_view_review/src/lib.rs](../../../g1/crates/hbs_view_review/src/lib.rs) · [src/tests.rs](../../../g1/crates/hbs_view_review/src/tests.rs) |
| C38 | 고침 | Install from folder…가 폴더·인터프리터·검사·설치 대화상자를 연다. 같은 거부 이유는 한 번 표시한다. | [hbs_view_packs/src/manager.rs](../../../g1/crates/hbs_view_packs/src/manager.rs) · [src/manager/tests.rs](../../../g1/crates/hbs_view_packs/src/manager/tests.rs) |
| C39 | 고침 | 팩의 이름·판과 자리·상태를 한 행에 보이고 전체 원문은 툴팁과 복사로 읽는다. | [hbs_view_packs/src/manager.rs](../../../g1/crates/hbs_view_packs/src/manager.rs) · [src/manager/tests.rs](../../../g1/crates/hbs_view_packs/src/manager/tests.rs) |
| C40 | 고침 | 허용·철회와 해당 사유를 상세 머리에 둔다. 내용 수·라이선스·위치·다이제스트는 실제 선택 항목의 값이다. | [hbs_view_packs/src/manager.rs](../../../g1/crates/hbs_view_packs/src/manager.rs) · [src/manager/tests.rs](../../../g1/crates/hbs_view_packs/src/manager/tests.rs) |
| C41 | 고침 | Drivers와 Types를 따로 표시하며 드라이버 선언이 없을 때는 빈 상태가 보인다. | [hbs_view_packs/src/manager.rs](../../../g1/crates/hbs_view_packs/src/manager.rs) · [src/manager/tests.rs](../../../g1/crates/hbs_view_packs/src/manager/tests.rs) |
| C42 | 고침 | 장면에서 왼쪽 Project와 오른쪽 Command, 아래 영역을 함께 열고 각 화면이 요구하는 패널을 선택한다. | [hbstudio/examples/uix/scenes.rs](../../../g1/crates/hbstudio/examples/uix/scenes.rs) · [hbstudio/src/assembly_window.rs](../../../g1/crates/hbstudio/src/assembly_window.rs) |
| D1 | 고침 | 셸의 한 줄 머리에 패널 제목·현재 부제와 모델 상태를 구독하는 도구 뷰를 등록한다. | [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) · [assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D2 | 고침 | 실행·결과·모니터의 동작을 본문 위 셸 머리 오른쪽에 장착한다. | [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) · [assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D3 | 고침 | 머리의 ×를 없앴다. View 메뉴는 선택한 패널을 열고 포커스를 준다. 상태 표시줄의 같은 패널 아이콘 또는 더 보기의 Close panel로 닫는다. 결과 기록 삭제는 더 보기의 별도 명령이다. | [hbs_shell/src/shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D4 | 고침 | 디버그·기록 걷기는 작은 아이콘 단추와 이름·거부 이유 툴팁을 사용한다. | [hbs_view_run/src/debug_controls.rs](../../../g1/crates/hbs_view_run/src/debug_controls.rs) · [hbs_view_results/src/view/playback.rs](../../../g1/crates/hbs_view_results/src/view/playback.rs) |
| D5 | 고침 | 실행의 키·값, 상세와 모니터 표에 키트의 안쪽 여백을 적용한다. | [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) · [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) |
| D6 | 고침 | 상태는 아이콘과 고정 낱말로 보이고 실제 관측에는 원천과 시계 이름을 붙인다. | [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) · [hbs_view_monitor/tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D7 | 고침 | 실행 이력과 문제 트리의 이름은 UI 본문, 위치·시각·개수는 보조 글로 그린다. | [hbs_ui/src/tree.rs](../../../g1/crates/hbs_ui/src/tree.rs) · [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) |
| D8 | 고침 | 디버그·결과·모니터 장면도 좌우와 아래 영역을 함께 열고 해당 패널을 활성화한다. | [hbstudio/examples/uix/scenes.rs](../../../g1/crates/hbstudio/examples/uix/scenes.rs) · [hbstudio/src/assembly_window.rs](../../../g1/crates/hbstudio/src/assembly_window.rs) |
| D9 | 고침 | 330 DIP 이력 열에 HH:MM UTC·원천·DUT와 판정 칩이 함께 보인다. 한·영 세 행의 이름·칩 배열과 경계를 조립 시험으로 확인하며 실제 글 모양은 두 언어의 촬영 원본과 대조한다. 전체 UTC·폴더·종료 코드·크기는 툴팁과 복사에 담는다. | [hbs_view_results/src/view.rs](../../../g1/crates/hbs_view_results/src/view.rs) · [hbstudio/tests/uix/mod.rs](../../../g1/crates/hbstudio/tests/uix/mod.rs) |
| D10 | 고침 | 완전한 저장 기록에서 판정별 수와 정지 수락 사실을 읽어 오른쪽 칩으로 그린다. 혼합 판정은 툴팁에 모든 수를 보이고 미완·읽기 오류는 상태와 이유를 보인다. | [hbs_runs/tests/results/fx_res.rs](../../../g1/crates/hbs_runs/tests/results/fx_res.rs) · [hbs_view_results/tests/results/fx_ui2d.rs](../../../g1/crates/hbs_view_results/tests/results/fx_ui2d.rs) |
| D11 | 고침 | 결과 나무는 테스트별로 묶이며 결과와 근거를 접고 펼 수 있다. | [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) · [tests/results/fx_ui2.rs](../../../g1/crates/hbs_view_results/tests/results/fx_ui2.rs) |
| D12 | 고침 | 입력·DUT·선택·플래그·드라이버의 기록 헤더 정보를 별도 Details 나무로 옮겼다. | [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) · [tests/results/fx_ui2.rs](../../../g1/crates/hbs_view_results/tests/results/fx_ui2.rs) |
| D13 | 고침 | 근거 행은 짧은 설명과 시계·시각을 보이며 원천·출처·표본을 상세·복사에서 읽을 수 있다. | [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) · [tests/results/presentation.rs](../../../g1/crates/hbs_view_results/tests/results/presentation.rs) |
| D14 | 고침 | 판정 행에서 위치와 원문 연결 상태를 보조 칸으로 분리한다. | [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) · [tests/results/presentation.rs](../../../g1/crates/hbs_view_results/tests/results/presentation.rs) |
| D15 | 고침 | 성공·오류·주의 등 실제 판정에 따라 아이콘과 색을 구분하고 판정 낱말도 유지한다. | [hbs_view_results/src/record.rs](../../../g1/crates/hbs_view_results/src/record.rs) · [tests/results/presentation.rs](../../../g1/crates/hbs_view_results/tests/results/presentation.rs) |
| D16 | 고침 | 이력과 선택 기록을 경계선으로 나누고 중복 머리를 없앴다. 견본의 이력 폭 330 DIP를 쓰며 좁은 창에서 절반까지 줄인다. | [hbs_view_results/src/view.rs](../../../g1/crates/hbs_view_results/src/view.rs) · `87aedc05` |
| D17 | 고침 | 위치가 없는 기록 줄에는 끝 구분점이 붙지 않는다. | [hbs_view_results/src/view.rs](../../../g1/crates/hbs_view_results/src/view.rs) · `87aedc05` |
| D18 | 고침 | 실패 필터·이전/다음·내보내기·기록 걷기를 머리에 둔다. 원문 이동과 기록 삭제는 더 보기에도 연결한다. | [hbs_view_results/src/view/actions.rs](../../../g1/crates/hbs_view_results/src/view/actions.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D19 | 고침 | Export에서 형식을 고르면 선택한 기록과 형식으로 내보내기 경로를 연다. | [hbs_view_results/tests/results/fx_res.rs](../../../g1/crates/hbs_view_results/tests/results/fx_res.rs) · [hbs_view_results/src/view/actions.rs](../../../g1/crates/hbs_view_results/src/view/actions.rs) |
| D20 | 고침 | Continue·Pause·단계 이동·Stop·Rerun과 실제 실행 상태를 같은 머리에서 제공한다. | [hbs_view_run/src/debug_controls.rs](../../../g1/crates/hbs_view_run/src/debug_controls.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D21 | 고침 | 꺼진 디버그 단추의 툴팁은 동작 이름과 현재 사용할 수 없는 이유를 포함한다. | [hbs_view_run/src/debug_controls.rs](../../../g1/crates/hbs_view_run/src/debug_controls.rs) · [hbstudio/src/assembly_headers.rs](../../../g1/crates/hbstudio/src/assembly_headers.rs) |
| D22 | 고침 | 정지 상태와 원인·위치는 세션에서 얻고 일시 정지 기한이 있는 벤치에만 연장·남은 시간을 표시한다. | [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) · `8c63a2b9` |
| D23 | 고침 | Run 구역 왼쪽에 실제 대상·상태·시계 값을 키·값으로 보이고 정지 관측도 상태 행에 반영한다. | [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) · `8c63a2b9` |
| D24 | 고침 | DUT profiles에는 해당 실행의 대상 프로필과 진행 상태가 표시된다. | [hbs_view_run/tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) · [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) |
| D25 | 고침 | 실행 요약 옆에는 Inspect·Breakpoints·Output 탭이 있다. 조립에서 별도 Output 패널 등록을 없앴다. | [hbs_view_run/src/panel.rs](../../../g1/crates/hbs_view_run/src/panel.rs) · [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) |
| D26 | 고침 | Inspect의 Reading·Value·Origin·Source·Clock 열에는 실제로 확보한 읽기를 표시한다. | [hbs_view_run/src/inspection.rs](../../../g1/crates/hbs_view_run/src/inspection.rs) · [hbstudio/tests/fx_brk/debug.rs](../../../g1/crates/hbstudio/tests/fx_brk/debug.rs) |
| D27 | 고침 | 현재 실행 중 위치와 저장 기록의 재생 위치는 각 세션·원문 근거에 따라 구별한다. | [hbs_view_run/src/inspection.rs](../../../g1/crates/hbs_view_run/src/inspection.rs) · [hbstudio/tests/fx_brk/debug.rs](../../../g1/crates/hbstudio/tests/fx_brk/debug.rs) |
| D28 | 고침 | 모니터의 원천·상태를 셸이 제공하는 패널 머리 자리에 연결했다. | [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) · [hbstudio/src/assembly_register.rs](../../../g1/crates/hbstudio/src/assembly_register.rs) |
| D29 | 고침 | 모니터에서 읽기·값·출처·원천·시계/구간·나이·띠를 독립 열로 표시한다. | [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D30 | 고침 | 표 머리와 자료 행에 같은 열 폭과 구분선을 적용한다. | [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D31 | 고침 | 값과 단위는 코드 글꼴로 보이며 문자열에 인용 부호를 붙여 빈 문자열과 값 없음을 구별한다. | [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D32 | 고침 | 시계 이름과 실제 구간·나이를 표시하고 1 ms보다 짧은 간격도 정밀도를 보존한다. | [hbs_view_monitor/src/lib.rs](../../../g1/crates/hbs_view_monitor/src/lib.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D33 | 고침 | 수치 표본과 시각 근거가 있는 읽기는 그 표본으로 띠를 그린다. | [hbs_view_monitor/src/series.rs](../../../g1/crates/hbs_view_monitor/src/series.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D34 | 고침 | 수동 폼에 역할·멤버·입력·동작을 묶고 시뮬레이션에서 실행할 수 없는 이유는 한 번 표시한다. | [hbs_view_monitor/src/form.rs](../../../g1/crates/hbs_view_monitor/src/form.rs) · [tests/session/mod.rs](../../../g1/crates/hbs_view_monitor/tests/session/mod.rs) |
| D35 | 고침 | 문제 파일 행에 상대 경로·실제 진단 수와 접기/펴기를 제공한다. | [hbs_view_problems/src/rows.rs](../../../g1/crates/hbs_view_problems/src/rows.rs) · [tests/problems/fx_ui1b.rs](../../../g1/crates/hbs_view_problems/tests/problems/fx_ui1b.rs) |
| D36 | 고침 | 층·프로필·진단 수를 짧게 보이고 낡음·찾는 중·쓸 수 없음은 해당 상태에서 표시한다. | [hbs_view_problems/src/rows.rs](../../../g1/crates/hbs_view_problems/src/rows.rs) · [tests/problems/fx_ui1b.rs](../../../g1/crates/hbs_view_problems/tests/problems/fx_ui1b.rs) |
| D37 | 고침 | 문제 발견 행에 줄·열, 해당 프로필과 메시지를 보이며 분류·전체 근거도 읽을 수 있다. | [hbs_view_problems/src/rows.rs](../../../g1/crates/hbs_view_problems/src/rows.rs) · [tests/problems/fx_ui1b.rs](../../../g1/crates/hbs_view_problems/tests/problems/fx_ui1b.rs) |
| D38 | 고침 | 실행 설정은 공통 대화상자 틀과 가용 폭을 쓰며 긴 목록은 스크롤해 접근한다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D39 | 고침 | Target을 나뉜 고르기로 표시하고 Bench를 고를 수 없는 실제 이유를 같은 구역에 둔다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D40 | 고침 | Tests에 파일 체크·인덱스의 테스트 제목·선택 수·실행 범위 선택을 모았다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D41 | 고침 | 선택한 테스트 파일·DUT만 체크 아이콘으로 구별한다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D42 | 고침 | Options의 토글과 설명은 실행 모델이 허용하는 조건을 따른다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D43 | 고침 | DUT 프로필 선택과 Image 값/찾아보기를 나누고 기존 이미지 선택 경로를 사용한다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D44 | 고침 | 바닥 왼쪽에 저장·실행 상태, 오른쪽에 취소와 실행 주 동작을 배치한다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D45 | 고침 | 파일·DUT·범위 표시는 프로젝트 상대 경로와 /를 사용하고 여러 파일이면 선택 이름들을 보인다. | [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) · [tests/run/fx_start.rs](../../../g1/crates/hbs_view_run/tests/run/fx_start.rs) |
| D46 | 고침 | 목록 이름·메모·키·코드 값에 각각 표준 단계의 글꼴을 적용한다. | [hbs_ui/src/metrics.rs](../../../g1/crates/hbs_ui/src/metrics.rs) · [hbs_ui/src/list.rs](../../../g1/crates/hbs_ui/src/list.rs) · [hbs_view_run/src/settings.rs](../../../g1/crates/hbs_view_run/src/settings.rs) |
| D47 | 고침 | 결과·문제 머리의 장문을 보조 설명과 더 보기로 옮기고, 이력·실행 중 선택값에 짧은 표시와 툴팁을 적용했다. | [hbs_view_results/src/view/actions.rs](../../../g1/crates/hbs_view_results/src/view/actions.rs) · [hbs_view_problems/src/rows.rs](../../../g1/crates/hbs_view_problems/src/rows.rs) · [hbs_shell/src/shell_status.rs](../../../g1/crates/hbs_shell/src/shell_status.rs) |

### fix-2 마무리 5번의 판정

| 비교 줄 | 처리와 판단 근거 |
|---|---|
| A44, C7 | 이의 수용. 설정 8의 기본은 내용 글자 15다. UI 글자 14와 따로 저장하며 ADR 0053 결정 2와 ADR 0054 결정 5를 따른다. |
| C9 | 이의 수용. 코드 색은 언어 층이 분류한 토큰 종류로 정한다. 역할명 철자만으로 구문 색을 바꾸지 않는다. |
| B36, B38 | 이의 수용. Command의 Form과 Example은 카탈로그에 각각 선언된 자료가 있을 때 표시한다. expect에도 없는 문법·예문을 추가하지 않는다. |
| A43, C8 | 셸·키트에서 편집기 줄번호 칸과 번호·코드 사이의 간격을 정리했다. 거터의 중단점과 실행 위치 레인을 유지한다. |
| B10, B16 | 구역 아래 첫 파일과 하위 테스트의 들여쓰기를 맞췄다. Project 머리에 Tests/Folders와 더 보기를 붙였다. 기본 폭에서 프로젝트 이름도 전부 보인다. |
| B24, B25 | Bench 메뉴와 패널 더 보기에서 같은 명령·거부 이유를 사용한다. 상태 표시줄에 벤치 패널 아이콘이 있다. |
| B42, B53 | UI 14의 기본 오른쪽 폭은 290 DIP다. 저장 배치가 없으면 Project·Command·Run and debug가 열린다. |
| D3 | 패널 머리에서 닫기 ×를 제거했다. View 메뉴는 해당 패널을 열고 포커스를 준다. 더 보기의 Close panel과 상태 표시줄의 같은 아이콘으로 닫는다. |
| D8, C42 | 장면에 왼쪽·오른쪽·아래 영역을 함께 두고 필요한 패널을 실제로 선택한다. 설정은 독립 설정 창을 찍는다. |
| C35 | 제안을 받은 모델에 알려진 에이전트와 당시 턴의 출처를 보존한다. 검토 머리는 그 제안의 출처를 읽으며, 출처가 없으면 그 이유와 함께 모름을 보인다. |
| D10 | 완료된 저장 기록에서 판정 수와 정지 완료를 읽어 이력의 칩에 표시한다. 여러 판정은 툴팁에 함께 표시한다. 미완료·읽기 오류는 알려진 이유를 보인다. 기록 요약을 읽는 작업에는 상한이 있으며 render 밖에서 실행한다. |

### 통합과 문서

UIX-B의 끝 커밋 `9e61006ea217a842560b3637327a8f522f65b538`을 `891d6d09`에서 병합했다. 제안 출처 `553324d1`, 조립 연결 `1d72856a`, 조립 시험 `17660bc4`, 기록 판정 `69c8a6b0`, 기본 폭의 머리·도구·계획 축 `1e108465`, 결과 이력과 장면 `bddf1754`, 촬영·시험 공용 수기 헤더 `7f37a65b` 순으로 반영했다.

UIX-B의 뷰를 양쪽 이력을 보존하는 병합으로 통합했다. workspace 계약 충돌은 UIX의 설정 절과 UIX-B의 뷰·모델 절을 함께 남겼다. 조립은 탐색기·벤치 문맥, 편집기 도구 줄, CSV 내보내기, 패널 머리와 더 보기, Run의 Output·결과 열기를 연결한다. 따로 있던 Output 패널 등록은 거뒀다. [조립 코드](../../../g1/crates/hbstudio/src/assembly_register.rs) · [머리 동작](../../../g1/crates/hbstudio/src/assembly_headers.rs) · [workspace 계약](../../../g1/docs/interfaces/hbs_workspace.md)

공통 문서는 세 영역의 배치와 닫기, 메뉴·팔레트·창 전체 확대 키, 읽기 전용 변환, 실행·결과·모니터, 서식과 글꼴·설정을 실제 사용 절차에 맞췄다. [설명서](../../../g1/docs/manual/README.md) · [기능 사양](../../../g1/docs/spec/functional-spec.md) · [화면 및 상태 기준](../../../g1/docs/spec/ux.md) · [키트 계약](../../../g1/docs/interfaces/hbs_ui.md) · [셸 계약](../../../g1/docs/interfaces/hbs_shell.md) · [UI 설계](../../../g1/docs/design/10-ui.md) · [설정·품질 규칙](../../../g1/docs/architecture/quality-rules.md) · [조립 코드 지도](../../../g1/docs/architecture/code-map/app.md) · [조립 계약](../../../g1/docs/interfaces/hbstudio.md)

## 수용 기준별 근거

### 1. UC-1~14의 24개 장면과 네 가지 표시 조건

주 창의 프로젝트·중앙 문서·오른쪽 패널과 아래 영역을 실제 조립 상태로 그렸다. 한국어와 영어, One Dark와 One Light에 대해 네 파일과 창 없는 시험을 장면마다 아래에 연결했다. [최종 96장 갤러리](../../../g1/target/uix/shots/index.html)

| 장면 | 화면에서 확인한 것 | 조건과 견본과의 차이 | 창 없는 시험 | V 기준 | 영어 Dark | 영어 Light | 한국어 Dark | 한국어 Light |
|---|---|---|---|---|---|---|---|---|
| uc01-welcome | 시작 작업과 최근 폴더. 프로젝트를 열기 전 세 영역의 빈 상태가 보인다. | 프로젝트를 열기 전이다. 최근 폴더는 격리된 예제 한 곳이다. | `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc01-welcome-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc01-welcome-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc01-welcome-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc01-welcome-ko-light.png) |
| uc02-menu | 파일 메뉴의 그룹, 명령, 키와 현재 사용할 수 없는 이유. | 현재 벤치 상태와 열린 문서를 기준으로 명령 가용성을 계산한다. | `menu_groups_and_their_rows_match_the_confirmed_design`<br>`the_open_menu_rows_fit_both_languages_and_hover_switches_sections`<br>`the_seven_menus_fit_and_help_opens_in_the_current_window` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc02-menu-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc02-menu-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc02-menu-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc02-menu-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc02-menu-ko-light.png) |
| uc02-menu-view | 보기 메뉴의 확대, 축소, 원래 크기. 확대 키는 셸과 독립 설정 창에서 같은 설정을 쓴다. | 확대·축소·원래 크기는 UI 및 내용 크기를 함께 저장한다. 범위 끝에서는 거부 사유가 나온다. | `whole_window_zoom_keys_menu_and_palette_persist_only_the_two_sizes` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc02-menu-view-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc02-menu-view-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc02-menu-view-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc02-menu-view-ko-light.png) |
| uc03-project | Tests 구역의 파일과 선언, 선택 DUT와 Project 머리의 도구. | 태그 필터는 Folders 보기에 있다. Tests 보기는 파일·선언·선택된 프로필을 표시한다. | `tests_ignore_the_folder_filter_and_preserve_unknown_files`<br>`project_and_conversation_headers_fit_the_default_docks`<br>`saving_a_parent_profile_refreshes_the_inherited_roles`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc03-project-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc03-project-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-project-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-project-ko-light.png) |
| uc03-folders | 실제 tests 폴더를 펼친 폴더 보기. 문서 경로와 하위 테스트를 확인한다. | 프로젝트 상대 경로이며 tests 폴더와 boot.hbt의 하위 테스트를 펼쳤다. | `the_invented_project_shows_the_rows_of_each_expansion`<br>`a_filter_keeps_the_tests_with_all_its_tags_their_files_and_folders` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc03-folders-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-folders-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-folders-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-folders-ko-light.png) |
| uc03-outline | 현재 캐럿의 테스트 행과 Outline. 원문 이동과 접기는 뷰 시험에서도 검증한다. | boot.hbt 테스트 제목의 현재 줄을 선택했다. | `the_explorer_and_then_the_outline_are_on_the_left`<br>`the_outline_rows_are_the_entries_with_their_labels` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc03-outline-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-outline-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-outline-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-outline-ko-light.png) |
| uc04-source | 편집기 경로·현재 범위·진단 개수, 줄번호 간격, 현재 expect 줄의 Command. | 캐럿은 expect 줄이다. 폼·예제는 카탈로그에 선언된 경우에만 표시한다. | `the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts`<br>`studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`<br>`source_preview_requires_the_answers_document_revision`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc04-source-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc04-source-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-source-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-source-ko-light.png) |
| uc04-problems | 예제의 실제 진단을 선택한 Problems. 범위와 출처, 원문 이동을 제공한다. | 고의로 풀리지 않는 명령이 있는 diagnostic.hbt에서 실제 분석 결과를 선택했다. | `the_problems_panel_labels_are_drawn_in_the_window_language`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-problems-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-problems-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-problems-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-problems-ko-light.png) |
| uc04-csv-table | 번호 #를 포함한 여덟 열과 슬롯 띠. 선택한 행에는 원문 범위와 레코드가 있다. | 저장한 HBT에서 얻은 읽기 전용 미리보기다. 선택한 행의 원문을 함께 표시한다. | `a_windowed_record_keeps_the_slot_and_both_source_lines`<br>`csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`<br>`csv_slot_bands_hover_and_selection_fill_the_entire_row` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-csv-table-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-csv-table-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-csv-table-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-csv-table-ko-light.png) |
| uc04-csv-refused | CSV로 변환할 수 없는 줄의 번호, 사유, 세부와 원문. | 변환하지 못한 모든 줄의 원문을 보존하고 내보내기는 제공하지 않는다. | `refusal_activation_emits_the_original_line_for_keyboard_and_double_click`<br>`refusal_keeps_the_source_and_uses_the_translated_detail`<br>`view_source_leads_back_from_the_csv_view` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-csv-refused-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-csv-refused-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-csv-refused-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-csv-refused-ko-light.png) |
| uc05-steps | 슬롯의 시간 창을 선택해 역할별 Timeline과 선택한 원문을 표시한다. | 예제 시간 창을 선택했다. 예상 길이를 모르는 명령은 모르는 값으로 표시한다. | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis`<br>`a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc05-steps-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc05-steps-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc05-steps-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc05-steps-ko-light.png) |
| uc05-diagram | 계획 시간 축, 사건과 창 막대. Selected에는 고른 원문과 시간 근거가 있다. | 선택한 within 줄의 계획 상한을 사용했다. 측정값과 시계 원점을 구분한다. | `the_diagram_timeline_is_drawn_in_the_window_language`<br>`outside_selection_reveals_the_fold_and_self_selection_emits_once`<br>`conditional_wait_draws_its_timeout_without_a_known_completion` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc05-diagram-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc05-diagram-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc05-diagram-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc05-diagram-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc05-diagram-ko-light.png) |
| uc06-run-settings | 실행 범위·선택, Options, DUT·이미지, 적용과 실행. 긴 목록은 안쪽에서 스크롤한다. | 예제 파일이 여럿이라 Options까지 안쪽에서 스크롤한다. 실제 벤치는 미연결이다. | `mouse_target_buttons_and_option_activation_follow_the_drawn_choices`<br>`four_scope_choices_follow_the_current_outline_and_stay_in_one_file`<br>`run_settings_keeps_choices_and_footer_legible_at_ui14` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc06-run-settings-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc06-run-settings-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc06-run-settings-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc06-run-settings-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc06-run-settings-ko-light.png) |
| uc07-debug | 디버그 정지 위치와 Run and debug의 Inspect, Breakpoints, Output. | 예제 파일과 인메모리 시뮬레이션 관찰을 연결했다. 실시간 엔진 실행은 별도 조립 시험에서 확인한다. | `the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`<br>`the_list_shows_every_open_documents_breakpoints_with_place_text_and_state`<br>`paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress`<br>`halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc07-debug-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc07-debug-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc07-debug-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc07-debug-ko-light.png) |
| uc08-results | 실패 1, 통과 2, 정지 완료의 세 기록. 첫 행을 골라 실제 실패 근거를 연다. 시·분 UTC와 전체 시작 시각 툴팁을 대조한다. | 검증용 저장 이력 세 개를 읽었다. 선택한 실패 기록을 펼쳤다. | `result_scene_selects_rails_evidence_among_three_saved_outcomes`<br>`history_paints_counted_failed_passed_stopped_and_unknown_records_in_both_languages`<br>`history_caches_only_whole_test_verdicts_and_recorded_stops`<br>`the_selected_record_is_exported_as_the_line_csv_of_hbs_export` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc08-results-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc08-results-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc08-results-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc08-results-ko-light.png) |
| uc09-bench | 장치와 역할 선언, 현재 벤치 상태, 전폭 안전 동작과 사용할 수 없는 이유. | 선언된 역할과 배선을 보여 주는 미연결 상태다. 실제 장비·포트 접근은 없다. | `status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel`<br>`the_bench_header_menu_rechecks_connection_and_pending_reasons_on_open` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc09-bench-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc09-bench-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-bench-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-bench-ko-light.png) |
| uc09-dut-form | 선택한 DUT 프로필의 Form, 값과 출처. | 선택 DUT의 저장된 설정 파일을 연다. 연결·실측을 뜻하지 않는다. | `dut_form_headers_and_commands_fit_in_both_languages`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc09-dut-form-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-dut-form-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-dut-form-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-dut-form-ko-light.png) |
| uc09-setup | 설정 마법사의 장치·후보와 검사 단계. 예제 자료로 만들었다. | 마법사의 첫 단계다. 값은 선택할 때 정해지며 자동으로 장비를 열지 않는다. | `setup_step_labels_fit_at_ui14`<br>`a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`<br>`an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc09-setup-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc09-setup-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-setup-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-setup-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-setup-ko-light.png) |
| uc10-monitor | 시뮬레이션 관찰의 출처·단위·시계, 선택할 수 있는 값과 수치 추세. | 시험용 시뮬레이션 읽기·가상 시계를 제공했다. 수동 요청은 이 세션에서 쓸 수 없다. | `measurement_headers_align_with_cells_and_details_show_full_evidence`<br>`inserting_an_earlier_series_clears_the_previous_measurement_selection`<br>`separators_in_evidence_stay_in_their_own_localized_part` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc10-monitor-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc10-monitor-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc10-monitor-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc10-monitor-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc10-monitor-ko-light.png) |
| uc11-conversation | 검증용 대화의 첨부·권한·파일 변경 요약, 제안 검토와 머리 도구. | 검증용 대화·권한 요청·제안을 표시한다. 실제 AI 세션은 띄우지 않았다. | `the_change_summary_bar_counts_the_proposal_and_opens_its_review`<br>`project_and_conversation_headers_fit_the_default_docks` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc11-conversation-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc11-conversation-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc11-conversation-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc11-conversation-ko-light.png) |
| uc11-review | 실제 제안 출처와 턴, 변경 파일과 차이, 수락·거절 동작. | 알려진 제안의 에이전트와 턴을 사용한다. 비교 중인 원본은 그대로다. | `the_right_dock_switches_to_conversation_beside_the_center_review`<br>`review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged`<br>`risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc11-review-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc11-review-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc11-review-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc11-review-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc11-review-ko-light.png) |
| uc12-packs | 선택한 팩의 Details와 능력별 검증 수준, 허용·철회와 검사. | 선택한 표준 팩의 위치·설명과 등록된 능력을 표시한다. 실제 장비 검증은 별도다. | `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`<br>`narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest`<br>`the_conformance_levels_of_an_inspected_pack_read_in_the_window_language` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc12-packs-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc12-packs-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc12-packs-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc12-packs-ko-light.png) |
| uc13-settings | 독립 설정 창의 탐색과 미리보기. 저장된 설정과 현재 벤치 상태를 보여 준다. | 별도 설정 창의 820×520 캡처다. 나머지 장면은 주 창 1400×860이다. | `depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines`<br>`button_depth_reaches_both_windows_and_invalid_raw_is_preserved`<br>`font_size_tab_order_decrements_edits_increments_and_resets` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc13-settings-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc13-settings-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc13-settings-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc13-settings-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc13-settings-ko-light.png) |
| uc14-palette | 명령, 키, 사용 조건이 나타나는 명령 팔레트. | run을 입력했다. 연속 일치 항목은 등록 순서로 보이며 비활성 항목은 오른쪽에 이유가 있다. | `the_part2_commands_and_part1_are_every_registered_command`<br>`the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`<br>`ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc14-palette-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc14-palette-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc14-palette-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc14-palette-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc14-palette-ko-light.png) |

### 2·3·5. 조작 경로와 표시 검증

메뉴와 팔레트는 이름·키·거부 이유를 각자의 자리에 표시한다. 파일·테스트·프로필 행은 선택 상태를 구별하며 긴 원문의 툴팁을 제공한다. 편집기 도구 줄은 소스 범위와 진단 수가 보이는지, 측면 기본 폭에서는 프로젝트 이름과 대화 머리의 추가·더 보기 버튼이 들어오는지를 실제 배치로 검사한다. Monitor의 여섯 값 열과 추세가 800 DIP에서 보이고, Conversation은 260 DIP에서 변경 제안 요약과 검토 버튼을 모두 표시하는지도 검사한다.

변환 성공 장면의 준비 검사는 #를 포함한 여덟 열과 원문 줄 매핑을 본다. 결과 장면은 세 기록, HH:MM UTC 행과 전체 시각 툴팁, 접은 판정과 펼친 근거 및 선택한 실패 파일을 확인한다. [장면 준비 검사](../../../g1/crates/hbstudio/examples/uix/scenes.rs)

### UIX-B가 보고한 조립 시험 24개

병합 직후에는 24개 중 4개가 통과했다. 새 조작과 실제 조립을 반영한 뒤 최종 기본 병렬 core gate에서 아래 24개의 개별 통과를 확인했다.

| 조립 시험 | 이전 관찰 | 새 진입과 유지한 검증 |
|---|---|---|
| `fx_ask2::value_form::the_text_of_a_person_line_is_edited_in_the_command_panel` | ask/operator를 선택하자마자 입력란이 보인다고 가정했다. | 해당 줄의 현지화된 인자 폼 열기를 누른다. 질문·지시 표시, 타입 오류와 따옴표 편집, 주석 보존과 한 단계 실행 취소를 확인한다. |
| `fx_auth::value_form::the_values_of_a_keyword_line_are_edited_in_the_command_panel` | within/repeat/test 줄의 입력 폼이 처음부터 열려 있다고 가정했다. | 각 줄 요약에서 인자 폼을 연다. 단위·정수·범위 오류, 값과 제목 편집, 한 단계 실행 취소를 확인한다. |
| `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` | 실행 설정의 마지막 행에서 실패 시 정지를 켰다. | F4에서 파일 범위와 ‘실패나 오류가 나면 정리 전에 멈춤’을 선택한다. 디버그 동시 선택과 정리 전 정지, 보유값·감시·측정의 출처, 재개 뒤 표시 해제를 확인한다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run` | 이전 순서의 옵션으로 디버그를 켜고 중단점 제거가 실행에 반영되는지 보았다. | 파일 범위와 표시된 디버그 옵션, 실행 푸터를 거친다. 실제 엔진이 제거한 줄을 지나 남은 줄에서 멈추고 목록과 거터가 일치하는지 확인한다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer` | 이전 순서의 디버그 옵션으로 시작한 뒤 중단점 변경의 응답을 기다렸다. | 표시된 파일·디버그 옵션으로 시작한다. 시험 엔진의 응답 전후에 중단점 위치·표시가 언제 바뀌는지 확인한다. |
| `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 예전 설정 행 위치로 재생 중 실시간 실행을 시작했다. | 파일·디버그 선택과 실행 확인을 거친다. 재생 종료, 실제 실행 줄의 거터, F5가 재생 대신 활성 실행을 계속하는지 확인한다. |
| `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints` | 목록 보기 명령 후 목록에 포커스가 있다고 가정하고 행을 조작했다. | 조립이 실행 패널의 중단점 탭을 열고 실제 목록에 포커스를 준다. 기존 포커스 단언을 유지하고 Backspace·F9·Enter로 목록/거터/원문 간 대응을 확인한다. |
| `fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end` | 예전 설정 행으로 디버그 시뮬레이션을 시작했다. | 파일·디버그 선택과 실행 확인을 거친다. 중단 시 모니터의 시뮬레이션 쌍둥이 값과 출처를 확인하고 실행 종료 뒤 마지막 관찰 상태를 확인한다. |
| `lang::commands::the_five_buttons_name_their_operation` | 일시 정지와 이유를 본문의 문구 한 개에서, 사전 점검을 본문 단추에서 찾았다. | 꺼진 F6 아이콘의 실제 툴팁에서 동작·키·거부 이유, 실행 요약에서 중단점 정지 상태를 확인한다. Bench 더보기에 있는 사전 점검과 모니터의 수동 한계 입력도 두 언어로 비교한다. |
| `fx_wiz::the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard` | 벤치 본문에서 탐색과 설정 단추를 모두 눌렀다. | 본문 탐색은 후보 주소만 생성하고 설정 창을 열지 않는지 본다. Bench 더보기의 벤치 설정을 선택한 뒤에만 설정 창이 열리는지 확인한다. |
| `fx_wiz::a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation` | DUT나 벤치가 없을 때 본문 사전 점검 단추로 선택을 시작했다. | Bench 더보기의 사전 점검에서 시작한다. DUT·벤치 선택과 취소, 재시작, 연결 확인 및 전달된 파일·요청을 검증한다. |
| `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | 꺼진 모든 벤치 동작의 이유를 본문에서 찾았다. | 여섯 상태에서 본문 제어·안전 상태 사유 또는 Bench 더보기의 이름별 우측 이유를 대응시키고 팔레트·벤치 페이지와 대조한다. 무장 유지도 미무장 상태에는 더보기에서 이유를 확인한다. |
| `lang::panels::the_problems_panel_labels_are_drawn_in_the_window_language` | 문제 층 하나에 네 심각도와 현재 여부를 전부 표시하는 긴 문구를 기대했다. | 영어·한국어로 바꿔 열린 문서 제목과 파일, 텍스트·레지스트리 각각 0건, DUT/벤치 층의 사용 불가 사유를 확인한다. |
| `fx_wiz::the_bench_page_asks_for_the_panels_requests_by_the_panels_way` | 연결된 상태의 본문에서 검사 단추와 거부 이유를 찾았다. | 벤치 페이지와 본문의 탐색·연결, Bench 더보기의 꺼진 사전 점검 행을 확인한다. 거부된 조작은 추가 요청을 만들지 않아야 한다. |
| `fx_ui3::palette::the_breakpoint_commands_are_off_with_the_lists_reason` | 팔레트의 목록 보기 뒤 Home으로 첫 중단점을 선택해 명령 이유를 확인했다. | 조립이 중단점 탭과 목록 포커스를 함께 연다. 기존 Home 키로 실제 항목을 선택한 뒤 목록과 팔레트의 세 명령이 같은 상태를 나타내는지 확인한다. |
| `run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion` | 중지 동작의 기존 텍스트 단추를 눌렀다. | 실행 도구줄의 중지 아이콘을 누른다. 다른 중지 진입점과 함께 요청 하나, 엔진 수신 확인, 실제 완료의 시간 순서를 검증한다. |
| `start::commands::the_seven_menus_fit_and_help_opens_in_the_current_window` | 최근 항목의 거부 이유가 메뉴 이름 끝에 붙어 있는지 보았다. | 병합 전에 UIX에서 수정했다. 항목 이름·오른쪽 이유·키 폭·구분과 도움말의 현재 창 열기를 대조하며 병합 직후 통과했다. |
| `start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | Windows 경로로 만든 이름으로 파일 행을 찾아 Enter를 눌렀다. | 프로젝트 기준 표시 경로 tests/notes.hbt를 찾아 Enter로 연다. 탭, 열린 파일과 처음 원문 행을 확인한다. |
| `start::launch::a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit` | 거절된 레이아웃 문자열에 예전 기본 레이아웃을 적용하고 종료 시 파일을 검사했다. | 병합 전에 UIX에서 수정했다. 현재 기본 활성 패널, 알림 하나와 다음 종료 시 거절된 원문 그대로의 저장을 확인하며 병합 직후 통과했다. |
| `start::launch::a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice` | 잘못된 UI 상태 파일에서 예전 기본 레이아웃과 알림 하나를 기대했다. | 병합 전에 UIX에서 수정했다. 현재 기본 활성 패널이 보이고 상태 파일을 거절한 알림이 한 번인지 검증하며 병합 직후 통과했다. |
| `start::launch::unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable` | 앱 폴더를 알 수 없을 때 예전 레이아웃과 설정의 사용 불가 상태를 확인했다. | 병합 전에 UIX에서 수정했다. 현재 기본 활성 패널과 한 번의 알림, 설정 명령의 거부 상태를 확인하며 병합 직후 통과했다. |
| `start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned` | 비동기 스캔이 끝나면 기존 파일 행 이름과 구역을 비교했다. | UI 상태를 기다리는 시작 순서와 스캔 중 셸 표시를 유지한다. 스캔 후 기본 세 구역의 순서·수·아이콘과 슬래시 기준 두 파일의 경로·수·아이콘을 확인한다. |
| `start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 폴더를 선택한 뒤 이전 경로 표기로 조립 시험의 파일 행을 기대했다. | 선택한 폴더의 기본 세 구역·파일 및 / 표시 경로를 같은 독립 기대값으로 검사한다. 선택 취소는 원래 창·폴더 상태를 유지해야 한다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | 모든 CSV/변환 텍스트 화면 위에 같은 Read-only 띠를 기대하고 표의 일곱 열을 비교했다. | CSV 표의 파일 제목·행 수·슬롯 수·읽기 전용·여덟 열과 원문 줄 매핑을 검사한다. 실제 CSV 내보내기와 파일 메뉴를 통해 변환 바이트·거부 원문을 대조하고 편집·저장 거부 및 실행 취소를 확인한다. |

추가 회귀 `both_mode_buttons_fit_at_ui14`는 UI 기준 14에서 Tests·Folders에 실제로 쓰는 본문 12.25 DIP와 양쪽 안 여백 각 3.5 DIP를 검증한다. `result_scene_selects_rails_evidence_among_three_saved_outcomes`는 두 언어에서 세 기록의 실제 DUT·판정·위치·툴팁과 선택된 실패의 사건 22를 대조한다. 촬영과 시험은 고정된 수기 머리와 원본 사건 본문을 함께 쓴다.

### 4. 내장 글꼴과 같은 조건에서 잰 실행 파일 크기

IBM Plex Sans KR Regular·SemiBold는 UI에, D2Coding은 원문 편집기에 적용한다. `source_rows_paint_korean_and_english_in_d2coding`과 `studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`가 한국어와 영어의 실제 Windows 글꼴 선택을 확인한다. V와 K의 같은 dev 빌드에서 `hbstudio.exe`는 66,715,136바이트에서 75,885,568바이트가 됐다. 차이는 +9,170,432바이트다. [V 측정](../../../g1/target/uix/base-size.txt) · [K 측정](../../../g1/target/uix/K-size.txt)

| 묶은 파일 |공식 원본과 판 | 바이트 | SHA-256 | 라이선스 본문 |
|---|---|---:|---|---|
| IBMPlexSansKR-Regular.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,533,776 | `193af4c0c4f979251edd13708ea4c3eb4d0d07f9352b3d2a58b43b042767183b` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| IBMPlexSansKR-SemiBold.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,481,868 | `c1640995dae522401987918ac5caf90c2d7ecc90552216b653c97754fa941eb3` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| D2Coding.ttf | [NAVER D2Coding VER1.4.0](https://github.com/naver/d2-coding-font/releases/tag/VER1.4.0) | 4,119,796 | `d5f2b6bf5b1826cfbf3734c70582f0cd42ea2e1d6c2636ae681b612bc9c5682f` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-D2Coding.txt) |

### 6. 장면 재현

g1에서 아래 명령을 실행했다. 최종 24장면 × 4종의 촬영 로그 시간은 209.6초다. 크기, PNG 청크 CRC와 96개의 서로 다른 그림, 갤러리의 링크·썸네일 경로가 일치했다. [최종 촬영 원문](../../../g1/target/uix/join-final-gallery.log) · [최종 96장 갤러리](../../../g1/target/uix/shots/index.html) · [96장 파일 검증](../../../g1/target/uix/join-verified.log) · [후보 9장 픽셀 대조](../../../g1/target/uix/join-manual-final.log)

```powershell
.\ops\env.ps1
.\crates\hbstudio\examples\uix\capture.ps1
```

### 설명서 사진 후보

설명서의 기존 사진 아홉 자리와 한국어 One Dark 장면의 대응이다. 좌표는 1400 × 860 원본의 왼쪽 위가 (0, 0)인 실제 픽셀이다. 생성한 PNG를 다시 열어 원본과 같은 위치의 알파·빨강·초록·파랑 값이 모두 일치하는지 대조했다.

| 기존 사진과 설명서의 자리 | 원본 장면 | 왼쪽 위 | 가로 × 세로 | 담긴 내용과 후보 |
|---|---|---|---|---|
| `example-source.png` · 빠른 시작 / 예제 열기 | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | (0, 0) | 1400 × 860 | 전체 주 창. boot.hbt의 시뮬레이션 중단 줄, 왼쪽 탐색기와 아래 실행 패널. [후보 그림](../../../g1/target/uix/manual/example-source.png) |
| `welcome.png` · 화면 둘러보기 / 처음 띄운 창 | [uc01-welcome-ko-dark.png](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | (0, 0) | 1400 × 860 | 프로젝트를 열기 전의 환영 탭. 시작 동작 네 개와 최근 폴더. [후보 그림](../../../g1/target/uix/manual/welcome.png) |
| `statusbar.png` · 화면 둘러보기 / 상태 표시줄 | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | (0, 835) | 1400 × 25 | 왼쪽·오른쪽의 패널 아이콘, 현재 줄·열, 고른 DUT·벤치·대상. [후보 그림](../../../g1/target/uix/manual/statusbar.png) |
| `explorer.png` · 탐색과 파일 찾기 / 탐색 패널 | [uc03-project-ko-dark.png](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | (0, 30) | 270 × 805 | 왼쪽 프로젝트 패널. 테스트·폴더 선택, 세 구역, boot.hbt의 고른 테스트와 선택된 DUT. [후보 그림](../../../g1/target/uix/manual/explorer.png) |
| `problems.png` · 검사 / 문제 패널 | [uc04-problems-ko-dark.png](../../../g1/target/uix/shots/uc04-problems-ko-dark.png) | (271, 585) | 838 × 250 | 아래의 실제 문제 패널. diagnostic.hbt의 층별 건수와 풀리지 않은 명령의 줄·열 및 원인. [후보 그림](../../../g1/target/uix/manual/problems.png) |
| `run-panel.png` · 실행 / 실행·디버그 패널 | [uc07-debug-ko-dark.png](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | (271, 585) | 838 × 250 | 아래 실행 패널. 중단점에서 멈춘 시뮬레이션의 실행 위치, 관찰값과 시계, 디버그 제어. [후보 그림](../../../g1/target/uix/manual/run-panel.png) |
| `results.png` · 실행 / 결과 보기 | [uc08-results-ko-dark.png](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | (271, 585) | 838 × 250 | 아래 결과 패널. 선택한 시뮬레이션 기록의 실패 칩, 판정 나무, 상세와 기록 걷기 제어. [후보 그림](../../../g1/target/uix/manual/results.png) |
| `bench.png` · 벤치 / 벤치 패널 | [uc09-bench-ko-dark.png](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | (0, 30) | 270 × 805 | 왼쪽 벤치 패널. bench 파일·연결 전 상태, 제어의 사유와 역할·장비 나무. [후보 그림](../../../g1/target/uix/manual/bench.png) |
| `pack-manager.png` · 팩 관리 / 팩 관리자 | [uc12-packs-ko-dark.png](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | (271, 30) | 838 × 554 | 가운데 팩 관리자 탭. 선택된 std와 출처·라이선스·내용, 목록, 설치·허가 제어. [후보 그림](../../../g1/target/uix/manual/pack-manager.png) |

프로젝트와 벤치는 왼쪽 패널, 문제·실행·결과는 가운데 열의 아래 패널, 팩 관리자는 아래 실행 패널 위에 있는 가운데 탭을 잘랐다. 문제 패널에는 진단을 선택한 전용 장면 `uc04-problems`를 사용한다. 사진 채택과 기존 설명서의 대체 텍스트 변경은 소유자가 결정한다.

최종 갤러리에서 다시 만들 때는 g1 PowerShell에서 `.\target\uix\join-manual.ps1`을 실행한다. `-Since`에 촬영 시작 시각을 넘기면 96개 원본의 갱신 시각도 검사한다. 스크립트는 24장면의 영·한 × 두 테마 링크, 패널 경계와 원본 규격을 확인하고 PNG 아홉 장을 다시 열어 모든 픽셀을 비교한다. [생성·대조 스크립트](../../../g1/target/uix/join-manual.ps1)

[아홉 후보의 픽셀 대조 기록](../../../g1/target/uix/join-manual-final.log)

### 8. 기본 병렬 검증

최종 core gate의 시험 결과 요약 72개에서 2,725개 통과, 실패·무시·필터 제외 0개를 확인했다. UIX-B 보고의 조립 시험 24개는 최종 게이트 로그의 각 시험 이름과 통과 상태를 대조했다. [전체 core gate 원문](../../../g1/target/uix/join-final-core.log)

## 설계 결정과 이유

키트는 공통 표시 크기·도구·대화 틀을, 셸은 닫기·포커스·메뉴와 배치를, 뷰는 모델 값과 조건별 제어를 맡는다. 확대 키는 두 글꼴을 한 설정 변경으로 저장하고 다시 읽는다. 읽는 중·잘못된 값·변경된 설정 파일·범위 끝에서는 이유를 표시한다. [설정 구현](../../../g1/crates/hbs_workspace/src/settings.rs) · [실제 확대 키와 저장 회귀](../../../g1/crates/hbstudio/tests/start/zoom.rs)

검토 화면의 에이전트와 턴은 제안 수신 시점의 모델 값이다. 실행 결과 칩은 저장된 판정에서 계산하고 활성 창의 데이터와 분리한다. 알려지지 않은 출처, 미완료 기록 또는 읽기 오류는 해당 상태와 이유를 표시한다. [검토 모델](../../../g1/crates/hbs_assist/src/review_state.rs) · [실행 기록 요약](../../../g1/crates/hbs_runs/src/summary.rs) · [기록 표시 시험](../../../g1/crates/hbs_view_results/tests/results/fx_ui2d.rs)

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

비교표의 다섯 이의 A44·C7·C9·B36·B38은 위 판정에 따라 수용했다. 최초 수정 회차 J6의 메뉴 거부 이유 위치는 소유자 판정 J10으로 갱신해 오른쪽 키 칸에 보인다. review-2 F10은 주도 세션이 후속으로 둔 변환기 API다. hbs_plan은 CSV 문자열 또는 거부 목록을 제공하며, 현재 뷰가 성공 행의 셀·원문 범위와 번역된 거부 사유를 대응한다. 변환기에서 이 구조를 직접 공개하는 일은 후속이다. [소유자 판정](owner-review.md) · [수정 지시](fix-2.md)

## 의존성과 lock 변경

이번 소유자 검토 회차에서 Cargo 매니페스트·Cargo.lock·허용 의존성 문서는 바뀌지 않았다. 기존 V 단계의 자기 창 촬영용 의존성, 번들 글꼴과 SVG 고지는 유지한다. [허용 의존성](../../../g1/docs/architecture/dependencies.md) · [글꼴·아이콘 고지](../../../g1/crates/hbs_ui/NOTICE.md)

## 리드에게 요청

최종 화면을 검토하고 설명서 후보 아홉 장의 채택과 기존 사진 설명의 변경 여부를 결정해 주세요. 실장비 안전·연결·검증은 이번 촬영의 검증 수준에 포함되지 않는다. [최종 96장 갤러리](../../../g1/target/uix/shots/index.html)

REPORT UIX f3ccf398e38606d93f81f42dda9feaa55ab43d5d gate=PASS
