# FU3-PLAN 보고
- rev: 21 | package: FU3-PLAN | status: done
- branch: pkg/FU3-PLAN | commit: 569927ec821b81e20be073072b54a729e1260e2c | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다(영어로 왔다. 쓰기 도구가 하위 에이전트의 보고 파일 쓰기를 막았다).
>
> 에이전트가 알린 사고: 상대 경로로 쓴 두 파일(`crates/hbs_plan/src/scenario_csv/forward.rs`, `values.rs`)이 main 작업 트리 `D:\hbstudio`에 들어갔다. 에이전트가 곧 `git -C D:\hbstudio checkout -- <두 파일>`로 되돌렸다. 주도 세션이 확인했다: main의 `git status --porcelain --untracked-files=all`과 `git diff HEAD`가 비고 HEAD는 `0a894965`다. 커밋이나 push는 없었다.

## 변경 요약
Base b93b2d44. Six commits: f4ea4f2a, a404e125, a3792e77, 30d79652, a8f1664c, 569927ec.

- **P1, fixed: CSV refusal for a line with no mapping.** New `Reason::Unmapped`, worded 대응 없음 / No mapping. It covers three cases:
  - no CSV command for the action, read or wait: detail `역할.동작`, for example `probe.reset`
  - no key for an argument: `역할.동작 · 인자`
  - no `expected` key: `역할.동작 · expected`
  - `Unresolved` keeps its diagnostic meaning only, including a CSV command name that no pack declares.
  - `Reason::label(Language)` is now the one table of reason words, and `Refusal::detail_in(Language)` gives the detail per language. Both languages work.
  - The new word is in ux.md §3, in the "변환할 수 없음" row's 근거 column. It cannot go in the label column, because the hbs_schema test ties that column to `StatusWord`.
  - Tests: `hbs_plan` `tests/scenario_csv`, `a_line_without_a_csv_form_has_no_mapping_with_its_role_and_member` (the line-5 expectation is now `Unmapped`). `hbs_view_source` `tests/part2/csv_grid.rs`, `a_refusal_row_shows_the_converter_s_reason_and_detail`.
  - Pictures: `target\uix\shots\uc04-csv-refused-{en,ko}-dark.png` (line 22 shows "No mapping" / "대응 없음" with `probe.reset`), crop `target\fu3\crop-p1-csv-refused-en.png`.
- **P2, fixed: views draw the plan's and converter's structure.**
  - Converter: `Format::csv_table(hbt, registry) -> Result<CsvTable, Vec<Refusal>>`. `CsvRow` carries `line`, `record`, `cells: [String; 6]` (before quoting) and `source` (slot line, own line). `convert` now uses `csv_table(..).text()`, and its bytes are the same as before.
  - CSV grid: `hbs_view_source` `csv_grid.rs` draws the converter's rows and refusals directly. Its own cell splitting, CSV unquoting, reason table and row walk are gone.
  - Plan words: new pure module `hbs_plan::words`. `Words` holds chunks where a line may break; there are also `length`, `interval`, `window`, `command_to_response` and `hatched`. The steps view (rows, slots, lanes, view) and the diagram (drawing, layout, timeline, view) draw those chunks. They no longer split on commas or unit words, and the Korean/English split at render time is gone.
  - Byte outputs: the existing goldens for `hbs plan` output and forward CSV pass unchanged in the gate's `hbs_cli`, `hbs_workspace` and `hbstudio` entries. No golden file was touched.
  - Tests: `the_csv_table_gives_each_row_its_cells_and_its_source_lines`, `the_painted_csv_view_is_the_converter_s_table_and_refusals`, `the_grid_draws_the_converter_s_rows_and_their_source_lines`, steps `the_plan_s_words_are_the_workspace_s_words` (compares with `hbs_workspace` for every anchor and length in both languages), diagram `selected_marks_and_the_legend_draw_the_plan_s_window_words`, plus unit tests in `words.rs`.
