# BB3-FIX-UI 보고
- rev: 21 | package: BB3-FIX-UI | status: done
- branch: pkg/BB3-FIX-UI | commit: 712fd84f8f0e9a7bb692941c9fcb6a6a3bee96d9 | gate: PASS

## 변경 요약

결함 번호마다 한 일, 근거, 그것을 잡는 시험이다.

- **UI-F1 (주요) 고침.** 넘치는 영역마다 키트의 `Scrollbar`가 넘친 방향에 보인다(`ux.md` 4절, J57).
  - 지목된 곳:
    - 검토 상세(`hbs_view_review`): 바뀐 줄 목록의 세로와 가로 막대, 상세 자체의 세로 막대. 목록은 가장 넓은 줄을 재어 그 폭으로 가로로 넘긴다. 가장 넓은 줄은 비교를 백그라운드에서 지을 때 코드 글꼴의 칸 수로 고른다. 조각을 바꾸면 첫 줄부터 보인다. 시험 `src/tests.rs`의 `overflowing_fragment_lines_and_a_low_detail_show_the_kit_bars`.
    - 벤치 패널: `tests/panel/mod.rs`의 `a_panel_taller_than_its_region_shows_the_kit_bar`.
    - 벤치 설정: 본문 막대. 단계 줄이 `flex_1().min_h_0()`라 본문 높이로 줄어 아래 행에 닿을 수 없었으므로 줄지 않게 했다. 시험 `tests/setup/mod.rs`의 `a_body_lower_than_its_rows_shows_the_kit_bar`.
    - 모니터: 상세의 막대, 그리고 관측 목록의 막대(`set_scrollbar`). 시험 `tests/session/mod.rs`의 `details_taller_than_their_place_show_the_kit_bar`.
  - 같은 꼴을 더 찾아 고친 곳:
    - CSV 상세: `tests/part2/csv_grid.rs`의 `csv_details_taller_than_their_place_show_the_kit_bar`.
    - 환영 쪽: `src/lib.rs`의 `a_page_taller_than_the_window_shows_the_kit_bar`.
    - 새 프로젝트 마법사: `hbstudio` `tests/fx_newprj/steps.rs`의 `a_step_taller_than_its_window_shows_the_kit_bar`.
    - 상태 표시줄의 가로 막대: `shell_tests.rs`의 `region_keys_recover_hidden_focus_and_reveal_status_items`에 단언을 더함.
    - 키트의 고르기 목록, 콤보박스, 편집기 메뉴: `a_list_longer_than_its_rows_shows_the_kit_bar`, `more_candidates_than_the_rows_show_the_kit_bar`, `a_menu_longer_than_its_rows_shows_the_kit_bar`.
    - 단계 보기의 레인 칸과 역할 목록: `the_lane_pane_builds_only_its_visible_rows`에 단언을 더함. 막대를 켜자 역할 하나에도 막대가 보였다. 두 목록의 높이가 목록의 1 DIP 포커스 테두리 위·아래를 빼먹어 2 DIP 넘쳤기 때문이다. 높이에 2 × 선을 더했다.
    - 설정의 모르는 키 목록: `many_unknown_keys_build_only_the_rows_the_list_shows`에 단언을 더함.
  - 남긴 곳과 이유:
    - 다이어그램 범례 `drawing.rs:338`의 `overflow_y_scroll`: 높이 제한이 없는 줄 바꿈 행의 항목이라 넘치지 않는다. 넘김은 둘레의 정보 영역이 막대와 함께 맡는다.
    - `hbs_view_run`의 Output 탭(`panel.rs:1370`)과 실행 전 확인의 줄 목록(`review.rs:142`): BB3-FIX-OP의 크레이트다. 「리드에게 요청」에 적었다.
    - `hbs_ui/examples/gallery`: 개발용 견본이다.
- **UI-F5 (경미) 고침.**
  - `Menu`가 행의 폭을 그 행의 낱말(이름, 오른쪽 칸, 화살표)로 기억한다. 같은 언어와 크기에서는 바뀐 행만 잰다. 기억은 지금 항목의 행만 둔다.
  - 잰 값: 이유나 키가 있는 200항목 메뉴에서 이유 하나를 바꾸면, 앞에는 200행(행마다 `shape_line` 둘)을 다시 쟀고 지금은 1행을 잰다. 언어를 바꾸면 200행을 다시 잰다.
  - 시험: `src/menu.rs`의 `a_refresh_shapes_only_the_rows_whose_words_changed`(시험용 카운터).
- **UI-F6 (경미) 고침.**
  - `hbs_plan::words`에 `relative_length`(`Relative · 3 s` / `상대 · 3 s`)와 `slot_unknown`(`Unknown (slot n)` / `모름(슬롯 n)`)을 더했다. `length`의 슬롯 길이도 이 함수를 쓴다.
  - 단계 보기: Timeline 머리, 고른 카드 머리의 `계획`, Details의 계획 키(`POSITION`), `repeat`의 슬롯 횟수, 슬롯 값.
  - 다이어그램: 머리의 `계획`(`POSITION`), `Repeat count Unknown (slot n)`.
  - 시험: `hbs_plan` `words.rs`의 `a_relative_span_and_a_slot_s_unknown_are_the_plan_s_words`, `hbs_view_steps` `rows.rs`의 `a_slot_count_and_a_slot_value_say_the_plan_s_unknown`, `fx_lane.rs`의 `the_chosen_card_draws_its_windows_as_lanes_on_one_axis`(두 언어 머리), 다이어그램 `tests/diagram/mod.rs`의 `a_slot_count_says_its_unknown_in_the_plan_s_words`.
- **UI-F7 (경미) 고침.**
  - 문서 탭이 없으면 `보기: CSV`, `테스트 형식 전환`, `테스트 파일 내보내기`의 이유가 `열린 문서 탭 없음`이다. 문서 탭이지만 테스트 문서가 아니면 그대로 `이 탭에 해당 보기가 없음`이다.
  - 시험: `hbstudio` `tests/fx_ui1b/views.rs`의 `the_view_items_say_why_without_a_tab_and_on_a_csv_tab`.
- **J96의 8 고침.**
  - `.csv` 탭에서 `보기: 원문`(메뉴의 `원문 (.hbt)`)은 `쓸 수 없음(이 탭에 해당 보기가 없음)`이다. CSV 원문은 `보기: CSV`가 고른다.
  - TOML 탭(DUT 폼)에서는 원문으로 돌아가는 길(FR-UXA-17, 기존 시험 `stage3/views.rs`)이라 그대로 두었다. 「리드에게 요청」의 2에 적었다.
  - 시험: 위의 `the_view_items_say_why_without_a_tab_and_on_a_csv_tab`.
- **UI-F8 (경미) 고침.**
  - 같은 언어와 크기에서 그려진 칩은 폭을 그대로 쓴다. 새 칩은 넷(`CHIPS_MEASURED_AT_ONCE`)까지 그 갱신에서 잰다. 그 이상(많은 칩의 언어나 크기 바꿈)은 백그라운드에서 재고, 그동안은 아직 붙은 칩만 남는다.
  - 시험: `src/tests.rs`의 `the_attachment_strip_is_the_attachments_in_the_frame_after_a_change`(첫 첨부, 셋 가운데 하나 떼기, 둘 더 붙이기를 바뀐 바로 다음 프레임에서 본다).
- **UI-F9의 화면 몫 (경미) 고침.**
  - 벤치: `ledger_status` 필드를 지웠다. 상태 선택자의 글은 디버그 선택자 클로저 안에서 `ledger_line()`으로 짓는다(디버그·시험 빌드에서만 돈다). 시험 `tests/panel/mod.rs`의 선택자 단언(전부터 있음)과 `a_panel_taller_than_its_region_shows_the_kit_bar`.
  - 결과: 시작한 쪽의 사실은 `HeaderFact::line`(키 없음)이다. 키트의 새 `UiStyle::section_line`으로 줄을 가로질러 그린다. 다시 자르거나 빈 키로 채우지 않는다. 시험 `tests/results/started_by.rs`의 `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`(온전한 글이 한 라벨로 그려짐).
- **UI-F10 (경미) 문서와 확인.**
  - `hbs_view_steps.md`의 「마무리」에 점선 상자, 역할 행의 표지 줄임을 적었다.
  - `slots.rs:414`의 조건을 확인했다: 레일은 이 파일의 카드만 그리므로(`local_cards`) 다른 파일의 카드에 닿지 않는다. 그래서 코드는 고치지 않고 주석과 문서에 그 사실을 적었다.
  - 시험: `fx_lane.rs`의 `a_card_of_another_file_is_not_in_the_rail_and_takes_no_lane`. 줄 id가 같은 다른 파일의 대기 카드는 그려지지 않고, 이 파일의 카드는 레인을 그리고 상자는 그리지 않는다.