- **P3, fixed: wording of a window under an action.**
  - Korean: `계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`. With a delay: `응답 뒤 200 ms부터 1 s까지`.
  - English: `Plan · Relative · Anchor Action command · Until 3 s after the response · Command to response, Unknown (device action)`. With a delay: `From 200 ms to 1 s after the response`.
  - Hatched area: `빗금: …` / `Hatched: …`. The diagram legend's hatched name is `command_to_response`.
  - Windows under a call and at block level are unchanged (`길이 T · 시작 D`).
  - The same text appears in the step card, Details, the diagram mark, the legend and the tooltip.
  - ux.md §3 「계획 구간의 기준」 row is updated.
  - Tests: steps `the_details_of_a_window_under_an_action_say_where_its_end_counts_from`, the window-label asserts in `rows.rs`, the diagram test above, `words` unit tests.
  - Pictures: `uc05-steps-{en,ko}-dark.png`, `uc05-diagram-{en,ko}-dark.png`, crops `crop-p3-steps-details-en.png`, `crop-p3-diagram-head-ko.png`, `crop-p3-diagram-selected-legend-ko.png`.
- **R1, fixed: CSV toolbar path and pack name shrink only when there is no room.**
  - The path is no longer held to 40% of the group.
  - The pack name and the words of layer items (unavailable, stale, unsaved) give their room first, at shrink weight 1000. A layer item keeps at least its icon plus a first letter and an ellipsis, and the full words stay in the tooltip. The path and scope give room after that.
  - With a scope, the counts stay on the scope's line, to its right. Without a scope, when the pack state takes the room, the counts wrap under the path.
  - Before the fix: at 1400 the path was 123 px of its 193 px natural width, so the test failed. It passes after.
  - Test: `the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room`, at 1400 and 620 wide.
  - Pictures: `uc04-csv-table-en-dark.png` (path, pack name and state all in full), zoom +4 variant, crops `crop-r1-toolbar-en.png`, `crop-r1-r2-toolbar-en-zoom4.png`.
- **R2, fixed: verified pack icon at +4.** An item that is only an icon gets `flex_none`, and the icon of an item with words gets `flex_none` too.
  - Before the fix: 8 px against 15.3 px, failing. Passes after.
  - Test: `a_zoomed_toolbar_keeps_the_size_of_the_verified_pack_icon`, at 337, 400 and 500 wide, zoom 18/19.
  - Crop: `target\fu3\crop-r2-verified-icon-en-zoom4.png`.
- **R3, fixed: `supply` descenders.** The steps view's device word now has its own 1.3em line box (`DEVICE_LINE`) with a matching negative margin, muted, ellipsis, tooltip.
  - Before the fix: an 11 px box for 14.196 px glyphs (ascent + descent), failing. Passes after.
  - Test: `the_device_word_under_the_last_role_keeps_its_descenders`.
  - Crop: `crop-r3-p3-steps-lanes-en.png`.
  - Root cause: the kit's `TruncatedLabel` uses a 1em line box with its own content mask. Lead request 3 below.
- **R4, checked: no render-time text cutting is left.** The block header cut in `cards.rs` and the diagram's Korean split were already moved out by BB2-FIX-UI. The diagram split is now replaced by `Words`.
- **P5, mock differences.**
  - Fixed: rail cards 8 dip apart (`CARD_GAP`), rail background PanelBackground, card border BorderVariant, kind colours on head, Rows and card counter icons, `expect` icon is the flask (Icon::Test), a waiting card shows the dashed box of its limit, diagram head drawn as chunks (main body, lead secondary and muted), inside-window colour TextAccent 0.55, CSV refusal note at the right end of the strip.
  - Tests: `the_cards_of_the_rail_stand_eight_dip_apart`, `a_waiting_card_shows_the_dashed_box_of_its_limit`, `the_refusal_note_stands_at_the_right_end_of_the_strip`.
  - Objection, Rows row height: it comes from the kit Tree, outside my scope (lead request 4).
  - Objection, CSV detail column width 18rem: the contract fixes it (`hbs_view_source.md` around lines 794 and 810, J34). The full text is shown below the grid and in the tooltip.
  - Objection, a Timeline lane for waits: contract 56 says lanes are windows.
  - Kept: the lane chip "기준 ━ 3 s" / "Anchor — 3 s". An hbstudio test pins it, and it names the axis origin.
  - I cannot cite exact locations in mock v6 for these; the evidence I relied on is the contract text named above.