- **UI-F11의 클립보드 몫 (경미) 고침.**
  - 새 `hbs_ui::clipboard`가 클립보드에 글이 있는지를 안다. 붙여넣기 가용성은 이 앎을 묻는다.
  - 키트와 뷰의 모든 쓰기는 `write_text`로 쓰고 그 자리에서 앎을 고친다. 편집기의 붙여넣기는 읽은 답을 둔다. 창이 다시 활성이 되면 편집기가 `forget`을 부른다. 그다음 처음 물을 때 한 번 읽는다.
  - 시험: `src/clipboard.rs`의 `the_kit_reads_the_clipboard_once_until_it_forgets`(읽기 횟수), `hbstudio`의 `clipboard_availability_matches_in_edit_menu_and_palette`(활성인 채로 다른 프로그램이 비우면 앎이 그대로이고, 다시 활성이 되면 바뀌며, 앱의 복사는 곧바로 글 있음).
- **UI-F12 (경미) 고침.**
  - `problems.rs`의 시험에 한국어와 경로가 사실에 없음을 더했다.
  - `context_menu.rs`의 시험은 두 언어로 돈다(위 F11과 같은 시험).
  - `kit.rs`의 시험은 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`이다: 아이콘마다 그리는 바이트가 그 이름의 묶인 파일이고, 묶인 폴더에 남는 파일이 없다. 고지 문장 확인은 수 한 줄만 남겼다.
- **J96의 9.** 용어집에 `PC 저장소`, `제어 상실`, `변환할 수 없음`, `대응 없음`, `통전 가능성 남음`을 더했다. 이 꾸러미가 새로 고정 어휘에 넣은 낱말은 없다.
- **J96의 10. 장면 도구.**
  - `capture.ps1`은 lock을 쥔 뒤, 첫 장 전에 `target\uix\shots\`를 비운다(연결된 폴더나 다른 자리면 멈춘다).
  - 모니터의 열린 머리 메뉴를 장면 `uc10-monitor-menu`로 나눴다. 그 그림 8장(`uc10-monitor-menu-{en,ko}-{dark,light}`, 각각 기본과 `-zoom+4`)이 `shots\`, 장 수, 갤러리에 든다.
  - 행렬은 25개 장면, 176장(보통 100, +4 72, −2 4)이다. 예제 시험 이름은 `capture_matrix_has_100_default_and_76_zoomed_files`다.
  - 환영 장면의 최근 폴더는 `C:\EXAMPLE\bench-demo`다.
  - 장면을 찍지는 않았다(창 금지).

### 사람이 보는 글이 바뀐 곳(전 → 뒤)

| 자리 | 전 | 뒤 |
|---|---|---|
| 단계 보기 Timeline 머리(영어) | `relative · 3 s` | `Relative · 3 s` (한국어 `상대 · 3 s` 그대로) |
| 단계 보기 Rows의 슬롯 횟수(영어) | `Repeat unknown (slot 3)` | `Repeat Unknown (slot 3)` (한국어 그대로) |
| 다이어그램 사슬의 슬롯 횟수(영어) | `… · Repeat count unknown (slot 3)` | `… · Repeat count Unknown (slot 3)` (한국어 그대로) |
| 문서 탭이 없을 때 「보기 → CSV」, `보기: CSV`, `테스트 형식 전환`, `테스트 파일 내보내기`의 이유 | `쓸 수 없음(이 탭에 해당 보기가 없음)` / `Unavailable (no such view for this tab)` | `쓸 수 없음(열린 문서 탭 없음)` / `Unavailable (no open document tab)` |
| `.csv` 탭의 「보기 → 원문 (.hbt)」, `보기: 원문` | 켜짐(CSV 원문을 고름) | `쓸 수 없음(이 탭에 해당 보기가 없음)` |
| 결과 보기 상세의 시작한 쪽 | 키 칸 `시작`, 값 `AI 에이전트 · Claude · 허용됨` | 키 칸 없이 한 줄 `시작 · AI 에이전트 · Claude · 허용됨`(모르는 철자의 줄도 같음) |
| 장면 도구의 환영 장면 최근 폴더 | 촬영 worktree의 절대 경로 | `C:\EXAMPLE\bench-demo` |

글자 그대로는 같고 그리는 모양만 바뀐 곳: 단계 보기·다이어그램 머리의 `계획`은 이제 `painted_text`다(선택자 `text:계획`).

## 수용 기준별 근거

1. 항목마다 고침과 창 없는 시험이 위 「변경 요약」에 있다. 문서만 고친 것은 F10 앞부분, J96의 9, 장면 도구다. 장면 도구는 행렬 시험이 장 수를 본다.
2. 사람이 보는 글의 전과 뒤는 위 표에 있다.
3. 핵심 gate PASS(아래).

## 설계 결정과 이유

- **검토 줄의 가로 폭.** `uniform_list`의 `Unconstrained`는 한 행을 재어 폭을 정한다. 가장 넓은 줄을 코드 글꼴의 칸 수(한글·한자·전각 2)로 백그라운드에서 고르고 그 줄을 잰다. 코드 글꼴(D2Coding)은 넓은 글자가 좁은 글자의 두 배라 칸 수가 폭의 순서와 같다. 탭은 한 칸으로 센다.
- **클립보드의 앎.** gpui에는 「글이 있는가」만 묻는 API가 없고 Windows의 읽기는 글, 그림, 파일을 모두 읽는다. 그래서 앎을 키트에 두고 창 활성에서 버린다. 한계: 창이 활성인 채로, 활성이 되지 않은 프로그램이 쓴 클립보드는 다음 활성이나 붙여넣기까지 모른다. 붙여넣기 키와 명령은 늘 그때 읽는다. `hbs_ui.md`에 적었다.
- **칩을 그 자리에서 재는 수.** 넷(칩마다 짧은 줄 일곱 이하)이다. 첫 첨부와 보통의 한두 개는 곧바로 그리고, 많은 칩의 언어·크기 변경은 백그라운드에 둔다. 칩 찾기는 id의 `BTreeMap` 한 번이라 첨부 수에 대해 선형이다.
- **결과의 시작한 쪽.** 글은 `hbs_record`가 지은 한 구절이라 키가 없다. 키트에 `section_line`(같은 틀, 키 칸 없음)을 더했다. `hbs_record`(범위 밖)에 구조를 더하지 않았다.
- **단계 레인·역할 목록의 높이.** 막대를 켜니 목록 테두리 2 DIP를 빼먹은 넘침이 드러났다. 높이에 테두리를 더했다(검토 목록이 전부터 쓰던 꼴).
- **벤치 설정의 단계 줄.** 본문을 넘기려면 줄이 줄지 않아야 한다. 앞에는 낮은 창에서 아래 행이 잘려 닿을 수 없었다.
- **공개 표면에 더한 것.**
  - 키트: `Picker::scrollbar_frame`, `ComboBox::scrollbar_frame`, `DocumentEditor::menu_scrollbar_frame`, `UiStyle::section_line`, `clipboard` 모듈.
  - 뷰: `NewProjectWizard::scrollbar_frame`, `StepsView::list_scrollbars`, `SettingsView::unknown_scrollbar`, `TestFormatView::details_scrollbar`(fixtures).
  - `hbs_plan::words`: `relative_length`, `slot_unknown`.
  - 모두 계약 문서에 적었다.

## gate 출력

```text
[gate] Selection: owners of changed files [hbs_plan, hbs_shell, hbs_ui, hbs_view_bench, hbs_view_conversation, hbs_view_diagram, hbs_view_dut, hbs_view_monitor, hbs_view_packs, hbs_view_results, hbs_view_review, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_view_welcome, hbstudio]; crate entries []; readers of changed files [hbs_view_problems (docs/interfaces/hbs_view_source.md), hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbs_workspace (docs/interfaces/hbs_ui.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2699 file(s) from 81 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 526 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- J96의 8은 `.csv` 탭만 끈다. TOML 탭의 메뉴 이름 `원문 (.hbt)`는 그대로 TOML 원문을 고른다. DUT 폼에서 돌아가는 길이라서다(「리드에게 요청」의 2).
- F11의 한계(위 설계 결정).
- F8: 새 칩이 다섯 이상 한꺼번에 오면 그 칩들은 백그라운드 재기가 끝날 때까지 그려지지 않는다(남은 칩은 그려지고 뗀 칩은 곧바로 사라진다).
- 창으로 볼 것(소유자 확인 필요):
  - 새 막대들의 실제 모양: 상태 표시줄 아래 끝의 가로 막대, 검토 줄의 가로 막대와 띠 바탕.
  - +4 화면의 레인·역할 목록 높이(2 DIP 늘어남).
  - 장면 도구의 새 장면 8장.

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

- `docs/manual/README.md`
  - 693, 1246, 1283, 5041, 7037행 근처의 「보기: 원문」: `.csv` 탭에서는 꺼진다(`쓸 수 없음(이 탭에 해당 보기가 없음)`). 그 탭의 CSV 원문은 「보기: CSV」다. 「읽기 전용 보기(`.csv` 탭)에서도 꺼지지 않아」를 고친다. 838행 근처의 「「보기: 원문」으로 먼저 바꾸세요」도 `.hbt` 탭의 이야기로 한정한다.
  - 문서 탭이 없을 때 「보기 → CSV」의 이유는 「열린 문서 탭 없음」이다.
  - 762행 「붙여넣기」: 다른 프로그램에서 복사한 글은 앱 창으로 돌아온 뒤 메뉴·팔레트에 반영된다.
  - 단계 보기 Timeline 머리 `Relative · 3 s`, 슬롯 횟수 `Repeat Unknown (slot n)`, 다이어그램 `Repeat count Unknown (slot n)`(영어 글을 싣는 곳이 있으면).
  - 결과 보기의 시작한 쪽 줄은 키 없이 한 줄이다(1545, 1872행 근처).
  - 넘치는 곳의 막대: 검토 상세, 벤치 패널·설정, 모니터 상세·목록, CSV 상세, 환영 쪽, 새 프로젝트 마법사, 상태 표시줄, 팔레트·콤보·완성 메뉴, 단계 레인·역할, 모르는 설정 목록.
- `docs/spec/functional-spec.md`
  - 보기 명령의 가용성(위 둘).
  - 붙여넣기 가용성이 클립보드를 아는 방식.
  - 막대의 자리 목록.
  - 결과 보기 시작한 쪽 줄(1019행 근처).
- `docs/architecture/code-map/`
  - `app.md` 413, 556행: 시험 이름 `the_kit_notice_counts_the_icons_and_names_the_bundled_faces`는 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`이다.
  - `app.md` 1444행: `capture_matrix_has_96_default_and_72_zoomed_files`는 `capture_matrix_has_100_default_and_76_zoomed_files`다. 25개 장면, 176장, `uc10-monitor-menu` 장면, 옛 그림 지우기, 환영 장면의 가짜 경로를 반영한다.
  - `hbs_ui` 파일 지도에 `src/clipboard.rs`(클립보드의 앎), `surface.rs`의 `section_line`, 메뉴 폭의 기억을 더한다.
  - `hbs_view_review`의 `LineScroll`, `widest_line`.
  - `hbs_view_conversation` `chip_strip.rs`의 `CHIPS_MEASURED_AT_ONCE`.
- `docs/process/handover.md` 231행: 시험 이름이 바뀌었다(위와 같음). 열린 일로 「`hbs_view_run`의 막대 없는 두 곳」(아래 요청 1)을 둔다.

## 리드에게 요청

1. **BB3-FIX-OP의 크레이트 `hbs_view_run`.**
   - Output 탭(`src/panel.rs:1370`, `run-output`)과 실행 전 확인의 줄 목록(`src/review.rs:142`, 높이 180 DIP의 `uniform_list`)이 막대 없이 넘긴다(UI-F1의 같은 꼴).
   - `src/panel.rs:1218`의 `lang.label("Plan", "계획")`은 UI-F6의 같은 꼴이다(`hbs_plan::words::POSITION`, 실행 보기는 `hbs_workspace::plan_words`로 닿는다).
2. **J96의 8과 TOML 탭.** 메뉴 항목 이름이 `원문 (.hbt)`인데 TOML 탭(DUT·벤치 문서)에서는 TOML 원문을 고른다. DUT 폼에서 원문으로 돌아가는 길이라(FR-UXA-17) 끄지 않았다. 메뉴 이름을 「원문」으로 할지, TOML 탭에서도 끌지 판정해 주세요.
3. **보호 경로.** `crates/hbstudio/Cargo.toml`의 `[[example]] uix_scenes` 주석이 「its 96 default and 72 zoomed captures」라고 한다. 지금은 100과 76이다.
4. **용어집.** BB3-FIX-OP가 `ux.md`에 새 이유 낱말(예: 열린 프로젝트가 바뀐 경우)을 더하면 그 낱말도 용어집 3장에 들어가야 한다(J96의 9의 「이번에 새로 고정 어휘에 드는 낱말」). 이 꾸러미는 그 글자를 모르니 병합 뒤 문서 꾸러미에서 더해 주세요.

REPORT BB3-FIX-UI 712fd84f8f0e9a7bb692941c9fcb6a6a3bee96d9 gate=PASS