## 수용 기준별 근거
- Both languages: P1 and P3 tests check en and ko; screenshots are in en and ko.
- R1–R3: windowless dimension tests that failed before the fix (numbers above) and pass after, plus scene screenshots.
- Core gate PASS on 569927ec (output below).
- GUI capture: only my worktree's scene windows, through `crates\hbstudio\examples\uix\capture.ps1 -Scene uc04-csv-table,uc04-csv-refused,uc04-source,uc05-steps,uc05-diagram -Language en,ko -Theme dark -Zoom 0,4`, simulation only. 16 PNGs are in `D:\hbstudio-wt\g1\target\uix\shots`, crops in `D:\hbstudio-wt\g1\target\fu3\crop-*.png`. Nothing is committed and no window is left open. No input synthesis.

## 설계 결정과 이유
- `hbs_plan::words` is the single source of plan words for the views. It duplicates `hbs_workspace` `plan_length_text_in` / `plan_interval_text_in`; a guard test compares the two (lead request 1).
- `csv_table` is a function on `Format` so that `hbs_view_source` can reach it through the `hbs_workspace::scenario_file` re-export. That crate has no product dependency on `hbs_plan`.
- Fixture-backed grid tests moved under `tests/`, because the layer rule only allows `hbs_plan::fixtures` in `tests/` and `src/fixtures/`.
- The wait limit in the diagram is one chunk, `ui_format!("Wait up to {limit}", "최대 {limit} 대기")`. The one_language scan forbids Korean-only literals.
- Counts wrap only when there is no scope: the hbstudio test `the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts` requires the counts to the right of the scope.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3133 file(s) from 83 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 673 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- Contracts widened within scope: `hbs_plan.md` (Unmapped, reason label table, `csv_table`/`CsvRow`, fixtures, 「계획의 낱말」), `hbs_view_source.md` (「변환기의 값으로 그리는 CSV 표」, 「도구 줄의 자리」 including the wrap and yield rules), `hbs_view_steps.md` (「마무리 (꾸러미 FU3-PLAN)」), `hbs_view_diagram.md`, and two rows of ux.md §3.
- Left: the run view and the assembly still use the `hbs_workspace` words; the three P5 objections above.

## 의존성과 lock 변경
없음

## 문서에 고칠 것
- manual README, around lines 905, 1296–1307, 5565 and 6211: the window wording, the CSV reason 대응 없음, and the capital letter of the English hatched text.
- `functional-spec.md` line 869 and FS-EDT-14 (around line 1590): the CSV reason and the window wording.
- code-map: `app.md` line 690; `pure.md` line 469 (add `words.rs` and `fixtures/csv.rs`); `README.md` line 192.
- `handover.md` 3.4: close J47 and J67.
- `docs/interfaces/scenario-csv.md` line 39: the reason for a line with no mapping should be `Unmapped`.

## 리드에게 요청
1. Have `hbs_workspace` `plan_length_text_in` / `plan_interval_text_in` delegate to `hbs_plan::words`, to remove the duplicate.
2. Re-export `CsvTable` and `CsvRow` from `hbs_workspace::scenario_file`, or make `hbs_plan` a normal dependency of `hbs_view_source`. Right now the view uses the types only by inference.
3. Kit: `TruncatedLabel` (`hbs_ui` `label_text.rs`, 1em line box plus content mask) clips descenders.
4. Kit: Tree row height, so Rows can match the mock's 26.5.
5. Update `scenario-csv.md` (see 「문서에 고칠 것」).
6. The stray write to `D:\hbstudio` and its restoration (top of this message).
7. The report file was not written because the tool refused it; this message is the report.

REPORT FU3-PLAN 569927ec821b81e20be073072b54a729e1260e2c gate=PASS
